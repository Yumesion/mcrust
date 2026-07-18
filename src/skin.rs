use image::{imageops::FilterType, RgbaImage};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use crate::chunk::Vertex;
use glam::{Mat4, Vec3};

/// Mesh UVs are always in 64×64 skin space (`u/64`, `v/64`).
/// `load_skin_file` / `set_skin_from_bytes` normalize every skin to 64×64 RGBA on load
/// (128×128 nearest-scaled down; 64×32 expanded with classic left arm/leg mirroring).
const SKIN_UV_BASE: f32 = 64.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkinConfig {
    pub skin_path: Option<String>,
    pub username: String,
}

impl Default for SkinConfig {
    fn default() -> Self {
        Self {
            skin_path: None,
            username: "Joueur".into(),
        }
    }
}

pub struct SkinManager {
    pub config: SkinConfig,
    pub texture_data: RgbaImage,
    pub config_path: PathBuf,
}

impl SkinManager {
    pub fn new() -> Self {
        let config_path = Self::config_dir().join("config.json");
        let config = Self::load_config(&config_path);
        let texture_data = Self::load_skin_from_config(&config);

        Self {
            config,
            texture_data,
            config_path,
        }
    }

    pub fn config_dir() -> PathBuf {
        let dir = dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("mc-rust");
        let _ = fs::create_dir_all(&dir);
        dir
    }

    fn load_config(path: &Path) -> SkinConfig {
        fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    fn save_config(&self) {
        if let Ok(json) = serde_json::to_string_pretty(&self.config) {
            let _ = fs::write(&self.config_path, json);
        }
    }

    fn load_skin_from_config(config: &SkinConfig) -> RgbaImage {
        if let Some(path) = &config.skin_path {
            if let Ok(img) = Self::load_skin_file(Path::new(path)) {
                return img;
            }
        }
        Self::generate_default_skin()
    }

    pub fn load_skin_file(path: &Path) -> Result<RgbaImage, String> {
        let img = image::open(path).map_err(|e| e.to_string())?;
        normalize_skin_rgba(img.to_rgba8())
    }

    pub fn import_skin_from_dialog(&mut self) -> Result<String, String> {
        let file = rfd::FileDialog::new()
            .add_filter("Skin Minecraft", &["png"])
            .set_title("Choisir un skin (.png)")
            .pick_file();

        let Some(path) = file else {
            return Err("Aucun fichier sélectionné.".into());
        };

        self.set_skin_from_path(path.clone())?;
        Ok(path.display().to_string())
    }

    pub fn set_skin_from_path(&mut self, path: PathBuf) -> Result<(), String> {
        let img = Self::load_skin_file(&path)?;
        let saved = Self::config_dir().join("skin.png");
        img.save(&saved).map_err(|e| e.to_string())?;

        self.texture_data = img;
        self.config.skin_path = Some(saved.display().to_string());
        self.save_config();
        Ok(())
    }

    pub fn set_skin_from_bytes(&mut self, png: &[u8]) -> Result<(), String> {
        let img = image::load_from_memory(png).map_err(|e| e.to_string())?;
        self.texture_data = normalize_skin_rgba(img.to_rgba8())?;
        Ok(())
    }

    pub fn png_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::new();
        let encoder = image::codecs::png::PngEncoder::new(&mut buf);
        let (w, h) = self.texture_data.dimensions();
        let _ = image::ImageEncoder::write_image(
            encoder,
            self.texture_data.as_raw(),
            w,
            h,
            image::ExtendedColorType::Rgba8,
        );
        buf
    }

    pub fn reset_to_default(&mut self) {
        self.texture_data = Self::generate_default_skin();
        self.config.skin_path = None;
        self.save_config();
    }

    pub fn set_username(&mut self, name: String) {
        self.config.username = name;
        self.save_config();
    }

    fn generate_default_skin() -> RgbaImage {
        let mut img = RgbaImage::new(64, 64);
        for (x, y, pixel) in img.enumerate_pixels_mut() {
            let color = if (8..24).contains(&x) && (8..16).contains(&y) {
                [196, 154, 110, 255] // head
            } else if (20..28).contains(&x) && (20..32).contains(&y) {
                [60, 120, 200, 255] // body
            } else if ((44..48).contains(&x) || (36..40).contains(&x)) && (20..32).contains(&y) {
                [196, 154, 110, 255] // right arm (+ classic mirrored slots)
            } else if ((36..40).contains(&x)) && (52..64).contains(&y) {
                [196, 154, 110, 255] // left arm front (64×64)
            } else if ((4..8).contains(&x) || (12..16).contains(&x)) && (20..32).contains(&y) {
                [40, 40, 120, 255] // right leg
            } else if ((20..24).contains(&x)) && (52..64).contains(&y) {
                [40, 40, 120, 255] // left leg front (64×64)
            } else {
                [0, 0, 0, 0]
            };
            *pixel = image::Rgba(color);
        }
        img
    }

