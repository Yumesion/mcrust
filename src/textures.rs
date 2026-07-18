//! Textures blocs + GUI.
//! Ordre de chargement :
//! 1. `assets/minecraft/` (extrait local — idéal pour partager le projet)
//! 2. jar client Minecraft (PrismLauncher / .minecraft)
//! 3. fallback procédural

use image::{DynamicImage, RgbaImage};
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use zip::ZipArchive;

pub const TILE: u32 = 16;
pub const ATLAS_TILES: u32 = 16;
pub const ATLAS_SIZE: u32 = TILE * ATLAS_TILES;

/// Teinte herbe plaines (colormap vanilla approx).
const GRASS_TINT: [u8; 3] = [0x91, 0xBD, 0x59];
const LEAVES_TINT: [u8; 3] = [0x77, 0xAB, 0x2F];

const TILE_SPECS: [(u8, &str, Tint); 121] = [
    (0, "textures/block/grass_block_top.png", Tint::Grass),
    (1, "textures/block/grass_block_side.png", Tint::GrassSide),
    (2, "textures/block/dirt.png", Tint::None),
    (3, "textures/block/stone.png", Tint::None),
    (4, "textures/block/sand.png", Tint::None),
    (5, "textures/block/oak_log_top.png", Tint::None),
    (6, "textures/block/oak_log.png", Tint::None),
    (7, "textures/block/oak_leaves.png", Tint::Leaves),
    (8, "textures/block/bedrock.png", Tint::None),
    (9, "textures/block/cobblestone.png", Tint::None),
    (10, "textures/block/oak_planks.png", Tint::None),
    (11, "textures/block/water_still.png", Tint::Water),
    (12, "textures/block/glass.png", Tint::None),
    (13, "textures/block/coal_ore.png", Tint::None),
    (14, "textures/block/iron_ore.png", Tint::None),
    (15, "textures/block/gold_ore.png", Tint::None),
    (16, "textures/block/diamond_ore.png", Tint::None),
    (17, "textures/block/crafting_table_top.png", Tint::None),
    (18, "textures/block/crafting_table_side.png", Tint::None),
    (19, "textures/block/furnace_top.png", Tint::None),
    (20, "textures/block/furnace_front.png", Tint::None),
    (21, "textures/block/sandstone.png", Tint::None),
    (22, "textures/block/snow.png", Tint::None),
    (23, "textures/block/ice.png", Tint::None),
    (24, "textures/block/cactus_side.png", Tint::None),
    (25, "textures/block/clay.png", Tint::None),
    (26, "textures/block/gravel.png", Tint::None),
    (27, "textures/block/bricks.png", Tint::None),
    (28, "textures/block/torch.png", Tint::None),
    (29, "textures/block/oak_planks.png", Tint::None),
    (30, "textures/block/oak_door_bottom.png", Tint::None),
    (31, "textures/block/red_wool.png", Tint::None),
    (32, "textures/block/ladder.png", Tint::None),
    (33, "textures/block/iron_block.png", Tint::None),
    (34, "textures/block/gold_block.png", Tint::None),
    (35, "textures/block/diamond_block.png", Tint::None),
    (36, "textures/block/bookshelf.png", Tint::None),
    (37, "textures/block/glowstone.png", Tint::None),
    (38, "textures/block/lava_still.png", Tint::Lava),
    (39, "textures/block/obsidian.png", Tint::None),
    (40, "textures/block/pumpkin_top.png", Tint::None),
    (41, "textures/block/pumpkin_side.png", Tint::None),
    (42, "textures/block/melon_top.png", Tint::None),
    (43, "textures/block/melon_side.png", Tint::None),
    (44, "textures/block/hay_block_top.png", Tint::None),
    (45, "textures/block/hay_block_side.png", Tint::None),
    (46, "textures/block/white_wool.png", Tint::None),
    (47, "textures/block/farmland_moist.png", Tint::None),
    (48, "textures/block/wheat_stage0.png", Tint::None),
    (49, "textures/block/wheat_stage3.png", Tint::None),
    (50, "textures/block/wheat_stage5.png", Tint::None),
    (51, "textures/block/wheat_stage7.png", Tint::None),
    (52, "textures/block/netherrack.png", Tint::None),
    (53, "textures/block/nether_portal.png", Tint::None),
    (54, "textures/block/tnt_side.png", Tint::None),
    (55, "textures/block/fire_0.png", Tint::None),
    (56, "textures/block/redstone_dust_dot.png", Tint::None),
    (57, "textures/block/redstone_torch.png", Tint::None),
    (58, "textures/block/lever.png", Tint::None),
    (59, "textures/block/nether_bricks.png", Tint::None),
    (60, "textures/block/end_stone.png", Tint::None),
    (61, "textures/block/carrots_stage0.png", Tint::None),
    (62, "textures/block/carrots_stage1.png", Tint::None),
    (63, "textures/block/carrots_stage2.png", Tint::None),
    (64, "textures/block/carrots_stage3.png", Tint::None),
    (65, "textures/block/potatoes_stage0.png", Tint::None),
    (66, "textures/block/potatoes_stage1.png", Tint::None),
    (67, "textures/block/potatoes_stage2.png", Tint::None),
    (68, "textures/block/potatoes_stage3.png", Tint::None),
    (69, "textures/block/sugar_cane.png", Tint::None),
    (70, "textures/block/pumpkin_stem.png", Tint::None),
    (71, "textures/block/attached_pumpkin_stem.png", Tint::None),
    (72, "textures/block/attached_pumpkin_stem.png", Tint::None),
    (73, "textures/block/attached_melon_stem.png", Tint::None),
    (74, "textures/block/smooth_stone.png", Tint::None),
    (75, "textures/block/smooth_stone_slab_side.png", Tint::None),
    (76, "textures/block/blast_furnace_top.png", Tint::None),
    (77, "textures/block/blast_furnace_front.png", Tint::None),
    (78, "textures/block/smoker_top.png", Tint::None),
    (79, "textures/block/smoker_front.png", Tint::None),
    (80, "textures/block/ancient_debris_top.png", Tint::None),
    (81, "textures/block/ancient_debris_side.png", Tint::None),
    (82, "textures/block/netherite_block.png", Tint::None),
    (83, "textures/block/end_portal_frame_top.png", Tint::None),
    (84, "textures/block/end_portal_frame_side.png", Tint::None),
    (85, "textures/block/end_portal_frame_eye.png", Tint::None),
    (86, "textures/block/spawner.png", Tint::None),
    (87, "textures/block/mossy_cobblestone.png", Tint::None),
    (88, "textures/block/rail.png", Tint::None),
    (89, "textures/block/deepslate_top.png", Tint::None),
    (90, "textures/block/deepslate.png", Tint::None),
    (91, "textures/block/copper_ore.png", Tint::None),
    (92, "textures/block/copper_block.png", Tint::None),
    (93, "textures/block/enchanting_table_top.png", Tint::None),
    (94, "textures/block/enchanting_table_side.png", Tint::None),
    (95, "textures/block/anvil.png", Tint::None),
    (96, "textures/block/brewing_stand.png", Tint::None),
    (97, "textures/block/lapis_ore.png", Tint::None),
    (98, "textures/block/lapis_block.png", Tint::None),
    (99, "textures/block/stone_bricks.png", Tint::None),
    (100, "textures/block/hopper_outside.png", Tint::None),
    (101, "textures/block/bamboo_fence.png", Tint::None),
    (102, "textures/block/piston_side.png", Tint::None),
    (103, "textures/block/piston_top.png", Tint::None),
    (104, "textures/block/piston_bottom.png", Tint::None),
    (105, "textures/block/piston_top_sticky.png", Tint::None),
    (106, "textures/block/purpur_block.png", Tint::None),
    (107, "textures/block/blackstone_top.png", Tint::None),
    (108, "textures/block/blackstone.png", Tint::None),
    (109, "textures/block/prismarine.png", Tint::None),
    (110, "textures/block/sculk.png", Tint::None),
    (111, "textures/block/mangrove_log.png", Tint::None),
    (112, "textures/block/mangrove_log_top.png", Tint::None),
    (113, "textures/block/sea_lantern.png", Tint::None),
    (114, "textures/block/red_wool.png", Tint::None),
    (115, "textures/block/blue_wool.png", Tint::None),
    (116, "textures/block/yellow_wool.png", Tint::None),
    (117, "textures/block/green_wool.png", Tint::None),
    (118, "textures/block/black_wool.png", Tint::None),
    (119, "textures/block/soul_sand.png", Tint::None),
    (120, "textures/block/dragon_egg.png", Tint::None),
];

