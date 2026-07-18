use crate::block::BlockId;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
#[repr(u16)]
pub enum ItemId {
    Air = 0,
    Grass = 1,
    Dirt = 2,
    Stone = 3,
    Sand = 4,
    Wood = 5,
    Leaves = 6,
    Cobblestone = 8,
    Planks = 9,
    Glass = 11,
    CoalOre = 12,
    IronOre = 13,
    GoldOre = 14,
    DiamondOre = 15,
    CraftingTable = 16,
    Furnace = 17,
    Sandstone = 18,
    Snow = 19,
    Ice = 20,
    Cactus = 21,
    Clay = 22,
    Gravel = 23,
    Bricks = 24,
    Chest = 26,
    Door = 27,
    Bed = 29,
    Ladder = 30,
    IronBlock = 31,
    GoldBlock = 32,
    DiamondBlock = 33,
    Bookshelf = 34,
    Glowstone = 35,
    Obsidian = 37,
    Pumpkin = 38,
    Melon = 39,
    Hay = 40,
    Wool = 41,
    Stick = 100,
    Coal = 101,
    IronIngot = 102,
    GoldIngot = 103,
    Diamond = 104,
    Torch = 105,
    WoodenPickaxe = 110,
    StonePickaxe = 111,
    IronPickaxe = 112,
    DiamondPickaxe = 113,
    GoldenPickaxe = 118,
    WoodenAxe = 114,
    StoneAxe = 115,
    IronAxe = 130,
    DiamondAxe = 131,
    GoldenAxe = 132,
    WoodenShovel = 116,
    StoneShovel = 117,
    IronShovel = 133,
    DiamondShovel = 134,
    GoldenShovel = 135,
    WoodenSword = 140,
    StoneSword = 141,
    IronSword = 142,
    DiamondSword = 143,
    GoldenSword = 144,
    WoodenHoe = 150,
    StoneHoe = 151,
    IronHoe = 152,
    DiamondHoe = 153,
    Bread = 120,
    Apple = 121,
    CookedBeef = 122,
    RawBeef = 123,
    Wheat = 124,
    Seeds = 125,
    Carrot = 126,
    RawPorkchop = 127,
    RawChicken = 128,
    RawRabbit = 129,
    RottenFlesh = 154,
    Bone = 155,
    Gunpowder = 156,
    String = 157,
    EnderPearl = 158,
    Feather = 159,
    GoldenHoe = 160,
    Leather = 161,
    Bow = 162,
    Arrow = 163,
    Flint = 164,
    FlintAndSteel = 165,
    Bucket = 166,
    WaterBucket = 167,
    LavaBucket = 168,
    Boat = 169,
    Potato = 170,
    BakedPotato = 171,
    CookedPorkchop = 172,
    CookedChicken = 173,
    CookedRabbit = 174,
    BoneMeal = 175,
    Slimeball = 176,
    GlowstoneDust = 177,
    TNT = 178,
    Netherrack = 179,
    Shears = 196,
    MilkBucket = 197,
    Redstone = 198,
    RedstoneTorch = 199,
    Lever = 200,
    BlazeRod = 201,
    Emerald = 202,
    RawCod = 203,
    RawSalmon = 204,
    SpiderEye = 205,
    SugarCane = 206,
    PumpkinSeeds = 207,
    MelonSeeds = 208,
    OakSlab = 209,
    StoneSlab = 210,
    BlastFurnace = 211,
    Smoker = 212,
    AncientDebris = 213,
    NetheriteBlock = 214,
    EndPortalFrame = 215,
    Shield = 216,
    Paper = 217,
    Book = 218,
    Map = 219,
    Compass = 220,
    Clock = 221,
    EyeOfEnder = 222,
    NetheriteScrap = 223,
    NetheriteIngot = 224,
    NetheriteSword = 225,
    NetheritePickaxe = 226,
    NetheriteAxe = 227,
    NetheriteShovel = 228,
    NetheriteHoe = 229,
    NetheriteHelmet = 230,
    NetheriteChestplate = 231,
    NetheriteLeggings = 232,
    NetheriteBoots = 233,
    Spawner = 234,
    MossyCobble = 235,
    Rail = 236,
    Deepslate = 237,
    CopperOre = 238,
    CopperBlock = 239,
    EnchantingTable = 240,
    Anvil = 241,
    BrewingStand = 242,
    LapisOre = 243,
    LapisBlock = 244,
    StoneBricks = 245,
    Hopper = 246,
    Fence = 247,
    FishingRod = 248,
    LapisLazuli = 249,
    Potion = 250,
    CopperIngot = 251,
    Minecart = 252,
    Piston = 253,
    StickyPiston = 254,
    Purpur = 255,
    Blackstone = 256,
    Prismarine = 257,
    Sculk = 258,
    MangroveLog = 259,
    SeaLantern = 260,
    Elytra = 261,
    RedDye = 262,
    BlueDye = 263,
    YellowDye = 264,
    GreenDye = 265,
    BlackDye = 266,
    WhiteDye = 267,
    RedWool = 268,
    BlueWool = 269,
    YellowWool = 270,
    GreenWool = 271,
    BlackWool = 272,
    OakStairs = 273,
    StoneStairs = 274,
    SoulSand = 275,
    EndCrystal = 276,
    // Armures
    LeatherHelmet = 180,
    LeatherChestplate = 181,
    LeatherLeggings = 182,
    LeatherBoots = 183,
    IronHelmet = 184,
    IronChestplate = 185,
    IronLeggings = 186,
    IronBoots = 187,
    GoldenHelmet = 188,
    GoldenChestplate = 189,
    GoldenLeggings = 190,
    GoldenBoots = 191,
    DiamondHelmet = 192,
    DiamondChestplate = 193,
    DiamondLeggings = 194,
    DiamondBoots = 195,
    ModStart = 1000,
}