    pub fn texture_bytes(&self) -> &[u8] {
        self.texture_data.as_raw()
    }

    pub fn texture_size(&self) -> (u32, u32) {
        self.texture_data.dimensions()
    }

    /// Aperçu 2D style inventaire Minecraft (face avant).
    pub fn inventory_preview_rgba(&self, out_w: u32, out_h: u32) -> RgbaImage {
        let skin = &self.texture_data;
        let (sw, sh) = skin.dimensions();
        // Skins are normalized to 64×64; keep scale for any unexpected size.
        let s = if sw >= 128 { 2u32 } else { 1u32 };
        let mut out = RgbaImage::new(out_w, out_h);
        for p in out.pixels_mut() {
            *p = image::Rgba([0, 0, 0, 0]);
        }

        let blit = |out: &mut RgbaImage,
                    dx: i32,
                    dy: i32,
                    sx: u32,
                    sy: u32,
                    tw: u32,
                    th: u32,
                    scale: u32| {
            for y in 0..th * scale {
                for x in 0..tw * scale {
                    let px = dx + x as i32;
                    let py = dy + y as i32;
                    if px < 0 || py < 0 || px as u32 >= out_w || py as u32 >= out_h {
                        continue;
                    }
                    let u = sx * s + (x / scale) * s;
                    let v = sy * s + (y / scale) * s;
                    if u < sw && v < sh {
                        let p = *skin.get_pixel(u, v);
                        if p.0[3] > 10 {
                            out.put_pixel(px as u32, py as u32, p);
                        }
                    }
                }
            }
        };

        let px = 3u32;
        let head_x = ((out_w as i32) - (8 * px as i32)) / 2;
        let head_y = 2i32;
        blit(&mut out, head_x, head_y, 8, 8, 8, 8, px);
        blit(&mut out, head_x, head_y, 40, 8, 8, 8, px);

        let body_x = ((out_w as i32) - (8 * px as i32)) / 2;
        let body_y = head_y + 8 * px as i32;
        blit(&mut out, body_x, body_y, 20, 20, 8, 12, px);

        // Right arm (viewer left): front @ (44,20); left arm @ (36,52) on 64×64
        blit(
            &mut out,
            body_x - 4 * px as i32,
            body_y,
            44,
            20,
            4,
            12,
            px,
        );
        blit(
            &mut out,
            body_x + 8 * px as i32,
            body_y,
            36,
            52,
            4,
            12,
            px,
        );

        let leg_y = body_y + 12 * px as i32;
        blit(&mut out, body_x, leg_y, 4, 20, 4, 12, px);
        blit(
            &mut out,
            body_x + 4 * px as i32,
            leg_y,
            20,
            52,
            4,
            12,
            px,
        );

        out
    }
}

/// Convert any supported skin to 64×64 RGBA for mesh UVs (`SKIN_UV_BASE`).
fn normalize_skin_rgba(img: RgbaImage) -> Result<RgbaImage, String> {
    let (w, h) = img.dimensions();
    match (w, h) {
        (64, 64) => Ok(img),
        (128, 128) => Ok(image::imageops::resize(
            &img,
            64,
            64,
            FilterType::Nearest,
        )),
        (64, 32) => Ok(expand_legacy_64x32(&img)),
        _ => Err(format!(
            "Format de skin invalide: {w}x{h}. Attendu: 64x64, 64x32 ou 128x128 (HD)."
        )),
    }
}

