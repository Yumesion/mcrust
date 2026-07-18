use crate::block::BlockId;
use crate::chunk::{Chunk, CHUNK_HEIGHT, CHUNK_SIZE};
use crate::net::protocol::*;
use crate::terrain;
use crate::world::{ChunkPos, World};
use glam::Vec3;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

struct ClientConn {
    #[allow(dead_code)]
    id: u32,
    username: String,
    stream: TcpStream,
    pos: Vec3,
    yaw: f32,
    pitch: f32,
    skin: Option<Vec<u8>>,
}

pub struct GameServer {
    world: Arc<Mutex<World>>,
    clients: Arc<Mutex<HashMap<u32, ClientConn>>>,
    next_id: Arc<Mutex<u32>>,
}

impl GameServer {
    pub fn new(seed: u32, world_name: &str) -> Self {
        Self {
            world: Arc::new(Mutex::new(World::new(seed, world_name))),
            clients: Arc::new(Mutex::new(HashMap::new())),
            next_id: Arc::new(Mutex::new(1)),
        }
    }

    pub fn run(&self, bind: &str) -> Result<(), String> {
        let listener = TcpListener::bind(bind).map_err(|e| e.to_string())?;
        listener
            .set_nonblocking(false)
            .map_err(|e| e.to_string())?;
        log::info!("Serveur MC-Rust écoute sur {bind}");

        for stream in listener.incoming() {
            match stream {
                Ok(stream) => {
                    let world = self.world.clone();
                    let clients = self.clients.clone();
                    let next_id = self.next_id.clone();
                    thread::spawn(move || {
                        if let Err(e) = handle_client(stream, world, clients, next_id) {
                            log::warn!("Client déconnecté: {e}");
                        }
                    });
                }
                Err(e) => log::error!("Accept error: {e}"),
            }
        }
        Ok(())
    }
}

fn send_msg(stream: &mut TcpStream, msg: &ServerMessage) -> Result<(), String> {
    let bytes = encode_message(msg)?;
    stream.write_all(&bytes).map_err(|e| e.to_string())
}

fn broadcast(clients: &Mutex<HashMap<u32, ClientConn>>, except: u32, msg: &ServerMessage) {
    let bytes = match encode_message(msg) {
        Ok(b) => b,
        Err(_) => return,
    };
    let mut clients = clients.lock().unwrap();
    let mut dead = Vec::new();
    for (id, c) in clients.iter_mut() {
        if *id == except {
            continue;
        }
        if c.stream.write_all(&bytes).is_err() {
            dead.push(*id);
        }
    }
    for id in dead {
        clients.remove(&id);
    }
}

