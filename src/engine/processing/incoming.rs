// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 ddavef/KinteLiX bronze-monkey

use super::{Engine, ReceivedInvoke};
use crate::codec::bm_stream::BMStream;
use crate::codec::externals::bm_packet::BMPacket;
use crate::codec::messages::bm_byte_chunk::BMByteChunk;
use crate::codec::object::BMObject;
use crate::devices::bm_address::BMAddress;
use crate::devices::device_core::DeviceCore;
use crate::engine::device_registry::DeviceRecord;
use crate::engine::events::{Arrival, Event, ProcessOutput};
use crate::engine::protocol::deserialize_message;
use crate::types::packet_type::PacketType;

impl Engine {
    /// Handles one message. A datagram is already one; a stream has to be run
    /// through a [`crate::link::framing::Framer`] first.
    ///
    /// `arrival` is whatever the transport knows about where the bytes came
    /// from. A transport that knows nothing passes `Arrival::default()`.
    pub fn process_incoming(&mut self, message: &[u8], arrival: &Arrival) -> ProcessOutput {
        log::trace!("process_incoming message len={}", message.len());

        let mut out = ProcessOutput::new();
        if message.is_empty() {
            return out;
        }

        let mut pkt = BMPacket::default();
        match deserialize_message(message, &mut pkt) {
            Ok(_) => {
                self.handle_deserialized_packet(&pkt, arrival, &mut out);
            }
            Err(e) => {
                log::warn!("failed to deserialize packet: {}", e);
            }
        }
        if let Some(now_ms) = arrival.now_ms {
            self.advance_clock(now_ms, &mut out);
        }
        out.next_time_ms = self.next_deadline();
        out
    }

    fn handle_deserialized_packet(
        &mut self,
        pkt: &BMPacket,
        arrival: &Arrival,
        out: &mut ProcessOutput,
    ) {
        if let Some(event) = self.note_peer(pkt, arrival) {
            out.events.push(event);
        }
        let sender_id = Some(pkt.device_id.clone());

        if arrival.datagram {
            log::trace!("datagram in from '{}'", pkt.device_id);
        }

        let channel = pkt.channel;
        let pkt_type = pkt.packet_type;

        log::trace!("rx packet type={pkt_type:?} channel={channel}");

        match pkt_type {
            PacketType::Ping => self.handle_ping(pkt, sender_id, arrival, out),
            PacketType::Ack => self.handle_ack(pkt, out),
            PacketType::Data => self.handle_data(pkt, channel, out),
            PacketType::Echo => {} // echo is a round-trip of a sent ping, do nothing
            _ => log::debug!("unhandled packet type {pkt_type:?} channel {channel}"),
        }
    }

    fn handle_ping(
        &mut self,
        pkt: &BMPacket,
        sender_id: Option<String>,
        arrival: &Arrival,
        out: &mut ProcessOutput,
    ) {
        let Some(id) = sender_id else {
            return;
        };

        if self.roles.game() {
            let greeting = self.introduce_to(&id);
            out.outgoings.extend(greeting);
        } else {
            out.outgoings
                .extend(self.make_echo(&id, pkt, arrival.datagram));
        }
    }

    /// Notes that a peer spoke, and where from.
    ///
    /// A packet header names a device and says nothing about where it is, so a
    /// peer already on record is refreshed in place rather than rebuilt.
    fn note_peer(&mut self, pkt: &BMPacket, arrival: &Arrival) -> Option<Event> {
        let announce = self.roles.server();
        let source = arrival.source.as_deref().filter(|s| !s.is_empty());

        if let Some(rec) = self.state.registry.get_mut(&pkt.device_id) {
            if rec.core.device_name != pkt.device_name {
                rec.core.device_name.clone_from(&pkt.device_name);
            }
            rec.core.device_type = pkt.device_type;
            Self::note_source(&mut rec.core, source);
            return announce.then(|| Event::PeerSeen {
                record: rec.clone(),
            });
        }

        let mut core = DeviceCore::new(
            pkt.device_id.clone(),
            pkt.device_name.clone(),
            pkt.device_type,
        );
        Self::note_source(&mut core, source);
        let record = DeviceRecord::new(core, None);
        let seen = announce.then(|| record.clone());
        self.state.registry.upsert(record);
        seen.map(|record| Event::PeerSeen { record })
    }

