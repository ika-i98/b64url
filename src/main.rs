mod codec;

use codec::{decode, encode};
use std::io::{self, Write};

const USAGE: &str = r#"b64url - URL-safe Base64 codec

Usage:
  b64url encode [--url-safe] <text>
  b64url decode <text>
  b64url --help

Flags:
  --url-safe   Emit URL-safe alphabet without padding

Exit codes:
  0  success
  1  decode error
  2  usage error
"#;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(run(&args));
}

fn run(args: &[String]) -> i32 {
    if args.is_empty() {
        eprint!("{USAGE}");
        return 2;
    }
    if args[0] == "--help" || args[0] == "-h" {
        print!("{USAGE}");
        return 0;
    }
    match args[0].as_str() {
        "encode" => run_encode(&args[1..]),
        "decode" => run_decode(&args[1..]),
        other => {
            eprintln!("unknown command: {other}");
            eprint!("{USAGE}");
            2
        }
    }
}

fn run_encode(args: &[String]) -> i32 {
    let mut url_safe = false;
    let mut text: Option<String> = None;
    for arg in args {
        match arg.as_str() {
            "--url-safe" => url_safe = true,
            "--help" | "-h" => {
                print!("{USAGE}");
                return 0;
            }
            flag if flag.starts_with("--") => {
                eprintln!("unknown flag: {flag}");
                return 2;
            }
            value => {
                if text.is_some() {
                    eprintln!("encode expects exactly one text argument");
                    return 2;
                }
                text = Some(value.to_string());
            }
        }
    }
    let Some(text) = text else {
        eprintln!("encode requires text");
        return 2;
    };
    println!("{}", encode(text.as_bytes(), url_safe));
    0
}

fn run_decode(args: &[String]) -> i32 {
    if args.len() != 1 {
        eprintln!("decode expects exactly one encoded argument");
        return 2;
    }
    if args[0] == "--help" || args[0] == "-h" {
        print!("{USAGE}");
        return 0;
    }
    match decode(&args[0]) {
        Ok(bytes) => {
            let stdout = io::stdout();
            let mut lock = stdout.lock();
            if let Err(err) = lock.write_all(&bytes) {
                eprintln!("write error: {err}");
                return 1;
            }
            0
        }
        Err(err) => {
            eprintln!("decode error: {err}");
            1
        }
    }
}
