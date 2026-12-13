use super::*;

/// RFC 5769's sample request with long-term authentication.
const SAMPLE: &str = "00010060 2112a442 78ad3433 c6ad72c0 29da412e \
    00060012 e3839ee3 8388e383 aae38383 e382afe3 82b90000 \
    0015001c 662f2f34 39396b39 35346436 4f4c3334 6f4c3946 53547679 36347341 \
    0014000b 6578616d 706c652e 6f726700 \
    00080014 f6702465 6dd64a3e 02b8e071 2e85c9a2 8ca89666";

fn hex(text: &str) -> Vec<u8> {
    let digits: Vec<u8> = text.bytes().filter(u8::is_ascii_hexdigit).collect();
    digits
        .chunks(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

fn sample_server() -> Server {
    Server {
        address: "192.0.2.1:3478".parse().unwrap(),
        // マトリックス, and its password as SASLprep leaves it.
        username: "\u{30de}\u{30c8}\u{30ea}\u{30c3}\u{30af}\u{30b9}".into(),
        password: "TheMatrIX".into(),
    }
}

#[test]
fn a_signed_request_is_written_as_rfc_5769_signs_it() {
    let sample = hex(SAMPLE);
    let transaction: [u8; 12] = sample[8..20].try_into().unwrap();
    let server = sample_server();
    let key = long_term_key(&server, b"example.org");
    let mut writer = Writer::new(0x0001, &transaction);
    writer.attribute(USERNAME, server.username.as_bytes());
    writer.attribute(NONCE, b"f//499k954d6OL34oL9FSTvy64sA");
    writer.attribute(REALM, b"example.org");
    assert_eq!(writer.finish(Some(&key)), sample);
}

#[test]
fn a_signature_is_checked_as_rfc_5769_signs_it() {
    let sample = hex(SAMPLE);
    let key = long_term_key(&sample_server(), b"example.org");
    let message = Message::parse(&sample).unwrap();
    assert_eq!(message.attribute(REALM), Some(&b"example.org"[..]));
    assert!(message.signed_with(&key));
    let mut wrong = key;
    wrong[0] ^= 1;
    assert!(!message.signed_with(&wrong));
    let mut changed = sample.clone();
    changed[60] ^= 1;
    assert!(!Message::parse(&changed).unwrap().signed_with(&key));
}

#[test]
fn only_plain_udp_turn_urls_are_used() {
    let cases = [
        (
            "turn:turn.cloudflare.com:3478?transport=udp",
            Some("turn.cloudflare.com:3478"),
        ),
        (
            "turn:turn.cloudflare.com:443?transport=udp",
            Some("turn.cloudflare.com:443"),
        ),
        ("turn:turn.example", Some("turn.example:3478")),
        ("turn:[2001:db8::1]:3478", Some("[2001:db8::1]:3478")),
        ("turn:[2001:db8::1]", Some("[2001:db8::1]:3478")),
        ("turn:turn.cloudflare.com:3478?transport=tcp", None),
        ("turns:turn.cloudflare.com:5349?transport=tcp", None),
        ("stun:stun.cloudflare.com:3478", None),
        ("turn:", None),
    ];
    for (url, address) in cases {
        assert_eq!(udp_address(url).as_deref(), address, "{url}");
    }
    let relays = [Relay {
        urls: vec![
            "turns:127.0.0.1:5349?transport=tcp".into(),
            "turn:127.0.0.1:3478?transport=udp".into(),
        ],
        username: "user".into(),
        credential: "pass".into(),
    }];
    let found = server(&relays, true).unwrap();
    assert_eq!(found.address, "127.0.0.1:3478".parse().unwrap());
    assert_eq!(server(&relays, false), None);
}

/// A stand-in for a TURN server, answering as RFC 8656 has it.
struct StandIn {
    key: [u8; 16],
    nonce: &'static [u8],
    relayed: SocketAddr,
    /// Answers the next permission request with a stale nonce, once.
    stale_once: bool,
    permitted: Vec<IpAddr>,
    sent: Vec<(SocketAddr, Vec<u8>)>,
    asked: Vec<u16>,
}

const REALM_NAME: &[u8] = b"stand-in";

impl StandIn {
    fn new(server: &Server) -> StandIn {
        StandIn {
            key: long_term_key(server, REALM_NAME),
            nonce: b"first",
            relayed: "203.0.113.5:50000".parse().unwrap(),
            stale_once: false,
            permitted: Vec::new(),
            sent: Vec::new(),
            asked: Vec::new(),
        }
    }

    fn answer(&mut self, packet: &[u8]) -> Option<Vec<u8>> {
        let message = Message::parse(packet).unwrap();
        if message.kind == SEND | INDICATION {
            let to = stun::address(
                message.attribute(XOR_PEER_ADDRESS)?,
                Some(&message.transaction),
            )?;
            if self.permitted.contains(&to.ip()) {
                self.sent
                    .push((to, message.attribute(DATA_VALUE)?.to_vec()));
            }
            return None;
        }
        self.asked.push(message.kind);
        let method = message.kind;
        let refuse = |code: u16, nonce: &[u8]| {
            let mut writer = Writer::new(method | ERROR, &message.transaction);
            writer.attribute(ERROR_CODE, &[0, 0, (code / 100) as u8, (code % 100) as u8]);
            writer.attribute(REALM, REALM_NAME);
            writer.attribute(NONCE, nonce);
            writer.finish(None)
        };
        if !message.signed_with(&self.key) || message.attribute(NONCE) != Some(self.nonce) {
            if message.integrity.is_some() && message.attribute(NONCE) != Some(self.nonce) {
                return Some(refuse(STALE_NONCE, self.nonce));
            }
            return Some(refuse(UNAUTHORIZED, self.nonce));
        }
        if method == CREATE_PERMISSION && self.stale_once {
            self.stale_once = false;
            self.nonce = b"second";
            return Some(refuse(STALE_NONCE, self.nonce));
        }
        let mut writer = Writer::new(method | SUCCESS, &message.transaction);
        match method {
            ALLOCATE => {
                writer.address(XOR_RELAYED_ADDRESS, self.relayed);
                writer.attribute(LIFETIME, &600u32.to_be_bytes());
            }
            REFRESH => writer.attribute(LIFETIME, message.attribute(LIFETIME)?),
            CREATE_PERMISSION => {
                for (kind, value) in &message.attributes {
                    if *kind == XOR_PEER_ADDRESS {
                        self.permitted
                            .push(stun::address(value, Some(&message.transaction))?.ip());
                    }
                }
            }
            _ => return None,
        }
        Some(writer.finish(Some(&self.key)))
    }

    /// A Data indication from `from`, as the server relays it.
    fn relay(&self, from: SocketAddr, data: &[u8]) -> Vec<u8> {
        let mut writer = Writer::new(DATA | INDICATION, &random_transaction());
        writer.address(XOR_PEER_ADDRESS, from);
        writer.attribute(DATA_VALUE, data);
        writer.finish(None)
    }
}

fn test_server() -> Server {
    Server {
        address: "198.51.100.1:3478".parse().unwrap(),
        username: "call-user".into(),
        password: "call-pass".into(),
    }
}

/// Passes what the allocation sends to the stand-in and its answers back, until neither has more to say.
fn exchange(allocation: &mut Allocation, stand_in: &mut StandIn, now: Instant) -> Vec<Relayed> {
    let mut relayed = Vec::new();
    loop {
        let outgoing = allocation.outgoing();
        if outgoing.is_empty() {
            return relayed;
        }
        for packet in outgoing {
            if let Some(answer) = stand_in.answer(&packet) {
                relayed.push(allocation.take(&answer, now));
            }
        }
    }
}

#[test]
fn an_allocation_signs_in_relays_both_ways_and_keeps_alive() {
    let start = Instant::now();
    let server = test_server();
    let mut stand_in = StandIn::new(&server);
    let mut allocation = Allocation::new(server, start);
    let peer: SocketAddr = "192.0.2.77:40000".parse().unwrap();
    // Sent while allocating: the address waits for its permission, the datagram is dropped.
    allocation.wrap(peer, b"early", start);
    exchange(&mut allocation, &mut stand_in, start);
    assert!(allocation.settled());
    assert_eq!(allocation.relayed(), Some(stand_in.relayed));
    assert_eq!(stand_in.permitted, vec![peer.ip()]);
    assert_eq!(stand_in.asked, [ALLOCATE, ALLOCATE, CREATE_PERMISSION]);

    allocation.wrap(peer, b"check", start);
    exchange(&mut allocation, &mut stand_in, start);
    assert_eq!(stand_in.sent, vec![(peer, b"check".to_vec())]);
    let back = stand_in.relay(peer, b"answer");
    assert_eq!(
        allocation.take(&back, start),
        Relayed::Data {
            from: peer,
            data: b"answer".to_vec()
        }
    );

    // A permission lasts five minutes and is asked again a minute early; the allocation is refreshed at half its ten.
    stand_in.asked.clear();
    let later = start + Duration::from_secs(241);
    allocation.tick(later);
    exchange(&mut allocation, &mut stand_in, later);
    assert_eq!(stand_in.asked, [CREATE_PERMISSION]);
    let later = start + Duration::from_secs(301);
    allocation.tick(later);
    exchange(&mut allocation, &mut stand_in, later);
    assert_eq!(stand_in.asked, [CREATE_PERMISSION, REFRESH]);

    stand_in.asked.clear();
    allocation.release(later);
    exchange(&mut allocation, &mut stand_in, later);
    assert_eq!(stand_in.asked, [REFRESH]);
    assert_eq!(allocation.relayed(), None);
}

#[test]
fn a_stale_nonce_is_replaced_and_the_request_sent_again() {
    let now = Instant::now();
    let server = test_server();
    let mut stand_in = StandIn::new(&server);
    stand_in.stale_once = true;
    let mut allocation = Allocation::new(server, now);
    exchange(&mut allocation, &mut stand_in, now);
    allocation.wrap("192.0.2.77:40000".parse().unwrap(), b"check", now);
    exchange(&mut allocation, &mut stand_in, now);
    assert_eq!(
        stand_in.asked,
        [ALLOCATE, ALLOCATE, CREATE_PERMISSION, CREATE_PERMISSION]
    );
    assert_eq!(stand_in.permitted.len(), 1);
}

#[test]
fn wrong_credentials_fail_the_allocation() {
    let now = Instant::now();
    let mut stand_in = StandIn::new(&test_server());
    let mut wrong = test_server();
    wrong.password = "not-it".into();
    let mut allocation = Allocation::new(wrong, now);
    exchange(&mut allocation, &mut stand_in, now);
    assert!(allocation.settled());
    assert_eq!(allocation.relayed(), None);
    assert_eq!(stand_in.asked, [ALLOCATE, ALLOCATE]);
}

#[test]
fn an_unanswered_allocation_is_sent_again_then_given_up() {
    let start = Instant::now();
    let mut allocation = Allocation::new(test_server(), start);
    let mut sent = allocation.outgoing().len();
    let mut now = start;
    for _ in 0..10 {
        now += Duration::from_millis(500);
        allocation.tick(now);
        sent += allocation.outgoing().len();
    }
    assert_eq!(sent, 1 + RESEND_AFTER.len());
    assert!(allocation.settled());
    assert_eq!(allocation.relayed(), None);
}

#[test]
fn an_answer_signed_with_another_key_is_ignored() {
    let now = Instant::now();
    let server = test_server();
    let mut stand_in = StandIn::new(&server);
    let mut allocation = Allocation::new(server, now);
    let first = allocation.outgoing().remove(0);
    let challenge = stand_in.answer(&first).unwrap();
    allocation.take(&challenge, now);
    let signed = allocation.outgoing().remove(0);
    let request = Message::parse(&signed).unwrap();
    let mut forged = Writer::new(ALLOCATE | SUCCESS, &request.transaction);
    forged.address(XOR_RELAYED_ADDRESS, stand_in.relayed);
    let mut wrong = stand_in.key;
    wrong[0] ^= 1;
    assert_eq!(
        allocation.take(&forged.finish(Some(&wrong)), now),
        Relayed::Nothing
    );
    assert!(!allocation.settled());
}
