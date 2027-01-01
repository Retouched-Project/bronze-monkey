// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 ddavef/KinteLiX bronze-monkey

use prost::Message;
use serde_bytes::Bytes;

use crate::codec::externals::bm_version::BMVersion;
use crate::codec::externals::handshake::Handshake;
use crate::controls::assembler::{SchemeAssembler, SchemeOffer};
use crate::controls::parser::BMApplicationSchemeParser;
use crate::engine::events::{Arrival, Command};
use crate::engine::processing::Engine;
use crate::error::{ErrorCode, coded};
use crate::link::crossdomain::PolicySniffer;
use crate::link::framing::Framer;
use crate::link::negotiation::{Handshaker, LinkRole};
use crate::logging::{LogConfig, LogLevel};

use super::{Out, bytes, call, fill, free, guard, into_handle, last_error, succeeds, unpack, with};

#[unsafe(no_mangle)]
pub extern "C" fn bm_last_error_code() -> i32 {
    last_error(|e| e.code.code()).unwrap_or(0)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_last_error_message(out_ptr: *mut *mut u8, out_len: *mut usize) -> bool {
    let Ok(out) = Out::new(out_ptr, out_len) else {
        return false;
    };
    let Some(message) = last_error(|e| e.message.clone()) else {
        return false;
    };
    out.write(message.into_bytes()).is_ok()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_buffer_free(ptr: *mut u8, len: usize) {
    guard(|| {
        if !ptr.is_null() && len > 0 {
            drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) });
        }
        Ok(())
    });
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_version_info(out_ptr: *mut *mut u8, out_len: *mut usize) -> bool {
    succeeds(|| Out::new(out_ptr, out_len)?.pack(&crate::version::version_info()))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_generate_device_id(out_ptr: *mut *mut u8, out_len: *mut usize) -> bool {
    succeeds(|| {
        Out::new(out_ptr, out_len)?.write(crate::identity::generate_device_id().into_bytes())
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_generate_app_id(out_ptr: *mut *mut u8, out_len: *mut usize) -> bool {
    succeeds(|| Out::new(out_ptr, out_len)?.write(crate::identity::generate_app_id().into_bytes()))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_engine_new(mp_ptr: *const u8, mp_len: usize) -> *mut Engine {
    call(|| Ok(into_handle(Engine::new(unpack(mp_ptr, mp_len)?)?)))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_engine_free(ptr_engine: *mut Engine) {
    free(ptr_engine);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_engine_process_incoming(
    ptr_engine: *mut Engine,
    payload: *const u8,
    payload_len: usize,
    arrival: *const u8,
    arrival_len: usize,
    out_ptr: *mut *mut u8,
    out_len: *mut usize,
) -> bool {
    succeeds(|| {
        let out = Out::new(out_ptr, out_len)?;
        let payload = bytes(payload, payload_len)?;
        // A caller with nothing to say about the transport passes no bytes.
        let arrival = match arrival_len {
            0 => Arrival::default(),
            _ => unpack(arrival, arrival_len)?,
        };
        with(ptr_engine, |engine| {
            out.pack(&engine.process_incoming(payload, &arrival))
        })
    })
}

/// Tells the engine what time it is, in milliseconds on any monotonic clock
/// the caller prefers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_engine_handle_time(
    ptr_engine: *mut Engine,
    now_ms: u64,
    out_ptr: *mut *mut u8,
    out_len: *mut usize,
) -> bool {
    succeeds(|| {
        let out = Out::new(out_ptr, out_len)?;
        with(ptr_engine, |engine| out.pack(&engine.handle_time(now_ms)))
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_engine_emit(
    ptr_engine: *mut Engine,
    cmd_ptr: *const u8,
    cmd_len: usize,
    now_ms: u64,
    has_now: bool,
    out_ptr: *mut *mut u8,
    out_len: *mut usize,
) -> bool {
    succeeds(|| {
        let out = Out::new(out_ptr, out_len)?;
        let command: Command = unpack(cmd_ptr, cmd_len)?;
        with(ptr_engine, |engine| {
            out.pack(&engine.emit(command, has_now.then_some(now_ms))?)
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_engine_registry(
    ptr_engine: *mut Engine,
    out_ptr: *mut *mut u8,
    out_len: *mut usize,
) -> bool {
    succeeds(|| {
        let out = Out::new(out_ptr, out_len)?;
        with(ptr_engine, |engine| out.pack(&engine.registry().snapshot()))
    })
}

/// Everyone waiting to be let in, for a caller that draws them rather than
/// answering the moment they arrive.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_engine_pending_registrations(
    ptr_engine: *mut Engine,
    out_ptr: *mut *mut u8,
    out_len: *mut usize,
) -> bool {
    succeeds(|| {
        let out = Out::new(out_ptr, out_len)?;
        with(ptr_engine, |engine| {
            out.pack(&engine.pending_registrations())
        })
    })
}

/// Applies a msgpack encoded EngineConfig: everything this engine is told about
/// itself, all at once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_engine_configure(
    ptr_engine: *mut Engine,
    mp_ptr: *const u8,
    mp_len: usize,
) -> bool {
    succeeds(|| {
        let config = unpack(mp_ptr, mp_len)?;
        with(ptr_engine, |engine| Ok(engine.configure(config)?))
    })
}

/// Takes a msgpack encoded list of handler names.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_engine_register_button_handlers(
    ptr_engine: *mut Engine,
    mp_ptr: *const u8,
    mp_len: usize,
) -> bool {
    succeeds(|| {
        let handlers: Vec<String> = unpack(mp_ptr, mp_len)?;
        with(ptr_engine, |engine| {
            engine.register_button_handlers(handlers);
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_engine_clear_button_handlers(ptr_engine: *mut Engine) -> bool {
    succeeds(|| {
        with(ptr_engine, |engine| {
            engine.clear_button_handlers();
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_handshake(out_ptr: *mut u8, out_len: usize) -> bool {
    succeeds(|| fill(&Handshake::default_version().to_bytes(), out_ptr, out_len))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_parse_control_scheme_xml(
    xml_ptr: *const u8,
    xml_len: usize,
    out_ptr: *mut *mut u8,
    out_len: *mut usize,
) -> bool {
    succeeds(|| {
        let out = Out::new(out_ptr, out_len)?;
        let scheme = BMApplicationSchemeParser::new()
            .parse(bytes(xml_ptr, xml_len)?)
            .map_err(coded(ErrorCode::BadScheme))?;
        out.write(scheme.encode_to_vec())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn bm_scheme_assembler_new() -> *mut SchemeAssembler {
    call(|| Ok(into_handle(SchemeAssembler::new())))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_scheme_assembler_free(ptr: *mut SchemeAssembler) {
    free(ptr);
}

/// Offers a completed chunk set. Returns 0 when the set is not a control scheme
/// (the caller owns the blob), 1 when consumed with nothing new, 2 when updated
/// (the merged scheme is written to out_scheme and out_initial is set), or -1 on
/// error.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_scheme_assembler_offer(
    ptr: *mut SchemeAssembler,
    set_id_ptr: *const u8,
    set_id_len: usize,
    blob_ptr: *const u8,
    blob_len: usize,
    out_scheme_ptr: *mut *mut u8,
    out_scheme_len: *mut usize,
    out_initial: *mut bool,
) -> i32 {
    call(|| {
        let out = Out::new(out_scheme_ptr, out_scheme_len)?;
        let set_id = std::str::from_utf8(bytes(set_id_ptr, set_id_len)?)
            .map_err(coded(ErrorCode::InvalidArgument))?;
        let blob = bytes(blob_ptr, blob_len)?;
        with(ptr, |assembler| match assembler.offer(set_id, blob) {
            SchemeOffer::Updated(update) => {
                out.write(update.scheme)?;
                if !out_initial.is_null() {
                    unsafe { *out_initial = update.initial };
                }
                Ok(2)
            }
            SchemeOffer::Consumed => Ok(1),
            SchemeOffer::NotScheme => Ok(0),
        })
    })
}

/// Writes the current merged scheme to out and returns true, or returns false
/// when no scheme has been assembled yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_scheme_assembler_current(
    ptr: *mut SchemeAssembler,
    out_ptr: *mut *mut u8,
    out_len: *mut usize,
) -> bool {
    call(|| {
        let out = Out::new(out_ptr, out_len)?;
        with(ptr, |assembler| match assembler.current() {
            Some(scheme) => out.write(scheme).map(|()| true),
            None => Ok(false),
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_scheme_assembler_reset(ptr: *mut SchemeAssembler) {
    call(|| {
        with(ptr, |assembler| {
            assembler.reset();
            Ok(())
        })
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn bm_log_configure(level: i32, capacity: usize) -> bool {
    call(|| {
        let level = LogLevel::from_code(level)?;
        Ok(crate::logging::install(LogConfig { level, capacity }))
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn bm_log_set_level(level: i32) -> bool {
    succeeds(|| {
        crate::logging::set_level(LogLevel::from_code(level)?);
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_log_take(out_ptr: *mut *mut u8, out_len: *mut usize) -> bool {
    succeeds(|| Out::new(out_ptr, out_len)?.pack(&crate::logging::take_logs()))
}

/// Reads a frame into a msgpack encoded WireView. Engine free: it allocates no
/// sequence numbers and needs no registered device, so it can run alongside a
/// live session without disturbing it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_inspect_wire(
    data_ptr: *const u8,
    data_len: usize,
    out_ptr: *mut *mut u8,
    out_len: *mut usize,
) -> bool {
    succeeds(|| {
        let out = Out::new(out_ptr, out_len)?;
        let view = crate::inspect::inspect(bytes(data_ptr, data_len)?)
            .map_err(coded(ErrorCode::BadMessage))?;
        out.pack(&view)
    })
}

/// Serializes a msgpack encoded WireView into wire bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_build_wire(
    view_ptr: *const u8,
    view_len: usize,
    out_ptr: *mut *mut u8,
    out_len: *mut usize,
) -> bool {
    succeeds(|| {
        let out = Out::new(out_ptr, out_len)?;
        let view = unpack(view_ptr, view_len)?;
        out.write(crate::inspect::build(view).map_err(coded(ErrorCode::Encode))?)
    })
}

/// The longest message the library will accept, for callers that want to pass
/// it back to bm_framer_new rather than choose a limit of their own.
#[unsafe(no_mangle)]
pub extern "C" fn bm_max_message_len() -> usize {
    crate::link::framing::MAX_MESSAGE_LEN
}

/// Creates a framer that rejects messages longer than max_len. A limit above
/// the library ceiling is clamped to it.
#[unsafe(no_mangle)]
pub extern "C" fn bm_framer_new(max_len: usize) -> *mut Framer {
    call(|| Ok(into_handle(Framer::with_max_len(max_len))))
}

/// The limit this framer was created with.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_framer_max_len(ptr: *mut Framer) -> usize {
    call(|| with(ptr, |framer| Ok(framer.max_len())))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_framer_free(ptr: *mut Framer) {
    free(ptr);
}

/// Feeds stream bytes and writes back every completed message, msgpack encoded
/// as an array of byte strings. Returns false when the stream is unusable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_framer_feed(
    ptr: *mut Framer,
    data_ptr: *const u8,
    data_len: usize,
    out_ptr: *mut *mut u8,
    out_len: *mut usize,
) -> bool {
    succeeds(|| {
        let out = Out::new(out_ptr, out_len)?;
        let data = bytes(data_ptr, data_len)?;
        with(ptr, |framer| {
            let messages = framer
                .feed(data)
                .map_err(coded(ErrorCode::MessageTooLong))?;
            let messages: Vec<_> = messages.iter().map(|m| Bytes::new(m)).collect();
            out.pack(&messages)
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_framer_reset(ptr: *mut Framer) {
    call(|| {
        with(ptr, |framer| {
            framer.reset();
            Ok(())
        })
    });
}

/// Writes a message with the length prefix a stream transport needs.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_frame(
    data_ptr: *const u8,
    data_len: usize,
    out_ptr: *mut *mut u8,
    out_len: *mut usize,
) -> bool {
    succeeds(|| {
        let out = Out::new(out_ptr, out_len)?;
        out.write(crate::link::framing::frame(bytes(data_ptr, data_len)?))
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn bm_handshaker_new(role: i32) -> *mut Handshaker {
    call(|| Ok(into_handle(Handshaker::new(LinkRole::from_code(role)?))))
}

#[unsafe(no_mangle)]
pub extern "C" fn bm_handshaker_new_with_version(
    role: i32,
    current_major: u8,
    current_minor: u8,
    current_build: u16,
    minimum_major: u8,
    minimum_minor: u8,
    minimum_build: u16,
) -> *mut Handshaker {
    call(|| {
        let local = Handshake::new(
            BMVersion::new(current_major, current_minor, current_build),
            BMVersion::new(minimum_major, minimum_minor, minimum_build),
        );
        let role = LinkRole::from_code(role)?;
        Ok(into_handle(Handshaker::with_version(role, local)))
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_handshaker_free(ptr: *mut Handshaker) {
    free(ptr);
}

/// Writes what to send now that the connection is up. An empty result means
/// there is nothing to send, which is the normal case for a responder.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_handshaker_on_connect(
    ptr: *mut Handshaker,
    out_ptr: *mut *mut u8,
    out_len: *mut usize,
) -> bool {
    succeeds(|| {
        let out = Out::new(out_ptr, out_len)?;
        with(ptr, |handshaker| {
            out.write(handshaker.on_connect().unwrap_or_default())
        })
    })
}

/// Classifies one message, writing back a msgpack encoded HandshakeOutcome.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_handshaker_on_message(
    ptr: *mut Handshaker,
    data_ptr: *const u8,
    data_len: usize,
    out_ptr: *mut *mut u8,
    out_len: *mut usize,
) -> bool {
    succeeds(|| {
        let out = Out::new(out_ptr, out_len)?;
        let data = bytes(data_ptr, data_len)?;
        with(ptr, |handshaker| out.pack(&handshaker.on_message(data)))
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_handshaker_is_complete(ptr: *mut Handshaker) -> bool {
    call(|| with(ptr, |handshaker| Ok(handshaker.is_complete())))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_handshaker_reset(ptr: *mut Handshaker) {
    call(|| {
        with(ptr, |handshaker| {
            handshaker.reset();
            Ok(())
        })
    });
}

/// Whether these bytes open a cross domain policy request.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_is_policy_request(data_ptr: *const u8, data_len: usize) -> bool {
    call(|| {
        Ok(crate::link::crossdomain::is_policy_request(bytes(
            data_ptr, data_len,
        )?))
    })
}

/// Writes the policy response to send back, NUL terminator included.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_policy_response(out_ptr: *mut *mut u8, out_len: *mut usize) -> bool {
    succeeds(|| Out::new(out_ptr, out_len)?.write(crate::link::crossdomain::RESPONSE.to_vec()))
}

/// Creates a sniffer that watches the head of one connection for a policy
/// request, for transports that hand over bytes rather than let them be peeked.
#[unsafe(no_mangle)]
pub extern "C" fn bm_policy_sniffer_new() -> *mut PolicySniffer {
    call(|| Ok(into_handle(PolicySniffer::new())))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_policy_sniffer_free(ptr: *mut PolicySniffer) {
    free(ptr);
}

/// Offers the next bytes off the wire, writing back a msgpack encoded Sniff.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_policy_sniffer_feed(
    ptr: *mut PolicySniffer,
    data_ptr: *const u8,
    data_len: usize,
    out_ptr: *mut *mut u8,
    out_len: *mut usize,
) -> bool {
    succeeds(|| {
        let out = Out::new(out_ptr, out_len)?;
        let data = bytes(data_ptr, data_len)?;
        with(ptr, |sniffer| out.pack(&sniffer.feed(data)))
    })
}

/// Whether the answer is still open. Once it is not, bytes can go straight on.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_policy_sniffer_is_watching(ptr: *mut PolicySniffer) -> bool {
    call(|| with(ptr, |sniffer| Ok(sniffer.is_watching())))
}

/// Whether the connection that just dropped was one we hung up on after
/// answering. Watches again either way.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_policy_sniffer_hung_up(ptr: *mut PolicySniffer) -> bool {
    call(|| with(ptr, |sniffer| Ok(sniffer.hung_up())))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bm_policy_sniffer_reset(ptr: *mut PolicySniffer) {
    call(|| {
        with(ptr, |sniffer| {
            sniffer.reset();
            Ok(())
        })
    });
}