    /// The host a peer's bytes came from. The port it listens on for datagrams
    /// is its own to declare, and it does that in its ack.
    fn note_source(core: &mut DeviceCore, source: Option<&str>) {
        let Some(source) = source else {
            return;
        };
        match core.address.as_mut() {
            Some(address) if address.address != source => source.clone_into(&mut address.address),
            Some(_) => {}
            None => core.address = Some(BMAddress::new(source.to_string(), 0, 0)),
        }
    }

    fn note_unreliable_port(&mut self, device_id: &str, port: i32) {
        let Some(rec) = self.state.registry.get_mut(device_id) else {
            log::debug!("'{device_id}' announced port {port} before we had a record for it");
            return;
        };
        let known = match rec.core.address.as_mut() {
            Some(address) => std::mem::replace(&mut address.unreliable_port, port),
            None => {
                rec.core.address = Some(BMAddress::new(String::new(), port, 0));
                0
            }
        };
        if known != port {
            log::info!("'{device_id}' takes datagrams on port {port}");
        }
    }

    fn handle_ack(&mut self, pkt: &BMPacket, out: &mut ProcessOutput) {
        let mut udp_port = 0;
        if let Some(msg) = &pkt.message {
            let mut cur = BMStream::view(msg.as_slice());
            match BMObject::decode(&mut cur) {
                Ok(BMObject::AckPacket(ack)) => udp_port = ack.device_address.unreliable_port,
                Ok(_) => {}
                Err(e) => log::debug!("ack decode failed: {e}"),
            }
        }
        if udp_port > 0 {
            self.note_unreliable_port(&pkt.device_id, udp_port);
        }
        let Some(record) = self.state.registry.get(&pkt.device_id).cloned() else {
            return;
        };
        if !self.state.peers_answered.insert(pkt.device_id.clone()) {
            log::debug!("'{}' acked again, already answered", pkt.device_id);
            return;
        }
        out.events.push(Event::PeerConnected { record, udp_port });

        // The ack is a game saying it is ready to be talked to, and it arrives
        // after the version exchange, so this is the first safe moment to open
        // the session.
        if self.roles.controller() && self.controller_policy.session.automatic {
            let target = pkt.device_id.clone();
            out.outgoings.extend(self.make_session_opening(&target));
        }
    }

    fn handle_data(&mut self, pkt: &BMPacket, channel: i32, out: &mut ProcessOutput) {
        if let Some(msg) = &pkt.message
            && !msg.is_empty()
        {
            let mut cur = BMStream::view(msg.as_slice());
            match BMObject::decode(&mut cur) {
                Ok(obj) => match obj {
                    BMObject::BMInvoke(inv) => self.handle_invoke(
                        ReceivedInvoke {
                            method: inv.method,
                            return_method: inv.return_method,
                            params: inv.params,
                        },
                        Some(pkt.device_id.clone()),
                        out,
                    ),
                    BMObject::BMByteChunk(chunk) => {
                        let device_id = pkt.device_id.clone();
                        self.handle_chunk(device_id, chunk, out);
                    }
                    BMObject::TouchSet(ts) => out.events.push(Event::Touch {
                        sender: pkt.device_id.clone(),
                        touches: ts.touches,
                    }),
                    BMObject::Acceleration(a) => out.events.push(Event::Accel {
                        sender: pkt.device_id.clone(),
                        x: a.x,
                        y: a.y,
                        z: a.z,
                    }),
                    BMObject::BMGyro(g) => out.events.push(Event::Gyro {
                        sender: pkt.device_id.clone(),
                        x: g.x,
                        y: g.y,
                        z: g.z,
                    }),
                    BMObject::Orientation(o) => out.events.push(Event::Orientation {
                        sender: pkt.device_id.clone(),
                        x: o.x,
                        y: o.y,
                        z: o.z,
                        w: o.w,
                    }),
                    BMObject::DPadUpdate(d) => out.events.push(Event::DPad {
                        sender: pkt.device_id.clone(),
                        x: d.x,
                        y: d.y,
                    }),
                    _ => {
                        log::debug!("rx data object {:?} channel={}", obj.class_id(), channel);
                    }
                },
                Err(e) => {
                    let head = if msg.len() >= 5 {
                        format!(
                            "{:02x} {:02x} {:02x} {:02x} {:02x}",
                            msg[0], msg[1], msg[2], msg[3], msg[4]
                        )
                    } else {
                        "too short".into()
                    };
                    log::debug!(
                        "rx data message decode failed len={} channel={} head={} err={}",
                        msg.len(),
                        channel,
                        head,
                        e
                    );
                }
            }
        }
    }

