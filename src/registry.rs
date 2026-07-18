use crate::crafting::Recipe;
use crate::item::ItemId;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

/// Data-driven registry for blocks/items/recipes — ready for Java mod ports.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Registry {
    pub item_names: HashMap<String, u16>,
    pub block_names: HashMap<String, u16>,
    pub recipes: Vec<Recipe>,
    pub mod_meta: Vec<ModMeta>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ModMeta {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
}

impl Registry {
    pub fn builtin() -> Self {
        let mut reg = Self::default();
        let items = [
            ("air", ItemId::Air),
            ("grass", ItemId::Grass),
            ("dirt", ItemId::Dirt),
            ("stone", ItemId::Stone),
            ("sand", ItemId::Sand),
            ("wood", ItemId::Wood),
            ("leaves", ItemId::Leaves),
            ("cobblestone", ItemId::Cobblestone),
            ("planks", ItemId::Planks),
            ("glass", ItemId::Glass),
            ("coal_ore", ItemId::CoalOre),
            ("iron_ore", ItemId::IronOre),
            ("gold_ore", ItemId::GoldOre),
            ("diamond_ore", ItemId::DiamondOre),
            ("crafting_table", ItemId::CraftingTable),
            ("furnace", ItemId::Furnace),
            ("sandstone", ItemId::Sandstone),
            ("snow", ItemId::Snow),
            ("ice", ItemId::Ice),
            ("cactus", ItemId::Cactus),
            ("clay", ItemId::Clay),
            ("gravel", ItemId::Gravel),
            ("bricks", ItemId::Bricks),
            ("chest", ItemId::Chest),
            ("door", ItemId::Door),
            ("bed", ItemId::Bed),
            ("ladder", ItemId::Ladder),
            ("iron_block", ItemId::IronBlock),
            ("gold_block", ItemId::GoldBlock),
            ("diamond_block", ItemId::DiamondBlock),
            ("bookshelf", ItemId::Bookshelf),
            ("glowstone", ItemId::Glowstone),
            ("obsidian", ItemId::Obsidian),
            ("pumpkin", ItemId::Pumpkin),
            ("melon", ItemId::Melon),
            ("hay", ItemId::Hay),
            ("wool", ItemId::Wool),
            ("stick", ItemId::Stick),
            ("coal", ItemId::Coal),
            ("iron_ingot", ItemId::IronIngot),
            ("gold_ingot", ItemId::GoldIngot),
            ("diamond", ItemId::Diamond),
            ("torch", ItemId::Torch),
            ("wooden_pickaxe", ItemId::WoodenPickaxe),
            ("stone_pickaxe", ItemId::StonePickaxe),
            ("iron_pickaxe", ItemId::IronPickaxe),
            ("diamond_pickaxe", ItemId::DiamondPickaxe),
            ("golden_pickaxe", ItemId::GoldenPickaxe),
            ("wooden_axe", ItemId::WoodenAxe),
            ("stone_axe", ItemId::StoneAxe),
            ("iron_axe", ItemId::IronAxe),
            ("diamond_axe", ItemId::DiamondAxe),
            ("golden_axe", ItemId::GoldenAxe),
            ("wooden_shovel", ItemId::WoodenShovel),
            ("stone_shovel", ItemId::StoneShovel),
            ("iron_shovel", ItemId::IronShovel),
            ("diamond_shovel", ItemId::DiamondShovel),
            ("golden_shovel", ItemId::GoldenShovel),
            ("wooden_sword", ItemId::WoodenSword),
            ("stone_sword", ItemId::StoneSword),
            ("iron_sword", ItemId::IronSword),
            ("diamond_sword", ItemId::DiamondSword),
            ("golden_sword", ItemId::GoldenSword),
            ("wooden_hoe", ItemId::WoodenHoe),
            ("stone_hoe", ItemId::StoneHoe),
            ("iron_hoe", ItemId::IronHoe),
            ("diamond_hoe", ItemId::DiamondHoe),
            ("bread", ItemId::Bread),
            ("apple", ItemId::Apple),
            ("cooked_beef", ItemId::CookedBeef),
            ("raw_beef", ItemId::RawBeef),
            ("wheat", ItemId::Wheat),
            ("seeds", ItemId::Seeds),
            ("carrot", ItemId::Carrot),
            ("raw_porkchop", ItemId::RawPorkchop),
            ("raw_chicken", ItemId::RawChicken),
            ("raw_rabbit", ItemId::RawRabbit),
            ("rotten_flesh", ItemId::RottenFlesh),
            ("bone", ItemId::Bone),
            ("gunpowder", ItemId::Gunpowder),
            ("string", ItemId::String),
            ("ender_pearl", ItemId::EnderPearl),
            ("feather", ItemId::Feather),
            ("golden_hoe", ItemId::GoldenHoe),
            ("leather", ItemId::Leather),
            ("bow", ItemId::Bow),
            ("arrow", ItemId::Arrow),
            ("flint", ItemId::Flint),
            ("flint_and_steel", ItemId::FlintAndSteel),
            ("bucket", ItemId::Bucket),
            ("water_bucket", ItemId::WaterBucket),
            ("lava_bucket", ItemId::LavaBucket),
            ("boat", ItemId::Boat),
            ("potato", ItemId::Potato),
            ("baked_potato", ItemId::BakedPotato),
            ("cooked_porkchop", ItemId::CookedPorkchop),
            ("cooked_chicken", ItemId::CookedChicken),
            ("cooked_rabbit", ItemId::CookedRabbit),
            ("bone_meal", ItemId::BoneMeal),
            ("slimeball", ItemId::Slimeball),
            ("glowstone_dust", ItemId::GlowstoneDust),
            ("tnt", ItemId::TNT),
            ("netherrack", ItemId::Netherrack),
            ("shears", ItemId::Shears),
            ("milk_bucket", ItemId::MilkBucket),
            ("redstone", ItemId::Redstone),
            ("redstone_torch", ItemId::RedstoneTorch),
            ("lever", ItemId::Lever),
            ("blaze_rod", ItemId::BlazeRod),
            ("emerald", ItemId::Emerald),
            ("raw_cod", ItemId::RawCod),
            ("raw_salmon", ItemId::RawSalmon),
            ("spider_eye", ItemId::SpiderEye),
            ("sugar_cane", ItemId::SugarCane),
            ("pumpkin_seeds", ItemId::PumpkinSeeds),
            ("melon_seeds", ItemId::MelonSeeds),
            ("oak_slab", ItemId::OakSlab),
            ("stone_slab", ItemId::StoneSlab),
            ("blast_furnace", ItemId::BlastFurnace),
            ("smoker", ItemId::Smoker),
            ("ancient_debris", ItemId::AncientDebris),
            ("netherite_block", ItemId::NetheriteBlock),
            ("end_portal_frame", ItemId::EndPortalFrame),
            ("shield", ItemId::Shield),
            ("paper", ItemId::Paper),
            ("book", ItemId::Book),
            ("map", ItemId::Map),
            ("compass", ItemId::Compass),
            ("clock", ItemId::Clock),
            ("eye_of_ender", ItemId::EyeOfEnder),
            ("netherite_scrap", ItemId::NetheriteScrap),
            ("netherite_ingot", ItemId::NetheriteIngot),
            ("netherite_sword", ItemId::NetheriteSword),
            ("netherite_pickaxe", ItemId::NetheritePickaxe),
            ("netherite_axe", ItemId::NetheriteAxe),
            ("netherite_shovel", ItemId::NetheriteShovel),
            ("netherite_hoe", ItemId::NetheriteHoe),
            ("netherite_helmet", ItemId::NetheriteHelmet),
            ("netherite_chestplate", ItemId::NetheriteChestplate),
            ("netherite_leggings", ItemId::NetheriteLeggings),
            ("netherite_boots", ItemId::NetheriteBoots),
            ("spawner", ItemId::Spawner),
            ("mossy_cobble", ItemId::MossyCobble),
            ("rail", ItemId::Rail),
            ("deepslate", ItemId::Deepslate),
            ("copper_ore", ItemId::CopperOre),
            ("copper_block", ItemId::CopperBlock),
            ("copper_ingot", ItemId::CopperIngot),
            ("enchanting_table", ItemId::EnchantingTable),
            ("anvil", ItemId::Anvil),
            ("brewing_stand", ItemId::BrewingStand),
            ("lapis_lazuli", ItemId::LapisLazuli),
            ("lapis_block", ItemId::LapisBlock),
            ("stone_bricks", ItemId::StoneBricks),
            ("hopper", ItemId::Hopper),
            ("fence", ItemId::Fence),
            ("fishing_rod", ItemId::FishingRod),
            ("potion", ItemId::Potion),
            ("minecart", ItemId::Minecart),
            ("piston", ItemId::Piston),
            ("sticky_piston", ItemId::StickyPiston),
            ("purpur", ItemId::Purpur),
            ("blackstone", ItemId::Blackstone),
            ("prismarine", ItemId::Prismarine),
            ("sculk", ItemId::Sculk),
            ("mangrove_log", ItemId::MangroveLog),
            ("sea_lantern", ItemId::SeaLantern),
            ("elytra", ItemId::Elytra),
            ("red_dye", ItemId::RedDye),
            ("blue_dye", ItemId::BlueDye),
            ("yellow_dye", ItemId::YellowDye),
            ("green_dye", ItemId::GreenDye),
            ("black_dye", ItemId::BlackDye),
            ("white_dye", ItemId::WhiteDye),
            ("red_wool", ItemId::RedWool),
            ("blue_wool", ItemId::BlueWool),
            ("yellow_wool", ItemId::YellowWool),
            ("green_wool", ItemId::GreenWool),
            ("black_wool", ItemId::BlackWool),
            ("oak_stairs", ItemId::OakStairs),
            ("stone_stairs", ItemId::StoneStairs),
            ("soul_sand", ItemId::SoulSand),
            ("end_crystal", ItemId::EndCrystal),
            ("leather_helmet", ItemId::LeatherHelmet),
            ("leather_chestplate", ItemId::LeatherChestplate),
            ("leather_leggings", ItemId::LeatherLeggings),
            ("leather_boots", ItemId::LeatherBoots),
            ("iron_helmet", ItemId::IronHelmet),
            ("iron_chestplate", ItemId::IronChestplate),
            ("iron_leggings", ItemId::IronLeggings),
            ("iron_boots", ItemId::IronBoots),
            ("golden_helmet", ItemId::GoldenHelmet),
            ("golden_chestplate", ItemId::GoldenChestplate),
            ("golden_leggings", ItemId::GoldenLeggings),
            ("golden_boots", ItemId::GoldenBoots),
            ("diamond_helmet", ItemId::DiamondHelmet),
            ("diamond_chestplate", ItemId::DiamondChestplate),
            ("diamond_leggings", ItemId::DiamondLeggings),
            ("diamond_boots", ItemId::DiamondBoots),
        ];
        for (name, id) in items {
            reg.item_names.insert(name.into(), id.as_u16());
            reg.block_names.insert(name.into(), id.as_u16());
        }

        reg.recipes = builtin_recipes();
        reg.mod_meta.push(ModMeta {
            id: "mc-rust".into(),
            name: "MC-Rust Core".into(),
            version: "1.0.0".into(),
            description: "Contenu vanilla de base.".into(),
        });
        reg
    }

