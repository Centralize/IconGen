//! The drawings for every theme. Each motif is drawn in a 100 x 100 box
//! with a small "pen" that knows the icon's colours.

use crate::model::Theme;
use tiny_skia::{
    BlendMode, Color, FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, Rect, Stroke,
    Transform,
};

/// Which colour a part is drawn with.
#[derive(Clone, Copy, Debug)]
pub enum Ink {
    /// Main colour.
    P,
    /// Accent colour (merges with the main colour in one-colour style).
    S,
    /// Dark structural colour (wheels, outlines; main colour in one-colour style).
    K,
    /// Dark detail (eyes, slots; cut out in one-colour style).
    D,
    /// Light detail (screens, windows; cut out in one-colour style).
    L,
    /// Always cut out.
    X,
    /// A fixed colour (cut out in one-colour style).
    F(u8, u8, u8),
}

use Ink::*;

pub struct Inks {
    pub primary: Color,
    pub secondary: Color,
    pub detail: Color,
    pub highlight: Color,
}

pub struct Pen<'a> {
    pm: &'a mut Pixmap,
    pub ts: Transform,
    inks: Inks,
    mono: bool,
    pub aa: bool,
}

fn pairs(v: &[f32]) -> impl Iterator<Item = (f32, f32)> + '_ {
    v.chunks_exact(2).map(|c| (c[0], c[1]))
}

pub fn rrect_into(b: &mut PathBuilder, x: f32, y: f32, w: f32, h: f32, r: f32) {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    let k = 0.552_284_8 * r;
    b.move_to(x + r, y);
    b.line_to(x + w - r, y);
    b.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
    b.line_to(x + w, y + h - r);
    b.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
    b.line_to(x + r, y + h);
    b.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
    b.line_to(x, y + r);
    b.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    b.close();
}

impl<'a> Pen<'a> {
    pub fn new(pm: &'a mut Pixmap, ts: Transform, inks: Inks, mono: bool) -> Self {
        Self { pm, ts, inks, mono, aa: true }
    }

    fn paint(&self, ink: Ink) -> Paint<'static> {
        let mut p = Paint::default();
        p.anti_alias = self.aa;
        let color = match ink {
            P => Some(self.inks.primary),
            S => Some(if self.mono { self.inks.primary } else { self.inks.secondary }),
            K => Some(if self.mono { self.inks.primary } else { self.inks.detail }),
            D => (!self.mono).then_some(self.inks.detail),
            L => (!self.mono).then_some(self.inks.highlight),
            X => None,
            F(r, g, b) => (!self.mono).then(|| Color::from_rgba8(r, g, b, 255)),
        };
        match color {
            Some(c) => p.set_color(c),
            None => {
                p.set_color(Color::BLACK);
                p.blend_mode = BlendMode::DestinationOut;
            }
        }
        p
    }

    pub fn fill(&mut self, path: Option<Path>, ink: Ink) {
        if let Some(path) = path {
            let paint = self.paint(ink);
            self.pm.fill_path(&path, &paint, FillRule::Winding, self.ts, None);
        }
    }

    /// Several colours (false in one-colour style).
    pub fn layered(&self) -> bool {
        !self.mono
    }

    pub fn fill_alpha(&mut self, path: Option<Path>, ink: Ink, alpha: f32) {
        if let Some(path) = path {
            let mut paint = self.paint(ink);
            if paint.blend_mode == BlendMode::SourceOver {
                if let tiny_skia::Shader::SolidColor(mut c) = paint.shader {
                    c.apply_opacity(alpha);
                    paint.shader = tiny_skia::Shader::SolidColor(c);
                }
            }
            self.pm.fill_path(&path, &paint, FillRule::Winding, self.ts, None);
        }
    }

    pub fn stroke(&mut self, path: Option<Path>, width: f32, ink: Ink) {
        if let Some(path) = path {
            let paint = self.paint(ink);
            let stroke = Stroke {
                width,
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                ..Default::default()
            };
            self.pm.stroke_path(&path, &paint, &stroke, self.ts, None);
        }
    }

    pub fn circle(&mut self, cx: f32, cy: f32, r: f32, ink: Ink) {
        self.fill(PathBuilder::from_circle(cx, cy, r), ink);
    }

    pub fn ring(&mut self, cx: f32, cy: f32, r: f32, w: f32, ink: Ink) {
        self.stroke(PathBuilder::from_circle(cx, cy, r), w, ink);
    }

    pub fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, ink: Ink) {
        let p = Rect::from_xywh(cx - rx, cy - ry, rx * 2.0, ry * 2.0).and_then(PathBuilder::from_oval);
        self.fill(p, ink);
    }

    pub fn ellipse_rot(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, deg: f32, ink: Ink) {
        let p = Rect::from_xywh(cx - rx, cy - ry, rx * 2.0, ry * 2.0)
            .and_then(PathBuilder::from_oval)
            .and_then(|p| p.transform(Transform::from_rotate_at(deg, cx, cy)));
        self.fill(p, ink);
    }

    pub fn ellipse_stroke(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, deg: f32, w: f32, ink: Ink) {
        let p = Rect::from_xywh(cx - rx, cy - ry, rx * 2.0, ry * 2.0)
            .and_then(PathBuilder::from_oval)
            .and_then(|p| p.transform(Transform::from_rotate_at(deg, cx, cy)));
        self.stroke(p, w, ink);
    }

    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, ink: Ink) {
        self.fill(Rect::from_xywh(x, y, w, h).map(PathBuilder::from_rect), ink);
    }

    pub fn rrect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, ink: Ink) {
        let mut b = PathBuilder::new();
        rrect_into(&mut b, x, y, w, h, r);
        self.fill(b.finish(), ink);
    }

    pub fn poly(&mut self, pts: &[f32], ink: Ink) {
        let mut b = PathBuilder::new();
        for (i, (x, y)) in pairs(pts).enumerate() {
            if i == 0 {
                b.move_to(x, y);
            } else {
                b.line_to(x, y);
            }
        }
        b.close();
        self.fill(b.finish(), ink);
    }

    pub fn polyline(&mut self, pts: &[f32], w: f32, ink: Ink) {
        let mut b = PathBuilder::new();
        for (i, (x, y)) in pairs(pts).enumerate() {
            if i == 0 {
                b.move_to(x, y);
            } else {
                b.line_to(x, y);
            }
        }
        self.stroke(b.finish(), w, ink);
    }

    pub fn points_line(&mut self, pts: &[(f32, f32)], w: f32, ink: Ink, closed: bool) {
        let mut b = PathBuilder::new();
        for (i, &(x, y)) in pts.iter().enumerate() {
            if i == 0 {
                b.move_to(x, y);
            } else {
                b.line_to(x, y);
            }
        }
        if closed {
            b.close();
        }
        self.stroke(b.finish(), w, ink);
    }

    pub fn points_fill(&mut self, pts: &[(f32, f32)], ink: Ink) {
        let mut b = PathBuilder::new();
        for (i, &(x, y)) in pts.iter().enumerate() {
            if i == 0 {
                b.move_to(x, y);
            } else {
                b.line_to(x, y);
            }
        }
        b.close();
        self.fill(b.finish(), ink);
    }

    pub fn line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, w: f32, ink: Ink) {
        self.polyline(&[x1, y1, x2, y2], w, ink);
    }

    /// Stroke an arc; angles in degrees, 0 = right, 90 = down.
    pub fn arc(&mut self, cx: f32, cy: f32, r: f32, a0: f32, a1: f32, w: f32, ink: Ink) {
        let n = (((a1 - a0).abs() / 5.0).ceil() as usize).max(4);
        let pts: Vec<(f32, f32)> = (0..=n)
            .map(|i| {
                let a = (a0 + (a1 - a0) * i as f32 / n as f32).to_radians();
                (cx + r * a.cos(), cy + r * a.sin())
            })
            .collect();
        self.points_line(&pts, w, ink, false);
    }

    pub fn path(&mut self, ink: Ink, f: impl FnOnce(&mut PathBuilder)) {
        let mut b = PathBuilder::new();
        f(&mut b);
        self.fill(b.finish(), ink);
    }

    pub fn rotated(&mut self, deg: f32, cx: f32, cy: f32, f: impl FnOnce(&mut Self)) {
        let old = self.ts;
        self.ts = old.pre_concat(Transform::from_rotate_at(deg, cx, cy));
        f(self);
        self.ts = old;
    }

    /// Draw pixel art: '.' empty, P/S/K/D/L as the inks. Centred on its painted cells.
    pub fn sprite(&mut self, rows: &[&str]) {
        let cell = 100.0 / 16.0;
        let (mut minx, mut miny, mut maxx, mut maxy) = (usize::MAX, usize::MAX, 0usize, 0usize);
        for (y, row) in rows.iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
                if ch != '.' && ch != ' ' {
                    minx = minx.min(x);
                    miny = miny.min(y);
                    maxx = maxx.max(x);
                    maxy = maxy.max(y);
                }
            }
        }
        if minx == usize::MAX {
            return;
        }
        let bw = (maxx - minx + 1) as f32 * cell;
        let bh = (maxy - miny + 1) as f32 * cell;
        let ox = 50.0 - bw / 2.0 - minx as f32 * cell;
        let oy = 50.0 - bh / 2.0 - miny as f32 * cell;
        let old = self.aa;
        self.aa = false;
        for (y, row) in rows.iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
                let ink = match ch {
                    'P' => P,
                    'S' => S,
                    'K' => K,
                    'D' => D,
                    'L' => L,
                    _ => continue,
                };
                self.rect(ox + x as f32 * cell, oy + y as f32 * cell, cell, cell, ink);
            }
        }
        self.aa = old;
    }
}

