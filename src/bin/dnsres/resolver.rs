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
    tcp_stream: Option<TcpStream>,
    udp_socket: Option<UdpSocket>,
    is_tcp_default: bool,
}

impl Resolver {
    pub fn new(addr: String, use_tcp: bool) -> anyhow::Result<Self> {
        if use_tcp {
            let stream = TcpStream::connect(&addr).context("couldn't connect tcp")?;
            let resolver = Self {
                target: addr,
                tcp_stream: Some(stream),
                udp_socket: None,
                is_tcp_default: true,
            };
            return Ok(resolver);
        }
        let socket = UdpSocket::bind("0.0.0.0:0").context("couldn't bind udp socket")?;
        let resolver = Self {
            target: addr,
            tcp_stream: None,
            udp_socket: Some(socket),
            is_tcp_default: false,
        };
        Ok(resolver)
    }

    pub fn resolve(
        &self,
        domain: &str,
        record_type: RecordType,
    ) -> anyhow::Result<(Response, usize)> {
        let message = Query::new(domain, record_type).to_bytes();
        let mut resp_buf = Vec::with_capacity(512);
        let mut resp_bytes = 0;

        if self.is_tcp_default {
            let len_bytes = u16::try_from(message.len())
                .context("message length didn't fit 2 bytes")?
                .to_be_bytes();

            let mut frame = Vec::with_capacity(message.len() + 2);
            frame.extend_from_slice(&len_bytes);
            frame.extend_from_slice(&message);
            self.tcp_stream
                .as_ref()
                .expect("tcp stream must be set")
                .write_all(&frame)?;
            let n_bytes = self
                .tcp_stream
                .as_ref()
                .expect("tcp stream must be set")
                .read_to_end(&mut resp_buf)?;
            resp_buf.drain(..2);
            resp_bytes += n_bytes - 2;
        } else {
            let mut buf = [0u8; 512];
            self.udp_socket
                .as_ref()
                .expect("udp socket must be set")
                .send_to(&message, &self.target)
                .with_context(|| "couldn't send message")?;
            let (n_bytes, _recv_addr) = self
                .udp_socket
                .as_ref()
                .expect("udp socket must be set")
                .recv_from(&mut buf)
                .with_context(|| "couldn't receive udp response")?;
            resp_buf.extend_from_slice(&buf);
            resp_bytes += n_bytes - 2;
        }

        Response::from_bytes(resp_buf.as_slice()).map(|resp| (resp, resp_bytes))
    }
}
