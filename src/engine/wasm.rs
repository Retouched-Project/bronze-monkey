// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 ddavef/KinteLiX bronze-monkey

use crate::config::EngineConfig;
use crate::controls::assembler::SchemeAssembler;
use crate::controls::parser::BMApplicationSchemeParser;
use crate::devices::device_core::DeviceCore;
use crate::engine::events::{Arrival, Command};
use crate::error::{CodedError, ErrorCode, coded};
use crate::logging::LogLevel;
use console_error_panic_hook;
use js_sys;
use prost::Message;
use serde_wasm_bindgen;
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(typescript_custom_section)]
const TYPES: &str = include_str!("wasm.d.ts");

#[wasm_bindgen(typescript_custom_section)]
const ERROR_TYPE: &str = "\
/**
 * What every call throws when the library refuses it. Treat anything else as a
 * crash of the library: the object it happened in can no longer be used or
 * freed, so drop it and create a new one. Other objects are not affected.
 */
export interface BronzeMonkeyError extends Error {
    readonly name: 'BronzeMonkeyError';
    readonly code: ErrorCode;
}";

impl From<CodedError> for JsValue {
    fn from(e: CodedError) -> Self {
        let error = js_sys::Error::new(&e.message);
        error.set_name("BronzeMonkeyError");
        let _ = js_sys::Reflect::set(&error, &"code".into(), &e.code.code().into());
        error.into()
    }
}

pub(crate) fn from_js<T: serde::de::DeserializeOwned>(value: JsValue) -> Result<T, CodedError> {
    serde_wasm_bindgen::from_value(value).map_err(|e| {
        let message = e.to_string();
        let message = message.strip_prefix("Error: ").unwrap_or(&message);
        CodedError::new(ErrorCode::InvalidPayload, message)
    })
}

pub(crate) fn to_js<T: serde::Serialize>(value: &T) -> Result<JsValue, CodedError> {
    serde_wasm_bindgen::to_value(value).map_err(coded(ErrorCode::Encode))
}

/// The largest whole number that JavaScript can hold exactly.
const MAX_TIME_MS: f64 = 9_007_199_254_740_991.0;

/// A clock reading. JavaScript's own clocks may count fractions, which are cut.
fn whole_ms(ms: f64) -> Result<u64, CodedError> {
    if (0.0..=MAX_TIME_MS).contains(&ms) {
        return Ok(ms as u64);
    }
    Err(CodedError::new(
        ErrorCode::InvalidArgument,
        format!("{ms} is not a time in milliseconds"),
    ))
}

pub(crate) fn time_from_js<'de, D: serde::Deserializer<'de>>(
    value: D,
) -> Result<Option<u64>, D::Error> {
    use serde::{Deserialize, de::Error};
    let ms = Option::<f64>::deserialize(value)?;
    ms.map(whole_ms).transpose().map_err(D::Error::custom)
}

#[wasm_bindgen(js_name = initPanicHook)]
pub fn init_panic_hook() {
    console_error_panic_hook::set_once();
}

#[wasm_bindgen(js_name = parseControlSchemeXml)]
pub fn parse_control_scheme_xml(xml: &str) -> Result<Vec<u8>, CodedError> {
    let scheme = BMApplicationSchemeParser::new()
        .parse(xml.as_bytes())
        .map_err(coded(ErrorCode::BadScheme))?;
    Ok(scheme.encode_to_vec())
}

#[wasm_bindgen(js_name = SchemeAssembler)]
pub struct SchemeAssemblerWasm {
    inner: SchemeAssembler,
}

impl Default for SchemeAssemblerWasm {
    fn default() -> Self {
        Self::new()
    }
}

#[wasm_bindgen(js_class = SchemeAssembler)]
impl SchemeAssemblerWasm {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            inner: SchemeAssembler::new(),
        }
    }

    #[wasm_bindgen(unchecked_return_type = "SchemeOffer")]
    pub fn offer(
        &mut self,
        #[wasm_bindgen(js_name = setId)] set_id: &str,
        blob: &[u8],
    ) -> Result<JsValue, CodedError> {
        to_js(&self.inner.offer(set_id, blob))
    }

    pub fn current(&self) -> Option<Vec<u8>> {
        self.inner.current()
    }

    pub fn reset(&mut self) {
        self.inner.reset();
    }
}

