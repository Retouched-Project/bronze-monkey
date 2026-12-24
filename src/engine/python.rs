// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 ddavef/KinteLiX bronze-monkey

#![cfg(feature = "pyo3")]

use crate::codec::externals::bm_reliability::BMReliability;
use crate::codec::externals::bm_version::BMVersion;
use crate::codec::externals::handshake::handshake_bytes;
use crate::config::EngineConfig;
use crate::controls::assembler::SchemeAssembler;
use crate::controls::parser::BMApplicationSchemeParser;
use crate::devices::device_core::DeviceCore;
use crate::engine::events::{Arrival, Command, Sensor, TouchPhase};
use crate::engine::processing::Engine;
use crate::link::negotiation::{LinkRole, VersionCheck};
use crate::logging::LogLevel;
use crate::policy::EndpointMode;
use crate::types::channel_type::ChannelType;
use crate::types::coded::UnknownCode;
use crate::types::control_mode::ControlMode;
use crate::types::device_type::DeviceType;
use crate::types::packet_type::PacketType;
use crate::types::touch_state::TouchState;
use prost::Message;
use pyo3::prelude::*;
use pyo3::sync::RwLockExt;
use pyo3::types::{PyBytes, PyList, PyModule};
use pythonize::{depythonize, pythonize};
use std::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard};

#[pyfunction]
fn configure_logging(level: i32, capacity: usize) -> PyResult<bool> {
    Ok(crate::logging::install(crate::logging::LogConfig {
        level: LogLevel::from_code(level)?,
        capacity,
    }))
}

#[pyfunction]
fn set_log_level(level: i32) -> PyResult<()> {
    crate::logging::set_level(LogLevel::from_code(level)?);
    Ok(())
}

#[pyfunction]
fn take_logs<'py>(py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
    Ok(pythonize(py, &crate::logging::take_logs())?)
}

#[pyfunction]
fn generate_device_id() -> String {
    crate::identity::generate_device_id()
}

#[pyfunction]
fn generate_app_id() -> String {
    crate::identity::generate_app_id()
}

// A panic while the lock was held may have left the state half written, so
// the object refuses further use rather than carry on from it.
fn poisoned() -> PyErr {
    pyo3::exceptions::PyRuntimeError::new_err(
        "an earlier call panicked while changing this object, so it can no longer be \
         trusted; create a new one",
    )
}

// Waits for the lock detached from the interpreter, which a free-threaded
// build needs to avoid deadlocking against its own pauses.
fn read<'a, T>(lock: &'a RwLock<T>, py: Python<'_>) -> PyResult<RwLockReadGuard<'a, T>> {
    lock.read_py_attached(py).map_err(|_| poisoned())
}

fn write<'a, T>(lock: &'a RwLock<T>, py: Python<'_>) -> PyResult<RwLockWriteGuard<'a, T>> {
    lock.write_py_attached(py).map_err(|_| poisoned())
}

impl From<UnknownCode> for PyErr {
    fn from(e: UnknownCode) -> Self {
        pyo3::exceptions::PyValueError::new_err(e.to_string())
    }
}

#[pyclass(frozen)]
pub struct BMEnginePy {
    inner: RwLock<Engine>,
}

#[pymethods]
impl BMEnginePy {
    #[new]
    fn new() -> Self {
        Self {
            inner: RwLock::new(Engine::new()),
        }
    }

    fn init_local_device(&self, py: Python<'_>, device: Bound<'_, PyAny>) -> PyResult<()> {
        let device: DeviceCore = depythonize(&device)?;
        write(&self.inner, py)?.init_local_device(device);
        Ok(())
    }

