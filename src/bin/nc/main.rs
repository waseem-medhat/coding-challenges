//! Coding Challenges - netcat
//!
//! - Challenge: <https://codingchallenges.fyi/challenges/challenge-netcat>
//! - Status: **in progress**
//! - TODO
//!   - Complete challenge
//!

use std::{
    io::Read,
    net::{TcpListener, UdpSocket},
};

use anyhow::Context;
use clap::Parser;

#[derive(Parser)]
struct Args {
    #[arg(short, default_value_t = false)]
    listen: bool,

    #[arg(short, default_value_t = false)]
    udp: bool,

    #[arg(short)]
    port: u16,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    let mut resp = [0u8; 1024];

    if !args.listen {
        unimplemented!()
    }

    if args.udp {
        listen_udp(args.port, &mut resp)
    } else {
        listen_tcp(args.port, &mut resp)
    }
}

fn listen_udp(port: u16, resp: &mut [u8]) -> anyhow::Result<()> {
    let udp_socket = UdpSocket::bind(("0.0.0.0", port))?;
    loop {
        let (read_bytes, _addr) = udp_socket.recv_from(resp)?;
        eprintln!("Got {read_bytes}b\n{}", String::from_utf8_lossy(resp));
    }
}

fn listen_tcp(port: u16, resp: &mut [u8]) -> anyhow::Result<()> {
    let tcp_listener = TcpListener::bind(("0.0.0.0", port))?;
    for stream in tcp_listener.incoming() {
        let mut stream = stream.context("stream was an error")?;
        let read_bytes = stream.read(resp)?;
        eprintln!("Got {read_bytes}b\n{}", String::from_utf8_lossy(resp));
    }
    Ok(())
}
