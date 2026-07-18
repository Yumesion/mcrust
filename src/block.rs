use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
#[repr(u16)]
pub enum BlockId {
    #[default]
    Air = 0,
    Grass = 1,
    Dirt = 2,
    Stone = 3,
    Sand = 4,
    Wood = 5,
    Leaves = 6,
    Bedrock = 7,
    Cobblestone = 8,
    Planks = 9,
    Water = 10,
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
    // --- v2 vanilla ---
    Gravel = 23,
    Bricks = 24,
    Torch = 25,
    Chest = 26,
    Door = 27,
    DoorOpen = 28,
    Bed = 29,
    Ladder = 30,
    IronBlock = 31,
    GoldBlock = 32,
    DiamondBlock = 33,
    Bookshelf = 34,
    Glowstone = 35,
    Lava = 36,
    Obsidian = 37,
    Pumpkin = 38,
    Melon = 39,
    Hay = 40,
    Wool = 41,
    Farmland = 42,
    WheatCrop0 = 43,
    WheatCrop1 = 44,
    WheatCrop2 = 45,
    WheatCrop3 = 46,
    Netherrack = 47,
    NetherPortal = 48,
    TNT = 49,
    Fire = 50,
    CarrotCrop0 = 51,
    CarrotCrop1 = 52,
    CarrotCrop2 = 53,
    CarrotCrop3 = 54,
    PotatoCrop0 = 55,
    PotatoCrop1 = 56,
    PotatoCrop2 = 57,
    PotatoCrop3 = 58,
    RedstoneDust = 59,
    RedstoneTorch = 60,
    Lever = 61,
    LeverOn = 62,
    NetherBricks = 63,
    EndStone = 64,
    EndPortal = 65,
    SugarCane = 66,
    PumpkinStem0 = 67,
    PumpkinStem1 = 68,
    PumpkinStem2 = 69,
    PumpkinStem3 = 70,
    MelonStem0 = 71,
    MelonStem1 = 72,
    MelonStem2 = 73,
    MelonStem3 = 74,
    OakSlab = 75,
    StoneSlab = 76,
    BlastFurnace = 77,
    Smoker = 78,
    AncientDebris = 79,
    NetheriteBlock = 80,
    EndPortalFrame = 81,
    EndPortalFrameFilled = 82,
    Spawner = 83,
    MossyCobble = 84,
    Rail = 85,
    Deepslate = 86,
    CopperOre = 87,
    CopperBlock = 88,
    EnchantingTable = 89,
    Anvil = 90,
    BrewingStand = 91,
    LapisOre = 92,
    LapisBlock = 93,
    StoneBricks = 94,
    Hopper = 95,
    Fence = 96,
    Piston = 97,
    StickyPiston = 98,
    Purpur = 99,
    Blackstone = 100,
    Prismarine = 101,
    Sculk = 102,
    MangroveLog = 103,
    SeaLantern = 104,
    RedWool = 105,
    BlueWool = 106,
    YellowWool = 107,
    GreenWool = 108,
    BlackWool = 109,
    OakStairs = 110,
    StoneStairs = 111,
    SoulSand = 112,
    EndCrystal = 113,
    ModStart = 1000,
}