#[derive(Clone)]
pub struct TextureAtlas {
    pub pixels: Vec<u8>,
    pub size: u32,
    pub inventory_gui: Option<RgbaImage>,
    pub crafting_gui: Option<RgbaImage>,
    pub furnace_gui: Option<RgbaImage>,
    pub hotbar_gui: Option<RgbaImage>,
    pub hotbar_sel: Option<RgbaImage>,
    pub slot_gui: Option<RgbaImage>,
    pub source: String,
}

impl TextureAtlas {
    pub fn load() -> Self {
        if let Some(dir) = find_assets_dir() {
            match Self::from_dir(&dir) {
                Ok(atlas) => {
                    log::info!("Textures chargées depuis {}", dir.display());
                    return atlas;
                }
                Err(e) => log::warn!("Échec assets locaux {}: {e}", dir.display()),
            }
        }
        if let Some(jar) = find_minecraft_jar() {
            match Self::from_jar(&jar) {
                Ok(atlas) => {
                    log::info!("Textures Minecraft chargées depuis {}", jar.display());
                    return atlas;
                }
                Err(e) => log::warn!("Échec chargement jar {}: {e}", jar.display()),
            }
        }
        log::warn!("Jar Minecraft introuvable — textures procédurales de secours");
        Self::procedural_fallback()
    }

