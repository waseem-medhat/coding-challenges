//! # Coding Challenges - Port Scanner
//!
//! - Challenge: <https://codingchallenges.fyi/challenges/challenge-port-scanner>
//! - Status: **in progress**
//! - TODO
//!   - Complete challenge
//!   - Testing
//!   - Scan top/well known ports

mod scanner;
mod tcp_header;

use std::sync::Arc;
use std::time::Instant;

use anyhow::bail;
use clap::Parser;
use tokio::sync::Semaphore;

use crate::scanner::{ScanOutcome, syn, vanilla};

#[derive(Parser)]
struct Args {
    /// Host(s) to scan
    #[arg(long)]
    hosts: String,

    /// Port to scan (if none provided, all ports are scanned)
    #[arg(long)]
    port: Option<u16>,

    /// Use SYN scan instead of vanilla
    #[arg(long, default_value_t = false)]
    syn: bool,
}

struct OutcomeReport {
    host: String,
    port: u16,
    outcome: ScanOutcome,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    let started_at = Instant::now();
    run(args).await?;
    let elapsed = started_at.elapsed();
    println!("\nRan for {elapsed:.3?}");
    Ok(())
}

async fn run(args: Args) -> anyhow::Result<()> {
    print!("Scanning host(s): {}", args.hosts);

    let ports = if let Some(port) = args.port {
        println!(" port: {port}");
        vec![port]
    } else {
        println!();
        (1..=65535).collect()
    };

    let hosts: Vec<&str> = args.hosts.split(',').collect();

    let semaphore = Arc::new(Semaphore::new(100));
    let mut outcomes = Vec::with_capacity(hosts.len() * ports.len());
    let mut join_handles = Vec::with_capacity(hosts.len() * ports.len());

    for host in hosts {
        // initial host check
        const CHECK_PORT: u16 = 80;
        let resolve_outcome = if args.syn {
            // TODO: handle multiple ports
            syn(host, ports[0])?
        } else {
            vanilla(host, ports[0])
        };
        if let ScanOutcome::ResolveFailed(e) = resolve_outcome {
            outcomes.push(OutcomeReport {
                host: host.to_owned(),
                port: CHECK_PORT,
                outcome: ScanOutcome::ResolveFailed(e),
            });

            break;
        }

        if let ScanOutcome::Unexpected(e) = resolve_outcome {
            bail!("{e}");
        }

        for port in &ports {
            let semaphore = semaphore.clone();
            let host = host.to_owned();
            let port = *port;
            let join_handle = tokio::spawn(async move {
                let _permit = semaphore.acquire().await.unwrap();
                let outcome = vanilla(&host, port);
                OutcomeReport {
                    host,
                    port,
                    outcome,
                }
            });
            join_handles.push(join_handle);
        }
    }

    for join_handle in join_handles {
        let outcome = join_handle.await?;
        outcomes.push(outcome);
    }

    for report in outcomes {
        match report.outcome {
            ScanOutcome::ResolveFailed(e) => {
                println!("Couldn't resolve host {}: {e}", report.host);
                break;
            }
            ScanOutcome::Open => println!("Port {} is open", report.port),
            ScanOutcome::Closed if let Some(port) = args.port => {
                println!("Port {port} is closed");
            }
            ScanOutcome::Closed => {}
            ScanOutcome::TimedOut => println!("Port {} timed out", report.port),
            ScanOutcome::Unexpected(e) => println!("Unexpected err: {e}"),
        }
    }

    Ok(())
}
