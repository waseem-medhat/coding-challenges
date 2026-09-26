//! Coding Challenges - Memcached server
//!
//! - Challenge: <https://codingchallenges.fyi/challenges/challenge-memcached>
//! - Status: **todo**

use std::env;

use anyhow::{Context, bail};

const DEFAULT_PORT: u16 = 11211;

fn main() -> anyhow::Result<()> {
    let port = parse_port_arg()?;

    println!("{port}");
    Ok(())
}

fn parse_port_arg() -> anyhow::Result<u16> {
    let mut args = env::args();

    match args.nth(1) {
        None => return Ok(DEFAULT_PORT),
        Some(flag) if flag != "-p" => bail!("unknown option; only -p is supported"),
        _ => (),
    }

    match args.next() {
        None => bail!("-p provided without a port"),
        Some(port_str) => port_str.parse().context("port must be an intenger"),
    }
}
