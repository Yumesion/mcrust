//! Meshing chunks — faces + AO style Minecraft + lumière ciel locale.

use crate::block::BlockId;
use crate::world::ChunkPos;
use glam::{IVec3, Vec3};
use serde::{Deserialize, Serialize};

pub const CHUNK_SIZE: i32 = 16;
pub const CHUNK_HEIGHT: i32 = 128;

#[derive(Clone, Serialize, Deserialize)]
pub struct Chunk {
    pub pos: ChunkPos,
    #[serde(with = "block_array_serde")]
    pub blocks: Box<[BlockId]>,
    #[serde(skip)]
    pub dirty: bool,
    #[serde(skip)]
    pub modified: bool,
}

mod block_array_serde {
    use super::BlockId;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S>(blocks: &Box<[BlockId]>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let raw: Vec<u16> = blocks.iter().map(|b| b.as_u16()).collect();
        raw.serialize(serializer)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Box<[BlockId]>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw: Vec<u16> = Vec::deserialize(deserializer)?;
        Ok(raw
            .into_iter()
            .map(BlockId::from_u16)
            .collect::<Vec<_>>()
            .into_boxed_slice())
    }
}

impl Chunk {
    pub fn volume() -> usize {
        (CHUNK_SIZE * CHUNK_HEIGHT * CHUNK_SIZE) as usize
    }

    pub fn new(pos: ChunkPos) -> Self {
        Self {
            pos,
            blocks: vec![BlockId::Air; Self::volume()].into_boxed_slice(),
            dirty: true,
            modified: false,
        }
    }

    fn index(local_x: i32, local_y: i32, local_z: i32) -> usize {
        (local_x + local_z * CHUNK_SIZE + local_y * CHUNK_SIZE * CHUNK_SIZE) as usize
    }

    pub fn get(&self, local_x: i32, local_y: i32, local_z: i32) -> BlockId {
        if local_x < 0
            || local_y < 0
            || local_z < 0
            || local_x >= CHUNK_SIZE
            || local_y >= CHUNK_HEIGHT
            || local_z >= CHUNK_SIZE
        {
            return BlockId::Air;
        }
        self.blocks[Self::index(local_x, local_y, local_z)]
    }

    pub fn set(&mut self, local_x: i32, local_y: i32, local_z: i32, block: BlockId) {
        if local_x < 0
            || local_y < 0
            || local_z < 0
            || local_x >= CHUNK_SIZE
            || local_y >= CHUNK_HEIGHT
            || local_z >= CHUNK_SIZE
        {
            return;
        }
        let idx = Self::index(local_x, local_y, local_z);
        if self.blocks[idx] != block {
            self.blocks[idx] = block;
            self.dirty = true;
            self.modified = true;
        }
    }
}

#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    /// 0 = occluded, 1 = fully lit (AO)
    pub ao: f32,
    /// 0..1 sky/block light baked
    pub light: f32,
    pub _pad: [f32; 2],
}

const FACES: [(IVec3, IVec3, [[i32; 2]; 4]); 6] = [
    (
        IVec3::new(1, 0, 0),
        IVec3::new(0, 0, 1),
        [[0, 0], [1, 0], [1, 1], [0, 1]],
    ),
    (
        IVec3::new(-1, 0, 0),
        IVec3::new(0, 0, -1),
        [[0, 0], [1, 0], [1, 1], [0, 1]],
    ),
    (
        IVec3::new(0, 1, 0),
        IVec3::new(1, 0, 0),
        [[0, 1], [1, 1], [1, 0], [0, 0]],
    ),
    (
        IVec3::new(0, -1, 0),
        IVec3::new(1, 0, 0),
        [[0, 0], [1, 0], [1, 1], [0, 1]],
    ),
    (
        IVec3::new(0, 0, 1),
        IVec3::new(-1, 0, 0),
        [[0, 0], [1, 0], [1, 1], [0, 1]],
    ),
    (
        IVec3::new(0, 0, -1),
        IVec3::new(1, 0, 0),
        [[0, 0], [1, 0], [1, 1], [0, 1]],
    ),
];

pub struct MeshData {
    pub opaque: (Vec<Vertex>, Vec<u32>),
    pub transparent: (Vec<Vertex>, Vec<u32>),
}

fn face_visible(block: BlockId, neighbor: BlockId) -> bool {
    if !block.is_meshed() {
        return false;
    }
    if block.is_fluid() {
        return neighbor != BlockId::Water && (neighbor.is_transparent() || !neighbor.is_meshed());
    }
    if block.is_transparent() && !block.is_fluid() {
        return neighbor == BlockId::Air
            || (neighbor.is_transparent() && neighbor != block)
            || !neighbor.is_opaque();
    }
    !neighbor.is_opaque()
}

