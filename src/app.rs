use crate::audio::Audio;
use crate::block::BlockId;
use crate::chat::Chat;
use crate::commands::{self, CommandContext, CommandResult, Difficulty};
use crate::crafting::{is_fuel, match_grid, smelt_result};
use crate::dimension::{self, Dimension};
use crate::entity::EntityWorld;
use crate::item::ItemId;
use crate::keybinds::{Action, KeyBinds};
use crate::menu::{self, MenuAction, Screen};
use crate::mobs::MobWorld;
use crate::net::{ClientMessage, NetClient, RemotePlayer, ServerMessage};
use crate::player::{GameMode, Player};
use crate::raycast::{aabb_intersects_blocks, break_block, place_block, raycast};
use crate::registry::Registry;
use crate::renderer::Renderer;
use crate::save::{self, WorldMeta};
use crate::skin::SkinManager;
use crate::terrain;
use crate::weather::Weather;
use crate::world::{ChunkPos, World};
use crate::xp::XpWorld;
use clap::Parser;
use glam::{IVec3, Vec3};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{DeviceEvent, ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{CursorGrabMode, Window, WindowId};

use crate::textures::{self, TextureAtlas};
use crate::ui_inv::{self, ContainerKind};

fn draw_item_slot(
    ui: &mut egui::Ui,
    atlas: &TextureAtlas,
    stack: crate::item::ItemStack,
    selected: bool,
    size: f32,
) -> egui::Response {
    draw_item_slot_ex(ui, atlas, stack, selected, size, true)
}

fn draw_item_slot_ex(
    ui: &mut egui::Ui,
    atlas: &TextureAtlas,
    stack: crate::item::ItemStack,
    selected: bool,
    size: f32,
    draw_slot_bg: bool,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::CLICK);
    let painter = ui.painter();

    if draw_slot_bg {
        if let Some(slot) = &atlas.slot_gui {
            let handle = atlas.egui_image(ui.ctx(), "mc_slot", slot);
            painter.image(
                handle.id(),
                rect,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );
        } else {
            let bg = if selected {
                egui::Color32::from_rgb(90, 90, 90)
            } else {
                egui::Color32::from_rgb(55, 55, 55)
            };
            painter.rect_filled(rect, 2.0, bg);
            painter.rect_stroke(
                rect,
                2.0,
                egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(25, 25, 25)),
                egui::StrokeKind::Outside,
            );
        }
    }

    if selected {
        if let Some(sel) = &atlas.hotbar_sel {
            let handle = atlas.egui_image(ui.ctx(), "mc_hotbar_sel", sel);
            let sel_rect = rect.expand(3.0);
            painter.image(
                handle.id(),
                sel_rect,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );
        } else if draw_slot_bg {
            painter.rect_stroke(
                rect,
                2.0,
                egui::Stroke::new(2.0_f32, egui::Color32::WHITE),
                egui::StrokeKind::Outside,
            );
        }
    }

    if !stack.is_empty() {
        let icon = egui::Rect::from_center_size(rect.center(), egui::vec2(size * 0.72, size * 0.72));
        if let Some(tile) = textures::item_tile_index(stack.id) {
            let tex_id = format!("item_tile_{tile}");
            let handle = atlas.egui_tile(ui.ctx(), &tex_id, tile);
            painter.image(
                handle.id(),
                icon,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );
        } else {
            let tint = textures::item_tint(stack.id.name());
            painter.rect_filled(icon, 1.0, tint);
        }
        if stack.count > 1 {
            painter.text(
                rect.right_bottom() - egui::vec2(3.0, 2.0),
                egui::Align2::RIGHT_BOTTOM,
                format!("{}", stack.count),
                egui::FontId::proportional(13.0),
                egui::Color32::WHITE,
            );
        }
        resp.on_hover_text(stack.id.name())
    } else {
        resp
    }
}

/// Dessine un panneau semi-transparent plein écran (derrière les fenêtres de menu en jeu).
fn draw_dim_overlay(ctx: &egui::Context) {
    egui::Area::new(egui::Id::new("dim_overlay"))
        .fixed_pos(egui::pos2(0.0, 0.0))
        .show(ctx, |ui| {
            let r = ctx.screen_rect();
            ui.painter()
                .rect_filled(r, 0.0, egui::Color32::from_black_alpha(120));
        });
}

#[derive(Parser, Debug)]
#[command(name = "mc-rust", about = "MC-Rust — Minecraft-like en Rust")]
struct Args {
    #[arg(long)]
    connect: Option<String>,
    #[arg(long, default_value = "monde")]
    world: String,
    #[arg(long, default_value_t = 42021)]
    seed: u32,
}

pub struct App {
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    world: World,
    player: Player,
    skin: SkinManager,
    entities: EntityWorld,
    mobs: MobWorld,
    weather: Weather,
    audio: Option<Audio>,
    registry: Registry,
    input: InputState,
    last_frame: Instant,
    cursor_locked: bool,
    inventory_open: bool,
    container: ContainerKind,
    open_chest: Option<(i32, i32, i32)>,
    skin_status: String,
    fps: f32,
    frame_times: Vec<f32>,
    world_name: String,
    save_status: String,
    net: Option<NetClient>,
    remotes: HashMap<u32, RemotePlayer>,
    mining_held: bool,
    use_held: bool,
    furnace_progress: f32,
    furnace_speed: f32,
    spawner_timer: f32,
    /// Limite le scan des hoppers à ~2.5 fois/s au lieu de chaque frame.
    hopper_timer: f32,
    net_sync_timer: f32,
    creative_search: String,
    chunk_gen_rx:
        Option<crossbeam_channel::Receiver<(ChunkPos, crate::chunk::Chunk, Vec<(u8, [f32; 3])>)>>,
    chunk_gen_tx:
        Option<crossbeam_channel::Sender<(ChunkPos, crate::chunk::Chunk, Vec<(u8, [f32; 3])>)>>,
    last_async_request: Instant,
    keybinds: KeyBinds,
    remapping: Option<Action>,
    atlas: TextureAtlas,
    /// Écran actif (menu principal, mondes, multi, settings, pause, aide commandes, jeu).
    screen: Screen,
    /// Écran vers lequel revenir en quittant les Settings (Main ou Pause).
    settings_back: Screen,
    chat: Chat,
    difficulty: Difficulty,
    spawn_point: Vec3,
    /// Vrai dès qu'une partie a été chargée / créée / rejointe (pour l'affichage du HUD).
    in_game: bool,
    should_quit: bool,
    /// Cooldown téléportation portail (évite le spam).
    portal_cooldown: f32,
    xp: XpWorld,
    fluid_timer: f32,
}

struct InputState {
    forward: bool,
    backward: bool,
    left: bool,
    right: bool,
    sprint: bool,
    jump: bool,
    sneak: bool,
}

impl Default for InputState {
    fn default() -> Self {
        Self {
            forward: false,
            backward: false,
            left: false,
            right: false,
            sprint: false,
            jump: false,
            sneak: false,
        }
    }
}

impl App {
    pub fn new() -> Self {
        let args = Args::parse();
        let data_dir = save::ensure_data_dir();
        let registry = Registry::load_with_mods(&data_dir);

        // Pas de chargement automatique : on démarre sur le menu principal avec un
        // monde/joueur de secours (jamais rendu tel quel, juste un décor de fond).
        let world = World::new(0, "_menu");
        let player = Player::new(Vec3::new(0.0, 80.0, 0.0));

        let (tx, rx) = crossbeam_channel::unbounded();
        let atlas = TextureAtlas::load();

        let mut app = Self {
            window: None,
            renderer: None,
            world,
            player,
            skin: SkinManager::new(),
            entities: EntityWorld::default(),
            mobs: MobWorld::default(),
            weather: Weather::default(),
            audio: Audio::try_new(),
            registry,
            input: InputState::default(),
            last_frame: Instant::now(),
            cursor_locked: false,
            inventory_open: false,
            container: ContainerKind::Player,
            open_chest: None,
            skin_status: String::new(),
            fps: 0.0,
            frame_times: Vec::with_capacity(60),
            world_name: String::new(),
            save_status: format!("Textures: {}", atlas.source),
            net: None,
            remotes: HashMap::new(),
            mining_held: false,
            use_held: false,
            furnace_progress: 0.0,
            furnace_speed: 1.0,
            spawner_timer: 0.0,
            hopper_timer: 0.0,
            net_sync_timer: 0.0,
            creative_search: String::new(),
            chunk_gen_rx: Some(rx),
            chunk_gen_tx: Some(tx),
            last_async_request: Instant::now(),
            keybinds: KeyBinds::load(),
            remapping: None,
            atlas,
            screen: Screen::Main,
            settings_back: Screen::Main,
            chat: Chat::default(),
            difficulty: Difficulty::default(),
            spawn_point: Vec3::new(8.0, 55.0, 8.0),
            in_game: false,
            should_quit: false,
            portal_cooldown: 0.0,
            xp: XpWorld::default(),
            fluid_timer: 0.0,
        };

        // Compat CLI : --connect saute directement en jeu (multi). --world / --seed
        // restent parsés pour compatibilité mais le menu principal est la voie normale.
        let _ = &args.world;
        let _ = args.seed;
        if let Some(addr) = args.connect.clone() {
            if app.connect_to(&addr) {
                app.screen = Screen::InGame;
            }
        }

        app
    }

    fn lock_cursor(&mut self, locked: bool) {
        if let Some(window) = &self.window {
            self.cursor_locked = locked;
            if locked {
                let _ = window.set_cursor_grab(CursorGrabMode::Locked);
                window.set_cursor_visible(false);
            } else {
                let _ = window.set_cursor_grab(CursorGrabMode::None);
                window.set_cursor_visible(true);
            }
        }
    }

    fn rebuild_dirty_meshes(&mut self) {
        let Some(renderer) = &self.renderer else { return };
        // Cap par frame ; plus proches d'abord pour un streaming fluide
        const MAX_MESHES_PER_FRAME: usize = 6;
        let center = ChunkPos::from_world(
            self.player.camera.position.x as i32,
            self.player.camera.position.z as i32,
        );
        let mut dirty = self.world.dirty_chunks();
        dirty.sort_by_key(|p| {
            let dx = p.x - center.x;
            let dz = p.z - center.z;
            dx * dx + dz * dz
        });
        for pos in dirty.into_iter().take(MAX_MESHES_PER_FRAME) {
            if let Some(mesh) = self.world.rebuild_mesh(pos, &renderer.device) {
                self.world.meshes.insert(pos, mesh);
            } else {
                self.world.meshes.remove(&pos);
            }
        }
    }

    fn initial_mesh_build(&mut self) {
        let Some(renderer) = &self.renderer else { return };
        let positions: Vec<_> = self.world.chunks.keys().copied().collect();
        for pos in positions {
            if let Some(mesh) = self.world.rebuild_mesh(pos, &renderer.device) {
                self.world.meshes.insert(pos, mesh);
            }
        }
    }

    fn save_game(&mut self) {
        let meta = WorldMeta {
            name: self.world_name.clone(),
            seed: self.world.seed,
            spawn: self.player.camera.position.to_array(),
            player_pos: self.player.camera.position.to_array(),
            player_yaw: self.player.camera.yaw,
            player_pitch: self.player.camera.pitch,
            health: self.player.health,
            hunger: self.player.hunger,
            inventory: self.player.inventory.clone(),
            flying: self.player.flying,
        };
        match save::save_world(&self.world, &meta) {
            Ok(()) => self.save_status = format!("Monde sauvegardé: {}", self.world_name),
            Err(e) => self.save_status = format!("Erreur save: {e}"),
        }
    }