impl ItemId {
    pub fn from_u16(v: u16) -> Self {
        match v {
            0 => Self::Air,
            1 => Self::Grass,
            2 => Self::Dirt,
            3 => Self::Stone,
            4 => Self::Sand,
            5 => Self::Wood,
            6 => Self::Leaves,
            8 => Self::Cobblestone,
            9 => Self::Planks,
            11 => Self::Glass,
            12 => Self::CoalOre,
            13 => Self::IronOre,
            14 => Self::GoldOre,
            15 => Self::DiamondOre,
            16 => Self::CraftingTable,
            17 => Self::Furnace,
            18 => Self::Sandstone,
            19 => Self::Snow,
            20 => Self::Ice,
            21 => Self::Cactus,
            22 => Self::Clay,
            23 => Self::Gravel,
            24 => Self::Bricks,
            26 => Self::Chest,
            27 => Self::Door,
            29 => Self::Bed,
            30 => Self::Ladder,
            31 => Self::IronBlock,
            32 => Self::GoldBlock,
            33 => Self::DiamondBlock,
            34 => Self::Bookshelf,
            35 => Self::Glowstone,
            37 => Self::Obsidian,
            38 => Self::Pumpkin,
            39 => Self::Melon,
            40 => Self::Hay,
            41 => Self::Wool,
            100 => Self::Stick,
            101 => Self::Coal,
            102 => Self::IronIngot,
            103 => Self::GoldIngot,
            104 => Self::Diamond,
            105 => Self::Torch,
            110 => Self::WoodenPickaxe,
            111 => Self::StonePickaxe,
            112 => Self::IronPickaxe,
            113 => Self::DiamondPickaxe,
            114 => Self::WoodenAxe,
            115 => Self::StoneAxe,
            116 => Self::WoodenShovel,
            117 => Self::StoneShovel,
            118 => Self::GoldenPickaxe,
            120 => Self::Bread,
            121 => Self::Apple,
            122 => Self::CookedBeef,
            123 => Self::RawBeef,
            124 => Self::Wheat,
            125 => Self::Seeds,
            126 => Self::Carrot,
            127 => Self::RawPorkchop,
            128 => Self::RawChicken,
            129 => Self::RawRabbit,
            154 => Self::RottenFlesh,
            155 => Self::Bone,
            156 => Self::Gunpowder,
            157 => Self::String,
            158 => Self::EnderPearl,
            159 => Self::Feather,
            160 => Self::GoldenHoe,
            161 => Self::Leather,
            162 => Self::Bow,
            163 => Self::Arrow,
            164 => Self::Flint,
            165 => Self::FlintAndSteel,
            166 => Self::Bucket,
            167 => Self::WaterBucket,
            168 => Self::LavaBucket,
            169 => Self::Boat,
            170 => Self::Potato,
            171 => Self::BakedPotato,
            172 => Self::CookedPorkchop,
            173 => Self::CookedChicken,
            174 => Self::CookedRabbit,
            175 => Self::BoneMeal,
            176 => Self::Slimeball,
            177 => Self::GlowstoneDust,
            178 => Self::TNT,
            179 => Self::Netherrack,
            196 => Self::Shears,
            197 => Self::MilkBucket,
            198 => Self::Redstone,
            199 => Self::RedstoneTorch,
            200 => Self::Lever,
            201 => Self::BlazeRod,
            202 => Self::Emerald,
            203 => Self::RawCod,
            204 => Self::RawSalmon,
            205 => Self::SpiderEye,
            206 => Self::SugarCane,
            207 => Self::PumpkinSeeds,
            208 => Self::MelonSeeds,
            209 => Self::OakSlab,
            210 => Self::StoneSlab,
            211 => Self::BlastFurnace,
            212 => Self::Smoker,
            213 => Self::AncientDebris,
            214 => Self::NetheriteBlock,
            215 => Self::EndPortalFrame,
            216 => Self::Shield,
            217 => Self::Paper,
            218 => Self::Book,
            219 => Self::Map,
            220 => Self::Compass,
            221 => Self::Clock,
            222 => Self::EyeOfEnder,
            223 => Self::NetheriteScrap,
            224 => Self::NetheriteIngot,
            225 => Self::NetheriteSword,
            226 => Self::NetheritePickaxe,
            227 => Self::NetheriteAxe,
            228 => Self::NetheriteShovel,
            229 => Self::NetheriteHoe,
            230 => Self::NetheriteHelmet,
            231 => Self::NetheriteChestplate,
            232 => Self::NetheriteLeggings,
            233 => Self::NetheriteBoots,
            234 => Self::Spawner,
            235 => Self::MossyCobble,
            236 => Self::Rail,
            237 => Self::Deepslate,
            238 => Self::CopperOre,
            239 => Self::CopperBlock,
            240 => Self::EnchantingTable,
            241 => Self::Anvil,
            242 => Self::BrewingStand,
            243 => Self::LapisOre,
            244 => Self::LapisBlock,
            245 => Self::StoneBricks,
            246 => Self::Hopper,
            247 => Self::Fence,
            248 => Self::FishingRod,
            249 => Self::LapisLazuli,
            250 => Self::Potion,
            251 => Self::CopperIngot,
            252 => Self::Minecart,
            253 => Self::Piston,
            254 => Self::StickyPiston,
            255 => Self::Purpur,
            256 => Self::Blackstone,
            257 => Self::Prismarine,
            258 => Self::Sculk,
            259 => Self::MangroveLog,
            260 => Self::SeaLantern,
            261 => Self::Elytra,
            262 => Self::RedDye,
            263 => Self::BlueDye,
            264 => Self::YellowDye,
            265 => Self::GreenDye,
            266 => Self::BlackDye,
            267 => Self::WhiteDye,
            268 => Self::RedWool,
            269 => Self::BlueWool,
            270 => Self::YellowWool,
            271 => Self::GreenWool,
            272 => Self::BlackWool,
            273 => Self::OakStairs,
            274 => Self::StoneStairs,
            275 => Self::SoulSand,
            276 => Self::EndCrystal,
            180 => Self::LeatherHelmet,
            181 => Self::LeatherChestplate,
            182 => Self::LeatherLeggings,
            183 => Self::LeatherBoots,
            184 => Self::IronHelmet,
            185 => Self::IronChestplate,
            186 => Self::IronLeggings,
            187 => Self::IronBoots,
            188 => Self::GoldenHelmet,
            189 => Self::GoldenChestplate,
            190 => Self::GoldenLeggings,
            191 => Self::GoldenBoots,
            192 => Self::DiamondHelmet,
            193 => Self::DiamondChestplate,
            194 => Self::DiamondLeggings,
            195 => Self::DiamondBoots,
            130 => Self::IronAxe,
            131 => Self::DiamondAxe,
            132 => Self::GoldenAxe,
            133 => Self::IronShovel,
            134 => Self::DiamondShovel,
            135 => Self::GoldenShovel,
            140 => Self::WoodenSword,
            141 => Self::StoneSword,
            142 => Self::IronSword,
            143 => Self::DiamondSword,
            144 => Self::GoldenSword,
            150 => Self::WoodenHoe,
            151 => Self::StoneHoe,
            152 => Self::IronHoe,
            153 => Self::DiamondHoe,
            _ => Self::Air,
        }
    }

