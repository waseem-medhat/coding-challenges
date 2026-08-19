//! Coding Challenges - traceroute
//!
//! - Challenge: <https://codingchallenges.fyi/challenges/challenge-traceroute>
//! - Status: **in progress**
//! - TODO
//!   - Complete challenge
//!
use std::{
    mem::MaybeUninit,
    net::{SocketAddr, ToSocketAddrs},
    ops::Sub,
    time::{self, Duration},
};

use anyhow::{Context, anyhow};
use clap::Parser;
use socket2::{Domain, Protocol, Socket, Type};

#[derive(Parser)]
struct Args {
    host: String,

    #[arg(short, long, default_value_t = 64)]
    max_hops: u32,
}

const DEFAULT_PACKET: &str = "codingchallenges.fyi trace route";
const PORT: u16 = 33434;

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let target_addr = (args.host.as_str(), 0)
        .to_socket_addrs()?
        .next()
        .ok_or(anyhow!("couldn't resolve given hostname"))?;

    println!(
        "traceroute to {}.google.com ({}), {} hops max, 32 byte packets",
        args.host,
        target_addr.ip(),
        args.max_hops,
    );

    let udp_socket = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))
        .context("couldn't create udp socket")?;

    let icmp_socket = Socket::new(Domain::IPV4, Type::RAW, Some(Protocol::ICMPV4))
        .context("couldn't bind icmp socket")?;
    icmp_socket.set_read_timeout(Some(Duration::from_secs(5)))?;

    let host_addr = create_socket_addr(&format!("{}:{PORT}", args.host))
        .context("couldn't create host addr")?;

    let mut response_buf = [MaybeUninit::<u8>::uninit(); 1024];

    for ttl in 1..=args.max_hops {
        udp_socket.set_ttl_v4(ttl).context("couldn't set ttl")?;

        let start_time = time::Instant::now();
        udp_socket
            .send_to(DEFAULT_PACKET.as_bytes(), &host_addr.into())
            .context("couldn't send udp packet")?;

        let Ok((len, addr)) = icmp_socket.recv_from(&mut response_buf) else {
            println!("{ttl:>2} * * *");
            continue;
        };

        let recv_addr = addr
            .as_socket()
            .ok_or(anyhow!("couldn't convert received addr to socket addr"))?;
        let recv_hostname = dns_lookup::lookup_addr(&recv_addr.ip())
            .context("couldn't get hostname")
            .unwrap_or(recv_addr.ip().to_string());

        let end_time = time::Instant::now();

        #[allow(clippy::cast_precision_loss)]
        let duration = end_time.sub(start_time);

        // The OS initialized the first `len` bytes.
        let response: &[u8] =
            unsafe { std::slice::from_raw_parts(response_buf.as_ptr().cast::<u8>(), len) };

        let found_destination = recv_addr.ip() == target_addr.ip();
        // TODO: more robust?
        let got_ttl = response[20] == 11 && response[21] == 0;

        if !got_ttl && !found_destination {
            eprintln!(
                "[WARN] unexpected non-time exceeded message, type: {}, code: {}",
                response[20], response[21]
            );
        }
        println!(
            "{ttl:>2} {recv_hostname} ({}) {duration:.3?}",
            recv_addr.ip()
        );

        if found_destination {
            break;
        }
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
