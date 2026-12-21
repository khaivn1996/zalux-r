//! Static GPUI material for controls, inspired by Apple HIG Regular Liquid Glass.
//! Keep content and interaction layers intact. No backdrop capture, shaders, or timers.

use gpui::{linear_color_stop, linear_gradient, Background, Hsla};

use super::{hex, Palette};

#[derive(Clone, Copy)]
pub(crate) enum Chrome {
    Toolbar,
    Rail,
    Composer { wallpaper: bool },
}

pub(crate) fn background(pal: Palette, enabled: bool, chrome: Chrome) -> Background {
    let (base, finish) = stops(pal, enabled, chrome);
    match finish {
        Some(end) => linear_gradient(
            155.0,
            linear_color_stop(base, 0.0),
            linear_color_stop(end, 1.0),
        ),
        None => base.into(),
    }
}

fn stops(pal: Palette, enabled: bool, chrome: Chrome) -> (Hsla, Option<Hsla>) {
    let existing = match chrome {
        Chrome::Toolbar => pal.bg2,
        Chrome::Rail => pal.rail,
        Chrome::Composer { wallpaper: true } => opaque(pal.composer_bg),
        Chrome::Composer { wallpaper: false } => pal.composer_bg,
    };

    if !enabled || pal.is_oled {
        return (existing, None);
    }

    match chrome {
        Chrome::Rail => {
            // Preserve icon contrast with all accent choices. Tint away from the ink.
            let away_from_ink = if pal.rail_ink.l > 0.5 { -0.07 } else { 0.07 };
            let finish = Hsla {
                l: (existing.l + away_from_ink).clamp(0.0, 1.0),
                ..existing
            };
            (existing, Some(finish))
        }
        Chrome::Toolbar => {
            let reflection = hex(if pal.is_dark { 0x1d2b41 } else { 0xe9f1fc });
            (reflection, Some(opaque(existing)))
        }
        Chrome::Composer { wallpaper } => {
            let mut reflection = hex(if pal.is_dark { 0x24334a } else { 0xf8fcff });
            let mut finish = hex(if pal.is_dark { 0x111a2a } else { 0xe4eefb });
            // A strong scrim prevents scrolling text from showing through the editor.
            // Over custom wallpaper keep both endpoints opaque regardless of photo brightness.
            if !wallpaper {
                reflection.a = 0.98;
                finish.a = 0.95;
            }
            (reflection, Some(finish))
        }
    }
}

fn opaque(color: Hsla) -> Hsla {
    Hsla { a: 1.0, ..color }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::theme::{dark_palette, light_palette, oled_palette};

    #[test]
    fn off_and_oled_keep_the_original_chrome() {
        for (pal, enabled) in [
            (light_palette(), false),
            (dark_palette(), false),
            (oled_palette(), true),
        ] {
            for (chrome, expected) in [
                (Chrome::Toolbar, pal.bg2),
                (Chrome::Rail, pal.rail),
                (Chrome::Composer { wallpaper: false }, pal.composer_bg),
                (
                    Chrome::Composer { wallpaper: true },
                    opaque(pal.composer_bg),
                ),
            ] {
                assert_eq!(stops(pal, enabled, chrome), (expected, None));
            }
        }
    }

    #[test]
    fn material_has_a_visible_gradient_and_wallpaper_keeps_opaque_scrim() {
        for pal in [dark_palette(), light_palette()] {
            for chrome in [
                Chrome::Toolbar,
                Chrome::Rail,
                Chrome::Composer { wallpaper: true },
            ] {
                let (start, end) = stops(pal, true, chrome);
                let end = end.expect("material");
                assert_ne!(start, end);
                assert_eq!(start.a, 1.0);
                assert_eq!(end.a, 1.0);
            }
            let (start, end) = stops(pal, true, Chrome::Composer { wallpaper: false });
            assert!((0.95..1.0).contains(&start.a));
            assert!((0.95..1.0).contains(&end.expect("material").a));
        }
    }

    #[test]
    fn toolbar_and_composer_keep_readable_text_at_gradient_endpoints() {
        use gpui::Rgba;

        fn luminance(rgb: Rgba) -> f32 {
            let linear = |v: f32| {
                if v <= 0.04045 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * linear(rgb.r) + 0.7152 * linear(rgb.g) + 0.0722 * linear(rgb.b)
        }

        for pal in [light_palette(), dark_palette()] {
            for chrome in [
                Chrome::Toolbar,
                Chrome::Composer { wallpaper: false },
                Chrome::Composer { wallpaper: true },
            ] {
                let (from, to) = stops(pal, true, chrome);
                for end in [from, to.unwrap()] {
                    for behind in [hex(0x000000), hex(0xffffff)] {
                        let bg = Rgba::from(behind).blend(end.into());
                        for text in [pal.text, pal.text2] {
                            let a = luminance(bg.blend(text.into()));
                            let b = luminance(bg);
                            let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
                            assert!(ratio >= 4.5, "contrast {ratio}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn rail_changes_lightness_away_from_existing_ink() {
        let mut pal = light_palette();
        for ink in [hex(0x000000), hex(0xffffff)] {
            pal.rail_ink = ink;
            let (start, end) = stops(pal, true, Chrome::Rail);
            let end = end.expect("material");
            assert!((end.l - ink.l).abs() >= (start.l - ink.l).abs());
        }
    }
}