fn occludes(b: BlockId) -> bool {
    b.is_opaque()
}

fn vertex_ao(side1: bool, side2: bool, corner: bool) -> f32 {
    if side1 && side2 {
        return 0.55;
    }
    let s = (side1 as u8 + side2 as u8 + corner as u8) as f32;
    1.0 - s * 0.18
}

fn emit_face<F>(
    vertices: &mut Vec<Vertex>,
    indices: &mut Vec<u32>,
    world_x: f32,
    world_y: f32,
    world_z: f32,
    tex_idx: u8,
    normal: IVec3,
    tangent: IVec3,
    corners: [[i32; 2]; 4],
    get: &mut F,
    base_light: f32,
    height: f32,
) where
    F: FnMut(i32, i32, i32) -> BlockId,
{
    let base = vertices.len() as u32;
    let normal_f = normal.as_vec3().normalize();
    let bitangent = normal.cross(tangent);
    let tile_x = (tex_idx % 16) as f32;
    let tile_y = (tex_idx / 16) as f32;
    let pad = 0.5 / 256.0;

    let wx = world_x as i32;
    let wy = world_y as i32;
    let wz = world_z as i32;

    // Axes perpendiculaires à la normale pour l'AO
    let (ax, ay, az) = (tangent.x, tangent.y, tangent.z);
    let (bx, by, bz) = (bitangent.x, bitangent.y, bitangent.z);

    for [u, v] in corners {
        let mut offset = tangent.as_vec3() * (u as f32 - 0.5)
            + bitangent.as_vec3() * (v as f32 - 0.5)
            + normal.as_vec3() * 0.5;
        offset.y *= height;
        let corner =
            Vec3::new(world_x + 0.5, world_y + height * 0.5, world_z + 0.5) + offset;

        let su = if u == 0 { -1 } else { 1 };
        let sv = if v == 0 { -1 } else { 1 };
        // Coin voisin côté face
        let cx = wx + normal.x + ax * su + bx * sv;
        let cy = wy + normal.y + ay * su + by * sv;
        let cz = wz + normal.z + az * su + bz * sv;
        let side1 = occludes(get(wx + normal.x + ax * su, wy + normal.y + ay * su, wz + normal.z + az * su));
        let side2 = occludes(get(wx + normal.x + bx * sv, wy + normal.y + by * sv, wz + normal.z + bz * sv));
        let corner_o = occludes(get(cx, cy, cz));
        let ao = vertex_ao(side1, side2, corner_o);

        let atlas_u = (tile_x + u as f32) / 16.0 + if u == 0 { pad } else { -pad };
        let atlas_v = (tile_y + v as f32) / 16.0 + if v == 0 { pad } else { -pad };

        vertices.push(Vertex {
            position: corner.to_array(),
            normal: normal_f.to_array(),
            uv: [atlas_u, atlas_v],
            ao,
            light: base_light,
            _pad: [0.0; 2],
        });
    }
    // Flip winding if AO would cause anisotropy (MC style): swap if ao0+ao2 > ao1+ao3
    let i0 = base as usize;
    let a0 = vertices[i0].ao + vertices[i0 + 2].ao;
    let a1 = vertices[i0 + 1].ao + vertices[i0 + 3].ao;
    if a0 > a1 {
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    } else {
        indices.extend_from_slice(&[base + 1, base + 2, base + 3, base + 1, base + 3, base]);
    }
}

fn column_sky_light_cached(sky_top: &[i32], lx: i32, ly: i32, lz: i32) -> f32 {
    let idx = (lx + lz * CHUNK_SIZE) as usize;
    let top = sky_top[idx];
    if ly >= top {
        1.0
    } else {
        0.35
    }
}

/// Lumière de blocs : uniquement depuis une liste d'émetteurs précalculée
/// (évite le scan 13³ × chaque bloc qui gelait le jeu pendant des minutes).
fn local_block_light_from_emitters(
    emitters: &[(i32, i32, i32, f32)],
    wx: i32,
    wy: i32,
    wz: i32,
) -> f32 {
    if emitters.is_empty() {
        return 0.0;
    }
    let mut best = 0.0f32;
    for &(ex, ey, ez, emit) in emitters {
        let dx = ex - wx;
        let dy = ey - wy;
        let dz = ez - wz;
        let d2 = dx * dx + dy * dy + dz * dz;
        if d2 > 64 {
            continue;
        }
        let dist = (d2 as f32).sqrt();
        let fall = (1.0 - dist / 8.0).max(0.0) * emit;
        best = best.max(fall);
    }
    best
}

