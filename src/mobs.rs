//! Mobs Minecraft-like : passifs, hostiles, interactions, élevage.

use crate::chunk::Vertex;
use crate::item::ItemId;
use glam::{Mat4, Vec3};
use serde::{Deserialize, Serialize};

pub const MOB_MESH_COUNT: usize = 44;
pub const MOB_ATLAS_TILES: u32 = 8; // 8×8 = 64 couleurs

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Mob {
    pub kind: MobKind,
    pub position: Vec3,
    pub yaw: f32,
    pub health: f32,
    pub age: f32,
    pub hurt_cd: f32,
    pub attack_cd: f32,
    /// Mode amour (secondes restantes)
    pub love: f32,
    /// Bébé si > 0 (secondes jusqu'à adulte)
    pub baby: f32,
    /// Creeper : fuse 0..1
    pub fuse: f32,
    /// Domestiqué (loup / chat / cheval)
    #[serde(default)]
    pub tamed: bool,
}

impl Mob {
    pub fn new(kind: MobKind, position: Vec3, yaw: f32) -> Self {
        Self {
            kind,
            position,
            yaw,
            health: kind.max_health(),
            age: 0.0,
            hurt_cd: 0.0,
            attack_cd: 0.0,
            love: 0.0,
            baby: 0.0,
            fuse: 0.0,
            tamed: false,
        }
    }

    pub fn is_baby(&self) -> bool {
        self.baby > 0.0
    }

