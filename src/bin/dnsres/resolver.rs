use std::{
    io::{Read, Write},
    net::{TcpStream, UdpSocket},
};

use anyhow::Context;

use crate::{
    message::{Query, Response},
    resource_record::RecordType,
};

/// The main struct responsible for running the queries
pub struct Resolver {
    target: String,
    conn: ResolverConn,
}

enum ResolverConn {
    Tcp(TcpStream),
    Udp(UdpSocket),
}

impl Resolver {
    pub fn new(addr: String, use_tcp: bool) -> anyhow::Result<Self> {
        if use_tcp {
            let stream = TcpStream::connect(&addr).context("couldn't connect tcp")?;
            let resolver = Self {
                target: addr,
                conn: ResolverConn::Tcp(stream),
            };
            return Ok(resolver);
        }
        let socket = UdpSocket::bind("0.0.0.0:0").context("couldn't bind udp socket")?;
        let resolver = Self {
            target: addr,
            conn: ResolverConn::Udp(socket),
        };
        Ok(resolver)
    }

    pub fn resolve(
        &mut self,
        domain: &str,
        record_type: RecordType,
    ) -> anyhow::Result<(Response, usize)> {
        let message = Query::new(domain, record_type).to_bytes();

        let resp_bytes = match &mut self.conn {
            ResolverConn::Tcp(stream) => send_tcp_message(&message, stream)?,
            ResolverConn::Udp(socket) => send_udp_message(&message, socket, &self.target)?,
        };

        Response::from_bytes(resp_bytes.as_slice()).map(|resp| (resp, resp_bytes.len()))
    }
}

/// Sends the message bytes over TCP and returns a result containing the response bytes
fn send_udp_message(message: &[u8], socket: &UdpSocket, target: &str) -> anyhow::Result<Vec<u8>> {
    socket
        .send_to(message, target)
        .with_context(|| "couldn't send message")?;

    let mut resp_buf = [0u8; 512];
    let (n_bytes, _) = socket
        .recv_from(&mut resp_buf)
        .with_context(|| "couldn't receive udp response")?;

    Ok(resp_buf[0..n_bytes].to_vec())
}

/// Sends the message bytes over TCP and returns a result containing the response bytes
fn send_tcp_message(message: &[u8], stream: &mut TcpStream) -> anyhow::Result<Vec<u8>> {
    let len_bytes = u16::try_from(message.len())
        .context("message length didn't fit 2 bytes")?
        .to_be_bytes();

    let mut frame = Vec::with_capacity(message.len() + 2);
    frame.extend_from_slice(&len_bytes);
    frame.extend_from_slice(message);
    stream.write_all(&frame)?;

    let mut resp_len_buf = [0u8, 0u8];
    stream.read_exact(&mut resp_len_buf)?;
    let resp_len = u16::from_be_bytes(resp_len_buf);

    let mut resp_buf = vec![0u8; resp_len as usize];
    stream.read_exact(&mut resp_buf)?;

    Ok(resp_buf)
}
