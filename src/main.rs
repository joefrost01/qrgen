use clap::Parser;
use qrcode::QrCode;
use qrgen::cli::Args;
use qrgen::render::to_svg;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args = Args::parse();

    let code = match QrCode::with_error_correction_level(args.text.as_bytes(), args.ecc.to_level()) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("qrgen: cannot encode input: {e}");
            return ExitCode::FAILURE;
        }
    };

    let svg = to_svg(&code, args.scale, args.margin, &args.fg, &args.bg);
    print!("{svg}");
    ExitCode::SUCCESS
}
