//! Coding Challenges - DNS Resolver
//!
//! - Challenge: <https://codingchallenges.fyi/challenges/challenge-dns-resolver>
//! - Status: **in progress**
//! - TODO
//!   - Complete challenge
//!
mod dns_message;

use std::net::UdpSocket;

use anyhow::Context;

use crate::dns_message::{DnsMessage, build_query_message};

fn main() -> anyhow::Result<()> {
    let message = build_query_message(String::from("dns.google.com"));
    let socket = UdpSocket::bind("0.0.0.0:0").with_context(|| "couldn't bind socket")?;
    socket
        .send_to(&message, "8.8.8.8:53")
        .with_context(|| "couldn't send message")?;

    let mut resp = [0; 512];
    let (resp_bytes, addr) = socket.recv_from(&mut resp)?;

    for byte in resp {
        print!("{:02x}", byte);
    }

    println!("\n{addr} wrote {resp_bytes} bytes");
    DnsMessage::from_response(&resp);

    Ok(())
}
