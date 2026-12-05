//! Built-in stroke font.
//!
//! Each character is defined as polylines and arcs in a unit square and drawn with round-capped
//! `tiny-skia` strokes. Coordinates run from `(0, 0)` at the top left to `(1, 1)` at the bottom
//! right, with y increasing downward. Angles are in degrees: 0° points right and 90° points down
//! (clockwise). To add a character, add one line to [`glyph`] (and to [`glyph_aspect`] if its width
//! differs from the standard width). Available characters are the digits 0–9 and the uppercase
//! letters F, I, O, T, C, A, E, N, M, R, U, G, K, D, S, B, X, H, P, J and Q needed for title
//! logos and card faces. Add letters needed by game logos here; this crate, rather than each game,
//! owns the glyph shapes.

use tiny_skia::{Color, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform};

/// One stroke that forms part of a glyph.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GlyphStroke {
    /// A polyline that connects the points in order.
    Polyline(&'static [(f32, f32)]),
    /// An arc with the given `center` and `radius`, running clockwise by `sweep` degrees from `start`.
    Arc {
        /// Centre in unit-square coordinates.
        center: (f32, f32),
        /// Radius relative to a height of 1.
        radius: f32,
        /// Starting angle in degrees: 0° points right and 90° points down.
        start: f32,
        /// Sweep angle in degrees; positive values run clockwise.
        sweep: f32,
    },
}

use GlyphStroke::{Arc, Polyline};

/// Glyph width relative to a height of 1.
pub const GLYPH_ASPECT: f32 = 0.56;
/// Glyph advance relative to a height of 1.
pub const GLYPH_ADVANCE: f32 = 0.8;
/// Gap between glyphs relative to a height of 1: the advance minus the glyph width.
pub const GLYPH_GAP: f32 = GLYPH_ADVANCE - GLYPH_ASPECT;
/// Width of uppercase `O` relative to a height of 1, making it nearly circular and distinct from the narrow oval `0`.
pub const ROUND_O_ASPECT: f32 = 0.96;

const ZERO: &[GlyphStroke] = &[Arc {
    center: (0.5, 0.5),
    radius: 0.5,
    start: 0.0,
    sweep: 360.0,
}];
const ONE: &[GlyphStroke] = &[Polyline(&[(0.2, 0.22), (0.58, 0.0), (0.58, 1.0)]), Polyline(&[(0.2, 1.0), (0.95, 1.0)])];
const TWO: &[GlyphStroke] = &[
    Arc {
        center: (0.5, 0.28),
        radius: 0.28,
        start: 180.0,
        sweep: 210.0,
    },
    Polyline(&[(0.742, 0.42), (0.0, 1.0), (1.0, 1.0)]),
];
const THREE: &[GlyphStroke] = &[
    Arc {
        center: (0.5, 0.25),
        radius: 0.25,
        start: 200.0,
        sweep: 250.0,
    },
    Arc {
        center: (0.5, 0.73),
        radius: 0.27,
        start: 270.0,
        sweep: 250.0,
    },
];
const FOUR: &[GlyphStroke] = &[Polyline(&[(0.72, 1.0), (0.72, 0.0), (0.0, 0.7), (1.0, 0.7)])];
const FIVE: &[GlyphStroke] = &[
    Polyline(&[(0.92, 0.0), (0.18, 0.0), (0.12, 0.47)]),
    Arc {
        center: (0.48, 0.67),
        radius: 0.33,
        start: 215.0,
        sweep: 280.0,
    },
];
const SIX: &[GlyphStroke] = &[
    Arc {
        center: (0.5, 0.68),
        radius: 0.32,
        start: 0.0,
        sweep: 360.0,
    },
    Polyline(&[(0.8, 0.02), (0.22, 0.5)]),
];
const SEVEN: &[GlyphStroke] = &[Polyline(&[(0.0, 0.0), (1.0, 0.0), (0.35, 1.0)])];
const EIGHT: &[GlyphStroke] = &[
    Arc {
        center: (0.5, 0.24),
        radius: 0.24,
        start: 0.0,
        sweep: 360.0,
    },
    Arc {
        center: (0.5, 0.72),
        radius: 0.28,
        start: 0.0,
        sweep: 360.0,
    },
];
const NINE: &[GlyphStroke] = &[
    Arc {
        center: (0.5, 0.32),
        radius: 0.32,
        start: 0.0,
        sweep: 360.0,
    },
    Polyline(&[(0.78, 0.5), (0.2, 0.98)]),
];

