//! Pistons & hoppers (logique simplifiée).

use crate::block::BlockId;
use crate::item::ItemStack;
use crate::world::World;

fn immovable(b: BlockId) -> bool {
    matches!(
        b,
        BlockId::Air
            | BlockId::Bedrock
            | BlockId::Obsidian
            | BlockId::Spawner
            | BlockId::Piston
            | BlockId::StickyPiston
            | BlockId::EndPortal
            | BlockId::EndPortalFrame
            | BlockId::EndPortalFrameFilled
            | BlockId::NetherPortal
    )
}

/// Active/désactive les pistons adjacents à un levier.
pub fn toggle_pistons(world: &mut World, lx: i32, ly: i32, lz: i32, power_on: bool) {
    for (dx, dy, dz) in [
        (1, 0, 0),
        (-1, 0, 0),
        (0, 1, 0),
        (0, -1, 0),
        (0, 0, 1),
        (0, 0, -1),
    ] {
        let px = lx + dx;
        let py = ly + dy;
        let pz = lz + dz;
        let b = world.get_block(px, py, pz);
        let sticky = matches!(b, BlockId::StickyPiston);
        if b != BlockId::Piston && !sticky {
            continue;
        }
        // Direction de poussée : opposée au levier (loin du levier)
        let fx = dx;
        let fy = dy;
        let fz = dz;
        let front = (px + fx, py + fy, pz + fz);
        let beyond = (px + fx * 2, py + fy * 2, pz + fz * 2);
        if power_on {
            let moving = world.get_block(front.0, front.1, front.2);
            if immovable(moving) {
                continue;
            }
            let dest = world.get_block(beyond.0, beyond.1, beyond.2);
            if dest != BlockId::Air && !dest.is_fluid() {
                continue;
            }
            // Déplacer le bloc
            world.set_block(beyond.0, beyond.1, beyond.2, moving);
            world.set_block(front.0, front.1, front.2, BlockId::Air);
            world.mark_neighbors_dirty(front.0, front.1, front.2);
            world.mark_neighbors_dirty(beyond.0, beyond.1, beyond.2);
            // Suivre le coffre si besoin
            if moving == BlockId::Chest {
                if let Some(slots) = world.chests.remove(&(front.0, front.1, front.2)) {
                    world.chests.insert((beyond.0, beyond.1, beyond.2), slots);
                }
            }
        } else if sticky {
            let pull = world.get_block(beyond.0, beyond.1, beyond.2);
            if immovable(pull) || pull == BlockId::Air {
                continue;
            }
            let front_b = world.get_block(front.0, front.1, front.2);
            if front_b != BlockId::Air && !front_b.is_fluid() {
                continue;
            }
            world.set_block(front.0, front.1, front.2, pull);
            world.set_block(beyond.0, beyond.1, beyond.2, BlockId::Air);
            world.mark_neighbors_dirty(front.0, front.1, front.2);
            world.mark_neighbors_dirty(beyond.0, beyond.1, beyond.2);
            if pull == BlockId::Chest {
                if let Some(slots) = world.chests.remove(&(beyond.0, beyond.1, beyond.2)) {
                    world.chests.insert((front.0, front.1, front.2), slots);
                }
            }
        }
    }
}

/// Transfert 1 item d'un coffre au-dessus vers un coffre en-dessous via hoppers proches.
pub fn tick_hoppers(world: &mut World, cx: i32, cy: i32, cz: i32, radius: i32) {
    for dx in -radius..=radius {
        for dy in -2..=2 {
            for dz in -radius..=radius {
                let x = cx + dx;
                let y = cy + dy;
                let z = cz + dz;
                if world.get_block(x, y, z) != BlockId::Hopper {
                    continue;
                }
                let above = (x, y + 1, z);
                let below = (x, y - 1, z);
                if world.get_block(above.0, above.1, above.2) != BlockId::Chest {
                    continue;
                }
                if world.get_block(below.0, below.1, below.2) != BlockId::Chest {
                    continue;
                }
                // Extraire un item du coffre du haut
                let mut moved: Option<ItemStack> = None;
                {
                    let top = world.chest_slots(above.0, above.1, above.2);
                    for slot in top.iter_mut() {
                        if !slot.is_empty() {
                            moved = Some(ItemStack::new(slot.id, 1));
                            slot.count -= 1;
                            if slot.count == 0 {
                                *slot = ItemStack::empty();
                            }
                            break;
                        }
                    }
                }
                if let Some(stack) = moved {
                    let bot = world.chest_slots(below.0, below.1, below.2);
                    // Chercher stack similaire ou slot vide
                    let mut placed = false;
                    for slot in bot.iter_mut() {
                        if slot.id == stack.id && slot.count < 64 {
                            slot.count += 1;
                            placed = true;
                            break;
                        }
                    }
                    if !placed {
                        for slot in bot.iter_mut() {
                            if slot.is_empty() {
                                *slot = stack;
                                placed = true;
                                break;
                            }
                        }
                    }
                    if !placed {
                        // Remettre dans le haut
                        let top = world.chest_slots(above.0, above.1, above.2);
                        for slot in top.iter_mut() {
                            if slot.is_empty() {
                                *slot = stack;
                                break;
                            }
                        }
                    }
                }
            }
        }
    }
}
