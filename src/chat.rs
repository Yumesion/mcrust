//! Chat in-game (solo + multi).

use std::collections::VecDeque;

const MAX_LINES: usize = 80;

#[derive(Clone, Debug)]
pub struct ChatLine {
    pub from: String,
    pub text: String,
    pub system: bool,
}

#[derive(Default)]
pub struct Chat {
    pub open: bool,
    pub input: String,
    pub lines: VecDeque<ChatLine>,
    pub history: Vec<String>,
    pub history_idx: Option<usize>,
}

impl Chat {
    pub fn push_system(&mut self, text: impl Into<String>) {
        self.lines.push_back(ChatLine {
            from: "Système".into(),
            text: text.into(),
            system: true,
        });
        while self.lines.len() > MAX_LINES {
            self.lines.pop_front();
        }
    }

    pub fn push(&mut self, from: impl Into<String>, text: impl Into<String>) {
        self.lines.push_back(ChatLine {
            from: from.into(),
            text: text.into(),
            system: false,
        });
        while self.lines.len() > MAX_LINES {
            self.lines.pop_front();
        }
    }

    pub fn open_with(&mut self, prefix: &str) {
        self.open = true;
        self.input = prefix.into();
        self.history_idx = None;
    }

    pub fn close(&mut self) {
        self.open = false;
        self.input.clear();
        self.history_idx = None;
    }

    /// Retourne le texte à envoyer si Enter, et vide l'input.
    pub fn take_submit(&mut self) -> Option<String> {
        let t = self.input.trim().to_string();
        if t.is_empty() {
            self.close();
            return None;
        }
        self.history.push(t.clone());
        self.close();
        Some(t)
    }

    pub fn history_up(&mut self) {
        if self.history.is_empty() {
            return;
        }
        let idx = match self.history_idx {
            None => self.history.len() - 1,
            Some(0) => 0,
            Some(i) => i - 1,
        };
        self.history_idx = Some(idx);
        self.input = self.history[idx].clone();
    }

    pub fn history_down(&mut self) {
        let Some(i) = self.history_idx else { return };
        if i + 1 >= self.history.len() {
            self.history_idx = None;
            self.input.clear();
        } else {
            self.history_idx = Some(i + 1);
            self.input = self.history[i + 1].clone();
        }
    }
}