#[wasm_bindgen(js_name = versionInfo, unchecked_return_type = "VersionInfo")]
pub fn version_info() -> Result<JsValue, CodedError> {
    to_js(&crate::version::version_info())
}

#[wasm_bindgen(js_name = configureLogging)]
pub fn configure_logging(
    #[wasm_bindgen(unchecked_param_type = "LogLevel")] level: i32,
    capacity: u32,
) -> Result<bool, CodedError> {
    Ok(crate::logging::install(crate::logging::LogConfig {
        level: LogLevel::from_code(level)?,
        capacity: capacity as usize,
    }))
}

#[wasm_bindgen(js_name = setLogLevel)]
pub fn set_log_level(
    #[wasm_bindgen(unchecked_param_type = "LogLevel")] level: i32,
) -> Result<(), CodedError> {
    crate::logging::set_level(LogLevel::from_code(level)?);
    Ok(())
}

#[wasm_bindgen(js_name = takeLogs, unchecked_return_type = "LogDrain")]
pub fn take_logs() -> Result<JsValue, CodedError> {
    to_js(&crate::logging::take_logs())
}

#[wasm_bindgen]
pub fn handshake(
    current: Option<Vec<u16>>,
    minimum: Option<Vec<u16>>,
) -> Result<Vec<u8>, CodedError> {
    let (current, minimum) = (version_from(current)?, version_from(minimum)?);
    Ok(crate::codec::externals::handshake::handshake_bytes(current, minimum).to_vec())
}

#[wasm_bindgen(js_name = generateDeviceId)]
pub fn generate_device_id() -> String {
    crate::identity::generate_device_id()
}

#[wasm_bindgen(js_name = generateAppId)]
pub fn generate_app_id() -> String {
    crate::identity::generate_app_id()
}

#[wasm_bindgen(js_name = Engine)]
pub struct BmEngineWasm {
    inner: crate::engine::processing::Engine,
}

#[wasm_bindgen(js_class = Engine)]
impl BmEngineWasm {
    #[wasm_bindgen(constructor)]
    pub fn new(
        #[wasm_bindgen(unchecked_param_type = "DeviceCore")] device: JsValue,
    ) -> Result<BmEngineWasm, CodedError> {
        let device: DeviceCore = from_js(device)?;
        let inner = crate::engine::processing::Engine::new(device)?;
        Ok(Self { inner })
    }

    /// Everything this engine is told about itself, all at once.
    pub fn configure(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "EngineConfig")] config: JsValue,
    ) -> Result<(), CodedError> {
        let config: EngineConfig = from_js(config)?;
        Ok(self.inner.configure(config)?)
    }

    /// Everyone waiting to be let in, for a caller that draws them rather than
    /// answering the moment they arrive.
    #[wasm_bindgen(js_name = pendingRegistrations, unchecked_return_type = "BMRegistryInfo[]")]
    pub fn pending_registrations(&self) -> Result<JsValue, CodedError> {
        to_js(&self.inner.pending_registrations())
    }

    #[wasm_bindgen(unchecked_return_type = "DeviceRecord[]")]
    pub fn registry(&self) -> Result<JsValue, CodedError> {
        to_js(&self.inner.registry().snapshot())
    }

    /// `arrival` is whatever the transport knows about where the bytes came
    /// from. A relayed transport has nothing to say and passes nothing.
    #[wasm_bindgen(js_name = processIncoming, unchecked_return_type = "ProcessOutput")]
    pub fn process_incoming(
        &mut self,
        data: &[u8],
        #[wasm_bindgen(unchecked_optional_param_type = "Arrival")] arrival: JsValue,
    ) -> Result<JsValue, CodedError> {
        let arrival: Arrival = if arrival.is_undefined() || arrival.is_null() {
            Arrival::default()
        } else {
            from_js(arrival)?
        };
        to_js(&self.inner.process_incoming(data, &arrival))
    }

    /// Tells the engine what time it is, in milliseconds on any monotonic
    /// clock the caller prefers.
    #[wasm_bindgen(js_name = handleTime, unchecked_return_type = "ProcessOutput")]
    pub fn handle_time(
        &mut self,
        #[wasm_bindgen(js_name = nowMs)] now_ms: f64,
    ) -> Result<JsValue, CodedError> {
        to_js(&self.inner.handle_time(whole_ms(now_ms)?))
    }

    /// Throws when the command itself was wrong. A send to a peer that has
    /// since left is not an error and comes back as no outgoings at all.
    /// `now_ms` is the caller's clock, on whatever monotonic scale it keeps.
    /// A caller that passes nothing is never held back.
    #[wasm_bindgen(unchecked_return_type = "ProcessOutput")]
    pub fn emit(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "Command")] command: JsValue,
        #[wasm_bindgen(js_name = nowMs)] now_ms: Option<f64>,
    ) -> Result<JsValue, CodedError> {
        let command: Command = from_js(command)?;
        let now_ms = now_ms.map(whole_ms).transpose()?;
        to_js(&self.inner.emit(command, now_ms)?)
    }

    #[wasm_bindgen(js_name = registerButtonHandlers)]
    pub fn register_button_handlers(&mut self, handlers: Vec<String>) {
        self.inner.register_button_handlers(handlers);
    }

    #[wasm_bindgen(js_name = clearButtonHandlers)]
    pub fn clear_button_handlers(&mut self) {
        self.inner.clear_button_handlers();
    }
}

