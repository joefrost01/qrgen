# qrgen

Generate a QR code as an SVG, printed to stdout.

## Install

    cargo install --path .

## Usage

    qrgen "https://example.com" > code.svg
    qrgen "hello" -e H --scale 12 --margin 4 --fg "#1a1a1a" --bg "#ffffff" > code.svg

## Options

| Flag | Default | Meaning |
|------|---------|---------|
| `<TEXT>` | — | Data to encode (required) |
| `-e, --error-correction <L\|M\|Q\|H>` | `M`* | Error correction level (*`H` when `--style` is not `square`) |
| `--style <square\|rounded\|dots\|connected>` | `square` | Module shape (case-insensitive) |
| `-s, --scale <N>` | `8` | Pixel size of each module |
| `-m, --margin <N>` | `4` | Quiet-zone border, in modules |
| `--fg <HEX>` | `#000000` | Foreground color (`#RRGGBB`) |
| `--bg <HEX>` | `#ffffff` | Background color (`#RRGGBB`) |

Styled shapes (`rounded`, `dots`, `connected`) keep the three finder-pattern
"eyes" square for reliable scanning, and default to error-correction level `H`
unless you pass `-e` explicitly. Example:

    qrgen "https://example.com" --style connected > code.svg
