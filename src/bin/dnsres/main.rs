//! Coding Challenges - DNS Resolver
//!
//! - Challenge: <https://codingchallenges.fyi/challenges/challenge-dns-resolver>
//! - Status: **in progress**
//! - TODO
//!   - Complete challenge
//!   - Testing
//!
mod domain;
mod header;
mod message;
mod question;
mod resolver;
mod resource_record;

use clap::Parser;

use crate::{resolver::Resolver, resource_record::RecordType};

const ADDR_GOOGLE_DNS: &str = "8.8.8.8:53";
const ADDR_ROOT_DNS: &str = "198.41.0.4:53";

#[derive(Parser)]
struct Args {
    /// Domain to look up
    #[arg()]
    domain: String,

    /// Record type
    #[arg(value_enum)]
    record_type: RecordType,

    /// Use TCP for the queries
    #[arg(long, default_value_t = false)]
    tcp: bool,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    // TODO: handle this better
    let addr = match args.record_type {
        RecordType::A => ADDR_GOOGLE_DNS,
        _ => ADDR_ROOT_DNS,
    };

    let mut resolver = Resolver::new(addr.to_string(), args.tcp)?;
    let (response, resp_bytes) = resolver.resolve(&args.domain, args.record_type)?;
    if args.tcp {
        println!("TCP response received from {addr}, size: {resp_bytes} bytes");
    } else {
        println!("UDP response received from {addr}, size: {resp_bytes} bytes");
    }

    let res_header = response.header();
    if res_header.is_truncated {
        eprintln!("WARNING: returned message was truncated");
    }

    println!(
        "ID: {}, Questions: {}, Answers: {}, NS: {}, Additional: {}",
        res_header.id,
        res_header.qd_count,
        res_header.an_count,
        res_header.ns_count,
        res_header.ar_count
    );

    println!("\nQuestions:");
    println!(
        "{}  {}",
        response.question().domain,
        response.question().query_type
    );

    if response.answer_records().is_empty() {
        println!("\nAnswer records: <NONE>");
    } else {
        println!("\nAnswer records:");
        for record in response.answer_records() {
            println!("{record}");
        }
    }

    if response.authority_records().is_empty() {
        println!("\nAuthority records: <NONE>");
    } else {
        println!("\nAuthority records:");
        for record in response.authority_records() {
            println!("{record}");
        }
    }

    if response.additional_records().is_empty() {
        println!("\nAdditional records: <NONE>");
    } else {
        println!("\nAdditional records:");
        for record in response.additional_records() {
            println!("{record}");
        }
    }

    Ok(())
}