impl BlockId {
    pub fn from_u16(value: u16) -> Self {
        match value {
            0 => Self::Air,
            1 => Self::Grass,
            2 => Self::Dirt,
            3 => Self::Stone,
            4 => Self::Sand,
            5 => Self::Wood,
            6 => Self::Leaves,
            7 => Self::Bedrock,
            8 => Self::Cobblestone,
            9 => Self::Planks,
            10 => Self::Water,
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
            25 => Self::Torch,
            26 => Self::Chest,
            27 => Self::Door,
            28 => Self::DoorOpen,
            29 => Self::Bed,
            30 => Self::Ladder,
            31 => Self::IronBlock,
            32 => Self::GoldBlock,
            33 => Self::DiamondBlock,
            34 => Self::Bookshelf,
            35 => Self::Glowstone,
            36 => Self::Lava,
            37 => Self::Obsidian,
            38 => Self::Pumpkin,
            39 => Self::Melon,
            40 => Self::Hay,
            41 => Self::Wool,
            42 => Self::Farmland,
            43 => Self::WheatCrop0,
            44 => Self::WheatCrop1,
            45 => Self::WheatCrop2,
            46 => Self::WheatCrop3,
            47 => Self::Netherrack,
            48 => Self::NetherPortal,
            49 => Self::TNT,
            50 => Self::Fire,
            51 => Self::CarrotCrop0,
            52 => Self::CarrotCrop1,
            53 => Self::CarrotCrop2,
            54 => Self::CarrotCrop3,
            55 => Self::PotatoCrop0,
            56 => Self::PotatoCrop1,
            57 => Self::PotatoCrop2,
            58 => Self::PotatoCrop3,
            59 => Self::RedstoneDust,
            60 => Self::RedstoneTorch,
            61 => Self::Lever,
            62 => Self::LeverOn,
            63 => Self::NetherBricks,
            64 => Self::EndStone,
            65 => Self::EndPortal,
            66 => Self::SugarCane,
            67 => Self::PumpkinStem0,
            68 => Self::PumpkinStem1,
            69 => Self::PumpkinStem2,
            70 => Self::PumpkinStem3,
            71 => Self::MelonStem0,
            72 => Self::MelonStem1,
            73 => Self::MelonStem2,
            74 => Self::MelonStem3,
            75 => Self::OakSlab,
            76 => Self::StoneSlab,
            77 => Self::BlastFurnace,
            78 => Self::Smoker,
            79 => Self::AncientDebris,
            80 => Self::NetheriteBlock,
            81 => Self::EndPortalFrame,
            82 => Self::EndPortalFrameFilled,
            83 => Self::Spawner,
            84 => Self::MossyCobble,
            85 => Self::Rail,
            86 => Self::Deepslate,
            87 => Self::CopperOre,
            88 => Self::CopperBlock,
            89 => Self::EnchantingTable,
            90 => Self::Anvil,
            91 => Self::BrewingStand,
            92 => Self::LapisOre,
            93 => Self::LapisBlock,
            94 => Self::StoneBricks,
            95 => Self::Hopper,
            96 => Self::Fence,
            97 => Self::Piston,
            98 => Self::StickyPiston,
            99 => Self::Purpur,
            100 => Self::Blackstone,
            101 => Self::Prismarine,
            102 => Self::Sculk,
            103 => Self::MangroveLog,
            104 => Self::SeaLantern,
            105 => Self::RedWool,
            106 => Self::BlueWool,
            107 => Self::YellowWool,
            108 => Self::GreenWool,
            109 => Self::BlackWool,
            110 => Self::OakStairs,
            111 => Self::StoneStairs,
            112 => Self::SoulSand,
            113 => Self::EndCrystal,
            _ => Self::Stone,
        }
    }

    pub fn as_u16(self) -> u16 {
        self as u16
    }

    /// Escaliers traités comme des dalles (demi-hauteur) pour collision/mesh, par simplicité.
    pub fn is_slab(self) -> bool {
        matches!(
            self,
            Self::OakSlab | Self::StoneSlab | Self::OakStairs | Self::StoneStairs
        )
    }

    pub fn is_stair(self) -> bool {
        matches!(self, Self::OakStairs | Self::StoneStairs)
    }

    pub fn is_solid(self) -> bool {
        !matches!(
            self,
            Self::Air
                | Self::Water
                | Self::Lava
                | Self::Torch
                | Self::DoorOpen
                | Self::Ladder
                | Self::WheatCrop0
                | Self::WheatCrop1
                | Self::WheatCrop2
                | Self::WheatCrop3
                | Self::CarrotCrop0
                | Self::CarrotCrop1
                | Self::CarrotCrop2
                | Self::CarrotCrop3
                | Self::PotatoCrop0
                | Self::PotatoCrop1
                | Self::PotatoCrop2
                | Self::PotatoCrop3
                | Self::SugarCane
                | Self::PumpkinStem0
                | Self::PumpkinStem1
                | Self::PumpkinStem2
                | Self::PumpkinStem3
                | Self::MelonStem0
                | Self::MelonStem1
                | Self::MelonStem2
                | Self::MelonStem3
                | Self::NetherPortal
                | Self::Fire
                | Self::RedstoneDust
                | Self::RedstoneTorch
                | Self::Lever
                | Self::LeverOn
                | Self::EndPortal
                | Self::Rail
                | Self::BrewingStand
                | Self::Fence
        )
    }

