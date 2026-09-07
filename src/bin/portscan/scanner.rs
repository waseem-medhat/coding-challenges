use std::{
    io::ErrorKind,
    net::{SocketAddr, TcpStream, ToSocketAddrs},
    time::Duration,
};

use anyhow::{Context, anyhow};
use socket2::{Domain, Protocol, Socket, Type};

use crate::tcp_header::TcpHeader;

const TCP_TIMEOUT_MILLIS: u64 = 600;

pub enum ScanOutcome {
    Open,
    Closed,
    TimedOut,
    ResolveFailed(anyhow::Error),
    Unexpected(anyhow::Error),
}

// TODO: Result<ScanOutcome>
pub fn vanilla(host: &str, port: u16) -> ScanOutcome {
    let host_addr = match resolve(host, port) {
        Err(e) => return ScanOutcome::ResolveFailed(e),
        Ok(addr) => addr,
    };

    let timeout = Duration::from_millis(TCP_TIMEOUT_MILLIS);
    match TcpStream::connect_timeout(&host_addr, timeout) {
        Ok(_) => ScanOutcome::Open,
        Err(e) => match e.kind() {
            ErrorKind::TimedOut => ScanOutcome::TimedOut,
            ErrorKind::ConnectionRefused => ScanOutcome::Closed,
            _ => ScanOutcome::Unexpected(e.into()),
        },
    }
}

// TODO: Result<ScanOutcome>
pub fn syn(host: &str, port: u16) -> ScanOutcome {
    let host_addr = match resolve(host, port) {
        Err(e) => return ScanOutcome::ResolveFailed(e),
        Ok(addr) => addr,
    };

    let socket = match Socket::new(Domain::IPV4, Type::RAW, Some(Protocol::TCP)) {
        Err(e) => return ScanOutcome::Unexpected(anyhow!("couldn't create socket: {e}")),
        Ok(socket) => socket,
    };

    let src_addr = "0.0.0.0:0"
        .to_socket_addrs()
        .expect("must parse 0.0.0.0 as valid socket addrs")
        .next()
        .expect("must have a valid socket addr");

    if let Err(e) = socket.bind(&src_addr.into()) {
        return ScanOutcome::Unexpected(anyhow!("couldn't bind socket: {e}"));
    }

    let syn_header: Vec<u8> = TcpHeader::syn(6767, port).into();
    if let Err(e) = socket.send_to(&syn_header, &host_addr.into()) {
        return ScanOutcome::Unexpected(anyhow!("couldn't send to socket: {e}"));
    }

    // macOS doesn't support direct `recv_from` with raw sockets
    // TODO: investigate pcap: https://docs.rs/pcap/latest/pcap/
    todo!();

    // let mut buf = [MaybeUninit::<u8>::uninit(); 1024];
    // match socket.recv_from(&mut buf) {
    //     Err(e) => return ScanOutcome::Unexpected(anyhow!("couldn't receive from socket: {e}")),
    //     Ok((n_bytes, recv_addr)) => println!("{:?}\n{:?}", recv_addr, &buf[..n_bytes]),
    // }
    //
    // ScanOutcome::Open
}

fn resolve(host: &str, port: u16) -> anyhow::Result<SocketAddr> {
    format!("{host}:{port}")
        .to_socket_addrs()
        .with_context(|| format!("couldn't resolve {host} to socket addr"))?
        .find(SocketAddr::is_ipv4)
        .ok_or(anyhow!("resolving {host} yielded zero addrs"))
}
