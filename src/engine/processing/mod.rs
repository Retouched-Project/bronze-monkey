// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 ddavef/KinteLiX bronze-monkey

mod batching;
mod builders;
mod commands;
mod incoming;
mod pacing;
mod rpc;
mod schemes;
mod server_ops;
mod time;

use crate::codec::externals::bm_registry_info::BMRegistryInfo;
use crate::codec::externals::bm_reliability::BMReliability;
use crate::codec::messages::bm_encoding::Value;
use crate::config::{ConfigError, EngineConfig};
use crate::devices::device_core::DeviceCore;
use crate::engine::device_registry::DeviceRegistry;
use crate::engine::events::{Event, ProcessOutput};
use crate::engine::state::EngineState;
use crate::policy::{ActiveRoles, ControllerPolicy, GamePolicy, ServerPolicy, SessionInputs};
use crate::types::channel_type::ChannelType;
use crate::types::device_type::DeviceType;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct ReceivedInvoke {
    pub method: String,
    pub return_method: Option<String>,
    pub params: Vec<Value>,
}

pub(crate) struct RpcContext<'a> {
    pub engine: &'a mut Engine,
    pub inv: &'a ReceivedInvoke,
    pub sender_id: Option<&'a str>,
    pub out: &'a mut ProcessOutput,
}

impl<'a> RpcContext<'a> {
    pub fn sender(&self) -> String {
        self.sender_id.unwrap_or_default().to_string()
    }

    pub fn param_str(&self, idx: usize) -> String {
        self.engine
            .param_string(&self.inv.params, idx)
            .unwrap_or_default()
    }

    pub fn param_i32(&self, idx: usize) -> Option<i32> {
        self.engine.param_i32(&self.inv.params, idx)
    }

    pub fn push_event(&mut self, event: Event) {
        self.out.events.push(event);
    }
}

pub(crate) type RpcHandler = fn(&mut RpcContext);

#[derive(Debug, Clone)]
pub struct Engine {
    pub(crate) state: EngineState,
    pub(crate) roles: ActiveRoles,
    pub(crate) datagrams: bool,
    pub(crate) input_paths: HashMap<String, bool>,
    pub(crate) clock_ms: Option<u64>,
    pub(crate) ping_at: HashMap<String, u64>,
    pub(crate) sensor_pacing: pacing::SensorPacing,
    pub(crate) touch: batching::TouchBatch,
    pub(crate) schemes: schemes::SchemeLibrary,
    pub(crate) max_chunk_bytes: usize,
    bound_continuations: HashMap<String, RpcHandler>,
    pub server_policy: ServerPolicy,
    pub game_policy: GamePolicy,
    pub controller_policy: ControllerPolicy,
}

impl Engine {
    /// An engine for one device, which does what that device's type does: a
    /// game hosts, a controller drives, a server serves.
    ///
    /// The device needs an id and a type other than `Any`. Where no other type
    /// fits, a game is `Native` and a controller is `Palm`.
    pub fn new(device: DeviceCore) -> Result<Self, ConfigError> {
        crate::log_library_loaded();
        if device.device_id.is_empty() {
            return Err(ConfigError::DeviceIdRequired);
        }
        if device.device_type == DeviceType::Any {
            return Err(ConfigError::DeviceTypeRequired);
        }
        log::info!(
            "engine for {} type={:?}",
            device.device_name,
            device.device_type
        );
        Ok(Self {
            roles: ActiveRoles::of(device.device_type, false),
            state: EngineState::new(device),
            datagrams: false,
            input_paths: HashMap::new(),
            clock_ms: None,
            ping_at: HashMap::new(),
            sensor_pacing: pacing::SensorPacing::default(),
            touch: batching::TouchBatch::default(),
            schemes: schemes::SchemeLibrary::default(),
            max_chunk_bytes: crate::config::DEFAULT_MAX_CHUNK_BYTES as usize,
            bound_continuations: HashMap::new(),
            server_policy: ServerPolicy::new(),
            game_policy: GamePolicy::new(),
            controller_policy: ControllerPolicy::new(),
        })
    }

    pub fn local_device(&self) -> &DeviceCore {
        self.state.local_device()
    }

    pub fn roles(&self) -> ActiveRoles {
        self.roles
    }

    pub(crate) fn registry_info_of(&self, device_id: &str) -> Option<BMRegistryInfo> {
        self.state.registry_info_of(device_id)
    }

    /// Everything this engine is told about itself. Pass the whole of it
    /// whenever any of it changes; roles move, and a screen can be learned late.
    pub fn configure(&mut self, config: EngineConfig) -> Result<(), ConfigError> {
        let roles = ActiveRoles::of(self.state.local_device.device_type, config.server);
        config.check(roles)?;
        log::info!(
            "configure {:?} opens_sessions={} datagrams={}",
            roles,
            config.opens_sessions,
            config.datagrams
        );
        self.roles = roles;
        self.datagrams = config.datagrams;
        self.max_chunk_bytes = config.max_chunk_bytes as usize;
        self.server_policy.auto_approve_registration = config.approves_registrations;
        self.controller_policy.session = SessionInputs {
            automatic: config.opens_sessions,
            gyroscope: config.gyroscope,
            orientation: config.orientation,
            viewport: config.viewport(),
        };
        Ok(())
    }

    pub(crate) fn resolve_named(&self, method: &str) -> Option<RpcHandler> {
        if let Some(handler) = self.bound_continuations.get(method) {
            return Some(*handler);
        }
        if self.roles.server()
            && let Some(handler) = ServerPolicy::claims(method)
        {
            return Some(handler);
        }
        if self.roles.game()
            && let Some(handler) = GamePolicy::claims(method)
        {
            return Some(handler);
        }
        if self.roles.controller()
            && let Some(handler) = ControllerPolicy::claims(method)
        {
            return Some(handler);
        }
        None
    }