    pub fn load_with_mods(data_dir: &Path) -> Self {
        let mut reg = Self::builtin();
        let recipes_path = data_dir.join("recipes.json");
        if recipes_path.exists() {
            if let Ok(text) = std::fs::read_to_string(&recipes_path) {
                if let Ok(extra) = serde_json::from_str::<Vec<Recipe>>(&text) {
                    reg.recipes.extend(extra);
                }
            }
        }
        let mods_dir = data_dir.join("mods");
        if mods_dir.is_dir() {
            if let Ok(entries) = std::fs::read_dir(&mods_dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.extension().and_then(|e| e.to_str()) == Some("json") {
                        if let Ok(text) = std::fs::read_to_string(&path) {
                            if let Ok(pack) = serde_json::from_str::<ModPack>(&text) {
                                for (name, id) in pack.items {
                                    reg.item_names.insert(name, id);
                                }
                                for (name, id) in pack.blocks {
                                    reg.block_names.insert(name, id);
                                }
                                reg.recipes.extend(pack.recipes);
                                reg.mod_meta.push(pack.meta);
                                log::info!("Mod chargé: {}", path.display());
                            }
                        }
                    }
                }
            }
        }
        reg
    }

    pub fn item_by_name(&self, name: &str) -> Option<ItemId> {
        self.item_names
            .get(name)
            .copied()
            .map(ItemId::from_u16)
    }
}

