//! Turns an `IconSpec` into pixels.

use crate::model::*;
use crate::motifs::{self, Inks, Pen};
use tiny_skia::{
    Color, FillRule, GradientStop, LinearGradient, Mask, Paint, Path, PathBuilder, Pixmap,
    PixmapPaint, Point, RadialGradient, Rect, Shader, SpreadMode, Stroke, Transform,
};

pub fn color(c: Rgb) -> Color {
    Color::from_rgba8(c[0], c[1], c[2], 255)
}

fn inks(spec: &IconSpec) -> Inks {
    Inks {
        primary: color(spec.primary),
        secondary: color(spec.secondary),
        detail: color(spec.detail),
        highlight: color(spec.highlight),
    }
}

/// Render at an exact size. Small sizes are drawn bigger and scaled down for clean edges.
pub fn render(spec: &IconSpec, size: u32) -> Pixmap {
    let size = size.max(1);
    if size < 128 {
        let f = (128 + size - 1) / size;
        let big = render_raw(spec, size * f);
        downsample(&big, f)
    } else {
        render_raw(spec, size)
    }
}

/// Just the symbol of one motif (for the picker), with the spec's colours.
pub fn render_motif(spec: &IconSpec, theme: Theme, motif: usize, size: u32) -> Pixmap {
    let s = IconSpec {
        theme,
        motif,
        scale: 0.88,
        rotation: 0.0,
        offset: [0.0, 0.0],
        flip: false,
        ..spec.clone()
    };
    let big = render_symbol(&s, size * 2);
    downsample(&big, 2)
}

fn render_symbol(spec: &IconSpec, s: u32) -> Pixmap {
    let mut pm = Pixmap::new(s, s).expect("pixmap");
    let sf = s as f32;
    let side = sf * spec.scale;
    let cx = sf * 0.5 + spec.offset[0] * sf;
    let cy = sf * 0.5 + spec.offset[1] * sf;
    let k = side / 100.0;
    let flip = if spec.flip { -1.0 } else { 1.0 };
    let ts = Transform::from_translate(cx, cy)
        .pre_concat(Transform::from_rotate(spec.rotation))
        .pre_concat(Transform::from_scale(k * flip, k))
        .pre_concat(Transform::from_translate(-50.0, -50.0));
    {
        let mut pen = Pen::new(&mut pm, ts, inks(spec), spec.style == SymbolStyle::Glyph);
        motifs::draw(spec.theme, spec.motif, spec.mstyle, &mut pen);
    }
    pm
}

fn polygon(pts: &[(f32, f32)]) -> Option<Path> {
    let mut b = PathBuilder::new();
    for (i, &(x, y)) in pts.iter().enumerate() {
        if i == 0 {
            b.move_to(x, y);
        } else {
            b.line_to(x, y);
        }
    }
    b.close();
    b.finish()
}

fn regular(cx: f32, cy: f32, r: f32, n: usize, start_deg: f32) -> Vec<(f32, f32)> {
    (0..n)
        .map(|i| {
            let a = (start_deg + 360.0 * i as f32 / n as f32).to_radians();
            (cx + r * a.cos(), cy + r * a.sin())
        })
        .collect()
}