    fn handle_chunk(&mut self, device_id: String, chunk: BMByteChunk, out: &mut ProcessOutput) {
        let BMByteChunk { set_id, data, .. } = chunk;
        let (Ok(start), Ok(total)) = (
            usize::try_from(chunk.start_byte),
            usize::try_from(chunk.total_size),
        ) else {
            log::warn!("ignoring a chunk of '{set_id}' with a negative position or size");
            return;
        };

        let held = match self.state.chunk_buffers.get(&set_id) {
            Some(buffer) if start > 0 => buffer.len(),
            _ => 0,
        };
        let end = start.saturating_add(data.len());
        if start > held || end > total {
            log::warn!("ignoring bytes {start}..{end} of '{set_id}', having {held} of {total}");
            return;
        }

        let buffer = self.state.chunk_buffers.entry(set_id.clone()).or_default();
        buffer.resize(held.max(end), 0);
        buffer[start..end].copy_from_slice(&data);

        out.events.push(Event::ChunkProgress {
            device_id: device_id.clone(),
            set_id: set_id.clone(),
            current: end as u32,
            total: total as u32,
        });

        if end == total
            && let Some(blob) = self.state.chunk_buffers.remove(&set_id)
        {
            out.events.push(Event::ChunkComplete {
                device_id,
                set_id,
                blob,
            });
        }
    }

    fn handle_invoke(
        &mut self,
        inv: ReceivedInvoke,
        sender_id: Option<String>,
        out: &mut ProcessOutput,
    ) {
        log::debug!("rx invoke method={}", inv.method);

        let Some(handler) = self.resolve_handler(&inv) else {
            out.events.push(Event::Invoke {
                sender: sender_id,
                method: inv.method,
                return_method: inv.return_method,
                params: inv.params,
            });
            return;
        };

        let mut ctx = super::RpcContext {
            engine: self,
            inv: &inv,
            sender_id: sender_id.as_deref(),
            out,
        };
        handler(&mut ctx);
    }

