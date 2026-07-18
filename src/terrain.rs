use crate::block::BlockId;
use crate::chunk::{Chunk, CHUNK_HEIGHT, CHUNK_SIZE};
use noise::{NoiseFn, Perlin};

/// Perlin par seed dérivée, amorti par thread (évite un `Perlin::new` —
/// initialisation de la table de permutation — à chaque appel de structure).
fn cached_perlin(seed: u32) -> Perlin {
    thread_local! {
        static CACHE: std::cell::RefCell<std::collections::HashMap<u32, Perlin>> =
            std::cell::RefCell::new(std::collections::HashMap::new());
    }
    CACHE.with(|cell| *cell.borrow_mut().entry(seed).or_insert_with(|| Perlin::new(seed)))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Biome {
    Plains,
    Forest,
    Desert,
    Ocean,
    Mountains,
    Snow,
    Jungle,
    Swamp,
    Taiga,
    Badlands,
    Mangrove,
    DeepDark,
}

impl Biome {
    pub fn name(self) -> &'static str {
        match self {
            Self::Plains => "Plaines",
            Self::Forest => "Forêt",
            Self::Desert => "Désert",
            Self::Ocean => "Océan",
            Self::Mountains => "Montagnes",
            Self::Snow => "Neige",
            Self::Jungle => "Jungle",
            Self::Swamp => "Marais",
            Self::Taiga => "Taïga",
            Self::Badlands => "Badlands",
            Self::Mangrove => "Mangrove",
            Self::DeepDark => "Dark Deep",
        }
    }
}

pub fn biome_at(seed: u32, wx: i32, wz: i32) -> Biome {
    // Une seule init Perlin amortie (évite 4× Perlin::new par colonne)
    thread_local! {
        static CACHE: std::cell::RefCell<Option<(u32, Perlin, Perlin, Perlin, Perlin)>> =
            const { std::cell::RefCell::new(None) };
    }
    CACHE.with(|cell| {
        let mut slot = cell.borrow_mut();
        let (temp_n, humid_n, elev_n, weird_n) = match slot.as_mut() {
            Some((s, a, b, c, d)) if *s == seed => (a, b, c, d),
            _ => {
                *slot = Some((
                    seed,
                    Perlin::new(seed.wrapping_add(7)),
                    Perlin::new(seed.wrapping_add(13)),
                    Perlin::new(seed.wrapping_add(19)),
                    Perlin::new(seed.wrapping_add(29)),
                ));
                let (_, a, b, c, d) = slot.as_mut().unwrap();
                (a, b, c, d)
            }
        };
        let temp = temp_n.get([wx as f64 * 0.002, wz as f64 * 0.002]);
        let humid = humid_n.get([wx as f64 * 0.0025, wz as f64 * 0.0025]);
        let elev = elev_n.get([wx as f64 * 0.0015, wz as f64 * 0.0015]);
        let weird = weird_n.get([wx as f64 * 0.003, wz as f64 * 0.003]);

        if elev < -0.35 {
            return Biome::Ocean;
        }
        if elev > 0.45 {
            return if temp < -0.1 {
                Biome::Snow
            } else {
                Biome::Mountains
            };
        }
        if weird > 0.72 && elev < -0.05 {
            return Biome::DeepDark;
        }
        if humid > 0.5 && elev < 0.0 && temp > 0.1 {
            return Biome::Mangrove;
        }
        if temp < -0.35 && humid > 0.0 {
            return Biome::Taiga;
        }
        if temp < -0.25 {
            return Biome::Snow;
        }
        if temp > 0.4 && humid < -0.25 {
            return Biome::Badlands;
        }
        if temp > 0.35 && humid < -0.1 {
            return Biome::Desert;
        }
        if humid > 0.45 && temp > 0.15 {
            return Biome::Jungle;
        }
        if humid > 0.35 && temp < 0.1 && elev < 0.05 {
            return Biome::Swamp;
        }
        if humid > 0.2 {
            return Biome::Forest;
        }
        Biome::Plains
    })
}

fn surface_block(biome: Biome) -> (BlockId, BlockId) {
    match biome {
        Biome::Desert | Biome::Badlands => (BlockId::Sand, BlockId::Sandstone),
        Biome::Ocean => (BlockId::Sand, BlockId::Sand),
        Biome::Snow | Biome::Taiga => (BlockId::Snow, BlockId::Dirt),
        Biome::Mountains => (BlockId::Stone, BlockId::Stone),
        Biome::Swamp | Biome::Mangrove => (BlockId::Grass, BlockId::Dirt),
        Biome::Jungle => (BlockId::Grass, BlockId::Dirt),
        Biome::DeepDark => (BlockId::Sculk, BlockId::Deepslate),
        _ => (BlockId::Grass, BlockId::Dirt),
    }
}

