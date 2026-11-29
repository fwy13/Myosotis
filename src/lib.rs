//! Myosotis: game rules, protocol codecs and server runtime.
mod arena;
mod colors;
pub mod config;
mod course;
pub mod games;
mod layout;
#[cfg(not(feature = "prebaked"))]
mod mapgen;
#[allow(dead_code)]
mod materials;
mod menu;
mod net;
pub mod server;
mod session;
pub mod wire;
mod world;
