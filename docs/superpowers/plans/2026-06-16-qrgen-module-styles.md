# qrgen Module Styles Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add a `--style` flag (`square`/`rounded`/`dots`/`connected`) that changes the shape of QR modules in the SVG, keeping finder-pattern "eyes" square and auto-bumping error correction to `H` for styled output.

**Architecture:** All shape logic lives in `src/render.rs` (the hand-rolled SVG renderer); the `qrcode` crate is untouched. A `Style` enum drives a per-module branch; an `is_in_eye` helper forces finder-pattern modules to stay square. `src/cli.rs` adds the `--style` flag, makes `-e` optional, and owns a pure `resolve_ecc` helper. `main.rs` threads both through.

**Tech Stack:** Rust, `qrcode` (matrix only), `clap` (derive, `ValueEnum`), `assert_cmd`/`predicates` (integration tests).

**Spec:** `docs/superpowers/specs/2026-06-16-qrgen-module-styles-design.md`

---

## File Structure

- `src/render.rs` — add `Style` enum, `is_in_eye`, shape-emitter helpers, and a `style` parameter on `to_svg`. Existing inline tests get the new arg plus per-style tests.
- `src/cli.rs` — add `--style` field (type `render::Style`), change `ecc` to `Option<Ecc>`, add `resolve_ecc`. New unit tests.
- `src/main.rs` — resolve effective ECC via `resolve_ecc`, pass `args.style` to `to_svg`.
- `tests/cli.rs` — integration tests for `--style dots`/`connected` and the default.
- `README.md` — document `--style` and auto-ECC behavior.

---

## Task 1: Style enum + styled rendering in render.rs

**Files:**
- Modify: `src/render.rs` (full rewrite of the file)
- Modify: `src/main.rs` (keep it compiling — pass `Style::Square` for now)
- Test: inline `#[cfg(test)]` module in `src/render.rs`

- [ ] **Step 1: Rewrite `src/render.rs` with the new tests FIRST**

Replace the **entire** contents of `src/render.rs` with the following. (It contains the new `Style` enum, the new `to_svg` signature, helper stubs that `todo!()`, the two updated existing tests, and the new per-style tests — so the tests fail to pass until Step 3.)

```rust
use clap::ValueEnum;
use qrcode::{Color, QrCode};

/// Shape used to draw each dark QR module.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Default, ValueEnum)]
pub enum Style {
    /// Sharp squares (maximum scannability).
    #[default]
    Square,
    /// Rounded-corner squares.
    Rounded,
    /// Circular dots.
    Dots,
    /// Neighbouring modules merge into smooth blobs.
    Connected,
}

/// Render a QR code as an SVG string.
/// `scale` is the pixel size of each module; `margin` is the quiet-zone width
/// in modules; `fg`/`bg` are CSS color strings; `style` is the module shape.
pub fn to_svg(code: &QrCode, scale: u32, margin: u32, fg: &str, bg: &str, style: Style) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use qrcode::QrCode;

    #[test]
    fn dimensions_account_for_scale_and_margin() {
        let code = QrCode::new(b"hello").unwrap();
        let width = code.width() as u32;
        let scale = 8;
        let margin = 4;
        let svg = to_svg(&code, scale, margin, "#000000", "#ffffff", Style::Square);

        let dim = (width + 2 * margin) * scale;
        assert!(svg.contains(&format!("width=\"{dim}\"")), "svg: {svg}");
        assert!(svg.contains(&format!("height=\"{dim}\"")));
    }

    #[test]
    fn includes_colors_and_modules() {
        let code = QrCode::new(b"hello").unwrap();
        let svg = to_svg(&code, 8, 4, "#123456", "#abcdef", Style::Square);

        assert!(svg.starts_with("<?xml"));
        assert!(svg.contains("<svg"));
        assert!(svg.contains("</svg>"));
        assert!(svg.contains("#abcdef")); // background
        assert!(svg.contains("#123456")); // at least one foreground module
        assert!(svg.matches("<rect").count() > 1); // more than just the background rect
    }

    #[test]
    fn square_uses_only_rects() {
        let code = QrCode::new(b"hello").unwrap();
        let svg = to_svg(&code, 8, 4, "#000000", "#ffffff", Style::Square);
        assert!(!svg.contains("<circle"));
        assert!(!svg.contains("<path"));
        assert!(!svg.contains("rx="));
    }

    #[test]
    fn rounded_uses_rx() {
        let code = QrCode::new(b"hello").unwrap();
        let svg = to_svg(&code, 8, 4, "#000000", "#ffffff", Style::Rounded);
        assert!(svg.contains("rx="));
    }

    #[test]
    fn dots_use_circles() {
        let code = QrCode::new(b"hello").unwrap();
        let svg = to_svg(&code, 8, 4, "#000000", "#ffffff", Style::Dots);
        assert!(svg.contains("<circle"));
    }

    #[test]
    fn connected_uses_paths() {
        let code = QrCode::new(b"hello").unwrap();
        let svg = to_svg(&code, 8, 4, "#000000", "#ffffff", Style::Connected);
        assert!(svg.contains("<path"));
    }

    #[test]
    fn dimensions_match_for_all_styles() {
        let code = QrCode::new(b"hello").unwrap();
        let width = code.width() as u32;
        let dim = (width + 2 * 4) * 8;
        for style in [Style::Square, Style::Rounded, Style::Dots, Style::Connected] {
            let svg = to_svg(&code, 8, 4, "#000000", "#ffffff", style);
            assert!(svg.contains(&format!("width=\"{dim}\"")), "style {style:?}");
        }
    }

    #[test]
    fn eyes_stay_square_even_in_dots_mode() {
        // The top-left finder corner module (0,0) is always dark and lies in the
        // eye region, so it must render as a square <rect> even in Dots mode.
        // Its rect is at x = (margin+0)*scale = 32, y = 32 for margin=4, scale=8.
        let code = QrCode::new(b"hello").unwrap();
        let svg = to_svg(&code, 8, 4, "#000000", "#ffffff", Style::Dots);
        assert!(svg.contains("<rect x=\"32\" y=\"32\" width=\"8\" height=\"8\""), "svg: {svg}");
    }
}
```

