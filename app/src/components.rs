use bevy::prelude::*;
use std::sync::Arc;
use std::net::{UdpSocket, SocketAddr};
#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum AppState {
    #[default]
    Menu,
    Game,
}
#[derive(Resource)]
pub struct Socket {
    pub socket: Arc<UdpSocket>,
    pub home: SocketAddr,
}
#[derive(Resource)]
pub struct PlayerList {
    pub player1: (SocketAddr, u8),
    pub player2: (SocketAddr, u8),
}
#[derive(Component)] 
pub struct MenuText {}
