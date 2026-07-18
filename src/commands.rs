//! Commandes style Minecraft + catalogue pour le menu d'aide.

use crate::block::BlockId;
use crate::item::{ItemId, ItemStack};
use crate::mobs::{Mob, MobKind};
use crate::player::{GameMode, Player};
use crate::weather::Weather;
use crate::world::World;
use glam::Vec3;

#[derive(Clone, Copy, Debug)]
pub struct CommandInfo {
    pub name: &'static str,
    pub usage: &'static str,
    pub description: &'static str,
    pub examples: &'static [&'static str],
}

pub const COMMANDS: &[CommandInfo] = &[
    CommandInfo {
        name: "help",
        usage: "/help [commande]",
        description: "Liste les commandes ou détaille une commande.",
        examples: &["/help", "/help give"],
    },
    CommandInfo {
        name: "gamemode",
        usage: "/gamemode <survival|creative|adventure|spectator|0-3>",
        description: "Change le mode de jeu.",
        examples: &["/gamemode creative", "/gamemode spectator"],
    },
    CommandInfo {
        name: "gm",
        usage: "/gm <s|c|a|sp|0-3>",
        description: "Alias court de /gamemode.",
        examples: &["/gm c", "/gm sp"],
    },
    CommandInfo {
        name: "give",
        usage: "/give <item> [quantité]",
        description: "Donne un item (ids: stone, torch, diamond, …).",
        examples: &["/give torch 64", "/give diamond_pickaxe"],
    },
    CommandInfo {
        name: "tp",
        usage: "/tp <x> <y> <z>",
        description: "Téléporte le joueur aux coordonnées.",
        examples: &["/tp 0 80 0"],
    },
    CommandInfo {
        name: "time",
        usage: "/time <set|add> <day|night|noon|valeur|0-1>",
        description: "Règle ou avance l'heure du monde.",
        examples: &["/time set night", "/time set 0.25", "/time add 1000"],
    },
    CommandInfo {
        name: "weather",
        usage: "/weather <clear|rain|thunder|snow>",
        description: "Change la météo.",
        examples: &["/weather rain", "/weather thunder", "/weather snow"],
    },
    CommandInfo {
        name: "kill",
        usage: "/kill",
        description: "Tue le joueur (réapparition au spawn).",
        examples: &["/kill"],
    },
    CommandInfo {
        name: "heal",
        usage: "/heal",
        description: "Restaure vie et faim.",
        examples: &["/heal"],
    },
    CommandInfo {
        name: "fly",
        usage: "/fly [on|off]",
        description: "Active/désactive le vol.",
        examples: &["/fly", "/fly on"],
    },
    CommandInfo {
        name: "seed",
        usage: "/seed",
        description: "Affiche la seed du monde.",
        examples: &["/seed"],
    },
    CommandInfo {
        name: "clear",
        usage: "/clear",
        description: "Vide l'inventaire.",
        examples: &["/clear"],
    },
    CommandInfo {
        name: "summon",
        usage: "/summon <cow|pig|…|blaze|cod|salmon|fox|bee|parrot|turtle|polarbear|goat|cavespider|husk|stray|pillager|ghast|magmacube|piglin|witherskeleton|endermite|shulker|enderdragon>",
        description: "Fait apparaître un mob près de toi.",
        examples: &["/summon creeper", "/summon cat", "/summon enderdragon"],
    },
    CommandInfo {
        name: "setblock",
        usage: "/setblock <x> <y> <z> <block>",
        description: "Place un bloc aux coordonnées.",
        examples: &["/setblock ~ ~-1 ~ stone"],
    },
    CommandInfo {
        name: "difficulty",
        usage: "/difficulty <peaceful|easy|normal|hard>",
        description: "Affiche / note la difficulté (hostiles si pas peaceful).",
        examples: &["/difficulty peaceful"],
    },
    CommandInfo {
        name: "say",
        usage: "/say <message>",
        description: "Envoie un message dans le chat.",
        examples: &["/say Bonjour !"],
    },
    CommandInfo {
        name: "xp",
        usage: "/xp [montant]",
        description: "Ajoute de l'expérience.",
        examples: &["/xp 50"],
    },
    CommandInfo {
        name: "effect",
        usage: "/effect <nom> [durée] [ampli]",
        description: "Applique un effet de statut.",
        examples: &["/effect speed 60", "/effect poison 10"],
    },
    CommandInfo {
        name: "enchant",
        usage: "/enchant [1-4]",
        description: "Enchante l'outil en main.",
        examples: &["/enchant 1"],
    },
    CommandInfo {
        name: "locate",
        usage: "/locate [stronghold|village|…]",
        description: "Indique une structure approximative.",
        examples: &["/locate stronghold"],
    },
    CommandInfo {
        name: "fill",
        usage: "/fill <x1> <y1> <z1> <x2> <y2> <z2> <block>",
        description: "Remplit une zone de blocs.",
        examples: &["/fill ~-2 ~-1 ~-2 ~2 ~3 ~2 stone"],
    },
    CommandInfo {
        name: "dimension",
        usage: "/dimension [overworld|nether|end]",
        description: "Affiche ou change la dimension (test portail).",
        examples: &["/dimension", "/dimension nether", "/dimension end"],
    },
];

