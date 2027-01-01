// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 ddavef/KinteLiX bronze-monkey

use crate::codec::externals::bm_registry_info::BMRegistryInfo;
use crate::codec::externals::bm_reliability::BMReliability;
use crate::codec::messages::bm_encoding::Value;
use crate::codec::messages::touch::Touch;
use crate::codec::object::BMObject;
use crate::controls::Screen;
use crate::controls::builder::Rect;
use crate::devices::device_core::DeviceCore;
use crate::engine::device_registry::DeviceRecord;
use crate::types::bytes::Bytes;
use crate::types::channel_type::ChannelType;
use crate::types::coded::crosses_as_its_code;
use crate::types::control_mode::ControlMode;
use serde::{Deserialize, Serialize};

/// What a transport knows about bytes it just received.
///
/// Every field is optional: a transport that carries no addressing of its own
/// has nothing to say and leaves them all out.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(default)]
#[cfg_attr(target_arch = "wasm32", serde(rename_all = "camelCase"))]
pub struct Arrival {
    pub source: Option<String>,
    pub datagram: bool,
    #[cfg_attr(
        target_arch = "wasm32",
        serde(deserialize_with = "crate::engine::wasm::time_from_js")
    )]
    pub now_ms: Option<u64>,
}

/// Which path an outgoing message is built for, and where that path leads.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "type")]
#[cfg_attr(target_arch = "wasm32", serde(rename_all_fields = "camelCase"))]
pub enum Via {
    Stream,
    Datagram { address: String, port: i32 },
}

impl Via {
    pub fn is_datagram(&self) -> bool {
        matches!(self, Via::Datagram { .. })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(serde::Deserialize, schemars::JsonSchema))]
#[cfg_attr(target_arch = "wasm32", serde(rename_all = "camelCase"))]
pub struct Outgoing {
    pub target_device_id: String,
    pub channel: ChannelType,
    pub reliability: BMReliability,
    pub via: Via,
    #[serde(with = "Bytes")]
    pub payload: Vec<u8>,
}

impl Outgoing {
    /// The message inside the payload, without whatever the path put around
    /// it. For inspecting what was sent. Writing is `payload`, always.
    pub fn message(&self) -> &[u8] {
        match self.via {
            Via::Stream => {
                let start = crate::link::framing::LENGTH_PREFIX_LEN.min(self.payload.len());
                &self.payload[start..]
            }
            Via::Datagram { .. } => &self.payload,
        }
    }
}

#[derive(Debug, Default, Clone, Serialize)]
#[cfg_attr(test, derive(serde::Deserialize, schemars::JsonSchema))]
#[cfg_attr(target_arch = "wasm32", serde(rename_all = "camelCase"))]
pub struct ProcessOutput {
    pub events: Vec<Event>,
    pub outgoings: Vec<Outgoing>,
    /// When the engine next wants to hear from the clock, across everything it
    /// has scheduled. For a timer.
    pub next_time_ms: Option<u64>,
    /// The earliest moment a send of the kind just emitted would be accepted,
    /// when that send was weighed against a cadence. For skipping calls that
    /// have no chance.
    pub next_send_ms: Option<u64>,
}

impl ProcessOutput {
    pub fn new() -> Self {
        Self::default()
    }
}

