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

use std::collections::BTreeMap;

fn input_handler(config: &Config) -> Result<(), FileError> {
    let file = File::open(&config.file_path)?;
    let reader = BufReader::new(file);

    match &config.command {
        Command::Stats { .. } => println!("Analyzing file for stats..."),
        Command::Analyze { format: OutputFormat::CSV, .. } => println!("Analyzing file for CSV output..."),
        Command::Analyze { format: OutputFormat::JSON, .. } => println!("Analyzing file for JSON output..."),
    }

    let mut per_id: BTreeMap<String, stats::Status> = BTreeMap::new();
    let mut overall = stats::Status::new();

    for line in reader.lines() {

        let line = line?;
        println!("{}", line);

        if line.trim().is_empty() { continue; }

        match parser(&line, config) {
            Ok(Some(frame)) => {
                println!("ID: {} | Payload: {} | Checksum: {}", frame.id, frame.payload, frame.checksum);

                let res = stats::Status::validate_and_parse_payload(&line, frame.id, frame.payload, frame.checksum);

                match res {
                    Ok(data) => {
                        let id_key = frame.id.trim().to_ascii_uppercase();
                        let _ = overall.record(data);
                        let _ = per_id
                            .entry(id_key)
                            .or_insert_with(stats::Status::new)
                            .record(data);
                    }
                    Err(e) => {
                        overall.update_error();
                        eprintln!("{e}");
                    }
                }
            }
            Ok(None) => {}
            Err(e) => {
                    stats::Status::update_error(&mut overall);
                    eprintln!("{e}");
            },
        }
    }

    match &config.command {
        Command::Stats { .. } => {
            overall.display();
            for (id, status) in &per_id {
                println!("\nID: {id}");
                status.display();
            }
        }
        Command::Analyze { format: OutputFormat::CSV, .. } => {
            overall.display_csv();
            for (id, status) in &per_id {
                println!("{id}:");
                status.display_csv();
            }
        }
        Command::Analyze { format: OutputFormat::JSON, .. } => {
            overall.display_json();
        }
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