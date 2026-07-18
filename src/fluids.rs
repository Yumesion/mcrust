//! Écoulement simplifié eau / lave + formation d’obsidienne.

use crate::block::BlockId;
use crate::world::World;

/// Tick fluides autour du joueur (rayon limité pour perf).
pub fn tick_fluids(world: &mut World, cx: i32, cy: i32, cz: i32, radius: i32) {
    let mut updates: Vec<(i32, i32, i32, BlockId)> = Vec::new();
    let r = radius.min(8);
    // Cap de mises à jour / tick pour éviter les cascades coûteuses
    const MAX_UPDATES: usize = 48;

    'scan: for dy in -r..=r {
        for dz in -r..=r {
            for dx in -r..=r {
                if updates.len() >= MAX_UPDATES {
                    break 'scan;
                }
                let x = cx + dx;
                let y = cy + dy;
                let z = cz + dz;
                if y <= 0 || y >= 120 {
                    continue;
                }
                let b = world.get_block(x, y, z);
                if b != BlockId::Water && b != BlockId::Lava {
                    continue;
                }

                // Tombe vers le bas
                let below = world.get_block(x, y - 1, z);
                if below == BlockId::Air {
                    updates.push((x, y - 1, z, b));
                    continue;
                }
                // Eau + lave → obsidienne / pierre
                if b == BlockId::Water && below == BlockId::Lava {
                    updates.push((x, y - 1, z, BlockId::Obsidian));
                    continue;
                }
                if b == BlockId::Lava && below == BlockId::Water {
                    updates.push((x, y - 1, z, BlockId::Cobblestone));
                    continue;
                }

                // Propagation latérale (1 case) si support solide
                if below.is_solid() && !below.is_fluid() {
                    for (ox, oz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        if updates.len() >= MAX_UPDATES {
                            break 'scan;
                        }
                        let nx = x + ox;
                        let nz = z + oz;
                        let nb = world.get_block(nx, y, nz);
                        if nb == BlockId::Air {
                            let under = world.get_block(nx, y - 1, nz);
                            if under.is_solid() || under.is_fluid() {
                                updates.push((nx, y, nz, b));
                            }
                        } else if b == BlockId::Water && nb == BlockId::Lava {
                            updates.push((nx, y, nz, BlockId::Obsidian));
                        } else if b == BlockId::Lava && nb == BlockId::Water {
                            updates.push((nx, y, nz, BlockId::Cobblestone));
                        }
                    }
                }
            }
        }
    }

    for (x, y, z, block) in updates {
        if world.get_block(x, y, z) == BlockId::Air
            || matches!(
                (world.get_block(x, y, z), block),
                (BlockId::Lava, BlockId::Obsidian | BlockId::Cobblestone)
                    | (BlockId::Water, BlockId::Obsidian | BlockId::Cobblestone)
            )
        {
            world.set_block(x, y, z, block);
            world.mark_neighbors_dirty(x, y, z);
            if block.light_emission() > 0.0 || block == BlockId::Obsidian {
                world.mark_light_dirty(x, y, z);
            }
        }
    }
}