fn height_for(biome: Biome, base: f64) -> i32 {
    let h = match biome {
        Biome::Ocean => base * 8.0 + 18.0,
        Biome::Mountains => base * 40.0 + 40.0,
        Biome::Desert | Biome::Badlands => base * 14.0 + 28.0,
        Biome::Snow | Biome::Taiga => base * 18.0 + 30.0,
        Biome::Forest | Biome::Jungle => base * 16.0 + 32.0,
        Biome::Swamp | Biome::Mangrove => base * 8.0 + 26.0,
        Biome::DeepDark => base * 10.0 + 22.0,
        Biome::Plains => base * 12.0 + 30.0,
    };
    (h as i32).clamp(4, CHUNK_HEIGHT - 8)
}

fn carve_caves(chunk: &mut Chunk, seed: u32, base_x: i32, base_z: i32) {
    let cave = cached_perlin(seed.wrapping_add(99));
    // Surface par colonne — ne jamais ouvrir le sol ni les 8 blocs sous la surface
    for lx in 0..CHUNK_SIZE {
        for lz in 0..CHUNK_SIZE {
            let wx = base_x + lx;
            let wz = base_z + lz;
            let mut surface = 4;
            for y in (1..CHUNK_HEIGHT).rev() {
                let b = chunk.get(lx, y, lz);
                if b.is_solid() && b != BlockId::Water {
                    surface = y;
                    break;
                }
            }
            let max_y = (surface - 8).max(10);
            for y in 5..max_y {
                let n = cave.get([wx as f64 * 0.04, y as f64 * 0.055, wz as f64 * 0.04]);
                let n2 = cave.get([wx as f64 * 0.075 + 40.0, y as f64 * 0.075, wz as f64 * 0.075]);
                // Seuils stricts : vraies grottes, pas un fromage
                if n > 0.68 && n2 > 0.58 {
                    let b = chunk.get(lx, y, lz);
                    if b == BlockId::Stone {
                        chunk.set(lx, y, lz, BlockId::Air);
                    }
                }
            }
        }
    }
}

fn place_ores(chunk: &mut Chunk, seed: u32, base_x: i32, base_z: i32) {
    let ore_noise = cached_perlin(seed.wrapping_add(55));
    for lx in 0..CHUNK_SIZE {
        for lz in 0..CHUNK_SIZE {
            let wx = base_x + lx;
            let wz = base_z + lz;
            for y in 1..80 {
                let cur = chunk.get(lx, y, lz);
                // Couche deepslate sous Y=16
                if y < 16 && cur == BlockId::Stone {
                    chunk.set(lx, y, lz, BlockId::Deepslate);
                }
                let cur = chunk.get(lx, y, lz);
                if cur != BlockId::Stone && cur != BlockId::Deepslate {
                    continue;
                }
                let n = ore_noise.get([wx as f64 * 0.12, y as f64 * 0.12, wz as f64 * 0.12]);
                let block = if y < 16 && n > 0.72 {
                    BlockId::DiamondOre
                } else if y < 32 && n > 0.68 {
                    BlockId::GoldOre
                } else if y < 48 && n > 0.62 {
                    BlockId::IronOre
                } else if y < 60 && n > 0.70 {
                    BlockId::CopperOre
                } else if y < 40 && n > 0.74 {
                    BlockId::LapisOre
                } else if n > 0.58 {
                    BlockId::CoalOre
                } else {
                    continue;
                };
                chunk.set(lx, y, lz, block);
            }
        }
    }
}

fn place_tree(chunk: &mut Chunk, lx: i32, lz: i32, height: i32, tree_h: i32) {
    for ty in height..(height + tree_h).min(CHUNK_HEIGHT - 1) {
        chunk.set(lx, ty, lz, BlockId::Wood);
    }
    for dy in -2..=2 {
        for dx in -2..=2 {
            for dz in -2..=2 {
                if dx * dx + dy * dy + dz * dz > 6 {
                    continue;
                }
                let tx = lx + dx;
                let ty = height + tree_h - 2 + dy;
                let tz = lz + dz;
                if chunk.get(tx, ty, tz) == BlockId::Air {
                    chunk.set(tx, ty, tz, BlockId::Leaves);
                }
            }
        }
    }
}