const LETTER_F: &[GlyphStroke] = &[Polyline(&[(0.95, 0.0), (0.0, 0.0), (0.0, 1.0)]), Polyline(&[(0.0, 0.48), (0.75, 0.48)])];
const LETTER_I: &[GlyphStroke] = &[
    Polyline(&[(0.5, 0.0), (0.5, 1.0)]),
    Polyline(&[(0.15, 0.0), (0.85, 0.0)]),
    Polyline(&[(0.15, 1.0), (0.85, 1.0)]),
];
/// `O` is drawn rounder than `0` from the same circle because its box width ([`ROUND_O_ASPECT`]) nearly equals its height.
const LETTER_O: &[GlyphStroke] = &[Arc {
    center: (0.5, 0.5),
    radius: 0.5,
    start: 0.0,
    sweep: 360.0,
}];
const LETTER_T: &[GlyphStroke] = &[Polyline(&[(0.0, 0.0), (1.0, 0.0)]), Polyline(&[(0.5, 0.0), (0.5, 1.0)])];
const LETTER_C: &[GlyphStroke] = &[Arc {
    center: (0.5, 0.5),
    radius: 0.5,
    start: 45.0,
    sweep: 270.0,
}];
const LETTER_A: &[GlyphStroke] = &[Polyline(&[(0.0, 1.0), (0.5, 0.0), (1.0, 1.0)]), Polyline(&[(0.2, 0.62), (0.8, 0.62)])];
const LETTER_E: &[GlyphStroke] = &[
    Polyline(&[(0.95, 0.0), (0.0, 0.0), (0.0, 1.0), (0.95, 1.0)]),
    Polyline(&[(0.0, 0.5), (0.8, 0.5)]),
];
const LETTER_N: &[GlyphStroke] = &[Polyline(&[(0.0, 1.0), (0.0, 0.0), (1.0, 1.0), (1.0, 0.0)])];
/// `M` stops its central valley slightly above the lower half (0.62), distinguishing it from `N`.
const LETTER_M: &[GlyphStroke] = &[Polyline(&[(0.0, 1.0), (0.0, 0.0), (0.5, 0.62), (1.0, 0.0), (1.0, 1.0)])];
/// `R` has a stem, an upper bowl (arc), and a leg extending down and right from the base of the bowl.
const LETTER_R: &[GlyphStroke] = &[
    Polyline(&[(0.0, 1.0), (0.0, 0.0), (0.7, 0.0)]),
    Arc {
        center: (0.7, 0.25),
        radius: 0.25,
        start: 270.0,
        sweep: 180.0,
    },
    Polyline(&[(0.7, 0.5), (0.0, 0.5)]),
    Polyline(&[(0.5, 0.5), (1.0, 1.0)]),
];
/// `U` joins its left and right stems with a lower arc; its open top distinguishes it from `O`.
const LETTER_U: &[GlyphStroke] = &[
    Polyline(&[(0.0, 0.0), (0.0, 0.5)]),
    Arc {
        center: (0.5, 0.5),
        radius: 0.5,
        start: 180.0,
        sweep: -180.0,
    },
    Polyline(&[(1.0, 0.5), (1.0, 0.0)]),
];

/// `G` has an arc running counter-clockwise from the upper right (315°) to the centre right (0°), plus a bar extending inward from there.
/// Only the upper right is open, and the bar distinguishes it from `C` and `O`.
const LETTER_G: &[GlyphStroke] = &[
    Arc {
        center: (0.5, 0.5),
        radius: 0.5,
        start: 315.0,
        sweep: -315.0,
    },
    Polyline(&[(1.0, 0.5), (0.55, 0.5)]),
];
/// `K` has a stem and the two lines of a `<` that meet it slightly above centre; the diagonals touching the stem distinguish it from `N`.
const LETTER_K: &[GlyphStroke] = &[
    Polyline(&[(0.0, 0.0), (0.0, 1.0)]),
    Polyline(&[(0.95, 0.0), (0.0, 0.6)]),
    Polyline(&[(0.32, 0.4), (1.0, 1.0)]),
];