- [ ] **Step 2: Run the tests to verify they fail**

Run: `cargo test --lib render 2>&1 | tail -20`
Expected: the test binary compiles but tests FAIL/panic in `todo!()`. (If it does not compile, fix only compile errors — do not implement yet.)

- [ ] **Step 3: Implement `to_svg` and helpers**

Replace the `to_svg` stub (the function with `todo!()`) with the following — insert these items between the `Style` enum and the `#[cfg(test)]` module:

```rust
/// Whether `(row, col)` falls inside one of the three 7x7 finder-pattern
/// ("eye") blocks: top-left, top-right, and bottom-left corners.
fn is_in_eye(row: u32, col: u32, width: u32) -> bool {
    let in_block = |r0: u32, c0: u32| row >= r0 && row < r0 + 7 && col >= c0 && col < c0 + 7;
    in_block(0, 0) || in_block(0, width - 7) || in_block(width - 7, 0)
}

fn square(x: u32, y: u32, s: u32, fg: &str) -> String {
    format!("<rect x=\"{x}\" y=\"{y}\" width=\"{s}\" height=\"{s}\" fill=\"{fg}\"/>\n")
}

fn rounded(x: u32, y: u32, s: u32, fg: &str) -> String {
    let r = s as f64 * 0.35;
    format!("<rect x=\"{x}\" y=\"{y}\" width=\"{s}\" height=\"{s}\" rx=\"{r:.2}\" ry=\"{r:.2}\" fill=\"{fg}\"/>\n")
}

fn dot(x: u32, y: u32, s: u32, fg: &str) -> String {
    let cx = x as f64 + s as f64 / 2.0;
    let cy = y as f64 + s as f64 / 2.0;
    let r = s as f64 * 0.46;
    format!("<circle cx=\"{cx:.2}\" cy=\"{cy:.2}\" r=\"{r:.2}\" fill=\"{fg}\"/>\n")
}

// One <path> for the module's cell. Each corner is rounded only when BOTH of
// its orthogonal neighbours are light, so runs of modules merge into blobs.
#[allow(clippy::too_many_arguments)]
fn connected(x: u32, y: u32, s: u32, fg: &str, up: bool, down: bool, left: bool, right: bool) -> String {
    let x = x as f64;
    let y = y as f64;
    let s = s as f64;
    let r = s * 0.5;
    let tl = if !up && !left { r } else { 0.0 };
    let tr = if !up && !right { r } else { 0.0 };
    let br = if !down && !right { r } else { 0.0 };
    let bl = if !down && !left { r } else { 0.0 };

    let mx = x + tl;
    let ht = s - tl - tr;
    let vr = s - tr - br;
    let nbr = -br;
    let hb = -(s - br - bl);
    let nbl = -bl;
    let vl = -(s - bl - tl);
    let ntl = -tl;
    format!(
        "<path fill=\"{fg}\" d=\"M{mx:.2},{y:.2} h{ht:.2} a{tr:.2},{tr:.2} 0 0 1 {tr:.2},{tr:.2} \
         v{vr:.2} a{br:.2},{br:.2} 0 0 1 {nbr:.2},{br:.2} h{hb:.2} a{bl:.2},{bl:.2} 0 0 1 {nbl:.2},{nbl:.2} \
         v{vl:.2} a{tl:.2},{tl:.2} 0 0 1 {tl:.2},{ntl:.2} z\"/>\n"
    )
}

pub fn to_svg(code: &QrCode, scale: u32, margin: u32, fg: &str, bg: &str, style: Style) -> String {
    let width = code.width() as u32;
    let dim = (width + 2 * margin) * scale;
    let colors = code.to_colors();
    // Out-of-bounds coordinates count as light (off).
    let dark_at = |r: i64, c: i64| -> bool {
        r >= 0
            && c >= 0
            && (r as u32) < width
            && (c as u32) < width
            && colors[(r as u32 * width + c as u32) as usize] == Color::Dark
    };

    let mut svg = String::new();
    svg.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    // crispEdges suits sharp squares; styled shapes want default antialiasing.
    let extra = if style == Style::Square {
        " shape-rendering=\"crispEdges\""
    } else {
        ""
    };
    svg.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{dim}\" height=\"{dim}\" \
         viewBox=\"0 0 {dim} {dim}\"{extra}>\n"
    ));
    svg.push_str(&format!("<rect width=\"{dim}\" height=\"{dim}\" fill=\"{bg}\"/>\n"));

    for row in 0..width {
        for col in 0..width {
            if !dark_at(row as i64, col as i64) {
                continue;
            }
            let x = (margin + col) * scale;
            let y = (margin + row) * scale;
            let force_square = style == Style::Square || is_in_eye(row, col, width);
            let piece = if force_square {
                square(x, y, scale, fg)
            } else {
                match style {
                    Style::Rounded => rounded(x, y, scale, fg),
                    Style::Dots => dot(x, y, scale, fg),
                    Style::Connected => {
                        let up = dark_at(row as i64 - 1, col as i64);
                        let down = dark_at(row as i64 + 1, col as i64);
                        let left = dark_at(row as i64, col as i64 - 1);
                        let right = dark_at(row as i64, col as i64 + 1);
                        connected(x, y, scale, fg, up, down, left, right)
                    }
                    // force_square already handled Square; keep the match exhaustive.
                    Style::Square => square(x, y, scale, fg),
                }
            };
            svg.push_str(&piece);
        }
    }

    svg.push_str("</svg>\n");
    svg
}
```

