use bevy::prelude::*;
use std::sync::Arc;
use std::net::{UdpSocket, SocketAddr};
pub mod components;
use components::*;
mod game;
use crate::game::game::GamePlugin;
const WIDTH: f32 = 1200.0;
const HEIGHT: f32 = 600.0;
fn main() {
    App::new().add_plugins(DefaultPlugins)
              .init_state::<AppState>()
              .add_plugins(MainPlugin {})
              .add_plugins(GamePlugin {})
              .run();
}

struct MainPlugin {}
impl Plugin for MainPlugin {
    fn build(&self, app: &mut App) {
        let socket = Arc::new(UdpSocket::bind("0.0.0.0:8080").unwrap());
        socket.set_nonblocking(true).unwrap();
        let home = SocketAddr::from(([0,0,0,0], 8080));
        let player1 = (home, 0);
        let player2 = (home, 0);
        app.insert_resource(Socket { socket, home })
           .insert_resource(PlayerList { player1, player2})
           .add_systems(Startup, setup_menu)
           .add_systems(Update, read_input.run_if(in_state(AppState::Menu)));
    }
}
fn setup_menu(mut commands: Commands,
              mut meshes: ResMut<Assets<Mesh>>,
              mut materials: ResMut<Assets<ColorMaterial>>,       
){
    commands.spawn((
        Camera2d,
        Mesh2d(meshes.add(Rectangle::new(WIDTH, HEIGHT))),
        MeshMaterial2d(materials.add(Color::srgb(0.1,0.1,0.1))),
        Transform::from_xyz(0.0,0.0,0.0),
    ));
    commands.spawn((
        Transform::from_xyz(900.0,0.0,0.0),
        Text::new("Waiting for players"),
        TextLayout::justify(Justify::Center),
        TextColor(Color::srgb(1.,1.,1.)),
        MenuText {},
    ));
}
fn read_input(mut commands: Commands,
              socket: Res<Socket>,
              mut player_list: ResMut<PlayerList>,
              mut next_state: ResMut<NextState<AppState>>,
) {
    next_state.set(AppState::Game);
    let sock = Arc::clone(&socket.socket);
    let mut buf = [0u8;3];
    match sock.recv_from(&mut buf) {
        Ok((len,addr)) => {
            println!("ouch {}",len);
            if buf == [0u8,0u8,1u8] {
                player_list.player1.0 = addr;
            } else if buf == [0u8,1u8,1u8] {
                player_list.player1.0 = addr;
            }
            if player_list.player1.0 != socket.home && player_list.player2.0 != socket.home {
                next_state.set(AppState::Game);
            }
        },
        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
        },
        Err(e) => {
            eprintln!("Error {}", e);
        },
    }
}