    pub fn from_dir(root: &Path) -> Result<Self, String> {
        let mut pixels = vec![0u8; (ATLAS_SIZE * ATLAS_SIZE * 4) as usize];
        let mut loaded = 0u32;

        for (idx, rel, tint) in TILE_SPECS {
            let path = root.join(rel);
            match image::open(&path) {
                Ok(img) => {
                    let rgba = prepare_tile(img, tint);
                    blit_tile(&mut pixels, idx, &rgba);
                    loaded += 1;
                }
                Err(e) => {
                    log::warn!("Texture manquante {}: {e}", path.display());
                    blit_tile(&mut pixels, idx, &solid_tile([200, 0, 200, 255]));
                }
            }
        }

        if loaded < 8 {
            return Err(format!("trop peu de textures ({loaded}) dans {}", root.display()));
        }

        // Composite grass side (base + overlay teinté)
        let side = root.join("textures/block/grass_block_side.png");
        let overlay = root.join("textures/block/grass_block_side_overlay.png");
        if let (Ok(base), Ok(over)) = (image::open(&side), image::open(&overlay)) {
            blit_tile(&mut pixels, 1, &composite_grass_side(base, over));
        }

        Ok(Self {
            pixels,
            size: ATLAS_SIZE,
            inventory_gui: load_png_file(&root.join("textures/gui/container/inventory.png")),
            crafting_gui: load_png_file(&root.join("textures/gui/container/crafting_table.png")),
            furnace_gui: load_png_file(&root.join("textures/gui/container/furnace.png")),
            hotbar_gui: load_png_file(&root.join("textures/gui/sprites/hud/hotbar.png")),
            hotbar_sel: load_png_file(&root.join("textures/gui/sprites/hud/hotbar_selection.png")),
            slot_gui: load_png_file(&root.join("textures/gui/sprites/container/slot.png")),
            source: root.display().to_string(),
        })
    }

