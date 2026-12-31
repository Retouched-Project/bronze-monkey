// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 ddavef/KinteLiX bronze-monkey

//! Byte fields
//!
//! Named in `#[serde(with = "Bytes")]`, so that a field crosses as bytes and
//! not as a list of numbers, and the generated types say so.

use serde::{Deserializer, Serializer};

pub(crate) struct Bytes;

impl Bytes {
    pub fn serialize<S: Serializer>(bytes: &[u8], s: S) -> Result<S::Ok, S::Error> {
        serde_bytes::serialize(bytes, s)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<u8>, D::Error> {
        serde_bytes::deserialize(d)
    }
}

pub(crate) struct MaybeBytes;

impl MaybeBytes {
    pub fn serialize<S: Serializer>(bytes: &Option<Vec<u8>>, s: S) -> Result<S::Ok, S::Error> {
        serde_bytes::serialize(bytes, s)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Vec<u8>>, D::Error> {
        serde_bytes::deserialize(d)
    }
}

#[cfg(test)]
mod schema {
    use super::{Bytes, MaybeBytes};
    use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
    use std::borrow::Cow;

    impl JsonSchema for Bytes {
        fn schema_name() -> Cow<'static, str> {
            "Bytes".into()
        }

        fn inline_schema() -> bool {
            true
        }

        fn json_schema(_: &mut SchemaGenerator) -> Schema {
            json_schema!({ "type": "string", "format": "bytes" })
        }
    }

    impl JsonSchema for MaybeBytes {
        fn schema_name() -> Cow<'static, str> {
            "MaybeBytes".into()
        }

        fn inline_schema() -> bool {
            true
        }

        fn json_schema(generator: &mut SchemaGenerator) -> Schema {
            Option::<Bytes>::json_schema(generator)
        }
    }
}
