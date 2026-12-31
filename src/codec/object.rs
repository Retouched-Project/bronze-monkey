// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 ddavef/KinteLiX bronze-monkey

use crate::codec::Result;
use crate::codec::bm_stream::BMStream;
use crate::codec::externals::bm_array::BMArray;
use crate::codec::externals::bm_registry_info::BMRegistryInfo;
use crate::codec::messages::acceleration::Acceleration;
use crate::codec::messages::ack_packet::AckPacket;
use crate::codec::messages::bm_byte_chunk::BMByteChunk;
use crate::codec::messages::bm_gyro::BMGyro;
use crate::codec::messages::bm_invoke::BMInvoke;
use crate::codec::messages::bm_parameter::BMParameter;
use crate::codec::messages::dpad_update::DPadUpdate;
use crate::codec::messages::orientation::Orientation;
use crate::codec::messages::ping::Ping;
use crate::codec::messages::shake::Shake;
use crate::codec::messages::string_literal::StringLiteral;
use crate::codec::messages::touch_set::TouchSet;
use crate::devices::bm_address::BMAddress;

use serde::{Deserialize, Serialize};

#[non_exhaustive]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub enum BMObject {
    BMArray(BMArray),
    BMAddress(BMAddress),
    BMRegistryInfo(BMRegistryInfo),
    Acceleration(Acceleration),
    TouchSet(TouchSet),
    AckPacket(AckPacket),
    Ping(Ping),
    StringLiteral(StringLiteral),
    Shake(Shake),
    BMByteChunk(BMByteChunk),
    BMGyro(BMGyro),
    Orientation(Orientation),
    DPadUpdate(DPadUpdate),
    BMInvoke(BMInvoke),
    // Boxed to break the BMObject -> Value -> BMObject recursion
    BMParameter(Box<BMParameter>),
}

impl BMObject {
    pub fn class_id(&self) -> u32 {
        match self {
            BMObject::BMArray(_) => BMArray::CLASS_ID,
            BMObject::BMAddress(_) => BMAddress::CLASS_ID,
            BMObject::BMRegistryInfo(_) => BMRegistryInfo::CLASS_ID,
            BMObject::Acceleration(_) => Acceleration::CLASS_ID,
            BMObject::TouchSet(_) => TouchSet::CLASS_ID,
            BMObject::AckPacket(_) => AckPacket::CLASS_ID,
            BMObject::Ping(_) => Ping::CLASS_ID,
            BMObject::StringLiteral(_) => StringLiteral::CLASS_ID,
            BMObject::Shake(_) => Shake::CLASS_ID,
            BMObject::BMByteChunk(_) => BMByteChunk::CLASS_ID,
            BMObject::BMGyro(_) => BMGyro::CLASS_ID,
            BMObject::Orientation(_) => Orientation::CLASS_ID,
            BMObject::DPadUpdate(_) => DPadUpdate::CLASS_ID,
            BMObject::BMInvoke(_) => BMInvoke::CLASS_ID,
            BMObject::BMParameter(_) => BMParameter::CLASS_ID,
        }
    }

    pub fn decode<B: AsRef<[u8]>>(input: &mut BMStream<B>) -> Result<Self> {
        input.nested(Self::decode_inner)
    }

    fn decode_inner<B: AsRef<[u8]>>(input: &mut BMStream<B>) -> Result<Self> {
        let marker_len = input.read_short()? as usize;
        if marker_len != 1 {
            let bytes = if marker_len > 0 {
                input.read_bytes(marker_len)?
            } else {
                Vec::new()
            };
            let marker = String::from_utf8(bytes).unwrap_or_default();
            return Err(format!("invalid object marker length: {marker_len} ({marker})").into());
        }
        let marker = input.read_bytes(marker_len)?;
        if marker.first().copied() != Some(b'@') {
            let marker_str = String::from_utf8(marker).unwrap_or_default();
            return Err(format!("unknown object marker: {marker_str}").into());
        }

        let id_short = input.read_short()? as u32;

        log::trace!("decode object class_id={id_short}");

        match id_short {
            BMArray::CLASS_ID => Ok(BMObject::BMArray(BMArray::read_from(input)?)),
            BMAddress::CLASS_ID => Ok(BMObject::BMAddress(BMAddress::read_from(input)?)),
            BMRegistryInfo::CLASS_ID => {
                Ok(BMObject::BMRegistryInfo(BMRegistryInfo::read_from(input)?))
            }
            Acceleration::CLASS_ID => Ok(BMObject::Acceleration(Acceleration::read_from(input)?)),
            TouchSet::CLASS_ID => Ok(BMObject::TouchSet(TouchSet::read_from(input)?)),
            AckPacket::CLASS_ID => Ok(BMObject::AckPacket(AckPacket::read_from(input)?)),
            Ping::CLASS_ID => Ok(BMObject::Ping(Ping::read_from(input)?)),
            StringLiteral::CLASS_ID => {
                Ok(BMObject::StringLiteral(StringLiteral::read_from(input)?))
            }
            Shake::CLASS_ID => Ok(BMObject::Shake(Shake::read_from(input)?)),
            BMByteChunk::CLASS_ID => Ok(BMObject::BMByteChunk(BMByteChunk::read_from(input)?)),
            BMGyro::CLASS_ID => Ok(BMObject::BMGyro(BMGyro::read_from(input)?)),
            Orientation::CLASS_ID => Ok(BMObject::Orientation(Orientation::read_from(input)?)),
            DPadUpdate::CLASS_ID => Ok(BMObject::DPadUpdate(DPadUpdate::read_from(input)?)),
            BMInvoke::CLASS_ID => Ok(BMObject::BMInvoke(BMInvoke::read_from(input)?)),
            BMParameter::CLASS_ID => Ok(BMObject::BMParameter(Box::new(BMParameter::read_from(
                input,
            )?))),
            other => Err(format!("unhandled object class_id={other}").into()),
        }
    }