fn place_cactus(chunk: &mut Chunk, lx: i32, lz: i32, height: i32, h: i32) {
    for ty in height..(height + h).min(CHUNK_HEIGHT - 1) {
        if chunk.get(lx, ty, lz) == BlockId::Air {
            chunk.set(lx, ty, lz, BlockId::Cactus);
        }
    }
}

fn place_mangrove(chunk: &mut Chunk, lx: i32, lz: i32, height: i32, tree_h: i32) {
    for ty in height..(height + tree_h).min(CHUNK_HEIGHT - 1) {
        chunk.set(lx, ty, lz, BlockId::MangroveLog);
    }
    for dy in -2..=2 {
        for dx in -2..=2 {
            for dz in -2..=2 {
                if dx * dx + dy * dy + dz * dz > 6 {
                    continue;
                }
                let tx = lx + dx;
                let ty = height + tree_h - 2 + dy;
                let tz = lz + dz;
                if chunk.get(tx, ty, tz) == BlockId::Air {
                    chunk.set(tx, ty, tz, BlockId::Leaves);
                }
            }
        }
    }
}

/// Structures : village, donjon, mineshaft, temples, épave, stronghold
fn try_structure(chunk: &mut Chunk, seed: u32, base_x: i32, base_z: i32) -> Vec<(u8, [f32; 3])> {
    let n = cached_perlin(seed.wrapping_add(200));
    let cx = CHUNK_SIZE / 2;
    let cz = CHUNK_SIZE / 2;
    let wx = base_x + cx;
    let wz = base_z + cz;
    let v = n.get([wx as f64 * 0.01, wz as f64 * 0.01]);
    let biome = biome_at(seed, wx, wz);

    let mut surface = 30;
    for y in (1..CHUNK_HEIGHT - 5).rev() {
        if chunk.get(cx, y, cz).is_solid() {
            surface = y + 1;
            break;
        }
    }

    // Stronghold rare (pierre taillée + cadres End)
    if v > 0.92 && (wx.wrapping_mul(31) ^ wz).rem_euclid(17) == 0 {
        place_stronghold(chunk, cx, cz, 20);
        return Vec::new();
    }

    // Donjon sous terre
    if v > 0.78 && v < 0.85 {
        place_dungeon(chunk, cx, cz, (surface - 12).clamp(8, 40));
    }

    // Mineshaft
    if v > 0.70 && v < 0.76 {
        place_mineshaft(chunk, cx, cz, (surface - 18).clamp(6, 35));
    }

    // Temples
    if biome == Biome::Desert && v > 0.86 {
        place_desert_temple(chunk, cx, cz, surface);
    }
    if biome == Biome::Jungle && v > 0.86 {
        place_jungle_temple(chunk, cx, cz, surface);
    }

    // Épave océan + monument
    let mut spawns = Vec::new();
    if biome == Biome::Ocean && v > 0.80 {
        place_shipwreck(chunk, cx, cz, surface.max(12));
    }
    if biome == Biome::Ocean && v > 0.88 {
        let y0 = (surface - 2).max(8);
        place_ocean_monument(chunk, cx, cz, y0);
        // Gardiens du monument (drainés par `World::pending_spawns` → `MobWorld`).
        spawns.push((
            crate::mobs::MobKind::Guardian.as_u8(),
            [wx as f32 + 0.5, y0 as f32 + 2.0, wz as f32 + 0.5],
        ));
        spawns.push((
            crate::mobs::MobKind::ElderGuardian.as_u8(),
            [wx as f32 - 1.5, y0 as f32 + 2.0, wz as f32 - 1.5],
        ));
    }

    // Village
    if v >= 0.82 && !matches!(biome, Biome::Ocean | Biome::Mountains) {
        place_hut(chunk, cx, cz, surface);
        if cx > 6 && cz > 6 {
            place_hut(chunk, cx - 6, cz + 2, surface);
            place_hut(chunk, cx + 5, cz - 4, surface);
        }
    }
    spawns
}