pub fn names(theme: Theme) -> &'static [&'static str] {
    match theme {
        Theme::Animals => &[
            "Cat", "Dog", "Fox", "Owl", "Fish", "Bird", "Bunny", "Bear", "Penguin", "Turtle",
        ],
        Theme::Devices => &[
            "Phone", "Laptop", "Monitor", "Camera", "Headphones", "Watch", "Gamepad", "Speaker",
            "Floppy Disk", "Battery",
        ],
        Theme::Transportation => &[
            "Car", "Bus", "Bicycle", "Airplane", "Rocket", "Sailboat", "Train", "Truck",
            "Balloon", "Helicopter",
        ],
        Theme::Abstract => &[
            "Orbit", "Waves", "Prism", "Spiral", "Bloom", "Target", "Cube", "Infinity", "Burst",
            "Mosaic",
        ],
        Theme::Art => &[
            "Palette", "Brush", "Pencil", "Pen Nib", "Frame", "Music", "Paint Drop", "Spray Can",
            "Guitar", "Mask",
        ],
        Theme::EightBit => &[
            "Heart", "Sword", "Potion", "Coin", "Gem", "Key", "Shield", "Slime", "Chest", "Bomb",
        ],
        Theme::Material => &[],
    }
}

pub fn count(theme: Theme) -> usize {
    match theme {
        Theme::Material => crate::material::count(),
        _ => names(theme).len(),
    }
}

/// The display name of one drawing.
pub fn name(theme: Theme, idx: usize) -> &'static str {
    match theme {
        Theme::Material => crate::material::name(idx),
        _ => {
            let n = names(theme);
            n[idx % n.len()]
        }
    }
}

pub fn draw(theme: Theme, idx: usize, mstyle: crate::material::MStyle, p: &mut Pen) {
    if theme == Theme::Material {
        crate::material::draw(mstyle, idx, p);
        return;
    }
    let i = idx % count(theme);
    match theme {
        Theme::Material => {}
        Theme::Animals => [cat, dog, fox, owl, fish, bird, bunny, bear, penguin, turtle][i](p),
        Theme::Devices => [
            phone, laptop, monitor, camera, headphones, watch, gamepad, speaker, floppy, battery,
        ][i](p),
        Theme::Transportation => [
            car, bus, bicycle, airplane, rocket, sailboat, train, truck, balloon, helicopter,
        ][i](p),
        Theme::Abstract => [
            orbit, waves, prism, spiral, bloom, target, cube, infinity, burst, mosaic,
        ][i](p),
        Theme::Art => [
            palette, brush, pencil, nib, frame, music, paint_drop, spray, guitar, mask,
        ][i](p),
        Theme::EightBit => p.sprite(SPRITES[i]),
    }
}

