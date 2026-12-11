//! Google's Material Icons (Apache License 2.0), drawn from the official icon fonts.
//! Five styles: Filled, Outlined, Rounded, Sharp and Two tone.

use crate::motifs::{Ink, Pen};
use std::collections::HashMap;
use std::sync::OnceLock;
use tiny_skia::{Path, PathBuilder};
use ttf_parser::colr::{ClipBox, CompositeMode, Paint, Painter};
use ttf_parser::{Face, GlyphId, OutlineBuilder, RgbaColor};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum MStyle {
    Filled,
    Outlined,
    Rounded,
    Sharp,
    TwoTone,
}

impl MStyle {
    pub const ALL: [MStyle; 5] = [MStyle::Filled, MStyle::Outlined, MStyle::Rounded, MStyle::Sharp, MStyle::TwoTone];

    pub fn name(self) -> &'static str {
        match self {
            MStyle::Filled => "Filled",
            MStyle::Outlined => "Outlined",
            MStyle::Rounded => "Rounded",
            MStyle::Sharp => "Sharp",
            MStyle::TwoTone => "Two tone",
        }
    }

    fn index(self) -> usize {
        self as usize
    }
}

const FONTS: [&[u8]; 5] = [
    include_bytes!("../assets/material-icons/MaterialIcons-Regular.ttf"),
    include_bytes!("../assets/material-icons/MaterialIconsOutlined-Regular.otf"),
    include_bytes!("../assets/material-icons/MaterialIconsRound-Regular.otf"),
    include_bytes!("../assets/material-icons/MaterialIconsSharp-Regular.otf"),
    include_bytes!("../assets/material-icons/MaterialIconsTwoTone-Regular.otf"),
];

const CODEPOINTS: [&str; 5] = [
    include_str!("../assets/material-icons/MaterialIcons-Regular.codepoints"),
    include_str!("../assets/material-icons/MaterialIconsOutlined-Regular.codepoints"),
    include_str!("../assets/material-icons/MaterialIconsRound-Regular.codepoints"),
    include_str!("../assets/material-icons/MaterialIconsSharp-Regular.codepoints"),
    include_str!("../assets/material-icons/MaterialIconsTwoTone-Regular.codepoints"),
];

/// name \t popularity \t category \t tags (from Google Fonts' icon list).
const META: &str = include_str!("../assets/material-icons/meta.tsv");

pub const LICENSE_NOTE: &str = "Material Icons by Google, Apache License 2.0";

pub struct Icon {
    pub name: &'static str,
    pub label: String,
    pub category: usize,
    pub popularity: u32,
    search: String,
    /// Codepoint per style (0 = not in that style).
    cps: [u32; 5],
}

impl Icon {
    pub fn has(&self, style: MStyle) -> bool {
        self.cps[style.index()] != 0
    }

    /// Every search word must appear in the name or the tags.
    pub fn matches(&self, query: &str) -> bool {
        query.split_whitespace().all(|w| self.search.contains(&w.to_lowercase()))
    }
}

pub struct Catalog {
    pub icons: Vec<Icon>,
    pub categories: Vec<String>,
    faces: Vec<Option<Face<'static>>>,
}

