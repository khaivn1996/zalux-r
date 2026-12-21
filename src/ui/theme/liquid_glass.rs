//! Layered GPUI glass over an in-app backdrop. No window capture or per-row blur.

use gpui::{linear_color_stop, linear_gradient, Background, Hsla};

use super::{hex, hexa, mix_rgb, Palette};

#[derive(Clone, Copy)]
pub(crate) enum Chrome {
    Toolbar,
    Rail,
    Sidebar,
    Backdrop,
    Bubble { mine: bool },
    Composer { wallpaper: bool },
}

pub(crate) fn active(pal: Palette, enabled: bool) -> bool {
    enabled && !pal.is_oled
}

pub(crate) fn rim(pal: Palette) -> Hsla {
    if pal.is_dark {
        hexa(0xb6d7ff, 0.42)
    } else {
        hexa(0xffffff, 0.94)
    }
}

pub(crate) fn wallpaper_scrim(pal: Palette) -> Hsla {
    if pal.is_dark {
        hexa(0x121d35, 0.50)
    } else {
        hexa(0xeaf3ff, 0.51)
    }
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
        Chrome::Toolbar | Chrome::Sidebar => pal.bg2,
        Chrome::Backdrop => pal.bg,
        Chrome::Bubble { mine: true } => pal.mine,
        Chrome::Bubble { mine: false } if pal.is_dark => pal.surface2,
        Chrome::Bubble { mine: false } => pal.surface,
        Chrome::Rail => pal.rail,
        Chrome::Composer { wallpaper: true } => opaque(pal.composer_bg),
        Chrome::Composer { wallpaper: false } => pal.composer_bg,
    };

    if !active(pal, enabled) {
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
        Chrome::Sidebar => {
            if pal.is_dark {
                (hexa(0x263753, 0.94), Some(hexa(0x161d32, 0.94)))
            } else {
                (hexa(0xfaffff, 0.87), Some(hexa(0xe2e9ff, 0.88)))
            }
        }
        Chrome::Backdrop => {
            if pal.is_dark {
                (hex(0x294669), Some(hex(0x27203f)))
            } else {
                (hex(0xc6e4fa), Some(hex(0xe4d8f5)))
            }
        }
        Chrome::Bubble { mine } => {
            // Keep the configured send tint; the opposing surface is neutral.
            let tint = if mine && pal.is_dark {
                hex(mix_rgb(0x16263f, pal.accent_rgb, 0.12))
            } else {
                existing
            };
            let finish = Hsla { a: 0.93, ..tint };
            let reflection = if mine {
                Hsla {
                    l: (tint.l + if pal.is_dark { 0.02 } else { 0.06 }).min(1.0),
                    a: 0.94,
                    ..tint
                }
            } else if pal.is_dark {
                hexa(0x364863, 0.94)
            } else {
                hexa(0xffffff, 0.94)
            };
            (reflection, Some(finish))
        }
        Chrome::Composer { .. } => {
            // Slight translucency is visible; the strong scrim keeps scrolling
            // text behind the composer from competing with the draft.
            if pal.is_dark {
                (hexa(0x273c5a, 0.94), Some(hexa(0x171d35, 0.91)))
            } else {
                (hexa(0xf9fdff, 0.94), Some(hexa(0xe3eafd, 0.91)))
            }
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
                (Chrome::Sidebar, pal.bg2),
                (Chrome::Backdrop, pal.bg),
                (Chrome::Bubble { mine: true }, pal.mine),
                (
                    Chrome::Bubble { mine: false },
                    if pal.is_dark {
                        pal.surface2
                    } else {
                        pal.surface
                    },
                ),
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
    fn backdrop_is_opaque_and_chat_surfaces_are_translucent() {
        for pal in [dark_palette(), light_palette()] {
            let (start, end) = stops(pal, true, Chrome::Backdrop);
            let end = end.expect("material");
            assert_ne!(start, end);
            assert_eq!(start.a, 1.0);
            assert_eq!(end.a, 1.0);
            for chrome in [
                Chrome::Sidebar,
                Chrome::Composer { wallpaper: true },
                Chrome::Composer { wallpaper: false },
                Chrome::Bubble { mine: false },
                Chrome::Bubble { mine: true },
            ] {
                let (start, end) = stops(pal, true, chrome);
                let end = end.expect("material");
                assert_ne!(start, end);
                assert!((0.8..1.0).contains(&start.a));
                assert!((0.8..1.0).contains(&end.a));
            }
        }
    }

    #[test]
    fn glass_keeps_readable_text_at_gradient_endpoints() {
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

        let mut palettes = vec![light_palette(), dark_palette()];
        for accent in [
            0x000000, 0xffffff, 0xff0000, 0x00ff00, 0x0000ff, 0x00ffff, 0xff00ff, 0xffff00,
        ] {
            let mut dark = dark_palette();
            dark.accent_rgb = accent;
            let mut light = light_palette();
            light.mine = hex(mix_rgb(0xffffff, accent, 0.13));
            palettes.extend([dark, light]);
        }
        for pal in palettes {
            for chrome in [
                Chrome::Toolbar,
                Chrome::Sidebar,
                Chrome::Bubble { mine: false },
                Chrome::Bubble { mine: true },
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