    pub(crate) fn resolve_handler(&self, inv: &ReceivedInvoke) -> Option<RpcHandler> {
        if let Some(handler) = self.resolve_named(&inv.method) {
            return Some(handler);
        }
        if self.roles.game() && self.claims_as_button(inv) {
            return Some(Engine::rpc_button);
        }
        None
    }

    fn claims_as_button(&self, inv: &ReceivedInvoke) -> bool {
        if !self.game_policy.button_handlers.contains(&inv.method) {
            return false;
        }
        matches!(
            self.param_string(&inv.params, 0).as_deref(),
            Some(crate::engine::methods::BUTTON_DOWN) | Some(crate::engine::methods::BUTTON_UP)
        )
    }

    fn reply_method(return_method: Option<&str>) -> Option<&str> {
        return_method.filter(|m| !m.is_empty())
    }

    fn return_method_or<'a>(requested: Option<&'a str>, default: &'a str) -> &'a str {
        match requested {
            Some(m) if !m.is_empty() => m,
            _ => default,
        }
    }

    fn local_device_id(&self) -> String {
        self.state.local_device.device_id.clone()
    }

    pub fn registry(&self) -> &DeviceRegistry {
        &self.state.registry
    }

    /// Everyone waiting to be let in, for a caller that has to draw them
    /// rather than answer the moment they arrive.
    pub fn pending_registrations(&self) -> Vec<BMRegistryInfo> {
        self.server_policy
            .pending_registrations
            .values()
            .map(|p| p.info.clone())
            .collect()
    }

    pub fn registry_mut(&mut self) -> &mut DeviceRegistry {
        &mut self.state.registry
    }

    pub fn register_button_handlers<I>(&mut self, handlers: I)
    where
        I: IntoIterator,
        I::Item: Into<String>,
    {
        self.game_policy
            .button_handlers
            .extend(handlers.into_iter().map(Into::into));
    }

    pub fn clear_button_handlers(&mut self) {
        self.game_policy.button_handlers.clear();
    }

    fn bind_continuation(&mut self, return_method: &str, handler: RpcHandler) {
        if return_method.is_empty() || self.resolve_named(return_method).is_some() {
            return;
        }
        self.bound_continuations
            .insert(return_method.to_string(), handler);
    }

    pub(crate) fn reset_game_session(&mut self) {
        self.controller_policy.input_reliability = Default::default();
        self.state.chunk_buffers.clear();
        self.input_paths.clear();
        self.sensor_pacing = pacing::SensorPacing::default();
        self.reset_touch();
    }

    pub(crate) fn set_input_reliability(
        &mut self,
        touch: Option<BMReliability>,
        sensors: Option<BMReliability>,
    ) {
        if let Some(touch) = touch {
            self.controller_policy.input_reliability.touch = Some(touch);
        }
        if let Some(sensors) = sensors {
            self.controller_policy.input_reliability.sensors = Some(sensors);
        }
    }

    pub fn reliability_for(&self, channel: ChannelType) -> BMReliability {
        let tracked = &self.controller_policy.input_reliability;
        let requested = match channel {
            ChannelType::Touch => tracked.touch,
            ChannelType::Acceleration | ChannelType::Gyro | ChannelType::Orientation => {
                tracked.sensors
            }
            _ => None,
        };
        requested.unwrap_or_else(|| Self::default_reliability_for_channel(channel))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::methods;

    fn device(kind: DeviceType) -> DeviceCore {
        DeviceCore::new("me".to_string(), "Me".to_string(), kind)
    }

    fn serving(eng: &Engine) -> bool {
        eng.roles().server() && eng.resolve_named(methods::REGISTRY_REGISTER).is_some()
    }

    #[test]
    fn a_device_with_no_type_yet_gets_no_engine() {
        assert_eq!(
            Engine::new(device(DeviceType::Any)).err(),
            Some(ConfigError::DeviceTypeRequired)
        );
    }

    #[test]
    fn a_device_with_no_id_gets_no_engine() {
        let nameless = DeviceCore::new(String::new(), "Me".to_string(), DeviceType::Unity);
        assert_eq!(
            Engine::new(nameless).err(),
            Some(ConfigError::DeviceIdRequired)
        );
    }

    #[test]
    fn the_types_for_anything_else_still_pick_a_side() {
        let game = Engine::new(device(DeviceType::Native)).unwrap();
        assert!(game.roles().game());

        let controller = Engine::new(device(DeviceType::Palm)).unwrap();
        assert!(controller.roles().controller());
    }

    #[test]
    fn a_server_device_serves_whatever_the_switch_says() {
        let mut eng = Engine::new(device(DeviceType::Server)).unwrap();
        assert!(serving(&eng), "a server serves before it is configured");

        eng.configure(EngineConfig {
            server: false,
            ..Default::default()
        })
        .unwrap();
        assert!(serving(&eng), "and the switch cannot turn it off");
    }

    #[test]
    fn a_controller_serves_only_once_told_and_stays_a_controller() {
        let mut eng = Engine::new(device(DeviceType::Android)).unwrap();
        assert!(eng.roles().controller());
        assert!(!serving(&eng));

        eng.configure(EngineConfig {
            server: true,
            opens_sessions: false,
            ..Default::default()
        })
        .unwrap();
        assert!(serving(&eng));
        assert!(eng.roles().controller() && !eng.roles().game());

        eng.configure(EngineConfig {
            opens_sessions: false,
            ..Default::default()
        })
        .unwrap();
        assert!(!serving(&eng), "a server switched off stops serving");
    }
}
