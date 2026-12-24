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
    pub fn from_args() -> Result<Self, String> {
        let mut args = env::args().skip(1);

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