# qrgen — styled module shapes

**Date:** 2026-06-16
**Status:** Approved
**Extends:** [2026-06-16-qrgen-cli-design.md](2026-06-16-qrgen-cli-design.md)

## Overview

Add a `--style` flag that controls the shape of QR modules in the SVG output:
`square` (current behavior), `rounded`, `dots`, and `connected`. Because qrgen
already hand-renders the SVG from the module matrix, this is purely a rendering
change — the `qrcode` crate is unaffected.

Two reliability safeguards are built in so a stylized code still scans well:
the finder patterns ("eyes") always render square, and error correction
auto-bumps to `H` for styled output unless the user sets it explicitly.

## Usage

```
qrgen "https://example.com" --style connected > code.svg
qrgen "hello" --style dots -e Q > code.svg
qrgen "hello" > code.svg          # unchanged: square modules, ECC M
```

## New flag

| Flag | Default | Meaning |
|------|---------|---------|
| `--style <square\|rounded\|dots\|connected>` | `square` | Module shape. Case-insensitive (like `-e`). |

`square` reproduces today's output byte-for-byte, so existing behavior and the
existing tests are unchanged.

## Reliability safeguards

### Eyes stay square

The three finder patterns occupy fixed 7×7 blocks at the corners of the matrix:
top-left `(0..7, 0..7)`, top-right `(0..7, width-7..width)`, and bottom-left
`(width-7..width, 0..7)`. A helper `is_in_eye(row, col, width) -> bool` reports
whether a coordinate falls in any of these blocks. Any dark module in an eye
block renders as a sharp square regardless of `--style`; only data modules get
the chosen shape. This requires no crate support — it is pure position math.

### Auto-bumped error correction

The effective ECC level is resolved as:

| `-e` provided? | style | effective ECC |
|----------------|-------|---------------|
| yes | any | the value the user passed |
| no | `square` | `M` (unchanged default) |
| no | `rounded`/`dots`/`connected` | `H` (~30% recovery) |

To detect "user didn't pass `-e`", the `ecc` argument becomes
`Option<Ecc>` (absent → `None`). A pure helper performs the resolution:

```
fn resolve_ecc(ecc: Option<Ecc>, style: Style) -> EcLevel
```

## Rendering (`src/render.rs`)

A new enum describes the shape:

```rust
pub enum Style { Square, Rounded, Dots, Connected }
```

`Style` derives `clap::ValueEnum` (plus `Copy, Clone, Debug, PartialEq, Eq,
Default` with `Square` as `#[default]`) so the CLI can use it directly. `render`
already depends on `qrcode`; adding a `clap::ValueEnum` derive is an acceptable,
small coupling that avoids a duplicate enum + mapping.

`to_svg` gains a `style` parameter:

```rust
pub fn to_svg(code: &QrCode, scale: u32, margin: u32, fg: &str, bg: &str, style: Style) -> String
```

For each dark module at `(row, col)`:
- If `style == Square` OR `is_in_eye(row, col, width)` → emit a square
  `<rect x y width=scale height=scale>` (current code path).
- Else branch on `style`:
  - `Rounded` → `<rect ... rx=R ry=R>` with `R ≈ 0.35 * scale`.
  - `Dots` → `<circle cx cy r>` with `r ≈ 0.46 * scale`, centered in the cell.
  - `Connected` → one `<path>` for the module's cell, where each of the four
    corners is rounded (`R ≈ 0.5 * scale`) only when **both** orthogonal
    neighbours of that corner are light (off). Modules in a run therefore merge
    into smooth blobs; isolated modules become fully rounded dots. Neighbour
    lookups read the module matrix (dark/light), independent of how neighbours
    are themselves rendered.

The background rect and overall dimensions are unchanged from the base design:
`dim = (width + 2*margin) * scale`.

## CLI (`src/cli.rs`)

- Add `pub style: Style` field with `#[arg(long, value_enum, ignore_case = true, default_value_t = Style::Square)]`.
- Change `pub ecc: Option<Ecc>` (drop the `default_value_t`); document in the
  help text that the default is `M`, or `H` when a non-square `--style` is used.
- Add `pub fn resolve_ecc(ecc: Option<Ecc>, style: Style) -> EcLevel` implementing
  the table above.

## main (`src/main.rs`)

Resolve the effective ECC and thread the style through:

```rust
let level = qrgen::cli::resolve_ecc(args.ecc, args.style);
let code = QrCode::with_error_correction_level(args.text.as_bytes(), level)?;
let svg = to_svg(&code, args.scale, args.margin, &args.fg, &args.bg, args.style);
```

(Error and broken-pipe handling unchanged.)

## Testing

**`render` unit tests:**
- `dots` output contains `<circle` and no styled `<rect>` for data modules.
- `connected` output contains `<path`.
- `rounded` output contains `rx=` on data-module rects.
- An eye-region module renders as a square `<rect>` even when `style == Dots`
  (assert a known top-left finder coordinate produces a rect, not a circle).
- `square` output is identical to the pre-change renderer (still only `<rect>`).
- Dimensions unchanged across styles.

**`cli` unit tests:**
- `resolve_ecc(None, Style::Square) == EcLevel::M`.
- `resolve_ecc(None, Style::Connected) == EcLevel::H` (and for `Dots`/`Rounded`).
- `resolve_ecc(Some(Ecc::L), Style::Connected) == EcLevel::L` (explicit wins).
- `--style` parses case-insensitively (e.g. `Connected`, `connected`).

**Integration tests:**
- `--style dots` exits 0 and stdout contains `<circle`.
- `--style connected` exits 0 and stdout contains `<path`.
- Default invocation (no `--style`) stdout contains `<rect` and no `<circle`.

## Out of scope (YAGNI)

- Rounded or custom-shaped finder patterns (eyes are always square).
- Per-corner / per-eye styling controls.
- Gradients, logo embedding, image fills.
- Configurable corner-radius values (fixed ratios per style).
