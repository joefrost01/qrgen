use clap::Parser;
use qrcode::QrCode;
use qrgen::cli::Args;
use qrgen::render::{to_svg, Style};
use std::io::Write;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args = Args::parse();

    let code = match QrCode::with_error_correction_level(args.text.as_bytes(), args.ecc.to_level())
    {
        Ok(code) => code,
        Err(e) => {
            eprintln!("qrgen: cannot encode input: {e}");
            return ExitCode::FAILURE;
        }
    };

    let svg = to_svg(&code, args.scale, args.margin, &args.fg, &args.bg, Style::Square);
    if let Err(e) = std::io::stdout().write_all(svg.as_bytes()) {
        // A closed pipe (e.g. `qrgen ... | head`) is not an error worth reporting.
        if e.kind() != std::io::ErrorKind::BrokenPipe {
            eprintln!("qrgen: cannot write output: {e}");
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}
