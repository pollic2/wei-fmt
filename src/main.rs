use std::env;
use std::process::ExitCode;

use weifmt::{format_wei, parse_wei};

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let Some(first) = args.next() else {
        print_usage();
        return ExitCode::from(2);
    };

    let mut amounts = Vec::new();
    amounts.push(first);
    amounts.extend(args);

    let mut failed = false;
    for amount in amounts {
        match parse_wei(&amount) {
            Ok(wei) => println!("{}", format_wei(wei)),
            Err(error) => {
                eprintln!("weifmt: {amount}: {error}");
                failed = true;
            }
        }
    }

    if failed {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

fn print_usage() {
    eprintln!("usage: weifmt <wei> [wei ...]");
}
