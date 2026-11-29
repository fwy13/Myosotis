use myosotis::{
    config::{self, Command},
    games::GAMES,
    server,
};
use std::{env, io};

fn main() -> io::Result<()> {
    match config::parse(env::args().skip(1))? {
        Command::Run(config) => server::run(config),
        Command::Help => {
            println!("{}", config::HELP);
            Ok(())
        }
        Command::List => {
            for game in GAMES {
                let (key, name, rules) = game.meta();
                println!("{key:10} {name} — {rules}");
            }
            Ok(())
        }
    }
}
