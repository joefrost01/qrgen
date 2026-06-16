# qrgen — QR code generator CLI

**Date:** 2026-06-16
**Status:** Approved

## Overview

`qrgen` is a single-binary Rust CLI that encodes text as a QR code and writes
an SVG to stdout. All styling is controlled by flags. Encoding correctness is
delegated to the mature `qrcode` crate; `qrgen` owns only argument parsing and
SVG rendering.

## Usage

```
qrgen "https://example.com" > code.svg
qrgen "hello" -e H --scale 12 --margin 4 --fg "#1a1a1a" --bg "#ffffff" > code.svg
```

Output always goes to stdout; the user redirects to a file. Diagnostics go to
stderr.

## Flags

| Flag | Default | Meaning |
|------|---------|---------|
| `<TEXT>` (positional, required) | — | Data to encode |
| `-e, --error-correction <L\|M\|Q\|H>` | `M` | Error correction level |
| `-s, --scale <N>` | `8` | Pixel size of each QR module |
| `-m, --margin <N>` | `4` | Quiet-zone border width, in modules |
| `--fg <HEX>` | `#000000` | Foreground (dark module) color |
| `--bg <HEX>` | `#ffffff` | Background color |

## Dependencies

- `qrcode` — QR encoding (Reed-Solomon error correction, matrix placement).
  Used only to obtain the module matrix and width.
- `clap` (derive feature) — argument parsing, `--help`, value validation.

## Architecture

Three small, independently-testable units.

### 1. `cli`
A clap-derived struct defining the arguments. Responsibilities:
- Parse the positional text and all flags.
- Map `-e L|M|Q|H` to the `qrcode` crate's `EcLevel`.
- Validate `--fg` / `--bg` as `#RRGGBB` hex strings.

Invalid ECC levels or malformed hex are rejected by clap with a usage message
and a non-zero exit.

### 2. `render`
A pure function with no I/O:

```
fn to_svg(code: &QrCode, scale: u32, margin: u32, fg: &str, bg: &str) -> String
```

It reads the module matrix from `code`, then builds an SVG string by hand:
- Overall dimensions: `(code.width() + 2 * margin) * scale`.
- A full-canvas background `<rect>` in `bg`.
- One foreground `<rect>` per dark module (offset by the margin and scaled), or
  a single combined `<path>` for compactness.

Rendering the SVG by hand — rather than using the `qrcode` crate's built-in SVG
renderer — gives exact control over scale, margin, and colors.

### 3. `main`
Wires the pieces together: parse args → `QrCode::with_error_correction_level`
→ `render::to_svg` → `println!`. On encoding error, print to stderr and exit
with a non-zero status.

## Error handling

- Invalid hex color or unknown ECC level → clap rejects with usage message (exit
  non-zero).
- Data exceeding QR capacity → `qrcode` returns an error; surface its message to
  stderr and exit 1.

## Testing

- **Unit (`render`):** known input → assert the SVG contains the expected
  width/height, the foreground and background colors, and the expected count of
  dark-module rects.
- **Unit (`cli`):** ECC-level parsing (L/M/Q/H → `EcLevel`) and hex-color
  validation accept valid values and reject invalid ones.
- **Integration:** invoke the built binary with sample input and assert it exits
  0 and emits a well-formed `<svg>` document; assert a non-zero exit on
  over-capacity input.

## Out of scope (YAGNI)

- PNG / terminal output formats.
- Reading input from stdin or a file.
- Logo/image embedding, rounded modules, gradients.
- Library/crate publishing surface (kept as a binary only for now).
