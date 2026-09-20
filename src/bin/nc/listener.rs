use std::{
    io::{self, Read, Write},
    net::{TcpListener, UdpSocket},
};

use anyhow::Context;
use coding_challenges::xxd;

pub fn udp(port: u16, resp: &mut [u8], hex_dump: bool) -> anyhow::Result<()> {
    let socket = UdpSocket::bind(("0.0.0.0", port))?;
    loop {
        let (read_bytes, sender_addr) = socket.recv_from(resp)?;
        let mut slice: &[u8] = &resp[..read_bytes];
        eprintln!("Got {read_bytes}b\n{}", String::from_utf8_lossy(slice));
        if hex_dump {
            let mut stdout = io::stdout().lock();
            xxd::dump(&mut slice, &mut stdout)?;
        }
        socket.send_to(
            format!("I got {read_bytes}b from you\n").as_bytes(),
            sender_addr,
        )?;
    }
}

pub fn tcp(port: u16, resp: &mut [u8], hex_dump: bool) -> anyhow::Result<()> {
    let listener = TcpListener::bind(("0.0.0.0", port)).context("couldn't bind tcp listener")?;
    for stream in listener.incoming() {
        let mut stream = stream.context("stream was an error")?;
        let read_bytes = stream.read(resp)?;
        let mut slice: &[u8] = &resp[..read_bytes];
        eprintln!("Got {read_bytes}b\n{}", String::from_utf8_lossy(slice));
        if hex_dump {
            let mut stdout = io::stdout().lock();
            xxd::dump(&mut slice, &mut stdout)?;
        }
        stream.write_all(format!("I got {read_bytes}b from you\n").as_bytes())?;
    }
    Ok(())
}