#[derive(Deserialize)]
struct ModPack {
    meta: ModMeta,
    #[serde(default)]
    items: HashMap<String, u16>,
    #[serde(default)]
    blocks: HashMap<String, u16>,
    #[serde(default)]
    recipes: Vec<Recipe>,
}

fn r(id: &str, pattern: &[&str], w: u8, h: u8, result: &str, count: u8) -> Recipe {
    Recipe {
        id: id.into(),
        pattern: pattern.iter().map(|s| (*s).into()).collect(),
        width: w,
        height: h,
        result: result.into(),
        result_count: count,
    }
}

/// Tool recipes for a material (pick / axe / shovel / sword).
fn tool_set(mat: &str, prefix: &str) -> Vec<Recipe> {
    vec![
        r(
            &format!("{prefix}_pickaxe"),
            &[mat, mat, mat, "", "stick", "", "", "stick", ""],
            3,
            3,
            &format!("{prefix}_pickaxe"),
            1,
        ),
        r(
            &format!("{prefix}_axe"),
            &[mat, mat, "", mat, "stick", "", "", "stick", ""],
            3,
            3,
            &format!("{prefix}_axe"),
            1,
        ),
        r(
            &format!("{prefix}_axe_mirrored"),
            &["", mat, mat, "", "stick", mat, "", "stick", ""],
            3,
            3,
            &format!("{prefix}_axe"),
            1,
        ),
        r(
            &format!("{prefix}_shovel"),
            &[mat, "", "", "stick", "", "", "stick", "", ""],
            3,
            3,
            &format!("{prefix}_shovel"),
            1,
        ),
        r(
            &format!("{prefix}_sword"),
            &[mat, "", "", mat, "", "", "stick", "", ""],
            3,
            3,
            &format!("{prefix}_sword"),
            1,
        ),
    ]
}