    /// Charge (ou crée) un monde et y place le joueur. Ne change pas `self.screen` :
    /// c'est à l'appelant de passer en `Screen::InGame`.
    fn enter_world(&mut self, name: String, seed: u32, create: bool, gamemode: GameMode) {
        let (world, mut player) = if !create {
            match save::load_world(&name) {
                Ok((w, meta)) => {
                    let mut p = Player::new(Vec3::from_array(meta.player_pos));
                    p.camera.yaw = meta.player_yaw;
                    p.camera.pitch = meta.player_pitch;
                    p.health = meta.health;
                    p.hunger = meta.hunger;
                    p.inventory = meta.inventory;
                    p.flying = meta.flying;
                    (w, p)
                }
                Err(_) => {
                    let mut w = World::new(seed, name.clone());
                    // Spawn only — le reste charge progressivement en jeu
                    w.ensure_spawn_area(IVec3::new(8, 55, 8));
                    (w, Player::new(Vec3::new(8.0, 55.0, 8.0)))
                }
            }
        } else {
            let mut w = World::new(seed, name.clone());
            // 5×5 chunks sync ; distance de rendu remplie en async ensuite
            w.ensure_spawn_area(IVec3::new(8, 55, 8));
            (w, Player::new(Vec3::new(8.0, 55.0, 8.0)))
        };
        player.set_gamemode(gamemode);

        self.world = world;
        self.player = player;
        self.world_name = name;
        self.spawn_point = self.player.camera.position;
        self.difficulty = Difficulty::default();
        self.container = ContainerKind::Player;
        self.open_chest = None;
        self.inventory_open = false;
        self.entities = EntityWorld::default();
        self.mobs = MobWorld::default();
        self.weather = Weather::default();
        self.furnace_progress = 0.0;
        self.chat = Chat::default();
        self.chat
            .push_system("Bienvenue! T chat, / commandes, F1 menu commandes");
        self.in_game = true;
        self.lock_cursor(true);
        self.initial_mesh_build();
        self.save_status = "Monde chargé — chunks autour en cours…".into();
        // Déclenche tout de suite le remplissage async de la distance de rendu
        self.last_async_request = Instant::now()
            .checked_sub(std::time::Duration::from_secs(1))
            .unwrap_or_else(Instant::now);
    }

