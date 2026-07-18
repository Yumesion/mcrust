use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use winit::keyboard::KeyCode;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct KeyBinds {
    pub forward: String,
    pub backward: String,
    pub left: String,
    pub right: String,
    pub jump: String,
    pub sprint: String,
    pub sneak: String,
    pub inventory: String,
    pub drop: String,
    pub fly: String,
    pub third_person: String,
    pub save: String,
    pub attack: String,
    pub use_item: String,
}

impl Default for KeyBinds {
    fn default() -> Self {
        Self {
            forward: "KeyZ".into(), // AZERTY default
            backward: "KeyS".into(),
            left: "KeyQ".into(),
            right: "KeyD".into(),
            jump: "Space".into(),
            sprint: "ShiftLeft".into(),
            sneak: "ControlLeft".into(),
            inventory: "KeyE".into(),
            drop: "KeyG".into(),
            fly: "KeyF".into(),
            third_person: "F3".into(),
            save: "F5".into(),
            attack: "MouseLeft".into(),
            use_item: "MouseRight".into(),
        }
    }
}

impl KeyBinds {
    pub fn load() -> Self {
        let path = Self::path();
        fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let path = Self::path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }

    fn path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("mc-rust")
            .join("keybinds.json")
    }

    pub fn reset_defaults(&mut self) {
        *self = Self::default();
        self.save();
    }

    pub fn matches(&self, action: Action, code: KeyCode) -> bool {
        let name = keycode_name(code);
        match action {
            Action::Forward => name == self.forward || code == KeyCode::KeyW, // always allow WASD too
            Action::Backward => name == self.backward,
            Action::Left => name == self.left || code == KeyCode::KeyA,
            Action::Right => name == self.right,
            Action::Jump => name == self.jump,
            Action::Sprint => name == self.sprint || code == KeyCode::ShiftRight,
            Action::Sneak => name == self.sneak || code == KeyCode::ControlRight,
            Action::Inventory => name == self.inventory,
            Action::Drop => name == self.drop,
            Action::Fly => name == self.fly,
            Action::ThirdPerson => name == self.third_person,
            Action::Save => name == self.save,
        }
    }

    pub fn set_action(&mut self, action: Action, code: KeyCode) {
        let name = keycode_name(code);
        match action {
            Action::Forward => self.forward = name,
            Action::Backward => self.backward = name,
            Action::Left => self.left = name,
            Action::Right => self.right = name,
            Action::Jump => self.jump = name,
            Action::Sprint => self.sprint = name,
            Action::Sneak => self.sneak = name,
            Action::Inventory => self.inventory = name,
            Action::Drop => self.drop = name,
            Action::Fly => self.fly = name,
            Action::ThirdPerson => self.third_person = name,
            Action::Save => self.save = name,
        }
        self.save();
    }

    pub fn label(&self, action: Action) -> &str {
        match action {
            Action::Forward => &self.forward,
            Action::Backward => &self.backward,
            Action::Left => &self.left,
            Action::Right => &self.right,
            Action::Jump => &self.jump,
            Action::Sprint => &self.sprint,
            Action::Sneak => &self.sneak,
            Action::Inventory => &self.inventory,
            Action::Drop => &self.drop,
            Action::Fly => &self.fly,
            Action::ThirdPerson => &self.third_person,
            Action::Save => &self.save,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Forward,
    Backward,
    Left,
    Right,
    Jump,
    Sprint,
    Sneak,
    Inventory,
    Drop,
    Fly,
    ThirdPerson,
    Save,
}

impl Action {
    pub const ALL: [Action; 12] = [
        Action::Forward,
        Action::Backward,
        Action::Left,
        Action::Right,
        Action::Jump,
        Action::Sprint,
        Action::Sneak,
        Action::Inventory,
        Action::Drop,
        Action::Fly,
        Action::ThirdPerson,
        Action::Save,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            Action::Forward => "Avancer",
            Action::Backward => "Reculer",
            Action::Left => "Gauche",
            Action::Right => "Droite",
            Action::Jump => "Sauter",
            Action::Sprint => "Sprint",
            Action::Sneak => "Sneak (accroupi)",
            Action::Inventory => "Inventaire",
            Action::Drop => "Jeter l'item",
            Action::Fly => "Vol (créatif)",
            Action::ThirdPerson => "1re / 3e personne",
            Action::Save => "Sauvegarder",
        }
    }
}

pub fn keycode_name(code: KeyCode) -> String {
    format!("{code:?}")
}
