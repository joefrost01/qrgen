use clap::{Parser, ValueEnum};
use qrcode::EcLevel;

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

#[derive(Parser, Debug)]
#[command(name = "qrgen", about = "Generate a QR code as SVG on stdout")]
pub struct Args {
    /// Text/data to encode
    pub text: String,

    /// Error correction level
    #[arg(short = 'e', long = "error-correction", value_enum, ignore_case = true, default_value_t = Ecc::M)]
    pub ecc: Ecc,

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
}
