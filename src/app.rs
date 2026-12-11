//! The window: generator on the left, canvas in the middle, editor on the right.

use crate::model::*;
use crate::{export, gen, material, motifs, render};
use std::collections::HashMap;
use eframe::egui::{
    self, pos2, vec2, Align2, Button, Color32, ComboBox, FontId, Frame, Margin, Rect, RichText,
    ScrollArea, Sense, Slider, Stroke, StrokeKind, TextureHandle, TextureOptions,
};
use std::path::PathBuf;

const ACCENT: Color32 = Color32::from_rgb(124, 92, 255);
const ACCENT_SOFT: Color32 = Color32::from_rgb(76, 62, 150);
const BG: Color32 = Color32::from_rgb(19, 21, 27);
const PANEL: Color32 = Color32::from_rgb(27, 30, 38);
const CARD: Color32 = Color32::from_rgb(36, 40, 51);
const CARD_HOVER: Color32 = Color32::from_rgb(52, 57, 72);
const MUTED: Color32 = Color32::from_rgb(140, 148, 170);
const TEXT: Color32 = Color32::from_rgb(228, 232, 242);

const ICO_SIZES: [u32; 7] = [16, 24, 32, 48, 64, 128, 256];
const PNG_SIZES: [u32; 9] = [16, 24, 32, 48, 64, 128, 256, 512, 1024];
const PREVIEW_SIZES: [u32; 6] = [16, 24, 32, 48, 64, 128];
const GRID_SIZES: [usize; 5] = [16, 24, 32, 48, 64];
const BATCH: usize = 12;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Symbol,
    Background,
    Effects,
    Pixels,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tool {
    Pencil,
    Eraser,
    Hole,
    Fill,
    Pick,
}

fn st(width: f32, color: Color32) -> Stroke {
    Stroke::new(width, color)
}

fn c32(c: Rgb) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

fn to_image(pm: &tiny_skia::Pixmap) -> egui::ColorImage {
    egui::ColorImage::from_rgba_premultiplied([pm.width() as usize, pm.height() as usize], pm.data())
}

fn full_uv() -> Rect {
    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0))
}

fn section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(10.0);
    ui.label(RichText::new(title).size(11.5).strong().color(MUTED));
    ui.add_space(2.0);
}

fn pct(v: f64, _: std::ops::RangeInclusive<usize>) -> String {
    format!("{:.0}%", v * 100.0)
}

fn parse_pct(s: &str) -> Option<f64> {
    s.trim().trim_end_matches('%').trim().parse::<f64>().ok().map(|v| v / 100.0)
}

fn pct_slider(ui: &mut egui::Ui, label: &str, v: &mut f32, range: std::ops::RangeInclusive<f32>) {
    ui.label(label);
    ui.add(Slider::new(v, range).custom_formatter(pct).custom_parser(parse_pct));
    ui.end_row();
}

fn color_cell(ui: &mut egui::Ui, label: &str, c: &mut Rgb) {
    ui.horizontal(|ui| {
        ui.color_edit_button_srgb(c);
        ui.label(label);
    });
}

fn line_cells(a: (i32, i32), b: (i32, i32)) -> Vec<(i32, i32)> {
    let (mut x0, mut y0) = a;
    let (x1, y1) = b;
    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    let mut out = Vec::new();
    loop {
        out.push((x0, y0));
        if x0 == x1 && y0 == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
    }
    out
}

/// The app's own window icon, drawn by the generator itself.
pub fn window_icon() -> egui::IconData {
    let spec = app_icon_spec();
    let pm = render::render(&spec, 64);
    egui::IconData { rgba: render::to_rgba(&pm), width: 64, height: 64 }
}

/// Every motif of every theme, full colour and one colour, as one PNG.
pub fn contact_sheet() -> Vec<u8> {
    let cell = 128usize;
    let cols = 10usize;
    // Two rows per drawn theme; Material Icons get one row per style (Two tone twice).
    let mut jobs: Vec<(Theme, usize, MStyle)> = Vec::new();
    for theme in Theme::ALL {
        if theme == Theme::Material {
            for (i, st) in MStyle::ALL.iter().enumerate() {
                jobs.push((theme, 0, *st));
                if i == MStyle::ALL.len() - 1 {
                    jobs.push((theme, 1, *st));
                }
            }
        } else {
            jobs.push((theme, 0, MStyle::Filled));
            jobs.push((theme, 1, MStyle::Filled));
        }
    }
    let rows = jobs.len();
    let (w, h) = (cell * cols, cell * rows);
    let mut out = vec![0u8; w * h * 4];
    for (row, (theme, style, mstyle)) in jobs.into_iter().enumerate() {
        let pal = gen::palettes(theme)[if theme == Theme::Material { 1 } else { 0 }];
        {
            for m in 0..motifs::count(theme).min(cols) {
                let mut s = IconSpec { theme, motif: m, mstyle, shadow: 0.0, bg_shape: BgShape::Rounded, ..Default::default() };
                pal.apply(&mut s);
                if style == 1 {
                    s.style = SymbolStyle::Glyph;
                    s.primary = pal.highlight;
                    gen::fix_contrast(&mut s);
                }
                let rgba = render::to_rgba(&render::render(&s, cell as u32));
                let (ox, oy) = (m * cell, row * cell);
                for y in 0..cell {
                    let src = &rgba[y * cell * 4..(y + 1) * cell * 4];
                    let dst = ((oy + y) * w + ox) * 4;
                    out[dst..dst + cell * 4].copy_from_slice(src);
                }
            }
        }
    }
    export::png_bytes(&out, w as u32, h as u32).unwrap_or_default()
}

fn app_icon_spec() -> IconSpec {
    IconSpec {
        theme: Theme::Abstract,
        motif: 4,
        bg_shape: BgShape::Squircle,
        fill: FillKind::Linear,
        bg1: [124, 92, 255],
        bg2: [225, 0, 255],
        bg_angle: 135.0,
        primary: [255, 255, 255],
        secondary: [254, 228, 64],
        detail: [16, 0, 43],
        highlight: [255, 255, 255],
        scale: 0.7,
        ..Default::default()
    }
}

pub struct IconApp {
    doc: IconSpec,
    committed: IconSpec,
    undo: Vec<IconSpec>,
    redo: Vec<IconSpec>,
    rng: fastrand::Rng,

    gen_theme: Option<Theme>,
    generated: Vec<IconSpec>,
    gen_tex: Vec<TextureHandle>,
    picked: Option<usize>,

    tab: Tab,
    preview: Option<(TextureHandle, IconSpec, u32)>,
    preview_rgba: Vec<u8>,
    preview_px: u32,
    small: Vec<TextureHandle>,
    small_key: Option<IconSpec>,
    motif_tex: Vec<TextureHandle>,
    motif_key: Option<(Theme, SymbolStyle, [Rgb; 4], bool)>,

    // Material Icons picker
    mi_query: String,
    mi_category: Option<usize>,
    mi_list: Vec<usize>,
    mi_list_key: Option<(String, Option<usize>)>,
    mi_tex: HashMap<usize, TextureHandle>,
    mi_tex_key: Option<(MStyle, SymbolStyle, [Rgb; 4])>,

