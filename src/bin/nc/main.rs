//! Coding Challenges - netcat
//!
//! - Challenge: <https://codingchallenges.fyi/challenges/challenge-netcat>
//! - Status: **meets challenge requirements**
//! - TODO
//!   - Test more thoroughly

mod listener;
mod probe;

use std::process::ExitCode;

use anyhow::{Context, bail};
use clap::Parser;

use crate::probe::DestPort;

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

    /// Process to execute server-side and pass data to
    #[arg(short = 'e')]
    process: Option<String>,

    /// Host name
    #[arg(required_unless_present = "listen")]
    host: Option<String>,

    /// Port number
    #[arg(required_unless_present = "listen")]
    destination_ports: Option<String>,
}

fn main() -> anyhow::Result<ExitCode> {
    let args = Args::parse();

    if args.listen {
        let mut resp = [0u8; 1024];
        let port: u16 = args.source_port.expect("expected a source port");
        if args.udp {
            listener::udp(port, &mut resp, args.hex_dump)?;
        } else {
            listener::tcp(port, &mut resp, args.hex_dump, args.process.as_ref())?;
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

        let dest_port =
            probe::parse_dest_port(&ports).context("couldn't parse destination port(s)")?;
        match dest_port {
            DestPort::Range(range) => {
                for port in range {
                    if probe::tcp(&host, port) {
                        println!("Connection to {host} port {port} [tcp] succeeded!");
                        return Ok(ExitCode::SUCCESS);
                    }
                }
                return Ok(ExitCode::FAILURE);
            }
            DestPort::Single(port) => {
                if probe::tcp(&host, port) {
                    println!("Connection to {host} port {port} [tcp] succeeded!");
                    return Ok(ExitCode::SUCCESS);
                }
                return Ok(ExitCode::FAILURE);
            }
        }
    }

    unimplemented!()
}
