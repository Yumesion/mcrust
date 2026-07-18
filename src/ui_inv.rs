//! Écran inventaire style Minecraft (un seul panneau, positions vanilla).

use crate::commands::creative_palette;
use crate::crafting::{consume_craft_grid, match_grid};
use crate::inventory::Inventory;
use crate::item::{ItemId, ItemStack};
use crate::registry::Registry;
use crate::skin::SkinManager;
use crate::textures::{self, TextureAtlas};

/// Quelle GUI container est ouverte.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ContainerKind {
    #[default]
    Player,
    CraftingTable,
    Furnace,
    Chest,
}

const GUI_W: f32 = 176.0;
const GUI_H: f32 = 166.0;
const SCALE: f32 = 3.0;
const SLOT: f32 = 16.0 * SCALE;

/// Dessine l'inventaire / établi / four / coffre comme Minecraft.
pub fn draw_container(
    ctx: &egui::Context,
    atlas: &TextureAtlas,
    inv: &mut Inventory,
    kind: ContainerKind,
    registry: &Registry,
    skin: &SkinManager,
    furnace_progress: f32,
    chest_slots: Option<&mut [ItemStack]>,
    creative: bool,
    creative_search: &mut String,
) {
    // Fond sombre semi-transparent (comme MC)
    egui::Area::new(egui::Id::new("mc_inv_dim"))
        .fixed_pos(egui::pos2(0.0, 0.0))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            let screen = ctx.screen_rect();
            ui.painter().rect_filled(
                screen,
                0.0,
                egui::Color32::from_black_alpha(160),
            );
            // Absorb clicks on dimmer
            ui.allocate_rect(screen, egui::Sense::CLICK);
        });

    let panel_w = GUI_W * SCALE;
    let panel_h = GUI_H * SCALE;
    let screen = ctx.screen_rect();
    let origin = egui::pos2(
        (screen.width() - panel_w) * 0.5,
        (screen.height() - panel_h) * 0.5,
    );

    let bg = match kind {
        ContainerKind::Player => atlas.inventory_gui.as_ref(),
        ContainerKind::CraftingTable => atlas
            .crafting_gui
            .as_ref()
            .or(atlas.inventory_gui.as_ref()),
        ContainerKind::Furnace => atlas.furnace_gui.as_ref().or(atlas.inventory_gui.as_ref()),
        ContainerKind::Chest => atlas.inventory_gui.as_ref(),
    };

    egui::Area::new(egui::Id::new("mc_inv_panel"))
        .fixed_pos(origin)
        .order(egui::Order::Foreground)
        .interactable(true)
        .show(ctx, |ui| {
            let panel = egui::Rect::from_min_size(origin, egui::vec2(panel_w, panel_h));
            ui.set_clip_rect(panel.expand(4.0));

            if let Some(gui) = bg {
                let cropped = crop_gui(gui);
                let handle = atlas.egui_image(ui.ctx(), &format!("mc_gui_{kind:?}"), &cropped);
                ui.painter().image(
                    handle.id(),
                    panel,
                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    egui::Color32::WHITE,
                );
            } else {
                ui.painter().rect_filled(
                    panel,
                    4.0,
                    egui::Color32::from_rgb(198, 198, 198),
                );
            }

            // Aperçu joueur (inventaire perso seulement)
            if kind == ContainerKind::Player {
                draw_player_preview(ui, skin, origin);
            }

            // Slots craft selon le mode
            match kind {
                ContainerKind::Player => {
                    // Armure (casque → bottes) à gauche
                    let armor_xy = [(8, 8), (8, 26), (8, 44), (8, 62)];
                    for (i, (x, y)) in armor_xy.iter().enumerate() {
                        if slot_at(ui, atlas, origin, *x, *y, inv.armor[i], false).clicked() {
                            inv.swap_armor(i);
                        }
                    }
                    // 2×2 craft — positions vanilla
                    let craft_xy = [(98, 18), (116, 18), (98, 36), (116, 36)];
                    for (i, (x, y)) in craft_xy.iter().enumerate() {
                        if slot_at(ui, atlas, origin, *x, *y, inv.craft2[i], false).clicked() {
                            inv.swap_with_selected_craft2(i);
                        }
                    }
                    if slot_at(ui, atlas, origin, 154, 28, inv.craft_result, false).clicked() {
                        take_craft_result(inv, registry, true);
                    }
                }
                ContainerKind::CraftingTable => {
                    for row in 0i32..3 {
                        for col in 0i32..3 {
                            let i = (row * 3 + col) as usize;
                            let x = 30 + col * 18;
                            let y = 17 + row * 18;
                            if slot_at(ui, atlas, origin, x, y, inv.craft3[i], false).clicked() {
                                inv.swap_with_selected_craft3(i);
                            }
                        }
                    }
                    if slot_at(ui, atlas, origin, 124, 35, inv.craft_result, false).clicked() {
                        take_craft_result(inv, registry, false);
                    }
                }
                ContainerKind::Furnace => {
                    if slot_at(ui, atlas, origin, 56, 17, inv.furnace_input, false).clicked() {
                        inv.swap_furnace_input();
                    }
                    if slot_at(ui, atlas, origin, 56, 53, inv.furnace_fuel, false).clicked() {
                        inv.swap_furnace_fuel();
                    }
                    let out = inv.furnace_output;
                    if slot_at(ui, atlas, origin, 116, 35, out, false).clicked() && !out.is_empty()
                    {
                        if inv.cursor.is_empty() {
                            inv.cursor = out;
                            inv.furnace_output = ItemStack::empty();
                        }
                    }
                    let t = (furnace_progress / 3.0).clamp(0.0, 1.0);
                    let arrow = egui::Rect::from_min_size(
                        origin + egui::vec2(79.0 * SCALE, 34.0 * SCALE),
                        egui::vec2(24.0 * SCALE * t, 17.0 * SCALE),
                    );
                    ui.painter()
                        .rect_filled(arrow, 0.0, egui::Color32::from_rgb(255, 200, 60));
                }
                ContainerKind::Chest => {
                    if let Some(slots) = chest_slots {
                        for row in 0i32..3 {
                            for col in 0i32..9 {
                                let i = (row * 9 + col) as usize;
                                if i >= slots.len() {
                                    continue;
                                }
                                let x = 8 + col * 18;
                                let y = 18 + row * 18;
                                if slot_at(ui, atlas, origin, x, y, slots[i], false).clicked() {
                                    let tmp = inv.cursor;
                                    inv.cursor = slots[i];
                                    slots[i] = tmp;
                                }
                            }
                        }
                    }
                }
            }

            // Inventaire principal (slots 9..35) — 3 rangées
            for row in 0i32..3 {
                for col in 0i32..9 {
                    let i = (9 + row * 9 + col) as usize;
                    let x = 8 + col * 18;
                    let y = 84 + row * 18;
                    let selected = i == inv.selected;
                    if slot_at(ui, atlas, origin, x, y, inv.slots[i], selected).clicked() {
                        inv.swap_with_selected(i);
                    }
                }
            }

            // Hotbar (slots 0..8)
            for col in 0i32..9 {
                let i = col as usize;
                let x = 8 + col * 18;
                let y = 142;
                let selected = i == inv.selected;
                if slot_at(ui, atlas, origin, x, y, inv.slots[i], selected).clicked() {
                    inv.swap_with_selected(i);
                    inv.selected = i;
                }
            }
        });

    // Livre de recettes (établi ou inventaire joueur)
    if matches!(kind, ContainerKind::CraftingTable | ContainerKind::Player) {
        let book_x = if kind == ContainerKind::Player && creative {
            origin.x + panel_w + 12.0 + 216.0 + 24.0
        } else {
            origin.x + panel_w + 12.0
        };
        egui::Area::new(egui::Id::new("mc_recipe_book"))
            .fixed_pos(egui::pos2(book_x, origin.y))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(egui::Color32::from_rgb(198, 198, 198))
                    .stroke(egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(50, 50, 50)))
                    .inner_margin(6.0)
                    .show(ui, |ui| {
                        ui.set_width(200.0);
                        ui.label(egui::RichText::new("Livre de recettes").strong());
                        ui.separator();
                        let (grid_w, grid_h): (usize, usize) = if kind == ContainerKind::Player {
                            (2, 2)
                        } else {
                            (3, 3)
                        };
                        egui::ScrollArea::vertical()
                            .max_height(panel_h - 40.0)
                            .show(ui, |ui| {
                                for recipe in &registry.recipes {
                                    let Some(result_id) = registry.item_by_name(&recipe.result)
                                    else {
                                        continue;
                                    };
                                    ui.horizontal(|ui| {
                                        let size = 24.0;
                                        let (rect, _) = ui.allocate_exact_size(
                                            egui::vec2(size, size),
                                            egui::Sense::HOVER,
                                        );
                                        ui.painter().rect_filled(
                                            rect,
                                            2.0,
                                            egui::Color32::from_rgb(160, 160, 160),
                                        );
                                        if let Some(tile) = textures::item_tile_index(result_id) {
                                            let tex_id = format!("recipe_tile_{tile}");
                                            let handle =
                                                atlas.egui_tile(ui.ctx(), &tex_id, tile);
                                            ui.painter().image(
                                                handle.id(),
                                                rect.shrink(2.0),
                                                egui::Rect::from_min_max(
                                                    egui::pos2(0.0, 0.0),
                                                    egui::pos2(1.0, 1.0),
                                                ),
                                                egui::Color32::WHITE,
                                            );
                                        }
                                        let resp = ui.button(result_id.name());
                                        if resp.clicked() {
                                            fill_craft_grid_from_recipe(
                                                inv, recipe, registry, kind, grid_w, grid_h,
                                            );
                                        }
                                    });
                                }
                            });
                    });
            });
    }

    // Palette créative (mode créatif, inventaire joueur uniquement)
    if kind == ContainerKind::Player && creative {
        let pal_x = origin.x + panel_w + 12.0;
        egui::Area::new(egui::Id::new("mc_creative_palette"))
            .fixed_pos(egui::pos2(pal_x, origin.y))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(egui::Color32::from_rgb(198, 198, 198))
                    .stroke(egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(50, 50, 50)))
                    .inner_margin(6.0)
                    .show(ui, |ui| {
                        ui.set_width(216.0);
                        ui.label(egui::RichText::new("Créatif").strong());
                        ui.horizontal(|ui| {
                            ui.label("🔍");
                            ui.text_edit_singleline(creative_search);
                        });
                        ui.separator();
                        let q = creative_search.to_lowercase();
                        egui::ScrollArea::vertical()
                            .max_height(panel_h - 60.0)
                            .show(ui, |ui| {
                                ui.horizontal_wrapped(|ui| {
                                    for id in creative_palette() {
                                        if !q.is_empty() {
                                            let name = id.name().to_lowercase();
                                            let key = format!("{id:?}").to_lowercase();
                                            if !name.contains(&q) && !key.contains(&q) {
                                                continue;
                                            }
                                        }
                                        let size = 32.0;
                                        let (rect, resp) = ui.allocate_exact_size(
                                            egui::vec2(size, size),
                                            egui::Sense::CLICK,
                                        );
                                        ui.painter().rect_filled(
                                            rect,
                                            2.0,
                                            egui::Color32::from_rgb(160, 160, 160),
                                        );
                                        if let Some(tile) = textures::item_tile_index(id) {
                                            let tex_id = format!("creative_tile_{tile}");
                                            let handle = atlas.egui_tile(ui.ctx(), &tex_id, tile);
                                            ui.painter().image(
                                                handle.id(),
                                                rect.shrink(3.0),
                                                egui::Rect::from_min_max(
                                                    egui::pos2(0.0, 0.0),
                                                    egui::pos2(1.0, 1.0),
                                                ),
                                                egui::Color32::WHITE,
                                            );
                                        } else {
                                            ui.painter().rect_filled(
                                                rect.shrink(4.0),
                                                1.0,
                                                textures::item_tint(id.name()),
                                            );
                                        }
                                        let resp = resp.on_hover_text(id.name());
                                        if resp.clicked() {
                                            let count =
                                                if id.is_tool() { 1 } else { id.max_stack() };
                                            inv.slots[inv.selected] = ItemStack::new(id, count);
                                        }
                                    }
                                });
                            });
                    });
            });
    }

    // Item sous le curseur
    if !inv.cursor.is_empty() {
        if let Some(pos) = ctx.pointer_latest_pos() {
            egui::Area::new(egui::Id::new("mc_cursor_item"))
                .fixed_pos(pos + egui::vec2(8.0, 8.0))
                .order(egui::Order::Tooltip)
                .show(ctx, |ui| {
                    let size = 32.0;
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::HOVER);
                    if let Some(tile) = textures::item_tile_index(inv.cursor.id) {
                        let handle = atlas.egui_tile(ui.ctx(), &format!("cur_{tile}"), tile);
                        ui.painter().image(
                            handle.id(),
                            rect,
                            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            egui::Color32::WHITE,
                        );
                    }
                    if inv.cursor.count > 1 {
                        ui.painter().text(
                            rect.right_bottom(),
                            egui::Align2::RIGHT_BOTTOM,
                            format!("{}", inv.cursor.count),
                            egui::FontId::monospace(14.0),
                            egui::Color32::WHITE,
                        );
                    }
                });
        }
    }
}