// ---------------------------------------------------------------- Animals

fn cat(p: &mut Pen) {
    p.poly(&[15., 46., 21., 7., 46., 28.], P);
    p.poly(&[85., 46., 79., 7., 54., 28.], P);
    p.poly(&[23., 35., 25., 17., 37., 27.], S);
    p.poly(&[77., 35., 75., 17., 63., 27.], S);
    p.ellipse(50., 57., 36., 32., P);
    p.ellipse(37., 52., 5., 7., D);
    p.ellipse(63., 52., 5., 7., D);
    p.circle(38.6, 49.5, 1.9, L);
    p.circle(64.6, 49.5, 1.9, L);
    p.poly(&[45.5, 62., 54.5, 62., 50., 67.5], S);
    p.line(50., 67., 45., 72., 2.6, D);
    p.line(50., 67., 55., 72., 2.6, D);
    p.line(27., 63., 5., 59., 2.2, K);
    p.line(27., 68., 5., 70., 2.2, K);
    p.line(73., 63., 95., 59., 2.2, K);
    p.line(73., 68., 95., 70., 2.2, K);
}

fn dog(p: &mut Pen) {
    p.ellipse_rot(22., 46., 11., 24., 18., S);
    p.ellipse_rot(78., 46., 11., 24., -18., S);
    p.ellipse(50., 52., 30., 33., P);
    p.ellipse(50., 68., 17., 13., S);
    p.circle(39., 46., 4.8, D);
    p.circle(61., 46., 4.8, D);
    p.circle(40.4, 44.6, 1.6, L);
    p.circle(62.4, 44.6, 1.6, L);
    p.ellipse(50., 60., 6.5, 4.8, D);
    p.line(50., 64., 50., 70., 2.6, D);
    p.arc(50., 66., 7., 30., 150., 2.6, D);
}

fn fox(p: &mut Pen) {
    p.poly(&[12., 9., 20., 52., 44., 32.], P);
    p.poly(&[88., 9., 80., 52., 56., 32.], P);
    p.poly(&[18., 21., 23., 44., 36., 33.], K);
    p.poly(&[82., 21., 77., 44., 64., 33.], K);
    p.poly(&[12., 40., 30., 30., 50., 32., 70., 30., 88., 40., 76., 64., 50., 90., 24., 64.], P);
    p.poly(&[14., 42., 34., 58., 50., 68., 50., 90., 24., 64.], S);
    p.poly(&[86., 42., 66., 58., 50., 68., 50., 90., 76., 64.], S);
    p.line(50., 68., 50., 78., 1.6, D);
    p.ellipse(36., 50., 4., 5.5, D);
    p.ellipse(64., 50., 4., 5.5, D);
    p.ellipse(50., 84., 6., 4.5, D);
}

fn owl(p: &mut Pen) {
    p.poly(&[18., 34., 20., 8., 42., 24.], P);
    p.poly(&[82., 34., 80., 8., 58., 24.], P);
    p.ellipse_rot(19., 62., 9., 19., 12., S);
    p.ellipse_rot(81., 62., 9., 19., -12., S);
    p.ellipse(50., 56., 32., 38., P);
    p.ellipse(50., 73., 19., 18., S);
    p.polyline(&[40., 66., 43., 69., 46., 66.], 1.8, K);
    p.polyline(&[54., 66., 57., 69., 60., 66.], 1.8, K);
    p.polyline(&[47., 76., 50., 79., 53., 76.], 1.8, K);
    p.circle(36., 42., 12.5, L);
    p.circle(64., 42., 12.5, L);
    p.circle(37., 43., 6., K);
    p.circle(63., 43., 6., K);
    p.circle(38.6, 41., 1.8, L);
    p.circle(64.6, 41., 1.8, L);
    p.poly(&[45., 52., 55., 52., 50., 62.], S);
    p.ellipse(41., 94., 6., 3.2, S);
    p.ellipse(59., 94., 6., 3.2, S);
}

fn fish(p: &mut Pen) {
    p.poly(&[68., 50., 94., 28., 88., 50., 94., 72.], P);
    p.poly(&[34., 32., 52., 16., 60., 32.], S);
    p.poly(&[40., 68., 50., 82., 56., 68.], S);
    p.ellipse(44., 50., 32., 22., P);
    p.ellipse(52., 50., 4., 19.5, S);
    p.ellipse(62., 50., 3.5, 16., S);
    p.arc(28., 50., 14., -55., 55., 2.4, D);
    p.circle(24., 45., 6., L);
    p.circle(23., 45., 3., K);
    p.circle(10., 28., 3.6, S);
    p.circle(17., 18., 2.4, S);
}

fn bird(p: &mut Pen) {
    p.poly(&[72., 48., 95., 36., 91., 60., 74., 66.], P);
    p.poly(&[40., 28., 45., 12., 53., 27.], P);
    p.circle(48., 55., 30., P);
    p.ellipse_rot(56., 60., 19., 11., -22., S);
    p.poly(&[19., 46., 5., 53., 19., 59.], S);
    p.circle(35., 46., 4.8, D);
    p.circle(36.5, 44.5, 1.6, L);
    p.line(42., 84., 40., 95., 3., K);
    p.line(54., 84., 56., 95., 3., K);
}

fn bunny(p: &mut Pen) {
    p.ellipse_rot(36., 26., 9.5, 23., -12., P);
    p.ellipse_rot(64., 26., 9.5, 23., 12., P);
    p.ellipse_rot(36., 28., 4.5, 15., -12., S);
    p.ellipse_rot(64., 28., 4.5, 15., 12., S);
    p.ellipse(50., 64., 31., 27., P);
    p.ellipse(29., 71., 5., 3.5, S);
    p.ellipse(71., 71., 5., 3.5, S);
    p.circle(38., 60., 4.2, D);
    p.circle(62., 60., 4.2, D);
    p.circle(39.3, 58.6, 1.4, L);
    p.circle(63.3, 58.6, 1.4, L);
    p.ellipse(50., 69., 4.5, 3.4, S);
    p.line(50., 72., 46., 76., 2.2, D);
    p.line(50., 72., 54., 76., 2.2, D);
}

