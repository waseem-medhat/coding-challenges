use std::{
    io::{self, Read, Write},
    net::{TcpListener, UdpSocket},
    process::{Command, Stdio},
};

use anyhow::{Context, anyhow};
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

pub fn tcp(
    port: u16,
    resp: &mut [u8],
    hex_dump: bool,
    process: Option<&String>,
) -> anyhow::Result<()> {
    let listener = TcpListener::bind(("0.0.0.0", port)).context("couldn't bind tcp listener")?;

    for stream in listener.incoming() {
        let mut stream = stream.context("stream was an error")?;
        let read_bytes = stream.read(resp)?;
        let mut slice: &[u8] = &resp[..read_bytes];
        eprintln!("Got {read_bytes}b\n{}", String::from_utf8_lossy(slice));

        if let Some(program) = process {
            let mut cmd = Command::new(program)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()?;

            let mut stdin = cmd.stdin.take().ok_or(anyhow!("cmd doesn't have stdin"))?;
            writeln!(stdin, "{}", String::from_utf8_lossy(slice))?;

            drop(stdin);
            let stdout_read = cmd.wait_with_output()?;
            stream.write_all(&stdout_read.stdout)?;
        } else if hex_dump {
            let mut stdout = io::stdout().lock();
            xxd::dump(&mut slice, &mut stdout)?;
        } else {
            stream.write_all(format!("I got {read_bytes}b from you\n").as_bytes())?;
        }
    }
    Ok(())
}
