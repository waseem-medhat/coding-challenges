//! Coding Challenges - DNS Resolver
//!
//! - Challenge: <https://codingchallenges.fyi/challenges/challenge-dns-resolver>
//! - Status: **in progress**
//! - TODO
//!   - Complete challenge
//!
mod domain;
mod header;
mod message;
mod question;
mod resource_record;

use std::net::UdpSocket;

use anyhow::Context;

use crate::message::{Message, build_query_message};

fn main() -> anyhow::Result<()> {
    let message = build_query_message(String::from("dns.google.com"));
    let socket = UdpSocket::bind("0.0.0.0:0").with_context(|| "couldn't bind socket")?;
    socket
        .send_to(&message, "8.8.8.8:53")
        .with_context(|| "couldn't send message")?;

    let mut resp_buf = [0; 512];
    let (resp_bytes, addr) = socket.recv_from(&mut resp_buf)?;

    for byte in resp_buf {
        print!("{:02x}", byte);
    }

    println!("\n{addr} wrote {resp_bytes} bytes");
    let message = Message::from_bytes(&resp_buf);

    if message.header.is_truncated {
        eprintln!("WARNING: returned message was truncated")
    }

    println!("{:?}", message.header);
    println!("{:?}", message.question);
    println!("{:#?}", message.resource_records);

    Ok(())
}