    pub fn from_jar(jar_path: &Path) -> Result<Self, String> {
        let file = File::open(jar_path).map_err(|e| e.to_string())?;
        let mut zip = ZipArchive::new(file).map_err(|e| e.to_string())?;

        let mut pixels = vec![0u8; (ATLAS_SIZE * ATLAS_SIZE * 4) as usize];

        for (idx, rel, tint) in TILE_SPECS {
            let path = format!("assets/minecraft/{rel}");
            match read_png_from_zip(&mut zip, &path) {
                Ok(img) => {
                    let rgba = prepare_tile(img, tint);
                    blit_tile(&mut pixels, idx, &rgba);
                }
                Err(e) => {
                    log::warn!("Texture manquante {path}: {e}");
                    blit_tile(&mut pixels, idx, &solid_tile([200, 0, 200, 255]));
                }
            }
        }

        if let Ok(base) = read_png_from_zip(
            &mut zip,
            "assets/minecraft/textures/block/grass_block_side.png",
        ) {
            if let Ok(overlay) = read_png_from_zip(
                &mut zip,
                "assets/minecraft/textures/block/grass_block_side_overlay.png",
            ) {
                blit_tile(&mut pixels, 1, &composite_grass_side(base, overlay));
            }
        }

        Ok(Self {
            pixels,
            size: ATLAS_SIZE,
            inventory_gui: read_png_from_zip(
                &mut zip,
                "assets/minecraft/textures/gui/container/inventory.png",
            )
            .ok()
            .map(|i| i.to_rgba8()),
            crafting_gui: read_png_from_zip(
                &mut zip,
                "assets/minecraft/textures/gui/container/crafting_table.png",
            )
            .ok()
            .map(|i| i.to_rgba8()),
            furnace_gui: read_png_from_zip(
                &mut zip,
                "assets/minecraft/textures/gui/container/furnace.png",
            )
            .ok()
            .map(|i| i.to_rgba8()),
            hotbar_gui: read_png_from_zip(
                &mut zip,
                "assets/minecraft/textures/gui/sprites/hud/hotbar.png",
            )
            .ok()
            .map(|i| i.to_rgba8()),
            hotbar_sel: read_png_from_zip(
                &mut zip,
                "assets/minecraft/textures/gui/sprites/hud/hotbar_selection.png",
            )
            .ok()
            .map(|i| i.to_rgba8()),
            slot_gui: read_png_from_zip(
                &mut zip,
                "assets/minecraft/textures/gui/sprites/container/slot.png",
            )
            .ok()
            .map(|i| i.to_rgba8()),
            source: jar_path.display().to_string(),
        })
    }

    pub fn tile_rgba(&self, tile_idx: u8) -> RgbaImage {
        let mut img = RgbaImage::new(TILE, TILE);
        let ox = (tile_idx as u32 % ATLAS_TILES) * TILE;
        let oy = (tile_idx as u32 / ATLAS_TILES) * TILE;
        for y in 0..TILE {
            for x in 0..TILE {
                let i = (((oy + y) * self.size + (ox + x)) * 4) as usize;
                img.put_pixel(
                    x,
                    y,
                    image::Rgba([
                        self.pixels[i],
                        self.pixels[i + 1],
                        self.pixels[i + 2],
                        self.pixels[i + 3],
                    ]),
                );
            }
        }
        img
    }

    pub fn egui_tile(&self, ctx: &egui::Context, id: &str, tile_idx: u8) -> egui::TextureHandle {
        let img = self.tile_rgba(tile_idx);
        let color = egui::ColorImage::from_rgba_unmultiplied(
            [TILE as usize, TILE as usize],
            img.as_raw(),
        );
        ctx.load_texture(id, color, egui::TextureOptions::NEAREST)
    }

    pub fn egui_image(
        &self,
        ctx: &egui::Context,
        id: &str,
        img: &RgbaImage,
    ) -> egui::TextureHandle {
        let color = egui::ColorImage::from_rgba_unmultiplied(
            [img.width() as usize, img.height() as usize],
            img.as_raw(),
        );
        ctx.load_texture(id, color, egui::TextureOptions::NEAREST)
    }

    fn procedural_fallback() -> Self {
        let mut pixels = vec![128u8; (ATLAS_SIZE * ATLAS_SIZE * 4) as usize];
        for i in 0..74u8 {
            if i == 0 {
                blit_tile(&mut pixels, i, &noise_grass_tile());
                continue;
            }
            let color = match i {
                1 => [100, 140, 60, 255],
                2 => [120, 85, 55, 255],
                3 => [125, 125, 125, 255],
                11 => [35, 85, 200, 150],
                12 => [200, 230, 255, 80],
                28 => [255, 200, 50, 255],
                38 => [220, 80, 20, 255],
                47 => [110, 70, 40, 255],
                48..=51 => [90u8.saturating_add(i.saturating_sub(48) * 30), 160, 50, 255],
                52 => [120, 40, 40, 255],
                53 => [90, 20, 160, 180],
                54 => [180, 40, 40, 255],
                55 => [255, 140, 20, 200],
                56 => [180, 20, 20, 255],
                57 => [200, 40, 40, 255],
                58 => [100, 80, 60, 255],
                59 => [80, 30, 35, 255],
                60 => [200, 200, 140, 255],
                61..=64 => [220, 120, 40, 255],
                65..=68 => [180, 160, 60, 255],
                69 => [70, 160, 50, 255],
                70..=73 => [40, 120, 30, 255],
                _ => [140, 140, 140, 255],
            };
            blit_tile(&mut pixels, i, &solid_tile(color));
        }
        Self {
            pixels,
            size: ATLAS_SIZE,
            inventory_gui: None,
            crafting_gui: None,
            furnace_gui: None,
            hotbar_gui: None,
            hotbar_sel: None,
            slot_gui: None,
            source: "procedural".into(),
        }
    }
}