    /// Note: `EndCrystal` reste solide/pleine pour simplifier (bloc décoratif lumineux).
    pub fn is_opaque(self) -> bool {
        self.is_solid() && !self.is_transparent() && !self.is_non_cube()
    }

    pub fn is_transparent(self) -> bool {
        matches!(
            self,
            Self::Air
                | Self::Water
                | Self::Lava
                | Self::Glass
                | Self::Leaves
                | Self::Ice
                | Self::Torch
                | Self::Door
                | Self::DoorOpen
                | Self::Ladder
                | Self::Glowstone
                | Self::WheatCrop0
                | Self::WheatCrop1
                | Self::WheatCrop2
                | Self::WheatCrop3
                | Self::CarrotCrop0
                | Self::CarrotCrop1
                | Self::CarrotCrop2
                | Self::CarrotCrop3
                | Self::PotatoCrop0
                | Self::PotatoCrop1
                | Self::PotatoCrop2
                | Self::PotatoCrop3
                | Self::SugarCane
                | Self::PumpkinStem0
                | Self::PumpkinStem1
                | Self::PumpkinStem2
                | Self::PumpkinStem3
                | Self::MelonStem0
                | Self::MelonStem1
                | Self::MelonStem2
                | Self::MelonStem3
                | Self::NetherPortal
                | Self::Fire
                | Self::RedstoneDust
                | Self::RedstoneTorch
                | Self::Lever
                | Self::LeverOn
                | Self::EndPortal
                | Self::OakSlab
                | Self::StoneSlab
                | Self::OakStairs
                | Self::StoneStairs
                | Self::Rail
                | Self::BrewingStand
                | Self::Fence
                | Self::Hopper
                | Self::Spawner
        )
    }

    pub fn is_non_cube(self) -> bool {
        matches!(
            self,
            Self::Torch
                | Self::Ladder
                | Self::Door
                | Self::DoorOpen
                | Self::WheatCrop0
                | Self::WheatCrop1
                | Self::WheatCrop2
                | Self::WheatCrop3
                | Self::CarrotCrop0
                | Self::CarrotCrop1
                | Self::CarrotCrop2
                | Self::CarrotCrop3
                | Self::PotatoCrop0
                | Self::PotatoCrop1
                | Self::PotatoCrop2
                | Self::PotatoCrop3
                | Self::SugarCane
                | Self::PumpkinStem0
                | Self::PumpkinStem1
                | Self::PumpkinStem2
                | Self::PumpkinStem3
                | Self::MelonStem0
                | Self::MelonStem1
                | Self::MelonStem2
                | Self::MelonStem3
                | Self::NetherPortal
                | Self::Fire
                | Self::RedstoneDust
                | Self::RedstoneTorch
                | Self::Lever
                | Self::LeverOn
                | Self::EndPortal
                | Self::OakSlab
                | Self::StoneSlab
                | Self::OakStairs
                | Self::StoneStairs
                | Self::Rail
                | Self::BrewingStand
                | Self::Fence
                | Self::Hopper
                | Self::Spawner
        )
    }

    pub fn is_crop(self) -> bool {
        matches!(
            self,
            Self::WheatCrop0
                | Self::WheatCrop1
                | Self::WheatCrop2
                | Self::WheatCrop3
                | Self::CarrotCrop0
                | Self::CarrotCrop1
                | Self::CarrotCrop2
                | Self::CarrotCrop3
                | Self::PotatoCrop0
                | Self::PotatoCrop1
                | Self::PotatoCrop2
                | Self::PotatoCrop3
                | Self::PumpkinStem0
                | Self::PumpkinStem1
                | Self::PumpkinStem2
                | Self::PumpkinStem3
                | Self::MelonStem0
                | Self::MelonStem1
                | Self::MelonStem2
                | Self::MelonStem3
        )
    }