    tool: Tool,
    paint: Rgb,
    mirror: bool,
    grid: bool,
    last_cell: Option<(i32, i32)>,

    png_size: u32,
    ico_pick: [bool; 7],
    stem: String,
    status: String,

    shot: Option<PathBuf>,
    frames: u32,
    shot_asked: bool,
}

impl IconApp {
    pub fn new(cc: &eframe::CreationContext<'_>, shot: Option<PathBuf>) -> Self {
        setup_style(&cc.egui_ctx);
        let seed = if shot.is_some() {
            7
        } else {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(7)
        };
        let mut app = Self {
            doc: IconSpec::default(),
            committed: IconSpec::default(),
            undo: Vec::new(),
            redo: Vec::new(),
            rng: fastrand::Rng::with_seed(seed),
            gen_theme: None,
            generated: Vec::new(),
            gen_tex: Vec::new(),
            picked: None,
            tab: Tab::Symbol,
            preview: None,
            preview_rgba: Vec::new(),
            preview_px: 0,
            small: Vec::new(),
            small_key: None,
            motif_tex: Vec::new(),
            motif_key: None,
            mi_query: String::new(),
            mi_category: None,
            mi_list: Vec::new(),
            mi_list_key: None,
            mi_tex: HashMap::new(),
            mi_tex_key: None,
            tool: Tool::Pencil,
            paint: [228, 59, 68],
            mirror: false,
            grid: true,
            last_cell: None,
            png_size: 256,
            ico_pick: [true, true, true, true, true, true, true],
            stem: "my-icon".to_string(),
            status: "Pick an icon on the left, then fine-tune it on the right.".to_string(),
            shot,
            frames: 0,
            shot_asked: false,
        };
        app.regenerate(&cc.egui_ctx);
        if let Some(first) = app.generated.first() {
            app.doc = first.clone();
            app.committed = first.clone();
            app.picked = Some(0);
        }
        app
    }

    /// Open a tab by name (used for checking the screens).
    pub fn open_tab(&mut self, name: &str) {
        self.tab = match name.to_ascii_lowercase().as_str() {
            "background" => Tab::Background,
            "effects" => Tab::Effects,
            "pixels" => {
                // Show the painting tools with a little drawing in progress.
                self.doc.pixels = PixelLayer::new(16);
                for (x, y) in [(2, 2), (3, 2), (2, 3), (13, 2), (12, 2), (13, 3), (2, 13), (2, 12), (3, 13), (13, 13), (12, 13), (13, 12)] {
                    self.doc.pixels.set(x, y, Some([255, 255, 255, 255]));
                }
                self.committed = self.doc.clone();
                Tab::Pixels
            }
            "material" => {
                // Show the Material Icons picker with a two-tone icon open.
                let mut s = gen::random_icon(&mut self.rng, Theme::Material, 2);
                s.mstyle = MStyle::TwoTone;
                s.style = SymbolStyle::Color;
                gen::palettes(Theme::Material)[0].apply(&mut s);
                s.bg_shape = BgShape::Squircle;
                s.scale = 0.66;
                s.rotation = 0.0;
                s.offset = [0.0, 0.0];
                s.flip = false;
                self.doc = s.clone();
                self.committed = s;
                Tab::Symbol
            }
            _ => Tab::Symbol,
        };
    }

    fn regenerate(&mut self, ctx: &egui::Context) {
        self.generated = gen::batch(&mut self.rng, self.gen_theme, BATCH);
        self.gen_tex = self
            .generated
            .iter()
            .enumerate()
            .map(|(i, s)| ctx.load_texture(format!("gen-{i}"), to_image(&render::render(s, 128)), TextureOptions::LINEAR))
            .collect();
        self.picked = None;
    }

    fn do_undo(&mut self) {
        if self.doc != self.committed {
            self.redo.push(self.doc.clone());
            self.doc = self.committed.clone();
            return;
        }
        if let Some(prev) = self.undo.pop() {
            self.redo.push(self.doc.clone());
            self.doc = prev.clone();
            self.committed = prev;
        }
    }

    fn do_redo(&mut self) {
        if let Some(next) = self.redo.pop() {
            self.undo.push(self.committed.clone());
            self.doc = next.clone();
            self.committed = next;
        }
    }

    fn surprise(&mut self) {
        let theme = self.gen_theme.unwrap_or(Theme::ALL[self.rng.usize(..Theme::ALL.len())]);
        let motif = gen::random_motif(&mut self.rng, theme);
        self.doc = gen::random_icon(&mut self.rng, theme, motif);
        self.picked = None;
        self.status = format!("A random {} icon. Change anything you like.", theme.name());
    }

    fn safe_stem(&self) -> String {
        let s: String = self
            .stem
            .chars()
            .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' || c == ' ' { c } else { '-' })
            .collect();
        let s = s.trim().to_string();
        if s.is_empty() { "icon".to_string() } else { s }
    }

    fn ico_sizes(&self) -> Vec<u32> {
        ICO_SIZES.iter().zip(self.ico_pick.iter()).filter(|(_, on)| **on).map(|(s, _)| *s).collect()
    }

    fn save_png(&mut self) {
        let size = self.png_size;
        let name = format!("{}-{}.png", self.safe_stem(), size);
        if let Some(mut path) = rfd::FileDialog::new().add_filter("PNG image", &["png"]).set_file_name(name).save_file() {
            if path.extension().is_none() {
                path.set_extension("png");
            }
            self.status = match export::write_png(&path, &self.doc, size) {
                Ok(()) => format!("Saved {} ({size} x {size} px).", path.display()),
                Err(e) => format!("Could not save the PNG: {e}"),
            };
        }
    }

    fn save_png_set(&mut self) {
        if let Some(dir) = rfd::FileDialog::new().set_title("Choose a folder for the PNG files").pick_folder() {
            let stem = self.safe_stem();
            let mut done = 0;
            let mut err = None;
            for s in PNG_SIZES {
                match export::write_png(&dir.join(format!("{stem}-{s}.png")), &self.doc, s) {
                    Ok(()) => done += 1,
                    Err(e) => err = Some(e),
                }
            }
            self.status = match err {
                None => format!("Saved {done} PNG files (16 to 1024 px) in {}.", dir.display()),
                Some(e) => format!("Saved {done} files, but one failed: {e}"),
            };
        }
    }

    fn save_ico(&mut self) {
        let sizes = self.ico_sizes();
        if sizes.is_empty() {
            self.status = "Turn on at least one ICO size first.".to_string();
            return;
        }
        let name = format!("{}.ico", self.safe_stem());
        if let Some(mut path) = rfd::FileDialog::new().add_filter("Windows icon", &["ico"]).set_file_name(name).save_file() {
            if path.extension().is_none() {
                path.set_extension("ico");
            }
            self.status = match export::write_ico(&path, &self.doc, &sizes) {
                Ok(()) => format!(
                    "Saved {} with {} sizes ({}).",
                    path.display(),
                    sizes.len(),
                    sizes.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(", ")
                ),
                Err(e) => format!("Could not save the ICO: {e}"),
            };
        }
    }

