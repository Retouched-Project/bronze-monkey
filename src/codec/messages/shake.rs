// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 ddavef/KinteLiX bronze-monkey

use crate::codec::Result;
use crate::codec::bm_stream::BMStream;
use crate::codec::externals::registry;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(from = "()", into = "()")]
pub struct Shake;

impl From<()> for Shake {
    fn from((): ()) -> Self {
        Self
    }
}

impl From<Shake> for () {
    fn from(_: Shake) {}
}

impl Shake {
    pub const CLASS_ID: u32 = registry::BM_CLASS_ID_SHAKE;

    pub fn read_from<B: AsRef<[u8]>>(input: &mut BMStream<B>) -> Result<Self> {
        let _ = input.read_int()?;
        Ok(Self)
    }

    pub fn write_to(&self, out: &mut BMStream<Vec<u8>>) -> Result<()> {
        out.write_int(0)
    }
}