    pub fn as_u16(self) -> u16 {
        self as u16
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Air => "Vide",
            Self::Grass => "Herbe",
            Self::Dirt => "Terre",
            Self::Stone => "Pierre",
            Self::Sand => "Sable",
            Self::Wood => "Bois",
            Self::Leaves => "Feuilles",
            Self::Cobblestone => "Pierre taillée",
            Self::Planks => "Planches",
            Self::Glass => "Verre",
            Self::CoalOre => "Minerai de charbon",
            Self::IronOre => "Minerai de fer",
            Self::GoldOre => "Minerai d'or",
            Self::DiamondOre => "Minerai de diamant",
            Self::CraftingTable => "Établi",
            Self::Furnace => "Four",
            Self::Sandstone => "Grès",
            Self::Snow => "Neige",
            Self::Ice => "Glace",
            Self::Cactus => "Cactus",
            Self::Clay => "Argile",
            Self::Gravel => "Gravier",
            Self::Bricks => "Briques",
            Self::Chest => "Coffre",
            Self::Door => "Porte",
            Self::Bed => "Lit",
            Self::Ladder => "Échelle",
            Self::IronBlock => "Bloc de fer",
            Self::GoldBlock => "Bloc d'or",
            Self::DiamondBlock => "Bloc de diamant",
            Self::Bookshelf => "Bibliothèque",
            Self::Glowstone => "Pierre lumineuse",
            Self::Obsidian => "Obsidienne",
            Self::Pumpkin => "Citrouille",
            Self::Melon => "Pastèque",
            Self::Hay => "Botte de paille",
            Self::Wool => "Laine",
            Self::Stick => "Bâton",
            Self::Coal => "Charbon",
            Self::IronIngot => "Lingot de fer",
            Self::GoldIngot => "Lingot d'or",
            Self::Diamond => "Diamant",
            Self::Torch => "Torche",
            Self::WoodenPickaxe => "Pioche en bois",
            Self::StonePickaxe => "Pioche en pierre",
            Self::IronPickaxe => "Pioche en fer",
            Self::DiamondPickaxe => "Pioche en diamant",
            Self::GoldenPickaxe => "Pioche en or",
            Self::WoodenAxe => "Hache en bois",
            Self::StoneAxe => "Hache en pierre",
            Self::IronAxe => "Hache en fer",
            Self::DiamondAxe => "Hache en diamant",
            Self::GoldenAxe => "Hache en or",
            Self::WoodenShovel => "Pelle en bois",
            Self::StoneShovel => "Pelle en pierre",
            Self::IronShovel => "Pelle en fer",
            Self::DiamondShovel => "Pelle en diamant",
            Self::GoldenShovel => "Pelle en or",
            Self::WoodenSword => "Épée en bois",
            Self::StoneSword => "Épée en pierre",
            Self::IronSword => "Épée en fer",
            Self::DiamondSword => "Épée en diamant",
            Self::GoldenSword => "Épée en or",
            Self::WoodenHoe => "Houe en bois",
            Self::StoneHoe => "Houe en pierre",
            Self::IronHoe => "Houe en fer",
            Self::DiamondHoe => "Houe en diamant",
            Self::Bread => "Pain",
            Self::Apple => "Pomme",
            Self::CookedBeef => "Steak",
            Self::RawBeef => "Boeuf cru",
            Self::Wheat => "Blé",
            Self::Seeds => "Graines",
            Self::Carrot => "Carotte",
            Self::RawPorkchop => "Porc cru",
            Self::RawChicken => "Poulet cru",
            Self::RawRabbit => "Lapin cru",
            Self::RottenFlesh => "Chair putrefiée",
            Self::Bone => "Os",
            Self::Gunpowder => "Poudre à canon",
            Self::String => "Ficelle",
            Self::EnderPearl => "Perle de l'Ender",
            Self::Feather => "Plume",
            Self::GoldenHoe => "Houe en or",
            Self::Leather => "Cuir",
            Self::Bow => "Arc",
            Self::Arrow => "Flèche",
            Self::Flint => "Silex",
            Self::FlintAndSteel => "Briquet",
            Self::Bucket => "Seau",
            Self::WaterBucket => "Seau d'eau",
            Self::LavaBucket => "Seau de lave",
            Self::Boat => "Bateau",
            Self::Potato => "Pomme de terre",
            Self::BakedPotato => "Pomme de terre cuite",
            Self::CookedPorkchop => "Côtelette cuite",
            Self::CookedChicken => "Poulet rôti",
            Self::CookedRabbit => "Lapin cuit",
            Self::BoneMeal => "Farine d'os",
            Self::Slimeball => "Boule de slime",
            Self::GlowstoneDust => "Poudre lumineuse",
            Self::TNT => "TNT",
            Self::Netherrack => "Netherrack",
            Self::Shears => "Cisailles",
            Self::MilkBucket => "Seau de lait",
            Self::Redstone => "Redstone",
            Self::RedstoneTorch => "Torche de redstone",
            Self::Lever => "Levier",
            Self::BlazeRod => "Bâton de Blaze",
            Self::Emerald => "Émeraude",
            Self::RawCod => "Morue crue",
            Self::RawSalmon => "Saumon cru",
            Self::SpiderEye => "Œil d'araignée",
            Self::SugarCane => "Canne à sucre",
            Self::PumpkinSeeds => "Graines de citrouille",
            Self::MelonSeeds => "Graines de pastèque",
            Self::OakSlab => "Dalle de chêne",
            Self::StoneSlab => "Dalle de pierre",
            Self::BlastFurnace => "Haut fourneau",
            Self::Smoker => "Fumoir",
            Self::AncientDebris => "Débris antiques",
            Self::NetheriteBlock => "Bloc de netherite",
            Self::EndPortalFrame => "Cadre de portail de l'End",
            Self::Shield => "Bouclier",
            Self::Paper => "Papier",
            Self::Book => "Livre",
            Self::Map => "Carte",
            Self::Compass => "Boussole",
            Self::Clock => "Horloge",
            Self::EyeOfEnder => "Œil de l'Ender",
            Self::NetheriteScrap => "Fragments de netherite",
            Self::NetheriteIngot => "Lingot de netherite",
            Self::NetheriteSword => "Épée en netherite",
            Self::NetheritePickaxe => "Pioche en netherite",
            Self::NetheriteAxe => "Hache en netherite",
            Self::NetheriteShovel => "Pelle en netherite",
            Self::NetheriteHoe => "Houe en netherite",
            Self::NetheriteHelmet => "Casque en netherite",
            Self::NetheriteChestplate => "Plastron en netherite",
            Self::NetheriteLeggings => "Jambières en netherite",
            Self::NetheriteBoots => "Bottes en netherite",
            Self::Spawner => "Générateur",
            Self::MossyCobble => "Pierres moussues",
            Self::Rail => "Rail",
            Self::Deepslate => "Ardoise des abîmes",
            Self::CopperOre => "Minerai de cuivre",
            Self::CopperBlock => "Bloc de cuivre",
            Self::EnchantingTable => "Table d'enchantement",
            Self::Anvil => "Enclume",
            Self::BrewingStand => "Alambic",
            Self::LapisOre => "Minerai de lapis-lazuli",
            Self::LapisBlock => "Bloc de lapis-lazuli",
            Self::StoneBricks => "Pierres taillées",
            Self::Hopper => "Entonnoir",
            Self::Fence => "Barrière",
            Self::FishingRod => "Canne à pêche",
            Self::LapisLazuli => "Lapis-lazuli",
            Self::Potion => "Potion",
            Self::CopperIngot => "Lingot de cuivre",
            Self::Minecart => "Wagonnet",
            Self::Piston => "Piston",
            Self::StickyPiston => "Piston collant",
            Self::Purpur => "Purpur",
            Self::Blackstone => "Pierre noire",
            Self::Prismarine => "Prismarine",
            Self::Sculk => "Sculk",
            Self::MangroveLog => "Bûche de palétuvier",
            Self::SeaLantern => "Lanterne aquatique",
            Self::Elytra => "Élytres",
            Self::RedDye => "Teinture rouge",
            Self::BlueDye => "Teinture bleue",
            Self::YellowDye => "Teinture jaune",
            Self::GreenDye => "Teinture verte",
            Self::BlackDye => "Teinture noire",
            Self::WhiteDye => "Teinture blanche",
            Self::RedWool => "Laine rouge",
            Self::BlueWool => "Laine bleue",
            Self::YellowWool => "Laine jaune",
            Self::GreenWool => "Laine verte",
            Self::BlackWool => "Laine noire",
            Self::OakStairs => "Escalier en chêne",
            Self::StoneStairs => "Escalier en pierre",
            Self::SoulSand => "Sable des âmes",
            Self::EndCrystal => "Cristal de l'End",
            Self::LeatherHelmet => "Casque en cuir",
            Self::LeatherChestplate => "Plastron en cuir",
            Self::LeatherLeggings => "Jambières en cuir",
            Self::LeatherBoots => "Bottes en cuir",
            Self::IronHelmet => "Casque en fer",
            Self::IronChestplate => "Plastron en fer",
            Self::IronLeggings => "Jambières en fer",
            Self::IronBoots => "Bottes en fer",
            Self::GoldenHelmet => "Casque en or",
            Self::GoldenChestplate => "Plastron en or",
            Self::GoldenLeggings => "Jambières en or",
            Self::GoldenBoots => "Bottes en or",
            Self::DiamondHelmet => "Casque en diamant",
            Self::DiamondChestplate => "Plastron en diamant",
            Self::DiamondLeggings => "Jambières en diamant",
            Self::DiamondBoots => "Bottes en diamant",
            Self::ModStart => "Mod",
        }
    }

    pub fn from_block(block: BlockId) -> Option<Self> {
        match block {
            BlockId::Air | BlockId::Water | BlockId::Lava | BlockId::Bedrock | BlockId::Farmland => {
                None
            }
            BlockId::Grass => Some(Self::Dirt),
            BlockId::Dirt => Some(Self::Dirt),
            BlockId::Stone => Some(Self::Cobblestone),
            BlockId::Sand => Some(Self::Sand),
            BlockId::Wood => Some(Self::Wood),
            BlockId::Leaves => Some(Self::Apple),
            BlockId::Cobblestone => Some(Self::Cobblestone),
            BlockId::Planks => Some(Self::Planks),
            BlockId::Glass => None,
            BlockId::CoalOre => Some(Self::Coal),
            BlockId::IronOre => Some(Self::IronOre),
            BlockId::GoldOre => Some(Self::GoldOre),
            BlockId::DiamondOre => Some(Self::Diamond),
            BlockId::CraftingTable => Some(Self::CraftingTable),
            BlockId::Furnace => Some(Self::Furnace),
            BlockId::Sandstone => Some(Self::Sandstone),
            BlockId::Snow => Some(Self::Snow),
            BlockId::Ice => None,
            BlockId::Cactus => Some(Self::Cactus),
            BlockId::Clay => Some(Self::Clay),
            BlockId::Gravel => Some(Self::Gravel),
            BlockId::Bricks => Some(Self::Bricks),
            BlockId::Torch => Some(Self::Torch),
            BlockId::Chest => Some(Self::Chest),
            BlockId::Door | BlockId::DoorOpen => Some(Self::Door),
            BlockId::Bed => Some(Self::Bed),
            BlockId::Ladder => Some(Self::Ladder),
            BlockId::IronBlock => Some(Self::IronBlock),
            BlockId::GoldBlock => Some(Self::GoldBlock),
            BlockId::DiamondBlock => Some(Self::DiamondBlock),
            BlockId::Bookshelf => Some(Self::Bookshelf),
            BlockId::Glowstone => Some(Self::Glowstone),
            BlockId::Obsidian => Some(Self::Obsidian),
            BlockId::Pumpkin => Some(Self::Pumpkin),
            BlockId::Melon => Some(Self::Melon),
            BlockId::Hay => Some(Self::Hay),
            BlockId::Wool => Some(Self::Wool),
            BlockId::WheatCrop0 | BlockId::WheatCrop1 | BlockId::WheatCrop2 => Some(Self::Seeds),
            BlockId::WheatCrop3 => Some(Self::Wheat),
            BlockId::CarrotCrop0
            | BlockId::CarrotCrop1
            | BlockId::CarrotCrop2
            | BlockId::CarrotCrop3 => Some(Self::Carrot),
            BlockId::PotatoCrop0
            | BlockId::PotatoCrop1
            | BlockId::PotatoCrop2
            | BlockId::PotatoCrop3 => Some(Self::Potato),
            BlockId::Netherrack => Some(Self::Netherrack),
            BlockId::NetherPortal | BlockId::Fire => None,
            BlockId::TNT => Some(Self::TNT),
            BlockId::RedstoneDust => Some(Self::Redstone),
            BlockId::RedstoneTorch => Some(Self::RedstoneTorch),
            BlockId::Lever | BlockId::LeverOn => Some(Self::Lever),
            BlockId::SugarCane => Some(Self::SugarCane),
            BlockId::PumpkinStem0
            | BlockId::PumpkinStem1
            | BlockId::PumpkinStem2
            | BlockId::PumpkinStem3 => Some(Self::PumpkinSeeds),
            BlockId::MelonStem0
            | BlockId::MelonStem1
            | BlockId::MelonStem2
            | BlockId::MelonStem3 => Some(Self::MelonSeeds),
            BlockId::NetherBricks | BlockId::EndStone | BlockId::EndPortal => None,
            BlockId::OakSlab => Some(Self::OakSlab),
            BlockId::StoneSlab => Some(Self::StoneSlab),
            BlockId::BlastFurnace => Some(Self::BlastFurnace),
            BlockId::Smoker => Some(Self::Smoker),
            BlockId::AncientDebris => Some(Self::AncientDebris),
            BlockId::NetheriteBlock => Some(Self::NetheriteBlock),
            BlockId::EndPortalFrame | BlockId::EndPortalFrameFilled => Some(Self::EndPortalFrame),
            BlockId::Spawner => Some(Self::Spawner),
            BlockId::MossyCobble => Some(Self::MossyCobble),
            BlockId::Rail => Some(Self::Rail),
            BlockId::Deepslate => Some(Self::Deepslate),
            BlockId::CopperOre => Some(Self::CopperOre),
            BlockId::CopperBlock => Some(Self::CopperBlock),
            BlockId::EnchantingTable => Some(Self::EnchantingTable),
            BlockId::Anvil => Some(Self::Anvil),
            BlockId::BrewingStand => Some(Self::BrewingStand),
            BlockId::LapisOre => Some(Self::LapisLazuli),
            BlockId::LapisBlock => Some(Self::LapisBlock),
            BlockId::StoneBricks => Some(Self::StoneBricks),
            BlockId::Hopper => Some(Self::Hopper),
            BlockId::Fence => Some(Self::Fence),
            BlockId::Piston => Some(Self::Piston),
            BlockId::StickyPiston => Some(Self::StickyPiston),
            BlockId::Purpur => Some(Self::Purpur),
            BlockId::Blackstone => Some(Self::Blackstone),
            BlockId::Prismarine => Some(Self::Prismarine),
            BlockId::Sculk => Some(Self::Sculk),
            BlockId::MangroveLog => Some(Self::MangroveLog),
            BlockId::SeaLantern => Some(Self::SeaLantern),
            BlockId::RedWool => Some(Self::RedWool),
            BlockId::BlueWool => Some(Self::BlueWool),
            BlockId::YellowWool => Some(Self::YellowWool),
            BlockId::GreenWool => Some(Self::GreenWool),
            BlockId::BlackWool => Some(Self::BlackWool),
            BlockId::OakStairs => Some(Self::OakStairs),
            BlockId::StoneStairs => Some(Self::StoneStairs),
            BlockId::SoulSand => Some(Self::SoulSand),
            BlockId::EndCrystal => Some(Self::EndCrystal),
            BlockId::ModStart => None,
        }
    }

    pub fn as_block(self) -> Option<BlockId> {
        match self {
            Self::Grass => Some(BlockId::Grass),
            Self::Dirt => Some(BlockId::Dirt),
            Self::Stone => Some(BlockId::Stone),
            Self::Sand => Some(BlockId::Sand),
            Self::Wood => Some(BlockId::Wood),
            Self::Leaves => Some(BlockId::Leaves),
            Self::Cobblestone => Some(BlockId::Cobblestone),
            Self::Planks => Some(BlockId::Planks),
            Self::Glass => Some(BlockId::Glass),
            Self::CoalOre => Some(BlockId::CoalOre),
            Self::IronOre => Some(BlockId::IronOre),
            Self::GoldOre => Some(BlockId::GoldOre),
            Self::DiamondOre => Some(BlockId::DiamondOre),
            Self::CraftingTable => Some(BlockId::CraftingTable),
            Self::Furnace => Some(BlockId::Furnace),
            Self::Sandstone => Some(BlockId::Sandstone),
            Self::Snow => Some(BlockId::Snow),
            Self::Ice => Some(BlockId::Ice),
            Self::Cactus => Some(BlockId::Cactus),
            Self::Clay => Some(BlockId::Clay),
            Self::Gravel => Some(BlockId::Gravel),
            Self::Bricks => Some(BlockId::Bricks),
            Self::Torch => Some(BlockId::Torch),
            Self::Chest => Some(BlockId::Chest),
            Self::Door => Some(BlockId::Door),
            Self::Bed => Some(BlockId::Bed),
            Self::Ladder => Some(BlockId::Ladder),
            Self::IronBlock => Some(BlockId::IronBlock),
            Self::GoldBlock => Some(BlockId::GoldBlock),
            Self::DiamondBlock => Some(BlockId::DiamondBlock),
            Self::Bookshelf => Some(BlockId::Bookshelf),
            Self::Glowstone => Some(BlockId::Glowstone),
            Self::Obsidian => Some(BlockId::Obsidian),
            Self::Pumpkin => Some(BlockId::Pumpkin),
            Self::Melon => Some(BlockId::Melon),
            Self::Hay => Some(BlockId::Hay),
            Self::Wool => Some(BlockId::Wool),
            Self::TNT => Some(BlockId::TNT),
            Self::Netherrack => Some(BlockId::Netherrack),
            Self::Redstone => Some(BlockId::RedstoneDust),
            Self::RedstoneTorch => Some(BlockId::RedstoneTorch),
            Self::Lever => Some(BlockId::Lever),
            Self::SugarCane => Some(BlockId::SugarCane),
            Self::OakSlab => Some(BlockId::OakSlab),
            Self::StoneSlab => Some(BlockId::StoneSlab),
            Self::BlastFurnace => Some(BlockId::BlastFurnace),
            Self::Smoker => Some(BlockId::Smoker),
            Self::AncientDebris => Some(BlockId::AncientDebris),
            Self::NetheriteBlock => Some(BlockId::NetheriteBlock),
            Self::EndPortalFrame => Some(BlockId::EndPortalFrame),
            Self::Spawner => Some(BlockId::Spawner),
            Self::MossyCobble => Some(BlockId::MossyCobble),
            Self::Rail => Some(BlockId::Rail),
            Self::Deepslate => Some(BlockId::Deepslate),
            Self::CopperOre => Some(BlockId::CopperOre),
            Self::CopperBlock => Some(BlockId::CopperBlock),
            Self::EnchantingTable => Some(BlockId::EnchantingTable),
            Self::Anvil => Some(BlockId::Anvil),
            Self::BrewingStand => Some(BlockId::BrewingStand),
            Self::LapisBlock => Some(BlockId::LapisBlock),
            Self::StoneBricks => Some(BlockId::StoneBricks),
            Self::Hopper => Some(BlockId::Hopper),
            Self::Fence => Some(BlockId::Fence),
            Self::Piston => Some(BlockId::Piston),
            Self::StickyPiston => Some(BlockId::StickyPiston),
            Self::Purpur => Some(BlockId::Purpur),
            Self::Blackstone => Some(BlockId::Blackstone),
            Self::Prismarine => Some(BlockId::Prismarine),
            Self::Sculk => Some(BlockId::Sculk),
            Self::MangroveLog => Some(BlockId::MangroveLog),
            Self::SeaLantern => Some(BlockId::SeaLantern),
            Self::RedWool => Some(BlockId::RedWool),
            Self::BlueWool => Some(BlockId::BlueWool),
            Self::YellowWool => Some(BlockId::YellowWool),
            Self::GreenWool => Some(BlockId::GreenWool),
            Self::BlackWool => Some(BlockId::BlackWool),
            Self::OakStairs => Some(BlockId::OakStairs),
            Self::StoneStairs => Some(BlockId::StoneStairs),
            Self::SoulSand => Some(BlockId::SoulSand),
            Self::EndCrystal => Some(BlockId::EndCrystal),
            _ => None,
        }
    }

    pub fn is_armor(self) -> bool {
        matches!(
            self,
            Self::LeatherHelmet
                | Self::LeatherChestplate
                | Self::LeatherLeggings
                | Self::LeatherBoots
                | Self::IronHelmet
                | Self::IronChestplate
                | Self::IronLeggings
                | Self::IronBoots
                | Self::GoldenHelmet
                | Self::GoldenChestplate
                | Self::GoldenLeggings
                | Self::GoldenBoots
                | Self::DiamondHelmet
                | Self::DiamondChestplate
                | Self::DiamondLeggings
                | Self::DiamondBoots
                | Self::NetheriteHelmet
                | Self::NetheriteChestplate
                | Self::NetheriteLeggings
                | Self::NetheriteBoots
                | Self::Elytra
        )
    }

    /// Points d'armure vanilla (casque/plastron/jambières/bottes).
    pub fn armor_points(self) -> f32 {
        match self {
            Self::LeatherHelmet | Self::GoldenHelmet => 1.0,
            Self::LeatherChestplate => 3.0,
            Self::LeatherLeggings => 2.0,
            Self::LeatherBoots | Self::GoldenBoots => 1.0,
            Self::IronHelmet => 2.0,
            Self::IronChestplate => 6.0,
            Self::IronLeggings => 5.0,
            Self::IronBoots => 2.0,
            Self::GoldenChestplate => 5.0,
            Self::GoldenLeggings => 3.0,
            Self::DiamondHelmet | Self::NetheriteHelmet => 3.0,
            Self::DiamondChestplate | Self::NetheriteChestplate => 8.0,
            Self::DiamondLeggings | Self::NetheriteLeggings => 6.0,
            Self::DiamondBoots | Self::NetheriteBoots => 3.0,
            _ => 0.0,
        }
    }

    pub fn armor_slot(self) -> Option<usize> {
        match self {
            Self::LeatherHelmet
            | Self::IronHelmet
            | Self::GoldenHelmet
            | Self::DiamondHelmet
            | Self::NetheriteHelmet => Some(0),
            Self::LeatherChestplate
            | Self::IronChestplate
            | Self::GoldenChestplate
            | Self::DiamondChestplate
            | Self::NetheriteChestplate
            | Self::Elytra => Some(1),
            Self::LeatherLeggings
            | Self::IronLeggings
            | Self::GoldenLeggings
            | Self::DiamondLeggings
            | Self::NetheriteLeggings => Some(2),
            Self::LeatherBoots
            | Self::IronBoots
            | Self::GoldenBoots
            | Self::DiamondBoots
            | Self::NetheriteBoots => Some(3),
            _ => None,
        }
    }

    /// Dégâts de mêlée (poing / épée).
    pub fn attack_damage(self) -> f32 {
        match self {
            Self::WoodenSword | Self::GoldenSword => 4.0,
            Self::StoneSword => 5.0,
            Self::IronSword => 6.0,
            Self::DiamondSword => 7.0,
            Self::NetheriteSword => 8.0,
            Self::WoodenAxe | Self::GoldenAxe => 3.0,
            Self::StoneAxe => 4.0,
            Self::IronAxe => 5.0,
            Self::DiamondAxe => 6.0,
            Self::NetheriteAxe => 7.0,
            _ => 1.0,
        }
    }

    pub fn is_tool(self) -> bool {
        self.is_pickaxe()
            || self.is_axe()
            || self.is_shovel()
            || self.is_sword()
            || self.is_hoe()
            || self.is_armor()
            || matches!(
                self,
                Self::Bow
                    | Self::FlintAndSteel
                    | Self::Bucket
                    | Self::Boat
                    | Self::Shears
                    | Self::Shield
            )
    }

    pub fn is_pickaxe(self) -> bool {
        matches!(
            self,
            Self::WoodenPickaxe
                | Self::StonePickaxe
                | Self::IronPickaxe
                | Self::DiamondPickaxe
                | Self::GoldenPickaxe
                | Self::NetheritePickaxe
        )
    }

    pub fn is_axe(self) -> bool {
        matches!(
            self,
            Self::WoodenAxe
                | Self::StoneAxe
                | Self::IronAxe
                | Self::DiamondAxe
                | Self::GoldenAxe
                | Self::NetheriteAxe
        )
    }

    pub fn is_shovel(self) -> bool {
        matches!(
            self,
            Self::WoodenShovel
                | Self::StoneShovel
                | Self::IronShovel
                | Self::DiamondShovel
                | Self::GoldenShovel
                | Self::NetheriteShovel
        )
    }

    pub fn is_sword(self) -> bool {
        matches!(
            self,
            Self::WoodenSword
                | Self::StoneSword
                | Self::IronSword
                | Self::DiamondSword
                | Self::GoldenSword
                | Self::NetheriteSword
        )
    }

    pub fn is_hoe(self) -> bool {
        matches!(
            self,
            Self::WoodenHoe
                | Self::StoneHoe
                | Self::IronHoe
                | Self::DiamondHoe
                | Self::GoldenHoe
                | Self::NetheriteHoe
        )
    }

    pub fn tool_speed(self) -> f32 {
        match self {
            Self::WoodenPickaxe | Self::WoodenAxe | Self::WoodenShovel => 2.0,
            Self::StonePickaxe | Self::StoneAxe | Self::StoneShovel => 4.0,
            Self::IronPickaxe | Self::IronAxe | Self::IronShovel => 6.0,
            Self::DiamondPickaxe | Self::DiamondAxe | Self::DiamondShovel => 8.0,
            Self::GoldenPickaxe | Self::GoldenAxe | Self::GoldenShovel => 12.0,
            _ => 1.0,
        }
    }

    pub fn max_durability(self) -> u16 {
        match self {
            Self::WoodenPickaxe
            | Self::WoodenAxe
            | Self::WoodenShovel
            | Self::WoodenSword
            | Self::WoodenHoe => 59,
            Self::StonePickaxe
            | Self::StoneAxe
            | Self::StoneShovel
            | Self::StoneSword
            | Self::StoneHoe => 131,
            Self::IronPickaxe
            | Self::IronAxe
            | Self::IronShovel
            | Self::IronSword
            | Self::IronHoe => 250,
            Self::DiamondPickaxe
            | Self::DiamondAxe
            | Self::DiamondShovel
            | Self::DiamondSword
            | Self::DiamondHoe => 1561,
            Self::GoldenPickaxe
            | Self::GoldenAxe
            | Self::GoldenShovel
            | Self::GoldenSword
            | Self::GoldenHoe => 32,
            Self::Bow => 384,
            Self::FlintAndSteel => 64,
            Self::Shears => 238,
            Self::LeatherHelmet
            | Self::LeatherChestplate
            | Self::LeatherLeggings
            | Self::LeatherBoots => 55,
            Self::GoldenHelmet
            | Self::GoldenChestplate
            | Self::GoldenLeggings
            | Self::GoldenBoots => 77,
            Self::IronHelmet
            | Self::IronChestplate
            | Self::IronLeggings
            | Self::IronBoots => 165,
            Self::DiamondHelmet
            | Self::DiamondChestplate
            | Self::DiamondLeggings
            | Self::DiamondBoots => 363,
            _ => 0,
        }
    }

    pub fn max_stack(self) -> u8 {
        if self.is_tool() || matches!(self, Self::WaterBucket | Self::LavaBucket | Self::MilkBucket)
        {
            1
        } else if self == Self::Air {
            0
        } else {
            64
        }
    }

    pub fn food_restore(self) -> Option<(f32, f32)> {
        match self {
            Self::Bread => Some((5.0, 6.0)),
            Self::Apple => Some((4.0, 2.4)),
            Self::CookedBeef => Some((8.0, 12.8)),
            Self::RawBeef => Some((3.0, 1.8)),
            Self::RawPorkchop => Some((3.0, 1.8)),
            Self::CookedPorkchop => Some((8.0, 12.8)),
            Self::RawChicken => Some((2.0, 1.2)),
            Self::CookedChicken => Some((6.0, 7.2)),
            Self::RawCod | Self::RawSalmon => Some((2.0, 0.4)),
            Self::RawRabbit => Some((3.0, 1.8)),
            Self::CookedRabbit => Some((5.0, 6.0)),
            Self::Carrot => Some((3.0, 3.6)),
            Self::Potato => Some((1.0, 0.6)),
            Self::BakedPotato => Some((5.0, 6.0)),
            Self::Melon => Some((2.0, 1.2)),
            Self::RottenFlesh => Some((4.0, 0.8)),
            Self::MilkBucket => Some((0.0, 0.0)), // soigne effets plus tard / faim 0
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct ItemStack {
    pub id: ItemId,
    pub count: u8,
    pub durability: u16,
    /// 0=aucun, 1=Sharpness, 2=Efficiency, 3=Protection, 4=Unbreaking
    #[serde(default)]
    pub enchant: u8,
}

impl ItemStack {
    pub fn empty() -> Self {
        Self {
            id: ItemId::Air,
            count: 0,
            durability: 0,
            enchant: 0,
        }
    }

    pub fn new(id: ItemId, count: u8) -> Self {
        Self {
            id,
            count,
            durability: id.max_durability(),
            enchant: 0,
        }
    }

    pub fn is_empty(self) -> bool {
        self.count == 0 || self.id == ItemId::Air
    }
}

impl Default for ItemId {
    fn default() -> Self {
        Self::Air
    }
}