pub fn find_command(name: &str) -> Option<&'static CommandInfo> {
    let n = name.trim_start_matches('/').to_lowercase();
    COMMANDS.iter().find(|c| c.name == n)
}

pub struct CommandContext<'a> {
    pub player: &'a mut Player,
    pub world: &'a mut World,
    pub weather: &'a mut Weather,
    pub spawn: Vec3,
    pub difficulty: &'a mut Difficulty,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Difficulty {
    Peaceful,
    Easy,
    #[default]
    Normal,
    Hard,
}

impl Difficulty {
    pub fn name(self) -> &'static str {
        match self {
            Self::Peaceful => "peaceful",
            Self::Easy => "easy",
            Self::Normal => "normal",
            Self::Hard => "hard",
        }
    }

    pub fn hostiles_enabled(self) -> bool {
        !matches!(self, Self::Peaceful)
    }
}

pub enum CommandResult {
    Ok(String),
    Err(String),
    /// Message chat à diffuser (solo + multi)
    Say(String),
    /// Mob à spawner
    Summon(Mob),
}

pub fn execute(line: &str, ctx: &mut CommandContext<'_>) -> CommandResult {
    let line = line.trim();
    if line.is_empty() {
        return CommandResult::Err("Commande vide.".into());
    }
    let raw = line.strip_prefix('/').unwrap_or(line);
    let mut parts = raw.split_whitespace();
    let cmd = parts.next().unwrap_or("").to_lowercase();
    let args: Vec<&str> = parts.collect();

    match cmd.as_str() {
        "help" => {
            if let Some(name) = args.first() {
                if let Some(info) = find_command(name) {
                    return CommandResult::Ok(format!(
                        "{} — {}\nUsage: {}\nEx: {}",
                        info.name,
                        info.description,
                        info.usage,
                        info.examples.join(" | ")
                    ));
                }
                return CommandResult::Err(format!("Inconnue: {name}"));
            }
            let list: Vec<_> = COMMANDS.iter().map(|c| format!("/{}", c.name)).collect();
            CommandResult::Ok(format!("Commandes: {}", list.join(", ")))
        }
        "gamemode" | "gm" => {
            let a = args.first().copied().unwrap_or("");
            let mode = match a {
                "creative" | "c" | "1" => GameMode::Creative,
                "survival" | "s" | "0" => GameMode::Survival,
                "adventure" | "a" | "2" => GameMode::Adventure,
                "spectator" | "sp" | "3" => GameMode::Spectator,
                _ => {
                    return CommandResult::Err(
                        "Usage: /gamemode <survival|creative|adventure|spectator>".into(),
                    );
                }
            };
            ctx.player.set_gamemode(mode);
            CommandResult::Ok(format!("Mode: {}", mode.name()))
        }
        "give" => {
            let Some(name) = args.first() else {
                return CommandResult::Err("Usage: /give <item> [count]".into());
            };
            let count: u8 = args
                .get(1)
                .and_then(|s| s.parse().ok())
                .unwrap_or(1)
                .clamp(1, 64);
            let Some(id) = item_from_name(name) else {
                return CommandResult::Err(format!("Item inconnu: {name}"));
            };
            let left = ctx.player.inventory.add_item(id, count);
            if left > 0 {
                CommandResult::Ok(format!("Donné {} x{} (reste {})", id.name(), count - left, left))
            } else {
                CommandResult::Ok(format!("Donné {} x{}", id.name(), count))
            }
        }
        "tp" => {
            if args.len() < 3 {
                return CommandResult::Err("Usage: /tp <x> <y> <z>".into());
            }
            let x = parse_coord(args[0], ctx.player.camera.position.x);
            let y = parse_coord(args[1], ctx.player.camera.position.y);
            let z = parse_coord(args[2], ctx.player.camera.position.z);
            match (x, y, z) {
                (Some(x), Some(y), Some(z)) => {
                    ctx.player.camera.position = Vec3::new(x, y, z);
                    CommandResult::Ok(format!("Téléporté à {x:.1}, {y:.1}, {z:.1}"))
                }
                _ => CommandResult::Err("Coordonnées invalides.".into()),
            }
        }
        "time" => {
            let sub = args.first().copied().unwrap_or("");
            match sub {
                "set" => {
                    let v = args.get(1).copied().unwrap_or("");
                    let t = match v {
                        "day" | "sunrise" => Some(0.0),
                        "noon" => Some(0.25),
                        "sunset" | "dusk" => Some(0.5),
                        "night" | "midnight" => Some(0.75),
                        other => other.parse::<f32>().ok().map(|n| {
                            if n > 1.0 {
                                (n % 24000.0) / 24000.0
                            } else {
                                n.clamp(0.0, 1.0)
                            }
                        }),
                    };
                    let Some(t) = t else {
                        return CommandResult::Err(
                            "Usage: /time set <day|night|noon|0-1>".into(),
                        );
                    };
                    ctx.world.time_of_day = t;
                    CommandResult::Ok(format!("Heure = {t:.2}"))
                }
                "add" => {
                    let n: f32 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1000.0);
                    let add = if n > 1.0 { n / 24000.0 } else { n };
                    ctx.world.time_of_day = (ctx.world.time_of_day + add).fract();
                    CommandResult::Ok(format!("Heure = {:.2}", ctx.world.time_of_day))
                }
                "query" | "" => CommandResult::Ok(format!("time = {:.3}", ctx.world.time_of_day)),
                _ => CommandResult::Err("Usage: /time <set|add|query> …".into()),
            }
        }
        "weather" => match args.first().copied().unwrap_or("") {
            "clear" | "sun" => {
                ctx.weather.set_clear();
                CommandResult::Ok("Météo: soleil".into())
            }
            "rain" => {
                ctx.weather.set_rain();
                CommandResult::Ok("Météo: pluie".into())
            }
            "thunder" | "storm" => {
                ctx.weather.set_thunder();
                CommandResult::Ok("Météo: orage".into())
            }
            "snow" => {
                ctx.weather.set_snow();
                CommandResult::Ok("Météo: neige".into())
            }
            _ => CommandResult::Err("Usage: /weather <clear|rain|thunder|snow>".into()),
        },
        "kill" => {
            ctx.player.health = 0.0;
            ctx.player.camera.position = ctx.spawn;
            ctx.player.health = ctx.player.max_health;
            ctx.player.hunger = ctx.player.max_hunger;
            CommandResult::Ok("Réapparition au spawn.".into())
        }
        "heal" => {
            ctx.player.health = ctx.player.max_health;
            ctx.player.hunger = ctx.player.max_hunger;
            CommandResult::Ok("Soigné.".into())
        }
        "fly" => {
            let on = match args.first().copied() {
                Some("on") | Some("true") | Some("1") => true,
                Some("off") | Some("false") | Some("0") => false,
                _ => !ctx.player.flying,
            };
            ctx.player.flying = on;
            CommandResult::Ok(format!("Vol: {}", if on { "ON" } else { "OFF" }))
        }
        "seed" => CommandResult::Ok(format!("Seed: {}", ctx.world.seed)),
        "clear" => {
            for s in &mut ctx.player.inventory.slots {
                *s = ItemStack::empty();
            }
            ctx.player.inventory.cursor = ItemStack::empty();
            CommandResult::Ok("Inventaire vidé.".into())
        }
        "summon" => {
            let Some(kind) = MobKind::from_name(args.first().copied().unwrap_or("")) else {
                return CommandResult::Err(
                    "Usage: /summon <cow|pig|…|blaze|cod|salmon|fox|bee|parrot|turtle|polarbear|goat|cavespider|husk|stray|pillager|ghast|magmacube|piglin|witherskeleton|endermite|shulker|enderdragon>"
                        .into(),
                );
            };
            let pos = ctx.player.camera.position + ctx.player.camera.forward() * 3.0;
            CommandResult::Summon(Mob::new(
                kind,
                Vec3::new(pos.x, pos.y - 1.0, pos.z),
                ctx.player.camera.yaw,
            ))
        }
        "setblock" => {
            if args.len() < 4 {
                return CommandResult::Err("Usage: /setblock <x> <y> <z> <block>".into());
            }
            let x = parse_coord(args[0], ctx.player.camera.position.x);
            let y = parse_coord(args[1], ctx.player.camera.position.y);
            let z = parse_coord(args[2], ctx.player.camera.position.z);
            let Some(block) = block_from_name(args[3]) else {
                return CommandResult::Err(format!("Bloc inconnu: {}", args[3]));
            };
            match (x, y, z) {
                (Some(x), Some(y), Some(z)) => {
                    let ix = x.floor() as i32;
                    let iy = y.floor() as i32;
                    let iz = z.floor() as i32;
                    ctx.world.set_block(ix, iy, iz, block);
                    ctx.world.mark_neighbors_dirty(ix, iy, iz);
                    if block.light_emission() > 0.0 {
                        ctx.world.mark_light_dirty(ix, iy, iz);
                    }
                    CommandResult::Ok(format!("Bloc {} @ {},{},{}", block.name(), ix, iy, iz))
                }
                _ => CommandResult::Err("Coords invalides.".into()),
            }
        }
        "difficulty" => {
            if let Some(a) = args.first() {
                *ctx.difficulty = match *a {
                    "peaceful" | "p" | "0" => Difficulty::Peaceful,
                    "easy" | "e" | "1" => Difficulty::Easy,
                    "normal" | "n" | "2" => Difficulty::Normal,
                    "hard" | "h" | "3" => Difficulty::Hard,
                    _ => {
                        return CommandResult::Err(
                            "Usage: /difficulty <peaceful|easy|normal|hard>".into(),
                        );
                    }
                };
            }
            CommandResult::Ok(format!("Difficulty: {}", ctx.difficulty.name()))
        }
        "say" => {
            if args.is_empty() {
                return CommandResult::Err("Usage: /say <message>".into());
            }
            CommandResult::Say(args.join(" "))
        }
        "dimension" => {
            use crate::dimension::Dimension;
            if let Some(a) = args.first() {
                let dim = match *a {
                    "overworld" | "ow" | "0" => Dimension::Overworld,
                    "nether" | "n" | "1" => Dimension::Nether,
                    "end" | "e" | "2" => Dimension::End,
                    _ => {
                        return CommandResult::Err(
                            "Usage: /dimension [overworld|nether|end]".into(),
                        );
                    }
                };
                if ctx.world.dimension != dim {
                    ctx.world.dimension = dim;
                    ctx.world.chunks.clear();
                    ctx.world.meshes.clear();
                    let p = ctx.player.camera.position;
                    let x = p.x.floor() as i32;
                    let y = p.y.floor() as i32;
                    let z = p.z.floor() as i32;
                    ctx.world
                        .ensure_chunk_sync(crate::world::ChunkPos::from_world(x, z));
                    if dim == Dimension::Nether {
                        for dx in -1..=1 {
                            for dz in -1..=1 {
                                ctx.world.set_block(x + dx, y - 1, z + dz, BlockId::Obsidian);
                            }
                        }
                    }
                }
                CommandResult::Ok(format!("Dimension: {}", dim.name()))
            } else {
                CommandResult::Ok(format!("Dimension: {}", ctx.world.dimension.name()))
            }
        }
        "xp" => {
            let n: f32 = args
                .first()
                .and_then(|s| s.parse().ok())
                .unwrap_or(10.0);
            ctx.player.add_xp(n);
            CommandResult::Ok(format!(
                "XP +{n:.0} → niveau {}",
                ctx.player.xp_level
            ))
        }
        "effect" => {
            let Some(name) = args.first() else {
                return CommandResult::Err("Usage: /effect <speed|…> [durée] [ampli]".into());
            };
            let Some(kind) = crate::effects::EffectKind::from_name(name) else {
                return CommandResult::Err(format!("Effet inconnu: {name}"));
            };
            let dur: f32 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(30.0);
            let amp: u8 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(0);
            ctx.player.effects.add(kind, dur, amp);
            CommandResult::Ok(format!("Effet {} {}s", kind.name(), dur))
        }
        "enchant" => {
            let level: u8 = args
                .first()
                .and_then(|s| s.parse().ok())
                .unwrap_or(1)
                .clamp(1, 4);
            let stack = ctx.player.inventory.selected_mut();
            if stack.is_empty() || !stack.id.is_tool() {
                return CommandResult::Err("Tiens un outil/arme en main.".into());
            }
            stack.enchant = level;
            let name = match level {
                1 => "Sharpness",
                2 => "Efficiency",
                3 => "Protection",
                _ => "Unbreaking",
            };
            CommandResult::Ok(format!("Enchanté: {name}"))
        }
        "locate" => {
            let kind = args.first().copied().unwrap_or("stronghold");
            let seed = ctx.world.seed;
            let (bx, bz) = crate::terrain::locate_structure(seed, kind);
            let p = ctx.player.camera.position;
            let dist = ((bx as f32 - p.x).powi(2) + (bz as f32 - p.z).powi(2)).sqrt();
            CommandResult::Ok(format!(
                "/{kind}/ ≈ {bx}, ~, {bz} (dist {dist:.0})"
            ))
        }
        "fill" => {
            if args.len() < 7 {
                return CommandResult::Err(
                    "Usage: /fill <x1> <y1> <z1> <x2> <y2> <z2> <block>".into(),
                );
            }
            let p = ctx.player.camera.position;
            let Some(ax) = parse_coord(args[0], p.x) else {
                return CommandResult::Err("Coords invalides.".into());
            };
            let Some(ay) = parse_coord(args[1], p.y) else {
                return CommandResult::Err("Coords invalides.".into());
            };
            let Some(az) = parse_coord(args[2], p.z) else {
                return CommandResult::Err("Coords invalides.".into());
            };
            let Some(bx) = parse_coord(args[3], p.x) else {
                return CommandResult::Err("Coords invalides.".into());
            };
            let Some(by) = parse_coord(args[4], p.y) else {
                return CommandResult::Err("Coords invalides.".into());
            };
            let Some(bz) = parse_coord(args[5], p.z) else {
                return CommandResult::Err("Coords invalides.".into());
            };
            let Some(block) = block_from_name(args[6]) else {
                return CommandResult::Err(format!("Bloc inconnu: {}", args[6]));
            };
            let x1 = ax.floor() as i32;
            let y1 = ay.floor() as i32;
            let z1 = az.floor() as i32;
            let x2 = bx.floor() as i32;
            let y2 = by.floor() as i32;
            let z2 = bz.floor() as i32;
            let (x1, x2) = (x1.min(x2), x1.max(x2));
            let (y1, y2) = (y1.min(y2), y1.max(y2));
            let (z1, z2) = (z1.min(z2), z1.max(z2));
            if (x2 - x1 + 1) * (y2 - y1 + 1) * (z2 - z1 + 1) > 32_768 {
                return CommandResult::Err("Zone trop grande (max 32768).".into());
            }
            let mut n = 0u32;
            for y in y1..=y2 {
                for z in z1..=z2 {
                    for x in x1..=x2 {
                        ctx.world.set_block(x, y, z, block);
                        n += 1;
                    }
                }
            }
            ctx.world.mark_neighbors_dirty(x1, y1, z1);
            CommandResult::Ok(format!("Rempli {n} blocs avec {}", block.name()))
        }
        _ => CommandResult::Err(format!(
            "Commande inconnue: /{cmd}. Tape /help"
        )),
    }
}

