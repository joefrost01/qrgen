use clap::{Parser, ValueEnum};
use qrcode::EcLevel;
use crate::render::Style;

#[derive(Copy, Clone, Debug, PartialEq, Eq, ValueEnum)]
pub enum Ecc {
    L,
    M,
    Q,
    H,
}

impl Ecc {
    pub fn to_level(self) -> EcLevel {
        match self {
            Ecc::L => EcLevel::L,
            Ecc::M => EcLevel::M,
            Ecc::Q => EcLevel::Q,
            Ecc::H => EcLevel::H,
        }
    }
}

/// Validate and normalize a `#RRGGBB` hex color.
pub fn parse_hex(s: &str) -> Result<String, String> {
    let body = s.strip_prefix('#').unwrap_or(s);
    if body.len() == 6 && body.chars().all(|c| c.is_ascii_hexdigit()) {
        Ok(format!("#{body}"))
    } else {
        Err(format!("invalid hex color '{s}' (expected #RRGGBB)"))
    }
}

/// Resolve the effective error-correction level. An explicit `-e` always wins;
/// otherwise styled output bumps to `H` for resilience and square stays `M`.
pub fn resolve_ecc(ecc: Option<Ecc>, style: Style) -> EcLevel {
    match ecc {
        Some(e) => e.to_level(),
        None if style == Style::Square => EcLevel::M,
        None => EcLevel::H,
    }
}

#[derive(Parser, Debug)]
#[command(name = "qrgen", about = "Generate a QR code as SVG on stdout")]
pub struct Args {
    /// Text/data to encode
    pub text: String,

    /// Error correction level [default: M, or H when --style is not square]
    #[arg(short = 'e', long = "error-correction", value_enum, ignore_case = true)]
    pub ecc: Option<Ecc>,

    /// Module shape
    #[arg(long, value_enum, ignore_case = true, default_value_t = Style::Square)]
    pub style: Style,

    /// Pixel size of each QR module
    #[arg(short = 's', long, default_value_t = 8)]
    pub scale: u32,

    /// Quiet-zone border width, in modules
    #[arg(short = 'm', long, default_value_t = 4)]
    pub margin: u32,

    /// Foreground (dark module) color
    #[arg(long, default_value = "#000000", value_parser = parse_hex)]
    pub fg: String,

    /// Background color
    #[arg(long, default_value = "#ffffff", value_parser = parse_hex)]
    pub bg: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ecc_maps_to_levels() {
        assert_eq!(Ecc::L.to_level(), EcLevel::L);
        assert_eq!(Ecc::H.to_level(), EcLevel::H);
    }

    #[test]
    fn hex_accepts_valid() {
        assert_eq!(parse_hex("#1a2b3c").unwrap(), "#1a2b3c");
        assert_eq!(parse_hex("1a2b3c").unwrap(), "#1a2b3c"); // adds missing leading '#'
    }

    #[test]
    fn hex_rejects_invalid() {
        assert!(parse_hex("#xyz").is_err());
        assert!(parse_hex("#1234").is_err());
        assert!(parse_hex("oops").is_err());
    }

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
}