    /// Everything this engine is told about itself, all at once.
    fn configure(&self, py: Python<'_>, config: Bound<'_, PyAny>) -> PyResult<()> {
        let config: EngineConfig = depythonize(&config)?;
        write(&self.inner, py)?
            .configure(config)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))
    }

    /// Everyone waiting to be let in, for a caller that lists them rather than
    /// answering the moment they arrive.
    fn pending_registrations<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let pending = read(&self.inner, py)?.pending_registrations();
        Ok(pythonize(py, &pending)?)
    }

    fn get_registry<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let snapshot = read(&self.inner, py)?.registry().snapshot();
        Ok(pythonize(py, &snapshot)?)
    }

    /// `arrival` is whatever the transport knows about where the bytes came
    /// from. A relayed transport has nothing to say and passes nothing.
    #[pyo3(signature = (data, arrival = None))]
    fn process_incoming<'py>(
        &self,
        py: Python<'py>,
        data: &[u8],
        arrival: Option<Bound<'py, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let arrival: Arrival = match arrival {
            Some(value) => depythonize(&value)?,
            None => Arrival::default(),
        };
        let out = write(&self.inner, py)?.process_incoming(data, &arrival);
        Ok(pythonize(py, &out)?)
    }

    /// Tells the engine what time it is, in milliseconds on any monotonic
    /// clock the caller prefers.
    fn handle_time<'py>(&self, py: Python<'py>, now_ms: u64) -> PyResult<Bound<'py, PyAny>> {
        let out = write(&self.inner, py)?.handle_time(now_ms);
        Ok(pythonize(py, &out)?)
    }

    #[pyo3(signature = (command, now_ms = None))]
    fn emit<'py>(
        &self,
        py: Python<'py>,
        command: Bound<'py, PyAny>,
        now_ms: Option<u64>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let cmd: Command = depythonize(&command)?;
        let out = write(&self.inner, py)?
            .emit(cmd, now_ms)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?;
        Ok(pythonize(py, &out)?)
    }

    fn register_button_handlers(&self, py: Python<'_>, handlers: Vec<String>) -> PyResult<()> {
        write(&self.inner, py)?.register_button_handlers(handlers);
        Ok(())
    }

    fn clear_button_handlers(&self, py: Python<'_>) -> PyResult<()> {
        write(&self.inner, py)?.clear_button_handlers();
        Ok(())
    }
}

#[pyfunction]
#[pyo3(signature = (current = None, minimum = None))]
fn handshake<'py>(
    py: Python<'py>,
    current: Option<(u8, u8, u16)>,
    minimum: Option<(u8, u8, u16)>,
) -> PyResult<Bound<'py, PyBytes>> {
    let current = current.map(|(maj, min, build)| BMVersion::new(maj, min, build));
    let minimum = minimum.map(|(maj, min, build)| BMVersion::new(maj, min, build));
    let bytes = handshake_bytes(current, minimum);
    Ok(PyBytes::new(py, &bytes))
}

#[pyfunction]
fn version_info<'py>(py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
    Ok(pythonize(py, &crate::version::version_info())?)
}

#[pyfunction]
fn parse_control_scheme_xml<'py>(
    py: Python<'py>,
    xml_data: String,
) -> PyResult<Bound<'py, PyBytes>> {
    let mut parser = BMApplicationSchemeParser::new();
    let scheme = parser
        .parse(xml_data.as_bytes())
        .map_err(PyErr::new::<pyo3::exceptions::PyValueError, _>)?;
    let mut buf = Vec::with_capacity(scheme.encoded_len());
    scheme
        .encode(&mut buf)
        .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?;
    Ok(PyBytes::new(py, &buf))
}

#[pyclass(frozen)]
pub struct SchemeAssemblerPy {
    inner: RwLock<SchemeAssembler>,
}

#[pymethods]
impl SchemeAssemblerPy {
    #[new]
    fn new() -> Self {
        Self {
            inner: RwLock::new(SchemeAssembler::new()),
        }
    }

    fn offer<'py>(
        &self,
        py: Python<'py>,
        set_id: &str,
        blob: &[u8],
    ) -> PyResult<Bound<'py, PyAny>> {
        let result = write(&self.inner, py)?.offer(set_id, blob);
        Ok(pythonize(py, &result)?)
    }

    fn current<'py>(&self, py: Python<'py>) -> PyResult<Option<Bound<'py, PyBytes>>> {
        let current = read(&self.inner, py)?.current();
        Ok(current.map(|bytes| PyBytes::new(py, &bytes)))
    }

    fn reset(&self, py: Python<'_>) -> PyResult<()> {
        write(&self.inner, py)?.reset();
        Ok(())
    }
}

/// Reads a frame into its described form. Engine free: it allocates no sequence
/// numbers and needs no registered device, so it can run alongside a live
/// session without disturbing it.
#[pyfunction]
fn inspect_wire<'py>(py: Python<'py>, data: &[u8]) -> PyResult<Bound<'py, PyAny>> {
    let view = crate::inspect::inspect(data)
        .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?;
    Ok(pythonize(py, &view)?)
}