#[non_exhaustive]
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(serde::Deserialize, schemars::JsonSchema))]
#[serde(tag = "type")]
#[cfg_attr(target_arch = "wasm32", serde(rename_all_fields = "camelCase"))]
pub enum Event {
    PeerSeen {
        record: DeviceRecord,
    },
    PeerConnected {
        record: DeviceRecord,
        udp_port: i32,
    },
    PeerGone {
        device_id: String,
    },
    ConnectionFailed {
        device_id: String,
    },
    PeerRegistered {
        info: BMRegistryInfo,
        domain: Option<String>,
        success: bool,
    },
    RegistrationResult {
        success: bool,
    },
    HostInfoUpdateResult {
        success: bool,
    },
    UnregistrationResult {
        success: bool,
    },
    RegistrationPending {
        info: BMRegistryInfo,
        domain: Option<String>,
    },
    SlotAssigned {
        info: BMRegistryInfo,
    },
    HostConnected {
        info: BMRegistryInfo,
    },
    HostUpdated {
        info: BMRegistryInfo,
    },
    HostDisconnected {
        info: BMRegistryInfo,
    },
    HostList {
        infos: Vec<BMRegistryInfo>,
    },
    DeviceConnectRequested {
        info: BMRegistryInfo,
    },
    Relayed {
        sender: Option<String>,
        destination: String,
        method: String,
        return_method: Option<String>,
        params: Vec<Value>,
    },
    DeviceKilled {
        device_id: String,
    },
    Touch {
        sender: String,
        touches: Vec<Touch>,
    },
    Accel {
        sender: String,
        x: f64,
        y: f64,
        z: f64,
    },
    Gyro {
        sender: String,
        x: f32,
        y: f32,
        z: f32,
    },
    Orientation {
        sender: String,
        x: f32,
        y: f32,
        z: f32,
        w: f32,
    },
    DPad {
        sender: String,
        x: i16,
        y: i16,
    },
    Button {
        sender: String,
        handler: String,
        pressed: bool,
    },
    MenuEvent {
        sender: String,
        event: String,
    },
    KeyString {
        sender: String,
        key: String,
    },
    Navigation {
        sender: String,
        nav: String,
    },
    Capabilities {
        sender: String,
        gyroscope: bool,
        orientation: bool,
    },
    ControlConfig(ControlConfig),
    Vibrate {
        sender: String,
    },
    Pause {
        sender: String,
    },
    ControlSchemeRequested {
        sender: String,
        width: i32,
        height: i32,
        requester: String,
        answered: bool,
        index: Option<u32>,
    },
    ControlSchemeParsed {
        sender: String,
        device_id: String,
    },
    CookieRequested {
        sender: String,
        name: String,
    },
    CookieStored {
        sender: String,
        name: String,
        value: String,
    },
    Cookie {
        sender: String,
        name: String,
        value: String,
    },
    Invoke {
        sender: Option<String>,
        method: String,
        return_method: Option<String>,
        params: Vec<Value>,
    },
    ChunkProgress {
        device_id: String,
        set_id: String,
        current: u32,
        total: u32,
    },
    ChunkComplete {
        device_id: String,
        set_id: String,
        #[serde(with = "Bytes")]
        blob: Vec<u8>,
    },
}

#[derive(Debug, Clone, Default, Serialize)]
#[cfg_attr(test, derive(serde::Deserialize, schemars::JsonSchema))]
#[cfg_attr(target_arch = "wasm32", serde(rename_all = "camelCase"))]
pub struct ControlConfig {
    pub touch_enabled: Option<bool>,
    pub accel_enabled: Option<bool>,
    pub gyro_enabled: Option<bool>,
    pub orientation_enabled: Option<bool>,
    pub touch_interval_ms: Option<i32>,
    pub accel_interval_ms: Option<i32>,
    pub gyro_interval_ms: Option<i32>,
    pub orientation_interval_ms: Option<i32>,
    pub control_mode: Option<ControlMode>,
    pub portal_id: Option<String>,
    pub return_app_id: Option<String>,
    pub start_string: Option<String>,
}

crosses_as_its_code! {
    #[non_exhaustive]
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Sensor {
        Touch = 0,
        Accel = 1,
        Gyro = 2,
        Orientation = 3,
    }
}

crosses_as_its_code! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum TouchPhase {
        Began = 1,
        Moved = 2,
        Ended = 4,
        Cancelled = 5,
    }
}

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "type")]
#[cfg_attr(target_arch = "wasm32", serde(rename_all_fields = "camelCase"))]
pub enum TouchInput {
    Pointer {
        id: i32,
        x: f64,
        y: f64,
        phase: TouchPhase,
        screen_width: i16,
        screen_height: i16,
    },
    CancelAll,
}

