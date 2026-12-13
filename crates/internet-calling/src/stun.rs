//! Just enough STUN (RFC 8489) to learn the address a NAT gives this computer: a Binding Request, and the mapped address in its answer.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

const BINDING_REQUEST: u16 = 0x0001;
const BINDING_SUCCESS: u16 = 0x0101;
const MAGIC_COOKIE: u32 = 0x2112_A442;
const MAPPED_ADDRESS: u16 = 0x0001;
const XOR_MAPPED_ADDRESS: u16 = 0x0020;
const HEADER: usize = 20;

/// A Binding Request with `transaction` as its ID.
pub(crate) fn request(transaction: &[u8; 12]) -> [u8; HEADER] {
    let mut packet = [0; HEADER];
    packet[0..2].copy_from_slice(&BINDING_REQUEST.to_be_bytes());
    packet[4..8].copy_from_slice(&MAGIC_COOKIE.to_be_bytes());
    packet[8..20].copy_from_slice(transaction);
    packet
}

/// The address a Binding success answer to `transaction` gives, if `packet` is one.
pub(crate) fn mapped_address(packet: &[u8], transaction: &[u8; 12]) -> Option<SocketAddr> {
    if packet.len() < HEADER
        || u16::from_be_bytes([packet[0], packet[1]]) != BINDING_SUCCESS
        || packet[4..8] != MAGIC_COOKIE.to_be_bytes()
        || packet[8..20] != transaction[..]
    {
        return None;
    }
    let length = usize::from(u16::from_be_bytes([packet[2], packet[3]]));
    let attributes = packet.get(HEADER..HEADER + length)?;
    let mut plain = None;
    let mut at = 0;
    while at + 4 <= attributes.len() {
        let kind = u16::from_be_bytes([attributes[at], attributes[at + 1]]);
        let size = usize::from(u16::from_be_bytes([attributes[at + 2], attributes[at + 3]]));
        let value = attributes.get(at + 4..at + 4 + size)?;
        match kind {
            XOR_MAPPED_ADDRESS => return address(value, Some(transaction)),
            MAPPED_ADDRESS => plain = address(value, None),
            _ => {}
        }
        at += 4 + size.next_multiple_of(4);
    }
    plain
}

