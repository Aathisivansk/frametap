# frametap

A fast, **zero-dependency Rust CLI** for parsing, validating, and analyzing hexadecimal UART frame logs (`ID:Payload:Checksum`). Designed for embedded systems workflows, `frametap` checks frame structure, verifies checksums, aggregates overall and per-ID statistics in deterministic sorted order, and exports structured reports in JSON or CSV.

## Features

- **Strict Frame Validation**
  - Enforces exact colon count (`ID:Payload:Checksum`)
  - Rejects missing or whitespace-only fields
  - Validates hex formatting and fixed field lengths (`ID`, 2-byte `Payload`, 1-byte `Checksum`)
  - Verifies frame checksums and tracks all parse/validation errors
- **Per-ID & Overall Statistics**
  - Uses `BTreeMap` for sorted, deterministic per-ID reporting
  - Computes `frames_matched`, `min`, `max`, `avg`, and `errors`
  - Uses checked arithmetic to prevent sum overflow
  - Tracks per-ID error counts for structurally valid frames while keeping malformed lines in overall error totals
- **Structured Reporting**
  - Human-readable console output via `stats` (with optional `--id` filter)
  - `JSON` and `CSV` export via `analyse` to either a file or `stdout`
- **Zero External Dependencies**
  - Built purely with the Rust standard library (`std`)
- **Tested**
  - Unit tests covering config/CLI parsing, frame validation, checksums, statistics aggregation, and JSON/CSV formatting

## Frame Format

Each non-empty line in the log file must follow:

```text
<ID>:<PAYLOAD>:<CHECKSUM>
```

Example `uart.log`:

```text
01:0A14:1F
01:0000:01
01:FFFF:FF
03:00A0:A3
02:FF00:FF
BADLINE
```

## Installation

Clone the repo and build with Cargo:

```bash
git clone https://github.com/Aathisivansk/frametap.git
cd frametap
cargo build --release
```

The compiled binary will be at `target/release/frametap`.

## Usage

### 1. Print statistics (`stats`)

Analyze all frames in a log file:

```bash
cargo run -- stats uart.log
```

Filter statistics for a specific frame ID:

```bash
cargo run -- stats uart.log --id 01
```

### 2. Export analysis (`analyse`)

Write a JSON report to a file:

```bash
cargo run -- analyse uart.log output.json
```

Write a CSV report to a file:

```bash
cargo run -- analyse uart.log output.csv
```

Print directly to `stdout`:

```bash
cargo run -- analyse uart.log json
cargo run -- analyse uart.log csv
```

## Example Output

### JSON (`output.json`)

```json
{
  "overall": {
    "frames_matched": 6,
    "min": 0,
    "max": 65535,
    "avg": 11809.33,
    "errors": 15
  },
  "by_id": {
    "01": {
      "frames_matched": 5,
      "min": 0,
      "max": 65535,
      "avg": 14139.20,
      "errors": 6
    },
    "02": {
      "frames_matched": 0,
      "min": null,
      "max": null,
      "avg": null,
      "errors": 1
    },
    "03": {
      "frames_matched": 1,
      "min": 160,
      "max": 160,
      "avg": 160.00,
      "errors": 0
    }
  }
}
```

### CSV (`output.csv`)

```csv
id,frames_matched,min,max,avg,errors
OVERALL,6,0,65535,11809.33,15
01,5,0,65535,14139.20,6
02,0,N/A,N/A,N/A,1
03,1,160,160,160.00,0
```

## Project Structure

```text
src/
├── main.rs      # Entry point, file I/O loop, and report export wiring
├── config.rs    # CLI argument parsing and subcommand definitions
├── parser.rs    # Frame splitting, colon-count checks, and ID filtering
├── stats.rs     # Checksum/payload validation, BTreeMap aggregation, JSON/CSV builders
├── error.rs     # Custom FileError, ParserError, and ErrorType implementations
└── lib.rs       # Library module root
```

## Running Tests

```bash
cargo test
```

## Benchmark

Measured on a 10M-line synthetic log (`9,980,000` valid frames, `20,000` errors) using the release build (`cargo build --release`) on WSL2:

- **Time:** ~2.2s (`stderr` redirected to `/dev/null`; ~3.0s with errors printed to terminal)
- **Peak RAM:** ~2.1 MB (`2176 KB` max RSS)
- **Throughput:** ~4.5M lines/sec

```bash
/usr/bin/time -f "Time: %es | Peak RAM: %M KB" ./target/release/frametap stats test.log >/dev/null
```

## Roadmap

- Migrate manual CLI argument parsing to `clap`
- Replace manual JSON/CSV string formatting with `serde` and `serde_json`
- Suppress diagnostic `stdout` output during `analyse` mode for cleaner piping (e.g., `| jq`)

## License

MIT