/// A command that was wrong in itself, as opposed to one the session cannot
/// use right now.
///
/// Only caller mistakes land here. A send to a peer that has since left is
/// ordinary protocol life: it comes back as no outgoings at all, the way the
/// wire would have dropped it.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EmitError {
    EmptyTarget,
    UnknownDevice { device_id: String },
    NotRegistered,
    Encode(String),
    BadScheme(String),
}

impl std::fmt::Display for EmitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EmitError::EmptyTarget => write!(f, "the command named no target"),
            EmitError::UnknownDevice { device_id } => {
                write!(f, "'{device_id}' is not a device this engine knows")
            }
            EmitError::NotRegistered => {
                write!(f, "nothing registered to introduce ourselves with")
            }
            EmitError::Encode(e) => write!(f, "the object would not encode: {e}"),
            EmitError::BadScheme(e) => write!(f, "control scheme error: {e}"),
        }
    }
}

impl std::error::Error for EmitError {}

#[non_exhaustive]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "type")]
#[cfg_attr(target_arch = "wasm32", serde(rename_all_fields = "camelCase"))]
pub enum Command {
    Raw {
        target: String,
        channel: ChannelType,
        reliability: BMReliability,
        #[serde(with = "Bytes")]
        payload: Vec<u8>,
    },
    SendObject {
        target: String,
        object: BMObject,
        channel: Option<ChannelType>,
        reliability: Option<BMReliability>,
    },
    Invoke {
        target: String,
        method: String,
        return_method: Option<String>,
        params: Vec<Value>,
    },
    Relay {
        target: String,
        destination: BMRegistryInfo,
        method: String,
        return_method: Option<String>,
        params: Vec<Value>,
    },
    ApproveRegistration {
        device_id: String,
    },
    DenyRegistration {
        device_id: String,
    },
    PeerGone {
        device_id: String,
    },
    Register {
        target: String,
        info: BMRegistryInfo,
        domain: Option<String>,
        return_method: Option<String>,
    },
    RequestHostList {
        target: String,
        return_method: Option<String>,
    },
    UpdateHostInfo {
        target: String,
        info: BMRegistryInfo,
        return_method: Option<String>,
    },
    Unregister {
        target: String,
        return_method: Option<String>,
    },
    SetHostVisible {
        target: String,
        visible: bool,
        notify_everyone: bool,
    },
    ConnectToHost {
        target: String,
        host_id: String,
    },
    ReportConnectionFailed {
        target: String,
        controller_id: String,
    },
    DeclareTouch {
        enabled: bool,
    },
    TouchInput {
        target: String,
        inputs: Vec<TouchInput>,
    },
    SendTouch {
        target: String,
        touches: Vec<Touch>,
    },
    SendAccel {
        target: String,
        x: f64,
        y: f64,
        z: f64,
    },
    SendGyro {
        target: String,
        x: f64,
        y: f64,
        z: f64,
    },
    SendOrientation {
        target: String,
        x: f64,
        y: f64,
        z: f64,
        w: f64,
    },
    SendDPad {
        target: String,
        x: i16,
        y: i16,
    },
    SendButton {
        target: String,
        handler: String,
        pressed: bool,
    },
    SendMenuEvent {
        target: String,
        event: String,
    },
    SendKeyString {
        target: String,
        key: String,
    },
    SendNavigation {
        target: String,
        nav: String,
    },
    SetCapabilities {
        target: String,
        gyroscope: bool,
        orientation: bool,
    },
    ConfigureSensor {
        target: String,
        sensor: Sensor,
        enabled: Option<bool>,
        interval_ms: Option<i32>,
    },
    SetReliability {
        target: String,
        touch: BMReliability,
        sensors: BMReliability,
    },
    SetControlMode {
        target: String,
        mode: ControlMode,
        text: Option<String>,
    },
    Vibrate {
        target: String,
    },
    Pause {
        target: String,
    },
    Ping {
        target: String,
    },
    RequestControlScheme {
        target: String,
        width: i32,
        height: i32,
    },
    SendControlScheme {
        target: String,
        #[serde(with = "Bytes")]
        xml: Vec<u8>,
    },
    UpdateScheme {
        target: String,
        #[serde(with = "Bytes")]
        xml: Vec<u8>,
    },
    LoadScheme {
        index: u32,
        #[serde(with = "Bytes")]
        xml: Vec<u8>,
        #[serde(default)]
        for_screen: Option<Screen>,
    },
    AssignScheme {
        device: String,
        index: u32,
    },
    BeginScheme {
        index: u32,
        width: i32,
        height: i32,
        orientation: String,
        touch_enabled: bool,
        accelerometer_enabled: bool,
        sample: String,
        #[serde(default)]
        for_screen: Option<Screen>,
    },
    AddImage {
        index: u32,
        name: String,
        rect: Rect,
        #[serde(with = "Bytes")]
        artwork: Vec<u8>,
    },
    AddButton {
        index: u32,
        name: String,
        handler: String,
        rect: Rect,
        #[serde(with = "Bytes")]
        up: Vec<u8>,
        #[serde(with = "Bytes")]
        down: Vec<u8>,
    },
    AddDPad {
        index: u32,
        name: String,
        handler: String,
        rect: Rect,
        #[cfg_attr(test, schemars(with = "Vec<Bytes>"))]
        states: Vec<serde_bytes::ByteBuf>,
        deadzone: f32,
        radial: bool,
    },
    AddText {
        index: u32,
        name: String,
        rect: Rect,
        text: String,
        size: f32,
        color: i32,
    },
    SetRect {
        index: u32,
        name: String,
        rect: Rect,
    },
    SetHitRect {
        index: u32,
        name: String,
        rect: Rect,
    },
    SetObjectHidden {
        index: u32,
        name: String,
        hidden: bool,
    },
    SetObjectPage {
        index: u32,
        name: String,
        page: i32,
    },
    ShowPage {
        index: u32,
        page: i32,
    },
    SetSamplingMode {
        index: u32,
        name: String,
        mode: String,
    },
    ClearHitRect {
        index: u32,
        name: String,
    },
    SetColor {
        index: u32,
        name: String,
        color: i32,
    },
    SetTextSize {
        index: u32,
        name: String,
        size: f32,
    },
    SetDeadzone {
        index: u32,
        name: String,
        deadzone: f32,
    },
    SetRadial {
        index: u32,
        name: String,
        radial: bool,
    },
    RemoveMenuOption {
        index: u32,
        title: String,
    },
    SetObjectText {
        index: u32,
        name: String,
        text: String,
    },
    ReplaceArtwork {
        index: u32,
        name: String,
        asset: String,
        #[serde(with = "Bytes")]
        artwork: Vec<u8>,
    },
    RemoveObject {
        index: u32,
        name: String,
    },
    AddMenuOption {
        index: u32,
        title: String,
        event: String,
        close_on_select: bool,
        icon: i32,
    },
    SendSchemeUpdate {
        target: String,
        index: Option<u32>,
    },
    PeerReachable {
        device: DeviceCore,
    },
    ControlSchemeParsed {
        target: String,
    },
    StoreCookie {
        target: String,
        name: String,
        value: String,
    },
    RequestCookie {
        target: String,
        name: String,
    },
    SendCookie {
        target: String,
        name: String,
        value: String,
    },
    UpdateWallet {
        target: String,
    },
    PromptTrialUpsell {
        target: String,
    },
    WaitForNewHost {
        target: String,
        host_device_id: String,
    },
}
