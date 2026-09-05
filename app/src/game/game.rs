use bevy::prelude::*;
use std::sync::Arc;
use crate::components::*;
use rand::random;
pub struct GamePlugin {}
impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Game), setup_game)
            .add_systems(Update, (read_input, ball_direction, ball_move).run_if(in_state(AppState::Game)));
    }
}
#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
#[derive(Component)]
pub struct Player1 {}
#[derive(Component)]
pub struct Player2 {}
#[derive(Component)]
pub struct Ball {
    dir: Vec2,
}
fn setup_game(mut commands: Commands,
              text_query: Query<Entity, With<MenuText>>,
              mut meshes: ResMut<Assets<Mesh>>,
              mut materials: ResMut<Assets<ColorMaterial>>,
) {
    if let Ok(text) = text_query.single() {
        commands.entity(text).despawn();
    }
    commands.spawn((
        Transform::from_xyz(0.,0.,0.),
        Mesh2d(meshes.add(Circle::new(20.0))),
        MeshMaterial2d(materials.add(Color::srgb(1.,1.,1.))),
        Ball { dir: Vec2::new(random::<f32>(), random::<f32>())
                .normalize(),
        },
    ));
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
fn ball_move(mut ball_pos: Query<(&mut Transform, &Ball), With<Ball>>,
             time: Res<Time>,
) {
    if let Ok((mut transform, ball)) = ball_pos.single_mut() {
        transform.translation += Vec3 { x: ball.dir.x, y: ball.dir.y, z: 0.0} * time.delta_secs() * 100.;
    }
}
fn ball_direction(mut ball_pos: Query<(&mut Transform, &mut Ball), With<Ball>>,
             player_1: Query<&Transform, (With<Player1>, Without<Player2>)>,
             player_2: Query<&Transform, With<Player2>>,
             mut player_list: ResMut<PlayerList>,
) {
    if let Ok((mut transform, mut ball)) = ball_pos.single_mut() {
        println!("{:?}", transform.translation);
        if transform.translation.x - 20. <= -600.0 || transform.translation.x  + 20.>= 600.0 {
            if ball.dir.x < 0.0 {
                player_list.player1.1 += 1;
                if player_list.player1.1 == 5 {
                    println!("Player 1 wins");
                    player_list.player1.1 = 0;
                    player_list.player2.1 = 0;
                }
            } else {
                player_list.player2.1 += 1;
                if player_list.player2.1 == 5 {
                    println!("Player 2 wins");
                    player_list.player2.1 = 0;
                    player_list.player2.1 = 0;
                }
            }
            *transform = Transform::from_xyz(0.,0.,0.);
            ball.dir = Vec2::new(random::<f32>(), random::<f32>());
        }
        // pl1 -310, -290; pl2 290, 310
        if transform.translation.x + 20. < -310.
        && transform.translation.x - 20.0 > -290.
        && transform.translation.x + 20. < 290.
        && transform.translation.x - 20. > 310.
        {
            if transform.translation.y + 20. >= 300.0 || transform.translation.y - 20.<= -300.0 {
                ball.dir.y *= -1.;
                return;
            }
        }
        let player: (Vec3, u8) = if transform.translation.x < -10.0 {
            if let Ok(player_transform) = player_1.single() {
                // handle this better?
                (player_transform.translation, 1)
            } else { return; }
        } else {
            if let Ok(player_transform) = player_2.single() {
                (player_transform.translation, 2)
            } else { return; }
        };
        if !(transform.translation.y -20. > player.0.y + 60. 
        || transform.translation.y + 20. < player.0.y - 60.) {
                ball.dir.x *= -1.;
                return;
        }
        if transform.translation.y + 20. >= 300.0 || transform.translation.y - 20.<= -300.0 {
                ball.dir.y *= -1.;
        }

    }
}