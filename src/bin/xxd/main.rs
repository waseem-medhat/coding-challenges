//! Coding Challenges - xxd
//!
//! - Challenge: <https://codingchallenges.fyi/challenges/challenge-xxd>
//! - Status: **in progress**
//! - TODO
//!   - Complete challenge
//!

use std::{fs, io, path::PathBuf};

use clap::Parser;
use coding_challenges::xxd;

#[derive(Parser)]
struct Args {
    file_path: PathBuf,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let mut file = fs::File::open(args.file_path)?;
    let mut stdout = io::stdout().lock();
    xxd::dump(&mut file, &mut stdout)
}