/// Reads a frame into its described form. Engine free: it allocates no sequence
/// numbers and needs no registered device, so it can run alongside a live
/// session without disturbing it.
#[wasm_bindgen(js_name = inspectWire, unchecked_return_type = "WireView")]
pub fn inspect_wire(data: &[u8]) -> Result<JsValue, CodedError> {
    to_js(&crate::inspect::inspect(data).map_err(coded(ErrorCode::BadMessage))?)
}

/// Serializes a described frame into wire bytes.
#[wasm_bindgen(js_name = buildWire)]
pub fn build_wire(
    #[wasm_bindgen(unchecked_param_type = "WireView")] view: JsValue,
) -> Result<Vec<u8>, CodedError> {
    crate::inspect::build(from_js(view)?).map_err(coded(ErrorCode::Encode))
}

/// Reassembles messages from a stream that arrives in arbitrary pieces.
#[wasm_bindgen(js_name = Framer)]
pub struct FramerWasm {
    inner: crate::link::framing::Framer,
}

#[wasm_bindgen(js_class = Framer)]
impl FramerWasm {
    /// Rejects messages longer than maxLen, or the library ceiling when it is
    /// left out. A limit above that ceiling is clamped to it.
    #[wasm_bindgen(constructor)]
    pub fn new(#[wasm_bindgen(js_name = maxLen)] max_len: Option<u32>) -> Self {
        let max_len = max_len.map_or(crate::link::framing::MAX_MESSAGE_LEN, |n| n as usize);
        Self {
            inner: crate::link::framing::Framer::with_max_len(max_len),
        }
    }

    /// The limit this framer was created with.
    #[wasm_bindgen(getter, js_name = maxLen)]
    pub fn max_len(&self) -> usize {
        self.inner.max_len()
    }

    /// Adds bytes and returns every message they completed.
    #[wasm_bindgen(unchecked_return_type = "Uint8Array[]")]
    pub fn feed(&mut self, data: &[u8]) -> Result<js_sys::Array, CodedError> {
        let messages = self
            .inner
            .feed(data)
            .map_err(coded(ErrorCode::MessageTooLong))?;
        let out = js_sys::Array::new_with_length(messages.len() as u32);
        for (i, message) in messages.iter().enumerate() {
            out.set(
                i as u32,
                js_sys::Uint8Array::from(message.as_slice()).into(),
            );
        }
        Ok(out)
    }

    /// Drops anything half read, for when a connection restarts.
    pub fn reset(&mut self) {
        self.inner.reset();
    }

    #[wasm_bindgen(getter)]
    pub fn pending(&self) -> usize {
        self.inner.pending()
    }
}

impl Default for FramerWasm {
    fn default() -> Self {
        Self::new(None)
    }
}

/// The longest message the library will accept.
#[wasm_bindgen(js_name = maxMessageLen)]
pub fn max_message_len() -> usize {
    crate::link::framing::MAX_MESSAGE_LEN
}

/// Writes a message with the length prefix a stream transport needs.
#[wasm_bindgen]
pub fn frame(message: &[u8]) -> Vec<u8> {
    crate::link::framing::frame(message)
}

