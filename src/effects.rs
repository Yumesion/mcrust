//! Effets de statut (simplifiés).

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum EffectKind {
    Speed,
    Slowness,
    Strength,
    Regeneration,
    Poison,
    JumpBoost,
    NightVision,
}

impl EffectKind {
    pub fn from_name(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "speed" | "rapidite" | "rapidité" => Some(Self::Speed),
            "slowness" | "lenteur" => Some(Self::Slowness),
            "strength" | "force" => Some(Self::Strength),
            "regeneration" | "regen" => Some(Self::Regeneration),
            "poison" => Some(Self::Poison),
            "jump" | "jump_boost" | "saut" => Some(Self::JumpBoost),
            "night_vision" | "nv" | "vision" => Some(Self::NightVision),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Speed => "Rapidité",
            Self::Slowness => "Lenteur",
            Self::Strength => "Force",
            Self::Regeneration => "Régénération",
            Self::Poison => "Poison",
            Self::JumpBoost => "Saut amélioré",
            Self::NightVision => "Vision nocturne",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StatusEffect {
    pub kind: EffectKind,
    pub remaining: f32,
    pub amplifier: u8,
}

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct EffectState {
    pub effects: Vec<StatusEffect>,
}

impl EffectState {
    pub fn add(&mut self, kind: EffectKind, duration: f32, amplifier: u8) {
        if let Some(e) = self.effects.iter_mut().find(|e| e.kind == kind) {
            e.remaining = e.remaining.max(duration);
            e.amplifier = e.amplifier.max(amplifier);
        } else {
            self.effects.push(StatusEffect {
                kind,
                remaining: duration,
                amplifier,
            });
        }
    }

    pub fn tick(&mut self, dt: f32) {
        for e in &mut self.effects {
            e.remaining -= dt;
        }
        self.effects.retain(|e| e.remaining > 0.0);
    }

    pub fn has(&self, kind: EffectKind) -> bool {
        self.effects.iter().any(|e| e.kind == kind)
    }

    pub fn amplifier(&self, kind: EffectKind) -> u8 {
        self.effects
            .iter()
            .find(|e| e.kind == kind)
            .map(|e| e.amplifier)
            .unwrap_or(0)
    }

    pub fn speed_mult(&self) -> f32 {
        let mut m = 1.0;
        if self.has(EffectKind::Speed) {
            m *= 1.2 + 0.2 * self.amplifier(EffectKind::Speed) as f32;
        }
        if self.has(EffectKind::Slowness) {
            m *= 0.7;
        }
        m
    }

    pub fn summary(&self) -> String {
        if self.effects.is_empty() {
            return String::new();
        }
        self.effects
            .iter()
            .map(|e| format!("{} {:.0}s", e.kind.name(), e.remaining))
            .collect::<Vec<_>>()
            .join(" | ")
    }
}
