//! Coding Challenges - traceroute
//!
//! - Challenge: <https://codingchallenges.fyi/challenges/challenge-traceroute>
//! - Status: **in progress**
//! - TODO
//!   - Complete challenge
//!
use std::{
    mem::MaybeUninit,
    net::{SocketAddr, ToSocketAddrs, UdpSocket},
};

use anyhow::{Context, anyhow};
use clap::Parser;
use socket2::{Domain, Protocol, Socket, Type};

#[derive(Parser)]
struct Args {
    host: String,

    #[arg(short, long, default_value_t = 64)]
    max_hops: u16,
}

const DEFAULT_PACKET: &str = "codingchallenges.fyi trace route";
const PORT: u16 = 33434;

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

    let udp_socket = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))
        .context("couldn't create udp socket")?;
    let addr = create_socket_addr("0.0.0.0:0").context("couldn't create udp addr")?;
    udp_socket
        .bind(&addr.into())
        .context("couldn't bind udp socket")?;
    udp_socket.set_ttl_v4(1).context("couldn't set ttl")?;

    let icmp_socket = Socket::new(Domain::IPV4, Type::RAW, Some(Protocol::ICMPV4))
        .context("couldn't bind icmp socket")?;

    let host_addr = create_socket_addr(&format!("{}:{PORT}", args.host))
        .context("couldn't create host addr")?;
    udp_socket
        .send_to(DEFAULT_PACKET.as_bytes(), &host_addr.into())
        .context("couldn't send udp packet")?;

    let mut response_buf = [MaybeUninit::<u8>::uninit(); 1024];
    let (len, _addr) = icmp_socket
        .recv_from(&mut response_buf)
        .context("couldn't receive icmp msg")?;

    // The OS initialized the first `len` bytes.
    let response: &[u8] =
        unsafe { std::slice::from_raw_parts(response_buf.as_ptr().cast::<u8>(), len) };

    println!("got {len} bytes, hard-skipping 20");
    if response[20] == 11 && response[21] == 0 {
        println!("got ttl");
    }

    Ok(())
}

fn create_socket_addr(addr_str: &str) -> anyhow::Result<SocketAddr> {
    addr_str
        .to_socket_addrs()
        .context("couldnt't parse string as socket addr")?
        .next()
        .ok_or(anyhow!("socket addr iterator was empty"))
}
