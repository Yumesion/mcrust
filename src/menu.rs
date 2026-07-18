//! Écrans hors-jeu : menu principal, mondes, multi, settings.

use crate::commands::{self, CommandInfo, COMMANDS};
use crate::keybinds::{Action, KeyBinds};
use crate::player::GameMode;
use crate::save;
use crate::skin::SkinManager;
use crate::textures::TextureAtlas;

#[derive(Clone, Debug, PartialEq)]
pub enum Screen {
    Main,
    Worlds {
        new_name: String,
        new_seed: String,
        gamemode: GameMode,
    },
    Multi {
        address: String,
    },
    Settings {
        tab: SettingsTab,
    },
    /// Menu pause en jeu
    Pause,
    /// Catalogue commandes
    CommandsHelp {
        selected: usize,
        fill_args: String,
    },
    InGame,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsTab {
    Skin,
    Controls,
}

impl Default for Screen {
    fn default() -> Self {
        Self::Main
    }
}

pub enum MenuAction {
    None,
    PlayWorld {
        name: String,
        seed: u32,
        create: bool,
        gamemode: GameMode,
    },
    Connect(String),
    DeleteWorld(String),
    QuitApp,
    Resume,
    QuitToMenu,
    ImportSkin,
    ResetSkin,
    ResetKeybinds,
    /// Préremplir le chat avec une commande
    PrefillChat(String),
    ExecuteCommand(String),
    /// Retour générique (la cible réelle est décidée par l'appelant, ex: settings_back)
    Back,
}

pub fn draw_main_menu(ctx: &egui::Context, screen: &mut Screen) -> MenuAction {
    let mut action = MenuAction::None;
    egui::CentralPanel::default()
        .frame(
            egui::Frame::NONE
                .fill(egui::Color32::from_rgb(28, 32, 40))
                .inner_margin(0.0),
        )
        .show(ctx, |ui| {
            let rect = ui.max_rect();
            // fond dégradé simple
            ui.painter().rect_filled(rect, 0.0, egui::Color32::from_rgb(18, 24, 32));
            ui.painter().rect_filled(
                egui::Rect::from_min_size(
                    egui::pos2(rect.center().x - 220.0, rect.center().y - 200.0),
                    egui::vec2(440.0, 420.0),
                ),
                8.0,
                egui::Color32::from_rgba_unmultiplied(40, 48, 58, 230),
            );

            ui.allocate_new_ui(
                egui::UiBuilder::new().max_rect(egui::Rect::from_center_size(
                    rect.center(),
                    egui::vec2(400.0, 380.0),
                )),
                |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(20.0);
                        ui.label(
                            egui::RichText::new("MC-Rust")
                                .size(42.0)
                                .color(egui::Color32::from_rgb(90, 200, 90)),
                        );
                        ui.label(
                            egui::RichText::new("Minecraft-like en Rust")
                                .size(14.0)
                                .color(egui::Color32::GRAY),
                        );
                        ui.add_space(28.0);
                        let btn = |ui: &mut egui::Ui, text: &str| {
                            ui.add_sized(
                                [280.0, 36.0],
                                egui::Button::new(egui::RichText::new(text).size(16.0)),
                            )
                        };
                        if btn(ui, "Mondes solo").clicked() {
                            *screen = Screen::Worlds {
                                new_name: "monde".into(),
                                new_seed: "42021".into(),
                                gamemode: GameMode::Survival,
                            };
                        }
                        ui.add_space(8.0);
                        if btn(ui, "Multijoueur").clicked() {
                            *screen = Screen::Multi {
                                address: "127.0.0.1:25566".into(),
                            };
                        }
                        ui.add_space(8.0);
                        if btn(ui, "Paramètres").clicked() {
                            *screen = Screen::Settings {
                                tab: SettingsTab::Skin,
                            };
                        }
                        ui.add_space(8.0);
                        if btn(ui, "Quitter").clicked() {
                            action = MenuAction::QuitApp;
                        }
                    });
                },
            );
        });
    action
}