/// Serializes a described frame into wire bytes.
#[pyfunction]
fn build_wire<'py>(py: Python<'py>, view: Bound<'py, PyAny>) -> PyResult<Bound<'py, PyBytes>> {
    let view: crate::inspect::WireView = depythonize(&view)?;
    let bytes = crate::inspect::build(view)
        .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?;
    Ok(PyBytes::new(py, &bytes))
}

/// Reassembles messages from a stream that arrives in arbitrary pieces.
#[pyclass(frozen)]
pub struct FramerPy {
    inner: RwLock<crate::link::framing::Framer>,
}

#[pymethods]
impl FramerPy {
    /// Rejects messages longer than max_len, or the library ceiling when it is
    /// left out. A limit above that ceiling is clamped to it.
    #[new]
    #[pyo3(signature = (max_len=None))]
    fn new(max_len: Option<usize>) -> Self {
        let max_len = max_len.unwrap_or(crate::link::framing::MAX_MESSAGE_LEN);
        Self {
            inner: RwLock::new(crate::link::framing::Framer::with_max_len(max_len)),
        }
    }

    /// The limit this framer was created with.
    #[getter]
    fn max_len(&self, py: Python<'_>) -> PyResult<usize> {
        Ok(read(&self.inner, py)?.max_len())
    }

    /// Adds bytes and returns every message they completed.
    fn feed<'py>(&self, py: Python<'py>, data: &[u8]) -> PyResult<Bound<'py, PyList>> {
        let messages = write(&self.inner, py)?
            .feed(data)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?;
        let items: Vec<_> = messages.iter().map(|m| PyBytes::new(py, m)).collect();
        PyList::new(py, items)
    }

    /// Drops anything half read, for when a connection restarts.
    fn reset(&self, py: Python<'_>) -> PyResult<()> {
        write(&self.inner, py)?.reset();
        Ok(())
    }

    #[getter]
    fn pending(&self, py: Python<'_>) -> PyResult<usize> {
        Ok(read(&self.inner, py)?.pending())
    }
}

/// Writes a message with the length prefix a stream transport needs.
#[pyfunction]
fn frame<'py>(py: Python<'py>, message: &[u8]) -> Bound<'py, PyBytes> {
    PyBytes::new(py, &crate::link::framing::frame(message))
}

/// Whether these bytes open a cross domain policy request.
#[pyfunction]
fn is_policy_request(data: &[u8]) -> bool {
    crate::link::crossdomain::is_policy_request(data)
}

/// The policy response to send back, NUL terminator included.
#[pyfunction]
fn policy_response<'py>(py: Python<'py>) -> Bound<'py, PyBytes> {
    PyBytes::new(py, crate::link::crossdomain::RESPONSE)
}

/// Watches the head of one connection for a policy request, for transports
/// that hand over bytes rather than let them be peeked.
#[pyclass(frozen)]
pub struct PolicySnifferPy {
    inner: RwLock<crate::link::crossdomain::Sniffer>,
}

#[pymethods]
impl PolicySnifferPy {
    #[new]
    fn new() -> Self {
        Self {
            inner: RwLock::new(crate::link::crossdomain::Sniffer::new()),
        }
    }

    /// Offers the next bytes off the wire.
    fn feed<'py>(&self, py: Python<'py>, data: &[u8]) -> PyResult<Bound<'py, PyAny>> {
        let sniff = write(&self.inner, py)?.feed(data);
        Ok(pythonize(py, &sniff)?)
    }

    /// Whether the answer is still open. Once it is not, bytes can go straight
    /// on and the sniffer can be skipped for the rest of the connection.
    #[getter]
    fn is_watching(&self, py: Python<'_>) -> PyResult<bool> {
        Ok(read(&self.inner, py)?.is_watching())
    }

    /// Whether the connection that just dropped was one we hung up on after
    /// answering. Watches again either way.
    fn hung_up(&self, py: Python<'_>) -> PyResult<bool> {
        Ok(write(&self.inner, py)?.hung_up())
    }

    /// Starts over, for a sniffer reused across connections.
    fn reset(&self, py: Python<'_>) -> PyResult<()> {
        write(&self.inner, py)?.reset();
        Ok(())
    }
}