- [ ] **Step 4: Keep `main.rs` compiling**

`to_svg` now takes a 6th argument. Update `src/main.rs` so the crate still builds: change the import line and the call.

Change:
```rust
use qrgen::render::to_svg;
```
to:
```rust
use qrgen::render::{to_svg, Style};
```

Change:
```rust
    let svg = to_svg(&code, args.scale, args.margin, &args.fg, &args.bg);
```
to:
```rust
    let svg = to_svg(&code, args.scale, args.margin, &args.fg, &args.bg, Style::Square);
```

- [ ] **Step 5: Run the full suite**

Run: `cargo test 2>&1 | grep -E "test result|error\["`
Expected: all tests PASS (render lib tests now include the new per-style tests; cli + integration unchanged). No `error[...]`.

- [ ] **Step 6: Lint**

Run: `cargo clippy --all-targets -- -D warnings`
Expected: no warnings (the `connected` arg count is silenced with `#[allow(clippy::too_many_arguments)]`).

- [ ] **Step 7: Commit**

```bash
git add src/render.rs src/main.rs
git commit -m "feat: add Style enum and styled module rendering (eyes stay square)"
```

---

## Task 2: --style flag, optional -e, and resolve_ecc in cli.rs

**Files:**
- Modify: `src/cli.rs`
- Modify: `src/main.rs`
- Test: inline `#[cfg(test)]` module in `src/cli.rs`

