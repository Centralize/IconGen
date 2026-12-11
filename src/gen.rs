//! Random icon generation and the colour sets for each theme.

use crate::model::*;
use crate::motifs;
use fastrand::Rng;

fn hex(s: &str) -> Rgb {
    let s = s.trim_start_matches('#');
    let v = u32::from_str_radix(s, 16).unwrap_or(0);
    [(v >> 16) as u8, (v >> 8) as u8, v as u8]
}

fn pal(v: [&str; 6]) -> Palette {
    Palette {
        bg1: hex(v[0]),
        bg2: hex(v[1]),
        primary: hex(v[2]),
        secondary: hex(v[3]),
        detail: hex(v[4]),
        highlight: hex(v[5]),
    }
}

pub fn palettes(theme: Theme) -> Vec<Palette> {
    let table: &[[&str; 6]] = match theme {
        Theme::Animals => &[
            ["#2EC4B6", "#1B998B", "#FF9F1C", "#FFE0B5", "#2B2D42", "#FFFFFF"],
            ["#A8DADC", "#457B9D", "#F4A261", "#FCE3C7", "#264653", "#FFFFFF"],
            ["#FFD6E0", "#FFAFCC", "#8D6E63", "#D7B8A8", "#3E2723", "#FFFFFF"],
            ["#B9FBC0", "#57CC99", "#6D597A", "#E5D4ED", "#22223B", "#FFFFFF"],
            ["#FFF3B0", "#E09F3E", "#335C67", "#9EC5CF", "#1D2D44", "#FFFFFF"],
            ["#355070", "#6D597A", "#F7B267", "#FDE2C3", "#2A1E2C", "#FFFFFF"],
            ["#E9F5DB", "#B5C99A", "#A0522D", "#E8C39E", "#3B2414", "#FFFFFF"],
        ],
        Theme::Devices => &[
            ["#4361EE", "#3A0CA3", "#F8F9FA", "#4CC9F0", "#14213D", "#E0F7FF"],
            ["#0F172A", "#1E293B", "#38BDF8", "#A5F3FC", "#0B1120", "#E2E8F0"],
            ["#E2E8F0", "#CBD5E1", "#334155", "#F97316", "#0F172A", "#F8FAFC"],
            ["#06D6A0", "#118AB2", "#073B4C", "#FFD166", "#021C26", "#E6FFFA"],
            ["#F72585", "#7209B7", "#FFFFFF", "#4CC9F0", "#240046", "#FFE5F1"],
            ["#FFB703", "#FB8500", "#023047", "#8ECAE6", "#011627", "#FFFFFF"],
            ["#2B2D42", "#8D99AE", "#EDF2F4", "#EF233C", "#111219", "#D6F0FF"],
        ],
        Theme::Transportation => &[
            ["#8ECAE6", "#219EBC", "#E63946", "#FFB703", "#1D3557", "#F1FAEE"],
            ["#F1FAEE", "#A8DADC", "#1D3557", "#E63946", "#0B1A2E", "#FFFFFF"],
            ["#FFBE0B", "#FB5607", "#3A86FF", "#FFFFFF", "#14213D", "#E0F0FF"],
            ["#3A86FF", "#8338EC", "#FFBE0B", "#FF006E", "#1B1B3A", "#FFFFFF"],
            ["#264653", "#2A9D8F", "#E9C46A", "#F4A261", "#132A30", "#FFFFFF"],
            ["#E5E5E5", "#BFC0C0", "#D62828", "#003049", "#1A1A1A", "#FFFFFF"],
            ["#90E0EF", "#00B4D8", "#FFFFFF", "#FF6B6B", "#03045E", "#CAF0F8"],
        ],
        Theme::Abstract => &[
            ["#FF5F6D", "#FFC371", "#FFFFFF", "#2D1E2F", "#2D1E2F", "#FFF5E6"],
            ["#7F00FF", "#E100FF", "#00F5D4", "#FEE440", "#10002B", "#FFFFFF"],
            ["#00C9FF", "#92FE9D", "#1A1A40", "#FF4D6D", "#0D0D26", "#FFFFFF"],
            ["#FC466B", "#3F5EFB", "#FFFFFF", "#FFD166", "#14082E", "#FFE8F0"],
            ["#11998E", "#38EF7D", "#003F3A", "#FFFFFF", "#001F1D", "#E8FFF5"],
            ["#232526", "#414345", "#F72585", "#4CC9F0", "#0A0A0A", "#FFFFFF"],
            ["#FDC830", "#F37335", "#3D0C45", "#FFFFFF", "#1E0623", "#FFF7E0"],
        ],
        Theme::Art => &[
            ["#FFF1E6", "#FDE2E4", "#6D6875", "#E5989B", "#2E2A32", "#FFFFFF"],
            ["#CDB4DB", "#FFC8DD", "#5E548E", "#FFAFCC", "#231942", "#FFFFFF"],
            ["#BDE0FE", "#A2D2FF", "#E76F51", "#2A9D8F", "#1D3557", "#FFFFFF"],
            ["#FEFAE0", "#E9EDC9", "#BC6C25", "#606C38", "#283618", "#FFFFFF"],
            ["#22223B", "#4A4E69", "#F2E9E4", "#C9ADA7", "#0E0E1A", "#FFFFFF"],
            ["#FFCDB2", "#E5989B", "#355070", "#FFFFFF", "#1B2838", "#FFF5EE"],
            ["#D8F3DC", "#95D5B2", "#9D4EDD", "#FF9E00", "#240046", "#FFFFFF"],
        ],
        Theme::EightBit => &[
            ["#2B2D6E", "#1A1B4B", "#E43B44", "#F77622", "#181425", "#FFFFFF"],
            ["#5FCDE4", "#3978A8", "#FEE761", "#F77622", "#262B44", "#FFFFFF"],
            ["#3E8948", "#265C42", "#C0CBDC", "#8B9BB4", "#181425", "#FFFFFF"],
            ["#181425", "#262B44", "#63C74D", "#3E8948", "#0B0A12", "#FFFFFF"],
            ["#FEAE34", "#F77622", "#733E39", "#B86F50", "#181425", "#FFFFFF"],
            ["#B55088", "#68386C", "#2CE8F5", "#0099DB", "#181425", "#FFFFFF"],
            ["#FFFFFF", "#C0CBDC", "#124E89", "#0099DB", "#181425", "#FFFFFF"],
        ],
        Theme::Material => &[
            ["#42A5F5", "#1565C0", "#FFFFFF", "#90CAF9", "#0D47A1", "#FFFFFF"],
            ["#FFFFFF", "#E8EAED", "#1A73E8", "#AECBFA", "#174EA6", "#FFFFFF"],
            ["#7E57C2", "#4527A0", "#FFFFFF", "#D1C4E9", "#311B92", "#FFFFFF"],
            ["#26A69A", "#00695C", "#FFFFFF", "#B2DFDB", "#004D40", "#FFFFFF"],
            ["#FFA726", "#EF6C00", "#FFFFFF", "#FFE0B2", "#E65100", "#FFFFFF"],
            ["#263238", "#102027", "#80CBC4", "#FFCC80", "#000A12", "#FFFFFF"],
            ["#EC407A", "#AD1457", "#FFFFFF", "#F8BBD0", "#880E4F", "#FFFFFF"],
            ["#66BB6A", "#2E7D32", "#FFFFFF", "#C8E6C9", "#1B5E20", "#FFFFFF"],
        ],
    };
    table.iter().map(|v| pal(*v)).collect()
}