fn add_int_enum(m: &Bound<'_, PyModule>, name: &str, table: &[(&str, i32)]) -> PyResult<()> {
    let py = m.py();
    let members = PyList::new(py, table.iter().copied())?;
    let cls = py
        .import("enum")?
        .getattr("IntEnum")?
        .call1((name, members))?;
    cls.setattr("__module__", m.name()?)?;
    m.add(name, cls)
}

macro_rules! add_int_enums {
    ($m:expr, $($ty:ident),+ $(,)?) => {$(
        add_int_enum($m, stringify!($ty), $ty::TABLE)?;
    )+};
}

#[pymodule(gil_used = false)]
#[pyo3(name = "bronze_monkey")]
fn bronze_monkey_py(m: &Bound<'_, PyModule>) -> PyResult<()> {
    crate::log_library_loaded();
    m.add_class::<BMEnginePy>()?;
    m.add_class::<SchemeAssemblerPy>()?;
    m.add_class::<FramerPy>()?;
    m.add_class::<HandshakerPy>()?;
    m.add_class::<PolicySnifferPy>()?;
    add_int_enums!(
        m,
        DeviceType,
        PacketType,
        EndpointMode,
        TouchState,
        ControlMode,
        ChannelType,
        BMReliability,
        LinkRole,
        LogLevel,
        Sensor,
        TouchPhase,
        VersionCheck
    );
    m.add_function(wrap_pyfunction!(handshake, m)?)?;
    m.add_function(wrap_pyfunction!(inspect_wire, m)?)?;
    m.add_function(wrap_pyfunction!(build_wire, m)?)?;
    m.add_function(wrap_pyfunction!(frame, m)?)?;
    m.add_function(wrap_pyfunction!(is_policy_request, m)?)?;
    m.add_function(wrap_pyfunction!(policy_response, m)?)?;
    m.add_function(wrap_pyfunction!(configure_logging, m)?)?;
    m.add_function(wrap_pyfunction!(set_log_level, m)?)?;
    m.add_function(wrap_pyfunction!(take_logs, m)?)?;
    m.add_function(wrap_pyfunction!(generate_device_id, m)?)?;
    m.add_function(wrap_pyfunction!(generate_app_id, m)?)?;
    m.add_function(wrap_pyfunction!(parse_control_scheme_xml, m)?)?;
    m.add_function(wrap_pyfunction!(version_info, m)?)?;
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    m.add("MAX_MESSAGE_LEN", crate::link::framing::MAX_MESSAGE_LEN)?;
    Ok(())
}

/// Tracks the version exchange for one connection.
#[pyclass(frozen)]
pub struct HandshakerPy {
    inner: RwLock<crate::link::negotiation::Handshaker>,
}

#[pymethods]
impl HandshakerPy {
    /// role is 0 to speak first, 1 to wait and answer. The versions default to
    /// the library's own; pass a pair to stand in as a different build.
    #[new]
    #[pyo3(signature = (role, current=None, minimum=None))]
    fn new(
        role: i32,
        current: Option<(u8, u8, u16)>,
        minimum: Option<(u8, u8, u16)>,
    ) -> PyResult<Self> {
        let role = crate::link::negotiation::LinkRole::from_code(role)?;
        let inner = match (current, minimum) {
            (Some(c), Some(m)) => crate::link::negotiation::Handshaker::with_version(
                role,
                crate::codec::externals::handshake::Handshake::new(
                    BMVersion::new(c.0, c.1, c.2),
                    BMVersion::new(m.0, m.1, m.2),
                ),
            ),
            _ => crate::link::negotiation::Handshaker::new(role),
        };
        Ok(Self {
            inner: RwLock::new(inner),
        })
    }

    /// What to send now the connection is up, empty when there is nothing.
    fn on_connect<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyBytes>> {
        let bytes = write(&self.inner, py)?.on_connect().unwrap_or_default();
        Ok(PyBytes::new(py, &bytes))
    }

    fn on_message<'py>(&self, py: Python<'py>, data: &[u8]) -> PyResult<Bound<'py, PyAny>> {
        let outcome = write(&self.inner, py)?.on_message(data);
        Ok(pythonize(py, &outcome)?)
    }

    #[getter]
    fn is_complete(&self, py: Python<'_>) -> PyResult<bool> {
        Ok(read(&self.inner, py)?.is_complete())
    }

    fn reset(&self, py: Python<'_>) -> PyResult<()> {
        write(&self.inner, py)?.reset();
        Ok(())
    }
}