fn bear(p: &mut Pen) {
    p.circle(23., 26., 13., P);
    p.circle(77., 26., 13., P);
    p.circle(23., 26., 7., S);
    p.circle(77., 26., 7., S);
    p.ellipse(50., 56., 36., 33., P);
    p.ellipse(50., 68., 15., 11.5, S);
    p.circle(36., 50., 4.6, D);
    p.circle(64., 50., 4.6, D);
    p.circle(37.4, 48.6, 1.5, L);
    p.circle(65.4, 48.6, 1.5, L);
    p.ellipse(50., 63., 6.5, 4.6, D);
    p.line(50., 66., 50., 71., 2.4, D);
    p.arc(50., 68., 6., 35., 145., 2.4, D);
}

fn penguin(p: &mut Pen) {
    p.ellipse_rot(21., 60., 7., 19., 22., P);
    p.ellipse_rot(79., 60., 7., 19., -22., P);
    p.ellipse(41., 93., 8., 4., S);
    p.ellipse(59., 93., 8., 4., S);
    p.ellipse(50., 54., 28., 38., P);
    p.ellipse(50., 63., 19., 27., L);
    p.circle(41., 36., 5.5, L);
    p.circle(59., 36., 5.5, L);
    p.circle(42., 37., 2.8, K);
    p.circle(58., 37., 2.8, K);
    p.poly(&[44., 44., 56., 44., 50., 53.], S);
}

fn turtle(p: &mut Pen) {
    p.circle(85., 58., 9., S);
    p.circle(88., 55., 2., D);
    p.rrect(20., 58., 13., 18., 6., S);
    p.rrect(62., 58., 13., 18., 6., S);
    p.poly(&[16., 60., 5., 68., 17., 67.], S);
    p.path(P, |b| {
        b.move_to(12., 64.);
        b.cubic_to(12., 28., 88., 28., 88., 64.);
        b.close();
    });
    let hex: Vec<(f32, f32)> = (0..6)
        .map(|i| {
            let a = (i as f32 * 60.0 - 90.0).to_radians();
            (50.0 + 10.0 * a.cos(), 48.0 + 8.0 * a.sin())
        })
        .collect();
    p.points_line(&hex, 2.4, D, true);
    p.line(58.7, 44., 71., 46., 2.4, D);
    p.line(41.3, 44., 29., 46., 2.4, D);
    p.line(58.7, 52., 70., 60., 2.4, D);
    p.line(41.3, 52., 30., 60., 2.4, D);
    p.rrect(10., 59., 80., 8., 4., K);
}

// ---------------------------------------------------------------- Devices

fn phone(p: &mut Pen) {
    p.rrect(27., 6., 46., 88., 10., P);
    p.rrect(31., 15., 38., 66., 4., L);
    for (x, y) in [(35., 20.), (52., 20.), (35., 37.), (52., 37.), (35., 54.), (52., 54.)] {
        p.rrect(x, y, 13., 13., 3.5, S);
    }
    p.rrect(43., 9.5, 14., 2.6, 1.3, D);
    p.rrect(41., 85., 18., 3.2, 1.6, D);
}

fn laptop(p: &mut Pen) {
    p.rrect(15., 16., 70., 50., 5., P);
    p.rrect(20., 21., 60., 40., 2., L);
    p.rrect(25., 27., 30., 5., 2.5, S);
    p.rrect(25., 36., 44., 5., 2.5, S);
    p.rrect(25., 45., 22., 5., 2.5, S);
    p.poly(&[9., 68., 91., 68., 97., 79., 3., 79.], P);
    p.rrect(41., 68., 18., 3.5, 1.7, D);
}

fn monitor(p: &mut Pen) {
    p.rect(44., 68., 12., 14., P);
    p.rrect(30., 80., 40., 7., 3.5, P);
    p.rrect(7., 13., 86., 58., 5., P);
    p.rrect(12., 18., 76., 46., 2., L);
    p.poly(&[16., 60., 36., 36., 50., 50., 60., 41., 84., 60.], S);
    p.circle(70., 30., 5.5, S);
}

fn camera(p: &mut Pen) {
    p.rrect(14., 20., 14., 9., 3., S);
    p.rrect(33., 16., 30., 16., 4., P);
    p.rrect(8., 27., 84., 58., 10., P);
    p.circle(50., 57., 22., L);
    p.circle(50., 57., 16., K);
    p.circle(50., 57., 8., S);
    p.circle(56., 51., 4., L);
    p.rrect(70., 34., 13., 7., 2.5, S);
}

fn headphones(p: &mut Pen) {
    p.arc(50., 56., 36., 180., 360., 8., P);
    p.rrect(9., 48., 22., 38., 9., P);
    p.rrect(69., 48., 22., 38., 9., P);
    p.rrect(25., 53., 9., 28., 4.5, S);
    p.rrect(66., 53., 9., 28., 4.5, S);
    p.rrect(13., 56., 4., 14., 2., L);
    p.rrect(83., 56., 4., 14., 2., L);
}

fn watch(p: &mut Pen) {
    p.rrect(35., 3., 30., 94., 7., S);
    p.circle(50., 88., 1.9, D);
    p.circle(50., 93., 1.9, D);
    p.rrect(76., 42., 6., 14., 2.5, S);
    p.rrect(22., 21., 56., 58., 15., P);
    p.rrect(28., 27., 44., 46., 10., L);
    for (x, y) in [(50., 31.), (50., 69.), (32., 50.), (68., 50.)] {
        p.circle(x, y, 1.8, S);
    }
    p.line(50., 50., 50., 36., 3.4, K);
    p.line(50., 50., 60., 55., 3.4, K);
    p.circle(50., 50., 3.2, K);
}

fn gamepad(p: &mut Pen) {
    p.rrect(13., 30., 74., 34., 17., P);
    p.circle(27., 62., 15., P);
    p.circle(73., 62., 15., P);
    p.rect(20., 42., 18., 6., D);
    p.rect(26., 36., 6., 18., D);
    p.circle(70., 38., 4.5, F(239, 71, 111));
    p.circle(79., 46., 4.5, F(255, 209, 102));
    p.circle(61., 46., 4.5, F(6, 214, 160));
    p.circle(70., 54., 4.5, F(17, 138, 178));
    p.rrect(42., 38., 6., 3.5, 1.7, L);
    p.rrect(52., 38., 6., 3.5, 1.7, L);
}

