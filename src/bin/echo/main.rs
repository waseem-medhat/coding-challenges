//! Coding Challenges - Echo Server
//!
//! - Challenge: <https://codingchallenges.fyi/challenges/challenge-echo>
//! - Status: **in progress**
//! - TODO
//!   - Handle ctrlc better
//!   - TCP connection pooling
//!   - Non crashing error handling
//!   - Research reflection loops (CVE-1999-0103)

use std::{
    io::{Read, Write},
    net::{TcpListener, UdpSocket},
    sync::{Arc, Condvar, Mutex},
    thread,
};

fn main() -> anyhow::Result<()> {
    let mut tcp_handle = Some(thread::spawn(start_tcp));
    let mut udp_handle = Some(thread::spawn(start_udp));

    let shutdown_done = Arc::new((Mutex::new(false), Condvar::new()));
    let shutdown_done_clone = shutdown_done.clone();
    ctrlc::set_handler(move || {
        tcp_handle
            .take()
            .expect("tcp handle taken more than once")
            .join()
            .expect("couldn't join tcp handle")
            .unwrap();

        udp_handle
            .take()
            .expect("udp handle taken more than once")
            .join()
            .expect("couldn't join udp handle")
            .unwrap();

        // notify the main thread
        let (lock, cvar) = &*shutdown_done_clone;
        let mut done = lock.lock().unwrap();
        *done = true;
        cvar.notify_one();
    })?;

    let (lock, cvar) = &*shutdown_done;
    let done = lock.lock().unwrap();
    let _ctrlc_notified = cvar.wait(done).unwrap();
    Ok(())
}

fn start_udp() -> anyhow::Result<()> {
    let socket = UdpSocket::bind("0.0.0.0:7")?;
    println!("UDP echo service ready");

    let mut buf = [0u8; 1024];
    loop {
        let (n_bytes, sender_addr) = socket.recv_from(buf.as_mut_slice())?;
        println!("Got UDP datagram from {sender_addr}");
        socket.send_to(&buf[0..n_bytes], sender_addr)?;
    }
}

fn start_tcp() -> anyhow::Result<()> {
    let listener = TcpListener::bind("0.0.0.0:7")?;
    println!("TCP echo service ready");

    for stream in listener.incoming() {
        let stream = &mut stream?;
        println!("Accepted TCP connection from {}", stream.peer_addr()?);
        let mut buf = [0u8; 1024];
        let n_bytes = stream.read(&mut buf)?;
        stream.write_all(&buf[..n_bytes])?;
    }

    Ok(())
}