/// Tente de remplir la grille de craft ouverte avec les ingrédients de `recipe`,
/// en les consommant depuis l'inventaire du joueur. Ne fait rien si la grille
/// n'est pas vide ou si les ingrédients manquent.
fn fill_craft_grid_from_recipe(
    inv: &mut Inventory,
    recipe: &crate::crafting::Recipe,
    registry: &Registry,
    kind: ContainerKind,
    grid_w: usize,
    grid_h: usize,
) {
    let rw = recipe.width as usize;
    let rh = recipe.height as usize;
    if rw > grid_w || rh > grid_h {
        return;
    }
    let grid_len = grid_w * grid_h;
    let already_filled = match kind {
        ContainerKind::Player => inv.craft2.iter().any(|s| !s.is_empty()),
        _ => inv.craft3.iter().any(|s| !s.is_empty()),
    };
    if already_filled {
        return;
    }
    // Compte les ingrédients requis par nom, puis vérifie leur disponibilité.
    let mut needed: Vec<(ItemId, u8)> = Vec::new();
    for name in &recipe.pattern {
        if name.is_empty() || name == "air" {
            continue;
        }
        let Some(id) = registry.item_by_name(name) else {
            return;
        };
        if let Some(entry) = needed.iter_mut().find(|(i, _)| *i == id) {
            entry.1 += 1;
        } else {
            needed.push((id, 1));
        }
    }
    for (id, count) in &needed {
        if inv.find_item_count(*id) < *count {
            return;
        }
    }
    for (id, count) in &needed {
        inv.consume_item(*id, *count);
    }
    let mut new_grid = vec![ItemStack::empty(); grid_len];
    for y in 0..rh {
        for x in 0..rw {
            let name = &recipe.pattern[y * rw + x];
            if name.is_empty() || name == "air" {
                continue;
            }
            if let Some(id) = registry.item_by_name(name) {
                new_grid[y * grid_w + x] = ItemStack::new(id, 1);
            }
        }
    }
    match kind {
        ContainerKind::Player => inv.craft2 = new_grid,
        _ => inv.craft3 = new_grid,
    }
}

