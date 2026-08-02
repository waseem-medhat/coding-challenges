//! Coding Challenges - Echo Server
//!
//! - Challenge: <https://codingchallenges.fyi/challenges/challenge-echo>
//! - Status: **in progress**
//! - TODO
//!   - Ensure shutdown does not happen mid-response
//!

use std::{
    io::{Read, Write},
    net::{TcpListener, UdpSocket},
    thread,
};

fn main() -> anyhow::Result<()> {
    let tcp_handle = thread::spawn(start_tcp);
    let udp_handle = thread::spawn(start_udp);

    tcp_handle.join().expect("couldn't join tcp handle")?;
    udp_handle.join().expect("couldn't join udp handle")
}

fn start_udp() -> anyhow::Result<()> {
    let udp_socket = UdpSocket::bind("0.0.0.0:7")?;
    println!("UDP echo service ready");

    let mut buf = [0u8; 512];
    loop {
        let (n_bytes, sender_addr) = udp_socket.recv_from(buf.as_mut_slice())?;
        println!(
            "Got {n_bytes} bytes from {sender_addr}:\n {:?}",
            &buf[0..n_bytes]
        );
        udp_socket.send_to(&buf[0..n_bytes], sender_addr)?;
    }
}

fn start_tcp() -> anyhow::Result<()> {
    let tcp_listener = TcpListener::bind("0.0.0.0:7")?;
    println!("TCP echo service ready");

    for stream in tcp_listener.incoming() {
        let stream = &mut stream?;
        println!("Accepted TCP connection from {}", stream.peer_addr()?);
        let mut buf = Vec::new();
        stream.read_to_end(&mut buf)?;
        stream.write_all(&buf)?;
    }

    Ok(())
}
