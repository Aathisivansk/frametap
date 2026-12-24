mod config;
mod error;
mod parser;
mod stats;

use std::fs;
use std::process;
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::collections::BTreeMap;


use config::{Command,Config, OutputFormat};
use error::FileError;
use parser::parser;


fn input_handler(config: &Config) -> Result<(), FileError> {
    let file = fs::File::open(&config.file_path)?;
    let mut reader = BufReader::new(file);
    println!("");

    match &config.command {
        Command::Stats { .. } => println!("Analyzing file for stats...\n"),
        Command::Analyze { format: OutputFormat::CSV, .. } => println!("Analyzing file for CSV output..."),
        Command::Analyze { format: OutputFormat::JSON, .. } => println!("Analyzing file for JSON output..."),
    }

    let mut per_id: BTreeMap<u8, stats::Status> = BTreeMap::new();
    let mut overall = stats::Status::new();

    let mut line = String::with_capacity(64);
    while reader.read_line(&mut line)? > 0 {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            line.clear();
            continue;
        }

        match parser(trimmed, config) {
            Ok(Some(frame)) => {
                match stats::Status::validate_and_parse_payload(
                    trimmed,
                    frame.id,
                    frame.payload,
                    frame.checksum,
                ) {
                    Ok((id_key, data)) => {
                        let _ = overall.record(data);
                        let _ = per_id
                            .entry(id_key)
                            .or_insert_with(stats::Status::new)
                            .record(data);
                    }
                    Err(e) => {
                        overall.update_error();
                        if let Ok(key) = u8::from_str_radix(frame.id.trim(), 16) {
                            per_id.entry(key).or_insert_with(stats::Status::new).update_error();
                        }
                        eprintln!("{e}");
                    }
                }
            }
            Ok(None) => {}
            Err(e) => {
                overall.update_error();
                eprintln!("{e}");
            }
        }

        line.clear();
    }

    match &config.command {
        Command::Stats { .. } => {
            overall.display();
            for (id, status) in &per_id {
                println!("\nID: {:02X}", id);
                status.display();
            }
        }
        Command::Analyze { format, path } => {
            if let Some(out_path) = path {
                let file = fs::File::create(out_path)?;
                let mut writer = BufWriter::new(file);
                match format {
                    OutputFormat::JSON => stats::write_json_report(&mut writer, &overall, &per_id)?,
                    OutputFormat::CSV => stats::write_csv_report(&mut writer, &overall, &per_id)?,
                }
                writer.flush()?;
                eprintln!("Report written to {out_path}");
            } else {
                let stdout = io::stdout();
                let mut writer = BufWriter::new(stdout.lock());
                match format {
                    OutputFormat::JSON => stats::write_json_report(&mut writer, &overall, &per_id)?,
                    OutputFormat::CSV => stats::write_csv_report(&mut writer, &overall, &per_id)?,
                }
                writer.flush()?;
            }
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