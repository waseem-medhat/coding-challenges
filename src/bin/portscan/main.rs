//! # Coding Challenges - Port Scanner
//!
//! - Challenge: <https://codingchallenges.fyi/challenges/challenge-port-scanner>
//! - Status: **in progress**
//! - TODO
//!   - Complete challenge
//!   - Testing
//!   - Feature parity with original tool
//!
mod config;
mod scanner;

use std::time::Instant;

use crate::{
    config::Config,
    scanner::{ScanOutcome, with_port},
};

struct OutcomeReport<'a> {
    host: &'a str,
    port: u16,
    outcome: ScanOutcome,
}

fn main() -> anyhow::Result<()> {
    let started_at = Instant::now();
    let config = Config::from_args()?;
    run(config)?;
    let elapsed = started_at.elapsed();
    println!("\nRan for {:?}", elapsed);
    Ok(())
}

fn run(config: Config) -> anyhow::Result<()> {
    let (hosts, ports, report_closed_ports) = match config {
        Config::Vanilla(hosts) => {
            println!("Scanning host(s): {} (vanilla)", hosts.join(","));
            (hosts, (1..=65535).collect(), false)
        }
        Config::SinglePort(hosts, port) => {
            println!("Scanning host(s): {} port: {}", hosts.join(","), port);
            (hosts, vec![port], true)
        }
    };

    let mut outcomes = Vec::with_capacity(hosts.len() * ports.len());

    for host in &hosts {
        // initial host check
        const CHECK_PORT: u16 = 80;
        if let ScanOutcome::ResolveFailed(e) = with_port(host, CHECK_PORT) {
            outcomes.push(OutcomeReport {
                host,
                port: CHECK_PORT,
                outcome: ScanOutcome::ResolveFailed(e),
            });

            break;
        }

        for port in &ports {
            outcomes.push(OutcomeReport {
                host,
                port: *port,
                outcome: with_port(host, *port),
            });
        }
    }

    for report in outcomes {
        match report.outcome {
            ScanOutcome::ResolveFailed(e) => {
                println!("Couldn't resolve host {}: {e}", report.host);
                break;
            }
            ScanOutcome::Open => println!("Port {} is open", report.port),
            ScanOutcome::Closed if report_closed_ports => {
                println!("Port {} is closed", report.port)
            }
            ScanOutcome::Closed => continue,
            ScanOutcome::TimedOut => println!("Port {} timed out", report.port),
            ScanOutcome::Unexpected(e) => println!("Unexpected err: {e}"),
        }
    }

    Ok(())
}