fn place_hut(chunk: &mut Chunk, cx: i32, cz: i32, surface: i32) {
    if cx < 2 || cz < 2 || cx >= CHUNK_SIZE - 2 || cz >= CHUNK_SIZE - 2 {
        return;
    }
    for dx in -2..=2 {
        for dz in -2..=2 {
            let x = cx + dx;
            let z = cz + dz;
            if x < 0 || z < 0 || x >= CHUNK_SIZE || z >= CHUNK_SIZE {
                continue;
            }
            chunk.set(x, surface - 1, z, BlockId::Cobblestone);
            if dx.abs() == 2 || dz.abs() == 2 {
                for h in 0..3 {
                    chunk.set(x, surface + h, z, BlockId::Cobblestone);
                }
            }
            chunk.set(x, surface + 3, z, BlockId::Planks);
        }
    }
    chunk.set(cx, surface, cz, BlockId::CraftingTable);
    if cx + 1 < CHUNK_SIZE {
        chunk.set(cx + 1, surface, cz, BlockId::Furnace);
    }
    if cz + 2 < CHUNK_SIZE {
        chunk.set(cx, surface, cz + 2, BlockId::Door);
        chunk.set(cx, surface + 1, cz + 2, BlockId::Door);
    }
    chunk.set(cx, surface, cz, BlockId::Chest);
}

fn place_dungeon(chunk: &mut Chunk, cx: i32, cz: i32, y0: i32) {
    if cx < 4 || cz < 4 || cx >= CHUNK_SIZE - 4 || cz >= CHUNK_SIZE - 4 {
        return;
    }
    for dx in -3..=3 {
        for dz in -3..=3 {
            for dy in 0..4 {
                let x = cx + dx;
                let z = cz + dz;
                let y = y0 + dy;
                let wall = dx.abs() == 3 || dz.abs() == 3 || dy == 0 || dy == 3;
                if wall {
                    chunk.set(x, y, z, BlockId::MossyCobble);
                } else {
                    chunk.set(x, y, z, BlockId::Air);
                }
            }
        }
    }
    chunk.set(cx, y0 + 1, cz, BlockId::Spawner);
    chunk.set(cx + 2, y0 + 1, cz, BlockId::Chest);
    chunk.set(cx - 2, y0 + 1, cz, BlockId::Chest);
}

fn place_mineshaft(chunk: &mut Chunk, cx: i32, cz: i32, y0: i32) {
    if cx < 2 || cx >= CHUNK_SIZE - 2 {
        return;
    }
    for dz in 0..CHUNK_SIZE.min(14) {
        let z = cz - 4 + dz;
        if z < 0 || z >= CHUNK_SIZE {
            continue;
        }
        for dx in -1..=1 {
            let x = cx + dx;
            if x < 0 || x >= CHUNK_SIZE {
                continue;
            }
            chunk.set(x, y0, z, BlockId::Planks);
            chunk.set(x, y0 + 1, z, BlockId::Air);
            chunk.set(x, y0 + 2, z, BlockId::Air);
            if dx == 0 {
                chunk.set(x, y0 + 1, z, BlockId::Rail);
            } else {
                chunk.set(x, y0 + 1, z, BlockId::Fence);
                chunk.set(x, y0 + 2, z, BlockId::Fence);
            }
            chunk.set(x, y0 + 3, z, BlockId::Planks);
        }
    }
    if cz + 2 < CHUNK_SIZE {
        chunk.set(cx, y0 + 1, cz + 2, BlockId::Chest);
    }
}

fn place_desert_temple(chunk: &mut Chunk, cx: i32, cz: i32, surface: i32) {
    if cx < 4 || cz < 4 || cx >= CHUNK_SIZE - 4 || cz >= CHUNK_SIZE - 4 {
        return;
    }
    for dx in -4..=4 {
        for dz in -4..=4 {
            for dy in 0..6 {
                let x = cx + dx;
                let z = cz + dz;
                let y = surface + dy;
                let wall = dx.abs() == 4 || dz.abs() == 4 || dy == 0 || dy == 5;
                chunk.set(
                    x,
                    y,
                    z,
                    if wall {
                        BlockId::Sandstone
                    } else {
                        BlockId::Air
                    },
                );
            }
        }
    }
    chunk.set(cx, surface + 1, cz, BlockId::Chest);
    chunk.set(cx, surface + 1, cz + 2, BlockId::TNT);
}

fn place_jungle_temple(chunk: &mut Chunk, cx: i32, cz: i32, surface: i32) {
    if cx < 3 || cz < 3 || cx >= CHUNK_SIZE - 3 || cz >= CHUNK_SIZE - 3 {
        return;
    }
    for dx in -3i32..=3 {
        for dz in -3i32..=3 {
            for dy in 0..5 {
                let wall = dx.abs() == 3 || dz.abs() == 3 || dy == 0 || dy == 4;
                chunk.set(
                    cx + dx,
                    surface + dy,
                    cz + dz,
                    if wall {
                        BlockId::Cobblestone
                    } else {
                        BlockId::Air
                    },
                );
            }
        }
    }
    chunk.set(cx, surface + 1, cz, BlockId::Chest);
    chunk.set(cx + 1, surface + 1, cz, BlockId::MossyCobble);
}