pub fn mesh_chunk<F>(chunk: &Chunk, mut neighbor: F) -> MeshData
where
    F: FnMut(i32, i32, i32) -> BlockId,
{
    let mut opaque_v = Vec::new();
    let mut opaque_i = Vec::new();
    let mut trans_v = Vec::new();
    let mut trans_i = Vec::new();
    let world_offset = chunk.pos.as_vec3();
    let base_wx = world_offset.x as i32;
    let base_wz = world_offset.z as i32;

    let mut get_world = |wx: i32, wy: i32, wz: i32| -> BlockId {
        let lx = wx - base_wx;
        let lz = wz - base_wz;
        if lx >= 0 && lx < CHUNK_SIZE && lz >= 0 && lz < CHUNK_SIZE && wy >= 0 && wy < CHUNK_HEIGHT {
            chunk.get(lx, wy, lz)
        } else {
            neighbor(wx, wy, wz)
        }
    };

    // Hauteur du premier opaque par colonne (ciel) — O(volume) une fois
    let mut sky_top = vec![0i32; (CHUNK_SIZE * CHUNK_SIZE) as usize];
    for lz in 0..CHUNK_SIZE {
        for lx in 0..CHUNK_SIZE {
            let mut top = 0;
            for y in (0..CHUNK_HEIGHT).rev() {
                if chunk.get(lx, y, lz).is_opaque() {
                    top = y + 1;
                    break;
                }
            }
            sky_top[(lx + lz * CHUNK_SIZE) as usize] = top;
        }
    }

    // Émetteurs dans le chunk uniquement (torches, lave, etc.)
    let mut emitters = Vec::new();
    for y in 0..CHUNK_HEIGHT {
        for z in 0..CHUNK_SIZE {
            for x in 0..CHUNK_SIZE {
                let emit = chunk.get(x, y, z).light_emission();
                if emit > 0.0 {
                    emitters.push((base_wx + x, y, base_wz + z, emit));
                    // Cap : une mer de lave ne doit pas exploser le meshing
                    if emitters.len() >= 256 {
                        break;
                    }
                }
            }
            if emitters.len() >= 256 {
                break;
            }
        }
        if emitters.len() >= 256 {
            break;
        }
    }

    // Trop d'émetteurs ferait exploser le coût du scan par-bloc ci-dessous :
    // ne garder que les plus proches du centre du chunk (approximation
    // suffisante, la lumière lointaine tombe à 0 de toute façon).
    if emitters.len() > 32 {
        let ccx = base_wx + CHUNK_SIZE / 2;
        let ccy = CHUNK_HEIGHT / 2;
        let ccz = base_wz + CHUNK_SIZE / 2;
        emitters.sort_by_key(|&(ex, ey, ez, _)| {
            (ex - ccx).abs() + (ey - ccy).abs() + (ez - ccz).abs()
        });
        emitters.truncate(32);
    }

    for y in 0..CHUNK_HEIGHT {
        for z in 0..CHUNK_SIZE {
            for x in 0..CHUNK_SIZE {
                let block = chunk.get(x, y, z);
                if !block.is_meshed() {
                    continue;
                }

                let textures = block.textures();
                let wx = world_offset.x + x as f32;
                let wy = y as f32;
                let wz = world_offset.z + z as f32;
                let wxi = base_wx + x;
                let wyi = y;
                let wzi = base_wz + z;

                let sky = column_sky_light_cached(&sky_top, x, wyi, z);
                let block_l = local_block_light_from_emitters(&emitters, wxi, wyi, wzi);
                let base_light = sky.max(block_l).max(block.light_emission());

                for (face_idx, (normal, tangent, corners)) in FACES.iter().enumerate() {
                    let nx = x + normal.x;
                    let ny = y + normal.y;
                    let nz = z + normal.z;

                    let neighbor_block = get_world(base_wx + nx, ny, base_wz + nz);

                    if !face_visible(block, neighbor_block) {
                        continue;
                    }

                    let tex_idx = match face_idx {
                        2 => textures[0],
                        3 => textures[2],
                        _ => textures[1],
                    };

                    let (verts, inds) = if block.is_transparent() || block.is_non_cube() {
                        (&mut trans_v, &mut trans_i)
                    } else {
                        (&mut opaque_v, &mut opaque_i)
                    };

                    emit_face(
                        verts,
                        inds,
                        wx,
                        wy,
                        wz,
                        tex_idx,
                        *normal,
                        *tangent,
                        *corners,
                        &mut get_world,
                        base_light,
                        if block.is_slab() { 0.5 } else { 1.0 },
                    );
                }
            }
        }
    }

    MeshData {
        opaque: (opaque_v, opaque_i),
        transparent: (trans_v, trans_i),
    }
}
