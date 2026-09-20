use std::{net::TcpStream, ops::RangeInclusive};

use anyhow::Context;

pub enum DestPort {
    Single(u16),
    Range(RangeInclusive<u16>),
}

pub fn parse_dest_port(ports_str: &str) -> anyhow::Result<DestPort> {
    if let Some((range_start, range_end)) = ports_str.split_once('-') {
        let range_start: u16 = range_start.parse().context("invalid port")?;
        let range_end: u16 = range_end.parse().context("invalid port")?;
        Ok(DestPort::Range(range_start..=range_end))
    } else {
        let parsed: u16 = ports_str.parse().context("invalid port")?;
        Ok(DestPort::Single(parsed))
    }
}

pub fn tcp(host: &str, port: u16) -> bool {
    TcpStream::connect((host, port)).is_ok()
}
