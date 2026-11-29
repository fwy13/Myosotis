//! Messages and shared state between the connection and arena threads.
use crate::wire::Pos;
use std::{
    net::TcpStream,
    sync::{mpsc::SyncSender, Arc, Mutex},
};

pub type Shared = Arc<[u8]>;
pub struct Inbox {
    pub pos: Pos,
    pub punch: bool,
    pub dirty: bool,
    pub ready: bool,
    pub ack: i32,
}
pub struct Guest {
    pub name: String,
    pub uuid: [u8; 16],
    pub out: SyncSender<Shared>,
    pub input: Arc<Mutex<Inbox>>,
    pub socket: TcpStream,
}
pub enum Event {
    Join(i32, Guest),
    Leave(i32),
    Chat(i32, String),
    Command(i32, String),
    MenuClick(i32, i16),
    MenuClose(i32),
}
pub const LOBBY: Pos = Pos {
    x: 21.5,
    y: 78.,
    z: 0.5,
    yaw: 90.,
    pitch: 12.,
};
