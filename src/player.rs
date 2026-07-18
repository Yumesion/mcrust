use crate::block::BlockId;
use crate::camera::Camera;
use crate::chunk::CHUNK_HEIGHT;
use crate::inventory::Inventory;
use crate::item::ItemStack;
use crate::world::World;
use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum GameMode {
    #[default]
    Survival,
    Creative,
    Adventure,
    Spectator,
}

impl GameMode {
    pub fn name(self) -> &'static str {
        match self {
            Self::Survival => "survival",
            Self::Creative => "creative",
            Self::Adventure => "adventure",
            Self::Spectator => "spectator",
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Player {
    pub camera: Camera,
    pub velocity: Vec3,
    pub on_ground: bool,
    pub height: f32,
    pub standing_height: f32,
    pub sneak_height: f32,
    pub speed: f32,
    pub sprint_multiplier: f32,
    pub sneak_multiplier: f32,
    pub flying: bool,
    pub sneaking: bool,
    pub health: f32,
    pub max_health: f32,
    pub hunger: f32,
    pub max_hunger: f32,
    pub inventory: Inventory,
    pub third_person: bool,
    pub fall_start_y: Option<f32>,
    pub mining_progress: f32,
    pub mining_target: Option<(i32, i32, i32)>,
    pub hurt_flash: f32,
    #[serde(default)]
    pub gamemode: GameMode,
    #[serde(default)]
    pub xp_total: f32,
    #[serde(default)]
    pub xp_level: u32,
    #[serde(default)]
    pub xp_progress: f32,
    #[serde(default)]
    pub attack_cooldown: f32,
    #[serde(default)]
    pub blocking: bool,
    #[serde(default)]
    pub effects: crate::effects::EffectState,
    #[serde(default)]
    pub fishing_timer: f32,
    #[serde(default)]
    pub advancements: Vec<String>,
}

impl Player {
    pub fn new(spawn: Vec3) -> Self {
        Self {
            camera: Camera::new(spawn),
            velocity: Vec3::ZERO,
            on_ground: false,
            height: 1.7,
            standing_height: 1.7,
            sneak_height: 1.5,
            speed: 5.5,
            sprint_multiplier: 1.6,
            sneak_multiplier: 0.3,
            flying: false,
            sneaking: false,
            health: 20.0,
            max_health: 20.0,
            hunger: 20.0,
            max_hunger: 20.0,
            inventory: Inventory::default(),
            third_person: false,
            fall_start_y: None,
            mining_progress: 0.0,
            mining_target: None,
            hurt_flash: 0.0,
            gamemode: GameMode::Survival,
            xp_total: 0.0,
            xp_level: 0,
            xp_progress: 0.0,
            attack_cooldown: 0.0,
            blocking: false,
            effects: crate::effects::EffectState::default(),
            fishing_timer: 0.0,
            advancements: Vec::new(),
        }
    }

    pub fn unlock(&mut self, id: &str) -> bool {
        if self.advancements.iter().any(|a| a == id) {
            return false;
        }
        self.advancements.push(id.into());
        true
    }

    pub fn add_xp(&mut self, amount: f32) {
        if amount <= 0.0 || self.is_creative() {
            return;
        }
        self.xp_total += amount;
        let (lvl, prog) = crate::xp::level_from_total_xp(self.xp_total);
        self.xp_level = lvl;
        self.xp_progress = prog;
    }

    pub fn spend_levels(&mut self, n: u32) -> bool {
        if self.is_creative() {
            return true;
        }
        if self.xp_level < n {
            return false;
        }
        self.xp_level -= n;
        self.xp_total = crate::xp::xp_for_level(self.xp_level);
        self.xp_progress = 0.0;
        true
    }

    pub fn set_gamemode(&mut self, mode: GameMode) {
        self.gamemode = mode;
        match mode {
            GameMode::Creative | GameMode::Spectator => {
                self.flying = true;
                self.health = self.max_health;
                self.hunger = self.max_hunger;
            }
            GameMode::Survival | GameMode::Adventure => {
                self.flying = false;
            }
        }
    }

    pub fn is_creative(&self) -> bool {
        self.gamemode == GameMode::Creative
    }

    pub fn can_break_blocks(&self) -> bool {
        !matches!(self.gamemode, GameMode::Adventure | GameMode::Spectator)
    }

    pub fn can_take_damage(&self) -> bool {
        !matches!(self.gamemode, GameMode::Creative | GameMode::Spectator)
    }

    pub fn take_damage(&mut self, amount: f32) -> bool {
        if !self.can_take_damage() {
            return false;
        }
        if amount <= 0.0 || self.health <= 0.0 {
            return false;
        }
        let mut amount = amount;
        if self.blocking && self.inventory.selected_stack().id == crate::item::ItemId::Shield {
            amount *= 0.25;
        }
        // Protection enchant on armor
        let prot = self
            .inventory
            .armor
            .iter()
            .filter(|a| a.enchant == 3)
            .count() as f32;
        amount *= 1.0 - 0.04 * prot;
        let armor = self.inventory.total_armor_points().min(20.0);
        let reduced = amount * (1.0 - armor * 0.04);
        self.health = (self.health - reduced.max(0.0)).max(0.0);
        self.hurt_flash = 0.4;
        self.inventory.damage_armor();
        let back = -self.camera.forward();
        self.velocity.x += back.x * 4.0;
        self.velocity.z += back.z * 4.0;
        self.velocity.y += 1.5;
        true
    }

    /// Durée de cooldown selon l'arme (secondes).
    pub fn attack_cooldown_time(&self) -> f32 {
        let id = self.inventory.selected_stack().id;
        if id.is_sword() {
            0.625
        } else if id.is_axe() {
            1.0
        } else {
            0.25
        }
    }

    pub fn set_sneaking(&mut self, sneak: bool) {
        if self.sneaking == sneak {
            return;
        }
        let old_h = self.height;
        self.sneaking = sneak;
        self.height = if sneak {
            self.sneak_height
        } else {
            self.standing_height
        };
        // Keep feet planted when height changes
        let delta = self.height - old_h;
        self.camera.position.y += delta;
    }

    pub fn selected_block(&self) -> Option<BlockId> {
        self.inventory.selected_stack().id.as_block()
    }

    pub fn selected_item(&self) -> ItemStack {
        self.inventory.selected_stack()
    }

    pub fn eye_position(&self) -> Vec3 {
        self.camera.position
    }

    pub fn feet_position(&self) -> Vec3 {
        self.camera.position - Vec3::new(0.0, self.height, 0.0)
    }

    pub fn body_position(&self) -> Vec3 {
        self.feet_position()
    }

    pub fn apply_gravity(&mut self, dt: f32) {
        if self.flying {
            self.velocity.y *= 0.85;
            return;
        }
        if !self.on_ground && self.fall_start_y.is_none() {
            self.fall_start_y = Some(self.camera.position.y);
        }
        self.velocity.y -= 24.0 * dt;
        self.velocity.y = self.velocity.y.max(-60.0);
    }

    pub fn jump(&mut self) {
        if self.flying {
            self.velocity.y = 8.0;
        } else if self.on_ground && !self.sneaking {
            self.velocity.y = 9.2;
            self.on_ground = false;
            self.fall_start_y = Some(self.camera.position.y);
        }
    }

    /// Returns true if the AABB still has solid support underneath (vanilla sneak edge).
    pub fn has_edge_support(world: &World, eye: Vec3, height: f32, half: f32) -> bool {
        let feet_y = eye.y - height;
        let check_y = (feet_y - 0.05).floor() as i32;
        let min_x = (eye.x - half).floor() as i32;
        let max_x = (eye.x + half).floor() as i32;
        let min_z = (eye.z - half).floor() as i32;
        let max_z = (eye.z + half).floor() as i32;
        for x in min_x..=max_x {
            for z in min_z..=max_z {
                if world.get_block(x, check_y, z).is_solid() {
                    return true;
                }
            }
        }
        false
    }

    pub fn move_horizontal<F>(
        &mut self,
        wish_dir: Vec3,
        dt: f32,
        world: &World,
        mut collides: F,
    ) where
        F: FnMut(Vec3, Vec3) -> bool,
    {
        if wish_dir.length_squared() < 0.001 {
            return;
        }
        let wish = wish_dir.normalize();
        let mut speed = self.speed;
        if self.sneaking {
            speed *= self.sneak_multiplier;
        }
        let delta = wish * speed * dt;
        let half = 0.3;

        for axis in [Vec3::new(delta.x, 0.0, 0.0), Vec3::new(0.0, 0.0, delta.z)] {
            if axis.length_squared() < 0.0001 {
                continue;
            }
            let new_pos = self.camera.position + axis;
            let min = new_pos - Vec3::new(half, self.height, half);
            let max = new_pos + Vec3::new(half, 0.1, half);
            if collides(min, max) {
                continue;
            }
            // Vanilla sneak: don't walk off edges
            if self.sneaking && self.on_ground && !self.flying {
                if !Self::has_edge_support(world, new_pos, self.height, half) {
                    continue;
                }
            }
            self.camera.position += axis;
        }
    }

    pub fn move_vertical<F>(&mut self, dt: f32, mut collides: F)
    where
        F: FnMut(Vec3, Vec3) -> bool,
    {
        let delta_y = self.velocity.y * dt;
        if delta_y.abs() < 0.0001 {
            return;
        }
        let new_pos = self.camera.position + Vec3::new(0.0, delta_y, 0.0);
        let min = new_pos - Vec3::new(0.3, self.height, 0.3);
        let max = new_pos + Vec3::new(0.3, 0.1, 0.3);
        if !collides(min, max) {
            self.camera.position.y += delta_y;
            self.on_ground = false;
        } else if delta_y < 0.0 {
            if let Some(start) = self.fall_start_y.take() {
                let dist = start - self.camera.position.y;
                if dist > 4.0 && !self.flying {
                    let dmg = (dist - 3.0).floor();
                    self.take_damage(dmg);
                }
            }
            self.velocity.y = 0.0;
            self.on_ground = true;
        } else {
            self.velocity.y = 0.0;
        }
    }

    pub fn clamp_to_world(&mut self) {
        self.camera.position.y = self
            .camera
            .position
            .y
            .clamp(1.0, (CHUNK_HEIGHT - 2) as f32);
    }

    pub fn tick_hunger(&mut self, dt: f32, sprinting: bool) {
        self.hurt_flash = (self.hurt_flash - dt).max(0.0);
        if self.is_creative() {
            self.health = self.max_health;
            self.hunger = self.max_hunger;
            return;
        }
        let drain = if sprinting && !self.sneaking {
            0.15
        } else if self.sneaking {
            0.01
        } else {
            0.02
        };
        self.hunger = (self.hunger - drain * dt).max(0.0);
        if self.hunger <= 0.0 {
            self.health = (self.health - 0.5 * dt).max(0.0);
        } else if self.hunger > 16.0 && self.health < self.max_health {
            self.health = (self.health + 0.5 * dt).min(self.max_health);
        }
    }

    pub fn try_eat(&mut self) -> bool {
        if self.is_creative() {
            return false;
        }
        let stack = self.inventory.selected_stack();
        if let Some((food, _)) = stack.id.food_restore() {
            if self.hunger < self.max_hunger {
                self.hunger = (self.hunger + food).min(self.max_hunger);
                self.inventory.consume_selected(1);
                return true;
            }
        }
        false
    }

    pub fn mining_speed_against(&self, block: BlockId) -> f32 {
        if self.is_creative() {
            return 100.0;
        }
        let tool = self.inventory.selected_stack();
        let mut speed = 1.0;
        if block.requires_pickaxe() {
            if tool.id.is_pickaxe() {
                speed = tool.id.tool_speed();
            } else {
                speed = 0.3;
            }
        } else if tool.id.is_axe()
            && matches!(
                block,
                BlockId::Wood | BlockId::Planks | BlockId::CraftingTable
            )
        {
            speed = tool.id.tool_speed();
        } else if tool.id.is_shovel()
            && matches!(
                block,
                BlockId::Dirt | BlockId::Grass | BlockId::Sand | BlockId::Clay | BlockId::Snow
            )
        {
            speed = tool.id.tool_speed();
        } else if tool.id.is_tool() {
            speed = tool.id.tool_speed() * 0.5 + 0.5;
        }
        let hardness = block.hardness().max(0.05);
        speed / hardness
    }
}
