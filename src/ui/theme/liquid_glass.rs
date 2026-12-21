//! Layered GPUI glass over an in-app backdrop. No window capture or per-row blur.

use gpui::prelude::*;
use gpui::{
    div, img, linear_color_stop, linear_gradient, Background, Div, Hsla, Image, ImageFormat,
    ObjectFit,
};
use std::sync::{Arc, LazyLock};

static WAVE_ART: LazyLock<Arc<Image>> = LazyLock::new(|| {
    Arc::new(Image::from_bytes(
        ImageFormat::Svg,
        include_bytes!("../../../assets/theme/glass-wave.svg").to_vec(),
    ))
});

/// One in-app scene serves all the panes, with a diffuse version for light mode.
pub(crate) fn wave_backdrop(pal: Palette) -> Div {
    div().absolute().top_0().left_0().size_full().child(
        img(WAVE_ART.clone())
            .size_full()
            .object_fit(ObjectFit::Cover)
            .opacity(if pal.is_dark { 1.0 } else { 0.29 }),
    )
}

#[cfg(any(target_os = "windows", test))]
pub(crate) fn caption(pal: Palette, enabled: bool) -> Hsla {
    if active(pal, enabled) {
        hex(if pal.is_dark { 0x243b56 } else { 0xe3effd })
    } else {
        pal.bg2
    }
}

pub(crate) fn shared_pane(pal: Palette) -> Hsla {
    if pal.is_dark {
        hexa(0x0c1831, 0.59)
    } else {
        hexa(0xf4f8ff, 0.54)
    }
}

pub(crate) fn frame_edge(pal: Palette) -> Hsla {
    if pal.is_dark {
        hexa(0xc0ddff, 0.41)
    } else {
        hexa(0xffffff, 0.91)
    }
}

use crate::ui::zoom::px;
use super::{hex, hexa, mix_rgb, Palette};

pub(crate) const LAYOUT_MARGIN: f32 = 16.0;
pub(crate) const RAIL_OUTER_WIDTH: f32 = 64.0;
pub(crate) const PANEL_RADIUS: f32 = 19.0;

/// Keep the frame boundary attached to the first visible sidebar pixel
/// while the existing dock transition slides the sidebar and rail together.
pub(crate) fn content_left(nav_width: f32, dock_progress: f32) -> f32 {
    (RAIL_OUTER_WIDTH - nav_width * (1.0 - dock_progress.clamp(0.0, 1.0))).max(0.0)
}

pub(crate) fn content_frame(pal: Palette, left: f32) -> Div {
    let (start, end) = if pal.is_dark {
        (hexa(0x5b80ab, 0.32), hexa(0x262c53, 0.30))
    } else {
        (hexa(0xffffff, 0.58), hexa(0xe8ebff, 0.40))
    };
    div()
        .absolute()
        .top_0()
        .bottom_0()
        .right_0()
        .left(px(left))
        .rounded(px(PANEL_RADIUS))
        .border_1()
        .border_color(frame_edge(pal))
        .bg(linear_gradient(
            148.0,
            linear_color_stop(start, 0.0),
            linear_color_stop(end, 1.0),
        ))
}

#[cfg(target_os = "windows")]
pub(crate) fn caption_material(pal: Palette, glass: bool) -> Background {
    if !glass {
        return pal.bg2.into();
    }
    let (start, end) = if pal.is_dark {
        (hexa(0x7c9abb, 0.55), hexa(0x407b9d, 0.53))
    } else {
        (hexa(0xffffff, 0.86), hexa(0xe6f0ff, 0.81))
    };
    linear_gradient(
        95.0,
        linear_color_stop(start, 0.0),
        linear_color_stop(end, 1.0),
    )
}

#[derive(Clone, Copy)]
pub(crate) enum Chrome {
    Toolbar,
    ChatHeader,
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
        Chrome::Toolbar | Chrome::ChatHeader | Chrome::Sidebar => pal.bg2,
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
        Chrome::Rail => rail_stops(pal),
        Chrome::ChatHeader => {
            if pal.is_dark {
                (hexa(0x1d2f4a, 0.88), Some(hexa(0x172637, 0.86)))
            } else {
                (hexa(0xfaffff, 0.92), Some(hexa(0xeaf2ff, 0.87)))
            }
        }
        Chrome::Toolbar => {
            let reflection = hex(if pal.is_dark { 0x1d2b41 } else { 0xe9f1fc });
            (reflection, Some(opaque(existing)))
        }
        Chrome::Sidebar => {
            if pal.is_dark {
                (hexa(0x16263f, 0.80), Some(hexa(0x121c32, 0.81)))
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

fn rail_stops(pal: Palette) -> (Hsla, Option<Hsla>) {
    // The accent picker can flip rail foreground to dark, independent of theme.
    if pal.rail_ink.l > 0.5 {
        (hexa(0x233452, 0.88), Some(hexa(0x221f3b, 0.84)))
    } else {
        (hexa(0xf7fcff, 0.88), Some(hexa(0xe5eaff, 0.86)))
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
                (Chrome::ChatHeader, pal.bg2),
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
                Chrome::ChatHeader,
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
    fn shared_pane_does_not_extend_under_the_separate_rail() {
        let width = 384.0;
        assert_eq!(content_left(width, 1.0), RAIL_OUTER_WIDTH);
        assert_eq!(content_left(width, 0.0), 0.0);
        assert_eq!(content_left(width, 0.5), 0.0);
        assert!((content_left(width, 0.95) - 44.8).abs() < 0.01);
    }

    #[test]
    fn native_caption_tints_only_while_glass_is_active() {
        let light = light_palette();
        let dark = dark_palette();
        let oled = oled_palette();
        assert_eq!(caption(light, false), light.bg2);
        assert_eq!(caption(oled, true), oled.bg2);
        assert_ne!(caption(light, true), light.bg2);
        assert_ne!(caption(dark, true), dark.bg2);
    }

    #[test]
    fn wave_backdrop_asset_rasterizes_at_preview_size() {
        let renderer = gpui::SvgRenderer::new(Arc::new(()));
        let svg = renderer
            .parse_svg(include_bytes!("../../../assets/theme/glass-wave.svg"))
            .unwrap();
        let size = gpui::size(gpui::DevicePixels(320), gpui::DevicePixels(200));
        let rendered = renderer
            .render_parsed(&svg, gpui::SvgSize::ExactSize(size))
            .unwrap();
        let pixels = rendered.as_bytes(0).unwrap();
        assert_eq!(pixels.len(), 320 * 200 * 4);
        assert!(pixels.chunks_exact(4).all(|rgba| rgba[3] == 255));
        assert!(pixels.chunks_exact(4).any(|pixel| pixel != &pixels[..4]));
    }

    #[test]
    fn rail_preserves_contrast_direction_for_both_accent_inks() {
        let mut pal = light_palette();
        for ink in [hex(0x000000), hex(0xffffff)] {
            pal.rail_ink = ink;
            let (start, end) = stops(pal, true, Chrome::Rail);
            let end = end.expect("material");
            for sample in [start, end] {
                assert!((sample.l - ink.l).abs() > 0.7);
                assert!(sample.a < 1.0);
            }
        }
    }
}
