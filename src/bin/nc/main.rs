//! Coding Challenges - netcat
//!
//! - Challenge: <https://codingchallenges.fyi/challenges/challenge-netcat>
//! - Status: **in progress**
//! - TODO
//!   - Complete challenge
//!

use std::{
    io::{self, Read, Write},
    net::{TcpListener, TcpStream, UdpSocket},
    ops::RangeInclusive,
    process::ExitCode,
};

use anyhow::{Context, bail};
use clap::Parser;
use coding_challenges::xxd;

#[allow(clippy::struct_excessive_bools)]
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
    #[arg(short = 'p', conflicts_with = "check")]
    source_port: Option<u16>,

    /// Print a hex dump server-side
    #[arg(short = 'x', default_value_t = false)]
    hex_dump: bool,

    /// Host name
    #[arg(required_unless_present = "listen")]
    host: Option<String>,

    /// Port number
    #[arg(required_unless_present = "listen")]
    destination_ports: Option<String>,
}

enum DestPort {
    Single(u16),
    Range(RangeInclusive<u16>),
}

fn main() -> anyhow::Result<ExitCode> {
    let args = Args::parse();

    if args.listen {
        let mut resp = [0u8; 1024];
        let port: u16 = args.source_port.expect("expected a source port");
        if args.udp {
            listen_udp(port, &mut resp, args.hex_dump)?;
        } else {
            listen_tcp(port, &mut resp, args.hex_dump)?;
        }
        return Ok(ExitCode::SUCCESS);
    }

    if args.check {
        let Some(host) = args.host else {
            bail!("-z requires a host");
        };
        let Some(ports) = args.destination_ports else {
            bail!("expected destination port(s)");
        };

        let dest_port = if let Some((range_start, range_end)) = ports.split_once('-') {
            let range_start: u16 = range_start.parse().context("invalid port")?;
            let range_end: u16 = range_end.parse().context("invalid port")?;
            DestPort::Range(range_start..=range_end)
        } else {
            let parsed: u16 = ports.parse().context("invalid port")?;
            DestPort::Single(parsed)
        };

        match dest_port {
            DestPort::Range(range) => {
                for port in range {
                    if check_tcp(&host, port) {
                        println!("Connection to {host} port {port} [tcp] succeeded!");
                        return Ok(ExitCode::SUCCESS);
                    }
                }
                return Ok(ExitCode::FAILURE);
            }
            DestPort::Single(port) => {
                if check_tcp(&host, port) {
                    println!("Connection to {host} port {port} [tcp] succeeded!");
                    return Ok(ExitCode::SUCCESS);
                }
                return Ok(ExitCode::FAILURE);
            }
        }
    }

    unimplemented!()
}

fn listen_udp(port: u16, resp: &mut [u8], hex_dump: bool) -> anyhow::Result<()> {
    let socket = UdpSocket::bind(("0.0.0.0", port))?;
    loop {
        let (read_bytes, sender_addr) = socket.recv_from(resp)?;
        let mut slice: &[u8] = &resp[..read_bytes];
        eprintln!("Got {read_bytes}b\n{}", String::from_utf8_lossy(slice));
        if hex_dump {
            let mut stdout = io::stdout().lock();
            xxd::dump(&mut slice, &mut stdout)?;
        }
        socket.send_to(
            format!("I got {read_bytes}b from you\n").as_bytes(),
            sender_addr,
        )?;
    }
}

fn listen_tcp(port: u16, resp: &mut [u8], hex_dump: bool) -> anyhow::Result<()> {
    let listener = TcpListener::bind(("0.0.0.0", port)).context("couldn't bind tcp listener")?;
    for stream in listener.incoming() {
        let mut stream = stream.context("stream was an error")?;
        let read_bytes = stream.read(resp)?;
        let mut slice: &[u8] = &resp[..read_bytes];
        eprintln!("Got {read_bytes}b\n{}", String::from_utf8_lossy(slice));
        if hex_dump {
            let mut stdout = io::stdout().lock();
            xxd::dump(&mut slice, &mut stdout)?;
        }
        stream.write_all(format!("I got {read_bytes}b from you\n").as_bytes())?;
    }
    Ok(())
}

fn check_tcp(host: &str, port: u16) -> bool {
    TcpStream::connect((host, port)).is_ok()
}
