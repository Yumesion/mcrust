use crate::block::BlockId;
use crate::item::ItemStack;
use glam::Vec3;
use serde::{Deserialize, Serialize};

pub const DEFAULT_PORT: u16 = 25566;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ClientMessage {
    Join { username: String, skin_hash: [u8; 32] },
    SkinData { png: Vec<u8> },
    Move { pos: [f32; 3], yaw: f32, pitch: f32 },
    BreakBlock { x: i32, y: i32, z: i32 },
    PlaceBlock { x: i32, y: i32, z: i32, block: u16 },
    Chat { text: String },
    RequestChunk { cx: i32, cz: i32 },
    /// HP / faim pour sync multi
    Stats { health: f32, hunger: f32 },
    /// Snapshot mobs (kind_id, pos, yaw)
    Mobs { mobs: Vec<(u8, [f32; 3], f32)> },
    /// Sync fourneau (progression + items, 0=air)
    FurnaceSync {
        progress: f32,
        input: u16,
        fuel: u16,
        output: u16,
    },
    /// Le joueur local change de dimension (0 overworld, 1 nether, 2 end)
    EnterDimension { dimension: u8 },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ServerMessage {
    Welcome {
        player_id: u32,
        seed: u32,
        spawn: [f32; 3],
    },
    ChunkData {
        cx: i32,
        cz: i32,
        blocks: Vec<u16>,
    },
    BlockUpdate {
        x: i32,
        y: i32,
        z: i32,
        block: u16,
    },
    PlayerSpawn {
        id: u32,
        username: String,
        pos: [f32; 3],
    },
    PlayerMove {
        id: u32,
        pos: [f32; 3],
        yaw: f32,
        pitch: f32,
    },
    PlayerDespawn {
        id: u32,
    },
    Chat {
        from: String,
        text: String,
    },
    SkinOf {
        id: u32,
        png: Vec<u8>,
    },
    /// Sync mobs (positions simplifiées)
    MobSync {
        mobs: Vec<(u8, [f32; 3], f32)>,
    },
    /// Sync inventaire distant (HP)
    PlayerStats {
        id: u32,
        health: f32,
        hunger: f32,
    },
    /// Progression fourneau d'un joueur distant (simplifiée)
    FurnaceSync {
        id: u32,
        progress: f32,
    },
    /// Un joueur distant a changé de dimension
    DimensionChange {
        id: u32,
        dimension: u8,
        pos: [f32; 3],
    },
}

#[derive(Clone, Debug)]
pub struct RemotePlayer {
    pub id: u32,
    pub username: String,
    pub position: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub skin_png: Option<Vec<u8>>,
    pub health: f32,
    pub hunger: f32,
}

pub fn encode_message<T: Serialize>(msg: &T) -> Result<Vec<u8>, String> {
    let payload = bincode::serialize(msg).map_err(|e| e.to_string())?;
    let mut out = (payload.len() as u32).to_le_bytes().to_vec();
    out.extend(payload);
    Ok(out)
}

pub fn try_decode_frames(buffer: &mut Vec<u8>) -> Vec<Vec<u8>> {
    let mut frames = Vec::new();
    loop {
        if buffer.len() < 4 {
            break;
        }
        let len = u32::from_le_bytes([buffer[0], buffer[1], buffer[2], buffer[3]]) as usize;
        if buffer.len() < 4 + len {
            break;
        }
        frames.push(buffer[4..4 + len].to_vec());
        buffer.drain(..4 + len);
    }
    frames
}

pub fn block_to_u16(b: BlockId) -> u16 {
    b.as_u16()
}

pub fn u16_to_block(v: u16) -> BlockId {
    BlockId::from_u16(v)
}

#[allow(dead_code)]
pub fn stack_placeholder() -> ItemStack {
    ItemStack::empty()
}
