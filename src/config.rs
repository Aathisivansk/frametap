use std::env;

#[derive(Debug)]
pub enum Command {
    Stats { id: Option<String> },
    Analyze { format: OutputFormat, path: Option<String> },
}

#[derive(Debug)]
pub enum OutputFormat {
    JSON,
    CSV,
}

#[derive(Debug)]
pub struct Config {
    pub command: Command,
    pub file_path: String,
}

impl Config {
    // 1. Public entry point (used by main.rs)
    pub fn from_args() -> Result<Self, String> {
        Self::parse_from(env::args().skip(1))
    }

    // 2. Testable helper (used by both from_args and unit tests!)
    fn parse_from<I>(mut args: I) -> Result<Self, String>
    where
        I: Iterator<Item = String>,
    {
        let subcommand = args.next().ok_or("Missing command (e.g., 'stats')")?;
        let file_path = args.next().ok_or("Missing log file path (e.g., 'uart.log')")?;

        let command = match subcommand.as_str() {
            "stats" => {
                let mut id = None;
                while let Some(arg) = args.next() {
                    match arg.as_str() {
                        "--id" => {
                            let val_str = args.next().ok_or("--id requires a value")?;
                            id = Some(val_str);
                        }
                        _ => return Err(format!("Unexpected argument: '{}'", arg)),
                    }
                }
                Command::Stats { id }
            }
            "analyse" => {
                let output_location = args.next().ok_or("Enter output filename")?;
                let out_format: Vec<&str> = output_location.split(".").collect();
                if out_format.len() != 2 {
                    return Err("Output filename must have an extension (e.g., 'output.json' or 'output.csv')".to_string());
                }
                let format = match out_format.get(1).unwrap() {
                    &"json" => OutputFormat::JSON,
                    &"csv" => OutputFormat::CSV,
                    _ => return Err("Unexpected output format!".to_string()),
                };
                Command::Analyze { format, path: Some(output_location) }
            }
            other => return Err(format!("Unknown subcommand: '{}'", other)),
        };

        Ok(Config { command, file_path })
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    fn to_args(items: &[&str]) -> impl Iterator<Item = String> {
        items.iter().map(|s| s.to_string()).collect::<Vec<_>>().into_iter()
    }

    #[test]
    fn test_stats_with_id() {
        let cfg = Config::parse_from(to_args(&["stats", "uart.log", "--id", "01"])).unwrap();
        assert_eq!(cfg.file_path, "uart.log");
        assert!(matches!(cfg.command, Command::Stats { id: Some(ref id) } if id == "01"));
    }

    #[test]
    fn test_stats_missing_id_value() {
        let err = Config::parse_from(to_args(&["stats", "uart.log", "--id"])).unwrap_err();
        assert!(err.contains("--id requires a value"));
    }

    #[test]
    fn test_unknown_subcommand() {
        let err = Config::parse_from(to_args(&["dump", "uart.log"])).unwrap_err();
        assert!(err.contains("Unknown subcommand"));
    }
}