/// Expand classic 64×32 skins to 64×64 and mirror right limbs into left-limb UV slots.
fn expand_legacy_64x32(src: &RgbaImage) -> RgbaImage {
    let mut dst = RgbaImage::new(64, 64);
    for y in 0..32u32 {
        for x in 0..64u32 {
            dst.put_pixel(x, y, *src.get_pixel(x, y));
        }
    }
    // Left leg ← right leg (Minecraft legacy conversion, mirrored faces)
    copy_rect_mirror(src, &mut dst, 4, 16, 20, 48, 4, 4);
    copy_rect_mirror(src, &mut dst, 8, 16, 24, 48, 4, 4);
    copy_rect_mirror(src, &mut dst, 0, 20, 24, 52, 4, 12);
    copy_rect_mirror(src, &mut dst, 4, 20, 20, 52, 4, 12);
    copy_rect_mirror(src, &mut dst, 8, 20, 16, 52, 4, 12);
    copy_rect_mirror(src, &mut dst, 12, 20, 28, 52, 4, 12);
    // Left arm ← right arm
    copy_rect_mirror(src, &mut dst, 44, 16, 36, 48, 4, 4);
    copy_rect_mirror(src, &mut dst, 48, 16, 40, 48, 4, 4);
    copy_rect_mirror(src, &mut dst, 40, 20, 40, 52, 4, 12);
    copy_rect_mirror(src, &mut dst, 44, 20, 36, 52, 4, 12);
    copy_rect_mirror(src, &mut dst, 48, 20, 32, 52, 4, 12);
    copy_rect_mirror(src, &mut dst, 52, 20, 44, 52, 4, 12);
    dst
}

fn copy_rect_mirror(
    src: &RgbaImage,
    dst: &mut RgbaImage,
    sx: u32,
    sy: u32,
    dx: u32,
    dy: u32,
    w: u32,
    h: u32,
) {
    for y in 0..h {
        for x in 0..w {
            let p = *src.get_pixel(sx + x, sy + y);
            dst.put_pixel(dx + (w - 1 - x), dy + y, p);
        }
    }
}

#[derive(Clone, Copy)]
pub enum StevePart {
    Head,
    Body,
    ArmLeft,
    ArmRight,
    LegLeft,
    LegRight,
}

/// Build a Steve-like mesh in model space (feet at origin).
/// UVs are normalized with [`SKIN_UV_BASE`] (64); skins are converted to 64×64 on load.
pub fn build_steve_mesh() -> (Vec<Vertex>, Vec<u32>) {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    // Head 8×8×8 @ (0,0) — front(8,8), back(24,8), right(0,8), left(16,8), top(8,0), bottom(16,0)
    box_mesh(
        &mut vertices,
        &mut indices,
        Vec3::new(0.0, 1.5, 0.0),
        Vec3::new(0.5, 0.5, 0.5),
        part_uvs(0.0, 0.0, 8.0, 8.0, 8.0),
    );
    // Body 8×12×4 @ (16,16)
    box_mesh(
        &mut vertices,
        &mut indices,
        Vec3::new(0.0, 0.9, 0.0),
        Vec3::new(0.5, 0.75, 0.25),
        part_uvs(16.0, 16.0, 8.0, 12.0, 4.0),
    );
    // Right arm (+X) 4×12×4 @ (40,16) — front(44,20)
    box_mesh(
        &mut vertices,
        &mut indices,
        Vec3::new(0.375, 0.9, 0.0),
        Vec3::new(0.25, 0.75, 0.25),
        part_uvs(40.0, 16.0, 4.0, 12.0, 4.0),
    );
    // Left arm (-X) 4×12×4 @ (32,48) — front(36,52); legacy skins mirrored on load
    box_mesh(
        &mut vertices,
        &mut indices,
        Vec3::new(-0.375, 0.9, 0.0),
        Vec3::new(0.25, 0.75, 0.25),
        part_uvs(32.0, 48.0, 4.0, 12.0, 4.0),
    );
    // Right leg (+X) 4×12×4 @ (0,16) — front(4,20)
    box_mesh(
        &mut vertices,
        &mut indices,
        Vec3::new(0.125, 0.375, 0.0),
        Vec3::new(0.25, 0.75, 0.25),
        part_uvs(0.0, 16.0, 4.0, 12.0, 4.0),
    );
    // Left leg (-X) 4×12×4 @ (16,48) — front(20,52)
    box_mesh(
        &mut vertices,
        &mut indices,
        Vec3::new(-0.125, 0.375, 0.0),
        Vec3::new(0.25, 0.75, 0.25),
        part_uvs(16.0, 48.0, 4.0, 12.0, 4.0),
    );

    (vertices, indices)
}

/// Per-face UV rects in skin pixels: (u, v, w, h) with origin at top-left of each face.
#[derive(Clone, Copy)]
struct FaceUvs {
    front: [f32; 4],
    back: [f32; 4],
    right: [f32; 4],
    left: [f32; 4],
    top: [f32; 4],
    bottom: [f32; 4],
}

