//! Online play: CLI mode selection, the authoritative server and the rendering client.

pub mod client;
pub mod server;

use std::net::{IpAddr, SocketAddr};

use bevy::prelude::*;

use crate::shared::DEFAULT_PORT;

#[derive(Clone, Debug, PartialEq)]
pub enum NetMode {
    /// No networking: shared-keyboard players plus bots.
    Local,
    Server {
        port: u16,
    },
    Client {
        addr: SocketAddr,
        /// Test aid: a local bot drives this client's player through the network.
        autopilot: bool,
    },
}

impl NetMode {
    pub const USAGE: &str =
        "usage: atomic_bomber_rust [--server [port]] [--client <ip[:port]> [--autopilot]]";

    /// Parse the CLI arguments (without the program name).
    pub fn from_args(args: &[String]) -> Result<Self, String> {
        let mut args = args.iter().map(String::as_str).peekable();
        let mode = match args.next() {
            None => return Ok(NetMode::Local),
            Some("--server") => {
                let port = match args.next_if(|a| !a.starts_with("--")) {
                    Some(p) => p.parse().map_err(|_| format!("bad port `{p}`"))?,
                    None => DEFAULT_PORT,
                };
                NetMode::Server { port }
            }
            Some("--client") => {
                let a = args.next().ok_or("--client needs an address")?;
                let addr = a
                    .parse::<SocketAddr>()
                    .or_else(|_| {
                        a.parse::<IpAddr>()
                            .map(|ip| SocketAddr::new(ip, DEFAULT_PORT))
                    })
                    .map_err(|_| format!("bad address `{a}` (expected ip:port)"))?;
                let autopilot = args.next_if_eq(&"--autopilot").is_some();
                NetMode::Client { addr, autopilot }
            }
            Some(other) => return Err(format!("unknown argument `{other}`")),
        };
        match args.next() {
            Some(extra) => Err(format!("unexpected argument `{extra}`")),
            None => Ok(mode),
        }
    }

    pub fn window_title(&self) -> String {
        match self {
            NetMode::Local => {
                "Atomic Bomber — P1: Arrows/Space/Enter · P2: WASD/LShift/Tab · R reset".into()
            }
            NetMode::Server { port } => format!("Atomic Bomber — server :{port} · R reset"),
            NetMode::Client { addr, .. } => {
                format!("Atomic Bomber — client of {addr} (connecting)")
            }
        }
    }
}

pub struct NetworkPlugin(pub NetMode);

impl Plugin for NetworkPlugin {
    fn build(&self, app: &mut App) {
        match self.0 {
            NetMode::Local => {}
            NetMode::Server { port } => server::build(app, port),
            NetMode::Client { addr, autopilot } => client::build(app, addr, autopilot),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &str) -> Result<NetMode, String> {
        let args: Vec<String> = args.split_whitespace().map(String::from).collect();
        NetMode::from_args(&args)
    }

    #[test]
    fn cli_modes() {
        assert_eq!(parse(""), Ok(NetMode::Local));
        assert_eq!(
            parse("--server"),
            Ok(NetMode::Server { port: DEFAULT_PORT })
        );
        assert_eq!(parse("--server 6000"), Ok(NetMode::Server { port: 6000 }));
        let addr = "127.0.0.1:6000".parse().unwrap();
        assert_eq!(
            parse("--client 127.0.0.1:6000"),
            Ok(NetMode::Client {
                addr,
                autopilot: false
            })
        );
        assert_eq!(
            parse("--client 127.0.0.1 --autopilot"),
            Ok(NetMode::Client {
                addr: SocketAddr::new([127, 0, 0, 1].into(), DEFAULT_PORT),
                autopilot: true
            })
        );
        for bad in [
            "--client",
            "--client nowhere",
            "--server 99999",
            "--bogus",
            "--server 1 2",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }
}