fn speaker(p: &mut Pen) {
    p.rrect(22., 6., 56., 88., 9., P);
    p.circle(50., 27., 10., L);
    p.circle(50., 27., 5., K);
    p.circle(50., 63., 20., L);
    p.circle(50., 63., 12., K);
    p.circle(50., 63., 4., S);
}

fn floppy(p: &mut Pen) {
    p.poly(&[12., 10., 76., 10., 90., 24., 90., 90., 12., 90.], P);
    p.rect(28., 10., 40., 27., S);
    p.rect(54., 15., 8., 17., D);
    p.rrect(21., 50., 58., 34., 3., L);
    p.rect(28., 58., 44., 3., S);
    p.rect(28., 66., 44., 3., S);
    p.rect(28., 74., 28., 3., S);
}

fn battery(p: &mut Pen) {
    p.rrect(79., 40., 9., 20., 3., P);
    p.rrect(12., 26., 70., 48., 8., P);
    p.rrect(18., 32., 58., 36., 4., L);
    p.rrect(22., 36., 15., 28., 2.5, S);
    p.rrect(40., 36., 15., 28., 2.5, S);
    p.rrect(58., 36., 14., 28., 2.5, S);
}

// ---------------------------------------------------------------- Transportation

fn wheel(p: &mut Pen, cx: f32, cy: f32, r: f32) {
    p.circle(cx, cy, r + 3.0, X);
    p.circle(cx, cy, r, K);
    p.circle(cx, cy, r * 0.4, L);
}

fn car(p: &mut Pen) {
    p.poly(&[22., 50., 33., 27., 67., 27., 80., 50.], P);
    p.rrect(5., 46., 90., 26., 11., P);
    p.poly(&[30., 47., 38., 32., 48., 32., 48., 47.], L);
    p.poly(&[53., 47., 53., 32., 63., 32., 72., 47.], L);
    p.rrect(85., 52., 8., 6., 3., L);
    p.rrect(6., 53., 6., 6., 3., S);
    wheel(p, 27., 72., 12.);
    wheel(p, 73., 72., 12.);
}

fn bus(p: &mut Pen) {
    p.rrect(6., 16., 88., 60., 9., P);
    p.rect(6., 52., 88., 6., S);
    p.rrect(12., 24., 17., 19., 3., L);
    p.rrect(33., 24., 17., 19., 3., L);
    p.rrect(54., 24., 17., 19., 3., L);
    p.rrect(75., 24., 13., 26., 3., L);
    p.rrect(88., 62., 4., 6., 2., L);
    wheel(p, 25., 76., 11.);
    wheel(p, 72., 76., 11.);
}

fn bicycle(p: &mut Pen) {
    p.ring(24., 64., 17., 5., K);
    p.ring(76., 64., 17., 5., K);
    p.circle(24., 64., 3., K);
    p.circle(76., 64., 3., K);
    p.polyline(&[24., 64., 38., 38., 46., 64., 24., 64.], 5., P);
    p.polyline(&[38., 38., 68., 38., 46., 64.], 5., P);
    p.line(68., 38., 76., 64., 5., P);
    p.line(38., 38., 37., 33., 4., P);
    p.line(68., 38., 64., 27., 4., K);
    p.line(60., 27., 72., 27., 4., K);
    p.rrect(29., 30., 17., 5., 2.5, S);
    p.circle(46., 64., 5.5, S);
}

fn airplane(p: &mut Pen) {
    p.rotated(45., 50., 50., |p| {
        p.poly(&[50., 36., 93., 58., 93., 67., 50., 55., 7., 67., 7., 58.], P);
        p.poly(&[50., 76., 69., 88., 69., 94., 50., 88., 31., 94., 31., 88.], P);
        p.line(50., 10., 50., 88., 14., P);
        p.rrect(22., 57., 7., 13., 3.5, S);
        p.rrect(71., 57., 7., 13., 3.5, S);
        p.ellipse(50., 20., 4., 7., L);
    });
}

fn rocket(p: &mut Pen) {
    p.poly(&[40., 74., 50., 97., 60., 74.], S);
    p.poly(&[44., 74., 50., 88., 56., 74.], L);
    p.poly(&[33., 48., 17., 74., 33., 70.], S);
    p.poly(&[67., 48., 83., 74., 67., 70.], S);
    p.rect(39., 64., 22., 10., K);
    p.path(P, |b| {
        b.move_to(50., 5.);
        b.cubic_to(66., 16., 71., 36., 68., 68.);
        b.line_to(32., 68.);
        b.cubic_to(29., 36., 34., 16., 50., 5.);
        b.close();
    });
    p.circle(50., 35., 10., L);
    p.circle(50., 35., 6., S);
    p.rrect(47., 52., 6., 16., 3., S);
}

fn sailboat(p: &mut Pen) {
    p.polyline(
        &[4., 93., 14., 89., 24., 93., 34., 89., 44., 93., 54., 89., 64., 93., 74., 89., 84., 93., 96., 89.],
        3.,
        K,
    );
    p.poly(&[6., 66., 94., 66., 80., 84., 20., 84.], P);
    p.rect(48., 8., 4., 58., K);
    p.poly(&[55., 14., 55., 60., 88., 60.], S);
    p.poly(&[45., 22., 45., 60., 16., 60.], P);
    p.poly(&[52., 8., 64., 12., 52., 16.], S);
}

fn train(p: &mut Pen) {
    p.line(30., 82., 20., 97., 4., K);
    p.line(70., 82., 80., 97., 4., K);
    p.line(24., 91., 76., 91., 3., K);
    p.rrect(18., 6., 64., 74., 14., P);
    p.rrect(25., 15., 50., 26., 5., L);
    p.rect(18., 49., 64., 6., S);
    p.circle(32., 66., 6., L);
    p.circle(68., 66., 6., L);
    p.rrect(42., 62., 16., 7., 3., D);
    p.rrect(24., 76., 52., 7., 3., K);
}

