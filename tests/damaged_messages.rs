// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 ddavef/KinteLiX bronze-monkey

use bronze_monkey::codec::bm_stream::BMStream;
use bronze_monkey::codec::externals::bm_packet::BMPacket;
use bronze_monkey::codec::externals::bm_registry_info::BMRegistryInfo;
use bronze_monkey::codec::messages::ack_packet::AckPacket;
use bronze_monkey::codec::messages::bm_byte_chunk::BMByteChunk;
use bronze_monkey::codec::messages::bm_encoding::Value;
use bronze_monkey::codec::messages::bm_invoke::BMInvoke;
use bronze_monkey::codec::object::BMObject;
use bronze_monkey::config::EngineConfig;
use bronze_monkey::devices::bm_address::BMAddress;
use bronze_monkey::devices::device_core::DeviceCore;
use bronze_monkey::engine::events::{Arrival, Event};
use bronze_monkey::engine::protocol::serialize_message;
use bronze_monkey::engine::{Engine, methods};
use bronze_monkey::types::device_type::DeviceType;
use bronze_monkey::types::packet_type::PacketType;
use std::alloc::{GlobalAlloc, Layout, System};

/// An absurd message size lol
const ABSURD: usize = 16 * 1024 * 1024;

/// Refuse an absurd request or it kills your memory!
struct Frugal;

unsafe impl GlobalAlloc for Frugal {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if layout.size() > ABSURD {
            return std::ptr::null_mut();
        }
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Frugal = Frugal;

/// SplitMix64: small, and the same everywhere.
struct Dice(u64);

impl Dice {
    fn roll(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: usize) -> usize {
        (self.roll() % n as u64) as usize
    }

    fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[self.below(from.len())]
    }

    fn odd_int(&mut self) -> i32 {
        let any = self.roll() as i32;
        self.pick(&[-1, 0, 1, 2, 77, 1000, i32::MIN, i32::MAX, any])
    }
}

fn packet(packet_type: PacketType, message: &BMObject) -> Vec<u8> {
    let mut body = BMStream::new();
    message.encode_with_marker(&mut body).unwrap();
    serialize_message(&BMPacket {
        packet_type,
        device_type: DeviceType::Unity,
        device_id: "peer".to_string(),
        device_name: "Peer".to_string(),
        message: Some(body.into_inner()),
        ..Default::default()
    })
    .unwrap()
}

fn invoke(method: &str, params: Vec<Value>) -> BMObject {
    BMObject::BMInvoke(BMInvoke {
        id: 1,
        method: method.to_string(),
        return_method: Some("back".to_string()),
        params,
    })
}

/// One good message of every kind a device sends.
fn good_messages() -> Vec<Vec<u8>> {
    let peer = DeviceCore::new("peer".to_string(), "Peer".to_string(), DeviceType::Unity);
    let address = BMAddress::new("10.0.0.2".to_string(), 9080, 9081);
    let info = Value::Object(BMObject::BMRegistryInfo(BMRegistryInfo {
        slot_id: 1,
        app_id: "app".to_string(),
        current_players: Some(1),
        max_players: Some(4),
        device: peer.clone(),
        device_address: address.clone(),
    }));

    let mut messages = vec![
        packet(
            PacketType::Ack,
            &BMObject::AckPacket(AckPacket::new(peer, address)),
        ),
        packet(PacketType::Ping, &invoke("ping", vec![])),
    ];
    for (start_byte, data) in [(0, b"<BMApp"), (6, b"licati")] {
        messages.push(packet(
            PacketType::Data,
            &BMObject::BMByteChunk(BMByteChunk {
                set_id: "controlScheme".to_string(),
                start_byte,
                chunk_size: data.len() as i32,
                total_size: 12,
                data: data.to_vec(),
            }),
        ));
    }
    for method in [
        methods::REGISTRY_REGISTER,
        methods::REGISTRY_LIST,
        methods::REGISTRY_RELAY,
        methods::REGISTRY_UPDATE,
        methods::ON_HOST_CONNECTED,
        methods::DEVICE_CONNECT_REQUESTED,
        methods::REQUEST_XML,
        methods::SET_CAPABILITIES,
        methods::SET_CONTROL_MODE,
        methods::SET_TOUCH_INTERVAL,
        methods::SET_RELIABILITY_FOR_TOUCH,
        "nobodyKnowsThis",
    ] {
        for params in [
            vec![],
            vec![info.clone(), Value::String("domain".to_string())],
            vec![Value::I32(1), Value::F32(0.1), Value::Bool(true)],
        ] {
            messages.push(packet(PacketType::Data, &invoke(method, params)));
        }
    }
    messages.push(touches());
    messages
}

fn touches() -> Vec<u8> {
    let mut message = packet(
        PacketType::Data,
        &BMObject::TouchSet(bronze_monkey::codec::messages::touch_set::TouchSet::default()),
    );
    let count_at = message.len() - 4;
    message[count_at..].copy_from_slice(&1i32.to_le_bytes());
    message.extend_from_slice(&[0; 12]);
    message.extend_from_slice(&1i32.to_le_bytes());
    message.extend_from_slice(&7i32.to_le_bytes());
    message
}

fn damage(message: &mut Vec<u8>, dice: &mut Dice) {
    for _ in 0..=dice.below(3) {
        if message.is_empty() {
            return;
        }
        let at = dice.below(message.len());
        match dice.below(5) {
            0 | 1 if at + 4 <= message.len() => {
                message[at..at + 4].copy_from_slice(&dice.odd_int().to_le_bytes());
            }
            2 => message.truncate(at),
            3 => message.insert(at, dice.roll() as u8),
            _ => message[at] = dice.roll() as u8,
        }
    }
}

fn engine(device_type: DeviceType) -> Engine {
    let device = DeviceCore::new("me".to_string(), "Me".to_string(), device_type);
    let mut engine = Engine::new(device).unwrap();
    engine
        .configure(EngineConfig {
            screen_width: 1080,
            screen_height: 1920,
            datagrams: true,
            ..Default::default()
        })
        .unwrap();
    engine
}

fn survives_damage(device_type: DeviceType) {
    let good = good_messages();
    let check = packet(PacketType::Data, &invoke("stillThere", vec![]));

    for case in 0..8_000 {
        let mut dice = Dice(case);
        let mut engine = engine(device_type);
        let survived = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            for step in 0..4 {
                let mut message = good[dice.below(good.len())].clone();
                damage(&mut message, &mut dice);
                engine.process_incoming(
                    &message,
                    &Arrival {
                        source: Some("10.0.0.2".to_string()),
                        datagram: dice.below(2) == 0,
                        now_ms: Some(1 + step * 1000),
                    },
                );
            }
            engine.process_incoming(&check, &Arrival::default()).events
        }));
        let events = survived.unwrap_or_else(|_| panic!("{device_type}: case {case} panicked"));
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::Invoke { method, .. } if method == "stillThere")),
            "{device_type}: after case {case} a good message was lost"
        );
    }
}

#[test]
fn a_controller_survives_damage() {
    survives_damage(DeviceType::Android);
}

#[test]
fn a_game_survives_damage() {
    survives_damage(DeviceType::Unity);
}

#[test]
fn a_server_survives_damage() {
    survives_damage(DeviceType::Server);
}

#[test]
fn every_good_message_is_understood_before_it_is_damaged() {
    for (i, message) in good_messages().iter().enumerate() {
        bronze_monkey::inspect::inspect(message).unwrap_or_else(|e| panic!("message {i}: {e}"));
    }
}
