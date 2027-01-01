//! This system's encryption, Apple's on a Mac, in a call with the aws-lc that calls use on other systems.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use str0m::change::{SdpAnswer, SdpOffer};
use str0m::crypto::{CryptoProvider, from_feature_flags};
use str0m::media::{Direction, MediaKind, Mid};
use str0m::net::{Protocol, Receive};
use str0m::{Candidate, Event, Input, Output, Rtc};

const SOUND: [u8; 80] = [7; 80];

struct Side {
    rtc: Rtc,
    at: SocketAddr,
    connected: bool,
    heard: usize,
}

impl Side {
    fn new(crypto: CryptoProvider, at: &str, now: Instant) -> Side {
        let at = at.parse().unwrap();
        let mut rtc = Rtc::builder()
            .set_crypto_provider(Arc::new(crypto))
            .clear_codecs()
            .enable_opus(true, false)
            .build(now);
        rtc.add_local_candidate(Candidate::host(at, "udp").unwrap());
        Side {
            rtc,
            at,
            connected: false,
            heard: 0,
        }
    }

    fn sent(&mut self) -> Vec<Vec<u8>> {
        let mut packets = Vec::new();
        loop {
            match self.rtc.poll_output().unwrap() {
                Output::Timeout(_) => return packets,
                Output::Transmit(packet) => packets.push(packet.contents.to_vec()),
                Output::Event(Event::Connected) => self.connected = true,
                Output::Event(Event::MediaData(data)) => {
                    assert_eq!(data.data[..], SOUND);
                    self.heard += 1;
                }
                Output::Event(_) => {}
            }
        }
    }

    fn speak(&mut self, sound: Mid, now: Instant, since: Duration) {
        let Some(writer) = self.rtc.writer(sound) else {
            return;
        };
        let pt = writer.payload_params().next().unwrap().pt();
        writer.write(pt, now, since.into(), SOUND.to_vec()).unwrap();
    }
}

fn call(caller: CryptoProvider, called: CryptoProvider) {
    let start = Instant::now();
    let mut caller = Side::new(caller, "192.0.2.1:1000", start);
    let mut called = Side::new(called, "192.0.2.2:2000", start);
    let mut change = caller.rtc.sdp_api();
    let sound = change.add_media(MediaKind::Audio, Direction::SendRecv, None, None, None);
    let (offer, pending) = change.apply().unwrap();
    let offer = SdpOffer::from_sdp_string(&offer.to_sdp_string()).unwrap();
    let answer = called.rtc.sdp_api().accept_offer(offer).unwrap();
    let answer = SdpAnswer::from_sdp_string(&answer.to_sdp_string()).unwrap();
    caller.rtc.sdp_api().accept_answer(pending, answer).unwrap();

    let (caller_at, called_at) = (caller.at, called.at);
    let step = Duration::from_millis(20);
    for count in 0..500 {
        let since = step * count;
        let now = start + since;
        for side in [&mut caller, &mut called] {
            side.rtc.handle_input(Input::Timeout(now)).unwrap();
        }
        if caller.connected && called.connected {
            caller.speak(sound, now, since);
            called.speak(sound, now, since);
        }
        loop {
            let (out, back) = (caller.sent(), called.sent());
            if out.is_empty() && back.is_empty() {
                break;
            }
            for (packets, from, to) in [
                (out, caller_at, &mut called),
                (back, called_at, &mut caller),
            ] {
                for packet in packets {
                    let received = Receive::new(Protocol::Udp, from, to.at, &packet).unwrap();
                    to.rtc.handle_input(Input::Receive(now, received)).unwrap();
                }
            }
        }
    }
    assert!(caller.connected && called.connected);
    assert!(caller.heard > 100, "the caller heard {}", caller.heard);
    assert!(called.heard > 100, "the called heard {}", called.heard);
}

#[test]
fn a_call_to_another_system_connects() {
    call(from_feature_flags(), str0m_aws_lc_rs::default_provider());
}

#[test]
fn a_call_from_another_system_connects() {
    call(str0m_aws_lc_rs::default_provider(), from_feature_flags());
}

#[test]
fn a_call_between_two_of_this_system_connects() {
    call(from_feature_flags(), from_feature_flags());
}
