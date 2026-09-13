//! Coding Challenges - netcat
//!
//! - Challenge: <https://codingchallenges.fyi/challenges/challenge-netcat>
//! - Status: **in progress**
//! - TODO
//!   - Complete challenge
//!

use std::{io::Read, net::TcpListener};

use anyhow::Context;
use clap::Parser;

#[derive(Parser)]
struct Args {
    #[arg(short, default_value_t = false)]
    listen: bool,

    #[arg(short)]
    port: u16,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    if args.listen {
        let tcp_listener = TcpListener::bind(("0.0.0.0", args.port))?;
        for stream in tcp_listener.incoming() {
            let mut stream = stream.context("stream was an error")?;
            let mut resp = vec![];
            stream.read_to_end(&mut resp)?;
            eprintln!("Got data\n{}", String::from_utf8_lossy(&resp));
        }
    }

    Ok(())
}

