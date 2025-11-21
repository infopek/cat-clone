use std::{
    fs,
    io::{self, BufWriter, Write},
    process::exit,
};

use clap::Parser;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    paths: Vec<String>,
}

fn main() {
    let stdout = io::stdout();
    let handle = stdout.lock();
    let mut stream = BufWriter::new(handle);

    let args = Args::parse();
    for path in args.paths {
        let content = match fs::read_to_string(path) {
            Ok(content) => content,
            Err(_) => {
                println!("Error: invalid path");
                exit(1);
            }
        };

        for line in content.lines() {
            match writeln!(stream, "{}", line) {
                Ok(_) => continue,
                Err(e) => {
                    eprintln!("Error: {}", e);
                }
            }
        }
    }

    stream.flush().unwrap();
}