pub fn draw_worlds(ctx: &egui::Context, screen: &mut Screen) -> MenuAction {
    let mut action = MenuAction::None;
    let Screen::Worlds {
        new_name,
        new_seed,
        gamemode,
    } = screen
    else {
        return action;
    };

    let mut go_back = false;

    egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(egui::Color32::from_rgb(22, 26, 34)))
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(24.0);
                ui.heading("Mondes");
                ui.add_space(12.0);
            });

            egui::ScrollArea::vertical()
                .max_height(220.0)
                .show(ui, |ui| {
                    for name in save::list_worlds() {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(&name).strong().size(15.0));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.button("Supprimer").clicked() {
                                    action = MenuAction::DeleteWorld(name.clone());
                                }
                                if ui.button("Jouer").clicked() {
                                    action = MenuAction::PlayWorld {
                                        name: name.clone(),
                                        seed: 0,
                                        create: false,
                                        gamemode: *gamemode,
                                    };
                                }
                            });
                        });
                        ui.separator();
                    }
                });

            ui.add_space(16.0);
            ui.group(|ui| {
                ui.label("Créer un monde");
                ui.horizontal(|ui| {
                    ui.label("Nom");
                    ui.text_edit_singleline(new_name);
                });
                ui.horizontal(|ui| {
                    ui.label("Seed");
                    ui.text_edit_singleline(new_seed);
                });
                ui.horizontal(|ui| {
                    ui.label("Mode");
                    ui.selectable_value(gamemode, GameMode::Survival, "Survie");
                    ui.selectable_value(gamemode, GameMode::Creative, "Créatif");
                    ui.selectable_value(gamemode, GameMode::Adventure, "Aventure");
                    ui.selectable_value(gamemode, GameMode::Spectator, "Spectateur");
                });
                if ui.button("Créer & jouer").clicked() {
                    let seed: u32 = new_seed.parse().unwrap_or(42021);
                    let name = if new_name.trim().is_empty() {
                        "monde".into()
                    } else {
                        new_name.trim().into()
                    };
                    action = MenuAction::PlayWorld {
                        name,
                        seed,
                        create: true,
                        gamemode: *gamemode,
                    };
                }
            });

            ui.add_space(12.0);
            if ui.button("← Retour").clicked() {
                go_back = true;
            }
        });
    if go_back {
        *screen = Screen::Main;
    }
    action
}

pub fn draw_multi(ctx: &egui::Context, screen: &mut Screen) -> MenuAction {
    let mut action = MenuAction::None;
    let Screen::Multi { address } = screen else {
        return action;
    };
    let mut go_back = false;
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(egui::Color32::from_rgb(22, 26, 34)))
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(40.0);
                ui.heading("Multijoueur");
                ui.add_space(20.0);
                ui.label("Adresse du serveur (host:port)");
                ui.add_sized([320.0, 28.0], egui::TextEdit::singleline(address));
                ui.add_space(12.0);
                if ui
                    .add_sized([200.0, 36.0], egui::Button::new("Se connecter"))
                    .clicked()
                {
                    action = MenuAction::Connect(address.clone());
                }
                ui.add_space(20.0);
                if ui.button("← Retour").clicked() {
                    go_back = true;
                }
            });
        });
    if go_back {
        *screen = Screen::Main;
    }
    action
}

pub fn draw_settings(
    ctx: &egui::Context,
    screen: &mut Screen,
    skin: &mut SkinManager,
    keybinds: &mut KeyBinds,
    remapping: &mut Option<Action>,
    skin_status: &mut String,
    atlas: &TextureAtlas,
) -> MenuAction {
    let _ = atlas;
    let mut action = MenuAction::None;
    let Screen::Settings { tab } = screen else {
        return action;
    };

    egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(egui::Color32::from_rgb(22, 26, 34)))
        .show(ctx, |ui| {
            ui.heading("Paramètres");
            ui.horizontal(|ui| {
                if ui
                    .selectable_label(*tab == SettingsTab::Skin, "Skin")
                    .clicked()
                {
                    *tab = SettingsTab::Skin;
                }
                if ui
                    .selectable_label(*tab == SettingsTab::Controls, "Contrôles")
                    .clicked()
                {
                    *tab = SettingsTab::Controls;
                }
            });
            ui.separator();

            match *tab {
                SettingsTab::Skin => {
                    ui.horizontal(|ui| {
                        let mut name = skin.config.username.clone();
                        if ui.text_edit_singleline(&mut name).changed() {
                            skin.set_username(name);
                        }
                    });
                    if ui.button("Importer un skin (.png)").clicked() {
                        action = MenuAction::ImportSkin;
                    }
                    if ui.button("Skin par défaut").clicked() {
                        action = MenuAction::ResetSkin;
                    }
                    if !skin_status.is_empty() {
                        ui.colored_label(egui::Color32::LIGHT_GREEN, skin_status.as_str());
                    }
                    let (tw, th) = skin.texture_size();
                    let color = egui::ColorImage::from_rgba_unmultiplied(
                        [tw as usize, th as usize],
                        skin.texture_bytes(),
                    );
                    let tex =
                        ctx.load_texture("menu_skin", color, egui::TextureOptions::NEAREST);
                    ui.image((tex.id(), egui::vec2(128.0, 128.0)));
                }
                SettingsTab::Controls => {
                    ui.label("Clique une action puis appuie sur une touche.");
                    for action_id in Action::ALL {
                        ui.horizontal(|ui| {
                            let label = action_id.display_name();
                            let binding = keybinds.label(action_id);
                            let selected = *remapping == Some(action_id);
                            if ui
                                .selectable_label(selected, format!("{label}: {binding}"))
                                .clicked()
                            {
                                *remapping = Some(action_id);
                            }
                        });
                    }
                    if ui.button("Réinitialiser les touches").clicked() {
                        action = MenuAction::ResetKeybinds;
                    }
                    if remapping.is_some() {
                        ui.colored_label(
                            egui::Color32::YELLOW,
                            "En attente d'une touche… (Échap annule)",
                        );
                    }
                }
            }

            ui.add_space(16.0);
            if ui.button("← Retour").clicked() {
                *remapping = None;
                action = MenuAction::Back;
            }
        });
    action
}