#[derive(Clone, Copy)]
enum Tint {
    None,
    Grass,
    GrassSide,
    Leaves,
    Water,
    Lava,
}

fn find_assets_dir() -> Option<PathBuf> {
    let candidates = [
        PathBuf::from("assets/minecraft"),
        PathBuf::from("./assets/minecraft"),
    ];
    for c in candidates {
        if c.join("textures/block/dirt.png").exists() {
            return Some(c);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let p = dir.join("assets/minecraft");
            if p.join("textures/block/dirt.png").exists() {
                return Some(p);
            }
            // cargo run: target/release → ../../assets
            let p = dir.join("../../assets/minecraft");
            if p.join("textures/block/dirt.png").exists() {
                return Some(p);
            }
        }
    }
    // Chemin absolu du crate (dev)
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/minecraft");
    if manifest.join("textures/block/dirt.png").exists() {
        return Some(manifest);
    }
    None
}

fn find_minecraft_jar() -> Option<PathBuf> {
    let candidates = [
        "/home/yumesion/.var/app/org.prismlauncher.PrismLauncher/data/PrismLauncher/libraries/com/mojang/minecraft/1.21.11/minecraft-1.21.11-client.jar",
        "/home/yumesion/.var/app/org.prismlauncher.PrismLauncher/data/PrismLauncher/libraries/com/mojang/minecraft/1.21.1/minecraft-1.21.1-client.jar",
    ];
    for c in candidates {
        let p = PathBuf::from(c);
        if p.exists() {
            return Some(p);
        }
    }
    let root = PathBuf::from(
        "/home/yumesion/.var/app/org.prismlauncher.PrismLauncher/data/PrismLauncher/libraries/com/mojang/minecraft",
    );
    if root.is_dir() {
        if let Ok(entries) = std::fs::read_dir(&root) {
            let mut jars = Vec::new();
            for e in entries.flatten() {
                let dir = e.path();
                if dir.is_dir() {
                    if let Ok(files) = std::fs::read_dir(&dir) {
                        for f in files.flatten() {
                            let p = f.path();
                            if p.extension().and_then(|x| x.to_str()) == Some("jar")
                                && p.file_name()
                                    .and_then(|n| n.to_str())
                                    .map(|n| n.contains("client"))
                                    .unwrap_or(false)
                            {
                                jars.push(p);
                            }
                        }
                    }
                }
            }
            jars.sort();
            if let Some(last) = jars.pop() {
                return Some(last);
            }
        }
    }
    if let Some(home) = dirs::home_dir() {
        let versions = home.join(".minecraft/versions");
        if versions.is_dir() {
            if let Ok(entries) = std::fs::read_dir(versions) {
                for e in entries.flatten() {
                    let jar = e.path().join(format!("{}.jar", e.file_name().to_string_lossy()));
                    if jar.exists() {
                        return Some(jar);
                    }
                }
            }
        }
    }
    None
}

fn load_png_file(path: &Path) -> Option<RgbaImage> {
    image::open(path).ok().map(|i| i.to_rgba8())
}

fn read_png_from_zip<R: Read + std::io::Seek>(
    zip: &mut ZipArchive<R>,
    path: &str,
) -> Result<DynamicImage, String> {
    let mut entry = zip.by_name(path).map_err(|e| e.to_string())?;
    let mut buf = Vec::new();
    entry.read_to_end(&mut buf).map_err(|e| e.to_string())?;
    image::load_from_memory(&buf).map_err(|e| e.to_string())
}

