//! # Coding Challenges - `whois`
//!
//! - Challenge: <https://codingchallenges.fyi/challenges/challenge-whois>
//! - Status: **meets challenge requirements**
//! - TODO
//!   - Parity with
//!     <https://github.com/apple-oss-distributions/adv_cmds/blob/main/whois/whois.c>
//!   - Check parsers, e.g., <https://github.com/likexian/whois-parser>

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
    let message = args.domain + "\r\n";
    let mut host = String::from(IANA_HOSTNAME);
    let mut response_str = String::new();

    // max 3 hops from iana
    for _ in 0..4 {
        let mut stream = TcpStream::connect((host, 43)).context("couldn't connect tcp")?;
        stream
            .write_all(message.as_bytes())
            .context("couldn't send message")?;
        stream
            .read_to_string(&mut response_str)
            .context("couldn't receive response")?;

        let response = Response::parse(&response_str)?;
        println!("{response_str}");

        match response.refer {
            None => break,
            Some(refer) => {
                println!("\n# {refer}\n");
                host = refer;
                response_str.clear();
            }
        }
    }

    Ok(())
}
