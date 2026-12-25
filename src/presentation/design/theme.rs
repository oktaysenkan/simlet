use std::sync::LazyLock;

use csscolorparser::Color;
use gpui_kit::*;
use serde_json::Value;

pub struct Theme {
    pub canvas: Hsla,
    pub track: Hsla,
    pub ink: Hsla,
    pub ink_2: Hsla,
    pub ink_3: Hsla,
    pub line: Hsla,
    pub hover: Hsla,
    pub accent: Hsla,
    pub on_accent: Hsla,
    pub due: Hsla,
    pub glass_tint: Hsla,
    pub glass_edge: Hsla,
    shadow_glass: Hsla,
}

impl Theme {
    pub fn of(window: &Window) -> &'static Theme {
        static LIGHT: LazyLock<Theme> = LazyLock::new(|| Theme::parse(include_str!("../../../assets/deui/light.json")));
        static DARK: LazyLock<Theme> = LazyLock::new(|| Theme::parse(include_str!("../../../assets/deui/dark.json")));
        match window.appearance() {
            WindowAppearance::Dark | WindowAppearance::VibrantDark => &DARK,
            _ => &LIGHT,
        }
    }

    fn parse(json: &str) -> Theme {
        let tokens: Value = serde_json::from_str(json).expect("deui tokens are JSON");
        let color = |role: &str| {
            let value = tokens[format!("color-{role}")].as_str().unwrap_or_default();
            parse_color(value).unwrap_or_else(|| panic!("deui token color-{role} is {value:?}"))
        };
        Theme {
            canvas: color("canvas"),
            track: color("track"),
            ink: color("ink"),
            ink_2: color("ink-2"),
            ink_3: color("ink-3"),
            line: color("line"),
            hover: color("hover"),
            accent: color("accent"),
            on_accent: color("on-accent"),
            due: color("due"),
            glass_tint: color("glass-tint"),
            glass_edge: color("glass-edge"),
            shadow_glass: color("shadow-glass"),
        }
    }

    pub fn shadow_float(&self) -> Vec<BoxShadow> {
        vec![ring(self.line), shadow(self.shadow_glass, 8., 28.)]
    }
}

fn parse_color(value: &str) -> Option<Hsla> {
    let Color { r, g, b, a } = value.parse().ok()?;
    Some(Rgba { r, g, b, a }.into())
}

fn shadow(color: Hsla, y: f32, blur: f32) -> BoxShadow {
    BoxShadow { color, offset: point(px(0.), px(y)), blur_radius: px(blur), spread_radius: px(0.), inset: false }
}

fn ring(color: Hsla) -> BoxShadow {
    BoxShadow { spread_radius: px(1.), ..shadow(color, 0., 0.) }
}

#[cfg(test)]
mod tests {
    use super::{Theme, parse_color};

    #[test]
    fn every_used_token_parses() {
        Theme::parse(include_str!("../../../assets/deui/light.json"));
        Theme::parse(include_str!("../../../assets/deui/dark.json"));
    }

    #[test]
    fn oklch_grays_match_css() {
        let white = parse_color("oklch(100% 0 0 / 0.62)").unwrap();
        assert!((white.l - 1.).abs() < 0.001 && white.a == 0.62);
        // Chrome computes oklch(24% 0 0) as rgb(31 31 31).
        assert!((parse_color("oklch(24% 0 0 / 0.1)").unwrap().l * 255. - 31.).abs() < 1.);
    }
}
