//! Parse startup options without opening sockets or starting threads.
use crate::{
    games::{Game, GAMES},
    wire,
};
use std::{
    io,
    net::{Ipv4Addr, SocketAddrV4},
};

#[derive(Debug)]
pub struct Config {
    pub addr: SocketAddrV4,
    pub playlist: Vec<Game>,
    pub max: usize,
    pub stats: bool,
    pub peer: Option<SocketAddrV4>,
    pub is_hub: bool,
    pub rp_url: Option<String>,
    pub rp_sha1: String,
}

#[derive(Debug)]
pub enum Command {
    Run(Config),
    Help,
    List,
}

pub const HELP: &str = "myosotis --listen LAN_IP:25565 --game all|color,tnt,... --max-players 50 --peer PEER_IP:25565 --role hub|arena --rp-url URL --rp-sha1 HEX --stats\nmyosotis --list";

pub fn parse(args: impl IntoIterator<Item = String>) -> io::Result<Command> {
    let mut addr = SocketAddrV4::new(Ipv4Addr::LOCALHOST, 25565);
    let mut playlist = GAMES.to_vec();
    let mut max = 50usize;
    let mut stats = false;
    let mut peer: Option<SocketAddrV4> = None;
    let mut is_hub = true;
    let mut rp_url: Option<String> = None;
    let mut rp_sha1 = String::new();
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--list" => return Ok(Command::List),
            "--help" | "-h" => return Ok(Command::Help),
            "--listen" => {
                addr = args
                    .next()
                    .and_then(|s| s.parse().ok())
                    .ok_or_else(wire::invalid)?
            }
            "--max-players" => {
                max = args
                    .next()
                    .and_then(|s| s.parse().ok())
                    .filter(|n| (1..=128).contains(n))
                    .ok_or_else(wire::invalid)?
            }
            "--stats" => stats = true,
            "--peer" => {
                peer = Some(
                    args.next()
                        .and_then(|s| s.parse().ok())
                        .ok_or_else(wire::invalid)?,
                );
            }
            "--role" => {
                let role = args.next().ok_or_else(wire::invalid)?;
                is_hub = match role.as_str() {
                    "hub" => true,
                    "arena" => false,
                    _ => return Err(wire::invalid()),
                };
            }
            "--rp-url" => {
                rp_url = Some(args.next().ok_or_else(wire::invalid)?);
            }
            "--rp-sha1" => {
                rp_sha1 = args.next().ok_or_else(wire::invalid)?;
            }
            "--game" => {
                let s = args.next().ok_or_else(wire::invalid)?;
                if s != "all" {
                    playlist = s
                        .split(',')
                        .map(|k| {
                            GAMES.into_iter().find(|g| g.meta().0 == k).ok_or_else(|| {
                                io::Error::new(
                                    io::ErrorKind::InvalidInput,
                                    format!("Trò không có: {k}"),
                                )
                            })
                        })
                        .collect::<io::Result<Vec<Game>>>()?
                }
            }
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("Tham số không hợp lệ: {arg}"),
                ))
            }
        }
    }
    if !addr.ip().is_private() && !addr.ip().is_loopback() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Chọn IPv4 LAN hoặc loopback",
        ));
    }
    Ok(Command::Run(Config {
        addr,
        playlist,
        max,
        stats,
        peer,
        is_hub,
        rp_url,
        rp_sha1,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn args(values: &[&str]) -> io::Result<Command> {
        parse(values.iter().map(|value| value.to_string()))
    }
    #[test]
    fn defaults_are_preserved() {
        let Command::Run(config) = args(&[]).unwrap() else {
            panic!("expected Run")
        };
        assert_eq!(config.addr.to_string(), "127.0.0.1:25565");
        assert_eq!(config.max, 50);
        assert_eq!(config.playlist, GAMES);
        assert!(config.is_hub);
        assert!(!config.stats);
    }
    #[test]
    fn parses_existing_arena_and_resource_pack_options() {
        let Command::Run(config) = args(&[
            "--listen",
            "192.168.1.13:25566",
            "--game",
            "rally,tnt",
            "--max-players",
            "128",
            "--role",
            "arena",
            "--peer",
            "192.168.1.12:25565",
            "--rp-url",
            "https://example.test/pack.zip",
            "--rp-sha1",
            "abc",
            "--stats",
        ])
        .unwrap() else {
            panic!("expected Run")
        };
        assert_eq!(config.playlist, vec![Game::Rally, Game::Tnt]);
        assert_eq!(config.max, 128);
        assert!(!config.is_hub);
        assert!(config.stats);
        assert!(config.peer.is_some());
        assert_eq!(config.rp_sha1, "abc");
    }
    #[test]
    fn rejects_bad_arguments() {
        for input in [
            vec!["--max-players", "0"],
            vec!["--max-players", "129"],
            vec!["--listen", "8.8.8.8:25565"],
            vec!["--listen"],
            vec!["--role", "other"],
            vec!["--game", "unknown"],
            vec!["--game", ""],
            vec!["--other"],
        ] {
            assert!(args(&input).is_err(), "{input:?}");
        }
    }
    #[test]
    fn informational_commands_do_not_start_a_server() {
        assert!(matches!(args(&["--help"]).unwrap(), Command::Help));
        assert!(matches!(args(&["--list"]).unwrap(), Command::List));
    }
}
