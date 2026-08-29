use std::{
    io::{Read, Write},
    net::{TcpStream, UdpSocket},
};

use anyhow::{Context, anyhow};

use crate::{
    message::{Query, Response},
    resource_record::{Record, RecordType},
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
        record_type: &RecordType,
    ) -> anyhow::Result<(Response, usize)> {
        let message = &Query::new(domain, record_type.clone());
        let message_bytes: Vec<u8> = message.into();

        let resp_bytes = match &mut self.conn {
            ResolverConn::Tcp(stream) => send_tcp_message(&message_bytes, stream)?,
            ResolverConn::Udp(socket) => send_udp_message(&message_bytes, socket, &self.target)?,
        };

        let mut response =
            Response::try_from(resp_bytes.as_slice()).context("couldn't parse response")?;
        println!(
            "response received from {}, size: {} bytes",
            self.target,
            resp_bytes.len(),
        );

        if matches!(record_type, RecordType::Ns) {
            #[allow(clippy::reversed_empty_ranges)]
            for i in 1..=2 {
                let is_referral = response.answer_records().is_empty();

                let authority_record = if is_referral {
                    println!("hop {i} is a referral");
                    response
                        .authority_records()
                        .first()
                        .ok_or(anyhow!("no records to pick for next step"))?
                } else {
                    response
                        .answer_records()
                        .first()
                        .ok_or(anyhow!("no records to pick for next step"))?
                };

                let authority_ns_domain = authority_record
                    .ns_domain()
                    .ok_or(anyhow!("expecting an NS domain in the authority record"))?;

                let next_ip = response
                    .additional_records()
                    .iter()
                    .find(|rec| rec.domain() == authority_ns_domain && matches!(rec, Record::A(_)))
                    .ok_or(anyhow!("next authority record not found in additionals"))?
                    .ip()
                    .ok_or(anyhow!("next record didn't have an ip addr"))?;

                println!("next target is {authority_ns_domain} ({next_ip})");

                let mut next_stream =
                    TcpStream::connect((next_ip, 53)).context("couldn't connect tcp")?;

                let next_message_bytes = if is_referral {
                    &message_bytes
                } else {
                    let new_message = &Query::new(authority_record.domain(), RecordType::Ns);
                    &new_message.into()
                };
                let resp_bytes = send_tcp_message(next_message_bytes, &mut next_stream)?;

                response =
                    Response::try_from(resp_bytes.as_slice()).context("couldn't parse response")?;

                println!(
                    "response received from {}, size: {} bytes",
                    next_ip,
                    resp_bytes.len(),
                );
            }
        }

        Ok((response, resp_bytes.len()))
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