/// `D` has a stem and a right-hand arc joined by short bars at the top and bottom; the stem distinguishes it from `O` and `0`.
const LETTER_D: &[GlyphStroke] = &[
    Polyline(&[(0.5, 1.0), (0.0, 1.0), (0.0, 0.0), (0.5, 0.0)]),
    Arc {
        center: (0.5, 0.5),
        radius: 0.5,
        start: 270.0,
        sweep: 180.0,
    },
];
/// `S` has two arcs: the upper runs counter-clockwise from the upper right to the centre, and the lower runs clockwise from the centre to the lower left.
/// Its cornerless curves distinguish it from `5`, and their opposing directions distinguish it from `G` and `C`.
const LETTER_S: &[GlyphStroke] = &[
    Arc {
        center: (0.5, 0.25),
        radius: 0.25,
        start: 330.0,
        sweep: -240.0,
    },
    Arc {
        center: (0.5, 0.75),
        radius: 0.25,
        start: 270.0,
        sweep: 240.0,
    },
];
/// `B` has a stem and two bowls, with the lower bowl slightly larger and farther forward. The lower bowl instead of a leg distinguishes it from `R`,
/// the stem distinguishes it from `8`, and the rounded right side distinguishes it from `E`.
const LETTER_B: &[GlyphStroke] = &[
    Polyline(&[(0.65, 1.0), (0.0, 1.0), (0.0, 0.0), (0.55, 0.0)]),
    Arc {
        center: (0.55, 0.25),
        radius: 0.25,
        start: 270.0,
        sweep: 180.0,
    },
    Polyline(&[(0.65, 0.5), (0.0, 0.5)]),
    Arc {
        center: (0.65, 0.75),
        radius: 0.25,
        start: 270.0,
        sweep: 180.0,
    },
];
/// `X` consists of two diagonals; the absence of a stem distinguishes it from `K`.
const LETTER_X: &[GlyphStroke] = &[Polyline(&[(0.0, 0.0), (1.0, 1.0)]), Polyline(&[(1.0, 0.0), (0.0, 1.0)])];

/// `H` joins its left and right stems with a central bar; the absence of diagonals distinguishes it from `N`, `M` and `K`.
const LETTER_H: &[GlyphStroke] = &[
    Polyline(&[(0.0, 0.0), (0.0, 1.0)]),
    Polyline(&[(1.0, 0.0), (1.0, 1.0)]),
    Polyline(&[(0.0, 0.5), (1.0, 0.5)]),
];
/// `P` has a stem and an upper bowl (arc). The absence of a leg distinguishes it from `R`, its rounded right side from `F`, and its open lower half from `D`.
const LETTER_P: &[GlyphStroke] = &[
    Polyline(&[(0.0, 1.0), (0.0, 0.0), (0.7, 0.0)]),
    Arc {
        center: (0.7, 0.27),
        radius: 0.27,
        start: 270.0,
        sweep: 180.0,
    },
    Polyline(&[(0.7, 0.54), (0.0, 0.54)]),
];
/// `J` has a top bar, a right stem, and a lower hook (arc) curving left. The absence of a left stem distinguishes it from `U`, and the hook from `I`.
const LETTER_J: &[GlyphStroke] = &[
    Polyline(&[(0.25, 0.0), (1.0, 0.0)]),
    Polyline(&[(0.75, 0.0), (0.75, 0.72)]),
    Arc {
        center: (0.47, 0.72),
        radius: 0.28,
        start: 0.0,
        sweep: 160.0,
    },
];
/// `Q` adds a short tail extending down and right to the same circle as `O`. The tail distinguishes it from `O` and `0`, and the closed circle from `G` and `C`.
const LETTER_Q: &[GlyphStroke] = &[
    Arc {
        center: (0.5, 0.5),
        radius: 0.5,
        start: 0.0,
        sweep: 360.0,
    },
    Polyline(&[(0.6, 0.68), (1.0, 1.0)]),
];

/// Returns a glyph, or `None` for an unavailable character.
pub fn glyph(character: char) -> Option<&'static [GlyphStroke]> {
    Some(match character {
        '0' => ZERO,
        '1' => ONE,
        '2' => TWO,
        '3' => THREE,
        '4' => FOUR,
        '5' => FIVE,
        '6' => SIX,
        '7' => SEVEN,
        '8' => EIGHT,
        '9' => NINE,
        'F' => LETTER_F,
        'I' => LETTER_I,
        'O' => LETTER_O,
        'T' => LETTER_T,
        'C' => LETTER_C,
        'A' => LETTER_A,
        'E' => LETTER_E,
        'N' => LETTER_N,
        'M' => LETTER_M,
        'R' => LETTER_R,
        'U' => LETTER_U,
        'G' => LETTER_G,
        'K' => LETTER_K,
        'D' => LETTER_D,
        'S' => LETTER_S,
        'B' => LETTER_B,
        'X' => LETTER_X,
        'H' => LETTER_H,
        'P' => LETTER_P,
        'J' => LETTER_J,
        'Q' => LETTER_Q,
        _ => return None,
    })
}

