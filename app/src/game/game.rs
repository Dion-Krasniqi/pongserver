use bevy::prelude::*;
use std::sync::Arc;
use crate::components::*;
pub struct GamePlugin {}
impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Game), setup_game)
            .add_systems(Update, read_input.run_if(in_state(AppState::Game)));
    }
}
#[derive(Component)]
pub struct Player1 {}
#[derive(Component)]
pub struct Player2 {}
fn setup_game(mut commands: Commands,
              text_query: Query<Entity, With<MenuText>>,
              mut meshes: ResMut<Assets<Mesh>>,
              mut materials: ResMut<Assets<ColorMaterial>>,
) {
    if let Ok(text) = text_query.single() {
        commands.entity(text).despawn();
    }
    commands.spawn((
        Transform::from_xyz(-300.0, 0.0, 0.0),
        Mesh2d(meshes.add(Rectangle::new(20.0, 120.0))),
        MeshMaterial2d(materials.add(Color::srgb(1.,1.,1.))),
        Player1 {},
    ));
    commands.spawn((
        Transform::from_xyz(300.0, 0.0, 0.0),
        Mesh2d(meshes.add(Rectangle::new(20.0, 120.0))),
        MeshMaterial2d(materials.add(Color::srgb(1., 1., 1.))),
        Player2 {},
    ));
}
fn read_input(mut commands: Commands,
              player_list: Res<PlayerList>,
              socket: Res<Socket>,
              mut player_query1: Query<&mut Transform, (With<Player1>, Without<Player2>)>,
              mut player_query2: Query<&mut Transform, With<Player2>>,
) {
    let socket = Arc::clone(&socket.socket);
    let mut buf = [0u8;3];
    match socket.recv_from(&mut buf) {
        Ok((len, addr)) => {
            if buf == [0u8;3] { return; }
            match addr {
                val if val == player_list.player1.0 => {
                    if let Ok(mut player) = player_query1.single_mut() {
                        match buf {
                            [0u8,0u8,1u8] => {
                                player.translation.y += 5.0;
                            },
                            [0u8,1u8,1u8] => {
                                player.translation.y -= 5.0;
                            },
                            _ => {},
                        }
                                
                    }
                },
                val if val == player_list.player2.0 => {
                    if let Ok(mut player) = player_query2.single_mut() {
                        match buf {
                            [0u8,0u8,1u8] => {
                                player.translation.y += 5.0;
                            },
                            [0u8,1u8,1u8] => {
                                player.translation.y -= 5.0;
                            },
                            _ => {},
                        }
                                
                    }
                },
                _ => {},
            }
        },
        // Error handling
        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
        },
        Err(e) => {
            eprintln!("Error {}", e);
        },
    }
}