    pub fn encode(&self, out: &mut BMStream<Vec<u8>>) -> Result<()> {
        out.write_short(self.class_id() as i16)?;
        match self {
            BMObject::BMArray(x) => x.write_to(out),
            BMObject::BMAddress(x) => x.write_to(out),
            BMObject::BMRegistryInfo(x) => x.write_to(out),
            BMObject::Acceleration(x) => x.write_to(out),
            BMObject::TouchSet(x) => x.write_to(out),
            BMObject::AckPacket(x) => x.write_to(out),
            BMObject::Ping(x) => x.write_to(out),
            BMObject::StringLiteral(x) => x.write_to(out),
            BMObject::Shake(x) => x.write_to(out),
            BMObject::BMByteChunk(x) => x.write_to(out),
            BMObject::BMGyro(x) => x.write_to(out),
            BMObject::Orientation(x) => x.write_to(out),
            BMObject::DPadUpdate(x) => x.write_to(out),
            BMObject::BMInvoke(x) => x.write_to(out),
            BMObject::BMParameter(p) => p.write_to(out),
        }
    }

    pub fn encode_with_marker(&self, out: &mut BMStream<Vec<u8>>) -> Result<()> {
        out.write_utf("@")?;
        self.encode(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codec::bm_stream::MAX_NESTING_DEPTH;
    use crate::codec::messages::bm_encoding::Value;
    use crate::devices::device_core::DeviceCore;
    use crate::types::device_type::DeviceType;

    fn host(n: usize) -> Value {
        let addr = BMAddress {
            address: format!("192.168.1.{}", n % 256),
            unreliable_port: 4000,
            reliable_port: 4001,
        };
        let mut core = DeviceCore::new(format!("dev-{n}"), format!("Game {n}"), DeviceType::Flash);
        core.address = Some(addr.clone());
        Value::Object(BMObject::BMRegistryInfo(BMRegistryInfo {
            slot_id: 0,
            app_id: "abc123".to_string(),
            current_players: None,
            max_players: None,
            device: core,
            device_address: addr,
        }))
    }

    // Arrays holding one array, `levels` of them, so decoding the outermost
    // reaches exactly `levels` deep.
    fn nest(levels: usize) -> Vec<u8> {
        let mut obj = BMObject::BMArray(BMArray { items: Vec::new() });
        for _ in 1..levels {
            obj = BMObject::BMArray(BMArray {
                items: vec![Value::Object(obj)],
            });
        }
        let mut out = BMStream::new();
        obj.encode_with_marker(&mut out).unwrap();
        out.into_inner()
    }

    #[test]
    fn nesting_at_the_limit_decodes() {
        let bytes = nest(MAX_NESTING_DEPTH);
        assert!(BMObject::decode(&mut BMStream::view(&bytes[..])).is_ok());
    }

    #[test]
    fn nesting_past_the_limit_is_rejected() {
        let bytes = nest(MAX_NESTING_DEPTH + 1);
        let err = BMObject::decode(&mut BMStream::view(&bytes[..])).unwrap_err();
        assert!(
            err.to_string().contains("nesting depth"),
            "rejected for the wrong reason: {err}"
        );
    }

    #[test]
    fn depth_is_released_between_siblings() {
        // Many shallow objects side by side must not add up to the limit.
        let items: Vec<Value> = (0..MAX_NESTING_DEPTH * 4).map(host).collect();
        let obj = BMObject::BMArray(BMArray { items });
        let mut out = BMStream::new();
        obj.encode_with_marker(&mut out).unwrap();
        let bytes = out.into_inner();
        assert!(BMObject::decode(&mut BMStream::view(&bytes[..])).is_ok());
    }

    #[test]
    fn host_list_of_100_round_trips() {
        let items: Vec<Value> = (0..100).map(host).collect();
        let obj = BMObject::BMArray(BMArray { items });

        let mut out = BMStream::new();
        obj.encode_with_marker(&mut out).unwrap();
        let bytes = out.into_inner();

        let mut input = BMStream::view(&bytes[..]);
        let decoded = BMObject::decode(&mut input).unwrap();
        match decoded {
            BMObject::BMArray(a) => assert_eq!(a.items.len(), 100),
            other => panic!("expected BMArray, got {other:?}"),
        }
    }
}
