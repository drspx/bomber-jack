//! Online play: CLI shortcuts, session start/teardown, the authoritative server and the
//! rendering client.

pub mod client;
pub mod server;

use std::net::{IpAddr, SocketAddr};

use bevy::prelude::*;

use crate::gameplay::lobby::MySlot;
use crate::gameplay::player::{Human, KEY_BINDINGS, Player};
use crate::gameplay::{AppState, Autopilot, Role, Seat, Seats};
use crate::shared::*;

#[derive(Clone, Debug, PartialEq)]
pub enum NetMode {
    /// Start at the main menu.
    Menu,
    /// Straight to a local (shared keyboard + bots) lobby.
    Local,
    /// Straight to hosting a lobby on this UDP port.
    Server { port: u16 },
    /// Straight to joining a server.
    Client { addr: SocketAddr },
}

/// Command-line shortcuts that skip the menu, plus test aids.
#[derive(Resource, Clone, Debug, PartialEq)]
pub struct Launch {
    pub mode: NetMode,
    /// A bot plays this window's seat and readies up on its own.
    pub autopilot: bool,
    /// Host/local only: override the lobby's round length and wins needed.
    pub round_secs: Option<u16>,
    pub wins: Option<u8>,
}

impl Launch {
    pub const USAGE: &str = "usage: bomber-jack [--local | --server [port] | --client <ip[:port]>] \
         [--autopilot] [--round-secs N] [--wins N]";

    /// Parse the CLI arguments (without the program name).
    pub fn from_args(args: &[String]) -> Result<Self, String> {
        let mut args = args.iter().map(String::as_str).peekable();
        let mode = match args.peek().copied() {
            Some("--local") => {
                args.next();
                NetMode::Local
            }
            Some("--server") => {
                args.next();
                let port = match args.next_if(|a| !a.starts_with("--")) {
                    Some(p) => p.parse().map_err(|_| format!("bad port `{p}`"))?,
                    None => DEFAULT_PORT,
                };
                NetMode::Server { port }
            }
            Some("--client") => {
                args.next();
                let a = args.next().ok_or("--client needs an address")?;
                NetMode::Client {
                    addr: parse_addr(a)?,
                }
            }
            _ => NetMode::Menu,
        };
        let mut launch = Launch {
            mode,
            autopilot: false,
            round_secs: None,
            wins: None,
        };
        while let Some(arg) = args.next() {
            let mut value = |name: &str| args.next().ok_or(format!("{name} needs a value"));
            match arg {
                "--autopilot" => launch.autopilot = true,
                "--round-secs" => {
                    let v = value(arg)?;
                    launch.round_secs = Some(
                        v.parse()
                            .ok()
                            .filter(|&s| s >= 10)
                            .ok_or(format!("bad round length `{v}`"))?,
                    );
                }
                "--wins" => {
                    let v = value(arg)?;
                    launch.wins = Some(
                        v.parse()
                            .ok()
                            .filter(|&w| w >= 1)
                            .ok_or(format!("bad win count `{v}`"))?,
                    );
                }
                other => return Err(format!("unexpected argument `{other}`")),
            }
        }
        let hosting = matches!(launch.mode, NetMode::Local | NetMode::Server { .. });
        if (launch.round_secs.is_some() || launch.wins.is_some()) && !hosting {
            return Err("--round-secs/--wins need --local or --server".into());
        }
        if launch.autopilot && launch.mode == NetMode::Menu {
            return Err("--autopilot needs --local, --server or --client".into());
        }
        Ok(launch)
    }
}

/// `ip:port`, or a bare IP on the default port.
pub fn parse_addr(a: &str) -> Result<SocketAddr, String> {
    a.parse::<SocketAddr>()
        .or_else(|_| {
            a.parse::<IpAddr>()
                .map(|ip| SocketAddr::new(ip, DEFAULT_PORT))
        })
        .map_err(|_| format!("bad address `{a}` (expected ip:port)"))
}

/// One-line status shown on the main menu (errors, "connecting…").
#[derive(Resource, Default)]
pub struct MenuStatus(pub String);

/// Short description of the current session for the window title.
#[derive(Resource, Default)]
pub struct SessionLabel(pub String);

pub struct NetworkPlugin(pub Launch);

