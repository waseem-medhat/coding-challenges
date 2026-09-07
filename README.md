# Coding Challenges

My own solutions to challenges on <https://codingchallenges.fyi/>

## Usage

You can clone the repo and run its solutions. Each solution is packaged as a binary crate and should be run using `cargo run --bin <cmd_name> [-- <cmd_args>]`, e.g.,

```sh
cargo run --bin cat -- -b hello.txt
```

All code here is written for learning purposes, and the goal of every challenge is to satisfy the requirements specified in the site and then _optionally_ push it toward feature parity with the original tool it's based on. None of this is intended for production use.

## Learning Notes

- This project started with the general goal of learning Rust and trying it in different applications. Then I slightly narrowed down my focus to do more networking projects.
- The code has a mix of features built manually and others handled with external crates, which I assume is a middle ground between familiarizing myself with available crates used in production and learning the underlying technologies of what I'm building.