fn place_shipwreck(chunk: &mut Chunk, cx: i32, cz: i32, y0: i32) {
    for dx in -5..=5 {
        let x = cx + dx;
        if x < 0 || x >= CHUNK_SIZE || cz < 1 || cz >= CHUNK_SIZE - 1 {
            continue;
        }
        chunk.set(x, y0, cz, BlockId::Planks);
        chunk.set(x, y0 + 1, cz, BlockId::Planks);
        if dx.abs() < 4 {
            chunk.set(x, y0 + 2, cz, BlockId::Fence);
        }
    }
    chunk.set(cx, y0 + 1, cz, BlockId::Chest);
}

fn place_ocean_monument(chunk: &mut Chunk, cx: i32, cz: i32, y0: i32) {
    if cx < 4 || cz < 4 || cx >= CHUNK_SIZE - 4 || cz >= CHUNK_SIZE - 4 {
        return;
    }
    for dx in -4i32..=4 {
        for dz in -4i32..=4 {
            for dy in 0..6 {
                let wall = dx.abs() == 4 || dz.abs() == 4 || dy == 0 || dy == 5;
                chunk.set(
                    cx + dx,
                    y0 + dy,
                    cz + dz,
                    if wall {
                        BlockId::Prismarine
                    } else {
                        BlockId::Air
                    },
                );
            }
        }
    }
    chunk.set(cx, y0 + 5, cz, BlockId::SeaLantern);
    chunk.set(cx, y0 + 1, cz, BlockId::Chest);
}

fn place_stronghold(chunk: &mut Chunk, cx: i32, cz: i32, y0: i32) {
    if cx < 5 || cz < 5 || cx >= CHUNK_SIZE - 5 || cz >= CHUNK_SIZE - 5 {
        return;
    }
    for dx in -5i32..=5 {
        for dz in -5i32..=5 {
            for dy in 0..5 {
                let wall = dx.abs() == 5 || dz.abs() == 5 || dy == 0 || dy == 4;
                chunk.set(
                    cx + dx,
                    y0 + dy,
                    cz + dz,
                    if wall {
                        BlockId::StoneBricks
                    } else {
                        BlockId::Air
                    },
                );
            }
        }
    }
    // Anneau de cadres de portail
    for i in 0..12 {
        let ang = i as f32 * std::f32::consts::TAU / 12.0;
        let fx = cx + (ang.cos() * 2.5).round() as i32;
        let fz = cz + (ang.sin() * 2.5).round() as i32;
        if fx >= 0 && fz >= 0 && fx < CHUNK_SIZE && fz < CHUNK_SIZE {
            chunk.set(fx, y0 + 1, fz, BlockId::EndPortalFrame);
        }
    }
    chunk.set(cx, y0 + 1, cz, BlockId::Chest);
}

/// Coordonnées de bloc déterministes (seed + type de structure) pour `/locate`
/// et l'œil de l'Ender : renvoie un chunk dans ±2000 chunks autour de l'origine,
/// converti en coordonnées de bloc (centre du chunk).
pub fn locate_structure(seed: u32, kind: &str) -> (i32, i32) {
    let mut h: u64 = (seed as u64) ^ 0x9E37_79B9_7F4A_7C15;
    for b in kind.as_bytes() {
        h = h.wrapping_mul(1_099_511_628_211).wrapping_add(*b as u64);
    }
    h ^= h >> 33;
    h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
    h ^= h >> 33;
    h = h.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    h ^= h >> 33;
    let cx = (h as i32).rem_euclid(4001) - 2000;
    let cz = ((h >> 32) as i32).rem_euclid(4001) - 2000;
    (cx * CHUNK_SIZE + 8, cz * CHUNK_SIZE + 8)
}

/// Pluggable generation entry used by world + future mods.
pub fn generate_chunk(chunk: &mut Chunk, seed: u32) {
    generate_chunk_dim(chunk, seed, crate::dimension::Dimension::Overworld);
}