fn parse_coord(s: &str, relative: f32) -> Option<f32> {
    if let Some(rest) = s.strip_prefix('~') {
        if rest.is_empty() {
            Some(relative)
        } else {
            Some(relative + rest.parse::<f32>().ok()?)
        }
    } else {
        s.parse().ok()
    }
}

pub fn item_from_name(name: &str) -> Option<ItemId> {
    let n = name.to_lowercase().replace('-', "_");
    Some(match n.as_str() {
        "stone" => ItemId::Stone,
        "dirt" => ItemId::Dirt,
        "grass" => ItemId::Grass,
        "sand" => ItemId::Sand,
        "wood" | "log" | "oak_log" => ItemId::Wood,
        "leaves" => ItemId::Leaves,
        "cobblestone" | "cobble" => ItemId::Cobblestone,
        "planks" | "oak_planks" => ItemId::Planks,
        "glass" => ItemId::Glass,
        "torch" => ItemId::Torch,
        "chest" => ItemId::Chest,
        "door" | "oak_door" => ItemId::Door,
        "bed" => ItemId::Bed,
        "ladder" => ItemId::Ladder,
        "crafting_table" | "workbench" => ItemId::CraftingTable,
        "furnace" => ItemId::Furnace,
        "coal" => ItemId::Coal,
        "stick" => ItemId::Stick,
        "iron_ingot" | "iron" => ItemId::IronIngot,
        "gold_ingot" | "gold" => ItemId::GoldIngot,
        "diamond" => ItemId::Diamond,
        "iron_block" => ItemId::IronBlock,
        "gold_block" => ItemId::GoldBlock,
        "diamond_block" => ItemId::DiamondBlock,
        "bricks" | "brick" => ItemId::Bricks,
        "gravel" => ItemId::Gravel,
        "obsidian" => ItemId::Obsidian,
        "glowstone" => ItemId::Glowstone,
        "bookshelf" => ItemId::Bookshelf,
        "wool" => ItemId::Wool,
        "pumpkin" => ItemId::Pumpkin,
        "melon" => ItemId::Melon,
        "hay" => ItemId::Hay,
        "sandstone" => ItemId::Sandstone,
        "snow" => ItemId::Snow,
        "ice" => ItemId::Ice,
        "cactus" => ItemId::Cactus,
        "clay" => ItemId::Clay,
        "bread" => ItemId::Bread,
        "apple" => ItemId::Apple,
        "raw_beef" | "beef" => ItemId::RawBeef,
        "cooked_beef" | "steak" => ItemId::CookedBeef,
        "wheat" => ItemId::Wheat,
        "seeds" => ItemId::Seeds,
        "carrot" => ItemId::Carrot,
        "raw_porkchop" | "porkchop" => ItemId::RawPorkchop,
        "raw_chicken" => ItemId::RawChicken,
        "raw_rabbit" => ItemId::RawRabbit,
        "rotten_flesh" => ItemId::RottenFlesh,
        "bone" => ItemId::Bone,
        "gunpowder" => ItemId::Gunpowder,
        "string" => ItemId::String,
        "ender_pearl" => ItemId::EnderPearl,
        "feather" => ItemId::Feather,
        "leather" => ItemId::Leather,
        "bow" => ItemId::Bow,
        "arrow" => ItemId::Arrow,
        "flint" => ItemId::Flint,
        "flint_and_steel" | "flintandsteel" => ItemId::FlintAndSteel,
        "bucket" => ItemId::Bucket,
        "boat" => ItemId::Boat,
        "tnt" => ItemId::TNT,
        "bone_meal" | "bonemeal" => ItemId::BoneMeal,
        "potato" => ItemId::Potato,
        "slimeball" => ItemId::Slimeball,
        "netherrack" => ItemId::Netherrack,
        "iron_helmet" => ItemId::IronHelmet,
        "iron_chestplate" => ItemId::IronChestplate,
        "diamond_helmet" => ItemId::DiamondHelmet,
        "diamond_chestplate" => ItemId::DiamondChestplate,
        "wooden_hoe" => ItemId::WoodenHoe,
        "stone_hoe" => ItemId::StoneHoe,
        "iron_hoe" => ItemId::IronHoe,
        "diamond_hoe" => ItemId::DiamondHoe,
        "wooden_pickaxe" => ItemId::WoodenPickaxe,
        "stone_pickaxe" => ItemId::StonePickaxe,
        "iron_pickaxe" => ItemId::IronPickaxe,
        "diamond_pickaxe" => ItemId::DiamondPickaxe,
        "wooden_axe" => ItemId::WoodenAxe,
        "stone_axe" => ItemId::StoneAxe,
        "iron_axe" => ItemId::IronAxe,
        "diamond_axe" => ItemId::DiamondAxe,
        "wooden_shovel" => ItemId::WoodenShovel,
        "stone_shovel" => ItemId::StoneShovel,
        "iron_shovel" => ItemId::IronShovel,
        "diamond_shovel" => ItemId::DiamondShovel,
        "wooden_sword" => ItemId::WoodenSword,
        "stone_sword" => ItemId::StoneSword,
        "iron_sword" => ItemId::IronSword,
        "diamond_sword" => ItemId::DiamondSword,
        "coal_ore" => ItemId::CoalOre,
        "iron_ore" => ItemId::IronOre,
        "gold_ore" => ItemId::GoldOre,
        "diamond_ore" => ItemId::DiamondOre,
        "blaze_rod" | "blazerod" => ItemId::BlazeRod,
        "emerald" => ItemId::Emerald,
        "raw_cod" | "cod" => ItemId::RawCod,
        "raw_salmon" | "salmon" => ItemId::RawSalmon,
        "spider_eye" | "spidereye" => ItemId::SpiderEye,
        "spawner" => ItemId::Spawner,
        "mossy_cobble" | "mossy_cobblestone" => ItemId::MossyCobble,
        "rail" => ItemId::Rail,
        "deepslate" => ItemId::Deepslate,
        "copper_ore" => ItemId::CopperOre,
        "copper_block" => ItemId::CopperBlock,
        "copper_ingot" => ItemId::CopperIngot,
        "enchanting_table" | "enchantment_table" => ItemId::EnchantingTable,
        "anvil" => ItemId::Anvil,
        "brewing_stand" => ItemId::BrewingStand,
        "lapis" | "lapis_lazuli" => ItemId::LapisLazuli,
        "lapis_block" => ItemId::LapisBlock,
        "stone_bricks" | "stonebricks" => ItemId::StoneBricks,
        "hopper" => ItemId::Hopper,
        "fence" => ItemId::Fence,
        "fishing_rod" | "rod" => ItemId::FishingRod,
        "potion" => ItemId::Potion,
        "minecart" => ItemId::Minecart,
        "shield" => ItemId::Shield,
        "book" => ItemId::Book,
        "paper" => ItemId::Paper,
        "compass" => ItemId::Compass,
        "clock" => ItemId::Clock,
        "map" => ItemId::Map,
        "eye_of_ender" => ItemId::EyeOfEnder,
        "piston" => ItemId::Piston,
        "sticky_piston" => ItemId::StickyPiston,
        "purpur" => ItemId::Purpur,
        "blackstone" => ItemId::Blackstone,
        "prismarine" => ItemId::Prismarine,
        "sculk" => ItemId::Sculk,
        "mangrove_log" => ItemId::MangroveLog,
        "sea_lantern" => ItemId::SeaLantern,
        "elytra" => ItemId::Elytra,
        "red_dye" => ItemId::RedDye,
        "blue_dye" => ItemId::BlueDye,
        "yellow_dye" => ItemId::YellowDye,
        "green_dye" => ItemId::GreenDye,
        "black_dye" => ItemId::BlackDye,
        "white_dye" => ItemId::WhiteDye,
        "red_wool" => ItemId::RedWool,
        "blue_wool" => ItemId::BlueWool,
        "yellow_wool" => ItemId::YellowWool,
        "green_wool" => ItemId::GreenWool,
        "black_wool" => ItemId::BlackWool,
        "oak_stairs" => ItemId::OakStairs,
        "stone_stairs" => ItemId::StoneStairs,
        "soul_sand" => ItemId::SoulSand,
        "end_crystal" => ItemId::EndCrystal,
        _ => return None,
    })
}