    pub fn next_crop_stage(self) -> Option<Self> {
        Some(match self {
            Self::WheatCrop0 => Self::WheatCrop1,
            Self::WheatCrop1 => Self::WheatCrop2,
            Self::WheatCrop2 => Self::WheatCrop3,
            Self::CarrotCrop0 => Self::CarrotCrop1,
            Self::CarrotCrop1 => Self::CarrotCrop2,
            Self::CarrotCrop2 => Self::CarrotCrop3,
            Self::PotatoCrop0 => Self::PotatoCrop1,
            Self::PotatoCrop1 => Self::PotatoCrop2,
            Self::PotatoCrop2 => Self::PotatoCrop3,
            Self::PumpkinStem0 => Self::PumpkinStem1,
            Self::PumpkinStem1 => Self::PumpkinStem2,
            Self::PumpkinStem2 => Self::PumpkinStem3,
            Self::MelonStem0 => Self::MelonStem1,
            Self::MelonStem1 => Self::MelonStem2,
            Self::MelonStem2 => Self::MelonStem3,
            _ => return None,
        })
    }

    pub fn is_meshed(self) -> bool {
        !matches!(self, Self::Air)
    }

    pub fn is_fluid(self) -> bool {
        matches!(self, Self::Water | Self::Lava)
    }

    pub fn light_emission(self) -> f32 {
        match self {
            Self::Torch => 0.95,
            Self::Glowstone | Self::Lava | Self::Fire => 1.0,
            Self::NetherPortal | Self::RedstoneTorch | Self::EndPortal => 0.7,
            Self::SeaLantern => 1.0,
            Self::Pumpkin => 0.6,
            Self::EndCrystal => 1.0,
            _ => 0.0,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Air => "Air",
            Self::Grass => "Herbe",
            Self::Dirt => "Terre",
            Self::Stone => "Pierre",
            Self::Sand => "Sable",
            Self::Wood => "Bois",
            Self::Leaves => "Feuilles",
            Self::Bedrock => "Bedrock",
            Self::Cobblestone => "Pierre taillée",
            Self::Planks => "Planches",
            Self::Water => "Eau",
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
            Self::Torch => "Torche",
            Self::Chest => "Coffre",
            Self::Door | Self::DoorOpen => "Porte",
            Self::Bed => "Lit",
            Self::Ladder => "Échelle",
            Self::IronBlock => "Bloc de fer",
            Self::GoldBlock => "Bloc d'or",
            Self::DiamondBlock => "Bloc de diamant",
            Self::Bookshelf => "Bibliothèque",
            Self::Glowstone => "Pierre lumineuse",
            Self::Lava => "Lave",
            Self::Obsidian => "Obsidienne",
            Self::Pumpkin => "Citrouille",
            Self::Melon => "Pastèque",
            Self::Hay => "Botte de paille",
            Self::Wool => "Laine",
            Self::Farmland => "Terre labourée",
            Self::WheatCrop0 | Self::WheatCrop1 | Self::WheatCrop2 => "Pousse de blé",
            Self::WheatCrop3 => "Blé mature",
            Self::Netherrack => "Netherrack",
            Self::NetherPortal => "Portail du Nether",
            Self::TNT => "TNT",
            Self::Fire => "Feu",
            Self::CarrotCrop0 | Self::CarrotCrop1 | Self::CarrotCrop2 => "Pousse de carotte",
            Self::CarrotCrop3 => "Carottes",
            Self::PotatoCrop0 | Self::PotatoCrop1 | Self::PotatoCrop2 => "Pousse de pomme de terre",
            Self::PotatoCrop3 => "Pommes de terre",
            Self::RedstoneDust => "Poudre de redstone",
            Self::RedstoneTorch => "Torche de redstone",
            Self::Lever => "Levier",
            Self::LeverOn => "Levier (activé)",
            Self::NetherBricks => "Briques du Nether",
            Self::EndStone => "Pierre de l'End",
            Self::EndPortal => "Portail de l'End",
            Self::SugarCane => "Canne à sucre",
            Self::PumpkinStem0 | Self::PumpkinStem1 | Self::PumpkinStem2 => "Pousse de citrouille",
            Self::PumpkinStem3 => "Tige de citrouille",
            Self::MelonStem0 | Self::MelonStem1 | Self::MelonStem2 => "Pousse de pastèque",
            Self::MelonStem3 => "Tige de pastèque",
            Self::OakSlab => "Dalle de chêne",
            Self::StoneSlab => "Dalle de pierre",
            Self::BlastFurnace => "Haut fourneau",
            Self::Smoker => "Fumoir",
            Self::AncientDebris => "Débris antiques",
            Self::NetheriteBlock => "Bloc de netherite",
            Self::EndPortalFrame => "Cadre de portail de l'End",
            Self::EndPortalFrameFilled => "Cadre de portail (œil)",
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
            Self::Piston => "Piston",
            Self::StickyPiston => "Piston collant",
            Self::Purpur => "Purpur",
            Self::Blackstone => "Pierre noire",
            Self::Prismarine => "Prismarine",
            Self::Sculk => "Sculk",
            Self::MangroveLog => "Bûche de palétuvier",
            Self::SeaLantern => "Lanterne aquatique",
            Self::RedWool => "Laine rouge",
            Self::BlueWool => "Laine bleue",
            Self::YellowWool => "Laine jaune",
            Self::GreenWool => "Laine verte",
            Self::BlackWool => "Laine noire",
            Self::OakStairs => "Escalier en chêne",
            Self::StoneStairs => "Escalier en pierre",
            Self::SoulSand => "Sable des âmes",
            Self::EndCrystal => "Cristal de l'End",
            Self::ModStart => "Mod",
        }
    }