/// Génère un chunk et renvoie d'éventuelles suggestions de spawn (kind_id, pos)
/// (ex : un blaze au cœur d'une forteresse du Nether). `World` n'étant pas
/// accessible ici (pas de dépendance vers `MobWorld`), l'appelant est
/// responsable de les injecter dans `World::pending_spawns`.
pub fn generate_chunk_dim(
    chunk: &mut Chunk,
    seed: u32,
    dim: crate::dimension::Dimension,
) -> Vec<(u8, [f32; 3])> {
    match dim {
        crate::dimension::Dimension::Nether => {
            return generate_nether_chunk(chunk, seed);
        }
        crate::dimension::Dimension::End => {
            generate_end_chunk(chunk, seed);
            return Vec::new();
        }
        crate::dimension::Dimension::Overworld => {}
    }
    let perlin = cached_perlin(seed);
    let base_x = chunk.pos.x * CHUNK_SIZE;
    let base_z = chunk.pos.z * CHUNK_SIZE;
    let sea_level = 28;

    for lx in 0..CHUNK_SIZE {
        for lz in 0..CHUNK_SIZE {
            let wx = base_x + lx;
            let wz = base_z + lz;
            let biome = biome_at(seed, wx, wz);

            let nx = wx as f64 * 0.008;
            let nz = wz as f64 * 0.008;
            let height_noise = perlin.get([nx, nz]);
            let detail = perlin.get([nx * 3.0, nz * 3.0]) * 0.25;
            let base = (height_noise + detail + 1.0) * 0.5;
            let height = height_for(biome, base);
            let (top, under) = surface_block(biome);

            for y in 0..CHUNK_HEIGHT {
                let block = if y == 0 {
                    BlockId::Bedrock
                } else if y < height - 4 {
                    BlockId::Stone
                } else if y < height - 1 {
                    under
                } else if y < height {
                    top
                } else if y <= sea_level {
                    if biome == Biome::Snow && y == sea_level {
                        BlockId::Ice
                    } else {
                        BlockId::Water
                    }
                } else {
                    BlockId::Air
                };
                chunk.set(lx, y, lz, block);
            }

            // Vegetation
            match biome {
                Biome::Forest | Biome::Jungle | Biome::Taiga if height > sea_level + 2 => {
                    let thresh = if biome == Biome::Jungle { 0.28 } else { 0.45 };
                    if perlin.get([nx * 5.0, nz * 5.0]) > thresh {
                        let tree_h = 4 + ((perlin.get([nx * 11.0, nz * 11.0]) + 1.0) * 2.0) as i32;
                        let tree_h = if biome == Biome::Jungle {
                            tree_h + 3
                        } else {
                            tree_h
                        };
                        place_tree(chunk, lx, lz, height, tree_h);
                    }
                }
                Biome::Badlands if height > sea_level => {
                    if perlin.get([nx * 7.0, nz * 7.0]) > 0.75 {
                        place_cactus(chunk, lx, lz, height, 2);
                    }
                }
                Biome::Mangrove if height > sea_level => {
                    if perlin.get([nx * 5.0, nz * 5.0]) > 0.4 {
                        place_mangrove(chunk, lx, lz, height, 5);
                    }
                }
                Biome::DeepDark => {
                    // Sculk déjà en surface ; rien d'autre
                }
                Biome::Plains if height > sea_level + 2 => {
                    if perlin.get([nx * 5.0, nz * 5.0]) > 0.62 {
                        place_tree(chunk, lx, lz, height, 4);
                    }
                }
                Biome::Swamp if height > sea_level => {
                    if perlin.get([nx * 6.0, nz * 6.0]) > 0.55 {
                        place_tree(chunk, lx, lz, height, 3);
                    }
                }
                Biome::Desert if height > sea_level => {
                    if perlin.get([nx * 7.0, nz * 7.0]) > 0.7 {
                        place_cactus(chunk, lx, lz, height, 2 + (perlin.get([nx, nz]).abs() * 2.0) as i32);
                    }
                }
                Biome::Snow if height > sea_level + 2 => {
                    if perlin.get([nx * 5.0, nz * 5.0]) > 0.58 {
                        place_tree(chunk, lx, lz, height, 5);
                    }
                }
                _ => {}
            }

            // Clay near water
            if biome == Biome::Ocean || height <= sea_level + 1 {
                if chunk.get(lx, height.saturating_sub(1), lz) == BlockId::Sand
                    && perlin.get([nx * 9.0, nz * 9.0]) > 0.5
                {
                    chunk.set(lx, height.saturating_sub(1), lz, BlockId::Clay);
                }
            }
        }
    }

    carve_caves(chunk, seed, base_x, base_z);
    place_ores(chunk, seed, base_x, base_z);
    let spawns = try_structure(chunk, seed, base_x, base_z);

    // Clear dirty from generation (will remesh once)
    chunk.dirty = true;
    chunk.modified = false;
    spawns
}

