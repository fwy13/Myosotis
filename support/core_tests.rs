//! Run the original game tests and CLI tests without compiling embedded assets.
//! This harness does not test networking, world generation or the complete library.
#![allow(dead_code)]
#[path = "../src/colors.rs"]
mod colors;
#[path = "../src/config.rs"]
mod config;
#[path = "../src/course.rs"]
mod course;
#[path = "../src/games.rs"]
mod games;
#[path = "../src/wire.rs"]
mod wire;
