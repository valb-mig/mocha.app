use crate::text::pattern;

pattern!(CALL, r"(?i)^(rgba?|hsla?|oklch)\(([^()]*)\)$");
pattern!(NUMBER, r"(-?[0-9.]+)(%|deg)?");

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paint {
    pub red: f32,
    pub green: f32,
    pub blue: f32,
    pub alpha: f32,
}

pub fn parse(value: &str) -> Option<Paint> {
    let value = value.trim();
    if let Some(digits) = value.strip_prefix('#') {
        return hex(digits);
    }
    let call = CALL.captures(value)?;
    let numbers: Vec<(f32, bool)> = NUMBER
        .captures_iter(&call[2])
        .filter_map(|found| {
            Some((
                found[1].parse().ok()?,
                found.get(2).is_some_and(|unit| unit.as_str() == "%"),
            ))
        })
        .collect();
    let [first, second, third, rest @ ..] = numbers.as_slice() else {
        return None;
    };
    let part = |(number, percent): (f32, bool), whole: f32| {
        if percent {
            number / 100.
        } else {
            number / whole
        }
    };
    let alpha = rest.first().map_or(1., |alpha| part(*alpha, 1.));
    let (red, green, blue) = match call[1].to_lowercase().as_str() {
        "hsl" | "hsla" => hsl(first.0, part(*second, 100.), part(*third, 100.)),
        "oklch" => oklch(
            part(*first, 1.),
            if second.1 { second.0 / 250. } else { second.0 },
            third.0,
        ),
        _ => (part(*first, 255.), part(*second, 255.), part(*third, 255.)),
    };
    let side = |side: f32| side.clamp(0., 1.);
    Some(Paint {
        red: side(red),
        green: side(green),
        blue: side(blue),
        alpha: side(alpha),
    })
}

fn hex(digits: &str) -> Option<Paint> {
    if !digits.is_ascii() {
        return None;
    }
    let wide: String = match digits.len() {
        3 | 4 => digits.chars().flat_map(|digit| [digit, digit]).collect(),
        6 | 8 => digits.to_owned(),
        _ => return None,
    };
    let side = |at: usize| {
        let pair = wide.get(at..at + 2).unwrap_or("ff");
        u8::from_str_radix(pair, 16)
            .ok()
            .map(|side| f32::from(side) / 255.)
    };
    Some(Paint {
        red: side(0)?,
        green: side(2)?,
        blue: side(4)?,
        alpha: side(6)?,
    })
}

fn hsl(hue: f32, saturation: f32, light: f32) -> (f32, f32, f32) {
    let spread = saturation * light.min(1. - light);
    let side = |shift: f32| {
        let turn = (shift + hue / 30.).rem_euclid(12.);
        light - spread * (turn - 3.).min(9. - turn).clamp(-1., 1.)
    };
    (side(0.), side(8.), side(4.))
}

fn oklch(light: f32, chroma: f32, hue: f32) -> (f32, f32, f32) {
    let (a, b) = (
        chroma * hue.to_radians().cos(),
        chroma * hue.to_radians().sin(),
    );
    let cube = |x: f32, y: f32| (light + x * a + y * b).powi(3);
    let long = cube(0.396_337_78, 0.215_803_76);
    let medium = cube(-0.105_561_346, -0.063_854_17);
    let short = cube(-0.089_484_18, -1.291_485_5);
    let curve = |side: f32| {
        if side <= 0.003_130_8 {
            side * 12.92
        } else {
            1.055 * side.powf(1. / 2.4) - 0.055
        }
    };
    (
        curve(4.076_741_7 * long - 3.307_711_6 * medium + 0.230_969_94 * short),
        curve(-1.268_438 * long + 2.609_757_4 * medium - 0.341_319_38 * short),
        curve(-0.004_196_086 * long - 0.703_418_6 * medium + 1.707_614_7 * short),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bytes(value: &str) -> [u8; 4] {
        let Paint {
            red,
            green,
            blue,
            alpha,
        } = parse(value).unwrap();
        [red, green, blue, alpha].map(|side| (side * 255.).round() as u8)
    }

    #[test]
    fn css_colors_are_read() {
        assert_eq!(bytes("#d08a4e"), [208, 138, 78, 255]);
        assert_eq!(bytes("#fff8"), [255, 255, 255, 136]);
        assert_eq!(bytes("rgb(255 252 245 / 0.2)"), [255, 252, 245, 51]);
        assert_eq!(bytes("rgba(0, 0, 0, 50%)"), [0, 0, 0, 128]);
        assert_eq!(bytes("hsl(120deg 100% 25%)"), [0, 128, 0, 255]);
        assert_eq!(bytes("oklch(0.628 0.2577 29.23)"), [255, 0, 0, 255]);
        assert_eq!(parse("var(--x)"), None);
        assert_eq!(parse("#é"), None);
    }
}
