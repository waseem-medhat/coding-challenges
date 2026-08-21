//! Coding Challenges - DNS Resolver
//!
//! - Challenge: <https://codingchallenges.fyi/challenges/challenge-dns-resolver>
//! - Status: **in progress**
//! - TODO
//!   - Complete challenge
//!   - Testing
//!
mod domain;
mod header;
mod message;
mod question;
mod resource_record;

use std::{
    io::{Read, Write},
    net::{TcpStream, UdpSocket},
};

use anyhow::Context;
use clap::Parser;

use crate::{
    message::{Query, Response},
    resource_record::RecordType,
};

const ADDR_GOOGLE_DNS: &str = "8.8.8.8:53";
const ADDR_ROOT_DNS: &str = "198.41.0.4:53";

#[derive(Parser)]
struct Args {
    /// Domain to look up
    #[arg()]
    domain: String,

    /// Record type
    #[arg(value_enum)]
    record_type: RecordType,

    /// Use TCP for the queries
    #[arg(long, default_value_t = false)]
    tcp: bool,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    // TODO: handle this better
    let addr = match args.record_type {
        RecordType::A => ADDR_GOOGLE_DNS,
        RecordType::NS => ADDR_ROOT_DNS,
    };

    let message = Query::new(&args.domain, args.record_type).to_bytes();
    let mut resp_buf = Vec::with_capacity(512);

    if args.tcp {
        let mut stream = TcpStream::connect(addr).context("couldn't connect tcp")?;
        let len_bytes = u16::try_from(message.len())
            .context("message length didn't fit 2 bytes")?
            .to_be_bytes();

        let mut frame = Vec::with_capacity(message.len() + 2);
        frame.extend_from_slice(&len_bytes);
        frame.extend_from_slice(&message);
        stream.write_all(&frame)?;
        let resp_bytes = stream.read_to_end(&mut resp_buf)?;
        resp_buf.drain(..2);
        println!(
            "TCP response received from {addr}, size: {} bytes",
            resp_bytes - 2
        );
    } else {
        let socket = UdpSocket::bind("0.0.0.0:0").context("couldn't bind socket")?;
        let mut buf = [0u8; 512];
        socket
            .send_to(&message, addr)
            .with_context(|| "couldn't send message")?;
        let (resp_bytes, recv_addr) = socket
            .recv_from(&mut buf)
            .with_context(|| "couldn't receive udp response")?;
        println!("UDP response received from {recv_addr}, size: {resp_bytes} bytes");
        resp_buf.extend_from_slice(&buf);
    }

    let response = Response::from_bytes(resp_buf.as_slice())?;
    let res_header = response.header();
    if res_header.is_truncated {
        eprintln!("WARNING: returned message was truncated");
    }

    println!(
        "ID: {}, Questions: {}, Answers: {}, NS: {}, Additional: {}",
        res_header.id,
        res_header.qd_count,
        res_header.an_count,
        res_header.ns_count,
        res_header.ar_count
    );

    println!("\nQuestions:");
    println!(
        "{}  {}",
        response.question().domain,
        response.question().query_type
    );

    println!("\nAnswer records:");
    for record in response.answer_records() {
        println!("{record}");
    }

    if !response.authority_records().is_empty() {
        println!("\nAuthority records:");
        for record in response.authority_records() {
            println!("{record}");
        }
    }

    if !response.additional_records().is_empty() {
        println!("\nAdditional records:");
        for record in response.additional_records() {
            println!("{record}");
        }
    }

    Ok(())
}