/// Glyph width relative to a height of 1. Only `O` and `Q` are wider; all other characters, including unavailable ones, use [`GLYPH_ASPECT`].
pub fn glyph_aspect(character: char) -> f32 {
    match character {
        'O' | 'Q' => ROUND_O_ASPECT,
        _ => GLYPH_ASPECT,
    }
}

/// Size and colour used to draw text.
#[derive(Clone, Copy, Debug)]
pub struct TextStyle {
    /// Glyph height in pixels.
    pub height: f32,
    /// Stroke width in pixels.
    pub width: f32,
    /// Stroke colour as RGB.
    pub color: (u8, u8, u8),
    /// Stroke opacity.
    pub alpha: u8,
}

/// Width of a string in pixels. Unavailable characters still occupy one glyph width, with [`GLYPH_GAP`] between glyphs.
pub fn text_width(text: &str, height: f32) -> f32 {
    let count = text.chars().count();
    if count == 0 {
        return 0.0;
    }
    height * (text.chars().map(glyph_aspect).sum::<f32>() + GLYPH_GAP * (count - 1) as f32)
}

/// Draws a string from the top-left point `(x, y)`, skipping unavailable characters.
pub fn draw_text(pixmap: &mut Pixmap, text: &str, x: f32, y: f32, style: TextStyle) {
    let mut left = x;
    for character in text.chars() {
        let width = style.height * glyph_aspect(character);
        if let Some(strokes) = glyph(character) {
            draw_glyph(pixmap, strokes, left, y, width, style.height, style);
        }
        left += width + style.height * GLYPH_GAP;
    }
}

/// Draws a string centred on `(cx, cy)`.
pub fn draw_text_centered(pixmap: &mut Pixmap, text: &str, cx: f32, cy: f32, style: TextStyle) {
    let width = text_width(text, style.height);
    draw_text(pixmap, text, cx - width / 2.0, cy - style.height / 2.0, style);
}

