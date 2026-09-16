//! Coding Challenges - xxd
//!
//! - Challenge: <https://codingchallenges.fyi/challenges/challenge-xxd>
//! - Status: **in progress**
//! - TODO
//!   - Complete challenge
//!

use std::{fs, io::Read, path::PathBuf};

use clap::Parser;

const BUF_SIZE: usize = 16;
const CHUNK_SIZE: usize = 2;

#[derive(Parser)]
struct Args {
    file_path: PathBuf,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let mut file = fs::File::open(args.file_path)?;

    let mut buf = [0u8; BUF_SIZE];
    let mut offset: usize = 0;
    loop {
        let n_bytes_read = file.read(&mut buf)?;
        if n_bytes_read == 0 {
            break;
        }

        print!("{offset:08x}:");

        // print hex chunks
        buf.iter().enumerate().for_each(|(i, byte)| {
            if i.is_multiple_of(CHUNK_SIZE) {
                print!(" ");
            }
            print!("{byte:02x}");
        });

        // print text
        print!("  ");
        for byte in buf {
            if byte.is_ascii_alphanumeric() || byte.is_ascii_punctuation() || byte == b' ' {
                print!("{}", byte as char);
            } else {
                print!(".");
            }
        }

        println!();
        offset += n_bytes_read;
    }
    Ok(())
}
