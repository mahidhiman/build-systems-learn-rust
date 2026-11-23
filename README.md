# Build Systems, Learn Rust — companion code

Runnable code for the book **Build Systems, Learn Rust: Learn Rust by Building a Web Server, a Cache, and a Thread Pool** by Manish Dhiman.

Every program in the book lives here, one folder per chapter. The whole repo is a single Cargo workspace.

## Quick start

```sh
git clone https://github.com/mahidhiman/build-systems-learn-rust
cd build-systems-learn-rust
cargo build            # builds every chapter
cargo test             # runs the tests the book writes
cargo run -p ch01-tally -- <file>
```

Tested with Rust 1.99.1. Newer stable versions work too.

## Where each chapter's code lives

| Chapter | Title | Folder |
|---|---|---|
| 1 | Hello, Machine | `ch01-tally/` |
| 2 | The One-Key Rule | `ch02-ownership/` |
| 3 | Lending Without Losing | `ch03-borrow/` |
| 4 | Shapes of Data | `ch04-http/` |
| 5 | Shared Skills | `ch05-kv/` |
| 6 | Files and Bytes | `ch06-files/` |
| 7 | Knock Knock | `ch07-echo/` |
| 8 | Your First Web Server | `ch08-webserver/` |
| 9 | Threads | `ch09-threads/` |
| 10 | Sharing Safely | `ch10-sharing/` |
| 11 | The Thread Pool | `ch11-pool/` |
| 12 | Where Bytes Live | `ch12-memory/` |
| 13 | The Forgetful Cache | `ch13-cache/` |
| 14 | Measure | `ch14-bench/` |
| 15 | One Thread, Many Guests | `ch15-eventloop/` |
| 16–18 | CrabGate and the capstone | `crabgate/`, `crabkv/` |
| — | Solutions to the challenges | `solutions/` |

Package names match the folder names, so `cargo run -p <folder>` runs a chapter.

## License

MIT — the code is yours. Copy it, change it, break it, and build on it.
