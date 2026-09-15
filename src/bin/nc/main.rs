//! Coding Challenges - netcat
//!
//! - Challenge: <https://codingchallenges.fyi/challenges/challenge-netcat>
//! - Status: **in progress**
//! - TODO
//!   - Complete challenge
//!

use std::{
    io::Read,
    net::{TcpListener, TcpStream, UdpSocket},
    process::ExitCode,
};

use anyhow::{Context, bail};
use clap::Parser;

#[derive(Parser)]
#[command(allow_missing_positional = true)]
struct Args {
    /// Start a listener
    #[arg(short, default_value_t = false)]
    listen: bool,

    /// Use UDP instead of TCP
    #[arg(short, default_value_t = false)]
    udp: bool,

    /// Try to connect to a port to see if it's open
    #[arg(short = 'z', default_value_t = false)]
    check: bool,

    /// Host name
    #[arg(required_unless_present = "listen")]
    host: Option<String>,

    /// Port number
    ports: String,
}

fn main() -> anyhow::Result<ExitCode> {
    let args = Args::parse();

    if args.listen {
        let mut resp = [0u8; 1024];
        let port: u16 = args.ports.parse().context("invalid port")?;
        if args.udp {
            listen_udp(port, &mut resp)?;
        } else {
            listen_tcp(port, &mut resp)?;
        }
        return Ok(ExitCode::SUCCESS);
    }

    if args.check {
        let Some(host) = args.host else {
            bail!("-z requires a host");
        };

        if let Some((range_start, range_end)) = args.ports.split_once('-') {
            let range_start: u16 = range_start.parse().context("invalid port")?;
            let range_end: u16 = range_end.parse().context("invalid port")?;
            for port in range_start..=range_end {
                if TcpStream::connect((host.as_str(), port)).is_ok() {
                    println!("Connection to {host} port {port} [tcp] succeeded!");
                    return Ok(ExitCode::SUCCESS);
                }
            }
            return Ok(ExitCode::FAILURE);
        }

        // single port
        let port: u16 = args.ports.parse().context("invalid port")?;
        if TcpStream::connect((host.as_str(), port)).is_ok() {
            println!("Connection to {host} port {port} [tcp] succeeded!");
            return Ok(ExitCode::SUCCESS);
        }
        return Ok(ExitCode::FAILURE);
    }

    unimplemented!()
}

fn listen_udp(port: u16, resp: &mut [u8]) -> anyhow::Result<()> {
    let udp_socket = UdpSocket::bind(("0.0.0.0", port))?;
    loop {
        let (read_bytes, _addr) = udp_socket.recv_from(resp)?;
        eprintln!("Got {read_bytes}b\n{}", String::from_utf8_lossy(resp));
    }
}

fn listen_tcp(port: u16, resp: &mut [u8]) -> anyhow::Result<()> {
    let listener = TcpListener::bind(("0.0.0.0", port)).context("couldn't bind tcp listener")?;
    for stream in listener.incoming() {
        let mut stream = stream.context("stream was an error")?;
        let read_bytes = stream.read(resp)?;
        eprintln!("Got {read_bytes}b\n{}", String::from_utf8_lossy(resp));
    }
    Ok(())
}
