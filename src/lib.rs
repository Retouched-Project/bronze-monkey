// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 ddavef/KinteLiX bronze-monkey

#[cfg(test)]
mod bindings;
pub mod codec;
pub mod config;
pub mod controls;
pub mod devices;
pub mod engine;
pub mod error;
pub mod identity;
pub mod inspect;
pub mod link;
pub mod logging;
pub mod policy;
pub mod types;
pub mod version;

pub use codec::Error;
pub use codec::Result;
pub use codec::bm_stream;
#[cfg(feature = "pyo3")]
pub use engine::python::*;
pub use error::{CodedError, ErrorCode};

use base64::prelude::*;

const _: () = {
    const fn usable_from_any_thread<T: Send + Sync>() {}
    usable_from_any_thread::<engine::Engine>();
    usable_from_any_thread::<controls::assembler::SchemeAssembler>();
    usable_from_any_thread::<link::Framer>();
    usable_from_any_thread::<link::Handshaker>();
    usable_from_any_thread::<link::crossdomain::PolicySniffer>();
};

pub fn log_library_loaded() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let version = crate::version::version_info();
        log::info!(
            target: "bronze_monkey",
            "Bronze Monkey v{} initialized [BM SDK v{} | min v{}]",
            version.library,
            version.sdk,
            version.sdk_minimum
        );
    });
}

pub fn base64_decode(input: &str) -> std::result::Result<Vec<u8>, base64::DecodeError> {
    BASE64_STANDARD.decode(input)
}

pub fn base64_encode(input: &[u8]) -> String {
    BASE64_STANDARD.encode(input)
}