fn label(name: &str) -> String {
    name.split('_')
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn category_label(c: &str) -> String {
    match c {
        "av" => "Audio & video".to_string(),
        "ui" => "User interface".to_string(),
        "" => "Other".to_string(),
        other => label(other),
    }
}

fn build() -> Catalog {
    let mut meta: HashMap<&str, (u32, &str, &str)> = HashMap::new();
    for line in META.lines() {
        let mut parts = line.trim_start_matches('\u{feff}').split('\t');
        let (Some(name), Some(pop)) = (parts.next(), parts.next()) else { continue };
        let cat = parts.next().unwrap_or("Other");
        let tags = parts.next().unwrap_or("");
        meta.insert(name, (pop.trim().parse().unwrap_or(0), cat, tags));
    }

    let mut index: HashMap<&'static str, usize> = HashMap::new();
    let mut icons: Vec<Icon> = Vec::new();
    let mut cats: Vec<String> = Vec::new();
    let mut cat_index: HashMap<String, usize> = HashMap::new();
    for (si, text) in CODEPOINTS.iter().enumerate() {
        for line in text.lines() {
            let mut parts = line.split_whitespace();
            let (Some(name), Some(hex)) = (parts.next(), parts.next()) else { continue };
            let Ok(cp) = u32::from_str_radix(hex, 16) else { continue };
            let i = *index.entry(name).or_insert_with(|| {
                let (pop, cat, tags) = meta.get(name).copied().unwrap_or((0, "", ""));
                let cat = category_label(cat);
                let ci = *cat_index.entry(cat.clone()).or_insert_with(|| {
                    cats.push(cat.clone());
                    cats.len() - 1
                });
                icons.push(Icon {
                    name,
                    label: label(name),
                    category: ci,
                    popularity: pop,
                    search: format!("{} {}", name.replace('_', " "), tags.replace(',', " ")).to_lowercase(),
                    cps: [0; 5],
                });
                icons.len() - 1
            });
            if icons[i].cps[si] == 0 {
                icons[i].cps[si] = cp;
            }
        }
    }
    // Most-used icons first, like Google's own icon site.
    icons.sort_by(|a, b| b.popularity.cmp(&a.popularity).then(a.name.cmp(b.name)));
    // Categories alphabetically, with the icons pointing at the new order.
    let mut order: Vec<usize> = (0..cats.len()).collect();
    order.sort_by(|a, b| cats[*a].to_lowercase().cmp(&cats[*b].to_lowercase()));
    let mut remap = vec![0usize; cats.len()];
    for (new, old) in order.iter().enumerate() {
        remap[*old] = new;
    }
    for ic in &mut icons {
        ic.category = remap[ic.category];
    }
    let categories = order.iter().map(|i| cats[*i].clone()).collect();
    let faces = FONTS.iter().map(|b| Face::parse(b, 0).ok()).collect();
    Catalog { icons, categories, faces }
}

pub fn catalog() -> &'static Catalog {
    static CAT: OnceLock<Catalog> = OnceLock::new();
    CAT.get_or_init(build)
}

pub fn count() -> usize {
    catalog().icons.len()
}

pub fn name(idx: usize) -> &'static str {
    let c = catalog();
    if c.icons.is_empty() {
        return "Icon";
    }
    &c.icons[idx % c.icons.len()].label
}

/// Indices of the icons that look best in random picks (the most used ones).
pub fn popular(n: usize) -> Vec<usize> {
    (0..count().min(n)).collect()
}

struct Builder {
    b: PathBuilder,
    k: f32,
    cx: f32,
    cy: f32,
}

impl Builder {
    fn p(&self, x: f32, y: f32) -> (f32, f32) {
        (50.0 + (x - self.cx) * self.k, 50.0 - (y - self.cy) * self.k)
    }
}

impl OutlineBuilder for Builder {
    fn move_to(&mut self, x: f32, y: f32) {
        let (x, y) = self.p(x, y);
        self.b.move_to(x, y);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let (x, y) = self.p(x, y);
        self.b.line_to(x, y);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (x1, y1) = self.p(x1, y1);
        let (x, y) = self.p(x, y);
        self.b.quad_to(x1, y1, x, y);
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (x1, y1) = self.p(x1, y1);
        let (x2, y2) = self.p(x2, y2);
        let (x, y) = self.p(x, y);
        self.b.cubic_to(x1, y1, x2, y2, x, y);
    }
    fn close(&mut self) {
        self.b.close();
    }
}

/// Collects each closed contour as its own path (for the two-tone layers).
struct Contours {
    cur: Builder,
    done: Vec<Path>,
}