fn hoe_set(mat: &str, prefix: &str) -> Vec<Recipe> {
    vec![
        r(
            &format!("{prefix}_hoe"),
            &[mat, mat, "", "", "stick", "", "", "stick", ""],
            3,
            3,
            &format!("{prefix}_hoe"),
            1,
        ),
        r(
            &format!("{prefix}_hoe_mirrored"),
            &["", mat, mat, "", "stick", "", "", "stick", ""],
            3,
            3,
            &format!("{prefix}_hoe"),
            1,
        ),
    ]
}

fn armor_set(mat: &str, prefix: &str) -> Vec<Recipe> {
    vec![
        r(
            &format!("{prefix}_helmet"),
            &[mat, mat, mat, mat, "", mat],
            3,
            2,
            &format!("{prefix}_helmet"),
            1,
        ),
        r(
            &format!("{prefix}_chestplate"),
            &[mat, "", mat, mat, mat, mat, mat, mat, mat],
            3,
            3,
            &format!("{prefix}_chestplate"),
            1,
        ),
        r(
            &format!("{prefix}_leggings"),
            &[mat, mat, mat, mat, "", mat, mat, "", mat],
            3,
            3,
            &format!("{prefix}_leggings"),
            1,
        ),
        r(
            &format!("{prefix}_boots"),
            &[mat, "", mat, mat, "", mat],
            3,
            2,
            &format!("{prefix}_boots"),
            1,
        ),
    ]
}