pub fn block_from_name(name: &str) -> Option<BlockId> {
    item_from_name(name).and_then(|i| i.as_block()).or_else(|| {
        let n = name.to_lowercase();
        Some(match n.as_str() {
            "water" => BlockId::Water,
            "lava" => BlockId::Lava,
            "bedrock" => BlockId::Bedrock,
            "air" => BlockId::Air,
            "farmland" => BlockId::Farmland,
            "spawner" => BlockId::Spawner,
            "rail" => BlockId::Rail,
            "deepslate" => BlockId::Deepslate,
            "mossy_cobble" => BlockId::MossyCobble,
            "stone_bricks" => BlockId::StoneBricks,
            "enchanting_table" => BlockId::EnchantingTable,
            "anvil" => BlockId::Anvil,
            "brewing_stand" => BlockId::BrewingStand,
            "hopper" => BlockId::Hopper,
            "end_portal_frame" => BlockId::EndPortalFrame,
            _ => return None,
        })
    })
}

/// Tous les items placeables / utiles pour le créatif.
pub fn creative_palette() -> Vec<ItemId> {
    vec![
        ItemId::Grass,
        ItemId::Dirt,
        ItemId::Stone,
        ItemId::Cobblestone,
        ItemId::Sand,
        ItemId::Gravel,
        ItemId::Sandstone,
        ItemId::Wood,
        ItemId::Planks,
        ItemId::Leaves,
        ItemId::Glass,
        ItemId::Bricks,
        ItemId::Clay,
        ItemId::Snow,
        ItemId::Ice,
        ItemId::Cactus,
        ItemId::Pumpkin,
        ItemId::Melon,
        ItemId::Hay,
        ItemId::Wool,
        ItemId::Bookshelf,
        ItemId::CraftingTable,
        ItemId::Furnace,
        ItemId::Chest,
        ItemId::Door,
        ItemId::Bed,
        ItemId::Ladder,
        ItemId::Torch,
        ItemId::Glowstone,
        ItemId::Obsidian,
        ItemId::CoalOre,
        ItemId::IronOre,
        ItemId::GoldOre,
        ItemId::DiamondOre,
        ItemId::IronBlock,
        ItemId::GoldBlock,
        ItemId::DiamondBlock,
        ItemId::Coal,
        ItemId::IronIngot,
        ItemId::GoldIngot,
        ItemId::Diamond,
        ItemId::Stick,
        ItemId::Bread,
        ItemId::Apple,
        ItemId::RawBeef,
        ItemId::CookedBeef,
        ItemId::RawPorkchop,
        ItemId::RawChicken,
        ItemId::RawRabbit,
        ItemId::Carrot,
        ItemId::Wheat,
        ItemId::Seeds,
        ItemId::Potato,
        ItemId::Carrot,
        ItemId::Leather,
        ItemId::Flint,
        ItemId::FlintAndSteel,
        ItemId::Bow,
        ItemId::Arrow,
        ItemId::Bucket,
        ItemId::Boat,
        ItemId::TNT,
        ItemId::BoneMeal,
        ItemId::Gunpowder,
        ItemId::String,
        ItemId::Obsidian,
        ItemId::Netherrack,
        ItemId::Glowstone,
        ItemId::LeatherHelmet,
        ItemId::LeatherChestplate,
        ItemId::IronHelmet,
        ItemId::IronChestplate,
        ItemId::IronLeggings,
        ItemId::IronBoots,
        ItemId::DiamondSword,
        ItemId::DiamondPickaxe,
        ItemId::Piston,
        ItemId::StickyPiston,
        ItemId::Hopper,
        ItemId::Rail,
        ItemId::EnchantingTable,
        ItemId::Anvil,
        ItemId::BrewingStand,
        ItemId::Elytra,
        ItemId::Purpur,
        ItemId::Blackstone,
        ItemId::Prismarine,
        ItemId::SeaLantern,
        ItemId::Sculk,
        ItemId::MangroveLog,
        ItemId::Spawner,
        ItemId::FishingRod,
        ItemId::RottenFlesh,
        ItemId::Bone,
        ItemId::Gunpowder,
        ItemId::String,
        ItemId::EnderPearl,
        ItemId::WoodenHoe,
        ItemId::IronHoe,
        ItemId::DiamondHoe,
        ItemId::WoodenPickaxe,
        ItemId::StonePickaxe,
        ItemId::IronPickaxe,
        ItemId::DiamondPickaxe,
        ItemId::WoodenAxe,
        ItemId::IronAxe,
        ItemId::DiamondAxe,
        ItemId::WoodenShovel,
        ItemId::IronShovel,
        ItemId::WoodenSword,
        ItemId::IronSword,
        ItemId::DiamondSword,
        ItemId::RedDye,
        ItemId::BlueDye,
        ItemId::YellowDye,
        ItemId::GreenDye,
        ItemId::BlackDye,
        ItemId::WhiteDye,
        ItemId::RedWool,
        ItemId::BlueWool,
        ItemId::YellowWool,
        ItemId::GreenWool,
        ItemId::BlackWool,
        ItemId::OakStairs,
        ItemId::StoneStairs,
        ItemId::SoulSand,
        ItemId::EndCrystal,
    ]
}