impl OutlineBuilder for Contours {
    fn move_to(&mut self, x: f32, y: f32) {
        self.cur.move_to(x, y);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.cur.line_to(x, y);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.cur.quad_to(x1, y1, x, y);
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.cur.curve_to(x1, y1, x2, y2, x, y);
    }
    fn close(&mut self) {
        self.cur.close();
        let b = std::mem::replace(&mut self.cur.b, PathBuilder::new());
        if let Some(p) = b.finish() {
            self.done.push(p);
        }
    }
}

/// The icons sit on a 24-unit grid with 2 units of padding; scale so the drawing
/// area fills the 100 x 100 motif box like the built-in drawings.
const FILL: f32 = 24.0 / 20.0;

fn face_and_glyph(style: MStyle, idx: usize) -> Option<(&'static Face<'static>, ttf_parser::GlyphId, f32, f32, f32)> {
    let c = catalog();
    if c.icons.is_empty() {
        return None;
    }
    let icon = &c.icons[idx % c.icons.len()];
    // Fall back to the filled style when an icon doesn't exist in the chosen one.
    let si = if icon.has(style) { style.index() } else { MStyle::ALL.iter().position(|s| icon.has(*s))? };
    let face = c.faces[si].as_ref()?;
    let ch = char::from_u32(icon.cps[si])?;
    let gid = face.glyph_index(ch)?;
    let upm = face.units_per_em() as f32;
    let adv = face.glyph_hor_advance(gid).map(|a| a as f32).filter(|a| *a > 0.0).unwrap_or(upm);
    let (asc, desc) = (face.ascender() as f32, face.descender() as f32);
    let cy = if (asc - desc - upm).abs() <= upm * 0.02 { (asc + desc) / 2.0 } else { upm / 2.0 };
    Some((face, gid, 100.0 * FILL / upm, adv / 2.0, cy))
}

pub fn draw(style: MStyle, idx: usize, pen: &mut Pen) {
    let Some((face, gid, k, cx, cy)) = face_and_glyph(style, idx) else { return };
    if face.is_color_glyph(gid) {
        // Two tone: the font paints a light layer under the outline. In full colour the
        // light layer takes the accent colour; in one colour it is see-through, as Google draws it.
        let mut layers = Layers { cur: None, out: Vec::new() };
        face.paint_color_glyph(gid, 0, FOREGROUND, &mut layers);
        // Solid layers are the outline; see-through ones are the light tone. Tones go underneath.
        let solid = |c: &RgbaColor| *c == FOREGROUND || c.alpha >= 250;
        layers.out.sort_by_key(|(_, c)| solid(c));
        for (g, color) in layers.out {
            let mut b = Builder { b: PathBuilder::new(), k, cx, cy };
            face.outline_glyph(g, &mut b);
            let path = b.b.finish();
            if solid(&color) {
                pen.fill(path, Ink::P);
            } else if pen.layered() {
                pen.fill(path, Ink::S);
            } else {
                let a = color.alpha as f32 / 255.0;
                pen.fill_alpha(path, Ink::P, if a < 0.99 { a } else { 0.3 });
            }
        }
        return;
    }
    let mut b = Builder { b: PathBuilder::new(), k, cx, cy };
    face.outline_glyph(gid, &mut b);
    pen.fill(b.b.finish(), Ink::P);
}

/// Stand-in for "the text colour" so the main layer can be told apart from the light one.
const FOREGROUND: RgbaColor = RgbaColor { red: 1, green: 2, blue: 3, alpha: 255 };

/// Records the colour layers of a two-tone glyph.
struct Layers {
    cur: Option<GlyphId>,
    out: Vec<(GlyphId, RgbaColor)>,
}

impl<'a> Painter<'a> for Layers {
    fn outline_glyph(&mut self, glyph_id: GlyphId) {
        self.cur = Some(glyph_id);
    }
    fn paint(&mut self, paint: Paint<'a>) {
        if let (Some(g), Paint::Solid(c)) = (self.cur, paint) {
            self.out.push((g, c));
        }
    }
    fn push_clip(&mut self) {}
    fn push_clip_box(&mut self, _: ClipBox) {}
    fn pop_clip(&mut self) {}
    fn push_layer(&mut self, _: CompositeMode) {}
    fn pop_layer(&mut self) {}
    fn push_transform(&mut self, _: ttf_parser::Transform) {}
    fn pop_transform(&mut self) {}
}

