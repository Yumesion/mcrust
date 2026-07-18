use crate::block::BlockId;
use crate::chunk::{mesh_chunk, Chunk, MeshData, CHUNK_HEIGHT, CHUNK_SIZE};
use crate::dimension::Dimension;
use crate::terrain;
use glam::{IVec3, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use wgpu::util::DeviceExt;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct ChunkPos {
    pub x: i32,
    pub z: i32,
}

impl ChunkPos {
    pub fn from_world(x: i32, z: i32) -> Self {
        Self {
            x: x.div_euclid(CHUNK_SIZE),
            z: z.div_euclid(CHUNK_SIZE),
        }
    }

    pub fn as_vec3(self) -> Vec3 {
        Vec3::new(
            self.x as f32 * CHUNK_SIZE as f32,
            0.0,
            self.z as f32 * CHUNK_SIZE as f32,
        )
    }

    pub fn distance_chebyshev(self, other: ChunkPos) -> i32 {
        (self.x - other.x).abs().max((self.z - other.z).abs())
    }
}

pub struct GpuMesh {
    pub index_count: u32,
    pub vertex_buffer: wgpu::Buffer,
    pub index_buffer: wgpu::Buffer,
}

pub struct ChunkMesh {
    pub opaque: Option<GpuMesh>,
    pub transparent: Option<GpuMesh>,
}

pub struct World {
    pub seed: u32,
    pub name: String,
    pub chunks: HashMap<ChunkPos, Chunk>,
    pub meshes: HashMap<ChunkPos, ChunkMesh>,
    pub render_distance: i32,
    /// Temps du monde 0..1 (0=aube, 0.25=midi, 0.5=crépuscule, 0.75=minuit)
    pub time_of_day: f32,
    /// Contenu des coffres
    pub chests: HashMap<(i32, i32, i32), Vec<crate::item::ItemStack>>,
    pub dimension: Dimension,
    /// Orientation de poussée des pistons (posée au placement, sinon "loin du levier").
    pub piston_facing: HashMap<(i32, i32, i32), (i8, i8, i8)>,
    /// Spawns hostiles suggérés par la génération de terrain (ex: blaze en forteresse),
    /// à drainer par la boucle de jeu (`app.rs`) dans le `MobWorld`.
    pub pending_spawns: Vec<(u8, [f32; 3])>,
}

impl World {
    pub fn new(seed: u32, name: impl Into<String>) -> Self {
        Self {
            seed,
            name: name.into(),
            chunks: HashMap::new(),
            meshes: HashMap::new(),
            render_distance: 6,
            time_of_day: 0.25,
            chests: HashMap::new(),
            dimension: Dimension::Overworld,
            piston_facing: HashMap::new(),
            pending_spawns: Vec::new(),
        }
    }

    pub fn chest_slots(&mut self, x: i32, y: i32, z: i32) -> &mut Vec<crate::item::ItemStack> {
        self.chests
            .entry((x, y, z))
            .or_insert_with(|| vec![crate::item::ItemStack::empty(); 27])
    }

    pub fn advance_time(&mut self, dt: f32) {
        // Cycle ~20 min réel = 1 jour MC-ish accéléré : 10 min ici
        self.time_of_day = (self.time_of_day + dt / 600.0).fract();
    }

    pub fn world_to_local(world_x: i32, world_y: i32, world_z: i32) -> (ChunkPos, i32, i32, i32) {
        let chunk_pos = ChunkPos::from_world(world_x, world_z);
        let local_x = world_x.rem_euclid(CHUNK_SIZE);
        let local_z = world_z.rem_euclid(CHUNK_SIZE);
        (chunk_pos, local_x, world_y, local_z)
    }

    pub fn get_block(&self, x: i32, y: i32, z: i32) -> BlockId {
        if y < 0 || y >= CHUNK_HEIGHT {
            return BlockId::Air;
        }
        let (chunk_pos, lx, ly, lz) = Self::world_to_local(x, y, z);
        self.chunks
            .get(&chunk_pos)
            .map(|c| c.get(lx, ly, lz))
            .unwrap_or(BlockId::Air)
    }

    pub fn set_block(&mut self, x: i32, y: i32, z: i32, block: BlockId) {
        if y < 0 || y >= CHUNK_HEIGHT {
            return;
        }
        let (chunk_pos, lx, ly, lz) = Self::world_to_local(x, y, z);
        self.ensure_chunk_sync(chunk_pos);
        if let Some(chunk) = self.chunks.get_mut(&chunk_pos) {
            chunk.set(lx, ly, lz, block);
        }
    }

    pub fn ensure_chunk_sync(&mut self, pos: ChunkPos) {
        if !self.chunks.contains_key(&pos) {
            let mut chunk = Chunk::new(pos);
            let spawns =
                terrain::generate_chunk_dim(&mut chunk, self.dimension.world_seed(self.seed), self.dimension);
            self.chunks.insert(pos, chunk);
            self.pending_spawns.extend(spawns);
        }
    }

    /// Queue chunk generation jobs; call `poll_async` later.
    /// Un `rayon::spawn` par job (pool partagé) au lieu d'un thread OS dédié
    /// par appel : moins de coût de création, même parallélisme utile.
    pub fn request_chunks_async(
        &self,
        center: ChunkPos,
        tx: &crossbeam_channel::Sender<(ChunkPos, Chunk, Vec<(u8, [f32; 3])>)>,
    ) {
        let seed = self.dimension.world_seed(self.seed);
        let dim = self.dimension;
        let existing: HashSet<_> = self.chunks.keys().copied().collect();
        let mut jobs = Vec::new();
        for dx in -self.render_distance..=self.render_distance {
            for dz in -self.render_distance..=self.render_distance {
                let pos = ChunkPos {
                    x: center.x + dx,
                    z: center.z + dz,
                };
                if !existing.contains(&pos) {
                    jobs.push(pos);
                }
            }
        }
        if jobs.is_empty() {
            return;
        }
        // Plus proches d'abord, puis petit lot pour ne pas saturer le CPU
        jobs.sort_by_key(|p| {
            let dx = p.x - center.x;
            let dz = p.z - center.z;
            dx * dx + dz * dz
        });
        jobs.truncate(16);
        for pos in jobs {
            let tx = tx.clone();
            rayon::spawn(move || {
                let mut chunk = Chunk::new(pos);
                let spawns = terrain::generate_chunk_dim(&mut chunk, seed, dim);
                let _ = tx.send((pos, chunk, spawns));
            });
        }
    }

    pub fn ingest_generated(&mut self, pos: ChunkPos, chunk: Chunk, spawns: Vec<(u8, [f32; 3])>) {
        if !self.chunks.contains_key(&pos) {
            self.chunks.insert(pos, chunk);
            self.pending_spawns.extend(spawns);
        }
    }

    /// Hauteur de surface rapide : lit directement le chunk (si chargé) et
    /// scanne la colonne une fois, sans passer par `get_block` par y (évite
    /// une résolution de `ChunkPos` + lookup HashMap à chaque itération).
    pub fn surface_y_fast(&self, x: f32, z: f32) -> f32 {
        let ix = x.floor() as i32;
        let iz = z.floor() as i32;
        let (chunk_pos, lx, _, lz) = Self::world_to_local(ix, 0, iz);
        if let Some(chunk) = self.chunks.get(&chunk_pos) {
            for y in (1..CHUNK_HEIGHT).rev() {
                let b = chunk.get(lx, y, lz);
                if b.is_solid() && !b.is_fluid() {
                    if b.is_slab() {
                        return y as f32 + 0.5;
                    }
                    return (y + 1) as f32;
                }
            }
        }
        40.0
    }

    /// Génère seulement un petit rayon autour du joueur (sync, rapide).
    /// Le reste arrive via `request_chunks_async`.
    pub fn update_around(&mut self, center: IVec3) {
        self.update_around_radius(center, 1);
    }

    /// `sync_radius` : chunks générés immédiatement (ex. 1 = 3×3, 2 = 5×5).
    pub fn update_around_radius(&mut self, center: IVec3, sync_radius: i32) {
        let center_chunk = ChunkPos::from_world(center.x, center.z);
        let r = sync_radius.max(0);
        for dx in -r..=r {
            for dz in -r..=r {
                self.ensure_chunk_sync(ChunkPos {
                    x: center_chunk.x + dx,
                    z: center_chunk.z + dz,
                });
            }
        }
        self.unload_far(center_chunk);
    }

    /// Spawn : génère juste assez pour atterrir sans freeze (5×5 chunks).
    pub fn ensure_spawn_area(&mut self, center: IVec3) {
        self.update_around_radius(center, 2);
    }

    pub fn unload_far(&mut self, center: ChunkPos) {
        let keep = self.render_distance + 2;
        let to_remove: Vec<_> = self
            .chunks
            .keys()
            .copied()
            .filter(|p| p.distance_chebyshev(center) > keep)
            .collect();
        for pos in to_remove {
            // Keep modified chunks in memory until save; still drop GPU meshes for far ones
            if let Some(chunk) = self.chunks.get(&pos) {
                if chunk.modified {
                    continue;
                }
            }
            self.chunks.remove(&pos);
            self.meshes.remove(&pos);
        }
        // Always drop meshes beyond keep even for modified
        let mesh_remove: Vec<_> = self
            .meshes
            .keys()
            .copied()
            .filter(|p| p.distance_chebyshev(center) > keep)
            .collect();
        for pos in mesh_remove {
            self.meshes.remove(&pos);
        }
    }

    pub fn dirty_chunks(&self) -> Vec<ChunkPos> {
        self.chunks
            .iter()
            .filter(|(_, c)| c.dirty)
            .map(|(p, _)| *p)
            .collect()
    }

    fn upload_mesh(device: &wgpu::Device, vertices: &[crate::chunk::Vertex], indices: &[u32]) -> Option<GpuMesh> {
        if vertices.is_empty() || indices.is_empty() {
            return None;
        }
        Some(GpuMesh {
            index_count: indices.len() as u32,
            vertex_buffer: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("Chunk Vertices"),
                contents: bytemuck::cast_slice(vertices),
                usage: wgpu::BufferUsages::VERTEX,
            }),
            index_buffer: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("Chunk Indices"),
                contents: bytemuck::cast_slice(indices),
                usage: wgpu::BufferUsages::INDEX,
            }),
        })
    }

    pub fn rebuild_mesh(&mut self, pos: ChunkPos, device: &wgpu::Device) -> Option<ChunkMesh> {
        // Jamais régénérer un voisin manquant ici : c'était catastrophique
        // (lumière locale = des milliers d'accès → minutes de freeze).
        // Pas de `.clone()` du chunk : on mesh directement depuis la référence
        // empruntée à `self.chunks`, le `get_mut` de fin arrive après la fin
        // de ce scope d'emprunt immuable.
        let MeshData {
            opaque,
            transparent,
        } = {
            let chunk = self.chunks.get(&pos)?;
            let chunks_ref = &self.chunks;
            mesh_chunk(chunk, |wx, wy, wz| {
                if wy < 0 || wy >= CHUNK_HEIGHT {
                    return BlockId::Air;
                }
                let npos = ChunkPos::from_world(wx, wz);
                chunks_ref
                    .get(&npos)
                    .map(|c| {
                        let lx = wx.rem_euclid(CHUNK_SIZE);
                        let lz = wz.rem_euclid(CHUNK_SIZE);
                        c.get(lx, wy, lz)
                    })
                    .unwrap_or(BlockId::Air)
            })
        };

        if let Some(chunk) = self.chunks.get_mut(&pos) {
            chunk.dirty = false;
        }

        let opaque_gpu = Self::upload_mesh(device, &opaque.0, &opaque.1);
        let transparent_gpu = Self::upload_mesh(device, &transparent.0, &transparent.1);

        if opaque_gpu.is_none() && transparent_gpu.is_none() {
            return None;
        }

        Some(ChunkMesh {
            opaque: opaque_gpu,
            transparent: transparent_gpu,
        })
    }

    pub fn mark_neighbors_dirty(&mut self, world_x: i32, world_y: i32, world_z: i32) {
        let (chunk_pos, lx, _, lz) = Self::world_to_local(world_x, world_y, world_z);
        if let Some(c) = self.chunks.get_mut(&chunk_pos) {
            c.dirty = true;
        }
        let neighbors = [
            (lx == 0, ChunkPos { x: chunk_pos.x - 1, z: chunk_pos.z }),
            (lx == CHUNK_SIZE - 1, ChunkPos { x: chunk_pos.x + 1, z: chunk_pos.z }),
            (lz == 0, ChunkPos { x: chunk_pos.x, z: chunk_pos.z - 1 }),
            (lz == CHUNK_SIZE - 1, ChunkPos { x: chunk_pos.x, z: chunk_pos.z + 1 }),
        ];
        for (cond, p) in neighbors {
            if cond {
                if let Some(c) = self.chunks.get_mut(&p) {
                    c.dirty = true;
                }
            }
        }
        let _ = world_y;
    }

    /// Remesh autour d'une source de lumière (torches, glowstone…).
    pub fn mark_light_dirty(&mut self, world_x: i32, world_y: i32, world_z: i32) {
        let center = ChunkPos::from_world(world_x, world_z);
        for dz in -1..=1 {
            for dx in -1..=1 {
                let p = ChunkPos {
                    x: center.x + dx,
                    z: center.z + dz,
                };
                if let Some(c) = self.chunks.get_mut(&p) {
                    c.dirty = true;
                }
            }
        }
        let _ = world_y;
    }

    pub fn modified_chunks(&self) -> Vec<&Chunk> {
        self.chunks.values().filter(|c| c.modified).collect()
    }
}
