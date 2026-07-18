use crate::net::protocol::*;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;

pub struct NetClient {
    pub player_id: Option<u32>,
    pub seed: Option<u32>,
    pub spawn: Option<[f32; 3]>,
    tx: Option<Sender<ClientMessage>>,
    rx: Receiver<ServerMessage>,
    connected: bool,
}

impl NetClient {
    pub fn connect(addr: &str) -> Result<Self, String> {
        let mut stream = TcpStream::connect(addr).map_err(|e| e.to_string())?;
        stream
            .set_nodelay(true)
            .map_err(|e| e.to_string())?;
        let mut stream_read = stream.try_clone().map_err(|e| e.to_string())?;

        let (out_tx, out_rx) = mpsc::channel::<ClientMessage>();
        let (in_tx, in_rx) = mpsc::channel::<ServerMessage>();

        // Writer thread
        thread::spawn(move || {
            while let Ok(msg) = out_rx.recv() {
                if let Ok(bytes) = encode_message(&msg) {
                    if stream.write_all(&bytes).is_err() {
                        break;
                    }
                }
            }
        });

        // Reader thread
        thread::spawn(move || {
            let mut buffer = Vec::new();
            let mut read_buf = [0u8; 65536];
            stream_read
                .set_read_timeout(Some(Duration::from_millis(50)))
                .ok();
            loop {
                match stream_read.read(&mut read_buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        buffer.extend_from_slice(&read_buf[..n]);
                        for frame in try_decode_frames(&mut buffer) {
                            if let Ok(msg) = bincode::deserialize::<ServerMessage>(&frame) {
                                let _ = in_tx.send(msg);
                            }
                        }
                    }
                    Err(e)
                        if e.kind() == std::io::ErrorKind::WouldBlock
                            || e.kind() == std::io::ErrorKind::TimedOut =>
                    {
                        continue;
                    }
                    Err(_) => break,
                }
            }
        });

        Ok(Self {
            player_id: None,
            seed: None,
            spawn: None,
            tx: Some(out_tx),
            rx: in_rx,
            connected: true,
        })
    }

    pub fn send(&self, msg: ClientMessage) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(msg);
        }
    }

    pub fn poll(&mut self) -> Vec<ServerMessage> {
        let mut msgs = Vec::new();
        while let Ok(msg) = self.rx.try_recv() {
            if let ServerMessage::Welcome {
                player_id,
                seed,
                spawn,
            } = &msg
            {
                self.player_id = Some(*player_id);
                self.seed = Some(*seed);
                self.spawn = Some(*spawn);
            }
            msgs.push(msg);
        }
        msgs
    }

    pub fn is_connected(&self) -> bool {
        self.connected
    }
}
