// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 ddavef/KinteLiX bronze-monkey
//
//! Engine configuration
//!
//! Everything a caller tells the engine about itself beyond its own device,
//! which the engine is created with. State the engine keeps for itself, or
//! learns from a peer, is not here and is not the caller's to set.
//!
//! The whole of it should be passed whenever any of it changes.
//! Serving is included because it moves: an app that gains a built in server
//! says so the same way it says anything else.

use crate::policy::ActiveRoles;
use serde::{Deserialize, Serialize};

pub const DEFAULT_MAX_CHUNK_BYTES: u32 = 65535;
const PEER_READ_BUFFER: usize = 98304;
const MAX_CHUNK_CEILING: usize = PEER_READ_BUFFER - 8192;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(default)]
#[cfg_attr(target_arch = "wasm32", serde(rename_all = "camelCase"))]
pub struct EngineConfig {
    /// This can be used for games or controllers with a built-in server.
    /// A server device must always serve, no matter what.
    pub server: bool,

    /// Whether the engine opens game sessions itself once a game acknowledges
    /// the connection. Needs a screen, since it asks for a control scheme.
    pub opens_sessions: bool,
    pub gyroscope: bool,
    pub orientation: bool,
    pub screen_width: i32,
    pub screen_height: i32,

    /// Whether a registry lets devices in without being asked.
    pub approves_registrations: bool,

    /// Whether the caller has an unreliable path it can write to. Leaving this
    /// false means every message comes back framed for a stream, which every
    /// peer accepts. It says nothing about owning a socket: a transport that
    /// relays to one elsewhere still has the path.
    pub datagrams: bool,
    pub max_chunk_bytes: u32,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            server: false,
            opens_sessions: true,
            gyroscope: false,
            orientation: false,
            screen_width: 0,
            screen_height: 0,
            approves_registrations: true,
            datagrams: false,
            max_chunk_bytes: DEFAULT_MAX_CHUNK_BYTES,
        }
    }
}

impl EngineConfig {
    pub(crate) fn viewport(&self) -> Option<crate::policy::Viewport> {
        if self.screen_width > 0 && self.screen_height > 0 {
            Some(crate::policy::Viewport::new(
                self.screen_width,
                self.screen_height,
            ))
        } else {
            None
        }
    }

    pub(crate) fn check(&self, roles: ActiveRoles) -> Result<(), ConfigError> {
        if roles.controller() && self.opens_sessions && self.viewport().is_none() {
            return Err(ConfigError::ScreenRequired);
        }
        if self.max_chunk_bytes == 0 || self.max_chunk_bytes as usize > MAX_CHUNK_CEILING {
            return Err(ConfigError::ChunkSize);
        }
        Ok(())
    }
}

#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigError {
    DeviceIdRequired,
    DeviceTypeRequired,
    ScreenRequired,
    ChunkSize,
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::DeviceIdRequired => write!(
                f,
                "an engine's own device needs an id, since every peer knows it by that"
            ),
            ConfigError::DeviceTypeRequired => write!(
                f,
                "an engine's own device needs a type, since the type decides what the engine \
                 does; where no other fits, a game is Native and a controller is Palm"
            ),
            ConfigError::ScreenRequired => write!(
                f,
                "a controller that opens its own sessions needs a screen to ask for a scheme for"
            ),
            ConfigError::ChunkSize => write!(
                f,
                "a chunk has to hold at least one byte and fit in a message, so 1 to {MAX_CHUNK_CEILING}"
            ),
        }
    }
}

impl std::error::Error for ConfigError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::device_type::DeviceType;

    #[test]
    fn a_screen_is_read_upright_either_way_round() {
        let upright = EngineConfig {
            screen_width: 1080,
            screen_height: 2151,
            ..Default::default()
        };
        let sideways = EngineConfig {
            screen_width: 2151,
            screen_height: 1080,
            ..Default::default()
        };
        assert_eq!(upright.viewport(), sideways.viewport());
    }

    #[test]
    fn a_controller_opening_its_own_sessions_needs_a_screen() {
        let config = EngineConfig {
            opens_sessions: true,
            ..Default::default()
        };
        assert_eq!(
            config.check(ActiveRoles::of(DeviceType::Android, false)),
            Err(ConfigError::ScreenRequired)
        );
    }

    #[test]
    fn a_controller_opening_its_own_needs_nothing_else() {
        let config = EngineConfig {
            opens_sessions: false,
            ..Default::default()
        };
        assert_eq!(
            config.check(ActiveRoles::of(DeviceType::Android, false)),
            Ok(())
        );
    }

    #[test]
    fn a_server_needs_no_screen() {
        let config = EngineConfig {
            server: true,
            ..Default::default()
        };
        assert_eq!(
            config.check(ActiveRoles::of(DeviceType::Server, true)),
            Ok(())
        );
    }
}