fn builtin_recipes() -> Vec<Recipe> {
    let mut recipes = vec![
        r("planks_from_wood", &["wood"], 1, 1, "planks", 4),
        r("sticks", &["planks", "planks"], 1, 2, "stick", 4),
        r(
            "crafting_table",
            &["planks", "planks", "planks", "planks"],
            2,
            2,
            "crafting_table",
            1,
        ),
        r(
            "furnace",
            &[
                "cobblestone",
                "cobblestone",
                "cobblestone",
                "cobblestone",
                "",
                "cobblestone",
                "cobblestone",
                "cobblestone",
                "cobblestone",
            ],
            3,
            3,
            "furnace",
            1,
        ),
        r("sandstone", &["sand", "sand", "sand", "sand"], 2, 2, "sandstone", 1),
        r("torch", &["coal", "stick"], 1, 2, "torch", 4),
        r(
            "chest",
            &[
                "planks", "planks", "planks", "planks", "", "planks", "planks", "planks",
                "planks",
            ],
            3,
            3,
            "chest",
            1,
        ),
        r(
            "door",
            &["planks", "planks", "planks", "planks", "planks", "planks"],
            2,
            3,
            "door",
            3,
        ),
        r(
            "bed",
            &["wool", "wool", "wool", "planks", "planks", "planks"],
            3,
            2,
            "bed",
            1,
        ),
        r("ladder", &["stick", "", "stick", "stick", "stick", "stick", "stick", "", "stick"], 3, 3, "ladder", 3),
        r("bread", &["wheat", "wheat", "wheat"], 3, 1, "bread", 1),
        r(
            "iron_block",
            &[
                "iron_ingot",
                "iron_ingot",
                "iron_ingot",
                "iron_ingot",
                "iron_ingot",
                "iron_ingot",
                "iron_ingot",
                "iron_ingot",
                "iron_ingot",
            ],
            3,
            3,
            "iron_block",
            1,
        ),
        r(
            "gold_block",
            &[
                "gold_ingot",
                "gold_ingot",
                "gold_ingot",
                "gold_ingot",
                "gold_ingot",
                "gold_ingot",
                "gold_ingot",
                "gold_ingot",
                "gold_ingot",
            ],
            3,
            3,
            "gold_block",
            1,
        ),
        r(
            "diamond_block",
            &[
                "diamond", "diamond", "diamond", "diamond", "diamond", "diamond", "diamond",
                "diamond", "diamond",
            ],
            3,
            3,
            "diamond_block",
            1,
        ),
        r(
            "bookshelf",
            &[
                "planks", "planks", "planks", "wheat", "wheat", "wheat", "planks", "planks",
                "planks",
            ],
            3,
            3,
            "bookshelf",
            1,
        ),
        // Combat & utilitaires (wiki)
        r(
            "bow",
            &["", "stick", "string", "stick", "", "string", "", "stick", "string"],
            3,
            3,
            "bow",
            1,
        ),
        r(
            "bow_mirrored",
            &["string", "stick", "", "string", "", "stick", "string", "stick", ""],
            3,
            3,
            "bow",
            1,
        ),
        r("arrow", &["flint", "stick", "feather"], 1, 3, "arrow", 4),
        r("flint_and_steel", &["iron_ingot", "flint"], 2, 1, "flint_and_steel", 1),
        r("bucket", &["iron_ingot", "", "iron_ingot", "", "iron_ingot", ""], 3, 2, "bucket", 1),
        r(
            "boat",
            &["planks", "", "planks", "planks", "planks", "planks"],
            3,
            2,
            "boat",
            1,
        ),
        r(
            "tnt",
            &[
                "gunpowder", "sand", "gunpowder", "sand", "gunpowder", "sand", "gunpowder", "sand",
                "gunpowder",
            ],
            3,
            3,
            "tnt",
            1,
        ),
        r("bone_meal", &["bone"], 1, 1, "bone_meal", 3),
        r("shears", &["", "iron_ingot", "iron_ingot", ""], 2, 2, "shears", 1),
        r(
            "redstone_torch",
            &["redstone", "stick"],
            1,
            2,
            "redstone_torch",
            1,
        ),
        r("lever", &["stick", "cobblestone"], 1, 2, "lever", 1),
        r("pumpkin_seeds", &["pumpkin"], 1, 1, "pumpkin_seeds", 4),
        r("melon_seeds", &["melon"], 1, 1, "melon_seeds", 4),
        r(
            "glowstone",
            &["glowstone_dust", "glowstone_dust", "glowstone_dust", "glowstone_dust"],
            2,
            2,
            "glowstone",
            1,
        ),
        r(
            "paper",
            &["sugar_cane", "sugar_cane", "sugar_cane"],
            3,
            1,
            "paper",
            3,
        ),
        r(
            "book",
            &["paper", "paper", "paper", "leather"],
            2,
            2,
            "book",
            1,
        ),
        r(
            "compass",
            &["", "iron_ingot", "", "iron_ingot", "redstone", "iron_ingot", "", "iron_ingot", ""],
            3,
            3,
            "compass",
            1,
        ),
        r(
            "clock",
            &["", "gold_ingot", "", "gold_ingot", "redstone", "gold_ingot", "", "gold_ingot", ""],
            3,
            3,
            "clock",
            1,
        ),
        r("map", &["paper", "paper", "paper", "paper", "compass", "paper", "paper", "paper", "paper"], 3, 3, "map", 1),
        r(
            "shield",
            &["planks", "iron_ingot", "planks", "planks", "planks", "planks", "", "planks", ""],
            3,
            3,
            "shield",
            1,
        ),
        r("oak_slab", &["planks", "planks", "planks"], 3, 1, "oak_slab", 6),
        r("stone_slab", &["stone", "stone", "stone"], 3, 1, "stone_slab", 6),
        r(
            "blast_furnace",
            &[
                "iron_ingot", "iron_ingot", "iron_ingot", "iron_ingot", "furnace", "iron_ingot",
                "stone", "stone", "stone",
            ],
            3,
            3,
            "blast_furnace",
            1,
        ),
        r(
            "smoker",
            &["", "wood", "", "wood", "furnace", "wood", "", "wood", ""],
            3,
            3,
            "smoker",
            1,
        ),
        r(
            "netherite_ingot",
            &[
                "netherite_scrap", "netherite_scrap", "netherite_scrap", "netherite_scrap",
                "gold_ingot", "gold_ingot", "gold_ingot", "gold_ingot", "",
            ],
            3,
            3,
            "netherite_ingot",
            1,
        ),
        // Upgrade diamant → netherite (smithing simplifié en craft 2×1)
        r("netherite_sword", &["diamond_sword", "netherite_ingot"], 1, 2, "netherite_sword", 1),
        r("netherite_pickaxe", &["diamond_pickaxe", "netherite_ingot"], 1, 2, "netherite_pickaxe", 1),
        r("netherite_axe", &["diamond_axe", "netherite_ingot"], 1, 2, "netherite_axe", 1),
        r("netherite_shovel", &["diamond_shovel", "netherite_ingot"], 1, 2, "netherite_shovel", 1),
        r("netherite_hoe", &["diamond_hoe", "netherite_ingot"], 1, 2, "netherite_hoe", 1),
        r("netherite_helmet", &["diamond_helmet", "netherite_ingot"], 1, 2, "netherite_helmet", 1),
        r("netherite_chestplate", &["diamond_chestplate", "netherite_ingot"], 1, 2, "netherite_chestplate", 1),
        r("netherite_leggings", &["diamond_leggings", "netherite_ingot"], 1, 2, "netherite_leggings", 1),
        r("netherite_boots", &["diamond_boots", "netherite_ingot"], 1, 2, "netherite_boots", 1),
        r(
            "netherite_block",
            &[
                "netherite_ingot", "netherite_ingot", "netherite_ingot", "netherite_ingot",
                "netherite_ingot", "netherite_ingot", "netherite_ingot", "netherite_ingot",
                "netherite_ingot",
            ],
            3,
            3,
            "netherite_block",
            1,
        ),
        r(
            "eye_of_ender",
            &["ender_pearl", "blaze_rod"],
            1,
            2,
            "eye_of_ender",
            1,
        ),
        r(
            "enchanting_table",
            &["", "book", "", "diamond", "obsidian", "diamond", "obsidian", "obsidian", "obsidian"],
            3,
            3,
            "enchanting_table",
            1,
        ),
        r(
            "anvil",
            &["iron_block", "iron_block", "iron_block", "", "iron_ingot", "", "iron_ingot", "iron_ingot", "iron_ingot"],
            3,
            3,
            "anvil",
            1,
        ),
        r(
            "brewing_stand",
            &["", "blaze_rod", "", "cobblestone", "cobblestone", "cobblestone"],
            3,
            2,
            "brewing_stand",
            1,
        ),
        r("rail", &["iron_ingot", "", "iron_ingot", "iron_ingot", "stick", "iron_ingot", "iron_ingot", "", "iron_ingot"], 3, 3, "rail", 16),
        r("hopper", &["iron_ingot", "", "iron_ingot", "iron_ingot", "chest", "iron_ingot", "", "iron_ingot", ""], 3, 3, "hopper", 1),
        r("fence", &["planks", "stick", "planks", "planks", "stick", "planks"], 3, 2, "fence", 3),
        r("fishing_rod", &["", "", "stick", "", "string", "stick", "stick", "", "string"], 3, 3, "fishing_rod", 1),
        r("minecart", &["iron_ingot", "", "iron_ingot", "iron_ingot", "iron_ingot", "iron_ingot"], 3, 2, "minecart", 1),
        r("stone_bricks", &["stone", "stone", "stone", "stone"], 2, 2, "stone_bricks", 4),
        r("copper_block", &["copper_ingot", "copper_ingot", "copper_ingot", "copper_ingot", "copper_ingot", "copper_ingot", "copper_ingot", "copper_ingot", "copper_ingot"], 3, 3, "copper_block", 1),
        r("lapis_block", &["lapis_lazuli", "lapis_lazuli", "lapis_lazuli", "lapis_lazuli", "lapis_lazuli", "lapis_lazuli", "lapis_lazuli", "lapis_lazuli", "lapis_lazuli"], 3, 3, "lapis_block", 1),
        r("potion", &["glass", "spider_eye", "glass"], 3, 1, "potion", 1),
        r(
            "piston",
            &[
                "planks", "planks", "planks", "cobblestone", "iron_ingot", "cobblestone",
                "cobblestone", "redstone", "cobblestone",
            ],
            3,
            3,
            "piston",
            1,
        ),
        r("sticky_piston", &["slimeball", "piston"], 1, 2, "sticky_piston", 1),
        r(
            "sea_lantern",
            &["prismarine", "prismarine", "prismarine", "prismarine"],
            2,
            2,
            "sea_lantern",
            1,
        ),
        // Teintures
        r("white_dye", &["bone_meal"], 1, 1, "white_dye", 2),
        r("red_dye", &["redstone"], 1, 1, "red_dye", 1),
        r("blue_dye", &["lapis_lazuli"], 1, 1, "blue_dye", 1),
        r("yellow_dye", &["glowstone_dust"], 1, 1, "yellow_dye", 1),
        r("green_dye", &["cactus"], 1, 1, "green_dye", 1),
        r("black_dye", &["coal"], 1, 1, "black_dye", 1),
        // Laine teintée
        r("red_wool", &["red_dye", "wool"], 1, 2, "red_wool", 1),
        r("blue_wool", &["blue_dye", "wool"], 1, 2, "blue_wool", 1),
        r("yellow_wool", &["yellow_dye", "wool"], 1, 2, "yellow_wool", 1),
        r("green_wool", &["green_dye", "wool"], 1, 2, "green_wool", 1),
        r("black_wool", &["black_dye", "wool"], 1, 2, "black_wool", 1),
        // Escaliers
        r(
            "oak_stairs",
            &[
                "planks", "", "", "planks", "planks", "", "planks", "planks", "planks",
            ],
            3,
            3,
            "oak_stairs",
            4,
        ),
        r(
            "stone_stairs",
            &[
                "cobblestone", "", "", "cobblestone", "cobblestone", "", "cobblestone",
                "cobblestone", "cobblestone",
            ],
            3,
            3,
            "stone_stairs",
            4,
        ),
        // Sable des âmes
        r("soul_sand", &["sand", "coal"], 1, 2, "soul_sand", 1),
    ];

    recipes.extend(tool_set("planks", "wooden"));
    recipes.extend(tool_set("cobblestone", "stone"));
    recipes.extend(tool_set("iron_ingot", "iron"));
    recipes.extend(tool_set("gold_ingot", "golden"));
    recipes.extend(tool_set("diamond", "diamond"));
    recipes.extend(hoe_set("planks", "wooden"));
    recipes.extend(hoe_set("cobblestone", "stone"));
    recipes.extend(hoe_set("iron_ingot", "iron"));
    recipes.extend(hoe_set("diamond", "diamond"));
    recipes.extend(hoe_set("gold_ingot", "golden"));
    recipes.extend(armor_set("leather", "leather"));
    recipes.extend(armor_set("iron_ingot", "iron"));
    recipes.extend(armor_set("gold_ingot", "golden"));
    recipes.extend(armor_set("diamond", "diamond"));

    recipes
}
