//! Dimensions Overworld / Nether + portails.

use crate::block::BlockId;
use crate::world::World;
use glam::IVec3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Dimension {
    #[default]
    Overworld,
    Nether,
    End,
}

impl Dimension {
    pub fn name(self) -> &'static str {
        match self {
            Self::Overworld => "Overworld",
            Self::Nether => "Nether",
            Self::End => "End",
        }
    }

    /// Seed de génération dérivé.
    pub fn world_seed(self, base: u32) -> u32 {
        match self {
            Self::Overworld => base,
            Self::Nether => base.wrapping_mul(31).wrapping_add(0x4E45_5448), // "NETH"
            Self::End => base.wrapping_mul(17).wrapping_add(0x454E_4421), // "END!"
        }
    }

    /// Conversion coordonnées Overworld ↔ Nether (×8). End 1:1 depuis Overworld.
    pub fn to_other(self, pos: glam::Vec3) -> glam::Vec3 {
        match self {
            Self::Overworld => glam::Vec3::new(pos.x / 8.0, pos.y.clamp(32.0, 100.0), pos.z / 8.0),
            Self::Nether => glam::Vec3::new(pos.x * 8.0, pos.y.clamp(40.0, 100.0), pos.z * 8.0),
            Self::End => glam::Vec3::new(0.0, 64.0, 0.0),
        }
    }

    pub fn other(self) -> Self {
        match self {
            Self::Overworld => Self::Nether,
            Self::Nether => Self::Overworld,
            Self::End => Self::Overworld,
        }
    }

    /// Identifiant réseau (0 overworld, 1 nether, 2 end).
    pub fn as_u8(self) -> u8 {
        match self {
            Self::Overworld => 0,
            Self::Nether => 1,
            Self::End => 2,
        }
    }

    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Nether,
            2 => Self::End,
            _ => Self::Overworld,
        }
    }
}

/// Remplit un cadre de portail obsidienne (2×3 intérieur) si valide, ou allume le feu.
pub fn try_light_portal(world: &mut World, x: i32, y: i32, z: i32) -> bool {
    // Cherche un cadre X ou Z autour du point cliqué
    if try_frame_x(world, x, y, z) || try_frame_z(world, x, y, z) {
        return true;
    }
    // Sinon place juste du feu
    if world.get_block(x, y, z) == BlockId::Air {
        world.set_block(x, y, z, BlockId::Fire);
        world.mark_neighbors_dirty(x, y, z);
        world.mark_light_dirty(x, y, z);
        return true;
    }
    false
}

fn is_obsidian(world: &World, x: i32, y: i32, z: i32) -> bool {
    world.get_block(x, y, z) == BlockId::Obsidian
}

fn try_frame_x(world: &mut World, cx: i32, cy: i32, cz: i32) -> bool {
    // Cadre dans le plan X (largeur selon X), profondeur Z fixe
    for ox in -2..=0 {
        for oy in -3..=0 {
            let x0 = cx + ox;
            let y0 = cy + oy;
            if frame_valid_x(world, x0, y0, cz) {
                fill_portal_x(world, x0, y0, cz);
                return true;
            }
        }
    }
    false
}

fn try_frame_z(world: &mut World, cx: i32, cy: i32, cz: i32) -> bool {
    for oz in -2..=0 {
        for oy in -3..=0 {
            let z0 = cz + oz;
            let y0 = cy + oy;
            if frame_valid_z(world, cx, y0, z0) {
                fill_portal_z(world, cx, y0, z0);
                return true;
            }
        }
    }
    false
}

/// Cadre 4×5 obsidienne, intérieur 2×3 vide — axes X/Y, Z fixe.
fn frame_valid_x(world: &World, x0: i32, y0: i32, z: i32) -> bool {
    // coins / montants
    for dy in 0..=4 {
        if !is_obsidian(world, x0, y0 + dy, z) || !is_obsidian(world, x0 + 3, y0 + dy, z) {
            return false;
        }
    }
    for dx in 1..=2 {
        if !is_obsidian(world, x0 + dx, y0, z) || !is_obsidian(world, x0 + dx, y0 + 4, z) {
            return false;
        }
    }
    // intérieur air
    for dy in 1..=3 {
        for dx in 1..=2 {
            let b = world.get_block(x0 + dx, y0 + dy, z);
            if b != BlockId::Air && b != BlockId::Fire && b != BlockId::NetherPortal {
                return false;
            }
        }
    }
    true
}

fn frame_valid_z(world: &World, x: i32, y0: i32, z0: i32) -> bool {
    for dy in 0..=4 {
        if !is_obsidian(world, x, y0 + dy, z0) || !is_obsidian(world, x, y0 + dy, z0 + 3) {
            return false;
        }
    }
    for dz in 1..=2 {
        if !is_obsidian(world, x, y0, z0 + dz) || !is_obsidian(world, x, y0 + 4, z0 + dz) {
            return false;
        }
    }
    for dy in 1..=3 {
        for dz in 1..=2 {
            let b = world.get_block(x, y0 + dy, z0 + dz);
            if b != BlockId::Air && b != BlockId::Fire && b != BlockId::NetherPortal {
                return false;
            }
        }
    }
    true
}

fn fill_portal_x(world: &mut World, x0: i32, y0: i32, z: i32) {
    for dy in 1..=3 {
        for dx in 1..=2 {
            world.set_block(x0 + dx, y0 + dy, z, BlockId::NetherPortal);
            world.mark_neighbors_dirty(x0 + dx, y0 + dy, z);
            world.mark_light_dirty(x0 + dx, y0 + dy, z);
        }
    }
}

fn fill_portal_z(world: &mut World, x: i32, y0: i32, z0: i32) {
    for dy in 1..=3 {
        for dz in 1..=2 {
            world.set_block(x, y0 + dy, z0 + dz, BlockId::NetherPortal);
            world.mark_neighbors_dirty(x, y0 + dy, z0 + dz);
            world.mark_light_dirty(x, y0 + dy, z0 + dz);
        }
    }
}

/// Joueur dans un bloc portail ?
pub fn standing_in_portal(world: &World, feet: glam::Vec3) -> bool {
    let p = IVec3::new(feet.x.floor() as i32, feet.y.floor() as i32, feet.z.floor() as i32);
    matches!(
        world.get_block(p.x, p.y, p.z),
        BlockId::NetherPortal
    ) || matches!(
        world.get_block(p.x, p.y + 1, p.z),
        BlockId::NetherPortal
    )
}
