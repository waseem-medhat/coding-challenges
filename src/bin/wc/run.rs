use std::slice;

use crate::Args;
use coding_challenges::read_helpers::{read_file_content, read_stdin_content};

enum CountOpt {
    Lines,
    Words,
    Bytes,
    Chars,
    All,
}

pub fn run(args: &Args) -> anyhow::Result<()> {
    let is_reading_stdin = args.filename.is_empty();

    let content = if is_reading_stdin {
        read_stdin_content()?
    } else {
        read_file_content(slice::from_ref(&args.filename))?
    };

    let count_opt = if args.count_lines {
        CountOpt::Lines
    } else if args.count_words {
        CountOpt::Words
    } else if args.count_chars {
        CountOpt::Chars
    } else if args.count_bytes {
        CountOpt::Bytes
    } else {
        CountOpt::All
    };

    let count = count(&content, &count_opt);
    if is_reading_stdin {
        println!("{count}");
    } else {
        println!("{} {}", count, args.filename);
    }

    Ok(())
}

fn count(content: &str, opt: &CountOpt) -> String {
    match opt {
        CountOpt::Lines => count_lines(content).to_string(),
        CountOpt::Words => count_words(content).to_string(),
        CountOpt::Chars => count_chars(content).to_string(),
        CountOpt::Bytes => count_bytes(content).to_string(),
        CountOpt::All => {
            let bytes = count_bytes(content).to_string();
            let words = count_words(content).to_string();
            let lines = count_lines(content).to_string();

            format!("{lines:>2} {words:>2} {bytes:>2}")
        }
    }
}

fn count_bytes(content: &str) -> usize {
    content.len()
}

fn count_lines(content: &str) -> usize {
    content.chars().filter(|&c| c == '\n').count()
}

fn count_words(content: &str) -> usize {
    content.split_ascii_whitespace().count()
}

fn count_chars(content: &str) -> usize {
    content.chars().count()
}