- [ ] **Step 1: Add the failing tests to `src/cli.rs`**

At the top of `src/cli.rs`, add an import for `Style` right after the existing `use qrcode::EcLevel;` line:
```rust
use crate::render::Style;
```

Then, inside the existing `#[cfg(test)] mod tests { ... }` block in `src/cli.rs`, add these tests (keep the existing ones):
```rust
    #[test]
    fn resolve_ecc_uses_m_for_square_when_unset() {
        assert_eq!(resolve_ecc(None, Style::Square), EcLevel::M);
    }

    #[test]
    fn resolve_ecc_bumps_to_h_for_styled_when_unset() {
        assert_eq!(resolve_ecc(None, Style::Rounded), EcLevel::H);
        assert_eq!(resolve_ecc(None, Style::Dots), EcLevel::H);
        assert_eq!(resolve_ecc(None, Style::Connected), EcLevel::H);
    }

    #[test]
    fn resolve_ecc_honors_explicit_level() {
        assert_eq!(resolve_ecc(Some(Ecc::L), Style::Connected), EcLevel::L);
        assert_eq!(resolve_ecc(Some(Ecc::Q), Style::Square), EcLevel::Q);
    }

    #[test]
    fn style_parses_case_insensitively() {
        use clap::Parser;
        let a = Args::try_parse_from(["qrgen", "hi", "--style", "Connected"]).unwrap();
        assert_eq!(a.style, Style::Connected);
        let b = Args::try_parse_from(["qrgen", "hi", "--style", "dots"]).unwrap();
        assert_eq!(b.style, Style::Dots);
    }

    #[test]
    fn ecc_is_none_when_unset() {
        use clap::Parser;
        let a = Args::try_parse_from(["qrgen", "hi"]).unwrap();
        assert_eq!(a.ecc, None);
    }
```

- [ ] **Step 2: Run the tests to verify they fail**

Run: `cargo test --lib cli 2>&1 | tail -20`
Expected: compile errors — `resolve_ecc` not found, `Args` has no `style` field, `ecc` is not `Option`. (This confirms the tests exercise not-yet-written code.)

- [ ] **Step 3: Add `--style`, make `-e` optional, and add `resolve_ecc`**

In `src/cli.rs`, change the `ecc` field. Replace:
```rust
    /// Error correction level
    #[arg(short = 'e', long = "error-correction", value_enum, ignore_case = true, default_value_t = Ecc::M)]
    pub ecc: Ecc,
```
with:
```rust
    /// Error correction level [default: M, or H when --style is not square]
    #[arg(short = 'e', long = "error-correction", value_enum, ignore_case = true)]
    pub ecc: Option<Ecc>,

    /// Module shape
    #[arg(long, value_enum, ignore_case = true, default_value_t = Style::Square)]
    pub style: Style,
```

Then add the `resolve_ecc` function. Place it just above the `#[derive(Parser, Debug)] pub struct Args` definition (after `parse_hex`):
```rust
/// Resolve the effective error-correction level. An explicit `-e` always wins;
/// otherwise styled output bumps to `H` for resilience and square stays `M`.
pub fn resolve_ecc(ecc: Option<Ecc>, style: Style) -> EcLevel {
    match ecc {
        Some(e) => e.to_level(),
        None if style == Style::Square => EcLevel::M,
        None => EcLevel::H,
    }
}
```

- [ ] **Step 4: Re-wire `src/main.rs`**

Replace the entire contents of `src/main.rs` with:
```rust
use clap::Parser;
use qrcode::QrCode;
use qrgen::cli::{resolve_ecc, Args};
use qrgen::render::to_svg;
use std::io::Write;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args = Args::parse();

    let level = resolve_ecc(args.ecc, args.style);
    let code = match QrCode::with_error_correction_level(args.text.as_bytes(), level) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("qrgen: cannot encode input: {e}");
            return ExitCode::FAILURE;
        }
    };

    let svg = to_svg(&code, args.scale, args.margin, &args.fg, &args.bg, args.style);
    if let Err(e) = std::io::stdout().write_all(svg.as_bytes()) {
        // A closed pipe (e.g. `qrgen ... | head`) is not an error worth reporting.
        if e.kind() != std::io::ErrorKind::BrokenPipe {
            eprintln!("qrgen: cannot write output: {e}");
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}
```

