use crate::block::BlockId;
use crate::entity::EntityWorld;
use crate::item::ItemId;
use crate::player::Player;
use crate::world::World;
use glam::{IVec3, Vec3};

#[derive(Clone, Copy, Debug)]
pub struct RaycastHit {
    pub block_pos: IVec3,
    pub place_pos: IVec3,
    pub face_normal: IVec3,
}

pub fn raycast(world: &World, origin: Vec3, direction: Vec3, max_dist: f32) -> Option<RaycastHit> {
    let dir = direction.normalize();
    let mut t = 0.0;
    let mut current = origin.floor().as_ivec3();
    let step = IVec3::new(
        if dir.x > 0.0 { 1 } else { -1 },
        if dir.y > 0.0 { 1 } else { -1 },
        if dir.z > 0.0 { 1 } else { -1 },
    );
    let t_delta = Vec3::new(
        if dir.x.abs() < 1e-6 {
            f32::INFINITY
        } else {
            (step.x as f32 / dir.x).abs()
        },
        if dir.y.abs() < 1e-6 {
            f32::INFINITY
        } else {
            (step.y as f32 / dir.y).abs()
        },
        if dir.z.abs() < 1e-6 {
            f32::INFINITY
        } else {
            (step.z as f32 / dir.z).abs()
        },
    );
    let mut t_max = Vec3::new(
        if step.x > 0 {
            (current.x as f32 + 1.0 - origin.x) / dir.x
        } else {
            (origin.x - current.x as f32) / -dir.x
        },
        if step.y > 0 {
            (current.y as f32 + 1.0 - origin.y) / dir.y
        } else {
            (origin.y - current.y as f32) / -dir.y
        },
        if step.z > 0 {
            (current.z as f32 + 1.0 - origin.z) / dir.z
        } else {
            (origin.z - current.z as f32) / -dir.z
        },
    );

    let mut last_air = current;

    while t <= max_dist {
        let block = world.get_block(current.x, current.y, current.z);
        if block.is_solid() {
            let face_normal = current - last_air;
            return Some(RaycastHit {
                block_pos: current,
                place_pos: last_air,
                face_normal,
            });
        }
        last_air = current;

        if t_max.x < t_max.y {
            if t_max.x < t_max.z {
                current.x += step.x;
                t = t_max.x;
                t_max.x += t_delta.x;
            } else {
                current.z += step.z;
                t = t_max.z;
                t_max.z += t_delta.z;
            }
        } else if t_max.y < t_max.z {
            current.y += step.y;
            t = t_max.y;
            t_max.y += t_delta.y;
        } else {
            current.z += step.z;
            t = t_max.z;
            t_max.z += t_delta.z;
        }
    }

    None
}

pub fn aabb_intersects_blocks(world: &World, min: Vec3, max: Vec3) -> bool {
    let min_i = min.floor().as_ivec3();
    let max_i = max.ceil().as_ivec3();
    for x in min_i.x..=max_i.x {
        for y in min_i.y..=max_i.y {
            for z in min_i.z..=max_i.z {
                let b = world.get_block(x, y, z);
                if !b.is_solid() {
                    continue;
                }
                if b.is_slab() {
                    let smin = Vec3::new(x as f32, y as f32, z as f32);
                    let smax = Vec3::new(x as f32 + 1.0, y as f32 + 0.5, z as f32 + 1.0);
                    if min.x < smax.x
                        && max.x > smin.x
                        && min.y < smax.y
                        && max.y > smin.y
                        && min.z < smax.z
                        && max.z > smin.z
                    {
                        return true;
                    }
                } else {
                    return true;
                }
            }
        }
    }
    false
}