fn truck(p: &mut Pen) {
    p.rrect(4., 20., 58., 46., 4., P);
    p.rrect(64., 33., 31., 35., 6., S);
    p.poly(&[70., 38., 85., 38., 91., 51., 70., 51.], L);
    p.rect(4., 64., 91., 6., K);
    wheel(p, 20., 73., 10.);
    wheel(p, 44., 73., 10.);
    wheel(p, 80., 73., 10.);
}

fn balloon(p: &mut Pen) {
    p.line(41., 70., 41., 81., 2., K);
    p.line(59., 70., 59., 81., 2., K);
    p.rrect(37., 80., 26., 15., 3., K);
    p.path(P, |b| {
        b.move_to(50., 5.);
        b.cubic_to(80., 5., 93., 30., 81., 50.);
        b.cubic_to(73., 62., 62., 66., 60., 71.);
        b.line_to(40., 71.);
        b.cubic_to(38., 66., 27., 62., 19., 50.);
        b.cubic_to(7., 30., 20., 5., 50., 5.);
        b.close();
    });
    p.path(S, |b| {
        b.move_to(50., 5.);
        b.cubic_to(64., 18., 65., 50., 57., 71.);
        b.line_to(43., 71.);
        b.cubic_to(35., 50., 36., 18., 50., 5.);
        b.close();
    });
    p.rect(38., 68., 24., 5., K);
}

fn helicopter(p: &mut Pen) {
    p.line(26., 84., 66., 84., 4., K);
    p.line(34., 70., 32., 84., 3., K);
    p.line(56., 70., 58., 84., 3., K);
    p.line(58., 50., 90., 43., 8., P);
    p.line(92., 32., 92., 56., 3.5, K);
    p.ellipse(44., 52., 26., 20., P);
    p.ellipse(32., 47., 12., 11., L);
    p.rect(42., 24., 4., 10., K);
    p.line(8., 24., 80., 24., 4., K);
}

// ---------------------------------------------------------------- Abstract

fn ellipse_point(cx: f32, cy: f32, rx: f32, ry: f32, deg: f32, t: f32) -> (f32, f32) {
    let (x, y) = (rx * t.cos(), ry * t.sin());
    let a = deg.to_radians();
    (cx + x * a.cos() - y * a.sin(), cy + x * a.sin() + y * a.cos())
}

fn orbit(p: &mut Pen) {
    p.ellipse_stroke(50., 50., 44., 15., 30., 3.5, S);
    p.ellipse_stroke(50., 50., 44., 15., -30., 3.5, S);
    p.circle(50., 50., 18., P);
    p.circle(44., 44., 5., L);
    let (x1, y1) = ellipse_point(50., 50., 44., 15., 30., 0.0);
    let (x2, y2) = ellipse_point(50., 50., 44., 15., -30., std::f32::consts::PI);
    p.circle(x1, y1, 5.5, K);
    p.circle(x2, y2, 4., P);
}

fn waves(p: &mut Pen) {
    for (i, ink) in [(0usize, P), (1, S), (2, K)] {
        let y0 = 28.0 + i as f32 * 22.0;
        let pts: Vec<(f32, f32)> = (0..=48)
            .map(|k| {
                let x = 9.0 + 82.0 * k as f32 / 48.0;
                let ph = (x / 42.0) * std::f32::consts::TAU + i as f32 * 0.9;
                (x, y0 + 7.0 * ph.sin())
            })
            .collect();
        p.points_line(&pts, 9.0, ink, false);
    }
}

fn prism(p: &mut Pen) {
    p.line(2., 66., 36., 52., 3., K);
    p.line(64., 56., 98., 44., 4., F(239, 71, 111));
    p.line(64., 58., 98., 56., 4., F(255, 209, 102));
    p.line(64., 60., 98., 68., 4., F(17, 138, 178));
    p.poly(&[50., 8., 92., 84., 8., 84.], P);
    p.poly(&[50., 8., 92., 84., 50., 84.], S);
    p.poly(&[50., 46., 63., 70., 37., 70.], L);
}

fn spiral(p: &mut Pen) {
    let tmax = 5.0 * std::f32::consts::PI;
    let pts: Vec<(f32, f32)> = (0..=220)
        .map(|k| {
            let t = tmax * k as f32 / 220.0;
            let r = 4.0 + 38.0 * t / tmax;
            (50.0 + r * t.cos(), 50.0 + r * t.sin())
        })
        .collect();
    p.points_line(&pts, 7.0, P, false);
    p.circle(50., 50., 5., S);
}

fn bloom(p: &mut Pen) {
    for i in 0..8 {
        let a = i as f32 * 45.0;
        let r = a.to_radians();
        let ink = if i % 2 == 0 { P } else { S };
        p.ellipse_rot(50.0 + 24.0 * r.cos(), 50.0 + 24.0 * r.sin(), 20., 11., a, ink);
    }
    p.circle(50., 50., 14., K);
    p.circle(50., 50., 6., L);
}

fn target(p: &mut Pen) {
    p.circle(50., 50., 44., P);
    p.circle(50., 50., 35., X);
    p.circle(50., 50., 27., S);
    p.circle(50., 50., 19., X);
    p.circle(50., 50., 11., P);
}

fn cube(p: &mut Pen) {
    p.poly(&[50., 8., 88., 29., 50., 50., 12., 29.], P);
    p.poly(&[12., 29., 50., 50., 50., 93., 12., 72.], S);
    p.poly(&[88., 29., 50., 50., 50., 93., 88., 72.], K);
    p.polyline(&[12., 29., 50., 50., 88., 29.], 2.4, L);
    p.line(50., 50., 50., 93., 2.4, L);
}

fn infinity(p: &mut Pen) {
    let pts: Vec<(f32, f32)> = (0..120)
        .map(|k| {
            let t = std::f32::consts::TAU * k as f32 / 120.0;
            let d = 1.0 + t.sin() * t.sin();
            (50.0 + 40.0 * t.cos() / d, 50.0 + 1.25 * 40.0 * t.sin() * t.cos() / d)
        })
        .collect();
    p.points_line(&pts, 12.0, P, true);
    p.points_line(&pts, 2.5, L, true);
}

