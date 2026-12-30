// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 ddavef/KinteLiX bronze-monkey

//! Errors as the bindings report them
//!
//! Each operation in the library has an error type of its own. What crosses
//! into another language is always a [`CodedError`]: a code for a program to
//! act on and a message for a person to read.

use crate::config::ConfigError;
use crate::engine::events::EmitError;
use crate::types::coded::{UnknownCode, crosses_as_its_code};

// 0 is left free for "nothing went wrong".
crosses_as_its_code! {
    #[non_exhaustive]
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum ErrorCode {
        InvalidArgument = 1,
        InvalidPayload = 2,
        DeviceIdRequired = 3,
        DeviceTypeRequired = 4,
        ScreenRequired = 5,
        ChunkSize = 6,
        EmptyTarget = 7,
        UnknownDevice = 8,
        NotRegistered = 9,
        Encode = 10,
        BadScheme = 11,
        BadMessage = 12,
        MessageTooLong = 13,
        Panicked = 14,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodedError {
    pub code: ErrorCode,
    pub message: String,
}

impl CodedError {
    pub fn new(code: ErrorCode, message: impl std::fmt::Display) -> Self {
        Self {
            code,
            message: message.to_string(),
        }
    }

    /// For an object that an earlier panic may have left half changed.
    pub(crate) fn untrusted() -> Self {
        Self::new(
            ErrorCode::Panicked,
            "an earlier call panicked while using this object, so it can no longer be \
             trusted; create a new one",
        )
    }
}

impl std::fmt::Display for CodedError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for CodedError {}

/// Gives a code to an error that has none, for `map_err`.
pub(crate) fn coded<E: std::fmt::Display>(code: ErrorCode) -> impl FnOnce(E) -> CodedError {
    move |e| CodedError::new(code, e)
}

impl From<ConfigError> for CodedError {
    fn from(e: ConfigError) -> Self {
        let code = match e {
            ConfigError::DeviceIdRequired => ErrorCode::DeviceIdRequired,
            ConfigError::DeviceTypeRequired => ErrorCode::DeviceTypeRequired,
            ConfigError::ScreenRequired => ErrorCode::ScreenRequired,
            ConfigError::ChunkSize => ErrorCode::ChunkSize,
        };
        Self::new(code, e)
    }
}

impl From<EmitError> for CodedError {
    fn from(e: EmitError) -> Self {
        let code = match e {
            EmitError::EmptyTarget => ErrorCode::EmptyTarget,
            EmitError::UnknownDevice { .. } => ErrorCode::UnknownDevice,
            EmitError::NotRegistered => ErrorCode::NotRegistered,
            EmitError::Encode(_) => ErrorCode::Encode,
            EmitError::BadScheme(_) => ErrorCode::BadScheme,
        };
        Self::new(code, e)
    }
}

impl From<UnknownCode> for CodedError {
    fn from(e: UnknownCode) -> Self {
        Self::new(ErrorCode::InvalidArgument, e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_is_never_a_code() {
        assert!(ErrorCode::TABLE.iter().all(|(_, code)| *code > 0));
    }

    #[test]
    fn the_message_is_the_one_the_library_gave() {
        let e = EmitError::UnknownDevice {
            device_id: "pad".into(),
        };
        let coded = CodedError::from(e.clone());
        assert_eq!(coded.code, ErrorCode::UnknownDevice);
        assert_eq!(coded.to_string(), e.to_string());
    }
}
