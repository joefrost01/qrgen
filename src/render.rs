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
