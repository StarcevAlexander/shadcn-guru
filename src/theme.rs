use std::collections::BTreeMap;

/// The named CSS-variable colors every shadcn theme defines.
pub const THEME_COLORS: &[&str] = &[
    "background",
    "foreground",
    "card",
    "card-foreground",
    "popover",
    "popover-foreground",
    "primary",
    "primary-foreground",
    "secondary",
    "secondary-foreground",
    "muted",
    "muted-foreground",
    "accent",
    "accent-foreground",
    "destructive",
    "destructive-foreground",
    "border",
    "input",
    "ring",
];

/// A shadcn theme: CSS variables for the color slots plus the corner radius
/// variable, rendered in the standard `--name: value` form.
#[derive(Debug, Clone)]
pub struct Theme {
    colors: BTreeMap<String, String>,
    radius: String,
    dark: bool,
}

impl Theme {
    /// Builds a light theme from `background` and `primary` seeds; the
    /// remaining slots get sensible shadcn-style defaults.
    pub fn light(background: &str, primary: &str) -> Theme {
        let mut colors = BTreeMap::new();
        colors.insert("background".into(), background.into());
        colors.insert("foreground".into(), hsl_text(background, 0.0, 0.0, 0.145));
        colors.insert("card".into(), "0 0% 100%".into());
        colors.insert(
            "card-foreground".into(),
            hsl_text(background, 0.0, 0.0, 0.145),
        );
        colors.insert("popover".into(), "0 0% 100%".into());
        colors.insert(
            "popover-foreground".into(),
            hsl_text(background, 0.0, 0.0, 0.145),
        );
        colors.insert("primary".into(), primary.into());
        colors.insert("primary-foreground".into(), "0 0% 98%".into());
        colors.insert("secondary".into(), hsl_text(background, 0.0, 0.0, 0.96));
        colors.insert(
            "secondary-foreground".into(),
            hsl_text(background, 0.0, 0.0, 0.145),
        );
        colors.insert("muted".into(), hsl_text(background, 0.0, 0.0, 0.96));
        colors.insert(
            "muted-foreground".into(),
            hsl_text(background, 0.0, 0.0, 0.45),
        );
        colors.insert("accent".into(), hsl_text(background, 0.0, 0.0, 0.96));
        colors.insert(
            "accent-foreground".into(),
            hsl_text(background, 0.0, 0.0, 0.145),
        );
        colors.insert("destructive".into(), "0 84.2% 60.2%".into());
        colors.insert("destructive-foreground".into(), "0 0% 98%".into());
        colors.insert("border".into(), hsl_text(background, 0.0, 0.0, 0.9));
        colors.insert("input".into(), hsl_text(background, 0.0, 0.0, 0.9));
        colors.insert("ring".into(), primary.into());
        Theme {
            colors,
            radius: "0.5rem".into(),
            dark: false,
        }
    }

    /// Builds the dark counterpart of a light theme: surfaces invert, the
    /// primary and ring stay, foregrounds flip to near-white.
    pub fn dark_from(light: &Theme) -> Theme {
        let mut colors = light.colors.clone();
        colors.insert("background".into(), "224 71% 4%".into());
        colors.insert("foreground".into(), "213 31% 91%".into());
        colors.insert("card".into(), "224 71% 4%".into());
        colors.insert("card-foreground".into(), "213 31% 91%".into());
        colors.insert("popover".into(), "224 71% 4%".into());
        colors.insert("popover-foreground".into(), "215 20% 65%".into());
        colors.insert("secondary".into(), "222 47% 11%".into());
        colors.insert("secondary-foreground".into(), "210 40% 98%".into());
        colors.insert("muted".into(), "223 47% 11%".into());
        colors.insert("muted-foreground".into(), "215 20% 65%".into());
        colors.insert("accent".into(), "216 34% 17%".into());
        colors.insert("accent-foreground".into(), "210 40% 98%".into());
        colors.insert("border".into(), "216 34% 17%".into());
        colors.insert("input".into(), "216 34% 17%".into());
        Theme {
            colors,
            radius: light.radius.clone(),
            dark: true,
        }
    }

    /// Sets the corner-radius variable (shadcn `--radius`).
    pub fn with_radius(mut self, radius: &str) -> Self {
        self.radius = radius.to_string();
        self
    }

    /// Whether this theme is the dark variant.
    pub fn is_dark(&self) -> bool {
        self.dark
    }

    /// Renders all variables as `--name: value;` lines, dark themes scoped
    /// under `.dark`.
    pub fn to_css(&self) -> String {
        let mut out = String::new();
        if self.dark {
            out.push_str(".dark {\n");
        } else {
            out.push_str(":root {\n");
        }
        for (name, value) in &self.colors {
            out.push_str(&format!("  --{name}: {value};\n"));
        }
        out.push_str(&format!("  --radius: {};\n", self.radius));
        out.push('}');
        out
    }

    /// The value of one variable, without the `--` prefix.
    pub fn var(&self, name: &str) -> Option<&str> {
        self.colors.get(name).map(String::as_str)
    }
}

fn hsl_text(_seed: &str, h: f64, s: f64, l: f64) -> String {
    format!("{} {}% {}%", format_h(h), format_p(s), format_p(l))
}

fn format_h(h: f64) -> String {
    format!("{}", h.round() as i64)
}

fn format_p(v: f64) -> String {
    format!("{}", (v * 100.0).round() as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_theme_has_all_slots() {
        let theme = Theme::light("0 0% 100%", "222.2 47.4% 11.2%");
        for slot in THEME_COLORS {
            assert!(theme.var(slot).is_some(), "missing slot {slot}");
        }
        assert!(!theme.is_dark());
    }

    #[test]
    fn css_roots_scoped_correctly() {
        let light = Theme::light("0 0% 100%", "10 10% 20%");
        let css = light.to_css();
        assert!(css.starts_with(":root {"));
        assert!(css.contains("--background: 0 0% 100%;"));
        assert!(css.contains("--radius: 0.5rem;"));
        let dark = Theme::dark_from(&light).with_radius("1rem");
        let css = dark.to_css();
        assert!(css.starts_with(".dark {"));
        assert!(css.contains("--radius: 1rem;"));
    }

    #[test]
    fn dark_keeps_primary_and_ring() {
        let light = Theme::light("0 0% 100%", "10 10% 20%");
        let dark = Theme::dark_from(&light);
        assert_eq!(dark.var("primary"), light.var("primary"));
        assert_eq!(dark.var("ring"), light.var("ring"));
        assert_eq!(dark.var("background"), Some("224 71% 4%"));
        assert_ne!(dark.var("border"), light.var("border"));
    }

    #[test]
    fn theme_colors_constant_is_complete() {
        let theme = Theme::light("0 0% 100%", "0 0% 10%");
        assert_eq!(THEME_COLORS.len(), theme.colors.len());
    }
}