fn handle_client(
    mut stream: TcpStream,
    world: Arc<Mutex<World>>,
    clients: Arc<Mutex<HashMap<u32, ClientConn>>>,
    next_id: Arc<Mutex<u32>>,
) -> Result<(), String> {
    stream
        .set_read_timeout(Some(Duration::from_millis(100)))
        .ok();
    let peer = stream.peer_addr().map(|a| a.to_string()).unwrap_or_default();
    log::info!("Connexion depuis {peer}");

    let id = {
        let mut n = next_id.lock().unwrap();
        let id = *n;
        *n += 1;
        id
    };

    let seed = world.lock().unwrap().seed;
    let spawn = [8.0_f32, 50.0, 8.0];
    send_msg(
        &mut stream,
        &ServerMessage::Welcome {
            player_id: id,
            seed,
            spawn,
        },
    )?;

    {
        let mut clients_lock = clients.lock().unwrap();
        // Announce existing players
        for (oid, other) in clients_lock.iter() {
            let _ = send_msg(
                &mut stream,
                &ServerMessage::PlayerSpawn {
                    id: *oid,
                    username: other.username.clone(),
                    pos: other.pos.to_array(),
                },
            );
            if let Some(png) = &other.skin {
                let _ = send_msg(
                    &mut stream,
                    &ServerMessage::SkinOf {
                        id: *oid,
                        png: png.clone(),
                    },
                );
            }
        }
        clients_lock.insert(
            id,
            ClientConn {
                id,
                username: format!("Joueur{id}"),
                stream: stream.try_clone().map_err(|e| e.to_string())?,
                pos: Vec3::from_array(spawn),
                yaw: -90.0,
                pitch: 0.0,
                skin: None,
            },
        );
    }

    let mut buffer = Vec::new();
    let mut read_buf = [0u8; 65536];

    loop {
        match stream.read(&mut read_buf) {
            Ok(0) => break,
            Ok(n) => {
                buffer.extend_from_slice(&read_buf[..n]);
                for frame in try_decode_frames(&mut buffer) {
                    let msg: ClientMessage =
                        bincode::deserialize(&frame).map_err(|e| e.to_string())?;
                    process_client_msg(id, msg, &mut stream, &world, &clients)?;
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock || e.kind() == std::io::ErrorKind::TimedOut => {
                continue;
            }
            Err(e) => return Err(e.to_string()),
        }
    }

    clients.lock().unwrap().remove(&id);
    broadcast(
        &clients,
        id,
        &ServerMessage::PlayerDespawn { id },
    );
    Ok(())
}

fn process_client_msg(
    id: u32,
    msg: ClientMessage,
    stream: &mut TcpStream,
    world: &Mutex<World>,
    clients: &Mutex<HashMap<u32, ClientConn>>,
) -> Result<(), String> {
    match msg {
        ClientMessage::Join { username, .. } => {
            if let Some(c) = clients.lock().unwrap().get_mut(&id) {
                c.username = username.clone();
            }
            broadcast(
                clients,
                id,
                &ServerMessage::PlayerSpawn {
                    id,
                    username,
                    pos: clients
                        .lock()
                        .unwrap()
                        .get(&id)
                        .map(|c| c.pos.to_array())
                        .unwrap_or([0.0; 3]),
                },
            );
        }
        ClientMessage::SkinData { png } => {
            if let Some(c) = clients.lock().unwrap().get_mut(&id) {
                c.skin = Some(png.clone());
            }
            broadcast(clients, id, &ServerMessage::SkinOf { id, png });
        }
        ClientMessage::Move { pos, yaw, pitch } => {
            if let Some(c) = clients.lock().unwrap().get_mut(&id) {
                c.pos = Vec3::from_array(pos);
                c.yaw = yaw;
                c.pitch = pitch;
            }
            broadcast(
                clients,
                id,
                &ServerMessage::PlayerMove {
                    id,
                    pos,
                    yaw,
                    pitch,
                },
            );
        }
        ClientMessage::BreakBlock { x, y, z } => {
            {
                let mut w = world.lock().unwrap();
                w.set_block(x, y, z, BlockId::Air);
                w.mark_neighbors_dirty(x, y, z);
            }
            broadcast(
                clients,
                0,
                &ServerMessage::BlockUpdate {
                    x,
                    y,
                    z,
                    block: 0,
                },
            );
        }
        ClientMessage::PlaceBlock { x, y, z, block } => {
            let b = BlockId::from_u16(block);
            {
                let mut w = world.lock().unwrap();
                w.set_block(x, y, z, b);
                w.mark_neighbors_dirty(x, y, z);
            }
            broadcast(
                clients,
                0,
                &ServerMessage::BlockUpdate { x, y, z, block },
            );
        }
        ClientMessage::Chat { text } => {
            let from = clients
                .lock()
                .unwrap()
                .get(&id)
                .map(|c| c.username.clone())
                .unwrap_or_else(|| "?".into());
            broadcast(clients, 0, &ServerMessage::Chat { from, text });
        }
        ClientMessage::RequestChunk { cx, cz } => {
            let pos = ChunkPos { x: cx, z: cz };
            let blocks = {
                let mut w = world.lock().unwrap();
                w.ensure_chunk_sync(pos);
                w.chunks
                    .get(&pos)
                    .map(|c| c.blocks.iter().map(|b| b.as_u16()).collect::<Vec<_>>())
                    .unwrap_or_default()
            };
            send_msg(
                stream,
                &ServerMessage::ChunkData {
                    cx,
                    cz,
                    blocks,
                },
            )?;
        }
        ClientMessage::Stats { health, hunger } => {
            broadcast(
                clients,
                id,
                &ServerMessage::PlayerStats {
                    id,
                    health,
                    hunger,
                },
            );
        }
        ClientMessage::Mobs { mobs } => {
            broadcast(clients, id, &ServerMessage::MobSync { mobs });
        }
        ClientMessage::FurnaceSync { progress, .. } => {
            broadcast(clients, id, &ServerMessage::FurnaceSync { id, progress });
        }
        ClientMessage::EnterDimension { dimension } => {
            let pos = clients
                .lock()
                .unwrap()
                .get(&id)
                .map(|c| c.pos.to_array())
                .unwrap_or([0.0; 3]);
            broadcast(
                clients,
                id,
                &ServerMessage::DimensionChange { id, dimension, pos },
            );
        }
    }
    Ok(())
}

/// Generate a chunk offline (helper for tests / tools)
pub fn gen_chunk_blocks(seed: u32, cx: i32, cz: i32) -> Vec<u16> {
    let mut chunk = Chunk::new(ChunkPos { x: cx, z: cz });
    terrain::generate_chunk(&mut chunk, seed);
    chunk.blocks.iter().map(|b| b.as_u16()).collect()
}

#[allow(dead_code)]
pub fn chunk_volume() -> usize {
    (CHUNK_SIZE * CHUNK_HEIGHT * CHUNK_SIZE) as usize
}
