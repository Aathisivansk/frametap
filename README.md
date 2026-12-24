# `frametap` — Project Overview, Sample Input & Test Cases

**`frametap`** is a command-line log reader for hardware and embedded engineers. When a microcontroller spits out raw hex lines over UART or a serial monitor, you feed that file into `frametap` to split each line into structured fields, verify the checksum, flag corrupted packets, filter what you care about, and print summary stats (or export JSON/CSV).

The "zero-allocation core" part means the parser borrows slices directly from the line you just read instead of copying strings or allocating heap buffers for every packet—useful when chewing through large captures.

---

## Sample Input (`uart.log`)

Imagine a simple text-framed protocol: `ID:PAYLOAD_HEX:CHECKSUM_HEX` (plus a few noisy/broken lines):

```text
01:0A14:1F
02:FF00:FF
01:0C18:2B
BADLINE
03:00A0:A3
01:0E:0F
02:FF01:00
```

---

## Test Cases & Possible Outputs

### Test Case 1: Happy path & summary stats (`stats`)
* **Input:** Valid frames with sensor ID `01` (e.g., temperature/ADC readings) and status ID `02`.
* **Command:** `frametap stats uart.log --id 01`
* **Possible output:**

```text
frames_matched: 2
min: 10 (0x0A)
max: 12 (0x0C)
avg: 11.0
errors: 0
```

### Test Case 2: Corrupted checksum & truncated packet (`errors`)
* **Input:** `01:0E:0F` (wrong checksum) and `BADLINE` (missing structure).
* **Command:** `frametap errors uart.log`
* **Possible output:**

```text
line 4: BadHeader ("BADLINE")
line 6: BadChecksum (expected 0x1D, got 0x0F)
```

* **JSON export (`--format json`):**

```json
{
  "total_lines": 7,
  "valid_frames": 4,
  "error_count": 3,
  "top_fault_ids": [
    { "id": "01", "count": 1 }
  ],
  "recent_errors": [
    "BadHeader",
    "Truncated",
    "BadChecksum"
  ]
}
```

### Test Case 3: Threshold filtering + CSV export
* **Input:** Mixed telemetry values across multiple IDs.
* **Command:** `frametap stats uart.log --min-val 12 --format csv`
* **Possible output:**

```csv
id,count,min,max,avg
01,1,12,12,12.0
```

### Test Case 4: Edge cases (unit tests)
* **Empty / whitespace-only line** -> `ParseError::Truncated` (or skipped cleanly if your spec treats blank lines as non-frames).
* **Odd hex digit count** (e.g., `01:ABC:10`) -> `ParseError::BadHeader` / invalid hex error.
* **Trailing newline / `\r\n` (CRLF)** -> still parses cleanly without borrowing `\r` into the payload.

### Test Case 5: Ring buffer retention (`watch` / last-N faults)
* **Input:** A stream of 25 lines where 20 are malformed, with `RingLog<..., 16>`.
* **Expected behavior:** Only the **last 16** fault records stay in memory; older faults drop off automatically without growing heap usage.

---

## Quick Pointers for Your 2 Design Checks

1. **Reused buffer + `RingLog<Frame<'a>, 16>`:** Because `Frame<'a>` borrows from `buf`, overwriting `buf` on the next `read_line` invalidates earlier frames—the borrow checker will reject storing `Frame<'a>` across iterations in a single-buffer loop. Common fixes: own a copy of the line/payload inside the ring entry (e.g., an owned `FaultRecord` or `Vec<u8>`/`heapless::Vec` for the *cold* error path), or keep owned line buffers per slot if you truly want zero-reparse slices.
2. **Closure (`F: Fn(&Frame) -> bool`) vs. `FrameFilter` trait:** Prefer a generic closure for one-off CLI combinations (`--min-val`, `--id`, `--only-errors`) where callers compose predicates inline without boilerplate. Prefer a `FrameFilter` trait when filters carry state, need a name/description for diagnostics, or must be stored/swapped dynamically (e.g., `Vec<Box<dyn FrameFilter>>` or plugin-style rules).