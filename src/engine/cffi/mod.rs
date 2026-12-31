// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 ddavef/KinteLiX bronze-monkey

use std::any::Any;
use std::cell::RefCell;
use std::panic::{AssertUnwindSafe, catch_unwind};

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::error::{CodedError, ErrorCode, coded};

mod entry;

pub use entry::*;

type Outcome<T> = Result<T, CodedError>;

thread_local! {
    static LAST_ERROR: RefCell<Option<CodedError>> = const { RefCell::new(None) };
}

fn set_last_error(error: Option<CodedError>) {
    let _ = LAST_ERROR.try_with(|last| last.replace(error));
}

fn last_error<T>(read: impl FnOnce(&CodedError) -> T) -> Option<T> {
    LAST_ERROR
        .try_with(|last| last.borrow().as_ref().map(read))
        .ok()
        .flatten()
}

/// What a call returns when it failed.
pub(crate) trait Failure {
    const FAILED: Self;
}

impl Failure for bool {
    const FAILED: Self = false;
}

impl Failure for i32 {
    const FAILED: Self = -1;
}

impl Failure for usize {
    const FAILED: Self = 0;
}

impl<T> Failure for *mut T {
    const FAILED: Self = std::ptr::null_mut();
}

impl Failure for () {
    const FAILED: Self = ();
}

/// Runs one call from C. The last error is about this call from here on, so
/// `false` with no error behind it is an answer rather than a failure.
pub(crate) fn call<R: Failure>(f: impl FnOnce() -> Outcome<R>) -> R {
    set_last_error(None);
    guard(f)
}

/// A call with nothing to return but whether it worked.
fn succeeds(f: impl FnOnce() -> Outcome<()>) -> bool {
    call(|| f().map(|()| true))
}

fn guard<R: Failure>(f: impl FnOnce() -> Outcome<R>) -> R {
    let error = match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(value)) => return value,
        Ok(Err(error)) => error,
        Err(panic) => describe(panic),
    };
    set_last_error(Some(error));
    R::FAILED
}

fn describe(panic: Box<dyn Any + Send>) -> CodedError {
    let reason = panic
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| panic.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("no reason given");
    CodedError::new(
        ErrorCode::Panicked,
        format!("the library panicked: {reason}"),
    )
}

/// What a pointer handed to C really points at. The object comes first, in C
/// layout, so the same pointer is also one to the type the header names.
#[repr(C)]
struct Handle<T> {
    object: T,
    panicked: bool,
}

fn into_handle<T>(object: T) -> *mut T {
    Box::into_raw(Box::new(Handle {
        object,
        panicked: false,
    }))
    .cast()
}

/// Lends the object to `f`. A panic in there skips the line that clears the
/// mark, so the object stays refused from then on.
fn with<T, R>(ptr: *mut T, f: impl FnOnce(&mut T) -> Outcome<R>) -> Outcome<R> {
    let Some(handle) = (unsafe { ptr.cast::<Handle<T>>().as_mut() }) else {
        return Err(CodedError::new(
            ErrorCode::InvalidArgument,
            "the handle is null",
        ));
    };
    if handle.panicked {
        return Err(CodedError::untrusted());
    }
    handle.panicked = true;
    let outcome = f(&mut handle.object);
    handle.panicked = false;
    outcome
}

/// Leaves the last error alone, so cleaning up cannot hide what went wrong.
fn free<T>(ptr: *mut T) {
    guard(|| {
        if !ptr.is_null() {
            drop(unsafe { Box::from_raw(ptr.cast::<Handle<T>>()) });
        }
        Ok(())
    });
}

fn bytes<'a>(ptr: *const u8, len: usize) -> Outcome<&'a [u8]> {
    if len == 0 {
        return Ok(&[]);
    }
    if ptr.is_null() {
        return Err(CodedError::new(
            ErrorCode::InvalidArgument,
            format!("the input is null but {len} bytes long"),
        ));
    }
    Ok(unsafe { std::slice::from_raw_parts(ptr, len) })
}

fn unpack<T: DeserializeOwned>(ptr: *const u8, len: usize) -> Outcome<T> {
    rmp_serde::from_slice(bytes(ptr, len)?).map_err(coded(ErrorCode::InvalidPayload))
}

pub(crate) fn null_output() -> CodedError {
    CodedError::new(ErrorCode::InvalidArgument, "an output pointer is null")
}

/// Where a call writes its answer. Made before the work is done, so nothing
/// changes when the answer would have nowhere to go.
struct Out {
    ptr: *mut *mut u8,
    len: *mut usize,
}

impl Out {
    fn new(ptr: *mut *mut u8, len: *mut usize) -> Outcome<Self> {
        if ptr.is_null() || len.is_null() {
            return Err(null_output());
        }
        unsafe {
            *ptr = std::ptr::null_mut();
            *len = 0;
        }
        Ok(Self { ptr, len })
    }