fn generate_nether_chunk(chunk: &mut Chunk, seed: u32) -> Vec<(u8, [f32; 3])> {
    let perlin = cached_perlin(seed.wrapping_add(0x4E45));
    let base_x = chunk.pos.x * CHUNK_SIZE;
    let base_z = chunk.pos.z * CHUNK_SIZE;
    let ceiling = CHUNK_HEIGHT - 2;

    for lx in 0..CHUNK_SIZE {
        for lz in 0..CHUNK_SIZE {
            let wx = base_x + lx;
            let wz = base_z + lz;
            let n = perlin.get([wx as f64 * 0.03, wz as f64 * 0.03]);
            let floor_h = (28.0 + n * 18.0) as i32;
            let roof = (ceiling as f64 - 8.0 - n.abs() * 10.0) as i32;

            for y in 0..CHUNK_HEIGHT {
                let block = if y == 0 || y >= ceiling {
                    BlockId::Bedrock
                } else if y < floor_h {
                    // Débris antiques rares (basse altitude)
                    let h = ((wx.wrapping_mul(374761393) ^ wz.wrapping_mul(668265263) ^ y.wrapping_mul(1274126177) ^ seed as i32) as u32)
                        .wrapping_mul(1103515245);
                    if y > 8 && y < 22 && h % 180 == 0 {
                        BlockId::AncientDebris
                    } else {
                        BlockId::Netherrack
                    }
                } else if y > roof {
                    BlockId::Netherrack
                } else if y < floor_h + 2 && n > 0.35 {
                    BlockId::Lava
                } else if y > 40 && y < 70 && perlin.get([wx as f64 * 0.08, y as f64 * 0.08, wz as f64 * 0.08]) > 0.72 {
                    BlockId::Glowstone
                } else {
                    BlockId::Air
                };
                chunk.set(lx, y, lz, block);
            }
        }
    }
    let spawns = try_nether_fortress(chunk, seed, base_x, base_z);
    try_bastion(chunk, seed, base_x, base_z);
    chunk.dirty = true;
    chunk.modified = false;
    spawns
}

fn try_bastion(chunk: &mut Chunk, seed: u32, base_x: i32, base_z: i32) {
    let n = cached_perlin(seed.wrapping_add(888));
    let cx = CHUNK_SIZE / 2;
    let cz = CHUNK_SIZE / 2;
    let wx = base_x + cx;
    let wz = base_z + cz;
    if n.get([wx as f64 * 0.025, wz as f64 * 0.025]) < 0.82 {
        return;
    }
    let y0 = 40;
    for dx in -4i32..=4 {
        for dz in -4i32..=4 {
            for dy in 0..8 {
                let wall = dx.abs() == 4 || dz.abs() == 4 || dy == 0 || dy == 7;
                let x = cx + dx;
                let z = cz + dz;
                if !(0..CHUNK_SIZE).contains(&x) || !(0..CHUNK_SIZE).contains(&z) {
                    continue;
                }
                chunk.set(
                    x,
                    y0 + dy,
                    z,
                    if wall {
                        BlockId::Blackstone
                    } else {
                        BlockId::Air
                    },
                );
            }
        }
    }
    chunk.set(cx, y0 + 1, cz, BlockId::Chest);
    chunk.set(cx + 2, y0 + 1, cz, BlockId::GoldBlock);
}