// ------------------------------------------------------------------ developer aids

/// `--font-info`: measurements of the five fonts.
pub fn font_info() -> String {
    let mut out = String::new();
    let c = catalog();
    out += &format!("icons: {}  categories: {:?}\n", c.icons.len(), c.categories);
    for (i, s) in MStyle::ALL.iter().enumerate() {
        let have = c.icons.iter().filter(|ic| ic.has(*s)).count();
        match &c.faces[i] {
            None => out += &format!("{}: font failed to load\n", s.name()),
            Some(f) => {
                let t = f.tables();
                out += &format!(
                    "{}: upm={} asc={} desc={} glyphs={} glyf={} cff={} colr={} icons={}\n",
                    s.name(),
                    f.units_per_em(),
                    f.ascender(),
                    f.descender(),
                    f.number_of_glyphs(),
                    t.glyf.is_some(),
                    t.cff.is_some(),
                    t.colr.is_some(),
                    have
                );
                for name in ["home", "favorite", "settings", "lightbulb"] {
                    if let Some(ic) = c.icons.iter().find(|ic| ic.name == name) {
                        if let Some(ch) = char::from_u32(ic.cps[i]) {
                            if let Some(g) = f.glyph_index(ch) {
                                let mut cnt = Contours { cur: Builder { b: PathBuilder::new(), k: 1.0, cx: 0.0, cy: 0.0 }, done: Vec::new() };
                                let bb = f.outline_glyph(g, &mut cnt);
                                let mut layers = Layers { cur: None, out: Vec::new() };
                                f.paint_color_glyph(g, 0, FOREGROUND, &mut layers);
                                out += &format!(
                                    "   {name}: cp={:x} gid={} adv={:?} bbox={:?} contours={} layers={:?}\n",
                                    ic.cps[i],
                                    g.0,
                                    f.glyph_hor_advance(g),
                                    bb,
                                    cnt.done.len(),
                                    layers.out
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    out
}

/// Tiny JSON reader for `--import-icon-meta` (only what Google's icon list needs).
#[derive(Debug)]
enum J {
    Null,
    Bool,
    Num(f64),
    Str(String),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
}

impl J {
    fn get(&self, key: &str) -> Option<&J> {
        match self {
            J::Obj(v) => v.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
}

struct Reader<'a> {
    s: &'a [u8],
    i: usize,
}

impl<'a> Reader<'a> {
    fn ws(&mut self) {
        while self.i < self.s.len() && self.s[self.i].is_ascii_whitespace() {
            self.i += 1;
        }
    }

    fn string(&mut self) -> Option<String> {
        if self.s.get(self.i) != Some(&b'"') {
            return None;
        }
        self.i += 1;
        let mut out: Vec<u8> = Vec::new();
        while self.i < self.s.len() {
            let c = self.s[self.i];
            self.i += 1;
            match c {
                b'"' => return Some(String::from_utf8_lossy(&out).into_owned()),
                b'\\' => {
                    let e = *self.s.get(self.i)?;
                    self.i += 1;
                    match e {
                        b'n' => out.push(b'\n'),
                        b't' => out.push(b'\t'),
                        b'r' => out.push(b'\r'),
                        b'b' | b'f' => out.push(b' '),
                        b'u' => {
                            let hex = std::str::from_utf8(self.s.get(self.i..self.i + 4)?).ok()?;
                            self.i += 4;
                            let v = u32::from_str_radix(hex, 16).ok()?;
                            let ch = char::from_u32(v).unwrap_or(' ');
                            let mut buf = [0u8; 4];
                            out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
                        }
                        other => out.push(other),
                    }
                }
                _ => out.push(c),
            }
        }
        None
    }

    fn value(&mut self) -> Option<J> {
        self.ws();
        match *self.s.get(self.i)? {
            b'{' => {
                self.i += 1;
                let mut v = Vec::new();
                loop {
                    self.ws();
                    if self.s.get(self.i) == Some(&b'}') {
                        self.i += 1;
                        return Some(J::Obj(v));
                    }
                    let k = self.string()?;
                    self.ws();
                    if self.s.get(self.i) != Some(&b':') {
                        return None;
                    }
                    self.i += 1;
                    let val = self.value()?;
                    v.push((k, val));
                    self.ws();
                    if self.s.get(self.i) == Some(&b',') {
                        self.i += 1;
                    }
                }
            }
            b'[' => {
                self.i += 1;
                let mut v = Vec::new();
                loop {
                    self.ws();
                    if self.s.get(self.i) == Some(&b']') {
                        self.i += 1;
                        return Some(J::Arr(v));
                    }
                    v.push(self.value()?);
                    self.ws();
                    if self.s.get(self.i) == Some(&b',') {
                        self.i += 1;
                    }
                }
            }
            b'"' => self.string().map(J::Str),
            b't' => {
                self.i += 4;
                Some(J::Bool)
            }
            b'f' => {
                self.i += 5;
                Some(J::Bool)
            }
            b'n' => {
                self.i += 4;
                Some(J::Null)
            }
            _ => {
                let start = self.i;
                while self.i < self.s.len() && matches!(self.s[self.i], b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9') {
                    self.i += 1;
                }
                std::str::from_utf8(&self.s[start..self.i]).ok()?.parse().ok().map(J::Num)
            }
        }
    }
}

/// `--import-icon-meta <google icons json> <out.tsv>`: keep the name, popularity,
/// first category and the first tags of every icon these fonts contain.
pub fn import_meta(json: &str, out: &str) -> Result<String, String> {
    let bytes = std::fs::read(json).map_err(|e| e.to_string())?;
    let start = bytes.iter().position(|b| *b == b'{').ok_or("no JSON object found")?;
    let mut r = Reader { s: &bytes[start..], i: 0 };
    let root = r.value().ok_or("could not read the JSON")?;
    let Some(J::Arr(list)) = root.get("icons") else { return Err("no icons list".into()) };
    let mut wanted: std::collections::HashSet<&str> = std::collections::HashSet::new();
    for text in CODEPOINTS {
        for line in text.lines() {
            if let Some(n) = line.split_whitespace().next() {
                wanted.insert(n);
            }
        }
    }
    let clean = |s: &str| s.replace(['\t', '\n', '\r', ','], " ").trim().to_string();
    let mut text = String::new();
    let mut kept = 0;
    for ic in list {
        let Some(J::Str(name)) = ic.get("name") else { continue };
        if !wanted.contains(name.as_str()) {
            continue;
        }
        // The list covers several icon sets; keep the entry made for the Material Icons fonts.
        if let Some(J::Arr(v)) = ic.get("unsupported_families") {
            if v.iter().any(|f| matches!(f, J::Str(s) if s == "Material Icons")) {
                continue;
            }
        }
        let pop = match ic.get("popularity") {
            Some(J::Num(n)) => *n as u64,
            _ => 0,
        };
        let cat = match ic.get("categories") {
            Some(J::Arr(v)) => v.iter().find_map(|c| if let J::Str(s) = c { Some(clean(s)) } else { None }).unwrap_or_default(),
            _ => String::new(),
        };
        let tags: Vec<String> = match ic.get("tags") {
            Some(J::Arr(v)) => v.iter().filter_map(|t| if let J::Str(s) = t { Some(clean(s).to_lowercase()) } else { None }).take(14).collect(),
            _ => Vec::new(),
        };
        text += &format!("{}\t{}\t{}\t{}\n", name, pop, cat, tags.join(","));
        kept += 1;
    }
    std::fs::write(out, text).map_err(|e| e.to_string())?;
    Ok(format!("kept {kept} of {} icons (fonts name {})", list.len(), wanted.len()))
}