    /// Atlas tile indices (top, side, bottom).
    pub fn textures(self) -> [u8; 3] {
        match self {
            Self::Air => [0, 0, 0],
            Self::Grass => [0, 1, 2],
            Self::Dirt => [2, 2, 2],
            Self::Stone => [3, 3, 3],
            Self::Sand => [4, 4, 4],
            Self::Wood => [5, 6, 5],
            Self::Leaves => [7, 7, 7],
            Self::Bedrock => [8, 8, 8],
            Self::Cobblestone => [9, 9, 9],
            Self::Planks => [10, 10, 10],
            Self::Water => [11, 11, 11],
            Self::Glass => [12, 12, 12],
            Self::CoalOre => [13, 13, 13],
            Self::IronOre => [14, 14, 14],
            Self::GoldOre => [15, 15, 15],
            Self::DiamondOre => [16, 16, 16],
            Self::CraftingTable => [17, 18, 10],
            Self::Furnace => [19, 20, 3],
            Self::Sandstone => [21, 21, 21],
            Self::Snow => [22, 22, 22],
            Self::Ice => [23, 23, 23],
            Self::Cactus => [24, 24, 24],
            Self::Clay => [25, 25, 25],
            Self::Gravel => [26, 26, 26],
            Self::Bricks => [27, 27, 27],
            Self::Torch => [28, 28, 28],
            Self::Chest => [29, 29, 29],
            Self::Door | Self::DoorOpen => [30, 30, 30],
            Self::Bed => [31, 31, 31],
            Self::Ladder => [32, 32, 32],
            Self::IronBlock => [33, 33, 33],
            Self::GoldBlock => [34, 34, 34],
            Self::DiamondBlock => [35, 35, 35],
            Self::Bookshelf => [10, 36, 10],
            Self::Glowstone => [37, 37, 37],
            Self::Lava => [38, 38, 38],
            Self::Obsidian => [39, 39, 39],
            Self::Pumpkin => [40, 41, 40],
            Self::Melon => [42, 43, 42],
            Self::Hay => [44, 45, 44],
            Self::Wool => [46, 46, 46],
            Self::Farmland => [47, 2, 2],
            Self::WheatCrop0 => [48, 48, 48],
            Self::WheatCrop1 => [49, 49, 49],
            Self::WheatCrop2 => [50, 50, 50],
            Self::WheatCrop3 => [51, 51, 51],
            Self::Netherrack => [52, 52, 52],
            Self::NetherPortal => [53, 53, 53],
            Self::TNT => [54, 54, 54],
            Self::Fire => [55, 55, 55],
            Self::CarrotCrop0 => [61, 61, 61],
            Self::CarrotCrop1 => [62, 62, 62],
            Self::CarrotCrop2 => [63, 63, 63],
            Self::CarrotCrop3 => [64, 64, 64],
            Self::PotatoCrop0 => [65, 65, 65],
            Self::PotatoCrop1 => [66, 66, 66],
            Self::PotatoCrop2 => [67, 67, 67],
            Self::PotatoCrop3 => [68, 68, 68],
            Self::RedstoneDust => [56, 56, 56],
            Self::RedstoneTorch => [57, 57, 57],
            Self::Lever | Self::LeverOn => [58, 58, 58],
            Self::NetherBricks => [59, 59, 59],
            Self::EndStone => [60, 60, 60],
            Self::EndPortal => [53, 53, 53],
            Self::SugarCane => [69, 69, 69],
            Self::PumpkinStem0 | Self::MelonStem0 => [70, 70, 70],
            Self::PumpkinStem1 | Self::MelonStem1 => [70, 70, 70],
            Self::PumpkinStem2 | Self::MelonStem2 => [71, 71, 71],
            Self::PumpkinStem3 => [72, 72, 72],
            Self::MelonStem3 => [73, 73, 73],
            Self::OakSlab => [10, 10, 10],
            Self::StoneSlab => [74, 75, 74],
            Self::BlastFurnace => [76, 77, 3],
            Self::Smoker => [78, 79, 3],
            Self::AncientDebris => [80, 81, 80],
            Self::NetheriteBlock => [82, 82, 82],
            Self::EndPortalFrame => [83, 84, 60],
            Self::EndPortalFrameFilled => [85, 84, 60],
            Self::Spawner => [86, 86, 86],
            Self::MossyCobble => [87, 87, 87],
            Self::Rail => [88, 88, 88],
            Self::Deepslate => [89, 90, 89],
            Self::CopperOre => [91, 91, 91],
            Self::CopperBlock => [92, 92, 92],
            Self::EnchantingTable => [93, 94, 39],
            Self::Anvil => [95, 95, 95],
            Self::BrewingStand => [96, 96, 96],
            Self::LapisOre => [97, 97, 97],
            Self::LapisBlock => [98, 98, 98],
            Self::StoneBricks => [99, 99, 99],
            Self::Hopper => [100, 100, 100],
            Self::Fence => [101, 101, 101],
            Self::Piston => [103, 102, 104],
            Self::StickyPiston => [105, 102, 104],
            Self::Purpur => [106, 106, 106],
            Self::Blackstone => [107, 108, 107],
            Self::Prismarine => [109, 109, 109],
            Self::Sculk => [110, 110, 110],
            Self::MangroveLog => [112, 111, 112],
            Self::SeaLantern => [113, 113, 113],
            Self::RedWool => [114, 114, 114],
            Self::BlueWool => [115, 115, 115],
            Self::YellowWool => [116, 116, 116],
            Self::GreenWool => [117, 117, 117],
            Self::BlackWool => [118, 118, 118],
            Self::OakStairs => [10, 10, 10],
            Self::StoneStairs => [9, 9, 9],
            Self::SoulSand => [119, 119, 119],
            Self::EndCrystal => [120, 120, 120],
            Self::ModStart => [3, 3, 3],
        }
    }

