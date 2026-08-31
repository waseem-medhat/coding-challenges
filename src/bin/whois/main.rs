//! # Coding Challenges - Port Scanner
//!
//! - Challenge: <https://codingchallenges.fyi/challenges/challenge-port-scanner>
//! - Status: **in progress**
//! - TODO
//!   - Complete challenge
//!   - Testing

mod response;

use std::{
    io::{Read, Write},
    net::TcpStream,
};

use anyhow::Context;
use clap::Parser;

use crate::response::Response;

#[derive(Parser)]
struct Args {
    domain: String,
}

const IANA_HOSTNAME: &str = "whois.iana.org";

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    let mut stream = TcpStream::connect((IANA_HOSTNAME, 43)).context("couldn't connect tcp")?;

    let message = args.domain + "\r\n";
    stream
        .write_all(message.as_bytes())
        .context("couldn't send message")?;

    let mut response_str = String::new();
    stream
        .read_to_string(&mut response_str)
        .context("couldn't receive response")?;

    let response = Response::parse(&response_str)?;
    println!("{response_str}");
    println!("{response:#?}");
    Ok(())
}
