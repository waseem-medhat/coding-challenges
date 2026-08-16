//! Coding Challenges - traceroute
//!
//! - Challenge: <https://codingchallenges.fyi/challenges/challenge-traceroute>
//! - Status: **in progress**
//! - TODO
//!   - Complete challenge
//!
use std::net::ToSocketAddrs;

use anyhow::anyhow;
use clap::Parser;

#[derive(Parser)]
struct Args {
    host: String,

    #[arg(short, long, default_value_t = 64)]
    max_hops: u16,
}

const _DEFAULT_PACKET: &str = "codingchallenges.fyi trace route";

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let addr = (args.host.as_str(), 0)
        .to_socket_addrs()?
        .next()
        .ok_or(anyhow!("couldn't resolve given hostname"))?;

    println!(
        "traceroute to {}.google.com ({}), {} hops max, 32 byte packets",
        args.host,
        addr.ip(),
        args.max_hops,
    );

    Ok(())
}