pub fn draw_pause(ctx: &egui::Context, screen: &mut Screen) -> MenuAction {
    let mut action = MenuAction::None;
    egui::Area::new(egui::Id::new("pause_dim"))
        .fixed_pos([0.0, 0.0])
        .show(ctx, |ui| {
            let screen_r = ctx.screen_rect();
            ui.painter()
                .rect_filled(screen_r, 0.0, egui::Color32::from_black_alpha(160));
        });
    egui::Window::new("Pause")
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.set_min_width(260.0);
            if ui
                .add_sized([240.0, 32.0], egui::Button::new("Reprendre"))
                .clicked()
            {
                action = MenuAction::Resume;
            }
            if ui
                .add_sized([240.0, 32.0], egui::Button::new("Commandes"))
                .clicked()
            {
                *screen = Screen::CommandsHelp {
                    selected: 0,
                    fill_args: String::new(),
                };
            }
            if ui
                .add_sized([240.0, 32.0], egui::Button::new("Paramètres"))
                .clicked()
            {
                *screen = Screen::Settings {
                    tab: SettingsTab::Skin,
                };
            }
            if ui
                .add_sized([240.0, 32.0], egui::Button::new("Quitter vers le menu"))
                .clicked()
            {
                action = MenuAction::QuitToMenu;
            }
        });
    action
}

pub fn draw_commands_help(ctx: &egui::Context, screen: &mut Screen) -> MenuAction {
    let mut action = MenuAction::None;
    let Screen::CommandsHelp {
        selected,
        fill_args,
    } = screen
    else {
        return action;
    };

    let mut close = false;

    egui::Window::new("Commandes Minecraft")
        .collapsible(false)
        .resizable(true)
        .default_size([640.0, 420.0])
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                egui::ScrollArea::vertical()
                    .id_salt("cmd_list")
                    .max_height(340.0)
                    .max_width(180.0)
                    .show(ui, |ui| {
                        for (i, cmd) in COMMANDS.iter().enumerate() {
                            if ui
                                .selectable_label(*selected == i, format!("/{}", cmd.name))
                                .clicked()
                            {
                                *selected = i;
                                *fill_args = String::new();
                            }
                        }
                    });
                ui.separator();
                ui.vertical(|ui| {
                    let info: &CommandInfo = &COMMANDS[(*selected).min(COMMANDS.len() - 1)];
                    ui.heading(format!("/{}", info.name));
                    ui.label(info.description);
                    ui.add_space(6.0);
                    ui.monospace(info.usage);
                    ui.add_space(6.0);
                    ui.label("Exemples :");
                    for ex in info.examples {
                        if ui.link(*ex).clicked() {
                            action = MenuAction::PrefillChat((*ex).into());
                        }
                    }
                    ui.add_space(10.0);
                    ui.label("Arguments personnalisés (après le nom) :");
                    ui.text_edit_singleline(fill_args);
                    ui.horizontal(|ui| {
                        if ui.button("Remplir le chat").clicked() {
                            let line = if fill_args.trim().is_empty() {
                                format!("/{}", info.name)
                            } else {
                                format!("/{} {}", info.name, fill_args.trim())
                            };
                            action = MenuAction::PrefillChat(line);
                        }
                        if ui.button("Exécuter").clicked() {
                            let line = if fill_args.trim().is_empty() {
                                // use first example if no args and command needs none
                                if info.examples.is_empty() {
                                    format!("/{}", info.name)
                                } else if info.name == "help"
                                    || info.name == "seed"
                                    || info.name == "heal"
                                    || info.name == "kill"
                                    || info.name == "clear"
                                    || info.name == "fly"
                                {
                                    format!("/{}", info.name)
                                } else {
                                    info.examples[0].to_string()
                                }
                            } else {
                                format!("/{} {}", info.name, fill_args.trim())
                            };
                            action = MenuAction::ExecuteCommand(line);
                        }
                    });
                });
            });
            ui.separator();
            if ui.button("Fermer").clicked() {
                close = true;
            }
        });
    if close {
        *screen = Screen::Pause;
    }
    let _ = commands::COMMANDS;
    action
}