    pub fn push_registry_update(&mut self, mut record: DeviceRecord) -> Option<Event> {
        if let Some(existing) = self.state.registry.get(record.device_id()) {
            if record.info.is_none() {
                record.info = existing.info.clone();
            }
            // A packet header names a device but says nothing about where it
            // is, so a record built from one must not lose an address.
            if let Some(known) = existing.core.address.clone() {
                record
                    .core
                    .address
                    .get_or_insert_with(BMAddress::default)
                    .fill_gaps_from(&known);
            }
        }

        let seen = self.roles.server().then(|| record.clone());
        self.state.registry.upsert(record);
        seen.map(|record| Event::PeerSeen { record })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codec::externals::bm_registry_info::BMRegistryInfo;
    use crate::config::EngineConfig;
    use crate::engine::events::Via;
    use crate::engine::methods;
    use crate::types::device_type::DeviceType;

    /// A game that will answer with an ack naming the port it listens on.
    fn game_acking(from: &str, unreliable_port: i32) -> Vec<u8> {
        let mut core = DeviceCore::new(from.to_string(), "Game".to_string(), DeviceType::Unity);
        core.address = Some(BMAddress::new("0.0.0.0".to_string(), unreliable_port, 0));
        let mut eng = Engine::new(core).unwrap();
        eng.configure(EngineConfig {
            opens_sessions: false,
            ..Default::default()
        })
        .unwrap();
        eng.push_registry_update(DeviceRecord::new(
            DeviceCore::new("me".to_string(), "Me".to_string(), DeviceType::Android),
            None,
        ));
        eng.make_ack_packet("me").remove(0).message().to_vec()
    }

    fn controller_knowing(game: &str) -> Engine {
        let mut eng = Engine::new(DeviceCore::new(
            "me".to_string(),
            "Me".to_string(),
            DeviceType::Android,
        ))
        .unwrap();
        eng.configure(EngineConfig {
            opens_sessions: false,
            ..Default::default()
        })
        .unwrap();
        eng.push_registry_update(DeviceRecord::new(
            DeviceCore::new(game.to_string(), "Game".to_string(), DeviceType::Unity),
            None,
        ));
        eng
    }

    fn address_of<'a>(eng: &'a Engine, id: &str) -> Option<&'a BMAddress> {
        eng.state.registry.get(id)?.core.address.as_ref()
    }

    /// Any ordinary message from a peer. It names the sender in its header and
    /// carries no address at all.
    fn plain_packet_from(peer: &str) -> Vec<u8> {
        let mut eng = Engine::new(DeviceCore::new(
            peer.to_string(),
            "Game".to_string(),
            DeviceType::Unity,
        ))
        .unwrap();
        eng.push_registry_update(DeviceRecord::new(
            DeviceCore::new("me".to_string(), "Me".to_string(), DeviceType::Android),
            None,
        ));
        eng.make_message_invoke("me", "onHostUpdate", None, Vec::new())
            .remove(0)
            .message()
            .to_vec()
    }

    /// A ping carries a peer's address so the other side can reach it, and one
    /// that came unreliably is asking whether that path works in reverse.
    fn ping_from(peer: &str) -> Vec<u8> {
        let mut eng = Engine::new(DeviceCore::new(
            peer.to_string(),
            "Game".to_string(),
            DeviceType::Unity,
        ))
        .unwrap();
        eng.push_registry_update(DeviceRecord::new(
            DeviceCore::new("me".to_string(), "Me".to_string(), DeviceType::Android),
            None,
        ));
        eng.make_ping_packet("me").remove(0).message().to_vec()
    }

    #[test]
    fn an_echo_goes_back_the_way_the_ping_came() {
        let mut eng = controller_knowing("game");
        eng.configure(EngineConfig {
            opens_sessions: false,
            datagrams: true,
            ..Default::default()
        })
        .unwrap();
        eng.process_incoming(&game_acking("game", 9049), &Arrival::default());

        let ping = ping_from("game");
        let mut sent = BMPacket::default();
        deserialize_message(&ping, &mut sent).expect("a ping is a message");

        let over_stream = eng.process_incoming(&ping, &Arrival::default());
        assert_eq!(over_stream.outgoings.len(), 1);
        assert_eq!(over_stream.outgoings[0].via, Via::Stream);

        // An echo returns what the ping carried.
        let mut echoed = BMPacket::default();
        deserialize_message(over_stream.outgoings[0].message(), &mut echoed)
            .expect("and so is an echo");
        assert_eq!(echoed.packet_type, PacketType::Echo);
        assert_eq!(echoed.sequence, sent.sequence);
        assert_eq!(echoed.timestamp, sent.timestamp);
        assert_eq!(echoed.channel, sent.channel);
        assert_eq!(echoed.message, sent.message);

        let over_datagram = eng.process_incoming(
            &ping,
            &Arrival {
                datagram: true,
                ..Default::default()
            },
        );
        assert_eq!(over_datagram.outgoings.len(), 1);
        assert!(
            over_datagram.outgoings[0].via.is_datagram(),
            "answering a datagram over the stream tells the sender nothing"
        );
    }

    #[test]
    fn a_ping_on_a_channel_we_do_not_know_is_not_echoed() {
        let mut eng = controller_knowing("game");
        eng.process_incoming(&game_acking("game", 9049), &Arrival::default());

        let mut ping = BMPacket::default();
        deserialize_message(&ping_from("game"), &mut ping).expect("a ping is a message");
        ping.channel = 42;
        let ping = crate::engine::protocol::serialize_message(&ping).unwrap();

        assert!(
            eng.process_incoming(&ping, &Arrival::default())
                .outgoings
                .is_empty()
        );
    }

    /// A game recognises a button by the handler name its scheme gave it, and
    /// a controller has no business doing so.
    #[test]
    fn a_registered_handler_turns_an_invoke_into_a_button() {
        let press = invoke_from("phone", "aButton", methods::BUTTON_DOWN);

        let mut game = peer_of("game", DeviceType::Unity);
        game.register_button_handlers(["aButton"]);
        let out = game.process_incoming(&press, &Arrival::default());
        let pressed = out.events.iter().find_map(|e| match e {
            Event::Button {
                handler, pressed, ..
            } => Some((handler.clone(), *pressed)),
            _ => None,
        });
        assert_eq!(pressed, Some(("aButton".to_string(), true)));

        // Nothing was registered, so the same invoke is just an invoke.
        let mut bare = peer_of("game", DeviceType::Unity);
        let out = bare.process_incoming(&press, &Arrival::default());
        assert!(
            !out.events.iter().any(|e| matches!(e, Event::Button { .. })),
            "an unregistered name is not a button"
        );

        // A controller receiving the same invoke is not a game.
        let mut phone = peer_of("game", DeviceType::Android);
        phone.register_button_handlers(["aButton"]);
        let out = phone.process_incoming(&press, &Arrival::default());
        assert!(
            !out.events.iter().any(|e| matches!(e, Event::Button { .. })),
            "only a game reads a button from an invoke"
        );
    }

    fn peer_of(id: &str, kind: DeviceType) -> Engine {
        let mut eng = Engine::new(DeviceCore::new(id.to_string(), id.to_string(), kind)).unwrap();
        eng.configure(EngineConfig {
            opens_sessions: false,
            ..Default::default()
        })
        .unwrap();
        eng
    }

    fn invoke_from(peer: &str, method: &str, state: &str) -> Vec<u8> {
        let mut eng = Engine::new(DeviceCore::new(
            peer.to_string(),
            peer.to_string(),
            DeviceType::Android,
        ))
        .unwrap();
        eng.push_registry_update(DeviceRecord::new(
            DeviceCore::new("game".to_string(), "Game".to_string(), DeviceType::Unity),
            None,
        ));
        eng.make_message_invoke(
            "game",
            method,
            None,
            vec![crate::codec::messages::bm_encoding::Value::String(
                state.to_string(),
            )],
        )
        .remove(0)
        .message()
        .to_vec()
    }

    #[test]
    fn every_control_method_the_table_claims_is_one_the_parser_reads() {
        let control = [
            methods::ENABLE_ACCELEROMETER,
            methods::ENABLE_TOUCH,
            methods::SET_TOUCH_INTERVAL,
            methods::ENABLE_GYRO,
            methods::SET_GYRO_INTERVAL,
            methods::ENABLE_ORIENTATION,
            methods::SET_ORIENTATION_INTERVAL,
            methods::SET_CONTROL_MODE,
            methods::WAIT_FOR_NEW_HOST,
            methods::ON_PORTAL_ID,
        ];

        for method in control {
            let mut eng = controller_knowing("game");
            let out = eng.process_incoming(&invoke_from("me", method, "1"), &Arrival::default());
            assert!(
                out.events
                    .iter()
                    .any(|e| matches!(e, Event::ControlConfig(_))),
                "{method} is claimed but read as nothing"
            );
        }
    }

    #[test]
    fn an_unclaimed_method_is_handed_on_rather_than_swallowed() {
        let mut eng = controller_knowing("game");
        let out = eng.process_incoming(
            &invoke_from("me", "somethingNobodyImplements", "1"),
            &Arrival::default(),
        );
        assert!(
            out.events
                .iter()
                .any(|e| matches!(e, Event::Invoke { method, .. } if method == "somethingNobodyImplements")),
            "an unknown method should arrive as a raw invoke"
        );
    }

    #[test]
    fn a_peer_is_placed_where_its_bytes_came_from() {
        let mut eng = controller_knowing("game");
        eng.process_incoming(
            &game_acking("game", 9080),
            &Arrival {
                source: Some("192.168.1.5".to_string()),
                ..Default::default()
            },
        );

        let address = address_of(&eng, "game").expect("the ack should have placed it");
        // The host is the transport's to report, the port is the peer's to name.
        assert_eq!(address.address, "192.168.1.5");
        assert_eq!(address.unreliable_port, 9080);
    }

    #[test]
    fn a_port_learned_from_an_ack_outlives_the_next_packet() {
        let mut eng = controller_knowing("game");
        eng.process_incoming(&game_acking("game", 9049), &Arrival::default());
        assert_eq!(
            address_of(&eng, "game").map(|a| a.unreliable_port),
            Some(9049)
        );

        // Anything at all from the same peer, carrying no address of its own.
        eng.process_incoming(&plain_packet_from("game"), &Arrival::default());
        assert_eq!(
            address_of(&eng, "game").map(|a| a.unreliable_port),
            Some(9049),
            "a later packet must not erase where the peer can be reached"
        );
    }

    fn controller_opening_sessions(game: &str) -> Engine {
        let mut eng = controller_knowing(game);
        eng.configure(EngineConfig {
            opens_sessions: true,
            screen_width: 1080,
            screen_height: 2160,
            ..Default::default()
        })
        .unwrap();
        eng
    }

    fn greetings(out: &ProcessOutput) -> usize {
        out.events
            .iter()
            .filter(|e| matches!(e, Event::PeerConnected { .. }))
            .count()
    }

    #[test]
    fn an_ack_repeated_until_it_is_answered_opens_one_session() {
        let mut eng = controller_opening_sessions("game");

        let first = eng.process_incoming(&game_acking("game", 9049), &Arrival::default());
        assert_eq!(greetings(&first), 1);
        assert!(
            !first.outgoings.is_empty(),
            "the first ack should open the session"
        );

        for copy in 0..8 {
            let again = eng.process_incoming(
                &game_acking("game", 9049),
                &Arrival {
                    datagram: true,
                    ..Default::default()
                },
            );
            assert_eq!(greetings(&again), 0, "copy {copy} announced the peer again");
            assert!(
                again.outgoings.is_empty(),
                "copy {copy} asked for the scheme again"
            );
        }
    }

    #[test]
    fn a_repeated_ack_still_moves_the_port_it_names() {
        let mut eng = controller_opening_sessions("game");
        eng.process_incoming(&game_acking("game", 9049), &Arrival::default());
        eng.process_incoming(&game_acking("game", 9051), &Arrival::default());

        assert_eq!(
            address_of(&eng, "game").map(|a| a.unreliable_port),
            Some(9051)
        );
    }

    #[test]
    fn a_peer_that_left_is_greeted_again_when_it_comes_back() {
        let mut eng = controller_opening_sessions("game");
        eng.process_incoming(&game_acking("game", 9080), &Arrival::default());
        eng.peer_gone("game");

        eng.push_registry_update(DeviceRecord::new(
            DeviceCore::new("game".to_string(), "Game".to_string(), DeviceType::Unity),
            None,
        ));
        let back = eng.process_incoming(&game_acking("game", 9080), &Arrival::default());

        assert_eq!(
            greetings(&back),
            1,
            "a fresh connection is a fresh greeting"
        );
        assert!(!back.outgoings.is_empty(), "and opens the session again");
    }

    /// A host list says what a host claims about itself. None of it reaches the
    /// record of how to reach that host, which holds only what was observed.
    #[test]
    fn a_host_list_entry_never_reaches_the_observed_address() {
        let mut eng = controller_knowing("game");
        eng.process_incoming(&game_acking("game", 9049), &Arrival::default());

        let mut listed = DeviceCore::new("game".to_string(), "Game".to_string(), DeviceType::Unity);
        listed.address = Some(BMAddress::new("10.0.0.9".to_string(), 0, 8088));
        eng.state.upsert_registry_info(BMRegistryInfo {
            slot_id: 1,
            app_id: "app".to_string(),
            current_players: None,
            max_players: None,
            device: listed,
            device_address: BMAddress::new("10.0.0.9".to_string(), 0, 8088),
        });

        let address = address_of(&eng, "game").expect("the host is still known");
        assert_eq!(
            address.unreliable_port, 9049,
            "the ack named this, a list only claims"
        );
        assert_eq!(address.reliable_port, 0, "nothing observed a reliable port");
        assert_ne!(
            address.address, "10.0.0.9",
            "a claimed host is not a host we found the peer at"
        );

        // What the host claimed is still there for a caller that wants it.
        let claimed = eng
            .registry_info_of("game")
            .expect("the claim is kept whole");
        assert_eq!(claimed.device_address.address, "10.0.0.9");
        assert_eq!(claimed.device_address.reliable_port, 8088);
    }

    #[test]
    fn a_claimed_port_must_not_outrank_an_observed_one() {
        let mut eng = controller_knowing("game");
        eng.process_incoming(&game_acking("game", 9049), &Arrival::default());

        // A host list update arriving later, claiming a different port.
        let mut listed = DeviceCore::new("game".to_string(), "Game".to_string(), DeviceType::Unity);
        listed.address = Some(BMAddress::new("10.0.0.9".to_string(), 1234, 8088));
        eng.state.upsert_registry_info(BMRegistryInfo {
            slot_id: 1,
            app_id: "app".to_string(),
            current_players: None,
            max_players: None,
            device: listed,
            device_address: BMAddress::new("10.0.0.9".to_string(), 1234, 8088),
        });

        assert_eq!(
            address_of(&eng, "game").map(|a| a.unreliable_port),
            Some(9049),
            "the ack observed this port, the list only claims one"
        );
    }

    fn chunk(start_byte: i32, total_size: i32, data: &[u8]) -> Vec<u8> {
        let mut message = BMStream::new();
        BMObject::BMByteChunk(BMByteChunk {
            set_id: "controlScheme".to_string(),
            start_byte,
            chunk_size: data.len() as i32,
            total_size,
            data: data.to_vec(),
        })
        .encode_with_marker(&mut message)
        .unwrap();
        crate::engine::protocol::serialize_message(&BMPacket {
            device_type: DeviceType::Unity,
            device_id: "game".to_string(),
            message: Some(message.into_inner()),
            ..Default::default()
        })
        .unwrap()
    }

    /// Feeds chunks to one engine and returns every set it called whole.
    fn sets_from(chunks: &[Vec<u8>]) -> Vec<Vec<u8>> {
        let mut eng = controller_knowing("game");
        chunks
            .iter()
            .flat_map(|c| eng.process_incoming(c, &Arrival::default()).events)
            .filter_map(|e| match e {
                Event::ChunkComplete { blob, .. } => Some(blob),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_set_is_whole_once_its_last_byte_is_in() {
        assert_eq!(
            sets_from(&[chunk(0, 5, b"ab"), chunk(2, 5, b"cd"), chunk(4, 5, b"e")]),
            [b"abcde"]
        );
        assert_eq!(sets_from(&[chunk(0, 0, b"")]), [b""]);
        assert!(sets_from(&[chunk(0, 5, b"ab"), chunk(2, 5, b"cd")]).is_empty());
    }

    #[test]
    fn a_chunk_that_makes_no_sense_costs_only_itself() {
        let odd = [
            chunk(0, -1, b""),
            chunk(0, i32::MAX, b""),
            chunk(-1, 5, b"x"),
            chunk(i32::MIN, i32::MIN, b"x"),
            chunk(i32::MAX, i32::MAX, b"x"),
            chunk(3, 5, b"xy"),
        ];
        for bad in odd {
            let whole = [bad, chunk(0, 5, b"abc"), chunk(3, 5, b"de")];
            assert_eq!(sets_from(&whole), [b"abcde"]);
        }

        let past_the_end = [chunk(0, 5, b"abc"), chunk(3, 5, b"xyz"), chunk(3, 5, b"de")];
        assert_eq!(sets_from(&past_the_end), [b"abcde"]);
    }

    #[test]
    fn a_set_claiming_a_huge_size_takes_only_what_arrived() {
        let mut eng = controller_knowing("game");
        eng.process_incoming(&chunk(0, i32::MAX, b"abc"), &Arrival::default());
        assert!(eng.state.chunk_buffers["controlScheme"].capacity() < 1024);
    }

    #[test]
    fn a_set_sent_again_leaves_nothing_of_the_first_try() {
        assert_eq!(
            sets_from(&[
                chunk(0, 9, b"abcdefg"),
                chunk(0, 3, b"x"),
                chunk(1, 3, b"yz")
            ]),
            [b"xyz"]
        );
    }

    #[test]
    fn a_relayed_arrival_still_carries_the_port() {
        let mut eng = controller_knowing("game");
        eng.process_incoming(&game_acking("game", 9080), &Arrival::default());

        let address = address_of(&eng, "game").expect("the ack alone should record a port");
        assert_eq!(address.unreliable_port, 9080);
        assert!(
            address.address.is_empty(),
            "a transport that reports no source invents none"
        );
    }
}
