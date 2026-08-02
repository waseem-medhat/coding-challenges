//! Coding Challenges - cut
//!
//! - Challenge: <https://codingchallenges.fyi/challenges/challenge-cut>
//! - Status: **in progress**
//! - TODO
//!   - Investigate piping issues
//!   - Testing
//!   - Feature parity with original tool
//!
mod config;

use crate::config::Config;

fn main() {
    let config = Config::from_args();
    print_field(&config.input(), &config.field_nums(), &config.delimiter());
}

fn print_field(file: &str, field_nums: &[i32], delimiter: &str) {
    file.lines().for_each(|line| {
        let cut_line: Vec<&str> = line
            .split(&delimiter)
            .enumerate()
            .filter(|(i, _)| field_nums.contains(&(i + 1).try_into().unwrap()))
            .map(|(_, s)| s)
            .collect();

        println!("{}", cut_line.join(delimiter));
    });
}
