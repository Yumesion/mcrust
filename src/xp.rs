//! Expérience (orbes XP) — barre de niveaux style Minecraft.

use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct XpOrb {
    pub position: Vec3,
    pub amount: f32,
    pub age: f32,
    pub velocity: Vec3,
}

impl XpOrb {
    pub fn new(pos: Vec3, amount: f32) -> Self {
        Self {
            position: pos + Vec3::new(0.5, 0.5, 0.5),
            amount: amount.max(1.0),
            age: 0.0,
            velocity: Vec3::new(0.0, 2.5, 0.0),
        }
    }
}

#[derive(Default)]
pub struct XpWorld {
    pub orbs: Vec<XpOrb>,
}

impl XpWorld {
    pub fn spawn(&mut self, pos: Vec3, amount: f32) {
        if amount > 0.0 {
            self.orbs.push(XpOrb::new(pos, amount));
        }
    }

    pub fn update(&mut self, dt: f32, player_pos: Vec3, add_xp: &mut dyn FnMut(f32)) {
        for o in &mut self.orbs {
            o.age += dt;
            o.velocity.y -= 14.0 * dt;
            // Attraction joueur
            let to = player_pos - o.position;
            if to.length() < 8.0 {
                o.velocity += to.normalize_or_zero() * 18.0 * dt;
            }
            o.position += o.velocity * dt;
            if o.position.y < 1.0 {
                o.position.y = 1.0;
                o.velocity.y = 0.0;
            }
        }
        self.orbs.retain_mut(|o| {
            if o.position.distance(player_pos) < 1.4 {
                add_xp(o.amount);
                return false;
            }
            o.age < 120.0
        });
    }
}

/// XP total pour atteindre le niveau `level` (formule vanilla simplifiée).
pub fn xp_for_level(level: u32) -> f32 {
    match level {
        0 => 0.0,
        1..=15 => {
            let l = level as f32;
            l * l + 6.0 * l
        }
        16..=30 => {
            let l = level as f32;
            2.5 * l * l - 40.5 * l + 360.0
        }
        _ => {
            let l = level as f32;
            4.5 * l * l - 162.5 * l + 2220.0
        }
    }
}

pub fn level_from_total_xp(total: f32) -> (u32, f32) {
    let mut level = 0u32;
    while level < 100 && xp_for_level(level + 1) <= total {
        level += 1;
    }
    let cur = xp_for_level(level);
    let next = xp_for_level(level + 1);
    let progress = if next > cur {
        ((total - cur) / (next - cur)).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (level, progress)
}