pub fn break_block(
    world: &mut World,
    entities: &mut EntityWorld,
    hit: RaycastHit,
    player: &mut Player,
    creative: bool,
) {
    let block = world.get_block(hit.block_pos.x, hit.block_pos.y, hit.block_pos.z);
    if block == BlockId::Air || block == BlockId::Bedrock {
        return;
    }
    if !creative {
        match block {
            BlockId::WheatCrop3 => {
                entities.spawn_drop(hit.block_pos.as_vec3(), ItemId::Wheat, 1);
                entities.spawn_drop(hit.block_pos.as_vec3(), ItemId::Seeds, 2);
            }
            BlockId::WheatCrop0 | BlockId::WheatCrop1 | BlockId::WheatCrop2 => {
                entities.spawn_drop(hit.block_pos.as_vec3(), ItemId::Seeds, 1);
            }
            BlockId::CarrotCrop3 => {
                entities.spawn_drop(hit.block_pos.as_vec3(), ItemId::Carrot, 3);
            }
            BlockId::CarrotCrop0 | BlockId::CarrotCrop1 | BlockId::CarrotCrop2 => {
                entities.spawn_drop(hit.block_pos.as_vec3(), ItemId::Carrot, 1);
            }
            BlockId::PotatoCrop3 => {
                entities.spawn_drop(hit.block_pos.as_vec3(), ItemId::Potato, 3);
            }
            BlockId::PotatoCrop0 | BlockId::PotatoCrop1 | BlockId::PotatoCrop2 => {
                entities.spawn_drop(hit.block_pos.as_vec3(), ItemId::Potato, 1);
            }
            BlockId::SugarCane => {
                entities.spawn_drop(hit.block_pos.as_vec3(), ItemId::SugarCane, 1);
            }
            BlockId::PumpkinStem0
            | BlockId::PumpkinStem1
            | BlockId::PumpkinStem2
            | BlockId::PumpkinStem3 => {
                entities.spawn_drop(hit.block_pos.as_vec3(), ItemId::PumpkinSeeds, 1);
            }
            BlockId::MelonStem0
            | BlockId::MelonStem1
            | BlockId::MelonStem2
            | BlockId::MelonStem3 => {
                entities.spawn_drop(hit.block_pos.as_vec3(), ItemId::MelonSeeds, 1);
            }
            BlockId::Pumpkin => {
                entities.spawn_drop(hit.block_pos.as_vec3(), ItemId::Pumpkin, 1);
                entities.spawn_drop(hit.block_pos.as_vec3(), ItemId::PumpkinSeeds, 2);
            }
            BlockId::Melon => {
                entities.spawn_drop(hit.block_pos.as_vec3(), ItemId::Melon, 1);
                entities.spawn_drop(hit.block_pos.as_vec3(), ItemId::MelonSeeds, 2);
            }
            BlockId::Grass => {
                entities.spawn_drop(hit.block_pos.as_vec3(), ItemId::Dirt, 1);
                let h = (hit.block_pos.x.wrapping_mul(31)
                    ^ hit.block_pos.z.wrapping_mul(17)
                    ^ hit.block_pos.y)
                    .unsigned_abs();
                if h % 5 == 0 {
                    entities.spawn_drop(hit.block_pos.as_vec3(), ItemId::Seeds, 1);
                }
            }
            BlockId::Gravel => {
                let h = (hit.block_pos.x ^ hit.block_pos.z).unsigned_abs();
                if h % 4 == 0 {
                    entities.spawn_drop(hit.block_pos.as_vec3(), ItemId::Flint, 1);
                } else {
                    entities.spawn_drop(hit.block_pos.as_vec3(), ItemId::Gravel, 1);
                }
            }
            BlockId::Glowstone => {
                entities.spawn_drop(hit.block_pos.as_vec3(), ItemId::GlowstoneDust, 3);
            }
            BlockId::Netherrack => {
                entities.spawn_drop(hit.block_pos.as_vec3(), ItemId::Netherrack, 1);
            }
            BlockId::TNT => {
                entities.spawn_drop(hit.block_pos.as_vec3(), ItemId::TNT, 1);
            }
            BlockId::Fire | BlockId::NetherPortal => {}
            _ => {
                if let Some(drop) = ItemId::from_block(block) {
                    entities.spawn_drop(hit.block_pos.as_vec3(), drop, 1);
                }
            }
        }
    }
    world.set_block(hit.block_pos.x, hit.block_pos.y, hit.block_pos.z, BlockId::Air);
    world.mark_neighbors_dirty(hit.block_pos.x, hit.block_pos.y, hit.block_pos.z);
    if matches!(block, BlockId::Piston | BlockId::StickyPiston) {
        world
            .piston_facing
            .remove(&(hit.block_pos.x, hit.block_pos.y, hit.block_pos.z));
    }
    if !creative {
        player.inventory.damage_selected_tool();
    }
}

pub fn place_block(world: &mut World, hit: RaycastHit, block: BlockId) {
    let p = hit.place_pos;
    if world.get_block(p.x, p.y, p.z) == BlockId::Air {
        world.set_block(p.x, p.y, p.z, block);
        world.mark_neighbors_dirty(p.x, p.y, p.z);
        if block.light_emission() > 0.0 {
            world.mark_light_dirty(p.x, p.y, p.z);
        }
    }
}