    fn write(self, answer: Vec<u8>) -> Outcome<()> {
        if !answer.is_empty() {
            let answer = Box::leak(answer.into_boxed_slice());
            unsafe {
                *self.len = answer.len();
                *self.ptr = answer.as_mut_ptr();
            }
        }
        Ok(())
    }

    fn pack<T: Serialize>(self, answer: &T) -> Outcome<()> {
        self.write(rmp_serde::to_vec_named(answer).map_err(coded(ErrorCode::Encode))?)
    }
}

/// Copies into a buffer the caller owns, for answers of a fixed size.
pub(crate) fn fill(answer: &[u8], out: *mut u8, out_len: usize) -> Outcome<()> {
    if out.is_null() {
        return Err(null_output());
    }
    if out_len < answer.len() {
        return Err(CodedError::new(
            ErrorCode::InvalidArgument,
            format!(
                "the output has room for {out_len} bytes but needs {}",
                answer.len()
            ),
        ));
    }
    unsafe { std::ptr::copy_nonoverlapping(answer.as_ptr(), out, answer.len()) };
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codec::externals::registry::{bm_registry_has, bm_registry_name};
    use crate::controls::assembler::SchemeAssembler;
    use crate::devices::device_core::DeviceCore;
    use crate::engine::events::Command;
    use crate::engine::processing::Engine;
    use crate::link::framing::Framer;
    use crate::link::negotiation::Handshaker;
    use crate::types::device_type::DeviceType;
    use std::ptr::{null, null_mut};

    /// An answer the caller took, freed the way C would.
    struct Answer {
        ptr: *mut u8,
        len: usize,
    }

    impl Answer {
        fn new() -> Self {
            Self {
                ptr: null_mut(),
                len: 0,
            }
        }

        fn bytes(&self) -> &[u8] {
            bytes(self.ptr, self.len).unwrap()
        }
    }

    impl Drop for Answer {
        fn drop(&mut self) {
            unsafe { bm_buffer_free(self.ptr, self.len) };
        }
    }

    fn last() -> Option<(ErrorCode, String)> {
        let mut answer = Answer::new();
        let told = unsafe { bm_last_error_message(&mut answer.ptr, &mut answer.len) };
        let code = bm_last_error_code();
        assert_eq!(told, code != 0, "a code and a message come together");
        told.then(|| {
            (
                ErrorCode::from_code(code).unwrap(),
                String::from_utf8(answer.bytes().to_vec()).unwrap(),
            )
        })
    }

    fn refused(failed: bool, code: ErrorCode) -> String {
        assert!(failed, "the call was accepted");
        let (given, message) = last().expect("a refusal says why");
        assert_eq!(given, code, "{message}");
        assert!(!message.is_empty());
        message
    }

    fn engine() -> *mut Engine {
        let device = DeviceCore::new("pad".into(), "Pad".into(), DeviceType::Android);
        let device = rmp_serde::to_vec_named(&device).unwrap();
        let engine = unsafe { bm_engine_new(device.as_ptr(), device.len()) };
        assert!(!engine.is_null(), "{:?}", last());
        engine
    }

    fn emit(engine: *mut Engine, command: &Command, answer: &mut Answer) -> bool {
        let command = rmp_serde::to_vec_named(command).unwrap();
        unsafe {
            bm_engine_emit(
                engine,
                command.as_ptr(),
                command.len(),
                0,
                false,
                &mut answer.ptr,
                &mut answer.len,
            )
        }
    }

    #[test]
    fn every_way_of_misusing_a_pointer_says_so() {
        use ErrorCode::InvalidArgument;
        let mut answer = Answer::new();
        let framer = bm_framer_new(16);
        unsafe {
            for (ptr, data, len, out) in [
                (null_mut(), b"x".as_ptr(), 1, &mut answer.ptr as *mut _),
                (framer, null(), 1, &mut answer.ptr as *mut _),
                (framer, b"x".as_ptr(), 1, null_mut()),
            ] {
                let fed = bm_framer_feed(ptr, data, len, out, &mut answer.len);
                refused(!fed, InvalidArgument);
            }
            refused(bm_framer_max_len(null_mut()) == 0, InvalidArgument);
            bm_framer_reset(null_mut());
            refused(true, InvalidArgument);
            refused(
                !bm_handshaker_is_complete(null_mut::<Handshaker>()),
                InvalidArgument,
            );
            refused(!bm_version_info(null_mut(), null_mut()), InvalidArgument);
            refused(
                !bm_engine_handshake([0u8; 11].as_mut_ptr(), 11),
                InvalidArgument,
            );
            refused(bm_registry_name(1, null_mut(), 8) == 0, InvalidArgument);
            refused(bm_handshaker_new(7).is_null(), InvalidArgument);
            refused(!bm_log_set_level(0), InvalidArgument);
            bm_framer_free(framer);
        }
    }

    #[test]
    fn a_scheme_with_nowhere_to_go_is_not_swallowed() {
        const XML: &[u8] = b"<BMApplicationScheme width=\"480\" height=\"320\"/>";
        let set_id = crate::controls::CONTROL_SCHEME_SET_ID;
        let assembler = bm_scheme_assembler_new();
        let mut answer = Answer::new();
        let offer = |out: *mut *mut u8, len: *mut usize| unsafe {
            bm_scheme_assembler_offer(
                assembler,
                set_id.as_ptr(),
                set_id.len(),
                XML.as_ptr(),
                XML.len(),
                out,
                len,
                null_mut(),
            )
        };
        refused(
            offer(null_mut(), null_mut()) == -1,
            ErrorCode::InvalidArgument,
        );
        assert_eq!(offer(&mut answer.ptr, &mut answer.len), 2);
        unsafe { bm_scheme_assembler_free(assembler) };
    }

    #[test]
    fn a_long_message_with_a_nul_in_it_arrives_whole() {
        let engine = engine();
        let target = format!("{}\0end", "x".repeat(2000));
        let mut answer = Answer::new();
        let command = Command::Ping {
            target: target.clone(),
        };
        let message = refused(
            !emit(engine, &command, &mut answer),
            ErrorCode::UnknownDevice,
        );
        assert!(message.contains(&target));
        unsafe { bm_engine_free(engine) };
    }

    #[test]
    fn the_last_error_lasts_until_the_next_call() {
        let framer = bm_framer_new(16);
        refused(bm_handshaker_new(7).is_null(), ErrorCode::InvalidArgument);
        assert!(last().is_some(), "reading it does not use it up");
        unsafe { bm_framer_free(framer) };
        assert!(last().is_some(), "cleaning up does not hide it");
        std::thread::spawn(|| assert!(last().is_none(), "it belongs to its thread"))
            .join()
            .unwrap();

        assert!(!bm_registry_has(9999));
        assert!(last().is_none(), "an honest no is not a failure");
    }

    #[test]
    fn a_framer_hands_over_bytes_and_not_lists_of_numbers() {
        let framer = bm_framer_new(16);
        let stream = crate::link::framing::frame(&[1, 200]);
        let mut answer = Answer::new();
        let fed = unsafe {
            bm_framer_feed(
                framer,
                stream.as_ptr(),
                stream.len(),
                &mut answer.ptr,
                &mut answer.len,
            )
        };
        assert!(fed);
        // A list of one, then two bytes behind the marker for binary data.
        assert_eq!(answer.bytes(), [0x91, 0xC4, 2, 1, 200]);
        unsafe { bm_framer_free(framer) };
    }

    #[test]
    fn having_no_scheme_yet_is_not_an_error() {
        let assembler = bm_scheme_assembler_new();
        let mut answer = Answer::new();
        let current = |ptr: *mut SchemeAssembler, answer: &mut Answer| unsafe {
            bm_scheme_assembler_current(ptr, &mut answer.ptr, &mut answer.len)
        };
        assert!(!current(assembler, &mut answer));
        assert!(last().is_none());
        refused(
            !current(null_mut(), &mut answer),
            ErrorCode::InvalidArgument,
        );
        unsafe { bm_scheme_assembler_free(assembler) };
    }

    #[test]
    fn a_panic_is_reported_and_the_object_stays_refused() {
        let framer = bm_framer_new(16);
        let crash = |reason: &'static str| {
            call(|| {
                with(framer, |_: &mut Framer| -> Outcome<bool> {
                    panic!("{reason}")
                })
            })
        };
        let message = refused(!crash("on purpose"), ErrorCode::Panicked);
        assert!(message.contains("on purpose"), "{message}");

        let mut answer = Answer::new();
        let fed = unsafe { bm_framer_feed(framer, null(), 0, &mut answer.ptr, &mut answer.len) };
        let message = refused(!fed, ErrorCode::Panicked);
        assert!(message.contains("create a new one"), "{message}");

        let other = bm_framer_new(16);
        assert_eq!(unsafe { bm_framer_max_len(other) }, 16);
        unsafe {
            bm_framer_free(other);
            bm_framer_free(framer);
        }
    }

    #[test]
    fn a_refused_command_leaves_the_engine_usable() {
        let engine = engine();
        let mut answer = Answer::new();
        let command = Command::Ping {
            target: String::new(),
        };
        refused(!emit(engine, &command, &mut answer), ErrorCode::EmptyTarget);
        let mut answer = Answer::new();
        assert!(unsafe { bm_engine_registry(engine, &mut answer.ptr, &mut answer.len) });
        assert!(last().is_none());
        unsafe { bm_engine_free(engine) };
    }
}
