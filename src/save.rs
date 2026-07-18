use crate::chunk::Chunk;
use crate::inventory::Inventory;
use crate::world::{ChunkPos, World};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize)]
pub struct WorldMeta {
    pub name: String,
    pub seed: u32,
    pub spawn: [f32; 3],
    pub player_pos: [f32; 3],
    pub player_yaw: f32,
    pub player_pitch: f32,
    pub health: f32,
    pub hunger: f32,
    pub inventory: Inventory,
    pub flying: bool,
}

pub fn worlds_dir() -> PathBuf {
    let dir = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("mc-rust")
        .join("worlds");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn world_path(name: &str) -> PathBuf {
    worlds_dir().join(name)
}

pub fn save_world(world: &World, meta: &WorldMeta) -> Result<(), String> {
    let dir = world_path(&meta.name);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let meta_path = dir.join("meta.json");
    let json = serde_json::to_string_pretty(meta).map_err(|e| e.to_string())?;
    fs::write(meta_path, json).map_err(|e| e.to_string())?;

    // Coffres
    let chests: Vec<((i32, i32, i32), Vec<crate::item::ItemStack>)> =
        world.chests.iter().map(|(k, v)| (*k, v.clone())).collect();
    let chests_json = serde_json::to_string(&chests).map_err(|e| e.to_string())?;
    fs::write(dir.join("chests.json"), chests_json).map_err(|e| e.to_string())?;

    let chunks_dir = dir.join("chunks");
    fs::create_dir_all(&chunks_dir).map_err(|e| e.to_string())?;

    for chunk in world.chunks.values().filter(|c| c.modified) {
        let name = format!("c_{}_{}.bin", chunk.pos.x, chunk.pos.z);
        let bytes = bincode::serialize(chunk).map_err(|e| e.to_string())?;
        fs::write(chunks_dir.join(name), bytes).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn load_world(name: &str) -> Result<(World, WorldMeta), String> {
    let dir = world_path(name);
    let meta_path = dir.join("meta.json");
    let text = fs::read_to_string(&meta_path).map_err(|e| e.to_string())?;
    let meta: WorldMeta = serde_json::from_str(&text).map_err(|e| e.to_string())?;

    let mut world = World::new(meta.seed, meta.name.clone());
    let chunks_dir = dir.join("chunks");
    if chunks_dir.is_dir() {
        for entry in fs::read_dir(&chunks_dir).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("bin") {
                let bytes = fs::read(&path).map_err(|e| e.to_string())?;
                let mut chunk: Chunk = bincode::deserialize(&bytes).map_err(|e| e.to_string())?;
                chunk.dirty = true;
                chunk.modified = true;
                world.chunks.insert(chunk.pos, chunk);
            }
        }
    }
    let chests_path = dir.join("chests.json");
    if chests_path.exists() {
        if let Ok(text) = fs::read_to_string(&chests_path) {
            if let Ok(chests) =
                serde_json::from_str::<Vec<((i32, i32, i32), Vec<crate::item::ItemStack>)>>(&text)
            {
                for (k, v) in chests {
                    world.chests.insert(k, v);
                }
            }
        }
    }
    Ok((world, meta))
}

pub fn list_worlds() -> Vec<String> {
    let dir = worlds_dir();
    let mut names = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            if entry.path().join("meta.json").exists() {
                if let Some(name) = entry.file_name().to_str() {
                    names.push(name.to_string());
                }
            }
        }
    }
    names.sort();
    names
}

pub fn delete_world(name: &str) -> Result<(), String> {
    let dir = world_path(name);
    if dir.exists() {
        fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn default_meta(name: &str, seed: u32, spawn: Vec3) -> WorldMeta {
    WorldMeta {
        name: name.into(),
        seed,
        spawn: spawn.to_array(),
        player_pos: spawn.to_array(),
        player_yaw: -90.0,
        player_pitch: 0.0,
        health: 20.0,
        hunger: 20.0,
        inventory: Inventory::default(),
        flying: false,
    }
}

pub fn ensure_data_dir() -> PathBuf {
    let dir = Path::new("data");
    let _ = fs::create_dir_all(dir.join("mods"));
    if !dir.join("recipes.json").exists() {
        let _ = fs::write(
            dir.join("recipes.json"),
            "[]\n",
        );
    }
    // Example mod pack stub for Phase 5
    let example = dir.join("mods").join("example_mod.json");
    if !example.exists() {
        let _ = fs::write(
            example,
            r#"{
  "meta": {
    "id": "example",
    "name": "Exemple Mod Pack",
    "version": "0.1.0",
    "description": "Pack JSON d'exemple. Remplacez / étendez pour porter des mods Java."
  },
  "items": {},
  "blocks": {},
  "recipes": []
}
"#,
        );
    }
    dir.to_path_buf()
}

pub fn chunk_filename(pos: ChunkPos) -> String {
    format!("c_{}_{}.bin", pos.x, pos.z)
}