fn burst(p: &mut Pen) {
    let pts: Vec<(f32, f32)> = (0..24)
        .map(|k| {
            let a = (k as f32 * 15.0 - 90.0).to_radians();
            let r = if k % 2 == 0 { 46.0 } else { 31.0 };
            (50.0 + r * a.cos(), 50.0 + r * a.sin())
        })
        .collect();
    p.points_fill(&pts, P);
    p.circle(50., 50., 22., S);
    p.circle(50., 50., 9., L);
}

fn mosaic(p: &mut Pen) {
    let inks = [P, S, K, S, K, P, K, P, S];
    for (i, ink) in inks.into_iter().enumerate() {
        let x = 7.0 + (i % 3) as f32 * 29.5;
        let y = 7.0 + (i / 3) as f32 * 29.5;
        p.rrect(x, y, 26.5, 26.5, 6., ink);
    }
}

// ---------------------------------------------------------------- Art

fn palette(p: &mut Pen) {
    p.ellipse_rot(50., 52., 45., 37., -12., P);
    p.circle(91., 60., 11., X);
    p.circle(62., 68., 8., X);
    p.circle(26., 46., 7., F(239, 71, 111));
    p.circle(39., 29., 7., F(255, 209, 102));
    p.circle(58., 25., 7., F(6, 214, 160));
    p.circle(75., 36., 7., F(17, 138, 178));
    p.circle(30., 65., 6.5, S);
}

fn brush(p: &mut Pen) {
    p.rotated(40., 50., 50., |p| {
        p.rrect(45., 2., 10., 52., 5., P);
        p.rect(43.5, 52., 13., 13., K);
        p.rect(43.5, 56., 13., 2., L);
        p.path(S, |b| {
            b.move_to(43.5, 65.);
            b.line_to(56.5, 65.);
            b.cubic_to(58., 78., 54., 88., 50., 98.);
            b.cubic_to(46., 88., 42., 78., 43.5, 65.);
            b.close();
        });
    });
}

fn pencil(p: &mut Pen) {
    p.rotated(45., 50., 50., |p| {
        p.rrect(41., 2., 18., 14., 4., F(240, 128, 150));
        p.rect(41., 13., 18., 7., K);
        p.rect(41., 20., 18., 52., P);
        p.line(47., 21., 47., 71., 1.6, D);
        p.line(53., 21., 53., 71., 1.6, D);
        p.poly(&[41., 72., 59., 72., 50., 94.], S);
        p.poly(&[46.5, 85.4, 53.5, 85.4, 50., 94.], K);
    });
}

fn nib(p: &mut Pen) {
    p.rrect(31., 4., 38., 18., 5., S);
    p.path(P, |b| {
        b.move_to(50., 95.);
        b.line_to(21., 52.);
        b.cubic_to(21., 42., 29., 32., 35., 24.);
        b.line_to(65., 24.);
        b.cubic_to(71., 32., 79., 42., 79., 52.);
        b.close();
    });
    p.line(50., 92., 50., 60., 2.6, D);
    p.circle(50., 56., 5., D);
}

fn frame(p: &mut Pen) {
    p.rrect(7., 13., 86., 74., 4., P);
    p.rect(17., 23., 66., 54., L);
    p.poly(&[17., 77., 39., 47., 53., 63., 63., 53., 83., 77.], S);
    p.circle(67., 38., 6., S);
}

fn music(p: &mut Pen) {
    p.poly(&[38., 24., 86., 13., 86., 25., 38., 36.], P);
    p.poly(&[38., 41., 86., 30., 86., 38., 38., 49.], S);
    p.rect(38., 24., 5., 54., P);
    p.rect(81., 15., 5., 55., P);
    p.ellipse_rot(30., 78., 12., 9., -20., P);
    p.ellipse_rot(73., 70., 12., 9., -20., P);
}

fn paint_drop(p: &mut Pen) {
    p.circle(82., 24., 4.5, S);
    p.circle(18., 34., 3., S);
    p.circle(88., 40., 2.5, S);
    p.path(P, |b| {
        b.move_to(50., 5.);
        b.cubic_to(58., 20., 82., 44., 82., 62.);
        b.cubic_to(82., 80., 68., 93., 50., 93.);
        b.cubic_to(32., 93., 18., 80., 18., 62.);
        b.cubic_to(18., 44., 42., 20., 50., 5.);
        b.close();
    });
    p.ellipse_rot(35., 64., 5., 12., 18., L);
}

fn spray(p: &mut Pen) {
    for (x, y, r) in [
        (64., 9., 2.6),
        (73., 14., 2.6),
        (68., 21., 2.0),
        (80., 6., 2.0),
        (81., 20., 2.4),
        (88., 12., 2.0),
        (75., 27., 1.8),
    ] {
        p.circle(x, y, r, S);
    }
    p.rect(44., 10., 10., 8., K);
    p.rrect(35., 17., 26., 14., 4., K);
    p.rrect(28., 29., 40., 65., 7., P);
    p.rect(28., 48., 40., 24., S);
    p.rrect(33., 34., 5., 10., 2.5, L);
}

fn guitar(p: &mut Pen) {
    p.rotated(35., 50., 50., |p| {
        p.rect(46., 6., 8., 40., S);
        p.rrect(43., -2., 14., 13., 3., K);
        p.circle(50., 72., 22., P);
        p.circle(50., 47., 16., P);
        p.circle(50., 57., 6.5, D);
        p.rrect(42., 76., 16., 4., 2., D);
    });
}

fn mask(p: &mut Pen) {
    p.path(P, |b| {
        b.move_to(12., 14.);
        b.cubic_to(30., 7., 70., 7., 88., 14.);
        b.cubic_to(92., 52., 76., 88., 50., 94.);
        b.cubic_to(24., 88., 8., 52., 12., 14.);
        b.close();
    });
    p.circle(24., 54., 5., S);
    p.circle(76., 54., 5., S);
    p.arc(34., 42., 9., 200., 340., 5., D);
    p.arc(66., 42., 9., 200., 340., 5., D);
    p.path(D, |b| {
        b.move_to(28., 58.);
        b.cubic_to(35., 82., 65., 82., 72., 58.);
        b.cubic_to(60., 66., 40., 66., 28., 58.);
        b.close();
    });
}