fn prepare_tile(img: DynamicImage, tint: Tint) -> RgbaImage {
    let mut rgba = normalize_tile(img);
    match tint {
        Tint::None | Tint::GrassSide => {}
        Tint::Grass => {
            apply_multiply_tint(&mut rgba, GRASS_TINT);
            // Le dessus herbe vanilla est du gris — contraste fort pour le grain
            boost_luma_contrast(&mut rgba, 2.2, 0.12);
        }
        Tint::Leaves => apply_multiply_tint(&mut rgba, LEAVES_TINT),
        Tint::Water => {
            for p in rgba.pixels_mut() {
                p.0[3] = 180;
            }
        }
        Tint::Lava => {
            for p in rgba.pixels_mut() {
                p.0[3] = 255;
            }
        }
    }
    rgba
}

fn normalize_tile(img: DynamicImage) -> RgbaImage {
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    if w == TILE && h == TILE {
        return rgba;
    }
    let mut out = RgbaImage::new(TILE, TILE);
    for y in 0..TILE.min(h) {
        for x in 0..TILE.min(w) {
            out.put_pixel(x, y, *rgba.get_pixel(x, y));
        }
    }
    if w > TILE && h > TILE && w == h {
        let scale = w / TILE;
        for y in 0..TILE {
            for x in 0..TILE {
                out.put_pixel(x, y, *rgba.get_pixel(x * scale, y * scale));
            }
        }
    }
    out
}

fn apply_multiply_tint(img: &mut RgbaImage, tint: [u8; 3]) {
    for p in img.pixels_mut() {
        p.0[0] = ((p.0[0] as u16 * tint[0] as u16) / 255) as u8;
        p.0[1] = ((p.0[1] as u16 * tint[1] as u16) / 255) as u8;
        p.0[2] = ((p.0[2] as u16 * tint[2] as u16) / 255) as u8;
    }
}

/// Remonte le contraste autour de la moyenne pour que le grain d'herbe se voie.
fn boost_luma_contrast(img: &mut RgbaImage, amount: f32, lift: f32) {
    let mut sum = 0.0f32;
    let n = (TILE * TILE) as f32;
    for p in img.pixels() {
        sum += (p.0[0] as f32 * 0.299 + p.0[1] as f32 * 0.587 + p.0[2] as f32 * 0.114) / 255.0;
    }
    let mean = sum / n;
    for p in img.pixels_mut() {
        for c in 0..3 {
            let v = p.0[c] as f32 / 255.0;
            let mut out = mean + (v - mean) * amount + lift;
            out = out.clamp(0.0, 1.0);
            p.0[c] = (out * 255.0) as u8;
        }
    }
}

fn composite_grass_side(base: DynamicImage, overlay: DynamicImage) -> RgbaImage {
    let mut base = normalize_tile(base);
    let over = normalize_tile(overlay);
    for y in 0..TILE {
        for x in 0..TILE {
            let o = over.get_pixel(x, y).0;
            if o[3] > 10 || o[0] > 10 {
                let strength = o[0].max(o[3]);
                if strength > 8 {
                    let mut tinted = [
                        ((strength as u16 * GRASS_TINT[0] as u16) / 255) as u8,
                        ((strength as u16 * GRASS_TINT[1] as u16) / 255) as u8,
                        ((strength as u16 * GRASS_TINT[2] as u16) / 255) as u8,
                        255,
                    ];
                    let b = base.get_pixel(x, y).0;
                    let a = strength as u16;
                    for i in 0..3 {
                        tinted[i] =
                            (((tinted[i] as u16 * a) + (b[i] as u16 * (255 - a))) / 255) as u8;
                    }
                    base.put_pixel(x, y, image::Rgba(tinted));
                }
            }
        }
    }
    base
}

fn blit_tile(atlas: &mut [u8], tile_idx: u8, tile: &RgbaImage) {
    let ox = (tile_idx as u32 % ATLAS_TILES) * TILE;
    let oy = (tile_idx as u32 / ATLAS_TILES) * TILE;
    for y in 0..TILE {
        for x in 0..TILE {
            let p = tile.get_pixel(x, y).0;
            let i = (((oy + y) * ATLAS_SIZE + (ox + x)) * 4) as usize;
            atlas[i..i + 4].copy_from_slice(&p);
        }
    }
}

fn solid_tile(rgba: [u8; 4]) -> RgbaImage {
    let mut img = RgbaImage::new(TILE, TILE);
    for p in img.pixels_mut() {
        *p = image::Rgba(rgba);
    }
    img
}

