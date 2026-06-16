# qrgen task runner — run `just` to list recipes
# https://github.com/casey/just

# Show available recipes
default:
    @just --list

# Build the debug binary
build:
    cargo build

# Build the optimized release binary
release:
    cargo build --release

# Run the full test suite (unit + integration)
test:
    cargo test

# Run clippy with warnings denied
lint:
    cargo clippy --all-targets -- -D warnings

# Format all source
fmt:
    cargo fmt

# Check formatting without modifying files
fmt-check:
    cargo fmt --check

# Format, lint, and test — run before committing
check: fmt lint test

# Run qrgen, passing through any args, e.g. `just run "https://example.com" -e H`
run *ARGS:
    cargo run --quiet -- {{ARGS}}

# Generate a sample QR to demo.svg
demo:
    cargo run --quiet -- "https://example.com" > demo.svg
    @echo "wrote demo.svg"

# Install qrgen into ~/.cargo/bin
install:
    cargo install --path .

# Remove build artifacts (and demo.svg)
clean:
    cargo clean
    rm -f demo.svg