fn version_from(
    parts: Option<Vec<u16>>,
) -> Result<Option<crate::codec::externals::bm_version::BMVersion>, CodedError> {
    let Some(parts) = parts else {
        return Ok(None);
    };
    if parts.len() != 3 {
        return Err(CodedError::new(
            ErrorCode::InvalidArgument,
            "a version is a major, a minor and a build",
        ));
    }
    Ok(Some(crate::codec::externals::bm_version::BMVersion::new(
        parts[0] as u8,
        parts[1] as u8,
        parts[2],
    )))
}

/// Tracks the version exchange for one connection.
#[wasm_bindgen(js_name = Handshaker)]
pub struct HandshakerWasm {
    inner: crate::link::negotiation::Handshaker,
}

#[wasm_bindgen(js_class = Handshaker)]
impl HandshakerWasm {
    /// role is 0 to speak first, 1 to wait and answer.
    /// The versions default to the library's own; pass a pair to stand in as a
    /// different build.
    #[wasm_bindgen(constructor)]
    pub fn new(
        #[wasm_bindgen(unchecked_param_type = "LinkRole")] role: i32,
        current: Option<Vec<u16>>,
        minimum: Option<Vec<u16>>,
    ) -> Result<HandshakerWasm, CodedError> {
        let role = crate::link::negotiation::LinkRole::from_code(role)?;
        let inner = match (version_from(current)?, version_from(minimum)?) {
            (Some(current), Some(minimum)) => crate::link::negotiation::Handshaker::with_version(
                role,
                crate::codec::externals::handshake::Handshake::new(current, minimum),
            ),
            _ => crate::link::negotiation::Handshaker::new(role),
        };
        Ok(Self { inner })
    }

    /// What to send now the connection is up, empty when there is nothing.
    #[wasm_bindgen(js_name = onConnect)]
    pub fn on_connect(&mut self) -> Vec<u8> {
        self.inner.on_connect().unwrap_or_default()
    }

    #[wasm_bindgen(js_name = onMessage, unchecked_return_type = "HandshakeOutcome")]
    pub fn on_message(&mut self, data: &[u8]) -> Result<JsValue, CodedError> {
        to_js(&self.inner.on_message(data))
    }

    #[wasm_bindgen(getter, js_name = isComplete)]
    pub fn is_complete(&self) -> bool {
        self.inner.is_complete()
    }

    pub fn reset(&mut self) {
        self.inner.reset();
    }
}

/// Whether these bytes open a cross domain policy request.
#[wasm_bindgen(js_name = isPolicyRequest)]
pub fn is_policy_request(data: &[u8]) -> bool {
    crate::link::crossdomain::is_policy_request(data)
}

/// The policy response to send back, NUL terminator included.
#[wasm_bindgen(js_name = policyResponse)]
pub fn policy_response() -> Vec<u8> {
    crate::link::crossdomain::RESPONSE.to_vec()
}

/// Watches the head of one connection for a policy request, for transports
/// that hand over bytes rather than let them be peeked.
#[wasm_bindgen(js_name = PolicySniffer)]
pub struct PolicySnifferWasm {
    inner: crate::link::crossdomain::PolicySniffer,
}

#[wasm_bindgen(js_class = PolicySniffer)]
impl PolicySnifferWasm {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            inner: crate::link::crossdomain::PolicySniffer::new(),
        }
    }

    /// Offers the next bytes off the wire.
    #[wasm_bindgen(unchecked_return_type = "Sniff")]
    pub fn feed(&mut self, data: &[u8]) -> Result<JsValue, CodedError> {
        to_js(&self.inner.feed(data))
    }

    /// Whether the answer is still open. Once it is not, bytes can go straight
    /// on and the sniffer can be skipped for the rest of the connection.
    #[wasm_bindgen(getter, js_name = isWatching)]
    pub fn is_watching(&self) -> bool {
        self.inner.is_watching()
    }

    /// Whether the connection that just dropped was one we hung up on after
    /// answering. Watches again either way.
    #[wasm_bindgen(js_name = hungUp)]
    pub fn hung_up(&mut self) -> bool {
        self.inner.hung_up()
    }

    /// Starts over, for a sniffer reused across connections.
    pub fn reset(&mut self) {
        self.inner.reset();
    }
}

impl Default for PolicySnifferWasm {
    fn default() -> Self {
        Self::new()
    }
}