fn noise_grass_tile() -> RgbaImage {
    let mut img = RgbaImage::new(TILE, TILE);
    for y in 0..TILE {
        for x in 0..TILE {
            let n = ((x.wrapping_mul(37) ^ y.wrapping_mul(17)) % 40) as u8;
            let g = 90u8.saturating_add(n);
            img.put_pixel(x, y, image::Rgba([70, g, 40, 255]));
        }
    }
    img
}

/// Mapping item → tile atlas pour l'UI
pub fn item_tile_index(item: crate::item::ItemId) -> Option<u8> {
    use crate::item::ItemId::*;
    Some(match item {
        Grass => 0,
        Dirt => 2,
        Stone => 3,
        Sand => 4,
        Wood => 6,
        Leaves => 7,
        Cobblestone => 9,
        Planks => 10,
        Glass => 12,
        CoalOre | Coal => 13,
        IronOre | IronIngot | IronBlock => 14,
        GoldOre | GoldIngot | GoldBlock => 15,
        DiamondOre | Diamond | DiamondBlock => 16,
        CraftingTable => 17,
        Furnace => 20,
        Sandstone => 21,
        Snow => 22,
        Ice => 23,
        Cactus => 24,
        Clay => 25,
        Gravel => 26,
        Bricks => 27,
        Torch => 28,
        Chest => 29,
        Door => 30,
        Bed => 31,
        Ladder => 32,
        Bookshelf => 36,
        Glowstone => 37,
        Obsidian => 39,
        Pumpkin => 41,
        Melon => 43,
        Hay | Wheat => 45,
        Wool => 46,
        Stick => 6,
        Seeds | Carrot => 48,
        RawBeef | CookedBeef | Bread | Apple | RawPorkchop | RawChicken | RawRabbit
        | RawCod | RawSalmon | RottenFlesh => 4,
        Bone | Gunpowder | String | EnderPearl | Feather | Flint | Leather | Slimeball
        | GlowstoneDust | Arrow | BoneMeal | Emerald | SpiderEye | BlazeRod
        | Paper | Book | Map | Compass | Clock | EyeOfEnder | NetheriteScrap
        | NetheriteIngot | Shield => 3,
        Bow | FlintAndSteel | Bucket | Boat | TNT | Netherrack => 39,
        OakSlab => 10,
        StoneSlab => 74,
        BlastFurnace => 77,
        Smoker => 79,
        AncientDebris => 81,
        NetheriteBlock => 82,
        EndPortalFrame => 83,
        Spawner => 86,
        MossyCobble => 87,
        Rail => 88,
        Deepslate => 90,
        CopperOre | CopperIngot => 91,
        CopperBlock => 92,
        EnchantingTable => 93,
        Anvil => 95,
        BrewingStand | Potion => 96,
        LapisOre | LapisLazuli => 97,
        LapisBlock => 98,
        StoneBricks => 99,
        Hopper => 100,
        Fence => 101,
        FishingRod | Minecart | Elytra => 3,
        Piston => 103,
        StickyPiston => 105,
        Purpur => 106,
        Blackstone => 108,
        Prismarine | SeaLantern => 109,
        Sculk => 110,
        MangroveLog => 111,
        RedDye | RedWool => 114,
        BlueDye | BlueWool => 115,
        YellowDye | YellowWool => 116,
        GreenDye | GreenWool => 117,
        BlackDye | BlackWool => 118,
        WhiteDye => 46,
        OakStairs => 10,
        StoneStairs => 9,
        SoulSand => 119,
        EndCrystal => 120,
        _ if item.is_armor() => 33,
        _ if item.is_tool() => 3,
        _ => return None,
    })
}

pub fn item_tint(name_hint: &str) -> egui::Color32 {
    match name_hint {
        n if n.contains("Herbe") => egui::Color32::from_rgb(90, 160, 55),
        n if n.contains("Terre") => egui::Color32::from_rgb(120, 85, 55),
        n if n.contains("Pierre") || n.contains("Cobble") => egui::Color32::from_rgb(125, 125, 125),
        n if n.contains("Sable") => egui::Color32::from_rgb(220, 210, 150),
        n if n.contains("Bois") || n.contains("Planche") => egui::Color32::from_rgb(150, 110, 60),
        _ => egui::Color32::from_rgb(140, 140, 140),
    }
}
