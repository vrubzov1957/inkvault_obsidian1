use gpui::Rgba;

pub fn parse_hex_color(value: &str) -> Result<Rgba, String> {
    let hex = value
        .strip_prefix('#')
        .ok_or_else(|| "expected #RRGGBB or #RRGGBBAA".to_owned())?;
    if !matches!(hex.len(), 6 | 8) {
        return Err("expected #RRGGBB or #RRGGBBAA".to_owned());
    }
    let parse = |range: std::ops::Range<usize>| {
        u8::from_str_radix(&hex[range], 16).map_err(|_| "invalid hexadecimal color".to_owned())
    };
    let r = parse(0..2)?;
    let g = parse(2..4)?;
    let b = parse(4..6)?;
    let a = if hex.len() == 8 { parse(6..8)? } else { 255 };
    Ok(Rgba {
        r: f32::from(r) / 255.0,
        g: f32::from(g) / 255.0,
        b: f32::from(b) / 255.0,
        a: f32::from(a) / 255.0,
    })
}

#[cfg(test)]
mod tests {
    use super::parse_hex_color;

    #[test]
    fn parses_rgb_and_rgba_hex() {
        let rgb = parse_hex_color("#102030").expect("rgb");
        assert_eq!(rgb.a, 1.0);
        let rgba = parse_hex_color("#10203080").expect("rgba");
        assert!((rgba.a - 128.0 / 255.0).abs() < f32::EPSILON);
    }

    #[test]
    fn rejects_css_expressions_and_malformed_hex() {
        for value in ["red", "rgb(1,2,3)", "#123", "#xyzxyz", "102030"] {
            assert!(parse_hex_color(value).is_err(), "{value}");
        }
    }
}
