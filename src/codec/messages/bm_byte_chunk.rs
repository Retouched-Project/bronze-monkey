// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 ddavef/KinteLiX bronze-monkey

use crate::codec::Result;
use crate::codec::bm_stream::BMStream;
use crate::codec::externals::registry;
use crate::types::bytes::Bytes;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[cfg_attr(target_arch = "wasm32", serde(rename_all = "camelCase"))]
pub struct BMByteChunk {
    pub set_id: String,
    pub start_byte: i32,
    pub chunk_size: i32,
    pub total_size: i32,
    #[serde(with = "Bytes")]
    pub data: Vec<u8>,
}

impl BMByteChunk {
    pub const CLASS_ID: u32 = registry::BM_CLASS_ID_BYTE_CHUNK;

    pub fn read_from<B: AsRef<[u8]>>(input: &mut BMStream<B>) -> Result<Self> {
        let set_id = input.read_utf()?;
        let start_byte = input.read_int()?;
        let chunk_size = input.read_int()?;
        let total_size = input.read_int()?;
        let data = input.read_bytes(chunk_size as usize)?;
        Ok(Self {
            set_id,
            start_byte,
            chunk_size,
            total_size,
            data,
        })
    }

    pub fn write_to(&self, out: &mut BMStream<Vec<u8>>) -> Result<()> {
        out.write_utf(&self.set_id)?;
        out.write_int(self.start_byte)?;
        out.write_int(self.chunk_size)?;
        out.write_int(self.total_size)?;
        out.write_bytes(&self.data)
    }
}
