mod config;
mod error;
mod parser;
mod stats;

use std::fs::File;
use std::io::{BufRead, BufReader};
use std::process;

use config::Config;
use error::FileError;
use parser::parser;

use config::{Command, OutputFormat};

fn input_handler(config: &Config) -> Result<(), FileError> {
    let file = File::open(&config.file_path)?;
    let reader = BufReader::new(file);

    let mut stats = stats::Status::new();

    match &config.command {
        Command::Stats { .. } => println!("Analyzing file for stats..."),
        Command::Analyze { format: OutputFormat::CSV, .. } => println!("Analyzing file for CSV output..."),
        Command::Analyze { format: OutputFormat::JSON, .. } => println!("Analyzing file for JSON output..."),
    }

    for line in reader.lines() {

        let line = line?;
        println!("{}", line);

        if line.trim().is_empty() { continue; }

        match parser(&line, config) {
            Ok(Some(frame)) => {
                println!("ID: {} | Payload: {} | Checksum: {}", frame.id, frame.payload, frame.checksum);
                let res = stats::Status::analyse(&mut stats, &line, frame.id, frame.payload, frame.checksum);
                
                match res {
                    Ok(_) => continue,
                    Err(e) => eprintln!("{e}")
                }
            }
            Ok(None) => {}
            Err(e) => {
                    stats::Status::update_error(&mut stats);
                    eprintln!("{e}");
            },
        }
    }

    match &config.command {
        Command::Stats { .. } => stats.display(),
        Command::Analyze { format: OutputFormat::CSV, .. } => stats.display_csv(),
        Command::Analyze { format: OutputFormat::JSON, .. } => stats.display_json(),
    }
    Ok(())
}

fn main() {
    let config = Config::from_args().unwrap_or_else(|err| {
        eprintln!("Error: {}\nUsage: frametap stats <file> [--id <num>]", err);
        process::exit(1);
    });

    println!("Running {:?} on {}", config.command, config.file_path);
    if let Err(e) = input_handler(&config) {
        eprintln!("Error: {e}");
        process::exit(1);
    }
}