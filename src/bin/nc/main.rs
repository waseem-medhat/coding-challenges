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
    port: u16,
}

fn main() -> anyhow::Result<ExitCode> {
    let args = Args::parse();

    if args.listen {
        let mut resp = [0u8; 1024];
        if args.udp {
            listen_udp(args.port, &mut resp)?;
        } else {
            listen_tcp(args.port, &mut resp)?;
        }
        return Ok(ExitCode::SUCCESS);
    }

    if args.check {
        match args.host {
            None => bail!("-z requires a host"),
            Some(host) => {
                if TcpStream::connect((host.as_str(), args.port)).is_err() {
                    return Ok(ExitCode::FAILURE);
                }
                println!("Connection to {host} port {} [tcp] succeeded!", args.port);
                return Ok(ExitCode::SUCCESS);
            }
        }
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