fn try_nether_fortress(chunk: &mut Chunk, seed: u32, base_x: i32, base_z: i32) -> Vec<(u8, [f32; 3])> {
    let n = cached_perlin(seed.wrapping_add(777));
    let cx = CHUNK_SIZE / 2;
    let cz = CHUNK_SIZE / 2;
    let wx = base_x + cx;
    let wz = base_z + cz;
    if n.get([wx as f64 * 0.02, wz as f64 * 0.02]) < 0.75 {
        return Vec::new();
    }
    let y0 = 48;
    for dx in -6..=6 {
        for dz in -1..=1 {
            let x = cx + dx;
            let z = cz + dz;
            if !(0..CHUNK_SIZE).contains(&x) || !(0..CHUNK_SIZE).contains(&z) {
                continue;
            }
            chunk.set(x, y0, z, BlockId::NetherBricks);
            chunk.set(x, y0 + 4, z, BlockId::NetherBricks);
            if dz.abs() == 1 || dx.abs() == 6 {
                for h in 1..4 {
                    chunk.set(x, y0 + h, z, BlockId::NetherBricks);
                }
            } else {
                for h in 1..4 {
                    chunk.set(x, y0 + h, z, BlockId::Air);
                }
            }
        }
    }
    for dz in -6..=6 {
        for dx in -1..=1 {
            let x = cx + dx;
            let z = cz + dz;
            if !(0..CHUNK_SIZE).contains(&x) || !(0..CHUNK_SIZE).contains(&z) {
                continue;
            }
            chunk.set(x, y0, z, BlockId::NetherBricks);
            chunk.set(x, y0 + 4, z, BlockId::NetherBricks);
            if dx.abs() == 1 {
                for h in 1..4 {
                    chunk.set(x, y0 + h, z, BlockId::NetherBricks);
                }
            }
        }
    }
    // Suggestion de spawn : un blaze au cœur de la forteresse (drainé par
    // `World::pending_spawns` → `MobWorld` côté app).
    vec![(
        crate::mobs::MobKind::Blaze.as_u8(),
        [wx as f32 + 0.5, y0 as f32 + 2.0, wz as f32 + 0.5],
    )]
}

fn generate_end_chunk(chunk: &mut Chunk, seed: u32) {
    let perlin = cached_perlin(seed.wrapping_add(0x454E));
    let base_x = chunk.pos.x * CHUNK_SIZE;
    let base_z = chunk.pos.z * CHUNK_SIZE;
    let island = chunk.pos.x.abs() < 2 && chunk.pos.z.abs() < 2;

    for lx in 0..CHUNK_SIZE {
        for lz in 0..CHUNK_SIZE {
            let wx = base_x + lx;
            let wz = base_z + lz;
            let dist = ((wx as f64).hypot(wz as f64)).max(0.1);
            let n = perlin.get([wx as f64 * 0.04, wz as f64 * 0.04]);
            let surface = if island {
                (55.0 + n * 8.0 - dist * 0.15) as i32
            } else if dist < 120.0 && n > 0.35 {
                (50.0 + n * 12.0) as i32
            } else {
                0
            };

            for y in 0..CHUNK_HEIGHT {
                let block = if surface <= 0 {
                    BlockId::Air
                } else if y < surface {
                    BlockId::EndStone
                } else {
                    BlockId::Air
                };
                chunk.set(lx, y, lz, block);
            }
            if chunk.pos.x == 0 && chunk.pos.z == 0 && lx == CHUNK_SIZE / 2 && lz == CHUNK_SIZE / 2 {
                chunk.set(lx, 56, lz, BlockId::EndPortal);
            }
        }
    }
    // Cité de l'End (tour de spawn)
    try_end_city(chunk, seed, base_x, base_z);
    chunk.dirty = true;
    chunk.modified = false;
}

fn try_end_city(chunk: &mut Chunk, seed: u32, base_x: i32, base_z: i32) {
    let n = cached_perlin(seed.wrapping_add(999));
    let cx = CHUNK_SIZE / 2;
    let cz = CHUNK_SIZE / 2;
    let wx = base_x + cx;
    let wz = base_z + cz;
    let dist = (wx as f64).hypot(wz as f64);
    if dist < 40.0 || dist > 100.0 {
        return;
    }
    if n.get([wx as f64 * 0.05, wz as f64 * 0.05]) < 0.7 {
        return;
    }
    // Trouver surface
    let mut y0 = 0;
    for y in (1..CHUNK_HEIGHT - 20).rev() {
        if chunk.get(cx, y, cz).is_solid() {
            y0 = y + 1;
            break;
        }
    }
    if y0 < 10 {
        return;
    }
    for dy in 0..12 {
        for dx in -2i32..=2 {
            for dz in -2i32..=2 {
                let wall = dx.abs() == 2 || dz.abs() == 2;
                let x = cx + dx;
                let z = cz + dz;
                if !(0..CHUNK_SIZE).contains(&x) || !(0..CHUNK_SIZE).contains(&z) {
                    continue;
                }
                if wall || dy == 0 || dy == 11 {
                    chunk.set(x, y0 + dy, z, BlockId::Purpur);
                } else {
                    chunk.set(x, y0 + dy, z, BlockId::Air);
                }
            }
        }
    }
    chunk.set(cx, y0 + 1, cz, BlockId::Chest);
    // Marqueur élytra : coffre déjà là ; le loot sera rempli à l'ouverture
}
