// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 ddavef/KinteLiX bronze-monkey

/*
 BMVersion packs the version fields into a 32-bit integer as follows:
 vInt = ((major & 0xFF) << 24) | ((minor & 0xFF) << 16) | (build & 0xFFFF)
 The fields are:
 - Major: 8 bits (0-255)
 - Minor: 8 bits (0-255)
 - Build: 16 bits (0-65535)

 The bytes are written in little-endian order, so the arrays below read back
 to front.

 For example:
 Version 1.7.0 is represented as 0x01070000
 The resulting array is:
 [0x00, 0x00, 0x07, 0x01]

 We can also encode a minimum version using the same scheme.
 For example:
 Minimum version 0.9.0 is represented as 0x00090000
 The resulting array is:
 [0x00, 0x00, 0x09, 0x00]
*/

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct BMVersion {
    pub major: u8,
    pub minor: u8,
    pub build: u16,
}

impl BMVersion {
    pub fn new(major: u8, minor: u8, build: u16) -> Self {
        Self {
            major,
            minor,
            build,
        }
    }

    pub fn to_u32(&self) -> u32 {
        ((self.major as u32) << 24) | ((self.minor as u32) << 16) | (self.build as u32 & 0xFFFF)
    }

    pub fn is_at_least(&self, required: &BMVersion) -> bool {
        self.major > required.major
            || (self.major == required.major && self.minor >= required.minor)
    }

    pub fn from_u32(v: u32) -> Self {
        let major = ((v >> 24) & 0xFF) as u8;
        let minor = ((v >> 16) & 0xFF) as u8;
        let build = (v & 0xFFFF) as u16;
        Self {
            major,
            minor,
            build,
        }
    }
}