impl Plugin for NetworkPlugin {
    fn build(&self, app: &mut App) {
        let launch = self.0.clone();
        if let Some(secs) = launch.round_secs {
            app.world_mut().resource_mut::<MatchSettings>().round_secs = secs;
        }
        if let Some(wins) = launch.wins {
            app.world_mut().resource_mut::<MatchSettings>().wins_needed = wins;
        }
        app.insert_resource(Autopilot(launch.autopilot))
            .insert_resource(launch)
            .init_resource::<MenuStatus>()
            .init_resource::<SessionLabel>()
            .add_plugins((server::ServerPlugin, client::ClientPlugin))
            .add_systems(
                OnEnter(AppState::Menu),
                (
                    server::stop,
                    client::stop,
                    reset_session,
                    launch_shortcut.run_if(run_once),
                )
                    .chain(),
            )
            .add_systems(Update, update_title);
    }
}

/// Start a local game: both shared-keyboard players, bots for the rest.
pub fn start_local(commands: &mut Commands) {
    commands.insert_resource(Role::Local);
    commands.insert_resource(Seats(vec![
        Seat::Human(KEY_BINDINGS[0]),
        Seat::Human(KEY_BINDINGS[1]),
    ]));
    commands.insert_resource(MySlot(Some(0)));
    commands.insert_resource(SessionLabel("local game".into()));
    commands.set_state(AppState::Lobby);
}

fn launch_shortcut(
    mut commands: Commands,
    launch: Res<Launch>,
    mut status: ResMut<MenuStatus>,
    mut exit: MessageWriter<AppExit>,
) {
    let result = match launch.mode {
        NetMode::Menu => Ok(()),
        NetMode::Local => {
            start_local(&mut commands);
            Ok(())
        }
        NetMode::Server { port } => server::start(&mut commands, port),
        NetMode::Client { addr } => client::connect(&mut commands, addr, launch.autopilot),
    };
    if let Err(e) = result {
        error!("{e}");
        status.0 = e;
        exit.write(AppExit::from_code(1));
    }
}

/// Back at the menu: no session, no leftover keyboard controllers.
fn reset_session(
    mut commands: Commands,
    mut role: ResMut<Role>,
    mut slot: ResMut<MySlot>,
    mut label: ResMut<SessionLabel>,
    controllers: Query<Entity, (With<Human>, Without<Player>)>,
) {
    *role = Role::Local;
    slot.0 = None;
    label.0.clear();
    for e in &controllers {
        commands.entity(e).despawn();
    }
}

fn update_title(
    label: Res<SessionLabel>,
    slot: Res<MySlot>,
    role: Res<Role>,
    autopilot: Res<Autopilot>,
    mut windows: Query<&mut Window>,
) {
    let title = if label.0.is_empty() {
        "Bomber Jack".to_string()
    } else {
        let me = match (*role, slot.0) {
            (Role::Local, _) if autopilot.0 => " · P1 autopilot · P2 WASD/LShift/Tab".to_string(),
            (Role::Local, _) => " · P1 Arrows/Space/Enter · P2 WASD/LShift/Tab".to_string(),
            (_, Some(s)) if autopilot.0 => format!(" · P{} autopilot", s + 1),
            (_, Some(s)) => format!(" · P{} Arrows/Space/Enter", s + 1),
            (_, None) => String::new(),
        };
        format!("Bomber Jack — {}{me}", label.0)
    };
    for mut w in &mut windows {
        if w.title != title {
            w.title = title.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &str) -> Result<Launch, String> {
        let args: Vec<String> = args.split_whitespace().map(String::from).collect();
        Launch::from_args(&args)
    }

    fn mode(args: &str) -> NetMode {
        parse(args).unwrap().mode
    }

    #[test]
    fn cli_modes() {
        assert_eq!(mode(""), NetMode::Menu);
        assert_eq!(mode("--local"), NetMode::Local);
        assert_eq!(mode("--server"), NetMode::Server { port: DEFAULT_PORT });
        assert_eq!(mode("--server 6000"), NetMode::Server { port: 6000 });
        let addr = "127.0.0.1:6000".parse().unwrap();
        assert_eq!(mode("--client 127.0.0.1:6000"), NetMode::Client { addr });
        let l = parse("--client 127.0.0.1 --autopilot").unwrap();
        assert_eq!(
            l.mode,
            NetMode::Client {
                addr: SocketAddr::new([127, 0, 0, 1].into(), DEFAULT_PORT)
            }
        );
        assert!(l.autopilot);
        let l = parse("--server 6000 --autopilot --round-secs 60 --wins 2").unwrap();
        assert_eq!(
            (l.autopilot, l.round_secs, l.wins),
            (true, Some(60), Some(2))
        );
        for bad in [
            "--client",
            "--client nowhere",
            "--server 99999",
            "--bogus",
            "--server 1 2",
            "--autopilot",
            "--client 127.0.0.1 --wins 2",
            "--local --round-secs",
            "--local --round-secs 5",
            "--local --wins 0",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }
}