/// Draws one glyph in a box with top-left point `(x, y)` and the given `width` and `height`.
pub fn draw_glyph(pixmap: &mut Pixmap, strokes: &[GlyphStroke], x: f32, y: f32, width: f32, height: f32, style: TextStyle) {
    let map = |(u, v): (f32, f32)| (x + u * width, y + v * height);
    let mut builder = PathBuilder::new();
    for stroke in strokes {
        match *stroke {
            Polyline(points) => {
                let mut iter = points.iter().copied().map(map);
                if let Some((px, py)) = iter.next() {
                    builder.move_to(px, py);
                    for (px, py) in iter {
                        builder.line_to(px, py);
                    }
                }
            }
            Arc {
                center,
                radius,
                start,
                sweep,
            } => {
                let segments = ((sweep.abs() / 360.0) * 48.0).ceil().max(2.0) as usize;
                for index in 0..=segments {
                    let angle = (start + sweep * index as f32 / segments as f32).to_radians();
                    let point = map((center.0 + radius * angle.cos(), center.1 + radius * angle.sin()));
                    if index == 0 {
                        builder.move_to(point.0, point.1);
                    } else {
                        builder.line_to(point.0, point.1);
                    }
                }
                if sweep.abs() >= 360.0 {
                    builder.close();
                }
            }
        }
    }
    let Some(path) = builder.finish() else {
        return;
    };
    let mut paint = Paint::default();
    paint.set_color(Color::from_rgba8(style.color.0, style.color.1, style.color.2, style.alpha));
    paint.anti_alias = true;
    let stroke = Stroke {
        width: style.width,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };
    pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Uppercase letters needed for title logos and card faces.
    const LETTERS: [char; 21] = [
        'F', 'I', 'O', 'T', 'C', 'A', 'E', 'N', 'M', 'R', 'U', 'G', 'K', 'D', 'S', 'B', 'X', 'H', 'P', 'J', 'Q',
    ];

    fn draw_alone(character: char) -> Pixmap {
        let mut pixmap = Pixmap::new(48, 40).unwrap();
        draw_text_centered(
            &mut pixmap,
            &character.to_string(),
            24.0,
            20.0,
            TextStyle {
                height: 30.0,
                width: 4.0,
                color: (10, 200, 30),
                alpha: 255,
            },
        );
        pixmap
    }

    #[test]
    fn logo_letters_draw_pixels_and_o_differs_from_zero() {
        for letter in LETTERS {
            let inked = draw_alone(letter).pixels().iter().filter(|pixel| pixel.alpha() > 0).count();
            assert!(inked > 20, "letter {letter} drew {inked} pixels");
        }
        assert_ne!(draw_alone('O').data(), draw_alone('0').data(), "O and 0 look the same");
        assert!(glyph_aspect('O') > glyph_aspect('0') + 0.3, "O is not rounder than 0");
        assert!(glyph('W').is_none());
        assert!(glyph('Z').is_none());
    }

    #[test]
    fn n_and_m_draw_pixels_and_differ() {
        for letter in ['N', 'M'] {
            assert!(glyph(letter).is_some(), "missing glyph {letter}");
            let inked = draw_alone(letter).pixels().iter().filter(|pixel| pixel.alpha() > 0).count();
            assert!(inked > 20, "letter {letter} drew {inked} pixels");
        }
        assert_ne!(draw_alone('N').data(), draw_alone('M').data(), "N and M look the same");
        assert_eq!(glyph_aspect('N'), GLYPH_ASPECT);
        assert_eq!(glyph_aspect('M'), GLYPH_ASPECT);
    }

    /// Counts pixels drawn by only one of two glyph images, as indicated by a large opacity difference.
    fn differing_pixels(a: char, b: char) -> usize {
        let (a, b) = (draw_alone(a), draw_alone(b));
        a.pixels()
            .iter()
            .zip(b.pixels())
            .filter(|(x, y)| (i16::from(x.alpha()) - i16::from(y.alpha())).abs() > 128)
            .count()
    }

    #[test]
    fn r_and_u_draw_pixels_and_differ_from_similar_letters() {
        for letter in ['R', 'U'] {
            assert!(glyph(letter).is_some(), "missing glyph {letter}");
            let inked = draw_alone(letter).pixels().iter().filter(|pixel| pixel.alpha() > 0).count();
            assert!(inked > 20, "letter {letter} drew {inked} pixels");
            assert_eq!(glyph_aspect(letter), GLYPH_ASPECT);
        }
        // R differs enough from the stemmed and barred F and E, and U from the rounded O and C, to avoid confusion.
        for (letter, similar) in [('R', 'F'), ('R', 'E'), ('R', 'N'), ('U', 'O'), ('U', 'C'), ('U', 'N')] {
            let differing = differing_pixels(letter, similar);
            assert!(differing > 40, "{letter} and {similar} differ in only {differing} pixels");
        }
    }

    #[test]
    fn g_and_k_draw_pixels_and_differ_from_similar_letters() {
        for letter in ['G', 'K'] {
            assert!(glyph(letter).is_some(), "missing glyph {letter}");
            let inked = draw_alone(letter).pixels().iter().filter(|pixel| pixel.alpha() > 0).count();
            assert!(inked > 20, "letter {letter} drew {inked} pixels");
            assert_eq!(glyph_aspect(letter), GLYPH_ASPECT);
        }
        // G differs enough from the rounded C and O, and K from the diagonal N, M and R and the stemmed F and E, to avoid confusion.
        for (letter, similar) in [
            ('G', 'C'),
            ('G', 'O'),
            ('G', 'U'),
            ('K', 'N'),
            ('K', 'M'),
            ('K', 'R'),
            ('K', 'F'),
            ('K', 'E'),
        ] {
            let differing = differing_pixels(letter, similar);
            assert!(differing > 40, "{letter} and {similar} differ in only {differing} pixels");
        }
    }

    #[test]
    fn d_s_b_and_x_draw_pixels_and_differ_from_similar_letters() {
        for letter in ['D', 'S', 'B', 'X'] {
            assert!(glyph(letter).is_some(), "missing glyph {letter}");
            let inked = draw_alone(letter).pixels().iter().filter(|pixel| pixel.alpha() > 0).count();
            assert!(inked > 20, "letter {letter} drew {inked} pixels");
            assert_eq!(glyph_aspect(letter), GLYPH_ASPECT);
        }
        // D differs enough from the rounded O and 0, S from 5, G and C, B from 8, R and E, and X from the diagonal K and N, to avoid confusion.
        for (letter, similar) in [
            ('D', 'O'),
            ('D', '0'),
            ('D', 'C'),
            ('S', '5'),
            ('S', 'G'),
            ('S', 'C'),
            ('S', '8'),
            ('B', '8'),
            ('B', 'R'),
            ('B', 'E'),
            ('B', 'D'),
            ('X', 'K'),
            ('X', 'N'),
            ('X', 'A'),
        ] {
            let differing = differing_pixels(letter, similar);
            assert!(differing > 40, "{letter} and {similar} differ in only {differing} pixels");
        }
    }

    #[test]
    fn h_p_j_and_q_draw_pixels_and_differ_from_similar_letters() {
        for letter in ['H', 'P', 'J', 'Q'] {
            assert!(glyph(letter).is_some(), "missing glyph {letter}");
            let inked = draw_alone(letter).pixels().iter().filter(|pixel| pixel.alpha() > 0).count();
            assert!(inked > 20, "letter {letter} drew {inked} pixels");
        }
        assert_eq!(glyph_aspect('H'), GLYPH_ASPECT);
        assert_eq!(glyph_aspect('P'), GLYPH_ASPECT);
        assert_eq!(glyph_aspect('J'), GLYPH_ASPECT);
        assert_eq!(glyph_aspect('Q'), ROUND_O_ASPECT);
        // H differs enough from N, M and K, P from R, F and D, J from U and I, and Q from O, 0 and G, to avoid confusion.
        for (letter, similar) in [
            ('H', 'N'),
            ('H', 'M'),
            ('H', 'K'),
            ('P', 'R'),
            ('P', 'F'),
            ('P', 'D'),
            ('J', 'U'),
            ('J', 'I'),
            ('Q', 'O'),
            ('Q', '0'),
            ('Q', 'G'),
        ] {
            let differing = differing_pixels(letter, similar);
            assert!(differing > 40, "{letter} and {similar} differ in only {differing} pixels");
        }
    }

    #[test]
    fn text_width_matches_the_drawn_advance() {
        assert_eq!(text_width("", 10.0), 0.0);
        assert!((text_width("12", 10.0) - 10.0 * (GLYPH_ADVANCE + GLYPH_ASPECT)).abs() < 1e-4);
        assert!((text_width("OO", 10.0) - 10.0 * (2.0 * ROUND_O_ASPECT + GLYPH_GAP)).abs() < 1e-4);
    }

    #[test]
    fn every_glyph_lies_inside_the_unit_square() {
        for digit in ('0'..='9').chain(LETTERS) {
            let strokes = glyph(digit).unwrap_or_else(|| panic!("missing glyph {digit}"));
            assert!(!strokes.is_empty());
            for stroke in strokes {
                match *stroke {
                    Polyline(points) => {
                        assert!(points.len() >= 2, "{digit}");
                        for &(u, v) in points {
                            assert!((0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v), "{digit}: {u},{v}");
                        }
                    }
                    Arc { center, radius, .. } => {
                        assert!(center.0 - radius >= -1e-6 && center.0 + radius <= 1.0 + 1e-6, "{digit}");
                        assert!(center.1 - radius >= -1e-6 && center.1 + radius <= 1.0 + 1e-6, "{digit}");
                    }
                }
            }
        }
        assert!(glyph('?').is_none());
    }

    #[test]
    fn digits_draw_inked_pixels_in_the_requested_colour() {
        for digit in '0'..='9' {
            let mut pixmap = Pixmap::new(40, 40).unwrap();
            draw_text_centered(
                &mut pixmap,
                &digit.to_string(),
                20.0,
                20.0,
                TextStyle {
                    height: 30.0,
                    width: 4.0,
                    color: (10, 200, 30),
                    alpha: 255,
                },
            );
            let inked = pixmap
                .pixels()
                .iter()
                .filter(|pixel| pixel.alpha() == 255 && pixel.green() == 200 && pixel.red() == 10)
                .count();
            assert!(inked > 20, "digit {digit} drew {inked} solid pixels");
        }
    }
}