    fn bake_to_pixels(&mut self) {
        let g = self.doc.pixels.size;
        let pm = render::render(&self.doc, g as u32);
        let rgba = render::to_rgba(&pm);
        let mut layer = PixelLayer::new(g);
        for i in 0..g * g {
            if rgba[i * 4 + 3] >= 128 {
                layer.cells[i] = Some([rgba[i * 4], rgba[i * 4 + 1], rgba[i * 4 + 2], 255]);
            }
        }
        let d = &mut self.doc;
        d.pixels = layer;
        d.show_symbol = false;
        d.bg_shape = BgShape::None;
        d.shadow = 0.0;
        d.long_shadow = 0.0;
        d.outline = 0.0;
        d.border = 0.0;
        d.gloss = false;
        d.pixelate = 0;
        self.status = format!("The icon is now a {g} x {g} pixel drawing. Paint over it freely.");
    }

    // ------------------------------------------------------------ textures

    fn ensure_preview(&mut self, ctx: &egui::Context, px: u32) {
        if let Some((_, spec, p)) = &self.preview {
            if *p == px && *spec == self.doc {
                return;
            }
        }
        let pm = render::render(&self.doc, px);
        let img = to_image(&pm);
        self.preview_rgba = pm.data().to_vec();
        self.preview_px = px;
        match &mut self.preview {
            Some((tex, spec, p)) => {
                tex.set(img, TextureOptions::LINEAR);
                *spec = self.doc.clone();
                *p = px;
            }
            None => {
                let tex = ctx.load_texture("preview", img, TextureOptions::LINEAR);
                self.preview = Some((tex, self.doc.clone(), px));
            }
        }
    }

    fn ensure_small(&mut self, ctx: &egui::Context) {
        if self.small_key.as_ref() == Some(&self.doc) && self.small.len() == PREVIEW_SIZES.len() {
            return;
        }
        let imgs: Vec<egui::ColorImage> = PREVIEW_SIZES.iter().map(|s| to_image(&render::render(&self.doc, *s))).collect();
        if self.small.len() == imgs.len() {
            for (tex, img) in self.small.iter_mut().zip(imgs) {
                tex.set(img, TextureOptions::NEAREST);
            }
        } else {
            self.small = imgs
                .into_iter()
                .enumerate()
                .map(|(i, img)| ctx.load_texture(format!("small-{i}"), img, TextureOptions::NEAREST))
                .collect();
        }
        self.small_key = Some(self.doc.clone());
    }

    fn ensure_motifs(&mut self, ctx: &egui::Context) {
        let d = &self.doc;
        let key = (d.theme, d.style, [d.primary, d.secondary, d.detail, d.highlight], d.show_symbol);
        if self.motif_key.as_ref() == Some(&key) {
            return;
        }
        self.motif_tex = (0..motifs::count(d.theme))
            .map(|i| ctx.load_texture(format!("motif-{i}"), to_image(&render::render_motif(d, d.theme, i, 72)), TextureOptions::LINEAR))
            .collect();
        self.motif_key = Some(key);
    }

    fn ensure_mi_list(&mut self) {
        let key = (self.mi_query.trim().to_lowercase(), self.mi_category);
        if self.mi_list_key.as_ref() == Some(&key) {
            return;
        }
        let cat = material::catalog();
        self.mi_list = cat
            .icons
            .iter()
            .enumerate()
            .filter(|(_, ic)| key.1.is_none_or(|c| ic.category == c) && (key.0.is_empty() || ic.matches(&key.0)))
            .map(|(i, _)| i)
            .collect();
        self.mi_list_key = Some(key);
    }

    /// A thumbnail for one Material icon, made on demand (a few per frame).
    fn mi_texture(&mut self, ctx: &egui::Context, idx: usize, budget: &mut usize) -> Option<egui::TextureId> {
        if let Some(t) = self.mi_tex.get(&idx) {
            return Some(t.id());
        }
        if *budget == 0 {
            return None;
        }
        *budget -= 1;
        let img = to_image(&render::render_motif(&self.doc, Theme::Material, idx, 56));
        let tex = ctx.load_texture(format!("mi-{idx}"), img, TextureOptions::LINEAR);
        let id = tex.id();
        self.mi_tex.insert(idx, tex);
        Some(id)
    }

