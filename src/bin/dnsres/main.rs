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

use std::net::UdpSocket;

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
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    // TODO: handle this better
    let addr = match args.record_type {
        RecordType::A => ADDR_GOOGLE_DNS,
        RecordType::NS => ADDR_ROOT_DNS,
    };

    let message = Query::new(&args.domain, args.record_type);
    let socket = UdpSocket::bind("0.0.0.0:0").with_context(|| "couldn't bind socket")?;
    socket
        .send_to(&message.to_bytes(), addr)
        .with_context(|| "couldn't send message")?;

    let mut resp_buf = [0; 512];
    let (resp_bytes, addr) = socket
        .recv_from(&mut resp_buf)
        .with_context(|| "couldn't receive udp response")?;

    let response = Response::from_bytes(&resp_buf)?;
    let res_header = response.header();
    if res_header.is_truncated {
        eprintln!("WARNING: returned message was truncated");
    }
    println!("Response received from {addr}, size: {resp_bytes} bytes");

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
    println!("\nAuthority records:");
    for record in response.authority_records() {
        println!("{record}");
    }
    println!("\nAdditional records:");
    for record in response.additional_records() {
        println!("{record}");
    }

    Ok(())
}
