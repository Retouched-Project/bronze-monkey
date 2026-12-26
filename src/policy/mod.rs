// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 ddavef/KinteLiX bronze-monkey

use crate::types::device_type::DeviceType;

pub mod controller;
pub mod game;
pub mod server;

pub use controller::{ControllerPolicy, InputReliability, SessionInputs, Viewport};
pub use game::GamePolicy;
pub use server::ServerPolicy;

/// What an engine does, which its own device's type decides. A game or a
/// controller can also serve, for a session with no server of its own; a
/// server device always serves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActiveRoles {
    server: bool,
    game: bool,
    controller: bool,
}

impl ActiveRoles {
    pub(crate) fn of(device_type: DeviceType, serves: bool) -> Self {
        Self {
            server: serves || device_type == DeviceType::Server,
            game: device_type.is_game(),
            controller: device_type.is_controller(),
        }
    }

    pub fn server(&self) -> bool {
        self.server
    }

    pub fn game(&self) -> bool {
        self.game
    }

    pub fn controller(&self) -> bool {
        self.controller
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_server_device_serves_whatever_it_is_told() {
        for serves in [false, true] {
            let roles = ActiveRoles::of(DeviceType::Server, serves);
            assert!(roles.server());
            assert!(!roles.game() && !roles.controller());
        }
    }

    #[test]
    fn a_game_or_a_controller_serves_only_when_told() {
        for kind in [DeviceType::Unity, DeviceType::Android] {
            assert!(!ActiveRoles::of(kind, false).server());
            assert!(ActiveRoles::of(kind, true).server());
        }
    }

    #[test]
    fn the_type_decides_between_hosting_and_driving() {
        let game = ActiveRoles::of(DeviceType::Flash, true);
        assert!(game.game() && !game.controller());

        let controller = ActiveRoles::of(DeviceType::Palm, true);
        assert!(controller.controller() && !controller.game());
    }
}