fn take_craft_result(inv: &mut Inventory, registry: &Registry, prefer_2x2: bool) {
    let result = inv.craft_result;
    if result.is_empty() {
        return;
    }
    if !inv.cursor.is_empty() && inv.cursor.id != result.id {
        return;
    }
    if inv.cursor.is_empty() {
        inv.cursor = result;
    } else {
        let max = result.id.max_stack();
        let space = max.saturating_sub(inv.cursor.count);
        if space == 0 {
            return;
        }
        let add = result.count.min(space);
        inv.cursor.count += add;
        if add < result.count {
            return; // partial not supported simply
        }
    }
    let use_3 = match_grid(&inv.craft3, 3, registry).is_some();
    let use_2 = match_grid(&inv.craft2, 2, registry).is_some();
    if prefer_2x2 {
        if use_2 {
            consume_craft_grid(&mut inv.craft2);
        } else if use_3 {
            consume_craft_grid(&mut inv.craft3);
        }
    } else if use_3 {
        consume_craft_grid(&mut inv.craft3);
    } else if use_2 {
        consume_craft_grid(&mut inv.craft2);
    }
}

fn crop_gui(gui: &image::RgbaImage) -> image::RgbaImage {
    let w = GUI_W as u32;
    let h = GUI_H as u32;
    if gui.width() >= w && gui.height() >= h {
        image::imageops::crop_imm(gui, 0, 0, w, h).to_image()
    } else {
        gui.clone()
    }
}

