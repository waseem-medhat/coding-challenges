//! Coding Challenges - Echo Server
//!
//! - Challenge: <https://codingchallenges.fyi/challenges/challenge-echo>
//! - Status: **in progress**
//! - TODO
//!   - Handle ctrlc better
//!   - TCP connection pooling/concurrency
//!   - Research reflection loops (CVE-1999-0103)

use std::{
    io::{Read, Write},
    net::{TcpListener, UdpSocket},
    sync::{Arc, Condvar, Mutex},
    thread,
};

use anyhow::Context;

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
    let socket = UdpSocket::bind("0.0.0.0:7").context("couldn't bind udp socket")?;
    println!("UDP echo service ready");

    let mut buf = [0u8; 1024];
    loop {
        let (n_bytes, sender_addr) = match socket.recv_from(buf.as_mut_slice()) {
            Err(e) => {
                eprint!("Error receiving UDP packet: {e}");
                continue;
            }
            Ok(pair) => pair,
        };
        println!("Got UDP datagram from {sender_addr}");
        if let Err(e) = socket.send_to(&buf[0..n_bytes], sender_addr) {
            eprint!("Error echoing UDP packet back to sender: {e}");
        }
    }
}

fn start_tcp() -> anyhow::Result<()> {
    let listener = TcpListener::bind("0.0.0.0:7").context("couldn't bind tcp listener")?;
    println!("TCP echo service ready");

    for stream in listener.incoming() {
        let mut stream = match stream {
            Err(e) => {
                eprint!("Error echoing UDP packet back to sender: {e}");
                continue;
            }
            Ok(stream) => stream,
        };
        let peer_addr = match stream.peer_addr() {
            Err(e) => {
                eprint!("Error getting stream peer addr: {e}");
                continue;
            }
            Ok(addr) => addr,
        };
        println!("Accepted TCP connection from {peer_addr}");
        let mut buf = [0u8; 1024];
        let n_bytes = match stream.read(&mut buf) {
            Err(e) => {
                eprint!("Error receiving TCP packet: {e}");
                continue;
            }
            Ok(n_bytes) => n_bytes,
        };
        if let Err(e) = stream.write_all(&buf[..n_bytes]) {
            eprint!("Error echoing TCP packet back to sender: {e}");
        }
    }

    Ok(())
}