    fn material_picker(&mut self, ui: &mut egui::Ui) {
        let cat = material::catalog();
        if cat.icons.is_empty() {
            ui.label("The Material Icons could not be loaded.");
            return;
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
            for st in MStyle::ALL {
                if ui.add(Button::selectable(self.doc.mstyle == st, st.name()).frame_when_inactive(true)).clicked() {
                    self.doc.mstyle = st;
                }
            }
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.mi_query)
                    .hint_text(format!("Search {},{:03} icons", cat.icons.len() / 1000, cat.icons.len() % 1000))
                    .desired_width(150.0),
            );
            let sel = self.mi_category.map(|c| cat.categories[c].as_str()).unwrap_or("All categories");
            ComboBox::from_id_salt("mi-cat").width(ui.available_width() - 6.0).selected_text(sel).show_ui(ui, |ui| {
                ui.selectable_value(&mut self.mi_category, None, "All categories");
                for (i, c) in cat.categories.iter().enumerate() {
                    ui.selectable_value(&mut self.mi_category, Some(i), c);
                }
            });
        });
        ui.add_space(4.0);
        self.ensure_mi_list();

        let d = &self.doc;
        let key = (d.mstyle, d.style, [d.primary, d.secondary, d.detail, d.highlight]);
        if self.mi_tex_key != Some(key) || self.mi_tex.len() > 900 {
            self.mi_tex.clear();
            self.mi_tex_key = Some(key);
        }

        let cols = 6usize;
        let gap = 5.0;
        let cell = ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32).floor();
        let rows = self.mi_list.len().div_ceil(cols);
        let card = if self.doc.bg_shape == BgShape::None { CARD } else { c32(self.doc.bg1) };
        let list = self.mi_list.clone();
        let mut budget = 36usize;
        let mut missing = false;
        let mut new_motif = None;
        ui.spacing_mut().item_spacing.y = gap;
        ScrollArea::vertical()
            .id_salt("mi-grid")
            .max_height(cell * 5.0 + gap * 4.0 + 2.0)
            .auto_shrink([false, true])
            .show_rows(ui, cell, rows, |ui, range| {
                for r in range {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        for c in 0..cols {
                            let k = r * cols + c;
                            let Some(&idx) = list.get(k) else { break };
                            let (rect, resp) = ui.allocate_exact_size(vec2(cell, cell), Sense::click());
                            let tex = self.mi_texture(ui.ctx(), idx, &mut budget);
                            let p = ui.painter();
                            p.rect_filled(rect, 8.0, card);
                            if resp.hovered() {
                                p.rect_filled(rect, 8.0, Color32::from_white_alpha(24));
                            }
                            match tex {
                                Some(id) => {
                                    p.image(id, rect.shrink(6.0), full_uv(), Color32::WHITE);
                                }
                                None => missing = true,
                            }
                            if self.doc.motif == idx && self.doc.show_symbol {
                                p.rect_stroke(rect, 8.0, st(2.0, ACCENT), StrokeKind::Inside);
                            }
                            if resp.on_hover_text(&cat.icons[idx].label).clicked() {
                                new_motif = Some(idx);
                            }
                        }
                    });
                }
            });
        ui.spacing_mut().item_spacing.y = 6.0;
        if missing {
            ui.ctx().request_repaint();
        }
        if let Some(i) = new_motif {
            self.doc.motif = i;
            self.doc.show_symbol = true;
        }
        if list.is_empty() {
            ui.label(RichText::new("No icons match. Try another word.").color(MUTED));
        }
        let cat_name = &cat.categories[cat.icons[self.doc.motif % cat.icons.len()].category];
        ui.label(
            RichText::new(format!("{} icons shown · this one: {} ({})", list.len(), material::name(self.doc.motif), cat_name))
                .size(12.0)
                .color(MUTED),
        );
        ui.label(RichText::new(material::LICENSE_NOTE).size(11.5).color(MUTED));
    }

    // ------------------------------------------------------------ panels

    fn top_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("top")
            .frame(Frame::new().fill(PANEL).inner_margin(Margin::symmetric(14, 8)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::hover());
                    ui.painter().rect_filled(r, 7.0, ACCENT);
                    ui.painter().circle_filled(r.center(), 5.0, Color32::WHITE);
                    ui.label(RichText::new("Icon Generator").size(17.0).strong().color(TEXT));
                    ui.add_space(18.0);
                    let can_undo = !self.undo.is_empty() || self.doc != self.committed;
                    if ui.add_enabled(can_undo, Button::new("Undo")).on_hover_text("Ctrl+Z").clicked() {
                        self.do_undo();
                    }
                    if ui.add_enabled(!self.redo.is_empty(), Button::new("Redo")).on_hover_text("Ctrl+Y").clicked() {
                        self.do_redo();
                    }
                    ui.separator();
                    if ui.button("Surprise me").on_hover_text("Open a random icon in the editor").clicked() {
                        self.surprise();
                    }
                    if ui.button("Blank canvas").on_hover_text("Start an empty pixel drawing").clicked() {
                        self.doc = IconSpec::blank();
                        self.picked = None;
                        self.tab = Tab::Pixels;
                        self.status = "Blank canvas: paint pixels on the canvas.".to_string();
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(Button::new(RichText::new("Save ICO…").strong().color(Color32::WHITE)).fill(ACCENT)).clicked() {
                            self.save_ico();
                        }
                        if ui.add(Button::new(RichText::new("Save PNG…").strong().color(Color32::WHITE)).fill(ACCENT_SOFT)).clicked() {
                            self.save_png();
                        }
                    });
                });
            });
    }

    fn status_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("status")
            .frame(Frame::new().fill(PANEL).inner_margin(Margin::symmetric(14, 5)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&self.status).size(12.5).color(MUTED));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(format!("Undo steps: {}", self.undo.len())).size(12.0).color(MUTED));
                    });
                });
            });
    }

    fn left_panel(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("generator")
            .exact_width(300.0)
            .resizable(false)
            .frame(Frame::new().fill(PANEL).inner_margin(Margin::same(14)))
            .show(ctx, |ui| {
                ui.label(RichText::new("GENERATE").size(11.5).strong().color(MUTED));
                ui.add_space(4.0);
                let mut chosen: Option<Option<Theme>> = None;
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                    if ui.add(Button::selectable(self.gen_theme.is_none(), "Mixed")).clicked() {
                        chosen = Some(None);
                    }
                    for t in Theme::ALL {
                        if ui.add(Button::selectable(self.gen_theme == Some(t), t.name())).clicked() {
                            chosen = Some(Some(t));
                        }
                    }
                });
                if let Some(t) = chosen {
                    self.gen_theme = t;
                    self.regenerate(ui.ctx());
                }
                ui.add_space(10.0);
                let label = match self.gen_theme {
                    Some(t) => format!("Generate {} icons", t.name()),
                    None => "Generate new icons".to_string(),
                };
                if ui
                    .add_sized([ui.available_width(), 36.0], Button::new(RichText::new(label).size(15.0).strong().color(Color32::WHITE)).fill(ACCENT))
                    .clicked()
                {
                    self.regenerate(ui.ctx());
                }
                ui.add_space(12.0);

                let cols = 3usize;
                let gap = 8.0;
                let cell = ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32).floor();
                let mut clicked = None;
                ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    ui.spacing_mut().item_spacing = vec2(gap, gap);
                    for (r, row) in self.gen_tex.chunks(cols).enumerate() {
                        ui.horizontal(|ui| {
                            for (c, tex) in row.iter().enumerate() {
                                let idx = r * cols + c;
                                let (rect, resp) = ui.allocate_exact_size(vec2(cell, cell), Sense::click());
                                let hovered = resp.hovered();
                                let p = ui.painter();
                                p.rect_filled(rect, 12.0, if hovered { CARD_HOVER } else { CARD });
                                p.image(tex.id(), rect.shrink(9.0), full_uv(), Color32::WHITE);
                                if self.picked == Some(idx) {
                                    p.rect_stroke(rect, 12.0, st(2.0, ACCENT), StrokeKind::Inside);
                                }
                                let spec = &self.generated[idx];
                                let name = motifs::name(spec.theme, spec.motif);
                                if resp.on_hover_text(format!("{} - {}", spec.theme.name(), name)).clicked() {
                                    clicked = Some(idx);
                                }
                            }
                        });
                    }
                    ui.add_space(6.0);
                    ui.label(RichText::new("Click an icon to open it in the editor.").size(12.0).color(MUTED));
                });
                if let Some(i) = clicked {
                    self.doc = self.generated[i].clone();
                    self.picked = Some(i);
                    let s = &self.doc;
                    self.status = format!(
                        "Editing {} - {}. Everything on the right can be changed.",
                        s.theme.name(),
                        motifs::name(s.theme, s.motif)
                    );
                }
            });
    }

    fn right_panel(&mut self, ctx: &egui::Context) {
        egui::SidePanel::right("editor")
            .exact_width(356.0)
            .resizable(false)
            .frame(Frame::new().fill(PANEL).inner_margin(Margin::same(14)))
            .show(ctx, |ui| {
                egui::TopBottomPanel::bottom("export")
                    .frame(Frame::new().fill(PANEL).inner_margin(Margin { top: 8, ..Default::default() }))
                    .show_inside(ui, |ui| self.export_ui(ui));
                egui::CentralPanel::default().frame(Frame::new().fill(PANEL)).show_inside(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        for (t, name) in [
                            (Tab::Symbol, "Symbol"),
                            (Tab::Background, "Background"),
                            (Tab::Effects, "Effects"),
                            (Tab::Pixels, "Pixels"),
                        ] {
                            if ui.add(Button::selectable(self.tab == t, RichText::new(name).size(14.0))).clicked() {
                                self.tab = t;
                            }
                        }
                    });
                    ui.add_space(2.0);
                    ui.separator();
                    ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                        ui.spacing_mut().slider_width = 146.0;
                        match self.tab {
                            Tab::Symbol => self.symbol_tab(ui),
                            Tab::Background => self.background_tab(ui),
                            Tab::Effects => self.effects_tab(ui),
                            Tab::Pixels => self.pixels_tab(ui),
                        }
                        ui.add_space(10.0);
                    });
                });
            });
    }

    fn symbol_tab(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label("Theme");
            let mut theme = self.doc.theme;
            ComboBox::from_id_salt("theme").width(150.0).selected_text(theme.name()).show_ui(ui, |ui| {
                for t in Theme::ALL {
                    ui.selectable_value(&mut theme, t, t.name());
                }
            });
            if theme != self.doc.theme {
                self.doc.theme = theme;
                self.doc.motif = 0;
                self.doc.show_symbol = true;
            }
            ui.checkbox(&mut self.doc.show_symbol, "Show");
        });
        ui.add_space(6.0);

        if self.doc.theme == Theme::Material {
            self.material_picker(ui);
        } else {
            self.builtin_picker(ui);
        }

        section(ui, "STYLE");
        let material = self.doc.theme == Theme::Material;
        if material && self.doc.mstyle != MStyle::TwoTone {
            egui::Grid::new("sym-colors").num_columns(2).spacing([18.0, 6.0]).show(ui, |ui| {
                color_cell(ui, "Icon colour", &mut self.doc.primary);
                ui.end_row();
            });
        } else {
            ui.horizontal(|ui| {
                ui.radio_value(&mut self.doc.style, SymbolStyle::Color, "Full colour");
                ui.radio_value(&mut self.doc.style, SymbolStyle::Glyph, "One colour");
            });
            ui.add_space(4.0);
            egui::Grid::new("sym-colors").num_columns(2).spacing([18.0, 6.0]).show(ui, |ui| {
                color_cell(ui, "Main", &mut self.doc.primary);
                if self.doc.style == SymbolStyle::Color {
                    color_cell(ui, if material { "Tone" } else { "Accent" }, &mut self.doc.secondary);
                    if !material {
                        ui.end_row();
                        color_cell(ui, "Details", &mut self.doc.detail);
                        color_cell(ui, "Highlights", &mut self.doc.highlight);
                    }
                }
                ui.end_row();
            });
        }
        self.symbol_rest(ui);
    }

    fn builtin_picker(&mut self, ui: &mut egui::Ui) {
        self.ensure_motifs(ui.ctx());
        let names = motifs::names(self.doc.theme);
        let cols = 5usize;
        let gap = 6.0;
        let cell = ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32).floor();
        let card = if self.doc.bg_shape == BgShape::None { CARD } else { c32(self.doc.bg1) };
        let mut new_motif = None;
        ui.spacing_mut().item_spacing.y = gap;
        for (r, row) in self.motif_tex.chunks(cols).enumerate() {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (c, tex) in row.iter().enumerate() {
                    let i = r * cols + c;
                    let (rect, resp) = ui.allocate_exact_size(vec2(cell, cell), Sense::click());
                    let p = ui.painter();
                    p.rect_filled(rect, 9.0, card);
                    if resp.hovered() {
                        p.rect_filled(rect, 9.0, Color32::from_white_alpha(24));
                    }
                    p.image(tex.id(), rect.shrink(6.0), full_uv(), Color32::WHITE);
                    if self.doc.motif % names.len() == i && self.doc.show_symbol {
                        p.rect_stroke(rect, 9.0, st(2.0, ACCENT), StrokeKind::Inside);
                    }
                    if resp.on_hover_text(names[i]).clicked() {
                        new_motif = Some(i);
                    }
                }
            });
        }
        ui.spacing_mut().item_spacing.y = 6.0;
        if let Some(i) = new_motif {
            self.doc.motif = i;
            self.doc.show_symbol = true;
        }
    }

    /// Colour sets and placement (shared by every theme).
    fn symbol_rest(&mut self, ui: &mut egui::Ui) {
        section(ui, "COLOUR SETS");
        let pals = gen::palettes(self.doc.theme);
        let mut chosen = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            for (i, p) in pals.iter().enumerate() {
                let (rect, resp) = ui.allocate_exact_size(vec2(58.0, 26.0), Sense::click());
                let painter = ui.painter();
                painter.rect_filled(rect, 7.0, c32(p.bg1));
                let half = Rect::from_min_max(pos2(rect.center().x, rect.min.y), rect.max);
                painter.rect_filled(half, egui::CornerRadius { ne: 7, se: 7, nw: 0, sw: 0 }, c32(p.bg2));
                for (k, c) in [p.primary, p.secondary, p.detail].iter().enumerate() {
                    painter.circle_filled(pos2(rect.min.x + 14.0 + k as f32 * 15.0, rect.center().y), 5.5, c32(*c));
                }
                let stroke = if resp.hovered() { st(1.5, Color32::WHITE) } else { st(1.0, Color32::from_white_alpha(40)) };
                painter.rect_stroke(rect, 7.0, stroke, StrokeKind::Inside);
                if resp.on_hover_text("Use this colour set").clicked() {
                    chosen = Some(i);
                }
            }
        });
        if let Some(i) = chosen {
            let glyph_main = self.doc.primary;
            pals[i].apply(&mut self.doc);
            if self.doc.style == SymbolStyle::Glyph {
                self.doc.primary = if glyph_main == [255, 255, 255] { pals[i].highlight } else { pals[i].primary };
                gen::fix_contrast(&mut self.doc);
            }
        }
        ui.add_space(4.0);
        if ui.button("Shuffle colours").clicked() {
            gen::shuffle_colors(&mut self.rng, &mut self.doc);
        }

        section(ui, "PLACEMENT");
        egui::Grid::new("sym-place").num_columns(2).min_col_width(104.0).spacing([12.0, 6.0]).show(ui, |ui| {
            pct_slider(ui, "Size", &mut self.doc.scale, 0.15..=1.3);
            ui.label("Rotate");
            ui.add(Slider::new(&mut self.doc.rotation, -180.0..=180.0).suffix("°"));
            ui.end_row();
            pct_slider(ui, "Move across", &mut self.doc.offset[0], -0.5..=0.5);
            pct_slider(ui, "Move up/down", &mut self.doc.offset[1], -0.5..=0.5);
        });
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.doc.flip, "Mirror");
            if ui.button("Centre").clicked() {
                self.doc.offset = [0.0, 0.0];
                self.doc.rotation = 0.0;
            }
        });
        ui.label(RichText::new("Tip: drag the symbol on the canvas to move it, scroll to resize.").size(12.0).color(MUTED));
    }

    fn background_tab(&mut self, ui: &mut egui::Ui) {
        section(ui, "SHAPE");
        let w = ((ui.available_width() - 12.0) / 3.0).floor();
        for row in BgShape::ALL.chunks(3) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                for s in row {
                    if ui.add_sized([w, 28.0], Button::selectable(self.doc.bg_shape == *s, s.name()).frame_when_inactive(true)).clicked() {
                        self.doc.bg_shape = *s;
                    }
                }
            });
        }
        ui.add_space(4.0);
        egui::Grid::new("bg-shape").num_columns(2).min_col_width(104.0).spacing([12.0, 6.0]).show(ui, |ui| {
            pct_slider(ui, "Size", &mut self.doc.bg_size, 0.4..=1.0);
            if self.doc.bg_shape == BgShape::Rounded {
                pct_slider(ui, "Corners", &mut self.doc.corner, 0.0..=0.5);
            }
        });

        section(ui, "FILL");
        ui.horizontal(|ui| {
            ui.radio_value(&mut self.doc.fill, FillKind::Solid, "Solid");
            ui.radio_value(&mut self.doc.fill, FillKind::Linear, "Gradient");
            ui.radio_value(&mut self.doc.fill, FillKind::Radial, "Glow");
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            color_cell(ui, if self.doc.fill == FillKind::Solid { "Colour" } else { "From" }, &mut self.doc.bg1);
            if self.doc.fill != FillKind::Solid {
                ui.add_space(8.0);
                color_cell(ui, "To", &mut self.doc.bg2);
                if ui.small_button("Swap").clicked() {
                    std::mem::swap(&mut self.doc.bg1, &mut self.doc.bg2);
                }
            }
        });
        if self.doc.fill == FillKind::Linear {
            egui::Grid::new("bg-angle").num_columns(2).min_col_width(104.0).spacing([12.0, 6.0]).show(ui, |ui| {
                ui.label("Direction");
                ui.add(Slider::new(&mut self.doc.bg_angle, 0.0..=360.0).suffix("°"));
                ui.end_row();
            });
        }

        section(ui, "BORDER");
        egui::Grid::new("bg-border").num_columns(2).min_col_width(104.0).spacing([12.0, 6.0]).show(ui, |ui| {
            pct_slider(ui, "Width", &mut self.doc.border, 0.0..=0.08);
            ui.label("Colour");
            ui.color_edit_button_srgb(&mut self.doc.border_color);
            ui.end_row();
        });

        section(ui, "FINISH");
        ui.checkbox(&mut self.doc.gloss, "Glossy highlight");
        ui.label(RichText::new("Choose the shape \"None\" for a transparent background.").size(12.0).color(MUTED));
    }

    fn effects_tab(&mut self, ui: &mut egui::Ui) {
        section(ui, "DROP SHADOW");
        egui::Grid::new("fx-shadow").num_columns(2).min_col_width(104.0).spacing([12.0, 6.0]).show(ui, |ui| {
            pct_slider(ui, "Strength", &mut self.doc.shadow, 0.0..=1.0);
            pct_slider(ui, "Distance", &mut self.doc.shadow_dist, 0.0..=0.1);
            pct_slider(ui, "Softness", &mut self.doc.shadow_soft, 0.05..=1.0);
        });
        section(ui, "LONG SHADOW");
        egui::Grid::new("fx-long").num_columns(2).min_col_width(104.0).spacing([12.0, 6.0]).show(ui, |ui| {
            pct_slider(ui, "Strength", &mut self.doc.long_shadow, 0.0..=1.0);
        });
        section(ui, "OUTLINE");
        egui::Grid::new("fx-outline").num_columns(2).min_col_width(104.0).spacing([12.0, 6.0]).show(ui, |ui| {
            pct_slider(ui, "Width", &mut self.doc.outline, 0.0..=0.06);
            ui.label("Colour");
            ui.color_edit_button_srgb(&mut self.doc.outline_color);
            ui.end_row();
        });
        section(ui, "8-BIT LOOK");
        ui.horizontal(|ui| {
            ui.label("Pixel grid");
            let text = if self.doc.pixelate == 0 { "Off".to_string() } else { format!("{0} x {0}", self.doc.pixelate) };
            ComboBox::from_id_salt("pixelate").width(110.0).selected_text(text).show_ui(ui, |ui| {
                ui.selectable_value(&mut self.doc.pixelate, 0, "Off");
                for g in GRID_SIZES {
                    ui.selectable_value(&mut self.doc.pixelate, g, format!("{g} x {g}"));
                }
            });
        });
        if self.doc.pixelate > 0 {
            ui.checkbox(&mut self.doc.hard_pixels, "Crisp edges (no soft pixels)");
        }
        ui.label(RichText::new("Turns any icon into chunky retro pixels.").size(12.0).color(MUTED));
    }

    fn pixels_tab(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        ui.label(RichText::new("Paint straight onto the canvas while this tab is open. Painted pixels sit on top of the icon.").size(12.5).color(MUTED));
        section(ui, "TOOL");
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            for (t, name, tip) in [
                (Tool::Pencil, "Pencil", "Paint pixels"),
                (Tool::Eraser, "Eraser", "Remove painted pixels"),
                (Tool::Hole, "Cut hole", "Make the icon transparent here"),
                (Tool::Fill, "Fill", "Fill an area of painted pixels"),
                (Tool::Pick, "Pick colour", "Take a colour from the icon"),
            ] {
                if ui.add(Button::selectable(self.tool == t, name).frame_when_inactive(true)).on_hover_text(tip).clicked() {
                    self.tool = t;
                }
            }
        });

        section(ui, "COLOUR");
        ui.horizontal(|ui| {
            ui.color_edit_button_srgb(&mut self.paint);
            ui.label(RichText::new(format!("#{:02X}{:02X}{:02X}", self.paint[0], self.paint[1], self.paint[2])).monospace());
        });
        ui.add_space(4.0);
        let mut sw: Vec<Rgb> = gen::SWATCHES.to_vec();
        for c in [self.doc.primary, self.doc.secondary, self.doc.detail, self.doc.highlight, self.doc.bg1, self.doc.bg2] {
            if !sw.contains(&c) {
                sw.push(c);
            }
        }
        let cols = 8usize;
        let gap = 5.0;
        let cell = ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32).floor().min(34.0);
        let mut chosen = None;
        for row in sw.chunks(cols) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for c in row {
                    let (rect, resp) = ui.allocate_exact_size(vec2(cell, cell), Sense::click());
                    ui.painter().rect_filled(rect, 6.0, c32(*c));
                    let st = if *c == self.paint {
                        st(2.0, Color32::WHITE)
                    } else if resp.hovered() {
                        st(1.5, Color32::from_white_alpha(160))
                    } else {
                        st(1.0, Color32::from_white_alpha(30))
                    };
                    ui.painter().rect_stroke(rect, 6.0, st, StrokeKind::Inside);
                    if resp.clicked() {
                        chosen = Some(*c);
                    }
                }
            });
        }
        if let Some(c) = chosen {
            self.paint = c;
            if matches!(self.tool, Tool::Eraser | Tool::Hole | Tool::Pick) {
                self.tool = Tool::Pencil;
            }
        }

        section(ui, "CANVAS");
        ui.horizontal(|ui| {
            ui.label("Grid");
            let mut g = self.doc.pixels.size;
            ComboBox::from_id_salt("grid").width(100.0).selected_text(format!("{g} x {g}")).show_ui(ui, |ui| {
                for s in GRID_SIZES {
                    ui.selectable_value(&mut g, s, format!("{s} x {s}"));
                }
            });
            if g != self.doc.pixels.size {
                self.doc.pixels = self.doc.pixels.resized(g);
            }
        });
        ui.checkbox(&mut self.mirror, "Mirror painting left/right");
        ui.checkbox(&mut self.grid, "Show grid lines");
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.add_enabled(!self.doc.pixels.is_empty(), Button::new("Clear painting")).clicked() {
                self.doc.pixels.clear();
            }
            if ui.button("Turn icon into pixels").on_hover_text("Bake the whole icon into the pixel grid so every pixel can be edited").clicked() {
                self.bake_to_pixels();
            }
        });
    }

    fn export_ui(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("EXPORT").size(11.5).strong().color(MUTED));
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            ui.label("File name");
            ui.add(egui::TextEdit::singleline(&mut self.stem).desired_width(f32::INFINITY));
        });
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            ComboBox::from_id_salt("png-size").width(92.0).selected_text(format!("{} px", self.png_size)).show_ui(ui, |ui| {
                for s in PNG_SIZES {
                    ui.selectable_value(&mut self.png_size, s, format!("{s} px"));
                }
            });
            if ui
                .add_sized([ui.available_width(), 28.0], Button::new(RichText::new("Save PNG…").strong().color(Color32::WHITE)).fill(ACCENT_SOFT))
                .clicked()
            {
                self.save_png();
            }
        });
        ui.add_space(4.0);
        ui.label(RichText::new("Sizes inside the ICO file").size(12.0).color(MUTED));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
            for (i, s) in ICO_SIZES.iter().enumerate() {
                ui.toggle_value(&mut self.ico_pick[i], s.to_string());
            }
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let half = ((ui.available_width() - 6.0) / 2.0).floor();
            if ui.add_sized([half, 28.0], Button::new("All PNG sizes…")).on_hover_text("Save 16 to 1024 px PNGs into a folder").clicked() {
                self.save_png_set();
            }
            if ui
                .add_sized([ui.available_width(), 28.0], Button::new(RichText::new("Save ICO…").strong().color(Color32::WHITE)).fill(ACCENT))
                .clicked()
            {
                self.save_ico();
            }
        });
    }

    fn canvas(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG).inner_margin(Margin::symmetric(20, 16)))
            .show(ctx, |ui| {
                let ppp = ui.ctx().pixels_per_point();
                let avail = ui.available_size();
                let strip_h = 128.0 / ppp + 58.0;
                let side = (avail.y - strip_h - 64.0).min(avail.x - 10.0).clamp(200.0, 560.0).floor();

                let d = &self.doc;
                let title = if d.show_symbol {
                    format!("{} - {}", d.theme.name(), motifs::name(d.theme, d.motif))
                } else {
                    "Pixel drawing".to_string()
                };
                let hint = if self.tab == Tab::Pixels {
                    "Painting: click and drag on the canvas"
                } else {
                    "Drag to move the symbol, scroll to resize"
                };
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new(title).size(16.0).strong().color(TEXT));
                    ui.label(RichText::new(hint).size(12.5).color(MUTED));
                });
                ui.add_space(10.0);

                let px = ((side * ppp).round() as u32).clamp(128, 1024);
                self.ensure_preview(ui.ctx(), px);
                self.ensure_small(ui.ctx());

                ui.vertical_centered(|ui| {
                    let (rect, resp) = ui.allocate_exact_size(vec2(side, side), Sense::click_and_drag());
                    let painter = ui.painter_at(rect.expand(2.0));
                    painter.rect_filled(rect, 0.0, Color32::from_rgb(46, 50, 61));
                    let cs = 16.0;
                    let n = (side / cs).ceil() as i32;
                    for y in 0..n {
                        for x in 0..n {
                            if (x + y) % 2 == 0 {
                                let r = Rect::from_min_size(rect.min + vec2(x as f32 * cs, y as f32 * cs), vec2(cs, cs)).intersect(rect);
                                painter.rect_filled(r, 0.0, Color32::from_rgb(56, 60, 73));
                            }
                        }
                    }
                    if let Some((tex, _, _)) = &self.preview {
                        painter.image(tex.id(), rect, full_uv(), Color32::WHITE);
                    }
                    painter.rect_stroke(rect, 0.0, st(1.0, Color32::from_white_alpha(22)), StrokeKind::Outside);

                    if self.tab == Tab::Pixels {
                        self.paint_input(ui, rect, &resp, &painter);
                    } else {
                        self.last_cell = None;
                        if resp.dragged() {
                            let dlt = resp.drag_delta();
                            self.doc.offset[0] = (self.doc.offset[0] + dlt.x / side).clamp(-0.5, 0.5);
                            self.doc.offset[1] = (self.doc.offset[1] + dlt.y / side).clamp(-0.5, 0.5);
                        }
                        if resp.hovered() {
                            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
                            if scroll != 0.0 && self.doc.show_symbol {
                                self.doc.scale = (self.doc.scale * (1.0 + scroll * 0.0015)).clamp(0.15, 1.3);
                            }
                            ui.ctx().set_cursor_icon(if resp.dragged() { egui::CursorIcon::Grabbing } else { egui::CursorIcon::Grab });
                        }
                    }
                });

                ui.add_space(14.0);
                ui.vertical_centered(|ui| {
                    Frame::new().fill(CARD).corner_radius(12).inner_margin(Margin::symmetric(18, 10)).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 18.0;
                            let box_h = 128.0 / ppp;
                            for (s, tex) in PREVIEW_SIZES.iter().zip(self.small.iter()) {
                                let pts = *s as f32 / ppp;
                                let w = pts.max(26.0);
                                let (rect, _) = ui.allocate_exact_size(vec2(w, box_h + 18.0), Sense::hover());
                                let x = ((rect.center().x - pts / 2.0) * ppp).round() / ppp;
                                let y = ((rect.min.y + box_h - pts) * ppp).round() / ppp;
                                let img = Rect::from_min_size(pos2(x, y), vec2(pts, pts));
                                ui.painter().image(tex.id(), img, full_uv(), Color32::WHITE);
                                ui.painter().text(
                                    pos2(rect.center().x, rect.max.y - 6.0),
                                    Align2::CENTER_CENTER,
                                    format!("{s}"),
                                    FontId::proportional(11.5),
                                    MUTED,
                                );
                            }
                        });
                    });
                });
            });
    }

    fn paint_input(&mut self, ui: &egui::Ui, rect: Rect, resp: &egui::Response, painter: &egui::Painter) {
        let g = self.doc.pixels.size;
        let cell = rect.width() / g as f32;
        if self.grid && cell >= 4.0 {
            let st = st(1.0, Color32::from_white_alpha(26));
            for i in 1..g {
                let t = i as f32 * cell;
                painter.line_segment([pos2(rect.min.x + t, rect.min.y), pos2(rect.min.x + t, rect.max.y)], st);
                painter.line_segment([pos2(rect.min.x, rect.min.y + t), pos2(rect.max.x, rect.min.y + t)], st);
            }
        }
        let to_cell = |p: egui::Pos2| -> (i32, i32) {
            (((p.x - rect.min.x) / cell).floor() as i32, ((p.y - rect.min.y) / cell).floor() as i32)
        };
        if let Some(hp) = resp.hover_pos() {
            let (cx, cy) = to_cell(hp);
            let r = Rect::from_min_size(rect.min + vec2(cx as f32 * cell, cy as f32 * cell), vec2(cell, cell));
            let col = if matches!(self.tool, Tool::Pencil | Tool::Fill) { c32(self.paint) } else { Color32::WHITE };
            painter.rect_stroke(r, 0.0, st(2.0, col), StrokeKind::Inside);
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        }

        let pressed = resp.hovered() && ui.input(|i| i.pointer.primary_pressed());
        if !resp.is_pointer_button_down_on() {
            self.last_cell = None;
            return;
        }
        let Some(pos) = resp.interact_pointer_pos() else { return };
        let (cx, cy) = to_cell(pos);
        let gi = g as i32;
        let color = Some([self.paint[0], self.paint[1], self.paint[2], 255]);
        match self.tool {
            Tool::Pencil | Tool::Eraser | Tool::Hole => {
                let v = match self.tool {
                    Tool::Pencil => color,
                    Tool::Eraser => None,
                    _ => Some([0, 0, 0, 0]),
                };
                let from = self.last_cell.unwrap_or((cx, cy));
                for (x, y) in line_cells(from, (cx, cy)) {
                    self.doc.pixels.set(x, y, v);
                    if self.mirror {
                        self.doc.pixels.set(gi - 1 - x, y, v);
                    }
                }
                self.last_cell = Some((cx, cy));
            }
            Tool::Fill => {
                if pressed {
                    self.doc.pixels.flood(cx, cy, color);
                    if self.mirror {
                        self.doc.pixels.flood(gi - 1 - cx, cy, color);
                    }
                }
            }
            Tool::Pick => {
                if pressed && cx >= 0 && cy >= 0 && cx < gi && cy < gi && self.preview_px > 0 {
                    let s = self.preview_px as usize;
                    let px = (((cx as f32 + 0.5) / g as f32) * s as f32) as usize;
                    let py = (((cy as f32 + 0.5) / g as f32) * s as f32) as usize;
                    let i = (py.min(s - 1) * s + px.min(s - 1)) * 4;
                    if let Some(p) = self.preview_rgba.get(i..i + 4) {
                        if p[3] > 10 {
                            let a = p[3] as u32;
                            let un = |v: u8| ((v as u32 * 255 + a / 2) / a).min(255) as u8;
                            self.paint = [un(p[0]), un(p[1]), un(p[2])];
                            self.tool = Tool::Pencil;
                            self.status = "Colour picked. Back to the pencil.".to_string();
                        }
                    }
                }
            }
        }
    }

    fn handle_screenshot(&mut self, ctx: &egui::Context) {
        let Some(path) = self.shot.clone() else { return };
        ctx.request_repaint();
        if self.frames >= 120 && !self.shot_asked {
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
            self.shot_asked = true;
        }
        let image = ctx.input(|i| {
            i.raw.events.iter().find_map(|e| match e {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });
        if let Some(img) = image {
            let [w, h] = img.size;
            let mut rgba = Vec::with_capacity(w * h * 4);
            for c in &img.pixels {
                let [r, g, b, _] = c.to_srgba_unmultiplied();
                rgba.extend_from_slice(&[r, g, b, 255]);
            }
            if let Some(dir) = path.parent() {
                if !dir.as_os_str().is_empty() {
                    let _ = std::fs::create_dir_all(dir);
                }
            }
            if let Ok(bytes) = export::png_bytes(&rgba, w as u32, h as u32) {
                let _ = std::fs::write(&path, bytes);
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if self.frames > 1200 {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

impl eframe::App for IconApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.frames += 1;
        self.handle_screenshot(ctx);

        let (undo, redo) = ctx.input_mut(|i| {
            let redo = i.consume_shortcut(&egui::KeyboardShortcut::new(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::Z))
                || i.consume_shortcut(&egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::Y));
            let undo = i.consume_shortcut(&egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::Z));
            (undo, redo)
        });
        if undo {
            self.do_undo();
        }
        if redo {
            self.do_redo();
        }

        self.top_bar(ctx);
        self.status_bar(ctx);
        self.left_panel(ctx);
        self.right_panel(ctx);
        self.canvas(ctx);

        // One undo step per finished change (a slider drag or a brush stroke counts once).
        let pointer_down = ctx.input(|i| i.pointer.any_down());
        if self.doc != self.committed && !pointer_down {
            let prev = std::mem::replace(&mut self.committed, self.doc.clone());
            self.undo.push(prev);
            if self.undo.len() > 200 {
                self.undo.remove(0);
            }
            self.redo.clear();
        }
    }
}

fn setup_style(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    let mut v = egui::Visuals::dark();
    v.panel_fill = PANEL;
    v.window_fill = Color32::from_rgb(32, 35, 45);
    v.extreme_bg_color = Color32::from_rgb(16, 17, 22);
    v.faint_bg_color = Color32::from_rgb(33, 36, 46);
    v.selection.bg_fill = ACCENT;
    v.selection.stroke = st(1.0, Color32::WHITE);
    v.hyperlink_color = ACCENT;
    v.widgets.noninteractive.bg_stroke = st(1.0, Color32::from_rgb(44, 48, 60));
    v.widgets.noninteractive.fg_stroke = st(1.0, TEXT);
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(42, 46, 59);
    v.widgets.inactive.bg_fill = Color32::from_rgb(48, 53, 68);
    v.widgets.inactive.fg_stroke = st(1.0, TEXT);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(58, 63, 80);
    v.widgets.hovered.bg_fill = Color32::from_rgb(66, 72, 92);
    v.widgets.active.weak_bg_fill = ACCENT_SOFT;
    v.widgets.active.bg_fill = ACCENT;
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = egui::CornerRadius::same(6);
    }
    v.window_corner_radius = egui::CornerRadius::same(10);
    ctx.all_styles_mut(|s| {
        s.visuals = v.clone();
        s.spacing.item_spacing = vec2(8.0, 6.0);
        s.spacing.button_padding = vec2(10.0, 5.0);
        s.spacing.interact_size.y = 24.0;
        use egui::TextStyle;
        s.text_styles.insert(TextStyle::Body, FontId::proportional(14.0));
        s.text_styles.insert(TextStyle::Button, FontId::proportional(14.0));
        s.text_styles.insert(TextStyle::Heading, FontId::proportional(20.0));
        s.text_styles.insert(TextStyle::Small, FontId::proportional(11.5));
        s.text_styles.insert(TextStyle::Monospace, FontId::monospace(13.0));
    });
}