fn slot_at(
    ui: &mut egui::Ui,
    atlas: &TextureAtlas,
    origin: egui::Pos2,
    gui_x: i32,
    gui_y: i32,
    stack: ItemStack,
    selected: bool,
) -> egui::Response {
    let pos = origin + egui::vec2(gui_x as f32 * SCALE, gui_y as f32 * SCALE);
    let rect = egui::Rect::from_min_size(pos, egui::vec2(SLOT, SLOT));
    let resp = ui.interact(rect, ui.id().with(gui_x).with(gui_y), egui::Sense::CLICK);
    let painter = ui.painter();

    if selected {
        painter.rect_stroke(
            rect.shrink(1.0),
            0.0,
            egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(255, 255, 255)),
            egui::StrokeKind::Outside,
        );
    }

    if !stack.is_empty() {
        let icon = egui::Rect::from_center_size(rect.center(), egui::vec2(SLOT * 0.88, SLOT * 0.88));
        if let Some(tile) = textures::item_tile_index(stack.id) {
            let tex_id = format!("inv_tile_{tile}");
            let handle = atlas.egui_tile(ui.ctx(), &tex_id, tile);
            painter.image(
                handle.id(),
                icon,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );
        } else {
            painter.rect_filled(icon, 1.0, textures::item_tint(stack.id.name()));
        }
        if stack.count > 1 {
            painter.text(
                rect.right_bottom() - egui::vec2(2.0, 1.0),
                egui::Align2::RIGHT_BOTTOM,
                format!("{}", stack.count),
                egui::FontId::monospace(14.0),
                egui::Color32::WHITE,
            );
        }
    }
    if !stack.is_empty() {
        resp.on_hover_text(stack.id.name())
    } else {
        resp
    }
}

/// Mini Steve 2D face au joueur (zone vanilla ~51×72).
fn draw_player_preview(ui: &mut egui::Ui, skin: &SkinManager, origin: egui::Pos2) {
    let preview = skin.inventory_preview_rgba(48, 72);
    let color = egui::ColorImage::from_rgba_unmultiplied(
        [preview.width() as usize, preview.height() as usize],
        preview.as_raw(),
    );
    let tex = ui.ctx().load_texture(
        "mc_player_preview",
        color,
        egui::TextureOptions::NEAREST,
    );
    // Zone personnage inventaire vanilla ≈ (26,8) taille ~52×70
    let rect = egui::Rect::from_min_size(
        origin + egui::vec2(26.0 * SCALE, 8.0 * SCALE),
        egui::vec2(52.0 * SCALE * 0.85, 70.0 * SCALE * 0.9),
    );
    ui.painter().image(
        tex.id(),
        rect,
        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
        egui::Color32::WHITE,
    );
}