/// An address attribute's value, unmasked with the cookie and `transaction` when it is XOR-MAPPED-ADDRESS.
pub(crate) fn address(value: &[u8], transaction: Option<&[u8; 12]>) -> Option<SocketAddr> {
    let family = *value.get(1)?;
    let mut port = u16::from_be_bytes([*value.get(2)?, *value.get(3)?]);
    let mut mask = [0; 16];
    mask[0..4].copy_from_slice(&MAGIC_COOKIE.to_be_bytes());
    if let Some(transaction) = transaction {
        mask[4..16].copy_from_slice(transaction);
        port ^= (MAGIC_COOKIE >> 16) as u16;
    } else {
        mask = [0; 16];
    }
    let ip = match family {
        0x01 => {
            let bytes: [u8; 4] = value.get(4..8)?.try_into().ok()?;
            let bytes: [u8; 4] = std::array::from_fn(|i| bytes[i] ^ mask[i]);
            IpAddr::V4(Ipv4Addr::from(bytes))
        }
        0x02 => {
            let bytes: [u8; 16] = value.get(4..20)?.try_into().ok()?;
            let bytes: [u8; 16] = std::array::from_fn(|i| bytes[i] ^ mask[i]);
            IpAddr::V6(Ipv6Addr::from(bytes))
        }
        _ => return None,
    };
    Some(SocketAddr::new(ip, port))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TRANSACTION: [u8; 12] = [
        0xb7, 0xe7, 0xa7, 0x01, 0xbc, 0x34, 0xd6, 0x86, 0xfa, 0x87, 0xdf, 0xae,
    ];

    /// A success answer carrying `attribute`, as a server would send it.
    fn answer(attribute: &[u8]) -> Vec<u8> {
        let mut packet = BINDING_SUCCESS.to_be_bytes().to_vec();
        packet.extend((attribute.len() as u16).to_be_bytes());
        packet.extend(MAGIC_COOKIE.to_be_bytes());
        packet.extend(TRANSACTION);
        packet.extend(attribute);
        packet
    }

    #[test]
    fn a_request_is_a_bare_binding_request() {
        let packet = request(&TRANSACTION);
        assert_eq!(packet[0..4], [0x00, 0x01, 0x00, 0x00]);
        assert_eq!(packet[4..8], [0x21, 0x12, 0xa4, 0x42]);
        assert_eq!(packet[8..], TRANSACTION);
    }

    #[test]
    fn the_xor_mapped_address_is_unmasked() {
        // RFC 5769's sample IPv4 answer: 192.0.2.1 port 32853, after a SOFTWARE attribute.
        let mut attributes = vec![0x80, 0x22, 0x00, 0x0b];
        attributes.extend(b"test vector\x20");
        attributes.extend([
            0x00, 0x20, 0x00, 0x08, 0x00, 0x01, 0xa1, 0x47, 0xe1, 0x12, 0xa6, 0x43,
        ]);
        let packet = answer(&attributes);
        assert_eq!(
            mapped_address(&packet, &TRANSACTION),
            Some("192.0.2.1:32853".parse().unwrap())
        );
    }

    #[test]
    fn an_ipv6_address_is_unmasked_with_the_transaction() {
        let ip: Ipv6Addr = "2001:db8:1234:5678:11:2233:4455:6677".parse().unwrap();
        let mut mask = MAGIC_COOKIE.to_be_bytes().to_vec();
        mask.extend(TRANSACTION);
        let mut attribute = vec![0x00, 0x20, 0x00, 0x14, 0x00, 0x02];
        attribute.extend((32853u16 ^ (MAGIC_COOKIE >> 16) as u16).to_be_bytes());
        attribute.extend(
            ip.octets()
                .iter()
                .zip(&mask)
                .map(|(byte, mask)| byte ^ mask),
        );
        assert_eq!(
            mapped_address(&answer(&attribute), &TRANSACTION),
            Some(SocketAddr::new(IpAddr::V6(ip), 32853))
        );
    }

    #[test]
    fn a_plain_mapped_address_serves_when_there_is_no_other() {
        let attribute = [
            0x00, 0x01, 0x00, 0x08, 0x00, 0x01, 0x13, 0x88, 203, 0, 113, 7,
        ];
        assert_eq!(
            mapped_address(&answer(&attribute), &TRANSACTION),
            Some("203.0.113.7:5000".parse().unwrap())
        );
    }

    /// Asks a STUN server on the internet; run by name, with `STUN_SERVER` naming another than Cloudflare's.
    #[test]
    #[ignore = "asks a STUN server on the internet"]
    fn a_stun_server_gives_this_computers_address() {
        use std::net::{ToSocketAddrs, UdpSocket};
        use std::time::Duration;
        let server = std::env::var("STUN_SERVER").unwrap_or("stun.cloudflare.com:3478".into());
        let server = server
            .to_socket_addrs()
            .unwrap()
            .find(SocketAddr::is_ipv4)
            .unwrap();
        let socket = UdpSocket::bind("0.0.0.0:0").unwrap();
        socket
            .set_read_timeout(Some(Duration::from_millis(500)))
            .unwrap();
        let mut buffer = [0; 1500];
        for _ in 0..3 {
            socket.send_to(&request(&TRANSACTION), server).unwrap();
            if let Ok((size, _)) = socket.recv_from(&mut buffer) {
                let mapped = mapped_address(&buffer[..size], &TRANSACTION).unwrap();
                assert!(mapped.is_ipv4() && mapped.port() != 0, "{mapped}");
                return;
            }
        }
        panic!("{server} said nothing");
    }

    #[test]
    fn other_packets_give_nothing() {
        let attribute = [
            0x00, 0x01, 0x00, 0x08, 0x00, 0x01, 0x13, 0x88, 203, 0, 113, 7,
        ];
        let packet = answer(&attribute);
        assert_eq!(mapped_address(&packet, &[0; 12]), None);
        assert_eq!(mapped_address(&packet[..12], &TRANSACTION), None);
        assert_eq!(mapped_address(&request(&TRANSACTION), &TRANSACTION), None);
        let mut truncated = packet.clone();
        truncated.truncate(packet.len() - 2);
        assert_eq!(mapped_address(&truncated, &TRANSACTION), None);
    }
}
