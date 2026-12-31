// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 ddavef/KinteLiX bronze-monkey

//! Packet building and inspection
//!
//! A read only counterpart to the engine, for debugging and for programs that
//! want to look at the wire directly. Nothing here reads or writes engine
//! state: no sequence numbers are allocated, no device has to be registered,
//! and the same input always produces the same bytes. That is what keeps it
//! from interfering with normal operation, where packets are built through
//! commands and the consumer never sees the wire at all.

use crate::codec::Result;
use crate::codec::bm_stream::BMStream;
use crate::codec::externals::bm_packet::BMPacket;
use crate::codec::externals::bm_version::BMVersion;
use crate::codec::externals::handshake::Handshake;
use crate::codec::object::BMObject;
use crate::engine::protocol::{deserialize_message, serialize_message};
use crate::types::channel_type::ChannelType;
use crate::types::device_type::DeviceType;
use crate::types::packet_type::PacketType;

use serde::{Deserialize, Serialize};

/// Anything that can arrive on a connection. Not every frame is a BMPacket:
/// the version handshake is length prefixed like one but carries two version
/// fields instead of an object, and it is the first thing either side sends.
#[non_exhaustive]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "type")]
#[cfg_attr(target_arch = "wasm32", serde(rename_all_fields = "camelCase"))]
pub enum WireView {
    Handshake {
        current: BMVersion,
        minimum: BMVersion,
    },
    // Boxed only because a packet view dwarfs a pair of version fields.
    Packet(Box<PacketView>),
}

/// A packet with its message left in decoded form.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[cfg_attr(target_arch = "wasm32", serde(rename_all = "camelCase"))]
pub struct PacketView {
    #[serde(default)]
    pub sequence: i32,
    #[serde(default)]
    pub channel: ChannelType,
    #[serde(default)]
    pub timestamp: f64,
    #[serde(default)]
    pub rtt: f64,
    #[serde(default)]
    pub packet_type: PacketType,
    #[serde(default)]
    pub device_type: DeviceType,
    #[serde(default)]
    pub device_id: String,
    #[serde(default)]
    pub device_name: String,
    #[serde(default)]
    pub message: Option<BMObject>,
}

impl PacketView {
    fn into_packet(self) -> Result<BMPacket> {
        let message = match self.message {
            Some(obj) => {
                let mut out = BMStream::new();
                obj.encode_with_marker(&mut out)?;
                Some(out.into_inner())
            }
            None => None,
        };
        Ok(BMPacket {
            sequence: self.sequence,
            channel: self.channel.code(),
            timestamp: self.timestamp,
            rtt: self.rtt,
            packet_type: self.packet_type,
            device_type: self.device_type,
            device_id: self.device_id,
            device_name: self.device_name,
            message,
            address_host: None,
            addr_unreliable_port: 0,
            addr_reliable_port: 0,
        })
    }

    fn from_packet(pkt: BMPacket) -> Result<Self> {
        let message = match &pkt.message {
            Some(msg) if !msg.is_empty() => {
                let mut cur = BMStream::view(msg.as_slice());
                Some(BMObject::decode(&mut cur)?)
            }
            _ => None,
        };
        let channel = ChannelType::from_code(pkt.channel)?;
        Ok(Self {
            sequence: pkt.sequence,
            channel,
            timestamp: pkt.timestamp,
            rtt: pkt.rtt,
            packet_type: pkt.packet_type,
            device_type: pkt.device_type,
            device_id: pkt.device_id,
            device_name: pkt.device_name,
            message,
        })
    }
}

/// Reads a message into its described form, deciding between a handshake and a
/// packet the same way the engine does. A datagram is already a message; a
/// stream has to be run through a [`crate::link::framing::Framer`] first.
pub fn inspect(message: &[u8]) -> Result<WireView> {
    if let Some(hs) = Handshake::from_message(message) {
        return Ok(WireView::Handshake {
            current: hs.current,
            minimum: hs.minimum,
        });
    }
    let mut pkt = BMPacket::default();
    deserialize_message(message, &mut pkt)?;
    Ok(WireView::Packet(Box::new(PacketView::from_packet(pkt)?)))
}

