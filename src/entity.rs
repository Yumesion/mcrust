use crate::item::{ItemId, ItemStack};
use crate::mobs::MobWorld;
use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ItemDrop {
    pub position: Vec3,
    pub stack: ItemStack,
    pub age: f32,
    pub velocity: Vec3,
}

impl ItemDrop {
    pub fn new(position: Vec3, id: ItemId, count: u8) -> Self {
        Self {
            position,
            stack: ItemStack::new(id, count),
            age: 0.0,
            velocity: Vec3::new(0.0, 2.0, 0.0),
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.age += dt;
        self.velocity.y -= 18.0 * dt;
        self.position += self.velocity * dt;
        if self.position.y < 1.0 {
            self.position.y = 1.0;
            self.velocity = Vec3::ZERO;
        }
    }
}

#[derive(Clone, Debug)]
pub struct Projectile {
    pub position: Vec3,
    pub velocity: Vec3,
    pub age: f32,
    pub damage: f32,
}

impl Projectile {
    pub fn arrow(origin: Vec3, direction: Vec3, damage: f32) -> Self {
        Self {
            position: origin,
            velocity: direction.normalize_or_zero() * 42.0,
            age: 0.0,
            damage,
        }
    }
}

#[derive(Default)]
pub struct EntityWorld {
    pub drops: Vec<ItemDrop>,
    pub projectiles: Vec<Projectile>,
}

impl EntityWorld {
    pub fn spawn_drop(&mut self, pos: Vec3, id: ItemId, count: u8) {
        if id != ItemId::Air && count > 0 {
            self.drops
                .push(ItemDrop::new(pos + Vec3::new(0.5, 0.5, 0.5), id, count));
        }
    }

    pub fn spawn_arrow(&mut self, origin: Vec3, direction: Vec3, damage: f32) {
        self.projectiles
            .push(Projectile::arrow(origin, direction, damage));
    }

    pub fn update(&mut self, dt: f32) {
        for d in &mut self.drops {
            d.update(dt);
        }
        self.drops.retain(|d| d.age < 300.0);

        for p in &mut self.projectiles {
            p.age += dt;
            p.velocity.y -= 12.0 * dt;
            p.position += p.velocity * dt;
        }
        self.projectiles.retain(|p| p.age < 5.0 && p.position.y > 0.0);
    }

    /// Applique les flèches sur le joueur (dégâts).
    pub fn collide_player(&mut self, player_pos: Vec3) -> f32 {
        let mut dmg = 0.0f32;
        self.projectiles.retain(|p| {
            // Ignore flèches fraîchement tirées (évite auto-hit)
            if p.age < 0.25 {
                return true;
            }
            if p.position.distance(player_pos) < 1.0 {
                dmg += p.damage;
                false
            } else {
                true
            }
        });
        dmg
    }

    /// Applique les flèches sur les mobs ; retourne drops éventuels.
    pub fn collide_arrows(&mut self, mobs: &mut MobWorld) -> Vec<(Vec3, ItemId, u8)> {
        let mut drops = Vec::new();
        let mut keep = Vec::new();
        for p in self.projectiles.drain(..) {
            let mut hit = false;
            for m in &mut mobs.mobs {
                let center = m.position + Vec3::Y * 0.9 * m.scale();
                if p.position.distance(center) < 1.1 {
                    m.health -= p.damage;
                    m.hurt_cd = 0.3;
                    hit = true;
                    if m.health <= 0.0 {
                        let (id, n) = m.kind.drop();
                        drops.push((m.position, id, n));
                    }
                    break;
                }
            }
            if !hit {
                keep.push(p);
            }
        }
        mobs.mobs.retain(|m| m.health > 0.0);
        self.projectiles = keep;
        drops
    }

    pub fn try_pickup<F>(&mut self, player_pos: Vec3, mut add: F)
    where
        F: FnMut(ItemId, u8) -> u8,
    {
        self.drops.retain_mut(|d| {
            if d.position.distance(player_pos) < 1.5 {
                let left = add(d.stack.id, d.stack.count);
                if left == 0 {
                    return false;
                }
                d.stack.count = left;
            }
            true
        });
    }
}