    pub fn hardness(self) -> f32 {
        match self {
            Self::Air | Self::Water | Self::Lava | Self::Torch | Self::Fire | Self::NetherPortal
            | Self::RedstoneDust | Self::Lever | Self::LeverOn | Self::EndPortal => {
                0.0
            }
            Self::WheatCrop0
            | Self::WheatCrop1
            | Self::WheatCrop2
            | Self::WheatCrop3
            | Self::CarrotCrop0
            | Self::CarrotCrop1
            | Self::CarrotCrop2
            | Self::CarrotCrop3
            | Self::PotatoCrop0
            | Self::PotatoCrop1
            | Self::PotatoCrop2
            | Self::PotatoCrop3
            | Self::SugarCane
            | Self::PumpkinStem0
            | Self::PumpkinStem1
            | Self::PumpkinStem2
            | Self::PumpkinStem3
            | Self::MelonStem0
            | Self::MelonStem1
            | Self::MelonStem2
            | Self::MelonStem3
            | Self::Leaves
            | Self::Snow
            | Self::Wool
            | Self::RedWool
            | Self::BlueWool
            | Self::YellowWool
            | Self::GreenWool
            | Self::BlackWool
            | Self::RedstoneTorch
            | Self::Cactus => 0.2,
            Self::Grass
            | Self::Dirt
            | Self::Sand
            | Self::Clay
            | Self::Gravel
            | Self::Farmland
            | Self::SoulSand => 0.5,
            Self::Glass | Self::Ice | Self::Glowstone | Self::Melon | Self::Pumpkin => 0.3,
            Self::Wood
            | Self::Planks
            | Self::CraftingTable
            | Self::Chest
            | Self::Door
            | Self::DoorOpen
            | Self::Bed
            | Self::Ladder
            | Self::Bookshelf
            | Self::Hay => 2.0,
            Self::Stone
            | Self::Cobblestone
            | Self::Sandstone
            | Self::Furnace
            | Self::Bricks
            | Self::Netherrack
            | Self::NetherBricks
            | Self::EndStone => 1.5,
            Self::TNT => 0.0,
            Self::CoalOre | Self::IronOre | Self::GoldOre | Self::DiamondOre => 3.0,
            Self::IronBlock | Self::GoldBlock | Self::DiamondBlock => 5.0,
            Self::Obsidian => 50.0,
            Self::Bedrock => 1000.0,
            Self::OakSlab | Self::StoneSlab | Self::OakStairs | Self::StoneStairs => 2.0,
            Self::BlastFurnace | Self::Smoker => 3.5,
            Self::AncientDebris => 30.0,
            Self::NetheriteBlock => 50.0,
            Self::EndPortalFrame | Self::EndPortalFrameFilled => -1.0,
            Self::Spawner => 5.0,
            Self::MossyCobble | Self::StoneBricks => 2.0,
            Self::Rail | Self::Fence => 0.7,
            Self::Deepslate => 3.0,
            Self::CopperOre | Self::LapisOre => 3.0,
            Self::CopperBlock | Self::LapisBlock => 3.0,
            Self::EnchantingTable => 5.0,
            Self::Anvil => 5.0,
            Self::BrewingStand | Self::Hopper => 3.0,
            Self::Piston | Self::StickyPiston => 1.5,
            Self::Purpur | Self::Blackstone | Self::Prismarine => 1.5,
            Self::Sculk => 0.2,
            Self::MangroveLog => 2.0,
            Self::SeaLantern => 0.3,
            Self::EndCrystal => 1.0,
            Self::ModStart => 1.0,
        }
    }

    pub fn requires_pickaxe(self) -> bool {
        matches!(
            self,
            Self::Stone
                | Self::Cobblestone
                | Self::CoalOre
                | Self::IronOre
                | Self::GoldOre
                | Self::DiamondOre
                | Self::Furnace
                | Self::Sandstone
                | Self::Bricks
                | Self::IronBlock
                | Self::GoldBlock
                | Self::DiamondBlock
                | Self::Obsidian
                | Self::Glowstone
                | Self::StoneStairs
        )
    }
}

pub const HOTBAR_BLOCKS: [BlockId; 9] = [
    BlockId::Grass,
    BlockId::Dirt,
    BlockId::Stone,
    BlockId::Cobblestone,
    BlockId::Planks,
    BlockId::Torch,
    BlockId::Chest,
    BlockId::Glass,
    BlockId::CraftingTable,
];
