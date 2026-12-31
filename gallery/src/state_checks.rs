//! The state scene is centered on a fixed 680 × 368 canvas at scale 1.
//! Inspect only the relevant part of the control; labels elsewhere can mask a lost frame.
use super::RgbaImage;
use elegant_ui::theme::contrast_ratio;
use gpui_kit::{Hsla, rgb};

fn color(frame: &RgbaImage, x: u32, y: u32) -> Hsla {
    let [r, g, b, _] = frame.get_pixel(x, y).0;
    rgb(u32::from_be_bytes([0, r, g, b])).into()
}

pub(super) fn check(id: &str, case: &str, frame: &RgbaImage) -> Result<(), String> {
    let hc = matches!(case, "hc-light" | "hc-dark");
    let at = |x, y| color(frame, x, y);
    let bg = at(75, 170);
    match id {
        "side_nav" if matches!(case, "light" | "rtl") => {
            // The 156px rail is centred. Probe both edges away from text and
            // the antialiased caps. A one-pixel inward shift loses the edge.
            let left = (frame.width() - 156) / 2;
            let right = frame.width() - left - 1;
            let (start, end) = if case == "rtl" {
                (right, left)
            } else {
                (left, right)
            };
            for y in 160..168 {
                if contrast_ratio(at(start, y), bg) < 3. || contrast_ratio(at(end, y), bg) >= 3. {
                    return Err(format!("misplaced {case} navigation indicator at y={y}"));
                }
            }
        }
        "otp_input" if hc => {
            // Six empty cells have a left and right edge on the center scanline.
            let mut edge = false;
            let mut edges = 0;
            for x in 200..480 {
                let next = contrast_ratio(at(x, 171), bg) >= 3.;
                if next && !edge {
                    edges += 1;
                }
                edge = next;
            }
            if edges != 12 {
                return Err(format!("expected 12 visible cell edges, found {edges}"));
            }
        }
        "input_group" if hc => {
            if !(160..176).any(|y| (205..475).all(|x| contrast_ratio(at(x, y), bg) >= 3.)) {
                return Err("missing input group outline".into());
            }
        }
        "button_group" if hc => {
            // Above the glyphs, inside the first and second button faces.
            let selected = at(270, 173);
            if contrast_ratio(selected, at(335, 173)) < 3.0 {
                return Err("selected alignment matches its neighbour".into());
            }
            if !(260..310).any(|x| (178..191).any(|y| contrast_ratio(at(x, y), selected) >= 4.5)) {
                return Err("selected alignment label lacks contrast".into());
            }
        }
        "attachment" if matches!(case, "light" | "dark" | "hc-dark" | "hc-light") => {
            // Use the solid glyph interiors of the error message, excluding the retry link.
            let mut fills = std::collections::BTreeMap::new();
            for y in 187..206 {
                for x in 266..316 {
                    let [r, g, b, _] = frame.get_pixel(x, y).0;
                    if r.saturating_sub(g.max(b)) > 60 {
                        *fills.entry((r, g, b)).or_insert(0usize) += 1;
                    }
                }
            }
            let Some(((r, g, b), _)) = fills.into_iter().max_by_key(|(_, n)| *n) else {
                return Err("missing attachment error text".into());
            };
            let ratio = contrast_ratio(rgb(u32::from_be_bytes([0, r, g, b])).into(), at(388, 194));
            if ratio < 4.5 {
                return Err(format!("attachment error contrast {ratio:.2} below 4.5"));
            }
        }
        "button" if case == "focus" => {
            // Verify both horizontal strokes across the straight part of the ring.
            for y in [165, 166, 201, 202] {
                if !(315..365).all(|x| contrast_ratio(at(x, y), bg) >= 3.) {
                    return Err(format!("clipped focus ring at y={y}"));
                }
            }
            // Find the two outside strokes independently of the system font width.
            let left = (190..330).find(|&x| contrast_ratio(at(x, 184), bg) >= 3.);
            let right = (350..490)
                .rev()
                .find(|&x| contrast_ratio(at(x, 184), bg) >= 3.);
            let (Some(l), Some(r)) = (left, right) else {
                return Err("missing focus ring".into());
            };
            for x in [l + 1, r - 1] {
                if contrast_ratio(at(x, 184), at(340, 165)) > 1.5
                    || contrast_ratio(at(x, 184), bg) < 3.
                {
                    return Err("focus ring is incomplete".into());
                }
            }
            for x in [l, r] {
                for y in [165, 202] {
                    if contrast_ratio(at(x, y), bg) > 1.15 {
                        return Err(format!("square corner on focus ring at {x},{y}"));
                    }
                }
            }
        }
        _ => {}
    }
    Ok(())
}

#[test]
fn displacing_the_indicator_or_clipping_a_focus_stroke_fails_review() {
    let paper = image::Rgba([255; 4]);
    let ink = image::Rgba([0, 0, 0, 255]);
    let mut frame = RgbaImage::from_pixel(680, 368, paper);
    for y in 156..172 {
        frame.put_pixel(417, y, ink);
    }
    assert!(check("side_nav", "rtl", &frame).is_ok());
    assert!(check("side_nav", "light", &frame).is_err());
    for y in 156..172 {
        frame.put_pixel(417, y, paper);
        frame.put_pixel(416, y, ink);
    }
    assert!(check("side_nav", "rtl", &frame).is_err());
    for y in [165, 166, 201, 202] {
        for x in 300..380 {
            frame.put_pixel(x, y, ink);
        }
    }
    for x in [287, 288, 391, 392] {
        frame.put_pixel(x, 184, ink);
    }
    assert!(check("button", "focus", &frame).is_ok());
    frame.put_pixel(340, 202, paper);
    assert!(check("button", "focus", &frame).is_err());
}

#[test]
fn visible_caption_cannot_hide_missing_otp_cells() {
    let mut frame = RgbaImage::from_pixel(680, 368, image::Rgba([255; 4]));
    let ink = image::Rgba([0, 0, 0, 255]);
    frame.put_pixel(340, 200, ink);
    assert!(check("otp_input", "hc-light", &frame).is_err());
    for i in 0..6 {
        frame.put_pixel(215 + i * 40, 171, ink);
        frame.put_pixel(244 + i * 40, 171, ink);
    }
    assert!(check("otp_input", "hc-light", &frame).is_ok());
}