    /// Tente une connexion multijoueur. Retourne `true` si connectée (et prête à jouer).
    fn connect_to(&mut self, addr: &str) -> bool {
        match NetClient::connect(addr) {
            Ok(mut client) => {
                let mut world = World::new(0, "multi");
                let mut spawn = Vec3::new(8.0, 60.0, 8.0);
                for _ in 0..50 {
                    let msgs = client.poll();
                    for msg in msgs {
                        if let ServerMessage::Welcome { seed, spawn: sp, .. } = msg {
                            world = World::new(seed, "multi");
                            spawn = Vec3::from_array(sp);
                        }
                    }
                    if client.player_id.is_some() {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
                client.send(ClientMessage::Join {
                    username: self.skin.config.username.clone(),
                    skin_hash: [0u8; 32],
                });

                self.world = world;
                self.player = Player::new(spawn);
                self.spawn_point = spawn;
                self.world_name = "multi".into();
                self.difficulty = Difficulty::default();
                self.net = Some(client);
                self.remotes.clear();
                self.container = ContainerKind::Player;
                self.open_chest = None;
                self.inventory_open = false;
                self.entities = EntityWorld::default();
                self.mobs = MobWorld::default();
                self.weather = Weather::default();
                self.chat = Chat::default();
                self.chat.push_system("Connecté au serveur.");
                self.in_game = true;
                self.lock_cursor(true);
                self.initial_mesh_build();
                true
            }
            Err(e) => {
                self.save_status = format!("Connexion multi échouée: {e}");
                false
            }
        }
    }

    /// Retour au menu principal depuis une partie en cours.
    fn quit_to_menu(&mut self) {
        if self.in_game {
            self.save_game();
        }
        self.net = None;
        self.remotes.clear();
        self.inventory_open = false;
        self.mining_held = false;
        self.chat = Chat::default();
        self.difficulty = Difficulty::default();
        self.world = World::new(0, "_menu");
        self.player = Player::new(Vec3::new(0.0, 80.0, 0.0));
        self.entities = EntityWorld::default();
        self.mobs = MobWorld::default();
        self.in_game = false;
        self.lock_cursor(false);
    }

    fn poll_net(&mut self) {
        let Some(net) = &mut self.net else { return };
        let mut chat_lines: Vec<(String, String)> = Vec::new();
        for msg in net.poll() {
            match msg {
                ServerMessage::BlockUpdate { x, y, z, block } => {
                    self.world.set_block(x, y, z, BlockId::from_u16(block));
                    self.world.mark_neighbors_dirty(x, y, z);
                }
                ServerMessage::ChunkData { cx, cz, blocks } => {
                    let pos = ChunkPos { x: cx, z: cz };
                    let mut chunk = crate::chunk::Chunk::new(pos);
                    for (i, b) in blocks.into_iter().enumerate() {
                        if i < chunk.blocks.len() {
                            chunk.blocks[i] = BlockId::from_u16(b);
                        }
                    }
                    chunk.dirty = true;
                    self.world.chunks.insert(pos, chunk);
                }
                ServerMessage::PlayerSpawn { id, username, pos } => {
                    self.remotes.insert(
                        id,
                        RemotePlayer {
                            id,
                            username,
                            position: Vec3::from_array(pos),
                            yaw: -90.0,
                            pitch: 0.0,
                            skin_png: None,
                            health: 20.0,
                            hunger: 20.0,
                        },
                    );
                }
                ServerMessage::PlayerMove {
                    id,
                    pos,
                    yaw,
                    pitch,
                } => {
                    if let Some(p) = self.remotes.get_mut(&id) {
                        p.position = Vec3::from_array(pos);
                        p.yaw = yaw;
                        p.pitch = pitch;
                    }
                }
                ServerMessage::PlayerDespawn { id } => {
                    self.remotes.remove(&id);
                }
                ServerMessage::SkinOf { id, png } => {
                    if let Some(p) = self.remotes.get_mut(&id) {
                        p.skin_png = Some(png);
                    }
                }
                ServerMessage::Chat { from, text } => {
                    chat_lines.push((from, text));
                }
                ServerMessage::PlayerStats { id, health, hunger } => {
                    if let Some(p) = self.remotes.get_mut(&id) {
                        p.health = health;
                        p.hunger = hunger;
                    }
                }
                ServerMessage::MobSync { mobs } => {
                    // Joueur #1 = autorité mobs ; les autres appliquent le snapshot
                    let i_am_authority = self
                        .net
                        .as_ref()
                        .and_then(|n| n.player_id)
                        .map(|id| id <= 1)
                        .unwrap_or(true);
                    if !i_am_authority && !mobs.is_empty() {
                        self.mobs.mobs.clear();
                        for (kind, pos, yaw) in mobs {
                            if let Some(k) = crate::mobs::MobKind::from_u8(kind) {
                                self.mobs.mobs.push(crate::mobs::Mob::new(
                                    k,
                                    Vec3::from_array(pos),
                                    yaw,
                                ));
                            }
                        }
                    }
                }
                ServerMessage::FurnaceSync { .. } => {
                    // Pas d'état de fourneau distant détaillé pour l'instant :
                    // seule la progression de l'hôte transite (extensible plus tard).
                }
                ServerMessage::DimensionChange { id, dimension: _, pos } => {
                    if let Some(p) = self.remotes.get_mut(&id) {
                        p.position = Vec3::from_array(pos);
                    }
                }
                _ => {}
            }
        }
        for (from, text) in chat_lines {
            self.chat.push(from, text);
        }
    }

    fn update(&mut self, dt: f32) {
        self.poll_net();

        // Async chunk ingest (limité / frame pour éviter un spike)
        if let Some(rx) = &self.chunk_gen_rx {
            let mut ingested = 0usize;
            while ingested < 8 {
                match rx.try_recv() {
                    Ok((pos, chunk, spawns)) => {
                        self.world.ingest_generated(pos, chunk, spawns);
                        ingested += 1;
                    }
                    Err(_) => break,
                }
            }
        }

        let center = ChunkPos::from_world(
            self.player.camera.position.x as i32,
            self.player.camera.position.z as i32,
        );
        // Sync near chunks, async for ring
        self.world.update_around(self.player.camera.position.as_ivec3());
        if self.last_async_request.elapsed().as_millis() > 500 {
            if let Some(tx) = &self.chunk_gen_tx {
                self.world.request_chunks_async(center, tx);
            }
            self.last_async_request = Instant::now();
        }

        // Suggestions de spawn issues de la génération (forteresse, monument…)
        if !self.world.pending_spawns.is_empty() {
            let batch: Vec<_> = self
                .world
                .pending_spawns
                .drain(..self.world.pending_spawns.len().min(8))
                .collect();
            for (kind, pos) in batch {
                if let Some(k) = crate::mobs::MobKind::from_u8(kind) {
                    // Évite les doublons trop denses
                    let p = Vec3::from_array(pos);
                    let crowded = self
                        .mobs
                        .mobs
                        .iter()
                        .filter(|m| m.kind == k && m.position.distance(p) < 8.0)
                        .count()
                        >= 3;
                    if !crowded {
                        self.mobs.mobs.push(crate::mobs::Mob::new(k, p, 0.0));
                    }
                }
            }
        }

        let sprint = if self.input.sprint && !self.input.sneak {
            self.player.sprint_multiplier
        } else {
            1.0
        };
        self.player.set_sneaking(self.input.sneak && !self.player.flying);

        let mut wish = Vec3::ZERO;
        if self.input.forward {
            wish += self.player.camera.forward();
        }
        if self.input.backward {
            wish -= self.player.camera.forward();
        }
        if self.input.left {
            wish -= self.player.camera.right();
        }
        if self.input.right {
            wish += self.player.camera.right();
        }
        wish.y = 0.0;
        if wish.length_squared() > 0.0 {
            wish = wish.normalize() * sprint * self.player.effects.speed_mult();
        }

        // Rails : accélération
        {
            let feet = self.player.feet_position();
            let bx = feet.x.floor() as i32;
            let by = (feet.y - 0.1).floor() as i32;
            let bz = feet.z.floor() as i32;
            if self.world.get_block(bx, by, bz) == BlockId::Rail
                || self.world.get_block(bx, by + 1, bz) == BlockId::Rail
            {
                wish *= 1.85;
            }
        }

        let world_ref = &self.world;
        // Spectator : pas de collision
        if self.player.gamemode == GameMode::Spectator {
            self.player.camera.position += wish * self.player.speed * dt;
            if self.input.jump {
                self.player.camera.position.y += self.player.speed * dt;
            }
            if self.input.sneak {
                self.player.camera.position.y -= self.player.speed * dt;
            }
        } else {
            self.player.move_horizontal(wish, dt, world_ref, |min, max| {
                aabb_intersects_blocks(world_ref, min, max)
            });

            if self.input.jump {
                if self.player.effects.has(crate::effects::EffectKind::JumpBoost) {
                    if self.player.on_ground && !self.player.sneaking {
                        self.player.velocity.y = 12.0;
                        self.player.on_ground = false;
                    }
                } else {
                    self.player.jump();
                }
            }

            self.player.apply_gravity(dt);
            // Élytres : planer en sneak dans les airs
            if !self.player.on_ground
                && self.player.inventory.armor[1].id == ItemId::Elytra
                && self.player.sneaking
            {
                let fwd = self.player.camera.forward();
                self.player.velocity.y = (self.player.velocity.y - 2.0 * dt).max(-0.4);
                self.player.velocity.x += fwd.x * 12.0 * dt;
                self.player.velocity.z += fwd.z * 12.0 * dt;
                // friction horizontale douce
                self.player.velocity.x *= 0.98;
                self.player.velocity.z *= 0.98;
            }
            let world_ref = &self.world;
            self.player.move_vertical(dt, |min, max| {
                aabb_intersects_blocks(world_ref, min, max)
            });
        }
        self.player.clamp_to_world();
        self.player.tick_hunger(dt, self.input.sprint);

        // Effets de statut
        self.player.effects.tick(dt);
        if self.player.effects.has(crate::effects::EffectKind::Regeneration) {
            self.player.health = (self.player.health + 1.5 * dt).min(self.player.max_health);
        }
        if self.player.effects.has(crate::effects::EffectKind::Poison) {
            let _ = self.player.take_damage(0.8 * dt);
        }

        self.entities.update(dt);
        let arrow_dmg = self.entities.collide_player(self.player.camera.position);
        if arrow_dmg > 0.0 && self.player.take_damage(arrow_dmg) {
            if let Some(a) = &self.audio {
                a.hurt();
            }
        }
        let inv = &mut self.player.inventory;
        self.entities
            .try_pickup(self.player.camera.position, |id, count| inv.add_item(id, count));

        self.world.advance_time(dt);
        let daylight = {
            let t = self.world.time_of_day;
            let sun = (t * std::f32::consts::TAU).sin();
            sun.max(0.0)
        };
        // Si les hostiles sont désactivés (difficulté paisible), on simule un jour permanent.
        let mob_daylight = if self.difficulty.hostiles_enabled() {
            daylight
        } else {
            1.0
        };
        let world_ref = &self.world;
        let surface = |x: f32, z: f32| -> f32 { world_ref.surface_y_fast(x, z) };
        let solid = |x: i32, y: i32, z: i32| -> bool {
            let b = world_ref.get_block(x, y, z);
            b.is_solid() && !b.is_fluid() && !b.is_slab()
        };
        let mob_result = self.mobs.update(
            dt,
            self.player.camera.position,
            self.world.seed,
            mob_daylight,
            surface,
            solid,
        );
        let mut total_dmg = mob_result.damage_to_player;
        for (center, radius) in mob_result.explosions {
            let dist = self.player.camera.position.distance(center);
            if dist < radius + 1.5 {
                total_dmg += ((radius + 1.5 - dist) / radius.max(0.1) * 12.0).max(0.0);
            }
            let r = radius.ceil() as i32;
            let cx = center.x.floor() as i32;
            let cy = center.y.floor() as i32;
            let cz = center.z.floor() as i32;
            for dy in -r..=r {
                for dz in -r..=r {
                    for dx in -r..=r {
                        let d2 = (dx * dx + dy * dy + dz * dz) as f32;
                        if d2 > radius * radius {
                            continue;
                        }
                        let bx = cx + dx;
                        let by = cy + dy;
                        let bz = cz + dz;
                        let b = self.world.get_block(bx, by, bz);
                        if b == BlockId::Air || b == BlockId::Bedrock {
                            continue;
                        }
                        self.world.set_block(bx, by, bz, BlockId::Air);
                        self.world.mark_neighbors_dirty(bx, by, bz);
                    }
                }
            }
            if let Some(a) = &self.audio {
                a.hurt();
            }
        }
        if total_dmg > 0.0 && self.player.take_damage(total_dmg) {
            if let Some(a) = &self.audio {
                a.hurt();
            }
        }
        for (origin, dir) in mob_result.arrows {
            self.entities.spawn_arrow(origin, dir, 3.0);
        }
        self.tick_crops(dt);
        self.tick_end_crystals(dt);
        self.portal_cooldown = (self.portal_cooldown - dt).max(0.0);
        if self.portal_cooldown <= 0.0 {
            let feet = self.player.feet_position();
            if dimension::standing_in_portal(&self.world, feet) {
                self.travel_dimension();
            } else if matches!(
                self.world.get_block(
                    feet.x.floor() as i32,
                    feet.y.floor() as i32,
                    feet.z.floor() as i32
                ),
                BlockId::EndPortal
            ) || matches!(
                self.world.get_block(
                    feet.x.floor() as i32,
                    feet.y.floor() as i32 + 1,
                    feet.z.floor() as i32
                ),
                BlockId::EndPortal
            ) {
                // Portail End → retour Overworld ou entrée End
                let to = if self.world.dimension == Dimension::End {
                    Dimension::Overworld
                } else {
                    Dimension::End
                };
                self.travel_to(to);
            }
        }

        for (pos, id, n) in self.entities.collide_arrows(&mut self.mobs) {
            self.xp.spawn(pos, 5.0);
            self.entities.spawn_drop(pos, id, n);
        }

        // Fluides périodiques
        self.fluid_timer += dt;
        if self.fluid_timer > 0.35 {
            self.fluid_timer = 0.0;
            let feet = self.player.feet_position();
            crate::fluids::tick_fluids(
                &mut self.world,
                feet.x.floor() as i32,
                feet.y.floor() as i32,
                feet.z.floor() as i32,
                6,
            );
        }

        // XP orbs
        {
            let pos = self.player.camera.position;
            let player = &mut self.player;
            self.xp.update(dt, pos, &mut |amt| player.add_xp(amt));
        }
        self.weather.update(
            dt,
            self.world.time_of_day,
            self.player.camera.position,
            {
                let b = terrain::biome_at(
                    self.world.seed,
                    self.player.camera.position.x as i32,
                    self.player.camera.position.z as i32,
                );
                matches!(b, terrain::Biome::Snow | terrain::Biome::Taiga)
            },
        );

        // Spawners proches
        self.spawner_timer += dt;
        if self.spawner_timer > 4.0 {
            self.spawner_timer = 0.0;
            let p = self.player.camera.position;
            let px = p.x.floor() as i32;
            let py = p.y.floor() as i32;
            let pz = p.z.floor() as i32;
            let hostile_n = self.mobs.mobs.iter().filter(|m| m.kind.is_hostile()).count();
            if hostile_n < 12 {
                'spawn: for dx in -8..=8i32 {
                    for dy in -3..=3i32 {
                        for dz in -8..=8i32 {
                            if self.world.get_block(px + dx, py + dy, pz + dz) == BlockId::Spawner
                            {
                                let kinds = [
                                    crate::mobs::MobKind::Zombie,
                                    crate::mobs::MobKind::Skeleton,
                                    crate::mobs::MobKind::Spider,
                                ];
                                let k = kinds[((px + dx + pz + dz).unsigned_abs() as usize) % 3];
                                self.mobs.mobs.push(crate::mobs::Mob::new(
                                    k,
                                    Vec3::new(
                                        (px + dx) as f32 + 0.5,
                                        (py + dy + 1) as f32,
                                        (pz + dz) as f32 + 0.5,
                                    ),
                                    0.0,
                                ));
                                break 'spawn;
                            }
                        }
                    }
                }
            }
        }

        // Pêche en cours
        if self.player.fishing_timer > 0.0 {
            self.player.fishing_timer -= dt;
            if self.player.fishing_timer <= 0.0 {
                let loot = match (self.world.seed.wrapping_add(self.mobs.mobs.len() as u32)) % 5 {
                    0 => ItemId::RawCod,
                    1 => ItemId::RawSalmon,
                    2 => ItemId::String,
                    3 => ItemId::Bone,
                    _ => ItemId::Leather,
                };
                let _ = self.player.inventory.add_item(loot, 1);
                self.save_status = format!("Pêche : {}", loot.name());
                if self.player.unlock("fishing") {
                    self.save_status = format!("Succès : Première pêche ! ({})", loot.name());
                }
            }
        }

        // Hoppers : transfert coffre→coffre (limité à ~2.5 Hz, pas chaque frame)
        self.hopper_timer += dt;
        if self.hopper_timer > 0.4 {
            self.hopper_timer = 0.0;
            let p = self.player.camera.position;
            crate::mechanics::tick_hoppers(
                &mut self.world,
                p.x.floor() as i32,
                p.y.floor() as i32,
                p.z.floor() as i32,
                4,
            );
        }

        // Furnace tick
        if !self.player.inventory.furnace_input.is_empty()
            && is_fuel(self.player.inventory.furnace_fuel.id)
            && self.player.inventory.furnace_output.is_empty()
        {
            if let Some((out, n)) = smelt_result(self.player.inventory.furnace_input.id) {
                self.furnace_progress += dt * self.furnace_speed;
                if self.furnace_progress >= 3.0 {
                    self.furnace_progress = 0.0;
                    self.player.inventory.furnace_input.count -= 1;
                    if self.player.inventory.furnace_input.count == 0 {
                        self.player.inventory.furnace_input = crate::item::ItemStack::empty();
                    }
                    self.player.inventory.furnace_fuel.count -= 1;
                    if self.player.inventory.furnace_fuel.count == 0 {
                        self.player.inventory.furnace_fuel = crate::item::ItemStack::empty();
                    }
                    self.player.inventory.furnace_output = crate::item::ItemStack::new(out, n);
                }
            }
        }

        // Continuous mining / combat
        self.player.blocking = self.use_held
            && !self.inventory_open
            && self.player.selected_item().id == ItemId::Shield;
        if self.mining_held && !self.inventory_open {
            self.player.attack_cooldown = (self.player.attack_cooldown - dt).max(0.0);
            if self.player.attack_cooldown <= 0.0 {
                let stack = self.player.selected_item();
                let mut dmg = stack.id.attack_damage();
                if stack.enchant == 1 {
                    dmg += 1.5;
                }
                if self
                    .player
                    .effects
                    .has(crate::effects::EffectKind::Strength)
                {
                    dmg *= 1.3;
                }
                if !self.player.on_ground && self.player.velocity.y < -0.1 {
                    dmg *= 1.5;
                }
                if let Some((pos, id, n)) = self.mobs.try_attack(
                    self.player.eye_position(),
                    self.player.camera.forward(),
                    dmg,
                ) {
                    self.xp.spawn(pos, 5.0);
                    self.entities.spawn_drop(pos, id, n);
                    self.player.inventory.damage_selected_tool();
                    if let Some(a) = &self.audio {
                        a.swing();
                    }
                    let _ = self.player.unlock("first_kill");
                }
                self.player.attack_cooldown = self.player.attack_cooldown_time();
            }
            if self.player.can_break_blocks() {
            if let Some(hit) = raycast(
                &self.world,
                self.player.eye_position(),
                self.player.camera.forward(),
                6.0,
            ) {
                let key = (hit.block_pos.x, hit.block_pos.y, hit.block_pos.z);
                if self.player.mining_target != Some(key) {
                    self.player.mining_target = Some(key);
                    self.player.mining_progress = 0.0;
                }
                let block = self.world.get_block(key.0, key.1, key.2);
                let mut speed = self.player.mining_speed_against(block);
                if self.player.selected_item().enchant == 2 {
                    speed *= 1.5;
                }
                self.player.mining_progress += speed * dt;
                if self.player.mining_progress >= 1.0 {
                    let creative = self.player.is_creative();
                    break_block(&mut self.world, &mut self.entities, hit, &mut self.player, creative);
                    if let Some(a) = &self.audio {
                        a.break_block();
                    }
                    if let Some(net) = &self.net {
                        net.send(ClientMessage::BreakBlock {
                            x: key.0,
                            y: key.1,
                            z: key.2,
                        });
                    }
                    self.player.mining_progress = 0.0;
                    self.player.mining_target = None;
                }
            }
            } // can_break_blocks
        } else {
            self.player.attack_cooldown =
                (self.player.attack_cooldown - dt * 0.5).max(0.0);
        }

        // Craft result preview
        self.player.inventory.craft_result = match self.container {
            ContainerKind::CraftingTable => {
                match_grid(&self.player.inventory.craft3, 3, &self.registry).unwrap_or_default()
            }
            ContainerKind::Furnace | ContainerKind::Chest => crate::item::ItemStack::empty(),
            ContainerKind::Player => {
                match_grid(&self.player.inventory.craft2, 2, &self.registry).unwrap_or_default()
            }
        };

        if let Some(net) = &self.net {
            net.send(ClientMessage::Move {
                pos: self.player.camera.position.to_array(),
                yaw: self.player.camera.yaw,
                pitch: self.player.camera.pitch,
            });
            self.net_sync_timer += dt;
            if self.net_sync_timer > 1.0 {
                self.net_sync_timer = 0.0;
                net.send(ClientMessage::Stats {
                    health: self.player.health,
                    hunger: self.player.hunger,
                });
                net.send(ClientMessage::FurnaceSync {
                    progress: self.furnace_progress,
                    input: self.player.inventory.furnace_input.id.as_u16(),
                    fuel: self.player.inventory.furnace_fuel.id.as_u16(),
                    output: self.player.inventory.furnace_output.id.as_u16(),
                });
                let i_am_authority = net.player_id.map(|id| id <= 1).unwrap_or(false);
                if i_am_authority {
                    let snap: Vec<(u8, [f32; 3], f32)> = self
                        .mobs
                        .mobs
                        .iter()
                        .take(48)
                        .map(|m| (m.kind.as_u8(), m.position.to_array(), m.yaw))
                        .collect();
                    net.send(ClientMessage::Mobs { mobs: snap });
                }
            }
        }

        self.rebuild_dirty_meshes();

        self.frame_times.push(1.0 / dt.max(0.0001));
        if self.frame_times.len() > 60 {
            self.frame_times.remove(0);
        }
        self.fps = self.frame_times.iter().sum::<f32>() / self.frame_times.len() as f32;
    }

    fn handle_place(&mut self) {
        if self.player.gamemode == GameMode::Spectator {
            return;
        }
        let eye = self.player.eye_position();
        let forward = self.player.camera.forward();
        let held = self.player.selected_item();

        // Commerce villageois
        if let Some((pay_id, pay_n, give_id, give_n)) =
            self.mobs.try_trade(eye, forward)
        {
            let creative = self.player.is_creative();
            if creative || self.player.inventory.consume_item(pay_id, pay_n) {
                let _ = self.player.inventory.add_item(give_id, give_n);
                self.save_status = format!("Échange : {} → {}", pay_id.name(), give_id.name());
            } else {
                self.save_status = format!("Il te faut {}× {}", pay_n, pay_id.name());
            }
            return;
        }

        // Arc + flèches
        if held.id == ItemId::Bow {
            let creative = self.player.is_creative();
            if creative || self.player.inventory.consume_item(ItemId::Arrow, 1) {
                self.entities.spawn_arrow(eye, forward, 6.0);
                if !creative {
                    self.player.inventory.damage_selected_tool();
                }
                if let Some(a) = &self.audio {
                    a.swing();
                }
            }
            return;
        }

        // Bouclier (blocage) — maintenu via use_held
        if held.id == ItemId::Shield {
            return;
        }

        // Canne à pêche
        if held.id == ItemId::FishingRod {
            let feet = self.player.feet_position();
            let wet = [
                self.world.get_block(
                    feet.x.floor() as i32,
                    feet.y.floor() as i32,
                    feet.z.floor() as i32,
                ),
                self.world.get_block(
                    (feet.x + self.player.camera.forward().x * 2.0).floor() as i32,
                    feet.y.floor() as i32 - 1,
                    (feet.z + self.player.camera.forward().z * 2.0).floor() as i32,
                ),
            ]
            .iter()
            .any(|b| *b == BlockId::Water);
            if wet {
                self.player.fishing_timer = 2.5 + (self.world.time_of_day * 3.0) % 2.0;
                self.save_status = "Ligne lancée…".into();
            } else {
                self.save_status = "Il faut de l'eau.".into();
            }
            return;
        }

        // Boussole / carte
        if held.id == ItemId::Compass {
            let dx = self.spawn_point.x - eye.x;
            let dz = self.spawn_point.z - eye.z;
            self.save_status = format!(
                "Spawn ≈ Δx={:.0} Δz={:.0} (dist {:.0})",
                dx,
                dz,
                (dx * dx + dz * dz).sqrt()
            );
            return;
        }
        if held.id == ItemId::Map || held.id == ItemId::Clock {
            let biome = terrain::biome_at(
                self.world.seed,
                eye.x as i32,
                eye.z as i32,
            );
            self.save_status = format!(
                "{} | {:.0},{:.0},{:.0} | jour {:.0}%",
                biome.name(),
                eye.x,
                eye.y,
                eye.z,
                self.world.time_of_day * 100.0
            );
            return;
        }

        // Potion
        if held.id == ItemId::Potion {
            self.player
                .effects
                .add(crate::effects::EffectKind::Speed, 45.0, 0);
            self.player
                .effects
                .add(crate::effects::EffectKind::Regeneration, 10.0, 0);
            if !self.player.is_creative() {
                self.player.inventory.consume_selected(1);
            }
            self.save_status = "Potion bue !".into();
            return;
        }

        // Œil de l'Ender : place dans un cadre OU indique le stronghold stub
        if held.id == ItemId::EyeOfEnder {
            if let Some(hit) = raycast(&self.world, eye, forward, 6.0) {
                let looking =
                    self.world
                        .get_block(hit.block_pos.x, hit.block_pos.y, hit.block_pos.z);
                if looking == BlockId::EndPortalFrame {
                    self.world.set_block(
                        hit.block_pos.x,
                        hit.block_pos.y,
                        hit.block_pos.z,
                        BlockId::EndPortalFrameFilled,
                    );
                    self.world.mark_neighbors_dirty(
                        hit.block_pos.x,
                        hit.block_pos.y,
                        hit.block_pos.z,
                    );
                    if !self.player.is_creative() {
                        self.player.inventory.consume_selected(1);
                    }
                    self.try_complete_end_portal(hit.block_pos.x, hit.block_pos.y, hit.block_pos.z);
                    self.save_status = "Œil placé dans le cadre".into();
                    return;
                }
            }
            // Lancer : indique la direction du stronghold le plus proche (déterministe seed+type)
            let (sx, sz) = terrain::locate_structure(self.world.seed, "stronghold");
            let target = Vec3::new(sx as f32, eye.y, sz as f32);
            let dir = (target - eye).normalize_or_zero();
            self.entities.spawn_arrow(eye, dir, 2.5);
            if !self.player.is_creative() {
                self.player.inventory.consume_selected(1);
            }
            self.save_status = "L'œil vole vers le stronghold…".into();
            return;
        }

        // Tonte / traite
        if let Some((drop_id, n)) = self.mobs.try_interact(eye, forward, held.id) {
            let creative = self.player.is_creative();
            if held.id == ItemId::Bucket && !creative {
                *self.player.inventory.selected_mut() =
                    crate::item::ItemStack::new(ItemId::MilkBucket, 1);
            } else if held.id == ItemId::Shears && !creative {
                self.player.inventory.damage_selected_tool();
            }
            self.entities.spawn_drop(
                self.player.camera.position + forward * 1.5,
                drop_id,
                n,
            );
            self.save_status = format!("Obtenu : {}", drop_id.name());
            return;
        }

        // Nourrir / reproduire / apprivoiser
        if !held.is_empty() && self.mobs.try_feed(eye, forward, held.id) {
            if !self.player.is_creative() {
                self.player.inventory.consume_selected(1);
            }
            self.save_status = "Animal nourri / apprivoisé !".into();
            return;
        }

        let hit = raycast(&self.world, eye, forward, 6.0);
        if let Some(hit) = hit {
            let looking = self
                .world
                .get_block(hit.block_pos.x, hit.block_pos.y, hit.block_pos.z);
            let place = hit.place_pos;
            let creative = self.player.is_creative();

            // Briquet : feu / portail Nether
            if held.id == ItemId::FlintAndSteel {
                if dimension::try_light_portal(
                    &mut self.world,
                    place.x,
                    place.y,
                    place.z,
                ) {
                    if !creative {
                        self.player.inventory.damage_selected_tool();
                    }
                    self.save_status = "Feu allumé.".into();
                }
                return;
            }

            // Seau vide : eau / lave
            if held.id == ItemId::Bucket {
                if looking == BlockId::Water {
                    self.world.set_block(
                        hit.block_pos.x,
                        hit.block_pos.y,
                        hit.block_pos.z,
                        BlockId::Air,
                    );
                    self.world.mark_neighbors_dirty(
                        hit.block_pos.x,
                        hit.block_pos.y,
                        hit.block_pos.z,
                    );
                    *self.player.inventory.selected_mut() =
                        crate::item::ItemStack::new(ItemId::WaterBucket, 1);
                    return;
                }
                if looking == BlockId::Lava {
                    self.world.set_block(
                        hit.block_pos.x,
                        hit.block_pos.y,
                        hit.block_pos.z,
                        BlockId::Air,
                    );
                    self.world.mark_neighbors_dirty(
                        hit.block_pos.x,
                        hit.block_pos.y,
                        hit.block_pos.z,
                    );
                    *self.player.inventory.selected_mut() =
                        crate::item::ItemStack::new(ItemId::LavaBucket, 1);
                    return;
                }
            }

            // Seau d'eau / lave : verser
            if held.id == ItemId::WaterBucket || held.id == ItemId::LavaBucket {
                let fluid = if held.id == ItemId::WaterBucket {
                    BlockId::Water
                } else {
                    BlockId::Lava
                };
                if self.world.get_block(place.x, place.y, place.z) == BlockId::Air {
                    self.world.set_block(place.x, place.y, place.z, fluid);
                    self.world.mark_neighbors_dirty(place.x, place.y, place.z);
                    if !creative {
                        *self.player.inventory.selected_mut() =
                            crate::item::ItemStack::new(ItemId::Bucket, 1);
                    }
                }
                return;
            }

            // Farine d'os : 2–4 stades d'un coup (wiki-like)
            if held.id == ItemId::BoneMeal {
                if looking.is_crop() {
                    let mut cur = looking;
                    let stages = 2 + (hit.block_pos.x.unsigned_abs() % 3);
                    for _ in 0..stages {
                        if let Some(next) = cur.next_crop_stage() {
                            cur = next;
                        } else {
                            break;
                        }
                    }
                    if cur != looking {
                        self.world.set_block(
                            hit.block_pos.x,
                            hit.block_pos.y,
                            hit.block_pos.z,
                            cur,
                        );
                        self.world.mark_neighbors_dirty(
                            hit.block_pos.x,
                            hit.block_pos.y,
                            hit.block_pos.z,
                        );
                        if !creative {
                            self.player.inventory.consume_selected(1);
                        }
                    }
                    return;
                }
                // Accélère canne / cactus
                if looking == BlockId::SugarCane || looking == BlockId::Cactus {
                    let x = hit.block_pos.x;
                    let y = hit.block_pos.y;
                    let z = hit.block_pos.z;
                    if self.world.get_block(x, y + 1, z) == BlockId::Air {
                        self.world.set_block(x, y + 1, z, looking);
                        self.world.mark_neighbors_dirty(x, y + 1, z);
                        if !creative {
                            self.player.inventory.consume_selected(1);
                        }
                    }
                    return;
                }
            }

            // Teinture sur laine : recolore le bloc
            let dye_wool = match held.id {
                ItemId::RedDye => Some(BlockId::RedWool),
                ItemId::BlueDye => Some(BlockId::BlueWool),
                ItemId::YellowDye => Some(BlockId::YellowWool),
                ItemId::GreenDye => Some(BlockId::GreenWool),
                ItemId::BlackDye => Some(BlockId::BlackWool),
                ItemId::WhiteDye => Some(BlockId::Wool),
                _ => None,
            };
            if let Some(new_wool) = dye_wool {
                if matches!(
                    looking,
                    BlockId::Wool
                        | BlockId::RedWool
                        | BlockId::BlueWool
                        | BlockId::YellowWool
                        | BlockId::GreenWool
                        | BlockId::BlackWool
                ) && looking != new_wool
                {
                    self.world.set_block(
                        hit.block_pos.x,
                        hit.block_pos.y,
                        hit.block_pos.z,
                        new_wool,
                    );
                    self.world.mark_neighbors_dirty(
                        hit.block_pos.x,
                        hit.block_pos.y,
                        hit.block_pos.z,
                    );
                    if !creative {
                        self.player.inventory.consume_selected(1);
                    }
                    if let Some(a) = &self.audio {
                        a.place_block();
                    }
                    self.save_status = "Laine teintée !".into();
                    return;
                }
            }

            // Levier : toggle
            if matches!(looking, BlockId::Lever | BlockId::LeverOn) {
                let next = if looking == BlockId::Lever {
                    BlockId::LeverOn
                } else {
                    BlockId::Lever
                };
                self.world.set_block(
                    hit.block_pos.x,
                    hit.block_pos.y,
                    hit.block_pos.z,
                    next,
                );
                self.world.mark_neighbors_dirty(
                    hit.block_pos.x,
                    hit.block_pos.y,
                    hit.block_pos.z,
                );
                // Ouvre/ferme portes adjacentes + pistons
                for (dx, dy, dz) in [(1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1), (0, 1, 0), (0, -1, 0)] {
                    let bx = hit.block_pos.x + dx;
                    let by = hit.block_pos.y + dy;
                    let bz = hit.block_pos.z + dz;
                    let b = self.world.get_block(bx, by, bz);
                    if next == BlockId::LeverOn {
                        if b == BlockId::Door {
                            self.world.set_block(bx, by, bz, BlockId::DoorOpen);
                            self.world.mark_neighbors_dirty(bx, by, bz);
                        } else if b == BlockId::DoorOpen {
                            self.world.set_block(bx, by, bz, BlockId::Door);
                            self.world.mark_neighbors_dirty(bx, by, bz);
                        }
                    }
                }
                crate::mechanics::toggle_pistons(
                    &mut self.world,
                    hit.block_pos.x,
                    hit.block_pos.y,
                    hit.block_pos.z,
                    next == BlockId::LeverOn,
                );
                return;
            }

            // Houe : labourer terre / herbe
            if held.id.is_hoe()
                && matches!(looking, BlockId::Dirt | BlockId::Grass)
            {
                self.world.set_block(
                    hit.block_pos.x,
                    hit.block_pos.y,
                    hit.block_pos.z,
                    BlockId::Farmland,
                );
                self.world.mark_neighbors_dirty(
                    hit.block_pos.x,
                    hit.block_pos.y,
                    hit.block_pos.z,
                );
                if !creative {
                    self.player.inventory.damage_selected_tool();
                }
                if let Some(a) = &self.audio {
                    a.place_block();
                }
                return;
            }

            // Graines / carotte / patate / citrouille / pastèque sur farmland
            let plant = match held.id {
                ItemId::Seeds => Some(BlockId::WheatCrop0),
                ItemId::Carrot => Some(BlockId::CarrotCrop0),
                ItemId::Potato => Some(BlockId::PotatoCrop0),
                ItemId::PumpkinSeeds => Some(BlockId::PumpkinStem0),
                ItemId::MelonSeeds => Some(BlockId::MelonStem0),
                _ => None,
            };
            if let Some(crop) = plant {
                if looking == BlockId::Farmland {
                    let px = hit.block_pos.x;
                    let py = hit.block_pos.y + 1;
                    let pz = hit.block_pos.z;
                    if self.world.get_block(px, py, pz) == BlockId::Air {
                        self.world.set_block(px, py, pz, crop);
                        self.world.mark_neighbors_dirty(px, py, pz);
                        if !creative {
                            self.player.inventory.consume_selected(1);
                        }
                        if let Some(a) = &self.audio {
                            a.place_block();
                        }
                    }
                    return;
                }
            }

            // Canne à sucre : sable/herbe/terre près de l'eau
            if held.id == ItemId::SugarCane {
                if matches!(looking, BlockId::Sand | BlockId::Grass | BlockId::Dirt) {
                    let px = hit.block_pos.x;
                    let py = hit.block_pos.y + 1;
                    let pz = hit.block_pos.z;
                    let near_water = [
                        (1, 0),
                        (-1, 0),
                        (0, 1),
                        (0, -1),
                    ]
                    .iter()
                    .any(|(dx, dz)| {
                        self.world.get_block(hit.block_pos.x + dx, hit.block_pos.y, hit.block_pos.z + dz)
                            == BlockId::Water
                    });
                    if near_water && self.world.get_block(px, py, pz) == BlockId::Air {
                        self.world.set_block(px, py, pz, BlockId::SugarCane);
                        self.world.mark_neighbors_dirty(px, py, pz);
                        if !creative {
                            self.player.inventory.consume_selected(1);
                        }
                        return;
                    }
                }
                // Empiler sur canne existante
                if looking == BlockId::SugarCane {
                    let px = hit.block_pos.x;
                    let py = hit.block_pos.y + 1;
                    let pz = hit.block_pos.z;
                    if self.world.get_block(px, py, pz) == BlockId::Air {
                        self.world.set_block(px, py, pz, BlockId::SugarCane);
                        self.world.mark_neighbors_dirty(px, py, pz);
                        if !creative {
                            self.player.inventory.consume_selected(1);
                        }
                        return;
                    }
                }
            }

            // Perle de l'Ender : téléportation
            if held.id == ItemId::EnderPearl {
                let dest = eye + forward * 48.0;
                self.player.camera.position = dest;
                self.player.velocity = Vec3::ZERO;
                if !creative {
                    self.player.inventory.consume_selected(1);
                    let _ = self.player.take_damage(2.5);
                }
                self.save_status = "Téléporté !".into();
                return;
            }

            // TNT : placer puis allumer avec briquet sur le TNT = explosion
            if looking == BlockId::TNT && held.id == ItemId::FlintAndSteel {
                let cx = hit.block_pos.x;
                let cy = hit.block_pos.y;
                let cz = hit.block_pos.z;
                self.world.set_block(cx, cy, cz, BlockId::Air);
                self.world.mark_neighbors_dirty(cx, cy, cz);
                let center = Vec3::new(cx as f32 + 0.5, cy as f32 + 0.5, cz as f32 + 0.5);
                let radius = 4.0f32;
                let dist = self.player.camera.position.distance(center);
                if dist < radius + 1.5 {
                    let _ = self.player.take_damage(
                        ((radius + 1.5 - dist) / radius * 14.0).max(0.0),
                    );
                }
                let r = radius.ceil() as i32;
                for dy in -r..=r {
                    for dz in -r..=r {
                        for dx in -r..=r {
                            if (dx * dx + dy * dy + dz * dz) as f32 > radius * radius {
                                continue;
                            }
                            let bx = cx + dx;
                            let by = cy + dy;
                            let bz = cz + dz;
                            let b = self.world.get_block(bx, by, bz);
                            if b != BlockId::Air && b != BlockId::Bedrock {
                                self.world.set_block(bx, by, bz, BlockId::Air);
                                self.world.mark_neighbors_dirty(bx, by, bz);
                            }
                        }
                    }
                }
                if !creative {
                    self.player.inventory.damage_selected_tool();
                }
                self.save_status = "BOOM !".into();
                return;
            }

            // Bateau : clic sur eau → accélération sur l'eau
            if held.id == ItemId::Boat {
                if looking == BlockId::Water
                    || self.world.get_block(place.x, place.y, place.z) == BlockId::Water
                {
                    let fwd = self.player.camera.forward();
                    self.player.velocity.x += fwd.x * 8.0;
                    self.player.velocity.z += fwd.z * 8.0;
                    self.player.velocity.y = 0.8;
                    self.save_status = "Bateau : tu glisses sur l'eau !".into();
                    if !creative {
                        self.player.inventory.consume_selected(1);
                    }
                    return;
                }
            }

            // Équiper armure directement (clic droit)
            if let Some(slot) = held.id.armor_slot() {
                let tmp = self.player.inventory.armor[slot];
                self.player.inventory.armor[slot] = held;
                *self.player.inventory.selected_mut() = tmp;
                return;
            }

            if looking == BlockId::CraftingTable {
                self.inventory_open = true;
                self.container = ContainerKind::CraftingTable;
                self.open_chest = None;
                self.lock_cursor(false);
                return;
            }
            if looking == BlockId::Furnace
                || looking == BlockId::BlastFurnace
                || looking == BlockId::Smoker
            {
                self.inventory_open = true;
                self.container = ContainerKind::Furnace;
                self.open_chest = None;
                self.furnace_speed = match looking {
                    BlockId::BlastFurnace | BlockId::Smoker => 2.0,
                    _ => 1.0,
                };
                self.lock_cursor(false);
                return;
            }
            if looking == BlockId::Chest {
                let key = (hit.block_pos.x, hit.block_pos.y, hit.block_pos.z);
                let dim = self.world.dimension;
                {
                    let slots = self.world.chest_slots(key.0, key.1, key.2);
                    if slots.iter().all(|s| s.is_empty()) {
                        let mut fills = vec![
                            (0usize, ItemId::IronIngot, 4u8),
                            (1, ItemId::Bread, 6),
                            (2, ItemId::Coal, 8),
                            (3, ItemId::String, 5),
                            (4, ItemId::Arrow, 12),
                            (5, ItemId::Apple, 3),
                            (6, ItemId::IronPickaxe, 1),
                            (7, ItemId::Redstone, 8),
                        ];
                        if dim == Dimension::End {
                            fills.push((8, ItemId::Elytra, 1));
                            fills.push((9, ItemId::Diamond, 3));
                        } else if dim == Dimension::Nether {
                            fills.push((8, ItemId::GoldIngot, 6));
                            fills.push((9, ItemId::NetheriteScrap, 1));
                        }
                        for (i, id, n) in fills {
                            if i < slots.len() {
                                slots[i] = crate::item::ItemStack::new(id, n);
                            }
                        }
                    }
                }
                self.inventory_open = true;
                self.container = ContainerKind::Chest;
                self.open_chest = Some(key);
                self.lock_cursor(false);
                return;
            }
            if looking == BlockId::EnchantingTable {
                let id = self.player.inventory.selected_stack().id;
                if id == ItemId::Air || !id.is_tool() {
                    self.save_status = "Tiens un outil + 3 niveaux XP".into();
                    return;
                }
                if !self.player.spend_levels(3) {
                    self.save_status = "Il te faut 3 niveaux d'XP".into();
                    return;
                }
                let enc = if id.is_sword() {
                    1
                } else if id.is_pickaxe() || id.is_axe() || id.is_shovel() {
                    2
                } else if id.is_armor() {
                    3
                } else {
                    4
                };
                self.player.inventory.selected_mut().enchant = enc;
                self.save_status = format!(
                    "Enchanté ({}) !",
                    match enc {
                        1 => "Sharpness",
                        2 => "Efficiency",
                        3 => "Protection",
                        _ => "Unbreaking",
                    }
                );
                let _ = self.player.unlock("enchant");
                return;
            }
            if looking == BlockId::Anvil {
                let id = self.player.inventory.selected_stack().id;
                if id == ItemId::Air || !id.is_tool() {
                    self.save_status = "Tiens un outil endommagé".into();
                    return;
                }
                if !self.player.spend_levels(2) {
                    self.save_status = "Il te faut 2 niveaux d'XP".into();
                    return;
                }
                let max = id.max_durability();
                self.player.inventory.selected_mut().durability = max;
                self.save_status = "Outil réparé !".into();
                return;
            }
            if looking == BlockId::BrewingStand {
                if held.id == ItemId::SpiderEye
                    || held.id == ItemId::BlazeRod
                    || held.id == ItemId::SugarCane
                {
                    if !self.player.is_creative() {
                        self.player.inventory.consume_selected(1);
                    }
                    let _ = self.player.inventory.add_item(ItemId::Potion, 1);
                    self.save_status = "Potion brassée !".into();
                } else {
                    self.save_status = "Ingrédient : spider eye / blaze / canne".into();
                }
                return;
            }
            if looking == BlockId::Door {
                self.world.set_block(
                    hit.block_pos.x,
                    hit.block_pos.y,
                    hit.block_pos.z,
                    BlockId::DoorOpen,
                );
                // top half if present
                if self.world.get_block(hit.block_pos.x, hit.block_pos.y + 1, hit.block_pos.z)
                    == BlockId::Door
                {
                    self.world.set_block(
                        hit.block_pos.x,
                        hit.block_pos.y + 1,
                        hit.block_pos.z,
                        BlockId::DoorOpen,
                    );
                }
                return;
            }
            if looking == BlockId::DoorOpen {
                self.world.set_block(
                    hit.block_pos.x,
                    hit.block_pos.y,
                    hit.block_pos.z,
                    BlockId::Door,
                );
                if self.world.get_block(hit.block_pos.x, hit.block_pos.y + 1, hit.block_pos.z)
                    == BlockId::DoorOpen
                {
                    self.world.set_block(
                        hit.block_pos.x,
                        hit.block_pos.y + 1,
                        hit.block_pos.z,
                        BlockId::Door,
                    );
                }
                return;
            }
            if looking == BlockId::Bed {
                // Dormir : saute à l'aube
                if self.world.time_of_day > 0.55 && self.world.time_of_day < 0.95 {
                    self.world.time_of_day = 0.22;
                    self.save_status = "Tu as dormi jusqu'à l'aube.".into();
                } else {
                    self.save_status = "Tu ne peux dormir que la nuit.".into();
                }
                return;
            }
            if let Some(block) = self.player.selected_block() {
                if !self.player.can_break_blocks() {
                    self.save_status = "Mode aventure : construction interdite".into();
                    return;
                }
                let creative = self.player.is_creative();
                if block == BlockId::Door {
                    let p = hit.place_pos;
                    if self.world.get_block(p.x, p.y, p.z) == BlockId::Air
                        && self.world.get_block(p.x, p.y + 1, p.z) == BlockId::Air
                    {
                        self.world.set_block(p.x, p.y, p.z, BlockId::Door);
                        self.world.set_block(p.x, p.y + 1, p.z, BlockId::Door);
                        self.world.mark_neighbors_dirty(p.x, p.y, p.z);
                        if !creative {
                            self.player.inventory.consume_selected(1);
                        }
                    }
                } else {
                    place_block(&mut self.world, hit, block);
                    if matches!(block, BlockId::Piston | BlockId::StickyPiston) {
                        let facing = crate::mechanics::facing_from_forward(forward);
                        self.world.piston_facing.insert(
                            (hit.place_pos.x, hit.place_pos.y, hit.place_pos.z),
                            facing,
                        );
                    }
                    if !creative {
                        self.player.inventory.consume_selected(1);
                    }
                    if let Some(a) = &self.audio {
                        a.place_block();
                    }
                    if block == BlockId::SoulSand {
                        self.try_wither_ritual(hit.place_pos.x, hit.place_pos.y, hit.place_pos.z);
                    }
                }
                if let Some(net) = &self.net {
                    net.send(ClientMessage::PlaceBlock {
                        x: hit.place_pos.x,
                        y: hit.place_pos.y,
                        z: hit.place_pos.z,
                        block: block.as_u16(),
                    });
                }
            } else {
                self.player.try_eat();
            }
        }
    }

    /// Si des cristaux de l'End sont posés près du centre (0,0), ils soignent
    /// lentement le dragon de l'Ender pendant qu'il est vivant.
    fn tick_end_crystals(&mut self, dt: f32) {
        if self.world.dimension != Dimension::End {
            return;
        }
        let mut crystals = 0i32;
        for dx in -16..=16 {
            for dz in -16..=16 {
                for dy in 40..=90 {
                    if self.world.get_block(dx, dy, dz) == BlockId::EndCrystal {
                        crystals += 1;
                    }
                }
            }
        }
        if crystals == 0 {
            return;
        }
        for mob in &mut self.mobs.mobs {
            if mob.kind == crate::mobs::MobKind::EnderDragon && mob.health > 0.0 {
                let max_health = mob.kind.max_health();
                mob.health = (mob.health + crystals as f32 * 2.0 * dt).min(max_health);
            }
        }
    }

    /// Croissance des cultures près du joueur.
    fn tick_crops(&mut self, dt: f32) {
        let chance = dt * 0.12;
        let feet = self.player.feet_position();
        let cx = feet.x.floor() as i32;
        let cy = feet.y.floor() as i32;
        let cz = feet.z.floor() as i32;
        let mut rng = ((self.world.seed as u64)
            .wrapping_mul(6364136223846793005)
            .wrapping_add(self.world.time_of_day.to_bits() as u64))
            as u32;
        for dy in -2..=6 {
            for dz in -12..=12 {
                for dx in -12..=12 {
                    rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
                    if (rng % 10000) as f32 / 10000.0 > chance {
                        continue;
                    }
                    let x = cx + dx;
                    let y = cy + dy;
                    let z = cz + dz;
                    let b = self.world.get_block(x, y, z);

                    // Canne à sucre : pousse vers le haut (max 3)
                    if b == BlockId::SugarCane {
                        let mut h = 1;
                        while self.world.get_block(x, y - h, z) == BlockId::SugarCane && h < 4 {
                            h += 1;
                        }
                        if h < 3 && self.world.get_block(x, y + 1, z) == BlockId::Air {
                            self.world.set_block(x, y + 1, z, BlockId::SugarCane);
                            self.world.mark_neighbors_dirty(x, y + 1, z);
                        }
                        continue;
                    }
                    // Cactus : même logique
                    if b == BlockId::Cactus {
                        let mut h = 1;
                        while self.world.get_block(x, y - h, z) == BlockId::Cactus && h < 4 {
                            h += 1;
                        }
                        if h < 3 && self.world.get_block(x, y + 1, z) == BlockId::Air {
                            self.world.set_block(x, y + 1, z, BlockId::Cactus);
                            self.world.mark_neighbors_dirty(x, y + 1, z);
                        }
                        continue;
                    }

                    // Tiges matures → fruit adjacent
                    if b == BlockId::PumpkinStem3 || b == BlockId::MelonStem3 {
                        let fruit = if b == BlockId::PumpkinStem3 {
                            BlockId::Pumpkin
                        } else {
                            BlockId::Melon
                        };
                        let dirs = [(1, 0), (-1, 0), (0, 1), (0, -1)];
                        let (ox, oz) = dirs[(rng as usize) % 4];
                        let fx = x + ox;
                        let fz = z + oz;
                        if self.world.get_block(fx, y, fz) == BlockId::Air
                            && self.world.get_block(fx, y - 1, fz).is_solid()
                        {
                            self.world.set_block(fx, y, fz, fruit);
                            self.world.mark_neighbors_dirty(fx, y, fz);
                        }
                        continue;
                    }

                    let Some(next) = b.next_crop_stage() else {
                        continue;
                    };
                    let below = self.world.get_block(x, y - 1, z);
                    if below != BlockId::Farmland {
                        continue;
                    }
                    self.world.set_block(x, y, z, next);
                    self.world.mark_neighbors_dirty(x, y, z);
                }
            }
        }
    }

    /// Traverse un portail Nether ↔ Overworld.
    fn travel_dimension(&mut self) {
        let to = self.world.dimension.other();
        self.travel_to(to);
    }

    fn travel_to(&mut self, to: Dimension) {
        let from = self.world.dimension;
        let new_pos = match (from, to) {
            (_, Dimension::End) => Vec3::new(0.0, 64.0, 0.0),
            (Dimension::End, _) => self.spawn_point + Vec3::Y * 2.0,
            (Dimension::Overworld, Dimension::Nether) => {
                from.to_other(self.player.camera.position)
            }
            (Dimension::Nether, Dimension::Overworld) => {
                from.to_other(self.player.camera.position)
            }
            _ => self.player.camera.position,
        };
        let seed = self.world.seed;
        let name = self.world.name.clone();
        let time = self.world.time_of_day;
        let mut world = World::new(seed, name);
        world.dimension = to;
        world.time_of_day = match to {
            Dimension::Nether | Dimension::End => 0.5,
            Dimension::Overworld => time,
        };
        world.render_distance = self.world.render_distance;
        self.world = world;
        if let Some(net) = &self.net {
            net.send(ClientMessage::EnterDimension { dimension: to.as_u8() });
        }
        self.mobs = MobWorld::default();
        self.entities = EntityWorld::default();
        self.xp = XpWorld::default();
        self.player.camera.position = new_pos;
        self.player.velocity = Vec3::ZERO;
        self.portal_cooldown = 4.0;
        let feet = self.player.feet_position();
        self.world.ensure_spawn_area(glam::IVec3::new(
            feet.x.floor() as i32,
            feet.y.floor() as i32,
            feet.z.floor() as i32,
        ));
        self.initial_mesh_build();
        if to == Dimension::Nether {
            let x = new_pos.x.floor() as i32;
            let y = new_pos.y.floor() as i32;
            let z = new_pos.z.floor() as i32;
            for dx in -1..=1 {
                for dz in -1..=1 {
                    self.world
                        .set_block(x + dx, y - 1, z + dz, BlockId::Obsidian);
                }
            }
            self.world.set_block(x, y, z, BlockId::Air);
            self.world.set_block(x, y + 1, z, BlockId::Air);
            for dy in 0..=4 {
                self.world.set_block(x - 1, y + dy, z, BlockId::Obsidian);
                self.world.set_block(x + 2, y + dy, z, BlockId::Obsidian);
            }
            for dx in 0..=1 {
                self.world.set_block(x + dx, y, z, BlockId::Obsidian);
                self.world.set_block(x + dx, y + 4, z, BlockId::Obsidian);
                self.world
                    .set_block(x + dx, y + 1, z, BlockId::NetherPortal);
                self.world
                    .set_block(x + dx, y + 2, z, BlockId::NetherPortal);
                self.world
                    .set_block(x + dx, y + 3, z, BlockId::NetherPortal);
            }
        }
        if to == Dimension::End {
            let x = 0;
            let y = 55;
            let z = 0;
            for dx in -8..=8 {
                for dz in -8..=8 {
                    self.world.set_block(x + dx, y, z + dz, BlockId::EndStone);
                }
            }
            // Anneau de cadres remplis + portail central (retour)
            for i in 0..12 {
                let ang = i as f32 * std::f32::consts::TAU / 12.0;
                let fx = (ang.cos() * 2.5).round() as i32;
                let fz = (ang.sin() * 2.5).round() as i32;
                self.world
                    .set_block(fx, y + 1, fz, BlockId::EndPortalFrameFilled);
            }
            for dx in -1..=1 {
                for dz in -1..=1 {
                    if dx == 0 && dz == 0 {
                        continue;
                    }
                    self.world.set_block(dx, y + 1, dz, BlockId::EndPortal);
                }
            }
            self.world.set_block(0, y + 1, 0, BlockId::EndPortal);
            // Piliers + « cristaux » (glowstone)
            for (px, pz) in [(10, 0), (-10, 0), (0, 10), (0, -10), (7, 7), (-7, 7)] {
                for hy in 0..10 {
                    self.world
                        .set_block(px, y + 1 + hy, pz, BlockId::EndStone);
                }
                self.world
                    .set_block(px, y + 11, pz, BlockId::EndCrystal);
            }
            self.mobs.mobs.push(crate::mobs::Mob::new(
                crate::mobs::MobKind::EnderDragon,
                Vec3::new(0.0, 72.0, 0.0),
                0.0,
            ));
            self.player.camera.position = Vec3::new(0.5, 58.0, 0.5);
            self.save_status = "L'End — le dragon t'attend !".into();
            return;
        }
        self.save_status = format!("Dimension : {}", to.name());
    }

    /// Si assez de cadres ont un œil, crée un portail End au centre.
    fn try_complete_end_portal(&mut self, x: i32, y: i32, z: i32) {
        let mut filled = 0i32;
        let mut min_x = x;
        let mut max_x = x;
        let mut min_z = z;
        let mut max_z = z;
        for dx in -6..=6 {
            for dz in -6..=6 {
                let b = self.world.get_block(x + dx, y, z + dz);
                if b == BlockId::EndPortalFrameFilled {
                    filled += 1;
                    min_x = min_x.min(x + dx);
                    max_x = max_x.max(x + dx);
                    min_z = min_z.min(z + dz);
                    max_z = max_z.max(z + dz);
                }
            }
        }
        if filled < 8 {
            return;
        }
        let cx = (min_x + max_x) / 2;
        let cz = (min_z + max_z) / 2;
        for dx in -1..=1 {
            for dz in -1..=1 {
                let bx = cx + dx;
                let bz = cz + dz;
                let cur = self.world.get_block(bx, y, bz);
                if cur != BlockId::EndPortalFrame && cur != BlockId::EndPortalFrameFilled {
                    self.world.set_block(bx, y, bz, BlockId::EndPortal);
                    self.world.mark_neighbors_dirty(bx, y, bz);
                }
            }
        }
        self.save_status = "Portail de l'End activé !".into();
    }

    /// Rituel du Wither : détecte un T de sable des âmes (3 en bas + 2 en tige)
    /// autour du bloc qui vient d'être posé et invoque un Wither s'il est complet.
    fn try_wither_ritual(&mut self, px: i32, py: i32, pz: i32) {
        let is_soul = |w: &World, x: i32, y: i32, z: i32| w.get_block(x, y, z) == BlockId::SoulSand;
        // (dx, dz) : direction de la barre horizontale du T.
        for (dx, dz) in [(1, 0), (0, 1)] {
            // Le bloc posé peut être n'importe quelle des 5 positions du motif :
            // barre gauche/centre/droite (y), ou tige (y+1 / y+2) au-dessus du centre.
            let candidates = [
                (px, py, pz),                 // posé = centre de la barre
                (px + dx, py, pz + dz),        // posé = extrémité gauche → centre = posé + offset
                (px - dx, py, pz - dz),        // posé = extrémité droite
                (px, py - 1, pz),              // posé = première tige
                (px, py - 2, pz),              // posé = deuxième tige
            ];
            for &(cx, cy, cz) in &candidates {
                let pattern_ok = is_soul(&self.world, cx - dx, cy, cz - dz)
                    && is_soul(&self.world, cx, cy, cz)
                    && is_soul(&self.world, cx + dx, cy, cz + dz)
                    && is_soul(&self.world, cx, cy + 1, cz)
                    && is_soul(&self.world, cx, cy + 2, cz);
                if pattern_ok {
                    for &(bx, by, bz) in &[
                        (cx - dx, cy, cz - dz),
                        (cx, cy, cz),
                        (cx + dx, cy, cz + dz),
                        (cx, cy + 1, cz),
                        (cx, cy + 2, cz),
                    ] {
                        self.world.set_block(bx, by, bz, BlockId::Air);
                        self.world.mark_neighbors_dirty(bx, by, bz);
                    }
                    let spawn_pos = Vec3::new(cx as f32 + 0.5, cy as f32 + 3.0, cz as f32 + 0.5);
                    self.mobs.mobs.push(crate::mobs::Mob::new(
                        crate::mobs::MobKind::Wither,
                        spawn_pos,
                        0.0,
                    ));
                    self.save_status = "Le Wither s'éveille !".into();
                    return;
                }
            }
        }
    }

    /// Traite une ligne de chat validée (commande ou message).
    fn handle_chat_line(&mut self, msg: String) {
        if msg.starts_with('/') {
            let spawn = self.spawn_point;
            let mut ctx = CommandContext {
                player: &mut self.player,
                world: &mut self.world,
                weather: &mut self.weather,
                spawn,
                difficulty: &mut self.difficulty,
            };
            let result = commands::execute(&msg, &mut ctx);
            match result {
                CommandResult::Ok(text) => self.chat.push_system(text),
                CommandResult::Err(text) => self.chat.push_system(format!("Erreur: {text}")),
                CommandResult::Say(text) => {
                    self.chat.push(self.skin.config.username.clone(), text.clone());
                    if let Some(net) = &self.net {
                        net.send(ClientMessage::Chat { text });
                    }
                }
                CommandResult::Summon(mob) => {
                    self.mobs.mobs.push(mob);
                    self.chat.push_system("Mob invoqué.");
                }
            }
        } else {
            self.chat.push(self.skin.config.username.clone(), msg.clone());
            if let Some(net) = &self.net {
                net.send(ClientMessage::Chat { text: msg });
            }
        }
    }

    /// Gère la touche Échap selon le contexte (chat > inventaire > remapping > écran).
    fn handle_escape(&mut self) {
        if self.remapping.is_some() {
            self.remapping = None;
            return;
        }
        if self.chat.open {
            self.chat.close();
            if matches!(self.screen, Screen::InGame) {
                self.lock_cursor(true);
            }
            return;
        }
        if self.inventory_open {
            self.inventory_open = false;
            if matches!(self.screen, Screen::InGame) {
                self.lock_cursor(true);
            }
            return;
        }
        match self.screen.clone() {
            Screen::CommandsHelp { .. } => {
                self.screen = Screen::Pause;
            }
            Screen::Pause => {
                self.screen = Screen::InGame;
                self.lock_cursor(true);
            }
            Screen::InGame => {
                self.screen = Screen::Pause;
                self.lock_cursor(false);
            }
            Screen::Settings { .. } => {
                self.screen = self.settings_back.clone();
                if matches!(self.screen, Screen::InGame) {
                    self.lock_cursor(true);
                }
            }
            Screen::Worlds { .. } | Screen::Multi { .. } => {
                self.screen = Screen::Main;
            }
            Screen::Main => {}
        }
    }

    /// Applique le résultat d'une action de menu. `screen` est la valeur locale
    /// extraite de `self.screen` (voir `draw_ui`) afin d'éviter tout conflit d'emprunt
    /// entre le `match` sur l'écran et les méthodes de `self` qu'on appelle ici.
    fn handle_menu_action(&mut self, action: MenuAction, screen: &mut Screen) {
        match action {
            MenuAction::None => {}
            MenuAction::PlayWorld {
                name,
                seed,
                create,
                gamemode,
            } => {
                self.enter_world(name, seed, create, gamemode);
                *screen = Screen::InGame;
            }
            MenuAction::Connect(address) => {
                if self.connect_to(&address) {
                    *screen = Screen::InGame;
                }
            }
            MenuAction::DeleteWorld(name) => {
                if let Err(e) = save::delete_world(&name) {
                    self.save_status = format!("Erreur suppression: {e}");
                }
            }
            MenuAction::QuitApp => {
                self.should_quit = true;
            }
            MenuAction::Resume => {
                *screen = Screen::InGame;
                self.lock_cursor(true);
            }
            MenuAction::QuitToMenu => {
                self.quit_to_menu();
                *screen = Screen::Main;
            }
            MenuAction::ImportSkin => match self.skin.import_skin_from_dialog() {
                Ok(path) => {
                    self.skin_status = format!("Skin chargé : {path}");
                    if let Some(net) = &self.net {
                        net.send(ClientMessage::SkinData {
                            png: self.skin.png_bytes(),
                        });
                    }
                }
                Err(e) => self.skin_status = e,
            },
            MenuAction::ResetSkin => {
                self.skin.reset_to_default();
                self.skin_status = "Skin par défaut restauré.".into();
            }
            MenuAction::ResetKeybinds => {
                self.keybinds.reset_defaults();
                self.remapping = None;
            }
            MenuAction::PrefillChat(text) => {
                self.chat.open_with(&text);
                self.lock_cursor(false);
                *screen = Screen::InGame;
            }
            MenuAction::ExecuteCommand(line) => {
                self.handle_chat_line(line);
                *screen = Screen::InGame;
                self.lock_cursor(true);
            }
            MenuAction::Back => {
                *screen = self.settings_back.clone();
            }
        }
    }

    /// HUD (texte debug, hotbar, aperçu chat) — visible dès qu'une partie est en cours,
    /// y compris en pause / aide-commandes (pour garder le contexte visible derrière).
    fn draw_hud(&mut self, ctx: &egui::Context) {
        let biome = terrain::biome_at(
            self.world.seed,
            self.player.camera.position.x as i32,
            self.player.camera.position.z as i32,
        );
        egui::Area::new(egui::Id::new("hud"))
            .fixed_pos(egui::pos2(12.0, 12.0))
            .show(ctx, |ui| {
                ui.visuals_mut().override_text_color = Some(egui::Color32::WHITE);
                ui.label(format!("MC-Rust v1 — {:.0} FPS", self.fps));
                ui.label(format!(
                    "Pos: {:.0}, {:.0}, {:.0} | {}",
                    self.player.camera.position.x,
                    self.player.camera.position.y,
                    self.player.camera.position.z,
                    biome.name()
                ));
                ui.label(format!(
                    "❤ {:.0}/{:.0}   🍗 {:.0}/{:.0}   🛡 {:.0}   ✦ {} ({:.0}%){} | {} | Jour {:.0}% | {}",
                    self.player.health,
                    self.player.max_health,
                    self.player.hunger,
                    self.player.max_hunger,
                    self.player.inventory.total_armor_points(),
                    self.player.xp_level,
                    self.player.xp_progress * 100.0,
                    if self.player.sneaking { "  [Sneak]" } else { "" },
                    self.world.dimension.name(),
                    self.world.time_of_day * 100.0,
                    self.player.gamemode.name(),
                ));
                if self.player.mining_progress > 0.0 {
                    ui.label(format!("Minage: {:.0}%", self.player.mining_progress * 100.0));
                }
                let cd_max = self.player.attack_cooldown_time().max(0.01);
                let cd_ready = 1.0 - (self.player.attack_cooldown / cd_max).clamp(0.0, 1.0);
                if cd_ready < 0.99 {
                    ui.label(format!("Attaque: {:.0}%", cd_ready * 100.0));
                }
                if self.player.blocking {
                    ui.label("Bouclier levé");
                }
                let eff = self.player.effects.summary();
                if !eff.is_empty() {
                    ui.label(format!("Effets: {eff}"));
                }
                if !self.player.advancements.is_empty() {
                    ui.label(format!("Succès: {}", self.player.advancements.len()));
                }
                if !self.save_status.is_empty() {
                    ui.label(&self.save_status);
                }
                ui.label(format!(
                    "Mobs: {} | {}{}",
                    self.mobs.mobs.len(),
                    if self.weather.snowing {
                        format!("Neige {:.0}%", self.weather.intensity * 100.0)
                    } else if self.weather.thundering {
                        format!("Orage {:.0}%", self.weather.intensity * 100.0)
                    } else if self.weather.raining {
                        format!("Pluie {:.0}%", self.weather.intensity * 100.0)
                    } else {
                        "Beau temps".into()
                    },
                    if self.player.hurt_flash > 0.0 {
                        "  [Touché!]"
                    } else {
                        ""
                    }
                ));
                ui.separator();
                ui.label(
                    "Échap menu | E inventaire | T chat | / commande | F1 commandes | Ctrl sneak | F5 save",
                );
            });

        if !matches!(self.screen, Screen::InGame) {
            return;
        }

        // Hotbar HUD
        let screen_rect = ctx.screen_rect();
        let slot = 40.0;
        let bar_w = if self.atlas.hotbar_gui.is_some() {
            182.0 * 2.0
        } else {
            slot * 9.0 + 16.0
        };
        let start_x = screen_rect.center().x - bar_w / 2.0;
        let y = screen_rect.max.y - 58.0;

        // Barre cooldown attaque (au-dessus de la hotbar)
        {
            let cd_max = self.player.attack_cooldown_time().max(0.01);
            let ready = 1.0 - (self.player.attack_cooldown / cd_max).clamp(0.0, 1.0);
            if ready < 0.999 || self.player.blocking {
                egui::Area::new(egui::Id::new("attack_cd"))
                    .fixed_pos(egui::pos2(start_x, y - 10.0))
                    .show(ctx, |ui| {
                        let painter = ui.painter();
                        let bg = egui::Rect::from_min_size(
                            egui::pos2(start_x, y - 8.0),
                            egui::vec2(bar_w, 4.0),
                        );
                        painter.rect_filled(bg, 0.0, egui::Color32::from_rgb(20, 20, 20));
                        let fill_w = bar_w * ready;
                        let fg = egui::Rect::from_min_size(
                            egui::pos2(start_x, y - 8.0),
                            egui::vec2(fill_w, 4.0),
                        );
                        let color = if self.player.blocking {
                            egui::Color32::from_rgb(80, 140, 220)
                        } else if ready >= 1.0 {
                            egui::Color32::from_rgb(220, 220, 220)
                        } else {
                            egui::Color32::from_rgb(200, 180, 60)
                        };
                        painter.rect_filled(fg, 0.0, color);
                    });
            }
        }

        egui::Area::new(egui::Id::new("hotbar"))
            .fixed_pos(egui::pos2(start_x, y))
            .show(ctx, |ui| {
                if let Some(hb) = &self.atlas.hotbar_gui {
                    let handle = self.atlas.egui_image(ui.ctx(), "mc_hotbar_bg", hb);
                    let hb_h = 22.0 * 2.0;
                    let painter = ui.painter();
                    let bg = egui::Rect::from_min_size(
                        egui::pos2(start_x, y),
                        egui::vec2(bar_w, hb_h),
                    );
                    painter.image(
                        handle.id(),
                        bg,
                        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        egui::Color32::WHITE,
                    );
                    let slot_px = 40.0;
                    let pad_x = 2.0;
                    let pad_y = 2.0;
                    for i in 0..9 {
                        let sx = start_x + pad_x + i as f32 * slot_px;
                        let sy = y + pad_y;
                        ui.allocate_new_ui(
                            egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(
                                egui::pos2(sx, sy),
                                egui::vec2(slot_px, slot_px),
                            )),
                            |ui| {
                                let stack = self.player.inventory.slots[i];
                                let selected = i == self.player.inventory.selected;
                                if draw_item_slot_ex(ui, &self.atlas, stack, selected, 36.0, false)
                                    .clicked()
                                {
                                    self.player.inventory.selected = i;
                                }
                            },
                        );
                    }
                } else {
                    egui::Frame::NONE
                        .fill(egui::Color32::from_rgb(40, 40, 40))
                        .stroke(egui::Stroke::new(
                            2.0_f32,
                            egui::Color32::from_rgb(20, 20, 20),
                        ))
                        .inner_margin(6.0)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 2.0;
                                for i in 0..9 {
                                    let stack = self.player.inventory.slots[i];
                                    let selected = i == self.player.inventory.selected;
                                    if draw_item_slot(
                                        ui,
                                        &self.atlas,
                                        stack,
                                        selected,
                                        slot - 4.0,
                                    )
                                    .clicked()
                                    {
                                        self.player.inventory.selected = i;
                                    }
                                }
                            });
                        });
                }
            });

        // Aperçu du chat (dernières lignes), toujours visible en jeu.
        let chat_y = screen_rect.max.y - 240.0;
        egui::Area::new(egui::Id::new("chat_overlay"))
            .fixed_pos(egui::pos2(10.0, chat_y))
            .show(ctx, |ui| {
                ui.visuals_mut().override_text_color = Some(egui::Color32::WHITE);
                let lines: Vec<_> = self.chat.lines.iter().rev().take(8).cloned().collect();
                for line in lines.into_iter().rev() {
                    let color = if line.system {
                        egui::Color32::YELLOW
                    } else {
                        egui::Color32::WHITE
                    };
                    ui.colored_label(color, format!("{}: {}", line.from, line.text));
                }
            });
    }

    /// Inventaire (si ouvert) et zone de saisie du chat (si ouverte). Seulement en jeu.
    fn draw_inventory_and_chat(&mut self, ctx: &egui::Context) {
        if self.inventory_open {
            let creative = self.player.is_creative();
            let chest_pos = self.open_chest;
            if let Some((cx, cy, cz)) = chest_pos {
                let slots = self.world.chest_slots(cx, cy, cz);
                ui_inv::draw_container(
                    ctx,
                    &self.atlas,
                    &mut self.player.inventory,
                    self.container,
                    &self.registry,
                    &self.skin,
                    self.furnace_progress,
                    Some(slots.as_mut_slice()),
                    creative,
                    &mut self.creative_search,
                );
            } else {
                ui_inv::draw_container(
                    ctx,
                    &self.atlas,
                    &mut self.player.inventory,
                    self.container,
                    &self.registry,
                    &self.skin,
                    self.furnace_progress,
                    None,
                    creative,
                    &mut self.creative_search,
                );
            }
        }

        if self.chat.open {
            egui::Window::new("chat_input")
                .title_bar(false)
                .resizable(false)
                .anchor(egui::Align2::LEFT_BOTTOM, [10.0, -10.0])
                .show(ctx, |ui| {
                    ui.set_min_width(420.0);
                    let resp = ui.text_edit_singleline(&mut self.chat.input);
                    resp.request_focus();
                    if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        if let Some(msg) = self.chat.take_submit() {
                            self.handle_chat_line(msg);
                        }
                        self.lock_cursor(true);
                    }
                });
        }
    }

    fn draw_ui(&mut self, ctx: &egui::Context) {
        if self.in_game {
            self.draw_hud(ctx);
        }

        // On sort temporairement `screen` de `self` afin de pouvoir le faire muter
        // librement (via les fonctions de menu.rs) tout en gardant la possibilité
        // d'appeler des méthodes `&mut self` (enter_world, connect_to, ...) sans
        // conflit d'emprunt.
        let mut screen = std::mem::take(&mut self.screen);

        if matches!(screen, Screen::Main) {
            let act = menu::draw_main_menu(ctx, &mut screen);
            if matches!(screen, Screen::Settings { .. }) {
                self.settings_back = Screen::Main;
            }
            self.handle_menu_action(act, &mut screen);
        } else if matches!(screen, Screen::Worlds { .. }) {
            let act = menu::draw_worlds(ctx, &mut screen);
            self.handle_menu_action(act, &mut screen);
        } else if matches!(screen, Screen::Multi { .. }) {
            let act = menu::draw_multi(ctx, &mut screen);
            self.handle_menu_action(act, &mut screen);
        } else if matches!(screen, Screen::Settings { .. }) {
            if self.in_game {
                draw_dim_overlay(ctx);
            }
            let act = menu::draw_settings(
                ctx,
                &mut screen,
                &mut self.skin,
                &mut self.keybinds,
                &mut self.remapping,
                &mut self.skin_status,
                &self.atlas,
            );
            self.handle_menu_action(act, &mut screen);
        } else if matches!(screen, Screen::Pause) {
            let act = menu::draw_pause(ctx, &mut screen);
            if matches!(screen, Screen::Settings { .. }) {
                self.settings_back = Screen::Pause;
            }
            self.handle_menu_action(act, &mut screen);
        } else if matches!(screen, Screen::CommandsHelp { .. }) {
            draw_dim_overlay(ctx);
            let act = menu::draw_commands_help(ctx, &mut screen);
            self.handle_menu_action(act, &mut screen);
        } else {
            // Screen::InGame
            self.draw_inventory_and_chat(ctx);
        }

        self.screen = screen;
    }

    fn apply_key(&mut self, key: KeyCode, pressed: bool) {
        // Remapping mode
        if pressed {
            if let Some(action) = self.remapping.take() {
                if key != KeyCode::Escape {
                    self.keybinds.set_action(action, key);
                }
                return;
            }
        }

        let kb = &self.keybinds;
        if kb.matches(Action::Forward, key) {
            self.input.forward = pressed;
        }
        if kb.matches(Action::Backward, key) {
            self.input.backward = pressed;
        }
        if kb.matches(Action::Left, key) {
            self.input.left = pressed;
        }
        if kb.matches(Action::Right, key) {
            self.input.right = pressed;
        }
        if kb.matches(Action::Jump, key) {
            self.input.jump = pressed;
        }
        if kb.matches(Action::Sprint, key) {
            self.input.sprint = pressed;
        }
        if kb.matches(Action::Sneak, key) {
            self.input.sneak = pressed;
        }
    }

    fn drop_selected_item(&mut self) {
        let stack = self.player.inventory.selected_stack();
        if stack.is_empty() {
            return;
        }
        let drop_pos = self.player.eye_position() + self.player.camera.forward() * 1.2;
        self.entities.spawn_drop(drop_pos, stack.id, 1);
        // Preserve durability on tools
        let slot = self.player.inventory.selected_mut();
        if slot.id.is_tool() {
            *slot = crate::item::ItemStack::empty();
        } else {
            slot.count -= 1;
            if slot.count == 0 {
                *slot = crate::item::ItemStack::empty();
            }
        }
        let _ = ItemId::Air;
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let window = Arc::new(
            event_loop
                .create_window(
                    Window::default_attributes()
                        .with_title("MC-Rust v1 — Survival / Biomes / Multi")
                        .with_inner_size(PhysicalSize::new(1280, 720)),
                )
                .expect("Impossible de créer la fenêtre"),
        );

        let renderer = pollster::block_on(Renderer::new(window.clone(), &self.skin, &self.atlas));
        self.window = Some(window.clone());
        self.renderer = Some(renderer);
        self.initial_mesh_build();
        let should_lock = matches!(self.screen, Screen::InGame);
        self.lock_cursor(should_lock);
        if let Some(net) = &self.net {
            net.send(ClientMessage::SkinData {
                png: self.skin.png_bytes(),
            });
        }
        window.request_redraw();
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(window) = self.window.clone() else { return };
        let Some(renderer) = &mut self.renderer else { return };

        let _ = renderer.egui_state.on_window_event(&window, &event);

        match event {
            WindowEvent::CloseRequested => {
                if self.in_game {
                    self.save_game();
                }
                event_loop.exit();
            }
            WindowEvent::Resized(size) => {
                renderer.resize(size.width, size.height);
                self.player.camera.aspect = size.width as f32 / size.height.max(1) as f32;
            }
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                let dt = (now - self.last_frame).as_secs_f32().min(0.05);
                self.last_frame = now;

                if matches!(self.screen, Screen::InGame) && !self.inventory_open {
                    self.update(dt);
                }

                let view_proj = if self.player.third_person {
                    self.player.camera.view_projection_third_person(4.0)
                } else {
                    self.player.camera.view_projection()
                };
                let show_crosshair =
                    matches!(self.screen, Screen::InGame) && !self.inventory_open && !self.chat.open;
                let full_output = {
                    let raw_input = {
                        let renderer = self.renderer.as_mut().unwrap();
                        let window = self.window.as_ref().unwrap();
                        renderer.egui_state.take_egui_input(window)
                    };
                    let ctx = self.renderer.as_ref().unwrap().egui_ctx.clone();
                    ctx.run(raw_input, |ctx| {
                        self.draw_ui(ctx);
                    })
                };

                let remotes: Vec<_> = self.remotes.values().cloned().collect();
                if let (Some(window), Some(renderer)) =
                    (self.window.as_ref(), self.renderer.as_mut())
                {
                    renderer.set_time_of_day(self.world.time_of_day);
                    let rain_mesh = self.weather.build_mesh();
                    let rain_ref = if rain_mesh.1.is_empty() {
                        None
                    } else {
                        Some(&rain_mesh)
                    };
                    let render_result = renderer.render(
                        window,
                        view_proj,
                        &self.world,
                        &self.player,
                        &remotes,
                        &self.mobs.mobs,
                        rain_ref,
                        show_crosshair,
                        full_output,
                    );

                    match render_result {
                        Ok(()) => {}
                        Err(wgpu::SurfaceError::Lost) => {
                            renderer.resize(renderer.config.width, renderer.config.height)
                        }
                        Err(wgpu::SurfaceError::OutOfMemory) => event_loop.exit(),
                        Err(e) => eprintln!("Erreur surface: {e:?}"),
                    }
                }

                if self.should_quit {
                    if self.in_game {
                        self.save_game();
                    }
                    event_loop.exit();
                }

                if let Some(renderer) = self.renderer.as_mut() {
                    renderer.update_skin_texture(&self.skin);
                }

                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            WindowEvent::Focused(focused) => {
                if focused
                    && matches!(self.screen, Screen::InGame)
                    && !self.inventory_open
                    && !self.chat.open
                {
                    self.lock_cursor(true);
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let pressed = event.state == ElementState::Pressed;
                if let PhysicalKey::Code(code) = event.physical_key {
                    // Always handle remapping first even in menu
                    if self.remapping.is_some() && pressed {
                        self.apply_key(code, true);
                        return;
                    }

                    if pressed {
                        if code == KeyCode::Escape {
                            self.handle_escape();
                            return;
                        }

                        if self.chat.open {
                            // Le texte est déjà transmis à egui via on_window_event ci-dessus.
                            match code {
                                KeyCode::ArrowUp => self.chat.history_up(),
                                KeyCode::ArrowDown => self.chat.history_down(),
                                _ => {}
                            }
                            return;
                        }

                        if self.inventory_open {
                            if self.keybinds.matches(Action::Inventory, code) {
                                self.inventory_open = false;
                                self.lock_cursor(true);
                            } else {
                                match code {
                                    KeyCode::Digit1 => self.player.inventory.selected = 0,
                                    KeyCode::Digit2 => self.player.inventory.selected = 1,
                                    KeyCode::Digit3 => self.player.inventory.selected = 2,
                                    KeyCode::Digit4 => self.player.inventory.selected = 3,
                                    KeyCode::Digit5 => self.player.inventory.selected = 4,
                                    KeyCode::Digit6 => self.player.inventory.selected = 5,
                                    KeyCode::Digit7 => self.player.inventory.selected = 6,
                                    KeyCode::Digit8 => self.player.inventory.selected = 7,
                                    KeyCode::Digit9 => self.player.inventory.selected = 8,
                                    _ => {}
                                }
                            }
                            return;
                        }

                        if matches!(self.screen, Screen::InGame) {
                            match code {
                                KeyCode::KeyT => {
                                    self.input = InputState::default();
                                    self.mining_held = false;
                                    self.chat.open_with("");
                                    self.lock_cursor(false);
                                }
                                KeyCode::Slash => {
                                    self.input = InputState::default();
                                    self.mining_held = false;
                                    self.chat.open_with("/");
                                    self.lock_cursor(false);
                                }
                                KeyCode::F1 => {
                                    self.screen = Screen::CommandsHelp {
                                        selected: 0,
                                        fill_args: String::new(),
                                    };
                                    self.lock_cursor(false);
                                }
                                _ => {
                                    if self.keybinds.matches(Action::Inventory, code) {
                                        self.inventory_open = true;
                                        self.container = ContainerKind::Player;
                                        self.open_chest = None;
                                        if let Some(a) = &self.audio {
                                            a.ui_click();
                                        }
                                        self.lock_cursor(false);
                                    } else if self.keybinds.matches(Action::Fly, code) {
                                        self.player.flying = !self.player.flying;
                                    } else if self.keybinds.matches(Action::ThirdPerson, code) {
                                        self.player.third_person = !self.player.third_person;
                                    } else if self.keybinds.matches(Action::Save, code) {
                                        self.save_game();
                                    } else if self.keybinds.matches(Action::Drop, code) {
                                        self.drop_selected_item();
                                    } else {
                                        match code {
                                            KeyCode::Digit1 => self.player.inventory.selected = 0,
                                            KeyCode::Digit2 => self.player.inventory.selected = 1,
                                            KeyCode::Digit3 => self.player.inventory.selected = 2,
                                            KeyCode::Digit4 => self.player.inventory.selected = 3,
                                            KeyCode::Digit5 => self.player.inventory.selected = 4,
                                            KeyCode::Digit6 => self.player.inventory.selected = 5,
                                            KeyCode::Digit7 => self.player.inventory.selected = 6,
                                            KeyCode::Digit8 => self.player.inventory.selected = 7,
                                            KeyCode::Digit9 => self.player.inventory.selected = 8,
                                            _ => self.apply_key(code, true),
                                        }
                                    }
                                }
                            }
                        }
                        // Autres écrans (Main/Worlds/Multi/Settings/Pause/CommandsHelp) :
                        // la saisie clavier est gérée par les widgets egui eux-mêmes.
                    } else {
                        self.apply_key(code, false);
                    }
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                if !matches!(self.screen, Screen::InGame) || self.inventory_open || self.chat.open {
                    return;
                }
                match button {
                    MouseButton::Left => {
                        self.mining_held = state == ElementState::Pressed;
                        if state == ElementState::Released {
                            self.player.mining_progress = 0.0;
                            self.player.mining_target = None;
                        }
                    }
                    MouseButton::Right => {
                        self.use_held = state == ElementState::Pressed;
                        if state == ElementState::Pressed {
                            self.handle_place();
                        }
                    }
                    _ => {}
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                if !matches!(self.screen, Screen::InGame) || self.inventory_open || self.chat.open {
                    return;
                }
                let scroll = match delta {
                    winit::event::MouseScrollDelta::LineDelta(_, y) => y,
                    winit::event::MouseScrollDelta::PixelDelta(p) => p.y as f32 / 60.0,
                };
                if scroll > 0.0 {
                    self.player.inventory.selected =
                        (self.player.inventory.selected + 8) % 9;
                } else if scroll < 0.0 {
                    self.player.inventory.selected = (self.player.inventory.selected + 1) % 9;
                }
            }
            _ => {}
        }
    }

    fn device_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _device_id: winit::event::DeviceId,
        event: DeviceEvent,
    ) {
        if !matches!(self.screen, Screen::InGame)
            || self.inventory_open
            || self.chat.open
            || !self.cursor_locked
        {
            return;
        }
        if let DeviceEvent::MouseMotion { delta } = event {
            self.player
                .camera
                .rotate(delta.0 as f32 * 0.12, -delta.1 as f32 * 0.12);
        }
    }
}

pub fn run() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    let event_loop = EventLoop::new().expect("Event loop");
    let mut app = App::new();
    event_loop.run_app(&mut app).expect("Event loop run");
}