- [ ] **Step 5: Run the full suite**

Run: `cargo test 2>&1 | grep -E "test result|error\["`
Expected: all tests PASS, no `error[...]`.

- [ ] **Step 6: Lint**

Run: `cargo clippy --all-targets -- -D warnings`
Expected: no warnings.

- [ ] **Step 7: Commit**

```bash
git add src/cli.rs src/main.rs
git commit -m "feat: --style flag with auto error-correction bump for styled output"
```

---

## Task 3: Integration tests and README

**Files:**
- Modify: `tests/cli.rs`
- Modify: `README.md`

- [ ] **Step 1: Add integration tests**

Append these tests to `tests/cli.rs` (after the existing tests; `use predicates::prelude::*;` at the top already provides `.not()`):
```rust
#[test]
fn style_dots_emits_circles() {
    Command::cargo_bin("qrgen")
        .unwrap()
        .args(["hello", "--style", "dots"])
        .assert()
        .success()
        .stdout(predicate::str::contains("<circle"));
}

#[test]
fn style_connected_emits_paths() {
    Command::cargo_bin("qrgen")
        .unwrap()
        .args(["hello", "--style", "connected"])
        .assert()
        .success()
        .stdout(predicate::str::contains("<path"));
}

#[test]
fn default_style_has_no_circles() {
    Command::cargo_bin("qrgen")
        .unwrap()
        .arg("hello")
        .assert()
        .success()
        .stdout(predicate::str::contains("<rect"))
        .stdout(predicate::str::contains("<circle").not());
}
```

- [ ] **Step 2: Run the integration tests**

Run: `cargo test --test cli 2>&1 | grep -E "test result"`
Expected: PASS (8 integration tests total — 5 existing + 3 new).

- [ ] **Step 3: Update `README.md`**

In the Options table in `README.md`, add a `--style` row immediately after the `-e, --error-correction` row:
```markdown
| `--style <square\|rounded\|dots\|connected>` | `square` | Module shape (case-insensitive) |
```

Change the error-correction row's default note to reflect the auto-bump. Replace:
```markdown
| `-e, --error-correction <L\|M\|Q\|H>` | `M` | Error correction level |
```
with:
```markdown
| `-e, --error-correction <L\|M\|Q\|H>` | `M`* | Error correction level (*`H` when `--style` is not `square`) |
```

Add this paragraph just below the Options table:
```markdown
Styled shapes (`rounded`, `dots`, `connected`) keep the three finder-pattern
"eyes" square for reliable scanning, and default to error-correction level `H`
unless you pass `-e` explicitly. Example:

    qrgen "https://example.com" --style connected > code.svg
```

- [ ] **Step 4: Verify the whole project**

Run: `cargo test && cargo clippy --all-targets -- -D warnings 2>&1 | tail -3`
Expected: all tests pass, no clippy warnings.

- [ ] **Step 5: Smoke-test the styled output**

Run: `cargo run --quiet -- "https://example.com" --style connected > /tmp/qr-connected.svg && grep -c "<path" /tmp/qr-connected.svg`
Expected: a non-zero count of `<path` elements; `/tmp/qr-connected.svg` opens as a scannable QR with blob-style modules and square corners.

- [ ] **Step 6: Commit**

```bash
git add tests/cli.rs README.md
git commit -m "test: integration tests for styled output; docs: document --style"
```

---

## Self-Review Notes

- **Spec coverage:** `--style` flag (Task 2), four shapes + eye-square logic (Task 1: `Style`, `is_in_eye`, shape helpers), auto-ECC bump (`resolve_ecc`, Task 2), `to_svg` signature change (Task 1), main wiring (Task 2), all unit + integration tests (Tasks 1–3), README (Task 3). All spec sections covered.
- **Type consistency:** `Style { Square, Rounded, Dots, Connected }`, `to_svg(&QrCode, u32, u32, &str, &str, Style) -> String`, `resolve_ecc(Option<Ecc>, Style) -> EcLevel`, `Args.ecc: Option<Ecc>`, `Args.style: Style` — used identically across render, cli, and main.
- **No placeholders:** every code step is complete; `todo!()` appears only as the deliberate TDD red-state stub in Task 1 Step 1, implemented in Step 3.
