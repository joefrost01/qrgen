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
| `-e, --error-correction <L\|M\|Q\|H>` | `M` | Error correction level |
| `-s, --scale <N>` | `8` | Pixel size of each module |
| `-m, --margin <N>` | `4` | Quiet-zone border, in modules |
| `--fg <HEX>` | `#000000` | Foreground color (`#RRGGBB`) |
| `--bg <HEX>` | `#ffffff` | Background color (`#RRGGBB`) |