/// Standard Minecraft cuboid UV layout for width×height×depth texels at (ox, oy).
fn part_uvs(ox: f32, oy: f32, w: f32, h: f32, d: f32) -> FaceUvs {
    FaceUvs {
        top: [ox + d, oy, w, d],
        bottom: [ox + d + w, oy, w, d],
        right: [ox, oy + d, d, h],
        front: [ox + d, oy + d, w, h],
        left: [ox + d + w, oy + d, d, h],
        back: [ox + d + w + d, oy + d, w, h],
    }
}

fn box_mesh(
    vertices: &mut Vec<Vertex>,
    indices: &mut Vec<u32>,
    center: Vec3,
    size: Vec3,
    uvs: FaceUvs,
) {
    let hx = size.x * 0.5;
    let hy = size.y * 0.5;
    let hz = size.z * 0.5;

    // Quads: BL, BR, TR, TL when viewed from outside (front = +Z).
    // Right (+X)
    push_quad(
        vertices,
        indices,
        [
            center + Vec3::new(hx, -hy, hz),
            center + Vec3::new(hx, -hy, -hz),
            center + Vec3::new(hx, hy, -hz),
            center + Vec3::new(hx, hy, hz),
        ],
        Vec3::X,
        uvs.right,
    );
    // Left (-X)
    push_quad(
        vertices,
        indices,
        [
            center + Vec3::new(-hx, -hy, -hz),
            center + Vec3::new(-hx, -hy, hz),
            center + Vec3::new(-hx, hy, hz),
            center + Vec3::new(-hx, hy, -hz),
        ],
        -Vec3::X,
        uvs.left,
    );
    // Top (+Y) — V increases toward +Z (front)
    push_quad(
        vertices,
        indices,
        [
            center + Vec3::new(-hx, hy, hz),
            center + Vec3::new(hx, hy, hz),
            center + Vec3::new(hx, hy, -hz),
            center + Vec3::new(-hx, hy, -hz),
        ],
        Vec3::Y,
        uvs.top,
    );
    // Bottom (-Y) — V increases toward +Z
    push_quad(
        vertices,
        indices,
        [
            center + Vec3::new(-hx, -hy, -hz),
            center + Vec3::new(hx, -hy, -hz),
            center + Vec3::new(hx, -hy, hz),
            center + Vec3::new(-hx, -hy, hz),
        ],
        -Vec3::Y,
        uvs.bottom,
    );
    // Front (+Z)
    push_quad(
        vertices,
        indices,
        [
            center + Vec3::new(hx, -hy, hz),
            center + Vec3::new(-hx, -hy, hz),
            center + Vec3::new(-hx, hy, hz),
            center + Vec3::new(hx, hy, hz),
        ],
        Vec3::Z,
        uvs.front,
    );
    // Back (-Z)
    push_quad(
        vertices,
        indices,
        [
            center + Vec3::new(-hx, -hy, -hz),
            center + Vec3::new(hx, -hy, -hz),
            center + Vec3::new(hx, hy, -hz),
            center + Vec3::new(-hx, hy, -hz),
        ],
        -Vec3::Z,
        uvs.back,
    );
}

fn push_quad(
    vertices: &mut Vec<Vertex>,
    indices: &mut Vec<u32>,
    corners: [Vec3; 4],
    normal: Vec3,
    // [u, v, w, h] in skin pixels (v = top of face)
    rect: [f32; 4],
) {
    let [u0, v0, fw, fh] = rect;
    let u1 = u0 + fw;
    let v1 = v0 + fh;
    let base = vertices.len() as u32;
    // corners: BL, BR, TR, TL — texture V grows downward
    let tex = [
        [u0 / SKIN_UV_BASE, v1 / SKIN_UV_BASE],
        [u1 / SKIN_UV_BASE, v1 / SKIN_UV_BASE],
        [u1 / SKIN_UV_BASE, v0 / SKIN_UV_BASE],
        [u0 / SKIN_UV_BASE, v0 / SKIN_UV_BASE],
    ];
    for i in 0..4 {
        vertices.push(Vertex {
            position: corners[i].to_array(),
            normal: normal.to_array(),
            uv: tex[i],
            ao: 1.0,
            light: 1.0,
            _pad: [0.0, 0.0],
        });
    }
    indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

pub fn player_model_matrix(feet: Vec3, yaw: f32) -> Mat4 {
    Mat4::from_translation(feet) * Mat4::from_rotation_y((-yaw - 90.0).to_radians())
}