    pub fn scale(&self) -> f32 {
        if self.is_baby() {
            0.5
        } else {
            1.0
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum MobKind {
    // Passifs
    Cow,
    Pig,
    Sheep,
    Chicken,
    Cat,
    Rabbit,
    Horse,
    Squid,
    Bat,
    Villager,
    Cod,
    Salmon,
    Fox,
    Bee,
    Parrot,
    Turtle,
    // Neutre
    Wolf,
    IronGolem,
    PolarBear,
    Goat,
    // Hostiles
    Zombie,
    Skeleton,
    Creeper,
    Spider,
    Enderman,
    Slime,
    Witch,
    Drowned,
    Phantom,
    Blaze,
    CaveSpider,
    Husk,
    Stray,
    Pillager,
    Ghast,
    MagmaCube,
    Piglin,
    WitherSkeleton,
    Endermite,
    Shulker,
    EnderDragon,
    Guardian,
    ElderGuardian,
    Wither,
}

impl MobKind {
    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn from_u8(v: u8) -> Option<Self> {
        if v <= MobKind::Wither as u8 {
            // Safety: enum is contiguous from 0
            Some(unsafe { std::mem::transmute(v) })
        } else {
            None
        }
    }

    pub fn max_health(self) -> f32 {
        match self {
            Self::Cow | Self::Horse | Self::PolarBear => 10.0,
            Self::Pig
            | Self::Sheep
            | Self::Chicken
            | Self::Rabbit
            | Self::Squid
            | Self::Bat
            | Self::Cod
            | Self::Salmon
            | Self::Fox
            | Self::Bee
            | Self::Parrot
            | Self::Turtle
            | Self::Goat
            | Self::Endermite => 8.0,
            Self::Cat | Self::Villager => 10.0,
            Self::Wolf => 12.0,
            Self::IronGolem => 100.0,
            Self::Zombie
            | Self::Skeleton
            | Self::Drowned
            | Self::Blaze
            | Self::Husk
            | Self::Stray
            | Self::Pillager
            | Self::Piglin
            | Self::WitherSkeleton => 20.0,
            Self::Creeper | Self::Shulker => 20.0,
            Self::Spider | Self::Witch | Self::CaveSpider => 16.0,
            Self::Enderman => 40.0,
            Self::Slime | Self::MagmaCube => 16.0,
            Self::Phantom | Self::Ghast => 20.0,
            Self::EnderDragon => 200.0,
            Self::Guardian => 30.0,
            Self::ElderGuardian => 80.0,
            Self::Wither => 300.0,
        }
    }

    pub fn is_hostile(self) -> bool {
        matches!(
            self,
            Self::Zombie
                | Self::Skeleton
                | Self::Creeper
                | Self::Spider
                | Self::Enderman
                | Self::Slime
                | Self::Witch
                | Self::Drowned
                | Self::Phantom
                | Self::Blaze
                | Self::CaveSpider
                | Self::Husk
                | Self::Stray
                | Self::Pillager
                | Self::Ghast
                | Self::MagmaCube
                | Self::Piglin
                | Self::WitherSkeleton
                | Self::Endermite
                | Self::Shulker
                | Self::EnderDragon
                | Self::Guardian
                | Self::ElderGuardian
                | Self::Wither
        )
    }

    pub fn is_passive(self) -> bool {
        !self.is_hostile()
            && !matches!(
                self,
                Self::Wolf | Self::IronGolem | Self::PolarBear | Self::Goat
            )
    }

    pub fn drop(self) -> (ItemId, u8) {
        match self {
            Self::Cow => (ItemId::RawBeef, 2),
            Self::Pig => (ItemId::RawPorkchop, 2),
            Self::Sheep => (ItemId::Wool, 1),
            Self::Chicken => (ItemId::RawChicken, 1),
            Self::Cat | Self::Rabbit | Self::Fox => (ItemId::RawRabbit, 1),
            Self::Horse => (ItemId::Leather, 2),
            Self::Squid => (ItemId::String, 1),
            Self::Bat | Self::Parrot => (ItemId::Feather, 1),
            Self::Phantom => (ItemId::Feather, 2),
            Self::Villager => (ItemId::Bread, 1),
            Self::Cod => (ItemId::RawCod, 1),
            Self::Salmon => (ItemId::RawSalmon, 1),
            Self::Bee => (ItemId::Seeds, 1),
            Self::Turtle => (ItemId::BoneMeal, 1),
            Self::Wolf => (ItemId::Bone, 1),
            Self::IronGolem => (ItemId::IronIngot, 3),
            Self::PolarBear => (ItemId::RawBeef, 2),
            Self::Goat => (ItemId::Leather, 1),
            Self::Zombie | Self::Drowned | Self::Husk => (ItemId::RottenFlesh, 1),
            Self::Skeleton | Self::Stray | Self::WitherSkeleton => (ItemId::Bone, 2),
            Self::Creeper | Self::Ghast => (ItemId::Gunpowder, 2),
            Self::Spider => (ItemId::String, 2),
            Self::CaveSpider => (ItemId::SpiderEye, 1),
            Self::Enderman | Self::Endermite => (ItemId::EnderPearl, 1),
            Self::Slime | Self::MagmaCube => (ItemId::Slimeball, 2),
            Self::Witch => (ItemId::Redstone, 2),
            Self::Blaze => (ItemId::BlazeRod, 1),
            Self::Pillager => (ItemId::Arrow, 2),
            Self::Piglin => (ItemId::GoldIngot, 1),
            Self::Shulker => (ItemId::IronIngot, 1),
            Self::EnderDragon => (ItemId::Diamond, 5),
            Self::Guardian => (ItemId::Prismarine, 2),
            Self::ElderGuardian => (ItemId::SeaLantern, 1),
            Self::Wither => (ItemId::Diamond, 3),
        }
    }

    pub fn atlas_tile(self) -> u8 {
        match self {
            Self::Cow => 0,
            Self::Pig => 1,
            Self::Sheep => 2,
            Self::Chicken => 3,
            Self::Cat => 4,
            Self::Rabbit => 5,
            Self::Wolf => 6,
            Self::Zombie => 7,
            Self::Skeleton => 8,
            Self::Creeper => 9,
            Self::Spider => 10,
            Self::Enderman => 11,
            Self::Horse => 12,
            Self::Squid => 13,
            Self::Bat => 14,
            Self::Villager => 15,
            Self::Slime => 16,
            Self::Witch => 17,
            Self::Drowned => 18,
            Self::Phantom => 19,
            Self::IronGolem => 20,
            Self::Blaze => 21,
            Self::Cod => 22,
            Self::Salmon => 23,
            Self::Fox => 24,
            Self::Bee => 25,
            Self::Parrot => 26,
            Self::Turtle => 27,
            Self::PolarBear => 28,
            Self::Goat => 29,
            Self::CaveSpider => 30,
            Self::Husk => 31,
            Self::Stray => 32,
            Self::Pillager => 33,
            Self::Ghast => 34,
            Self::MagmaCube => 35,
            Self::Piglin => 36,
            Self::WitherSkeleton => 37,
            Self::Endermite => 38,
            Self::Shulker => 39,
            Self::EnderDragon => 40,
            Self::Guardian => 41,
            Self::ElderGuardian => 42,
            Self::Wither => 43,
        }
    }

    pub fn mesh_index(self) -> usize {
        self.atlas_tile() as usize
    }

    pub fn speed(self) -> f32 {
        match self {
            Self::Creeper => 2.0,
            Self::Zombie | Self::Drowned | Self::Husk => 2.3,
            Self::Skeleton | Self::Stray | Self::Pillager => 2.5,
            Self::Spider | Self::CaveSpider => 2.8,
            Self::Enderman => 3.2,
            Self::Cat | Self::Fox => 2.2,
            Self::Wolf => 2.4,
            Self::Rabbit | Self::Goat => 2.0,
            Self::Chicken | Self::Bat | Self::Bee | Self::Parrot => 1.5,
            Self::Horse => 2.6,
            Self::Squid | Self::Cod | Self::Salmon => 1.0,
            Self::Slime | Self::MagmaCube => 1.8,
            Self::Witch | Self::Shulker => 2.0,
            Self::Phantom | Self::Ghast => 3.0,
            Self::Blaze | Self::Piglin | Self::WitherSkeleton => 2.0,
            Self::IronGolem | Self::PolarBear => 2.0,
            Self::Villager | Self::Turtle => 1.0,
            Self::Endermite => 1.8,
            Self::EnderDragon => 1.4,
            Self::Guardian => 1.6,
            Self::ElderGuardian => 1.2,
            Self::Wither => 1.6,
            _ => 1.2,
        }
    }

    pub fn attack_damage(self) -> f32 {
        match self {
            Self::Zombie | Self::Drowned | Self::Husk | Self::Piglin => 3.0,
            Self::Skeleton | Self::Stray | Self::Pillager => 2.5,
            Self::Spider | Self::CaveSpider | Self::Endermite => 2.0,
            Self::Enderman | Self::WitherSkeleton => 5.0,
            Self::Creeper => 0.0, // explosion
            Self::Wolf | Self::PolarBear | Self::Goat => 3.0,
            Self::Slime | Self::MagmaCube => 2.0,
            Self::Witch | Self::Shulker => 3.0,
            Self::Phantom | Self::Blaze | Self::Ghast => 4.0,
            Self::IronGolem => 7.0,
            Self::EnderDragon => 12.0,
            Self::Guardian => 4.0,
            Self::ElderGuardian => 6.0,
            Self::Wither => 8.0,
            _ => 0.0,
        }
    }

    /// Item pour mettre en mode amour.
    pub fn breeding_item(self) -> Option<ItemId> {
        match self {
            Self::Cow | Self::Sheep => Some(ItemId::Wheat),
            Self::Pig => Some(ItemId::Carrot),
            Self::Chicken => Some(ItemId::Seeds),
            Self::Rabbit => Some(ItemId::Carrot),
            Self::Cat => Some(ItemId::RawChicken),
            Self::Wolf => Some(ItemId::RawBeef),
            Self::Horse => Some(ItemId::Wheat),
            Self::Fox => Some(ItemId::RawRabbit),
            Self::Turtle => Some(ItemId::Seeds),
            _ => None,
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name.to_lowercase().as_str() {
            "cow" => Self::Cow,
            "pig" => Self::Pig,
            "sheep" => Self::Sheep,
            "chicken" => Self::Chicken,
            "cat" | "ocelot" => Self::Cat,
            "rabbit" => Self::Rabbit,
            "horse" => Self::Horse,
            "squid" => Self::Squid,
            "bat" => Self::Bat,
            "villager" => Self::Villager,
            "cod" => Self::Cod,
            "salmon" => Self::Salmon,
            "fox" => Self::Fox,
            "bee" => Self::Bee,
            "parrot" => Self::Parrot,
            "turtle" => Self::Turtle,
            "wolf" | "dog" => Self::Wolf,
            "irongolem" | "iron_golem" | "golem" => Self::IronGolem,
            "polarbear" | "polar_bear" => Self::PolarBear,
            "goat" => Self::Goat,
            "zombie" => Self::Zombie,
            "skeleton" => Self::Skeleton,
            "creeper" => Self::Creeper,
            "spider" => Self::Spider,
            "enderman" => Self::Enderman,
            "slime" => Self::Slime,
            "witch" => Self::Witch,
            "drowned" => Self::Drowned,
            "phantom" => Self::Phantom,
            "blaze" => Self::Blaze,
            "cavespider" | "cave_spider" => Self::CaveSpider,
            "husk" => Self::Husk,
            "stray" => Self::Stray,
            "pillager" => Self::Pillager,
            "ghast" => Self::Ghast,
            "magmacube" | "magma_cube" => Self::MagmaCube,
            "piglin" => Self::Piglin,
            "witherskeleton" | "wither_skeleton" => Self::WitherSkeleton,
            "endermite" => Self::Endermite,
            "shulker" => Self::Shulker,
            "enderdragon" | "ender_dragon" | "dragon" => Self::EnderDragon,
            "guardian" => Self::Guardian,
            "elderguardian" | "elder_guardian" => Self::ElderGuardian,
            "wither" => Self::Wither,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Cow => "Vache",
            Self::Pig => "Cochon",
            Self::Sheep => "Mouton",
            Self::Chicken => "Poule",
            Self::Cat => "Chat",
            Self::Rabbit => "Lapin",
            Self::Horse => "Cheval",
            Self::Squid => "Poulpe",
            Self::Bat => "Chauve-souris",
            Self::Villager => "Villageois",
            Self::Cod => "Morue",
            Self::Salmon => "Saumon",
            Self::Fox => "Renard",
            Self::Bee => "Abeille",
            Self::Parrot => "Perroquet",
            Self::Turtle => "Tortue",
            Self::Wolf => "Loup",
            Self::IronGolem => "Golem de fer",
            Self::PolarBear => "Ours polaire",
            Self::Goat => "Chèvre",
            Self::Zombie => "Zombie",
            Self::Skeleton => "Squelette",
            Self::Creeper => "Creeper",
            Self::Spider => "Araignée",
            Self::Enderman => "Enderman",
            Self::Slime => "Slime",
            Self::Witch => "Sorcière",
            Self::Drowned => "Noyé",
            Self::Phantom => "Phantom",
            Self::Blaze => "Blaze",
            Self::CaveSpider => "Araignée des cavernes",
            Self::Husk => "Husk",
            Self::Stray => "Stray",
            Self::Pillager => "Pillard",
            Self::Ghast => "Ghast",
            Self::MagmaCube => "Cube de magma",
            Self::Piglin => "Piglin",
            Self::WitherSkeleton => "Wither squelette",
            Self::Endermite => "Endermite",
            Self::Shulker => "Shulker",
            Self::EnderDragon => "Dragon de l'Ender",
            Self::Guardian => "Gardien",
            Self::ElderGuardian => "Gardien ancien",
            Self::Wither => "Wither",
        }
    }
}

#[derive(Default)]
pub struct MobWorld {
    pub mobs: Vec<Mob>,
    spawn_timer: f32,
    hostile_timer: f32,
    golem_timer: f32,
}

/// Résultat d'update : dégâts joueur + explosions creeper (centre, rayon) + flèches.
pub struct MobUpdateResult {
    pub damage_to_player: f32,
    pub explosions: Vec<(Vec3, f32)>,
    /// Flèches tirées (origine, direction)
    pub arrows: Vec<(Vec3, Vec3)>,
}

impl MobWorld {
    /// Espace libre pour un mob au sol (montée max 1 bloc, 2 blocs de hauteur).
    fn can_occupy(
        x: f32,
        z: f32,
        from_y: f32,
        surface_y: &impl Fn(f32, f32) -> f32,
        is_solid: &impl Fn(i32, i32, i32) -> bool,
    ) -> bool {
        let y = surface_y(x, z);
        if y > from_y + 1.05 {
            return false;
        }
        let iy = y.floor() as i32;
        let ix = x.floor() as i32;
        let iz = z.floor() as i32;
        // Corps : deux voxels d'air au-dessus du sol
        if is_solid(ix, iy, iz) || is_solid(ix, iy + 1, iz) {
            return false;
        }
        true
    }

    pub fn update(
        &mut self,
        dt: f32,
        player_pos: Vec3,
        seed: u32,
        daylight: f32,
        surface_y: impl Fn(f32, f32) -> f32,
        is_solid: impl Fn(i32, i32, i32) -> bool,
    ) -> MobUpdateResult {
        let mut result = MobUpdateResult {
            damage_to_player: 0.0,
            explosions: Vec::new(),
            arrows: Vec::new(),
        };

        // Spawn passifs
        self.spawn_timer += dt;
        let passive_count = self.mobs.iter().filter(|m| m.kind.is_passive()).count();
        if self.spawn_timer > 9.0 && passive_count < 18 {
            self.spawn_timer = 0.0;
            let n = seed.wrapping_add(self.mobs.len() as u32 * 17);
            let ang = (n as f32) * 0.37;
            let dist = 14.0 + ((n % 14) as f32);
            let x = player_pos.x + ang.cos() * dist;
            let z = player_pos.z + ang.sin() * dist;
            let y = surface_y(x, z);
            let kind = match n % 19 {
                0 => MobKind::Cow,
                1 => MobKind::Pig,
                2 => MobKind::Sheep,
                3 => MobKind::Chicken,
                4 => MobKind::Cat,
                5 => MobKind::Rabbit,
                6 => MobKind::Wolf,
                7 => MobKind::Horse,
                8 => MobKind::Squid,
                9 => MobKind::Bat,
                10 => MobKind::Cod,
                11 => MobKind::Salmon,
                12 => MobKind::Fox,
                13 => MobKind::Bee,
                14 => MobKind::Parrot,
                15 => MobKind::Turtle,
                16 => MobKind::PolarBear,
                17 => MobKind::Goat,
                _ => MobKind::Villager,
            };
            let spawn_y = match kind {
                MobKind::Squid | MobKind::Cod | MobKind::Salmon => y.min(62.0),
                _ => y,
            };
            self.mobs
                .push(Mob::new(kind, Vec3::new(x, spawn_y, z), ang.to_degrees()));
        }

        // Spawn hostiles nuit (EnderDragon exclu — /summon only)
        self.hostile_timer += dt;
        let hostile_count = self.mobs.iter().filter(|m| m.kind.is_hostile()).count();
        if daylight < 0.28 && self.hostile_timer > 3.5 && hostile_count < 16 {
            self.hostile_timer = 0.0;
            let n = seed.wrapping_add(99 + self.mobs.len() as u32);
            let ang = (n as f32) * 0.91;
            let dist = 11.0 + ((n % 10) as f32);
            let x = player_pos.x + ang.cos() * dist;
            let z = player_pos.z + ang.sin() * dist;
            let y = surface_y(x, z);
            let kind = match n % 20 {
                0 => MobKind::Zombie,
                1 => MobKind::Skeleton,
                2 => MobKind::Creeper,
                3 => MobKind::Spider,
                4 => MobKind::Enderman,
                5 => MobKind::Slime,
                6 => MobKind::Witch,
                7 => MobKind::Drowned,
                8 => MobKind::Phantom,
                9 => MobKind::CaveSpider,
                10 => MobKind::Husk,
                11 => MobKind::Stray,
                12 => MobKind::Pillager,
                13 => MobKind::Ghast,
                14 => MobKind::MagmaCube,
                15 => MobKind::Piglin,
                16 => MobKind::WitherSkeleton,
                17 => MobKind::Endermite,
                18 => MobKind::Shulker,
                _ => MobKind::Blaze,
            };
            let spawn_y = match kind {
                MobKind::Phantom | MobKind::Ghast => y + 12.0,
                MobKind::Drowned => y.min(62.0),
                _ => y,
            };
            self.mobs
                .push(Mob::new(kind, Vec3::new(x, spawn_y, z), ang.to_degrees()));
        }

        // Iron golem rare (jour, près du joueur)
        self.golem_timer += dt;
        let golem_count = self
            .mobs
            .iter()
            .filter(|m| m.kind == MobKind::IronGolem)
            .count();
        if daylight > 0.45 && self.golem_timer > 45.0 && golem_count < 2 {
            self.golem_timer = 0.0;
            let n = seed.wrapping_add(777);
            let ang = (n as f32) * 0.55;
            let dist = 8.0 + ((n % 6) as f32);
            let x = player_pos.x + ang.cos() * dist;
            let z = player_pos.z + ang.sin() * dist;
            let y = surface_y(x, z);
            self.mobs
                .push(Mob::new(MobKind::IronGolem, Vec3::new(x, y, z), ang.to_degrees()));
        }

        // Brûle undead au soleil (sauf spider / husk / wither skeleton)
        if daylight > 0.55 {
            self.mobs.retain(|m| {
                !matches!(
                    m.kind,
                    MobKind::Zombie
                        | MobKind::Skeleton
                        | MobKind::Drowned
                        | MobKind::Phantom
                        | MobKind::Stray
                ) || m.age < 1.5
            });
        }

        // Snapshot positions pour interactions inter-mobs
        let snapshot: Vec<(MobKind, Vec3, usize)> = self
            .mobs
            .iter()
            .enumerate()
            .map(|(i, m)| (m.kind, m.position, i))
            .collect();

        let mut to_remove: Vec<usize> = Vec::new();
        let mut babies: Vec<Mob> = Vec::new();
        let mut golem_hits: Vec<(usize, f32)> = Vec::new();

        for i in 0..self.mobs.len() {
            let (kind, mut pos, mut yaw, mut love, mut baby, mut fuse, mut hurt_cd, mut attack_cd, health, mut age, tamed) = {
                let m = &self.mobs[i];
                (
                    m.kind,
                    m.position,
                    m.yaw,
                    m.love,
                    m.baby,
                    m.fuse,
                    m.hurt_cd,
                    m.attack_cd,
                    m.health,
                    m.age,
                    m.tamed,
                )
            };
            let start_pos = pos;

            age += dt;
            hurt_cd = (hurt_cd - dt).max(0.0);
            attack_cd = (attack_cd - dt).max(0.0);
            love = (love - dt).max(0.0);
            if baby > 0.0 {
                baby = (baby - dt).max(0.0);
            }

            let to_player = player_pos - pos;
            let dist_player = to_player.length();

            // --- Creeper fuit les chats ---
            let mut flee_dir: Option<Vec3> = None;
            if kind == MobKind::Creeper {
                for (ok, op, _) in &snapshot {
                    if *ok == MobKind::Cat {
                        let d = pos - *op;
                        if d.length() < 10.0 {
                            flee_dir = Some(d.normalize_or_zero());
                            fuse = 0.0;
                            break;
                        }
                    }
                }
            }

            // Loup : sauvage → moutons/squelettes ; apprivoisé → hostiles près du joueur
            let mut chase_target: Option<Vec3> = None;
            let mut wolf_golem_target: Option<(usize, Vec3)> = None;
            if kind == MobKind::Wolf {
                if tamed {
                    let mut best_d = 14.0f32;
                    for (ok, op, oi) in &snapshot {
                        if !ok.is_hostile() || *oi == i {
                            continue;
                        }
                        if op.distance(player_pos) > 16.0 {
                            continue;
                        }
                        let d = (*op - pos).length();
                        if d < best_d {
                            best_d = d;
                            wolf_golem_target = Some((*oi, *op));
                        }
                    }
                } else {
                    for (ok, op, _) in &snapshot {
                        if matches!(ok, MobKind::Sheep | MobKind::Skeleton) {
                            let d = (*op - pos).length();
                            if d < 12.0 {
                                chase_target = Some(*op);
                                break;
                            }
                        }
                    }
                }
            }

            // Iron golem attaque les hostiles proches du joueur
            let mut golem_target: Option<(usize, Vec3)> = None;
            if kind == MobKind::IronGolem {
                let mut best_d = 16.0f32;
                for (ok, op, oi) in &snapshot {
                    if !ok.is_hostile() || *oi == i {
                        continue;
                    }
                    if op.distance(player_pos) > 18.0 {
                        continue;
                    }
                    let d = (*op - pos).length();
                    if d < best_d {
                        best_d = d;
                        golem_target = Some((*oi, *op));
                    }
                }
            }

            // Mouvement
            if let Some(dir) = flee_dir {
                yaw = dir.x.atan2(dir.z).to_degrees();
                pos += dir * kind.speed() * 1.4 * dt;
            } else if kind == MobKind::Creeper && dist_player < 12.0 {
                let dir = to_player.normalize_or_zero();
                yaw = dir.x.atan2(dir.z).to_degrees();
                if dist_player > 2.2 {
                    pos += dir * kind.speed() * dt;
                    fuse = (fuse - dt * 0.5).max(0.0);
                } else {
                    fuse += dt * 0.45;
                    if fuse >= 1.0 {
                        result.explosions.push((pos, 3.5));
                        result.damage_to_player += 12.0;
                        to_remove.push(i);
                    }
                }
            } else if kind == MobKind::IronGolem {
                if let Some((ti, target)) = golem_target {
                    let d = target - pos;
                    let dist = d.length();
                    if dist > 1.4 {
                        let dir = d.normalize_or_zero();
                        yaw = dir.x.atan2(dir.z).to_degrees();
                        pos += dir * kind.speed() * dt;
                    } else if attack_cd <= 0.0 {
                        attack_cd = 1.2;
                        golem_hits.push((ti, kind.attack_damage()));
                    }
                } else {
                    yaw += (age.sin() * 20.0) * dt;
                    let rad = yaw.to_radians();
                    pos.x += rad.cos() * kind.speed() * 0.4 * dt;
                    pos.z += rad.sin() * kind.speed() * 0.4 * dt;
                }
            } else if kind == MobKind::Wolf && tamed {
                if let Some((ti, target)) = wolf_golem_target {
                    let d = target - pos;
                    let dist = d.length();
                    if dist > 1.2 {
                        let dir = d.normalize_or_zero();
                        yaw = dir.x.atan2(dir.z).to_degrees();
                        pos += dir * kind.speed() * 1.15 * dt;
                    } else if attack_cd <= 0.0 {
                        attack_cd = 0.9;
                        golem_hits.push((ti, kind.attack_damage()));
                    }
                } else if dist_player > 4.0 && dist_player < 28.0 {
                    let dir = to_player.normalize_or_zero();
                    yaw = dir.x.atan2(dir.z).to_degrees();
                    pos += dir * kind.speed() * dt;
                }
            } else if kind == MobKind::Witch {
                if dist_player < 24.0 {
                    let dir = to_player.normalize_or_zero();
                    yaw = dir.x.atan2(dir.z).to_degrees();
                    if dist_player < 6.0 {
                        pos -= dir * kind.speed() * dt;
                    } else if dist_player > 9.0 {
                        pos += dir * kind.speed() * 0.7 * dt;
                    }
                    if dist_player < 12.0 && attack_cd <= 0.0 {
                        attack_cd = 1.4;
                        result.damage_to_player += kind.attack_damage();
                    }
                }
            } else if kind == MobKind::Phantom || kind == MobKind::Ghast {
                if daylight < 0.35 && dist_player < 28.0 {
                    let dir = to_player.normalize_or_zero();
                    yaw = dir.x.atan2(dir.z).to_degrees();
                    pos += dir * kind.speed() * dt;
                    if kind == MobKind::Ghast {
                        if attack_cd <= 0.0 && dist_player < 22.0 {
                            attack_cd = 2.0;
                            let origin = pos + Vec3::Y * 1.0;
                            result.arrows.push((origin, dir));
                        }
                    } else if dist_player < 1.8 && attack_cd <= 0.0 {
                        attack_cd = 1.0;
                        result.damage_to_player += kind.attack_damage();
                    }
                } else {
                    yaw += 40.0 * dt;
                }
            } else if matches!(
                kind,
                MobKind::Skeleton | MobKind::Blaze | MobKind::Stray | MobKind::Pillager
            ) {
                if dist_player > 0.15 && dist_player < 22.0 {
                    let dir = to_player.normalize_or_zero();
                    yaw = dir.x.atan2(dir.z).to_degrees();
                    if dist_player < 5.0 {
                        pos -= dir * kind.speed() * 0.6 * dt;
                    } else if dist_player > 10.0 {
                        pos += dir * kind.speed() * 0.5 * dt;
                    }
                    if attack_cd <= 0.0 && dist_player < 18.0 {
                        attack_cd = 1.6;
                        let origin = pos + Vec3::Y * 1.4;
                        result.arrows.push((origin, dir));
                    }
                }
            } else if kind == MobKind::EnderDragon || kind == MobKind::Wither {
                // Wither : boss volant réutilisant le comportement du dragon (attaque de mêlée).
                if dist_player > 0.15 && dist_player < 48.0 {
                    let dir = to_player.normalize_or_zero();
                    yaw = dir.x.atan2(dir.z).to_degrees();
                    pos += dir * kind.speed() * dt;
                }
                if dist_player < 3.5 && attack_cd <= 0.0 {
                    attack_cd = 1.5;
                    result.damage_to_player += kind.attack_damage();
                }
            } else if kind.is_hostile() {
                if dist_player > 0.15 && dist_player < 24.0 {
                    let mut dir = to_player.normalize_or_zero();
                    if kind == MobKind::Drowned {
                        let y0 = surface_y(pos.x, pos.z);
                        let y1 = surface_y(pos.x + dir.x * 2.0, pos.z + dir.z * 2.0);
                        if y1 > y0 + 1.5 {
                            let side = Vec3::new(-dir.z, 0.0, dir.x);
                            let yl = surface_y(pos.x + side.x * 2.0, pos.z + side.z * 2.0);
                            let yr = surface_y(pos.x - side.x * 2.0, pos.z - side.z * 2.0);
                            if yl < y1 {
                                dir = side;
                            } else if yr < y1 {
                                dir = -side;
                            }
                        }
                    }
                    yaw = dir.x.atan2(dir.z).to_degrees();
                    pos += dir * kind.speed() * dt;
                }
                if dist_player < 1.5 && attack_cd <= 0.0 && kind.attack_damage() > 0.0 {
                    attack_cd = 1.0;
                    result.damage_to_player += kind.attack_damage();
                }
            } else if let Some(target) = chase_target {
                let d = target - pos;
                if d.length() > 0.8 {
                    let dir = d.normalize_or_zero();
                    yaw = dir.x.atan2(dir.z).to_degrees();
                    pos += dir * kind.speed() * dt;
                }
            } else if matches!(kind, MobKind::Squid | MobKind::Cod | MobKind::Salmon) {
                let samples = [
                    (1.5f32, 0.0f32),
                    (-1.5, 0.0),
                    (0.0, 1.5),
                    (0.0, -1.5),
                    (1.0, 1.0),
                    (-1.0, -1.0),
                ];
                let mut best = (0.0f32, 0.0f32);
                let mut best_y = surface_y(pos.x, pos.z);
                for (dx, dz) in samples {
                    let sy = surface_y(pos.x + dx, pos.z + dz);
                    if sy < best_y {
                        best_y = sy;
                        best = (dx, dz);
                    }
                }
                if best_y + 0.5 < surface_y(pos.x, pos.z) {
                    let dir = Vec3::new(best.0, 0.0, best.1).normalize_or_zero();
                    yaw = dir.x.atan2(dir.z).to_degrees();
                    pos += dir * kind.speed() * dt;
                } else {
                    yaw += (age.sin() * 25.0) * dt;
                    let rad = yaw.to_radians();
                    pos.x += rad.cos() * kind.speed() * 0.5 * dt;
                    pos.z += rad.sin() * kind.speed() * 0.5 * dt;
                }
            } else if love > 0.0 {
                for (j, (ok, op, _)) in snapshot.iter().enumerate() {
                    if j == i || *ok != kind {
                        continue;
                    }
                    let d = *op - pos;
                    if d.length() < 8.0 {
                        let dir = d.normalize_or_zero();
                        yaw = dir.x.atan2(dir.z).to_degrees();
                        pos += dir * kind.speed() * 1.2 * dt;
                        break;
                    }
                }
            } else {
                yaw += (age.sin() * 30.0) * dt;
                let rad = yaw.to_radians();
                pos.x += rad.cos() * kind.speed() * 0.7 * dt;
                pos.z += rad.sin() * kind.speed() * 0.7 * dt;
            }

            // Collision XZ : axes séparés, montée 1 bloc max (pas de traversée de murs)
            let flies = matches!(
                kind,
                MobKind::Phantom
                    | MobKind::Ghast
                    | MobKind::Bat
                    | MobKind::Bee
                    | MobKind::Parrot
                    | MobKind::EnderDragon
                    | MobKind::Wither
            );
            if !flies {
                let desired = pos;
                pos = start_pos;
                if Self::can_occupy(desired.x, pos.z, start_pos.y, &surface_y, &is_solid) {
                    pos.x = desired.x;
                }
                if Self::can_occupy(pos.x, desired.z, start_pos.y, &surface_y, &is_solid) {
                    pos.z = desired.z;
                }
            }

            let ground = surface_y(pos.x, pos.z);
            pos.y = match kind {
                MobKind::Phantom | MobKind::Ghast => ground + 10.0 + (age * 2.0).sin() * 1.5,
                MobKind::Slime | MobKind::MagmaCube => ground + (age * 5.0).sin().abs() * 1.2,
                MobKind::Bat | MobKind::Bee | MobKind::Parrot => {
                    ground + 3.0 + (age * 3.0).sin().abs() * 1.5
                }
                MobKind::Squid | MobKind::Cod | MobKind::Salmon => ground.min(62.0),
                MobKind::EnderDragon | MobKind::Wither => ground + 4.0 + (age * 0.8).sin() * 2.0,
                MobKind::Drowned | MobKind::Guardian | MobKind::ElderGuardian => ground,
                _ => ground,
            };

            let m = &mut self.mobs[i];
            m.position = pos;
            m.yaw = yaw;
            m.love = love;
            m.baby = baby;
            m.fuse = fuse;
            m.hurt_cd = hurt_cd;
            m.attack_cd = attack_cd;
            m.health = health;
            m.age = age;
        }

        // Iron golem / loup apprivoisé infligent des dégâts aux hostiles
        for (ti, dmg) in golem_hits {
            if ti < self.mobs.len() && self.mobs[ti].kind.is_hostile() {
                self.mobs[ti].health -= dmg;
                self.mobs[ti].hurt_cd = 0.3;
            }
        }

        // Breeding resolve
        let mut bred: Vec<usize> = Vec::new();
        for i in 0..self.mobs.len() {
            if self.mobs[i].love <= 0.0 || self.mobs[i].is_baby() || bred.contains(&i) {
                continue;
            }
            for j in (i + 1)..self.mobs.len() {
                if bred.contains(&j) {
                    continue;
                }
                if self.mobs[j].kind != self.mobs[i].kind || self.mobs[j].love <= 0.0 {
                    continue;
                }
                if self.mobs[j].is_baby() {
                    continue;
                }
                let d = self.mobs[i].position.distance(self.mobs[j].position);
                if d < 2.0 {
                    let mid = (self.mobs[i].position + self.mobs[j].position) * 0.5;
                    let mut baby = Mob::new(self.mobs[i].kind, mid, self.mobs[i].yaw);
                    baby.baby = 120.0;
                    baby.health = baby.kind.max_health() * 0.5;
                    baby.tamed = self.mobs[i].tamed || self.mobs[j].tamed;
                    babies.push(baby);
                    self.mobs[i].love = 0.0;
                    self.mobs[j].love = 0.0;
                    bred.push(i);
                    bred.push(j);
                    break;
                }
            }
        }

        // Loup sauvage tue mouton proche
        for i in 0..self.mobs.len() {
            if self.mobs[i].kind != MobKind::Wolf || self.mobs[i].tamed {
                continue;
            }
            for j in 0..self.mobs.len() {
                if self.mobs[j].kind != MobKind::Sheep {
                    continue;
                }
                if self.mobs[i].position.distance(self.mobs[j].position) < 1.2 {
                    self.mobs[j].health = 0.0;
                }
            }
        }

        for idx in to_remove.into_iter().rev() {
            if idx < self.mobs.len() {
                self.mobs.swap_remove(idx);
            }
        }
        self.mobs.retain(|m| m.health > 0.0 && m.age < 900.0);
        self.mobs.extend(babies);

        result
    }

    pub fn try_attack(
        &mut self,
        eye: Vec3,
        forward: Vec3,
        damage: f32,
    ) -> Option<(Vec3, ItemId, u8)> {
        let mut best: Option<usize> = None;
        let mut best_d = 4.0f32;
        for (i, m) in self.mobs.iter().enumerate() {
            let to = m.position + Vec3::Y * 0.9 * m.scale() - eye;
            let dist = to.length();
            if dist > best_d {
                continue;
            }
            if to.normalize_or_zero().dot(forward) < 0.65 {
                continue;
            }
            best_d = dist;
            best = Some(i);
        }
        let i = best?;
        let m = &mut self.mobs[i];
        if m.hurt_cd > 0.0 {
            return None;
        }
        m.hurt_cd = 0.35;
        m.health -= damage;
        m.love = 0.0;
        m.fuse = 0.0;
        m.position += forward * 0.4;
        if m.health <= 0.0 {
            let (id, n) = m.kind.drop();
            let pos = m.position;
            self.mobs.swap_remove(i);
            Some((pos, id, n))
        } else {
            None
        }
    }

    /// Cisailles mouton → laine ; seau vide + vache → lait.
    pub fn try_interact(&mut self, eye: Vec3, forward: Vec3, item: ItemId) -> Option<(ItemId, u8)> {
        let mut best: Option<usize> = None;
        let mut best_d = 4.0f32;
        for (i, m) in self.mobs.iter().enumerate() {
            let to = m.position + Vec3::Y * 0.8 - eye;
            let dist = to.length();
            if dist > best_d {
                continue;
            }
            if to.normalize_or_zero().dot(forward) < 0.55 {
                continue;
            }
            best_d = dist;
            best = Some(i);
        }
        let i = best?;
        let kind = self.mobs[i].kind;
        match (item, kind) {
            (ItemId::Shears, MobKind::Sheep) => {
                if self.mobs[i].age < 5.0 {
                    return None;
                }
                self.mobs[i].age = 0.0;
                Some((ItemId::Wool, 2))
            }
            (ItemId::Bucket, MobKind::Cow) => Some((ItemId::MilkBucket, 1)),
            _ => None,
        }
    }

    /// Échange villageois : (payer_item, payer_count, recevoir_item, recevoir_count).
    pub fn try_trade(&mut self, eye: Vec3, forward: Vec3) -> Option<(ItemId, u8, ItemId, u8)> {
        let mut best: Option<usize> = None;
        let mut best_d = 4.0f32;
        for (i, m) in self.mobs.iter().enumerate() {
            if m.kind != MobKind::Villager {
                continue;
            }
            let to = m.position + Vec3::Y * 0.8 - eye;
            let dist = to.length();
            if dist > best_d {
                continue;
            }
            if to.normalize_or_zero().dot(forward) < 0.55 {
                continue;
            }
            best_d = dist;
            best = Some(i);
        }
        let i = best?;
        let offer = if (self.mobs[i].age as u32) % 2 == 0 {
            (ItemId::Wheat, 8, ItemId::Bread, 1)
        } else {
            (ItemId::Coal, 10, ItemId::Emerald, 1)
        };
        Some(offer)
    }

    /// Clic droit nourriture → apprivoisement / mode amour.
    pub fn try_feed(&mut self, eye: Vec3, forward: Vec3, item: ItemId) -> bool {
        let mut best: Option<usize> = None;
        let mut best_d = 4.0f32;
        for (i, m) in self.mobs.iter().enumerate() {
            if m.is_baby() {
                continue;
            }
            let to = m.position + Vec3::Y * 0.8 - eye;
            let dist = to.length();
            if dist > best_d {
                continue;
            }
            if to.normalize_or_zero().dot(forward) < 0.55 {
                continue;
            }

            let can_tame = match (m.kind, item) {
                (MobKind::Wolf, ItemId::Bone) if !m.tamed => true,
                (MobKind::Cat, ItemId::RawCod | ItemId::RawChicken) if !m.tamed => true,
                (MobKind::Horse, ItemId::Wheat | ItemId::Carrot) if !m.tamed => true,
                _ => false,
            };
            let can_breed = m.love <= 0.0
                && (m.kind.breeding_item() == Some(item)
                    || (m.kind == MobKind::Horse && item == ItemId::Carrot && m.tamed))
                && match m.kind {
                    MobKind::Wolf | MobKind::Cat | MobKind::Horse => m.tamed,
                    _ => true,
                };

            if !can_tame && !can_breed {
                continue;
            }
            best_d = dist;
            best = Some(i);
        }
        let Some(i) = best else {
            return false;
        };
        let m = &mut self.mobs[i];

        // Apprivoisement
        match (m.kind, item) {
            (MobKind::Wolf, ItemId::Bone) if !m.tamed => {
                m.tamed = true;
                m.love = 5.0;
                return true;
            }
            (MobKind::Cat, ItemId::RawCod | ItemId::RawChicken) if !m.tamed => {
                m.tamed = true;
                m.love = 5.0;
                return true;
            }
            (MobKind::Horse, ItemId::Wheat | ItemId::Carrot) if !m.tamed => {
                m.tamed = true;
                m.love = 5.0;
                return true;
            }
            _ => {}
        }

        // Élevage (cheval accepte aussi carotte)
        if m.love <= 0.0 {
            let breeds = m.kind.breeding_item() == Some(item)
                || (m.kind == MobKind::Horse && item == ItemId::Carrot && m.tamed);
            if breeds {
                m.love = 30.0;
                return true;
            }
        }
        false
    }
}

pub fn mob_model_matrix(feet: Vec3, yaw: f32, scale: f32) -> Mat4 {
    Mat4::from_translation(feet)
        * Mat4::from_rotation_y((-yaw).to_radians())
        * Mat4::from_scale(Vec3::splat(scale))
}

fn tile_uv(tile: u8, u: f32, v: f32) -> [f32; 2] {
    let col = (tile % MOB_ATLAS_TILES as u8) as f32;
    let row = (tile / MOB_ATLAS_TILES as u8) as f32;
    [
        (col + u) / MOB_ATLAS_TILES as f32,
        (row + v) / MOB_ATLAS_TILES as f32,
    ]
}

fn push_box(
    vertices: &mut Vec<Vertex>,
    indices: &mut Vec<u32>,
    center: Vec3,
    size: Vec3,
    tile: u8,
) {
    let hx = size.x * 0.5;
    let hy = size.y * 0.5;
    let hz = size.z * 0.5;
    let faces: [(Vec3, Vec3, Vec3); 6] = [
        (Vec3::X, Vec3::Y, Vec3::Z),
        (-Vec3::X, Vec3::Y, -Vec3::Z),
        (Vec3::Y, Vec3::Z, Vec3::X),
        (-Vec3::Y, Vec3::Z, -Vec3::X),
        (Vec3::Z, Vec3::Y, -Vec3::X),
        (-Vec3::Z, Vec3::Y, Vec3::X),
    ];
    for (normal, up, right) in faces {
        let base = vertices.len() as u32;
        for (u, v) in [(0.0f32, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
            let extent = if normal.x.abs() > 0.5 {
                hx
            } else if normal.y.abs() > 0.5 {
                hy
            } else {
                hz
            };
            let ru = if right.x.abs() > 0.5 {
                size.x
            } else if right.y.abs() > 0.5 {
                size.y
            } else {
                size.z
            };
            let uu = if up.x.abs() > 0.5 {
                size.x
            } else if up.y.abs() > 0.5 {
                size.y
            } else {
                size.z
            };
            let pos = center + normal * extent + right * (u - 0.5) * ru + up * (v - 0.5) * uu;
            let uu_uv = 0.12 + u * 0.76;
            let vv_uv = 0.12 + (1.0 - v) * 0.76;
            vertices.push(Vertex {
                position: pos.to_array(),
                normal: normal.to_array(),
                uv: tile_uv(tile, uu_uv, vv_uv),
                ao: 1.0,
                light: 1.0,
                _pad: [0.0; 2],
            });
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
}

pub fn build_animal_mesh(tile: u8) -> (Vec<Vertex>, Vec<u32>) {
    let mut v = Vec::new();
    let mut i = Vec::new();
    push_box(&mut v, &mut i, Vec3::new(0.0, 0.7, 0.0), Vec3::new(0.7, 0.55, 1.1), tile);
    push_box(&mut v, &mut i, Vec3::new(0.0, 0.95, 0.65), Vec3::new(0.45, 0.4, 0.4), tile);
    for (x, z) in [(-0.22, 0.35), (0.22, 0.35), (-0.22, -0.35), (0.22, -0.35)] {
        push_box(&mut v, &mut i, Vec3::new(x, 0.25, z), Vec3::new(0.18, 0.5, 0.18), tile);
    }
    (v, i)
}

pub fn build_large_animal_mesh(tile: u8) -> (Vec<Vertex>, Vec<u32>) {
    let mut v = Vec::new();
    let mut i = Vec::new();
    push_box(&mut v, &mut i, Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.9, 0.75, 1.5), tile);
    push_box(&mut v, &mut i, Vec3::new(0.0, 1.35, 0.85), Vec3::new(0.5, 0.5, 0.5), tile);
    for (x, z) in [(-0.28, 0.45), (0.28, 0.45), (-0.28, -0.45), (0.28, -0.45)] {
        push_box(&mut v, &mut i, Vec3::new(x, 0.4, z), Vec3::new(0.22, 0.8, 0.22), tile);
    }
    (v, i)
}

pub fn build_small_animal_mesh(tile: u8) -> (Vec<Vertex>, Vec<u32>) {
    let mut v = Vec::new();
    let mut i = Vec::new();
    push_box(&mut v, &mut i, Vec3::new(0.0, 0.35, 0.0), Vec3::new(0.4, 0.3, 0.5), tile);
    push_box(&mut v, &mut i, Vec3::new(0.0, 0.5, 0.28), Vec3::new(0.28, 0.25, 0.28), tile);
    for (x, z) in [(-0.12, 0.15), (0.12, 0.15), (-0.12, -0.15), (0.12, -0.15)] {
        push_box(&mut v, &mut i, Vec3::new(x, 0.12, z), Vec3::new(0.1, 0.22, 0.1), tile);
    }
    (v, i)
}

pub fn build_tiny_animal_mesh(tile: u8) -> (Vec<Vertex>, Vec<u32>) {
    let mut v = Vec::new();
    let mut i = Vec::new();
    push_box(&mut v, &mut i, Vec3::new(0.0, 0.2, 0.0), Vec3::new(0.25, 0.18, 0.3), tile);
    push_box(&mut v, &mut i, Vec3::new(0.0, 0.28, 0.15), Vec3::new(0.18, 0.15, 0.18), tile);
    push_box(&mut v, &mut i, Vec3::new(-0.25, 0.22, 0.0), Vec3::new(0.28, 0.05, 0.2), tile);
    push_box(&mut v, &mut i, Vec3::new(0.25, 0.22, 0.0), Vec3::new(0.28, 0.05, 0.2), tile);
    (v, i)
}

pub fn build_chicken_mesh(tile: u8) -> (Vec<Vertex>, Vec<u32>) {
    let mut v = Vec::new();
    let mut i = Vec::new();
    push_box(&mut v, &mut i, Vec3::new(0.0, 0.4, 0.0), Vec3::new(0.35, 0.35, 0.4), tile);
    push_box(&mut v, &mut i, Vec3::new(0.0, 0.65, 0.15), Vec3::new(0.25, 0.25, 0.25), tile);
    push_box(&mut v, &mut i, Vec3::new(-0.08, 0.15, 0.0), Vec3::new(0.08, 0.3, 0.08), tile);
    push_box(&mut v, &mut i, Vec3::new(0.08, 0.15, 0.0), Vec3::new(0.08, 0.3, 0.08), tile);
    (v, i)
}

pub fn build_humanoid_mesh(tile: u8) -> (Vec<Vertex>, Vec<u32>) {
    let mut v = Vec::new();
    let mut i = Vec::new();
    push_box(&mut v, &mut i, Vec3::new(0.0, 1.5, 0.0), Vec3::new(0.5, 0.5, 0.5), tile);
    push_box(&mut v, &mut i, Vec3::new(0.0, 0.9, 0.0), Vec3::new(0.5, 0.75, 0.25), tile);
    push_box(&mut v, &mut i, Vec3::new(-0.375, 0.9, 0.0), Vec3::new(0.25, 0.75, 0.25), tile);
    push_box(&mut v, &mut i, Vec3::new(0.375, 0.9, 0.0), Vec3::new(0.25, 0.75, 0.25), tile);
    push_box(&mut v, &mut i, Vec3::new(-0.125, 0.375, 0.0), Vec3::new(0.25, 0.75, 0.25), tile);
    push_box(&mut v, &mut i, Vec3::new(0.125, 0.375, 0.0), Vec3::new(0.25, 0.75, 0.25), tile);
    (v, i)
}

pub fn build_golem_mesh(tile: u8) -> (Vec<Vertex>, Vec<u32>) {
    let mut v = Vec::new();
    let mut i = Vec::new();
    push_box(&mut v, &mut i, Vec3::new(0.0, 2.2, 0.0), Vec3::new(0.6, 0.6, 0.6), tile);
    push_box(&mut v, &mut i, Vec3::new(0.0, 1.3, 0.0), Vec3::new(0.9, 1.1, 0.45), tile);
    push_box(&mut v, &mut i, Vec3::new(-0.7, 1.3, 0.0), Vec3::new(0.4, 1.0, 0.4), tile);
    push_box(&mut v, &mut i, Vec3::new(0.7, 1.3, 0.0), Vec3::new(0.4, 1.0, 0.4), tile);
    push_box(&mut v, &mut i, Vec3::new(-0.25, 0.4, 0.0), Vec3::new(0.35, 0.8, 0.35), tile);
    push_box(&mut v, &mut i, Vec3::new(0.25, 0.4, 0.0), Vec3::new(0.35, 0.8, 0.35), tile);
    (v, i)
}

pub fn build_slime_mesh(tile: u8) -> (Vec<Vertex>, Vec<u32>) {
    let mut v = Vec::new();
    let mut i = Vec::new();
    push_box(&mut v, &mut i, Vec3::new(0.0, 0.5, 0.0), Vec3::new(1.0, 1.0, 1.0), tile);
    (v, i)
}

pub fn build_ghast_mesh(tile: u8) -> (Vec<Vertex>, Vec<u32>) {
    let mut v = Vec::new();
    let mut i = Vec::new();
    push_box(&mut v, &mut i, Vec3::new(0.0, 1.5, 0.0), Vec3::new(2.4, 2.4, 2.4), tile);
    (v, i)
}

pub fn build_dragon_mesh(tile: u8) -> (Vec<Vertex>, Vec<u32>) {
    let mut v = Vec::new();
    let mut i = Vec::new();
    push_box(&mut v, &mut i, Vec3::new(0.0, 1.8, 0.0), Vec3::new(1.2, 1.0, 3.5), tile);
    push_box(&mut v, &mut i, Vec3::new(0.0, 2.4, 2.0), Vec3::new(0.9, 0.8, 1.0), tile);
    push_box(&mut v, &mut i, Vec3::new(-2.0, 2.2, 0.2), Vec3::new(2.5, 0.15, 1.2), tile);
    push_box(&mut v, &mut i, Vec3::new(2.0, 2.2, 0.2), Vec3::new(2.5, 0.15, 1.2), tile);
    push_box(&mut v, &mut i, Vec3::new(0.0, 1.5, -2.2), Vec3::new(0.4, 0.4, 1.5), tile);
    (v, i)
}

pub fn build_guardian_mesh(tile: u8) -> (Vec<Vertex>, Vec<u32>) {
    let mut v = Vec::new();
    let mut i = Vec::new();
    push_box(&mut v, &mut i, Vec3::new(0.0, 0.6, 0.0), Vec3::new(0.7, 0.7, 0.7), tile);
    for (x, y, z) in [
        (0.45, 0.6, 0.0),
        (-0.45, 0.6, 0.0),
        (0.0, 1.05, 0.0),
        (0.0, 0.15, 0.0),
    ] {
        push_box(&mut v, &mut i, Vec3::new(x, y, z), Vec3::new(0.15, 0.15, 0.15), tile);
    }
    (v, i)
}

pub fn build_wither_mesh(tile: u8) -> (Vec<Vertex>, Vec<u32>) {
    let mut v = Vec::new();
    let mut i = Vec::new();
    push_box(&mut v, &mut i, Vec3::new(0.0, 3.0, 0.0), Vec3::new(0.9, 0.9, 2.4), tile);
    for x in [-0.9, 0.0, 0.9] {
        push_box(&mut v, &mut i, Vec3::new(x, 3.6, 1.3), Vec3::new(0.55, 0.55, 0.6), tile);
    }
    (v, i)
}

pub fn build_creeper_mesh(tile: u8) -> (Vec<Vertex>, Vec<u32>) {
    let mut v = Vec::new();
    let mut i = Vec::new();
    push_box(&mut v, &mut i, Vec3::new(0.0, 1.35, 0.0), Vec3::new(0.5, 0.5, 0.5), tile);
    push_box(&mut v, &mut i, Vec3::new(0.0, 0.75, 0.0), Vec3::new(0.5, 0.7, 0.35), tile);
    for (x, z) in [(-0.15, 0.12), (0.15, 0.12), (-0.15, -0.12), (0.15, -0.12)] {
        push_box(&mut v, &mut i, Vec3::new(x, 0.2, z), Vec3::new(0.18, 0.4, 0.18), tile);
    }
    (v, i)
}

pub fn build_spider_mesh(tile: u8) -> (Vec<Vertex>, Vec<u32>) {
    let mut v = Vec::new();
    let mut i = Vec::new();
    push_box(&mut v, &mut i, Vec3::new(0.0, 0.4, 0.0), Vec3::new(0.9, 0.4, 0.7), tile);
    push_box(&mut v, &mut i, Vec3::new(0.0, 0.45, 0.5), Vec3::new(0.4, 0.35, 0.4), tile);
    for x in [-0.5, -0.25, 0.25, 0.5] {
        push_box(&mut v, &mut i, Vec3::new(x, 0.15, 0.2), Vec3::new(0.12, 0.12, 0.55), tile);
        push_box(&mut v, &mut i, Vec3::new(x, 0.15, -0.2), Vec3::new(0.12, 0.12, 0.55), tile);
    }
    (v, i)
}

pub fn build_enderman_mesh(tile: u8) -> (Vec<Vertex>, Vec<u32>) {
    let mut v = Vec::new();
    let mut i = Vec::new();
    push_box(&mut v, &mut i, Vec3::new(0.0, 2.4, 0.0), Vec3::new(0.4, 0.4, 0.4), tile);
    push_box(&mut v, &mut i, Vec3::new(0.0, 1.5, 0.0), Vec3::new(0.4, 1.2, 0.2), tile);
    push_box(&mut v, &mut i, Vec3::new(-0.35, 1.5, 0.0), Vec3::new(0.2, 1.4, 0.2), tile);
    push_box(&mut v, &mut i, Vec3::new(0.35, 1.5, 0.0), Vec3::new(0.2, 1.4, 0.2), tile);
    push_box(&mut v, &mut i, Vec3::new(-0.1, 0.45, 0.0), Vec3::new(0.2, 0.9, 0.2), tile);
    push_box(&mut v, &mut i, Vec3::new(0.1, 0.45, 0.0), Vec3::new(0.2, 0.9, 0.2), tile);
    (v, i)
}

pub fn build_all_mob_meshes() -> Vec<(Vec<Vertex>, Vec<u32>)> {
    vec![
        build_animal_mesh(0),        // cow
        build_animal_mesh(1),        // pig
        build_animal_mesh(2),        // sheep
        build_chicken_mesh(3),       // chicken
        build_small_animal_mesh(4),  // cat
        build_small_animal_mesh(5),  // rabbit
        build_animal_mesh(6),        // wolf
        build_humanoid_mesh(7),      // zombie
        build_humanoid_mesh(8),      // skeleton
        build_creeper_mesh(9),       // creeper
        build_spider_mesh(10),       // spider
        build_enderman_mesh(11),     // enderman
        build_large_animal_mesh(12), // horse
        build_small_animal_mesh(13), // squid
        build_tiny_animal_mesh(14),  // bat
        build_humanoid_mesh(15),     // villager
        build_slime_mesh(16),        // slime
        build_humanoid_mesh(17),     // witch
        build_humanoid_mesh(18),     // drowned
        build_humanoid_mesh(19),     // phantom
        build_golem_mesh(20),        // iron golem
        build_creeper_mesh(21),      // blaze
        build_small_animal_mesh(22), // cod
        build_small_animal_mesh(23), // salmon
        build_small_animal_mesh(24), // fox
        build_tiny_animal_mesh(25),  // bee
        build_chicken_mesh(26),      // parrot
        build_animal_mesh(27),       // turtle
        build_large_animal_mesh(28), // polar bear
        build_animal_mesh(29),       // goat
        build_spider_mesh(30),       // cave spider
        build_humanoid_mesh(31),     // husk
        build_humanoid_mesh(32),     // stray
        build_humanoid_mesh(33),     // pillager
        build_ghast_mesh(34),        // ghast
        build_slime_mesh(35),        // magma cube
        build_humanoid_mesh(36),     // piglin
        build_humanoid_mesh(37),     // wither skeleton
        build_tiny_animal_mesh(38),  // endermite
        build_creeper_mesh(39),      // shulker
        build_dragon_mesh(40),       // ender dragon
        build_guardian_mesh(41),     // guardian
        build_guardian_mesh(42),     // elder guardian
        build_wither_mesh(43),       // wither
    ]
}

pub fn mob_atlas_rgba() -> (u32, u32, Vec<u8>) {
    let tw = 16u32;
    let tiles = MOB_ATLAS_TILES;
    let w = tw * tiles;
    let h = tw * tiles;
    let colors: [[u8; 4]; 44] = [
        [110, 70, 40, 255],   // cow
        [240, 160, 170, 255], // pig
        [235, 235, 235, 255], // sheep
        [220, 200, 80, 255],  // chicken
        [200, 140, 60, 255],  // cat
        [180, 150, 120, 255], // rabbit
        [160, 160, 165, 255], // wolf
        [60, 120, 55, 255],   // zombie
        [220, 220, 200, 255], // skeleton
        [40, 160, 40, 255],   // creeper
        [40, 40, 45, 255],    // spider
        [20, 20, 25, 255],    // enderman
        [140, 90, 50, 255],   // horse
        [40, 90, 140, 255],   // squid
        [50, 45, 40, 255],    // bat
        [180, 120, 90, 255],  // villager
        [80, 200, 80, 255],   // slime
        [90, 50, 120, 255],   // witch
        [40, 90, 100, 255],   // drowned
        [80, 70, 100, 255],   // phantom
        [180, 180, 185, 255], // iron golem
        [255, 170, 40, 255],  // blaze
        [180, 160, 100, 255], // cod
        [220, 100, 70, 255],  // salmon
        [200, 110, 50, 255],  // fox
        [240, 200, 40, 255],  // bee
        [40, 180, 60, 255],   // parrot
        [60, 140, 70, 255],   // turtle
        [240, 240, 245, 255], // polar bear
        [200, 190, 175, 255], // goat
        [70, 30, 50, 255],    // cave spider
        [180, 160, 100, 255], // husk
        [180, 200, 220, 255], // stray
        [90, 70, 60, 255],    // pillager
        [230, 230, 235, 255], // ghast
        [200, 80, 30, 255],   // magma cube
        [200, 140, 80, 255],  // piglin
        [40, 40, 45, 255],    // wither skeleton
        [120, 40, 140, 255],  // endermite
        [140, 80, 160, 255],  // shulker
        [20, 10, 30, 255],    // ender dragon
        [80, 180, 150, 255],  // guardian
        [50, 130, 110, 255],  // elder guardian
        [25, 25, 28, 255],    // wither
    ];
    let mut px = vec![0u8; (w * h * 4) as usize];
    for tile in 0..44u32 {
        let c = colors[tile as usize];
        let col = tile % tiles;
        let row = tile / tiles;
        for y in 0..tw {
            for x in 0..tw {
                let gx = col * tw + x;
                let gy = row * tw + y;
                let n = ((x * 3 + y * 7) % 24) as i16 - 12;
                let i = ((gy * w + gx) * 4) as usize;
                for k in 0..3 {
                    px[i + k] = (c[k] as i16 + n).clamp(0, 255) as u8;
                }
                px[i + 3] = 255;
            }
        }
    }
    (w, h, px)
}
