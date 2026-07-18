//! Pluie / orage / neige — traits autour de la caméra.

use crate::chunk::Vertex;
use glam::Vec3;

pub struct Weather {
    pub raining: bool,
    pub thundering: bool,
    pub snowing: bool,
    pub intensity: f32,
    pub timer: f32,
    drops: Vec<Vec3>,
}

impl Default for Weather {
    fn default() -> Self {
        Self {
            raining: false,
            thundering: false,
            snowing: false,
            intensity: 0.0,
            timer: 0.0,
            drops: Vec::new(),
        }
    }
}

impl Weather {
    pub fn set_clear(&mut self) {
        self.raining = false;
        self.thundering = false;
        self.snowing = false;
        self.intensity = 0.0;
        self.timer = 0.0;
        self.drops.clear();
    }

    pub fn set_rain(&mut self) {
        self.raining = true;
        self.thundering = false;
        self.snowing = false;
        self.intensity = 0.5;
        self.timer = 0.0;
    }

    pub fn set_thunder(&mut self) {
        self.raining = true;
        self.thundering = true;
        self.snowing = false;
        self.intensity = 1.0;
        self.timer = 0.0;
    }

    pub fn set_snow(&mut self) {
        self.raining = false;
        self.thundering = false;
        self.snowing = true;
        self.intensity = 0.7;
        self.timer = 0.0;
    }

    pub fn update(&mut self, dt: f32, time_of_day: f32, cam: Vec3, cold_biome: bool) {
        self.timer += dt;
        if !self.raining && !self.snowing && self.timer > 120.0 {
            let roll = ((time_of_day * 1000.0) as i32).wrapping_mul(17) % 100;
            if roll < 30 {
                if cold_biome {
                    self.set_snow();
                } else if roll < 8 {
                    self.set_thunder();
                } else {
                    self.set_rain();
                }
            } else {
                self.timer = 60.0;
            }
        }
        if self.raining || self.snowing {
            self.intensity = (self.intensity + dt * 0.5).min(1.0);
            if self.timer > 50.0 {
                self.set_clear();
            }
        }

        if !self.raining && !self.snowing {
            return;
        }

        let target = (400.0 * self.intensity) as usize;
        let fall = if self.snowing { 6.0 } else { 18.0 };
        while self.drops.len() < target {
            let rx = ((self.drops.len() * 37) % 40) as f32 - 20.0;
            let rz = ((self.drops.len() * 91) % 40) as f32 - 20.0;
            let ry = 8.0 + ((self.drops.len() * 13) % 20) as f32;
            self.drops.push(cam + Vec3::new(rx, ry, rz));
        }
        for d in &mut self.drops {
            d.y -= fall * dt * (0.7 + self.intensity);
            if self.snowing {
                d.x += (d.y * 0.3).sin() * dt * 2.0;
            }
            if d.y < cam.y - 2.0 {
                d.x = cam.x + (((d.x * 10.0) as i32).wrapping_mul(3) % 40) as f32 - 20.0;
                d.z = cam.z + (((d.z * 10.0) as i32).wrapping_mul(7) % 40) as f32 - 20.0;
                d.y = cam.y + 12.0 + (d.x.abs() % 8.0);
            }
            let dx = d.x - cam.x;
            let dz = d.z - cam.z;
            if dx * dx + dz * dz > 28.0 * 28.0 {
                d.x = cam.x + (dx.signum() * 10.0);
                d.z = cam.z + (dz.signum() * 10.0);
                d.y = cam.y + 10.0;
            }
        }
    }

    /// Génère un mesh de traits (2 verts par goutte).
    pub fn build_mesh(&self) -> (Vec<Vertex>, Vec<u32>) {
        let mut verts = Vec::new();
        let mut inds = Vec::new();
        if !self.raining && !self.snowing {
            return (verts, inds);
        }
        let len = if self.snowing { 0.2 } else { 0.55 };
        for d in &self.drops {
            let base = verts.len() as u32;
            let light = if self.snowing {
                0.95
            } else if self.thundering {
                0.75
            } else {
                0.85
            };
            verts.push(Vertex {
                position: [d.x, d.y, d.z],
                normal: [0.0, -1.0, 0.0],
                uv: [0.0, 0.0],
                ao: 1.0,
                light,
                _pad: [0.0; 2],
            });
            verts.push(Vertex {
                position: [d.x, d.y + len, d.z],
                normal: [0.0, -1.0, 0.0],
                uv: [0.0, 1.0],
                ao: 1.0,
                light,
                _pad: [0.0; 2],
            });
            inds.extend_from_slice(&[base, base + 1, base, base + 1, base, base + 1]);
        }
        (verts, inds)
    }
}