pub fn bg_path(spec: &IconSpec, sf: f32) -> Option<Path> {
    let bs = sf * spec.bg_size;
    let x0 = (sf - bs) / 2.0;
    let c = sf / 2.0;
    let r = bs / 2.0;
    match spec.bg_shape {
        BgShape::None => None,
        BgShape::Square => Rect::from_xywh(x0, x0, bs, bs).map(PathBuilder::from_rect),
        BgShape::Rounded => {
            let mut b = PathBuilder::new();
            motifs::rrect_into(&mut b, x0, x0, bs, bs, bs * spec.corner);
            b.finish()
        }
        BgShape::Squircle => {
            let n = 4.5f32;
            let pts: Vec<(f32, f32)> = (0..160)
                .map(|i| {
                    let t = std::f32::consts::TAU * i as f32 / 160.0;
                    let (ct, st) = (t.cos(), t.sin());
                    let x = ct.signum() * ct.abs().powf(2.0 / n);
                    let y = st.signum() * st.abs().powf(2.0 / n);
                    (c + r * x, c + r * y)
                })
                .collect();
            polygon(&pts)
        }
        BgShape::Circle => PathBuilder::from_circle(c, c, r),
        BgShape::Hexagon => polygon(&regular(c, c, r, 6, -90.0)),
        BgShape::Diamond => {
            let mut b = PathBuilder::new();
            let rr = r * 0.16;
            // Rounded rhombus: a rounded square turned 45 degrees.
            let side = r * std::f32::consts::SQRT_2;
            motifs::rrect_into(&mut b, c - side / 2.0, c - side / 2.0, side, side, rr);
            b.finish().and_then(|p| p.transform(Transform::from_rotate_at(45.0, c, c)))
        }
        BgShape::Badge => {
            let pts: Vec<(f32, f32)> = (0..48)
                .map(|i| {
                    let a = (-90.0 + 7.5 * i as f32).to_radians();
                    let rr = if i % 2 == 0 { r } else { r * 0.9 };
                    (c + rr * a.cos(), c + rr * a.sin())
                })
                .collect();
            polygon(&pts)
        }
        BgShape::Shield => {
            let m = |u: f32, v: f32| (x0 + u * bs, x0 + v * bs);
            let mut b = PathBuilder::new();
            let (x, y) = m(0.5, 0.0);
            b.move_to(x, y);
            let (a, bb) = m(0.66, 0.09);
            let (c1, d1) = m(0.82, 0.12);
            let (e, f) = m(0.94, 0.12);
            b.cubic_to(a, bb, c1, d1, e, f);
            let (x, y) = m(0.94, 0.45);
            b.line_to(x, y);
            let (a, bb) = m(0.94, 0.75);
            let (c1, d1) = m(0.74, 0.9);
            let (e, f) = m(0.5, 1.0);
            b.cubic_to(a, bb, c1, d1, e, f);
            let (a, bb) = m(0.26, 0.9);
            let (c1, d1) = m(0.06, 0.75);
            let (e, f) = m(0.06, 0.45);
            b.cubic_to(a, bb, c1, d1, e, f);
            let (x, y) = m(0.06, 0.12);
            b.line_to(x, y);
            let (a, bb) = m(0.18, 0.12);
            let (c1, d1) = m(0.34, 0.09);
            let (e, f) = m(0.5, 0.0);
            b.cubic_to(a, bb, c1, d1, e, f);
            b.close();
            b.finish()
        }
    }
}

fn bg_shader(spec: &IconSpec, sf: f32) -> Shader<'static> {
    let c1 = color(spec.bg1);
    let c2 = color(spec.bg2);
    let bs = sf * spec.bg_size;
    let c = sf / 2.0;
    let stops = || vec![GradientStop::new(0.0, c1), GradientStop::new(1.0, c2)];
    match spec.fill {
        FillKind::Solid => Shader::SolidColor(c1),
        FillKind::Linear => {
            let a = spec.bg_angle.to_radians();
            let (dx, dy) = (a.cos() * bs / 2.0, a.sin() * bs / 2.0);
            LinearGradient::new(
                Point::from_xy(c - dx, c - dy),
                Point::from_xy(c + dx, c + dy),
                stops(),
                SpreadMode::Pad,
                Transform::identity(),
            )
            .unwrap_or(Shader::SolidColor(c1))
        }
        FillKind::Radial => {
            let p = Point::from_xy(c - bs * 0.12, c - bs * 0.18);
            RadialGradient::new(p, p, bs * 0.82, stops(), SpreadMode::Pad, Transform::identity())
                .unwrap_or(Shader::SolidColor(c1))
        }
    }
}

