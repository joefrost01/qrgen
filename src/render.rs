use qrcode::{Color, QrCode};

/// Render a QR code as an SVG string.
/// `scale` is the pixel size of each module; `margin` is the quiet-zone width
/// in modules; `fg`/`bg` are CSS color strings (e.g. "#000000").
pub fn to_svg(code: &QrCode, scale: u32, margin: u32, fg: &str, bg: &str) -> String {
    let width = code.width() as u32;
    let dim = (width + 2 * margin) * scale;
    let colors = code.to_colors();

    let mut svg = String::new();
    svg.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    svg.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{dim}\" height=\"{dim}\" \
         viewBox=\"0 0 {dim} {dim}\" shape-rendering=\"crispEdges\">\n"
    ));
    svg.push_str(&format!("<rect width=\"{dim}\" height=\"{dim}\" fill=\"{bg}\"/>\n"));

    for y in 0..width {
        for x in 0..width {
            let idx = (y * width + x) as usize;
            if colors[idx] == Color::Dark {
                let px = (margin + x) * scale;
                let py = (margin + y) * scale;
                svg.push_str(&format!(
                    "<rect x=\"{px}\" y=\"{py}\" width=\"{scale}\" height=\"{scale}\" fill=\"{fg}\"/>\n"
                ));
            }
        }
    }

    svg.push_str("</svg>\n");
    svg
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
        let svg = to_svg(&code, scale, margin, "#000000", "#ffffff");

        let dim = (width + 2 * margin) * scale;
        assert!(svg.contains(&format!("width=\"{dim}\"")), "svg: {svg}");
        assert!(svg.contains(&format!("height=\"{dim}\"")));
    }

    #[test]
    fn includes_colors_and_modules() {
        let code = QrCode::new(b"hello").unwrap();
        let svg = to_svg(&code, 8, 4, "#123456", "#abcdef");

        assert!(svg.starts_with("<?xml"));
        assert!(svg.contains("<svg"));
        assert!(svg.contains("</svg>"));
        assert!(svg.contains("#abcdef")); // background
        assert!(svg.contains("#123456")); // at least one foreground module
        assert!(svg.matches("<rect").count() > 1); // more than just the background rect
    }
}
