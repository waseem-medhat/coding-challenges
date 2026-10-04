use std::{
    io::ErrorKind,
    net::{SocketAddr, TcpStream, ToSocketAddrs},
    time::Duration,
};

use anyhow::{Context, anyhow, bail};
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

// TODO: anyhow::Result<ScanOutcome>
// or Result<(), ScanError> ???
pub fn syn(host: &str, port: u16) -> anyhow::Result<ScanOutcome> {
    let pcap_jh = start_pcap(port);

    let host_addr = match resolve(host, port) {
        Err(e) => return Ok(ScanOutcome::ResolveFailed(e)),
        Ok(addr) => addr,
    };

    let socket = Socket::new(Domain::IPV4, Type::RAW, Some(Protocol::TCP))
        .context("couldn't create socket")?;
    socket
        .set_header_included_v4(false)
        .context("couldn't set IP_HDRINCL on socket")?;

    let src_addr = "0.0.0.0:0"
        .to_socket_addrs()
        .expect("must parse 0.0.0.0 as valid socket addrs")
        .next()
        .expect("must have a valid socket addr");

    socket
        .bind(&src_addr.into())
        .context("couldn't bind socket: {e}")?;

    let syn_header: Vec<u8> = TcpHeader::syn(6767, port).into();
    socket
        .send_to(&syn_header, &host_addr.into())
        .context("couldn't send to socket")?;

    let cap_result = pcap_jh.join().unwrap().context("pcap error");

    cap_result.map(|got_syn_ack| {
        if got_syn_ack {
            ScanOutcome::Open
        } else {
            ScanOutcome::Closed
        }
    })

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

fn start_pcap(filter_port: u16) -> std::thread::JoinHandle<anyhow::Result<bool>> {
    std::thread::spawn(move || {
        let mut cap = pcap::Capture::from_device("lo0")
            .context("couldn't create capture")?
            .promisc(true)
            .timeout(2000)
            .open()
            .context("couldn't open cap device")?;

        cap.filter(&format!("tcp src port {filter_port}"), true)?;

        if !matches!(cap.get_datalink(), pcap::Linktype::NULL) {
            bail!(
                "cap should be on null datalink (from loopback device): got {:?}",
                cap.get_datalink(),
            );
        }

        let packet = match cap.next_packet() {
            Ok(packet) => packet,
            Err(pcap::Error::TimeoutExpired) => return Ok(false),
            Err(e) => bail!("error getting next packet: {e}"),
        };

        // exclude
        let packet_ip_data = &packet.data[4..];

        let ip_packet = etherparse::SlicedPacket::from_ip(packet_ip_data)
            .context("couldn't parse ip packet")?;

        let Some(transport_slice) = ip_packet.transport else {
            bail!("expected packet to contain transport data");
        };

        if let etherparse::TransportSlice::Tcp(tcp_slice) = transport_slice
            && tcp_slice.syn()
            && tcp_slice.ack()
        {
            Ok(true)
        } else {
            Ok(false)
        }
    })
}