fn lum(c: Rgb) -> f32 {
    let f = |v: u8| {
        let v = v as f32 / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2])
}

/// WCAG-style contrast ratio between two colours.
pub fn contrast(a: Rgb, b: Rgb) -> f32 {
    let (la, lb) = (lum(a), lum(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

fn mix(a: Rgb, b: Rgb) -> Rgb {
    [
        ((a[0] as u16 + b[0] as u16) / 2) as u8,
        ((a[1] as u16 + b[1] as u16) / 2) as u8,
        ((a[2] as u16 + b[2] as u16) / 2) as u8,
    ]
}

fn pick<T: Copy>(rng: &mut Rng, items: &[(T, u32)]) -> T {
    let total: u32 = items.iter().map(|i| i.1).sum();
    let mut r = rng.u32(0..total.max(1));
    for &(v, w) in items {
        if r < w {
            return v;
        }
        r -= w;
    }
    items[0].0
}

/// Make sure the symbol stands out from its background.
pub fn fix_contrast(spec: &mut IconSpec) {
    if spec.bg_shape == BgShape::None {
        return;
    }
    let bg = mix(spec.bg1, spec.bg2);
    if contrast(spec.primary, bg) >= 1.9 {
        return;
    }
    let candidates = [spec.highlight, spec.detail, spec.secondary, [255, 255, 255], [20, 20, 28]];
    let best = candidates
        .iter()
        .copied()
        .max_by(|a, b| contrast(*a, bg).partial_cmp(&contrast(*b, bg)).unwrap())
        .unwrap();
    spec.primary = best;
}

pub fn random_icon(rng: &mut Rng, theme: Theme, motif: usize) -> IconSpec {
    let pals = palettes(theme);
    let p = pals[rng.usize(..pals.len())];
    let mut s = IconSpec { theme, motif, ..Default::default() };
    p.apply(&mut s);
    if rng.f32() < 0.35 {
        std::mem::swap(&mut s.bg1, &mut s.bg2);
    }

    s.bg_shape = if theme == Theme::EightBit {
        pick(rng, &[(BgShape::Square, 2), (BgShape::Rounded, 3), (BgShape::Circle, 2), (BgShape::Squircle, 2), (BgShape::Hexagon, 1)])
    } else {
        pick(
            rng,
            &[
                (BgShape::Squircle, 4),
                (BgShape::Rounded, 4),
                (BgShape::Circle, 4),
                (BgShape::Square, 1),
                (BgShape::Hexagon, 2),
                (BgShape::Shield, 1),
                (BgShape::Badge, 2),
                (BgShape::Diamond, 1),
                (BgShape::None, 1),
            ],
        )
    };
    s.fill = pick(rng, &[(FillKind::Linear, 5), (FillKind::Radial, 3), (FillKind::Solid, 2)]);
    s.bg_angle = [90.0, 135.0, 45.0, 180.0, 90.0][rng.usize(..5)];
    s.corner = 0.16 + rng.f32() * 0.14;
    s.bg_size = 0.9 + rng.f32() * 0.06;
    s.scale = match s.bg_shape {
        BgShape::None => 0.9,
        BgShape::Circle => 0.6,
        BgShape::Hexagon => 0.58,
        BgShape::Badge => 0.56,
        BgShape::Shield => 0.54,
        BgShape::Diamond => 0.5,
        _ => 0.62 + rng.f32() * 0.08,
    };
    if s.bg_shape == BgShape::Shield {
        s.offset = [0.0, -0.02];
    }

    s.style = if rng.f32() < 0.28 { SymbolStyle::Glyph } else { SymbolStyle::Color };
    if s.style == SymbolStyle::Glyph {
        s.primary = if rng.f32() < 0.7 { p.highlight } else { p.primary };
    }
    fix_contrast(&mut s);

    s.shadow = if rng.f32() < 0.6 { 0.25 + rng.f32() * 0.3 } else { 0.0 };
    s.shadow_dist = 0.015 + rng.f32() * 0.025;
    s.shadow_soft = 0.35 + rng.f32() * 0.4;
    s.long_shadow = if s.bg_shape != BgShape::None && rng.f32() < 0.22 { 0.4 + rng.f32() * 0.4 } else { 0.0 };
    if s.long_shadow > 0.0 {
        s.shadow = 0.0;
    }
    if rng.f32() < 0.18 {
        s.outline = 0.012 + rng.f32() * 0.014;
        s.outline_color = if rng.bool() { [255, 255, 255] } else { p.detail };
    }
    s.gloss = s.bg_shape != BgShape::None && rng.f32() < 0.15;
    if s.bg_shape != BgShape::None && rng.f32() < 0.15 {
        s.border = 0.018 + rng.f32() * 0.018;
        s.border_color = if rng.bool() { p.highlight } else { p.secondary };
    }

    match theme {
        Theme::Animals => s.flip = rng.f32() < 0.3,
        Theme::EightBit => {
            s.scale = (s.scale + 0.06).min(0.74);
            s.shadow = 0.0;
            s.outline = 0.0;
            s.gloss = false;
            s.pixelate = if rng.f32() < 0.4 { [24, 32][rng.usize(..2)] } else { 0 };
        }
        Theme::Abstract => {
            if rng.f32() < 0.3 {
                s.rotation = [15.0, 30.0, 45.0, -20.0][rng.usize(..4)];
            }
        }
        Theme::Transportation => {
            if motif == 4 && rng.f32() < 0.4 {
                s.rotation = 45.0;
            }
        }
        Theme::Material => {
            s.mstyle = pick(
                rng,
                &[(MStyle::Filled, 4), (MStyle::Outlined, 3), (MStyle::Rounded, 3), (MStyle::Sharp, 1), (MStyle::TwoTone, 3)],
            );
            if s.mstyle == MStyle::TwoTone {
                s.style = SymbolStyle::Color;
                s.primary = p.primary;
                fix_contrast(&mut s);
            }
        }
        _ => {}
    }
    s
}

/// Drawings to pick from at random, shuffled. Material Icons draw from the most used ones.
fn deck(rng: &mut Rng, t: Theme) -> Vec<usize> {
    let mut v: Vec<usize> = match t {
        Theme::Material => crate::material::popular(320),
        _ => (0..motifs::count(t)).collect(),
    };
    rng.shuffle(&mut v);
    v
}

/// A random drawing number for a theme.
pub fn random_motif(rng: &mut Rng, t: Theme) -> usize {
    deck(rng, t).pop().unwrap_or(0)
}

/// A batch of varied icons. `None` mixes every theme.
pub fn batch(rng: &mut Rng, theme: Option<Theme>, n: usize) -> Vec<IconSpec> {
    let mut themes: Vec<Theme> = match theme {
        Some(t) => vec![t; n],
        None => (0..n).map(|i| Theme::ALL[i % Theme::ALL.len()]).collect(),
    };
    if theme.is_none() {
        rng.shuffle(&mut themes);
    }
    let mut decks: Vec<Vec<usize>> = Theme::ALL.iter().map(|t| deck(rng, *t)).collect();
    themes
        .into_iter()
        .map(|t| {
            let ti = Theme::ALL.iter().position(|x| *x == t).unwrap_or(0);
            if decks[ti].is_empty() {
                decks[ti] = deck(rng, t);
            }
            let m = decks[ti].pop().unwrap_or(0);
            random_icon(rng, t, m)
        })
        .collect()
}

/// New colours for an icon, keeping its shapes.
pub fn shuffle_colors(rng: &mut Rng, spec: &mut IconSpec) {
    let pals = palettes(spec.theme);
    let p = pals[rng.usize(..pals.len())];
    p.apply(spec);
    if spec.style == SymbolStyle::Glyph {
        spec.primary = p.highlight;
    }
    fix_contrast(spec);
}

/// Sixteen general-purpose painting colours.
pub const SWATCHES: [Rgb; 16] = [
    [24, 20, 37],
    [90, 105, 136],
    [192, 203, 220],
    [255, 255, 255],
    [228, 59, 68],
    [247, 118, 34],
    [254, 231, 97],
    [99, 199, 77],
    [38, 92, 66],
    [0, 153, 219],
    [18, 78, 137],
    [104, 56, 108],
    [181, 80, 136],
    [246, 117, 122],
    [184, 111, 80],
    [115, 62, 57],
];