// ---------------------------------------------------------------- 8-Bit sprites (16 x 16)

const SPRITES: [&[&str]; 10] = [
    // Heart
    &[
        "................",
        "..KKKK....KKKK..",
        ".KPPPPK..KPPPPK.",
        "KPPLLPPKKPPPPPPK",
        "KPLLPPPPPPPPPPPK",
        "KPLPPPPPPPPPPPPK",
        "KPPPPPPPPPPPPSPK",
        "KPPPPPPPPPPPPSPK",
        ".KPPPPPPPPPPSPK.",
        "..KPPPPPPPPSPK..",
        "...KPPPPPPSPK...",
        "....KPPPPSPK....",
        ".....KPPSPK.....",
        "......KPPK......",
        ".......KK.......",
        "................",
    ],
    // Sword
    &[
        "..............KK",
        ".............KLK",
        "............KLSK",
        "...........KLSK.",
        "..........KLSK..",
        ".........KLSK...",
        "........KLSK....",
        "..KK...KLSK.....",
        "..KPK.KLSK......",
        "...KPKLSK.......",
        "....KPSK........",
        "....KDPPK.......",
        "...KDK.KPK......",
        "..KDK...KK......",
        ".KPK............",
        ".KK.............",
    ],
    // Potion
    &[
        "................",
        "......KKKK......",
        "......KSSK......",
        ".....KKKKKK.....",
        "......KLLK......",
        "......KLLK......",
        ".....KLLLLK.....",
        "....KLLLLLLK....",
        "...KPPPPPPPPK...",
        "..KPLPPPPPPPPK..",
        "..KPLPPPPLPPPK..",
        "..KPPPPPPPPPPK..",
        "..KPPPPPPPPSPK..",
        "...KPPPPPPSPK...",
        "....KKKKKKKK....",
        "................",
    ],
    // Coin
    &[
        "................",
        ".....KKKKKK.....",
        "...KKPPPPPPKK...",
        "..KPPSSSSSSPPK..",
        "..KPSLPPPPPSPK..",
        ".KPSLPPDDPPPSPK.",
        ".KPSPPPDDPPPSPK.",
        ".KPSPPPDDPPPSPK.",
        ".KPSPPPDDPPPSPK.",
        ".KPSPPPDDPPPSPK.",
        ".KPSPPPDDPPPSPK.",
        "..KPSPPPPPPSPK..",
        "..KPPSSSSSSPPK..",
        "...KKPPPPPPKK...",
        ".....KKKKKK.....",
        "................",
    ],
    // Gem
    &[
        "................",
        "................",
        "....KKKKKKKK....",
        "...KLLPSSPPPK...",
        "..KLLPPSSPPPSK..",
        ".KDDDDDDDDDDDDK.",
        ".KLLPPPSSPPPSSK.",
        "..KLPPPSSPPPSK..",
        "...KLPPSSPPSK...",
        "....KLPSSPSK....",
        ".....KPSSPK.....",
        "......KSSK......",
        ".......KK.......",
        "................",
        "................",
        "................",
    ],
    // Key
    &[
        "................",
        "................",
        "................",
        "..KKKK..........",
        ".KPPPPK.........",
        "KPPKKPPK........",
        "KPK..KPKKKKKKKK.",
        "KPK..KPPPPPPPPPK",
        "KPPKKPPKKKKKPKPK",
        ".KPPPPK....KPKPK",
        "..KKKK.....KKKKK",
        "................",
        "................",
        "................",
        "................",
        "................",
    ],
    // Shield
    &[
        "................",
        ".KKKKKKKKKKKKKK.",
        ".KPPPPPPSSSSSSK.",
        ".KPLPPPPSSSSSSK.",
        ".KPLPPPPSSSSSSK.",
        ".KPPPPPPSSSSSSK.",
        ".KPPPPPPSSSSSSK.",
        ".KSSSSSSPPPPPPK.",
        ".KSSSSSSPPPPPPK.",
        "..KSSSSSPPPPPK..",
        "..KSSSSSPPPPPK..",
        "...KSSSSPPPPK...",
        "....KSSSPPPK....",
        ".....KSSPPK.....",
        "......KKKK......",
        "................",
    ],
    // Slime
    &[
        "................",
        "................",
        "................",
        "................",
        "......KKKK......",
        "....KKPPPPKK....",
        "...KPPPPPPPPK...",
        "..KPLLPPPPPPPK..",
        "..KPLPPPPPPPPK..",
        ".KPPPDPPPPDPPPK.",
        ".KPPPDPPPPDPPPK.",
        ".KPPPPDDDDPPPPK.",
        "KPPPPPPPPPPPPSPK",
        "KPPPPPPPPPPPSSPK",
        ".KKKKKKKKKKKKKK.",
        "................",
    ],
    // Chest
    &[
        "................",
        "................",
        "..KKKKKKKKKKKK..",
        ".KSSSSSSSSSSSSK.",
        ".KSPPPPPPPPPPSK.",
        ".KSPPPPPPPPPPSK.",
        ".KDDDDDDDDDDDDK.",
        ".KSPPPPKKPPPPSK.",
        ".KSPPPKLLKPPPSK.",
        ".KSPPPKLDKPPPSK.",
        ".KSPPPPKKPPPPSK.",
        ".KSPPPPPPPPPPSK.",
        ".KSSSSSSSSSSSSK.",
        ".KKKKKKKKKKKKKK.",
        "................",
        "................",
    ],
    // Bomb
    &[
        "............S...",
        "..........S.L.S.",
        "...........LSL..",
        "..........KS.S..",
        ".........K......",
        "......KKKK......",
        "....KKPPPPKK....",
        "...KPPPPPPPPK...",
        "..KPLLPPPPPPPK..",
        "..KPLPPPPPPPPK..",
        ".KPPPPPPPPPPPPK.",
        ".KPPPPPPPPPPPPK.",
        ".KPPPPPPPPPPPSK.",
        "..KPPPPPPPPPSK..",
        "...KPPPPPPSSK...",
        "....KKKKKKKK....",
    ],
];