/// Serializes a described frame as a message, with no length in front.
pub fn build(view: WireView) -> Result<Vec<u8>> {
    match view {
        WireView::Handshake { current, minimum } => {
            Ok(Handshake::new(current, minimum).to_message().to_vec())
        }
        WireView::Packet(packet) => serialize_message(&packet.into_packet()?),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codec::externals::bm_registry_info::BMRegistryInfo;
    use crate::codec::messages::acceleration::Acceleration;
    use crate::codec::messages::bm_encoding::Value;
    use crate::codec::messages::bm_invoke::BMInvoke;
    use crate::devices::bm_address::BMAddress;
    use crate::devices::device_core::DeviceCore;

    // BMPacket { message: BMInvoke { onHostUpdate, [BMRegistryInfo] } }
    fn host_update() -> PacketView {
        let addr = BMAddress::new("192.168.1.10".to_string(), 9080, 9081);
        let mut core = DeviceCore::new(
            "game-1".to_string(),
            "Some Game".to_string(),
            DeviceType::Flash,
        );
        core.address = Some(addr.clone());
        let info = BMRegistryInfo {
            slot_id: 2,
            app_id: "abc123".to_string(),
            current_players: Some(1),
            max_players: Some(4),
            device: core,
            device_address: addr,
        };
        PacketView {
            sequence: 7,
            channel: ChannelType::Message,
            timestamp: 1234.5,
            rtt: 0.0,
            packet_type: PacketType::Data,
            device_type: DeviceType::Server,
            device_id: "server".to_string(),
            device_name: "Registry".to_string(),
            message: Some(BMObject::BMInvoke(BMInvoke {
                id: 0,
                method: "onHostUpdate".to_string(),
                return_method: None,
                params: vec![Value::Object(BMObject::BMRegistryInfo(info))],
            })),
        }
    }

    #[test]
    fn round_trips_through_the_wire() {
        let view = host_update();
        let bytes = build(WireView::Packet(Box::new(view.clone()))).unwrap();
        let WireView::Packet(back) = inspect(&bytes).unwrap() else {
            panic!("expected a packet");
        };

        assert_eq!(back.sequence, view.sequence);
        assert_eq!(back.channel, view.channel);
        assert_eq!(back.timestamp, view.timestamp);
        assert_eq!(back.packet_type, view.packet_type);
        assert_eq!(back.device_type, view.device_type);
        assert_eq!(back.device_id, view.device_id);
        assert_eq!(back.device_name, view.device_name);

        let Some(BMObject::BMInvoke(inv)) = back.message else {
            panic!("expected a BMInvoke back");
        };
        assert_eq!(inv.method, "onHostUpdate");
        let [Value::Object(BMObject::BMRegistryInfo(info))] = inv.params.as_slice() else {
            panic!("expected one BMRegistryInfo param");
        };
        assert_eq!(info.slot_id, 2);
        assert_eq!(info.app_id, "abc123");
        assert_eq!(info.device.device_id, "game-1");
        assert_eq!(info.device_address.unreliable_port, 9080);
    }

    #[test]
    fn a_built_message_survives_a_stream() {
        // What build produces is what the framer yields back on the far side.
        let message = build(WireView::Packet(Box::new(host_update()))).unwrap();
        let mut framer = crate::link::framing::Framer::new();
        let out = framer.feed(&crate::link::framing::frame(&message)).unwrap();
        assert_eq!(out, vec![message]);
    }

    #[test]
    fn msgpack_round_trips_the_view() {
        // The C FFI hands these across as msgpack, with no compiler to catch a
        // shape mismatch, so pin that the enum and its payload survive.
        let view = WireView::Packet(Box::new(host_update()));
        let packed = rmp_serde::to_vec_named(&view).unwrap();
        let back: WireView = rmp_serde::from_slice(&packed).unwrap();
        assert_eq!(build(back).unwrap(), build(view).unwrap());

        let hs = WireView::Handshake {
            current: BMVersion::new(1, 7, 0),
            minimum: BMVersion::new(0, 9, 0),
        };
        let packed = rmp_serde::to_vec_named(&hs).unwrap();
        let back: WireView = rmp_serde::from_slice(&packed).unwrap();
        assert_eq!(build(back).unwrap(), build(hs).unwrap());
    }

    #[test]
    fn a_sensor_packet_round_trips() {
        // Sensor objects ride inside a packet like any other message.
        let view = PacketView {
            channel: ChannelType::Acceleration,
            packet_type: PacketType::Data,
            device_type: DeviceType::Android,
            device_id: "phone".to_string(),
            message: Some(BMObject::Acceleration(Acceleration::new(0.5, -0.25, 1.0))),
            ..Default::default()
        };

        let bytes = build(WireView::Packet(Box::new(view))).unwrap();
        let WireView::Packet(back) = inspect(&bytes).unwrap() else {
            panic!("expected a packet");
        };
        assert_eq!(back.channel, ChannelType::Acceleration);
        let Some(BMObject::Acceleration(a)) = back.message else {
            panic!("expected an Acceleration back");
        };
        assert_eq!((a.x, a.y, a.z), (0.5, -0.25, 1.0));
    }

    #[test]
    fn a_handshake_is_not_mistaken_for_a_packet() {
        let bytes = build(WireView::Handshake {
            current: BMVersion::new(1, 7, 0),
            minimum: BMVersion::new(0, 9, 0),
        })
        .unwrap();
        assert_eq!(bytes.len(), 8, "a handshake message carries no length");

        let WireView::Handshake { current, minimum } = inspect(&bytes).unwrap() else {
            panic!("expected a handshake");
        };
        assert_eq!(current, BMVersion::new(1, 7, 0));
        assert_eq!(minimum, BMVersion::new(0, 9, 0));
    }

    #[test]
    fn building_is_pure() {
        // Same view in, same bytes out, however many times it is called.
        let first = build(WireView::Packet(Box::new(host_update()))).unwrap();
        let second = build(WireView::Packet(Box::new(host_update()))).unwrap();
        assert_eq!(first, second);
    }

    #[test]
    fn a_packet_with_no_message_round_trips() {
        let view = PacketView {
            channel: ChannelType::Broadcast,
            packet_type: PacketType::Ping,
            device_id: "me".to_string(),
            ..Default::default()
        };
        let bytes = build(WireView::Packet(Box::new(view))).unwrap();
        let WireView::Packet(back) = inspect(&bytes).unwrap() else {
            panic!("expected a packet");
        };
        assert!(back.message.is_none());
        assert_eq!(back.packet_type, PacketType::Ping);
    }

    #[test]
    fn a_channel_we_do_not_know_is_reported_not_guessed() {
        let pkt = BMPacket {
            channel: 42,
            device_id: "game-1".to_string(),
            ..Default::default()
        };
        let bytes = crate::engine::protocol::serialize_message(&pkt).unwrap();

        assert!(inspect(&bytes).is_err());
    }

    #[test]
    fn an_undecodable_message_is_reported_not_swallowed() {
        // A well formed packet whose body claims a class id nothing implements.
        let pkt = BMPacket {
            device_id: "game-1".to_string(),
            message: Some(vec![0x01, 0x00, 0x40, 0xff, 0x00]),
            ..Default::default()
        };
        let bytes = crate::engine::protocol::serialize_message(&pkt).unwrap();

        assert!(inspect(&bytes).is_err());
    }
}