fn render_raw(spec: &IconSpec, s: u32) -> Pixmap {
    let sf = s as f32;
    let n = s as usize;
    let mut out = Pixmap::new(s, s).expect("pixmap");

    // Background
    let bg = bg_path(spec, sf);
    let mut mask: Option<Mask> = None;
    if let Some(path) = &bg {
        let mut paint = Paint::default();
        paint.anti_alias = true;
        paint.shader = bg_shader(spec, sf);
        out.fill_path(path, &paint, FillRule::Winding, Transform::identity(), None);
        if let Some(mut m) = Mask::new(s, s) {
            m.fill_path(path, FillRule::Winding, true, Transform::identity());
            mask = Some(m);
        }
        if spec.border > 0.001 {
            let mut paint = Paint::default();
            paint.anti_alias = true;
            paint.set_color(color(spec.border_color));
            let stroke = Stroke { width: spec.border * sf * 2.0, ..Default::default() };
            out.stroke_path(path, &paint, &stroke, Transform::identity(), mask.as_ref());
        }
    }

    // Symbol and its effects
    if spec.show_symbol {
        let sym = render_symbol(spec, s);
        let alpha: Vec<u8> = sym.data().chunks_exact(4).map(|p| p[3]).collect();
        let outline_r = spec.outline * sf;
        let base = if outline_r >= 0.5 { dilate(&alpha, n, outline_r) } else { alpha.clone() };

        if spec.long_shadow > 0.001 {
            let ls = long_shadow(&base, n, sf * 0.75);
            let pm = alpha_pixmap(&ls, s, [0, 0, 0], spec.long_shadow * 0.55);
            out.draw_pixmap(0, 0, pm.as_ref(), &PixmapPaint::default(), Transform::identity(), mask.as_ref());
        }
        if spec.shadow > 0.001 {
            let radius = (spec.shadow_soft * sf * 0.045).round() as usize;
            let blurred = box_blur(&base, n, radius.max(1));
            let dy = (spec.shadow_dist * sf).round() as usize;
            let shifted = shift_down(&blurred, n, dy);
            let pm = alpha_pixmap(&shifted, s, [0, 0, 0], spec.shadow * 0.75);
            out.draw_pixmap(0, 0, pm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        }
        if outline_r >= 0.5 {
            let pm = alpha_pixmap(&base, s, spec.outline_color, 1.0);
            out.draw_pixmap(0, 0, pm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        }
        out.draw_pixmap(0, 0, sym.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    }

    // Gloss on top
    if let Some(path) = &bg {
        if spec.gloss {
            let bs = sf * spec.bg_size;
            let top = (sf - bs) / 2.0;
            if let Some(sh) = LinearGradient::new(
                Point::from_xy(0.0, top),
                Point::from_xy(0.0, sf * 0.55),
                vec![
                    GradientStop::new(0.0, Color::from_rgba8(255, 255, 255, 120)),
                    GradientStop::new(1.0, Color::from_rgba8(255, 255, 255, 0)),
                ],
                SpreadMode::Pad,
                Transform::identity(),
            ) {
                let mut paint = Paint::default();
                paint.anti_alias = true;
                paint.shader = sh;
                out.fill_path(path, &paint, FillRule::Winding, Transform::identity(), None);
            }
        }
    }

    if spec.pixelate > 0 {
        pixelate(&mut out, spec.pixelate, spec.hard_pixels);
    }
    if !spec.pixels.is_empty() {
        overlay_pixels(&mut out, &spec.pixels);
    }
    out
}

fn alpha_pixmap(alpha: &[u8], s: u32, rgb: Rgb, opacity: f32) -> Pixmap {
    let mut pm = Pixmap::new(s, s).expect("pixmap");
    let op = opacity.clamp(0.0, 1.0);
    for (px, &a) in pm.data_mut().chunks_exact_mut(4).zip(alpha.iter()) {
        let a = (a as f32 * op).round() as u32;
        px[0] = ((rgb[0] as u32 * a + 127) / 255) as u8;
        px[1] = ((rgb[1] as u32 * a + 127) / 255) as u8;
        px[2] = ((rgb[2] as u32 * a + 127) / 255) as u8;
        px[3] = a as u8;
    }
    pm
}

fn shift_down(src: &[u8], n: usize, dy: usize) -> Vec<u8> {
    if dy == 0 {
        return src.to_vec();
    }
    let mut out = vec![0u8; n * n];
    if dy < n {
        out[dy * n..].copy_from_slice(&src[..(n - dy) * n]);
    }
    out
}

fn blur_line(src: &[f32], dst: &mut [f32], r: usize) {
    let n = src.len();
    let w = (2 * r + 1) as f32;
    let mut acc = 0.0;
    for v in src.iter().take(r.min(n - 1) + 1) {
        acc += v;
    }
    for i in 0..n {
        dst[i] = acc / w;
        let add = i + r + 1;
        if add < n {
            acc += src[add];
        }
        if i >= r {
            acc -= src[i - r];
        }
    }
}

fn box_blur(src: &[u8], n: usize, r: usize) -> Vec<u8> {
    let mut a: Vec<f32> = src.iter().map(|&v| v as f32).collect();
    let mut line = vec![0f32; n];
    let mut out = vec![0f32; n];
    let r = r.min(n / 2).max(1);
    for _ in 0..3 {
        for y in 0..n {
            line.copy_from_slice(&a[y * n..(y + 1) * n]);
            blur_line(&line, &mut out, r);
            a[y * n..(y + 1) * n].copy_from_slice(&out);
        }
        for x in 0..n {
            for y in 0..n {
                line[y] = a[y * n + x];
            }
            blur_line(&line, &mut out, r);
            for y in 0..n {
                a[y * n + x] = out[y];
            }
        }
    }
    a.iter().map(|&v| v.round().clamp(0.0, 255.0) as u8).collect()
}

fn long_shadow(alpha: &[u8], n: usize, len: f32) -> Vec<u8> {
    let step = 255.0 / len.max(1.0);
    let mut out = vec![0f32; n * n];
    for y in 0..n {
        for x in 0..n {
            let a = alpha[y * n + x] as f32;
            let prev = if x > 0 && y > 0 { out[(y - 1) * n + x - 1] - step } else { 0.0 };
            out[y * n + x] = a.max(prev);
        }
    }
    out.iter().map(|&v| v.clamp(0.0, 255.0) as u8).collect()
}

fn edt1d(f: &[f64], d: &mut [f64], v: &mut [usize], z: &mut [f64]) {
    let n = f.len();
    let mut k = 0usize;
    v[0] = 0;
    z[0] = f64::NEG_INFINITY;
    z[1] = f64::INFINITY;
    for q in 1..n {
        loop {
            let vk = v[k];
            let s = ((f[q] + (q * q) as f64) - (f[vk] + (vk * vk) as f64))
                / (2.0 * q as f64 - 2.0 * vk as f64);
            if k > 0 && s <= z[k] {
                k -= 1;
                continue;
            }
            k += 1;
            v[k] = q;
            z[k] = s;
            z[k + 1] = f64::INFINITY;
            break;
        }
    }
    k = 0;
    for q in 0..n {
        while z[k + 1] < q as f64 {
            k += 1;
        }
        let dq = q as f64 - v[k] as f64;
        d[q] = dq * dq + f[v[k]];
    }
}

/// Grow the shape by `r` pixels (exact distance transform), keeping soft edges.
fn dilate(alpha: &[u8], n: usize, r: f32) -> Vec<u8> {
    const INF: f64 = 1e20;
    let mut grid: Vec<f64> = alpha.iter().map(|&a| if a >= 128 { 0.0 } else { INF }).collect();
    let mut f = vec![0f64; n];
    let mut d = vec![0f64; n];
    let mut v = vec![0usize; n];
    let mut z = vec![0f64; n + 1];
    for x in 0..n {
        for y in 0..n {
            f[y] = grid[y * n + x];
        }
        edt1d(&f, &mut d, &mut v, &mut z);
        for y in 0..n {
            grid[y * n + x] = d[y];
        }
    }
    for y in 0..n {
        f.copy_from_slice(&grid[y * n..(y + 1) * n]);
        edt1d(&f, &mut d, &mut v, &mut z);
        grid[y * n..(y + 1) * n].copy_from_slice(&d);
    }
    alpha
        .iter()
        .zip(grid.iter())
        .map(|(&a, &d2)| {
            let dist = d2.sqrt() as f32;
            let cov = (r + 0.5 - dist).clamp(0.0, 1.0);
            a.max((cov * 255.0).round() as u8)
        })
        .collect()
}

fn downsample(src: &Pixmap, f: u32) -> Pixmap {
    let sw = src.width() as usize;
    let f = f as usize;
    let w = (sw / f).max(1);
    let mut out = Pixmap::new(w as u32, w as u32).expect("pixmap");
    let sd = src.data();
    let od = out.data_mut();
    let ff = (f * f) as u32;
    for y in 0..w {
        for x in 0..w {
            let mut acc = [0u32; 4];
            for dy in 0..f {
                let row = (y * f + dy) * sw;
                for dx in 0..f {
                    let i = (row + x * f + dx) * 4;
                    acc[0] += sd[i] as u32;
                    acc[1] += sd[i + 1] as u32;
                    acc[2] += sd[i + 2] as u32;
                    acc[3] += sd[i + 3] as u32;
                }
            }
            let o = (y * w + x) * 4;
            for c in 0..4 {
                od[o + c] = ((acc[c] + ff / 2) / ff) as u8;
            }
        }
    }
    out
}

/// Snap the whole picture to a coarse grid (the "8-bit look").
fn pixelate(pm: &mut Pixmap, g: usize, hard: bool) {
    let s = pm.width() as usize;
    if g == 0 || g >= s {
        return;
    }
    let mut acc = vec![[0u64; 5]; g * g];
    {
        let d = pm.data();
        for y in 0..s {
            let cy = y * g / s;
            for x in 0..s {
                let cx = x * g / s;
                let i = (y * s + x) * 4;
                let c = &mut acc[cy * g + cx];
                c[0] += d[i] as u64;
                c[1] += d[i + 1] as u64;
                c[2] += d[i + 2] as u64;
                c[3] += d[i + 3] as u64;
                c[4] += 1;
            }
        }
    }
    let cells: Vec<[u8; 4]> = acc
        .iter()
        .map(|c| {
            let n = c[4].max(1);
            let (r, gg, b, a) = (c[0] / n, c[1] / n, c[2] / n, c[3] / n);
            if hard {
                if a < 110 {
                    [0, 0, 0, 0]
                } else {
                    let un = |v: u64| ((v * 255 + a / 2) / a).min(255) as u8;
                    [un(r), un(gg), un(b), 255]
                }
            } else {
                [r as u8, gg as u8, b as u8, a as u8]
            }
        })
        .collect();
    let d = pm.data_mut();
    for y in 0..s {
        let cy = y * g / s;
        for x in 0..s {
            let c = cells[cy * g + x * g / s];
            let i = (y * s + x) * 4;
            d[i..i + 4].copy_from_slice(&c);
        }
    }
}

fn overlay_pixels(pm: &mut Pixmap, layer: &PixelLayer) {
    let s = pm.width() as usize;
    let g = layer.size;
    let d = pm.data_mut();
    for y in 0..s {
        let cy = y * g / s;
        for x in 0..s {
            if let Some(c) = layer.get(x * g / s, cy) {
                let i = (y * s + x) * 4;
                if c[3] == 0 {
                    d[i..i + 4].copy_from_slice(&[0, 0, 0, 0]);
                } else {
                    d[i..i + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
                }
            }
        }
    }
}

/// Straight (not premultiplied) RGBA bytes.
pub fn to_rgba(pm: &Pixmap) -> Vec<u8> {
    let mut out = Vec::with_capacity(pm.data().len());
    for p in pm.pixels() {
        let c = p.demultiply();
        out.extend_from_slice(&[c.red(), c.green(), c.blue(), c.alpha()]);
    }
    out
}
