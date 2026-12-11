//! The data that describes one icon.

pub use crate::material::MStyle;

pub type Rgb = [u8; 3];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Theme {
    Animals,
    Devices,
    Transportation,
    Abstract,
    Art,
    EightBit,
    Material,
}

impl Theme {
    pub const ALL: [Theme; 7] = [
        Theme::Animals,
        Theme::Devices,
        Theme::Transportation,
        Theme::Abstract,
        Theme::Art,
        Theme::EightBit,
        Theme::Material,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Theme::Animals => "Animals",
            Theme::Devices => "Devices",
            Theme::Transportation => "Transportation",
            Theme::Abstract => "Abstract",
            Theme::Art => "Art",
            Theme::EightBit => "8-Bit",
            Theme::Material => "Material Icons",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BgShape {
    None,
    Square,
    Rounded,
    Squircle,
    Circle,
    Hexagon,
    Shield,
    Badge,
    Diamond,
}

impl BgShape {
    pub const ALL: [BgShape; 9] = [
        BgShape::None,
        BgShape::Square,
        BgShape::Rounded,
        BgShape::Squircle,
        BgShape::Circle,
        BgShape::Hexagon,
        BgShape::Shield,
        BgShape::Badge,
        BgShape::Diamond,
    ];

    pub fn name(self) -> &'static str {
        match self {
            BgShape::None => "None",
            BgShape::Square => "Square",
            BgShape::Rounded => "Rounded",
            BgShape::Squircle => "Squircle",
            BgShape::Circle => "Circle",
            BgShape::Hexagon => "Hexagon",
            BgShape::Shield => "Shield",
            BgShape::Badge => "Badge",
            BgShape::Diamond => "Diamond",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FillKind {
    Solid,
    Linear,
    Radial,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SymbolStyle {
    /// Several colours: main, accent, details and highlights.
    Color,
    /// One colour, details cut out (a glyph / silhouette).
    Glyph,
}

/// A grid of hand-painted pixels drawn on top of the icon.
/// `None` = nothing painted, `Some([r,g,b,255])` = a colour,
/// `Some([_,_,_,0])` = a hole that makes the icon transparent there.
#[derive(Clone, PartialEq, Debug)]
pub struct PixelLayer {
    pub size: usize,
    pub cells: Vec<Option<[u8; 4]>>,
}

impl PixelLayer {
    pub fn new(size: usize) -> Self {
        Self { size, cells: vec![None; size * size] }
    }

    pub fn is_empty(&self) -> bool {
        self.cells.iter().all(|c| c.is_none())
    }

    pub fn get(&self, x: usize, y: usize) -> Option<[u8; 4]> {
        if x < self.size && y < self.size {
            self.cells[y * self.size + x]
        } else {
            None
        }
    }

    pub fn set(&mut self, x: i32, y: i32, v: Option<[u8; 4]>) {
        if x >= 0 && y >= 0 && (x as usize) < self.size && (y as usize) < self.size {
            let i = y as usize * self.size + x as usize;
            self.cells[i] = v;
        }
    }

    pub fn clear(&mut self) {
        self.cells.iter_mut().for_each(|c| *c = None);
    }

    /// Nearest-neighbour resample to another grid size.
    pub fn resized(&self, new_size: usize) -> Self {
        let mut out = Self::new(new_size);
        if self.is_empty() {
            return out;
        }
        for y in 0..new_size {
            for x in 0..new_size {
                let sx = (x * self.size + self.size / 2) / new_size;
                let sy = (y * self.size + self.size / 2) / new_size;
                out.cells[y * new_size + x] = self.get(sx.min(self.size - 1), sy.min(self.size - 1));
            }
        }
        out
    }

    /// Flood fill the region of equal cells starting at (x, y).
    pub fn flood(&mut self, x: i32, y: i32, v: Option<[u8; 4]>) {
        if x < 0 || y < 0 || x as usize >= self.size || y as usize >= self.size {
            return;
        }
        let target = self.get(x as usize, y as usize);
        if target == v {
            return;
        }
        let mut stack = vec![(x, y)];
        while let Some((cx, cy)) = stack.pop() {
            if cx < 0 || cy < 0 || cx as usize >= self.size || cy as usize >= self.size {
                continue;
            }
            if self.get(cx as usize, cy as usize) != target {
                continue;
            }
            self.set(cx, cy, v);
            stack.push((cx + 1, cy));
            stack.push((cx - 1, cy));
            stack.push((cx, cy + 1));
            stack.push((cx, cy - 1));
        }
    }
}

/// A colour set: background (two stops) and the four symbol colours.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Palette {
    pub bg1: Rgb,
    pub bg2: Rgb,
    pub primary: Rgb,
    pub secondary: Rgb,
    pub detail: Rgb,
    pub highlight: Rgb,
}

impl Palette {
    pub fn apply(&self, spec: &mut IconSpec) {
        spec.bg1 = self.bg1;
        spec.bg2 = self.bg2;
        spec.primary = self.primary;
        spec.secondary = self.secondary;
        spec.detail = self.detail;
        spec.highlight = self.highlight;
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct IconSpec {
    // Symbol
    pub theme: Theme,
    pub motif: usize,
    /// Style of a Material icon (Filled, Outlined, Rounded, Sharp, Two tone).
    pub mstyle: MStyle,
    pub show_symbol: bool,
    pub style: SymbolStyle,
    pub primary: Rgb,
    pub secondary: Rgb,
    pub detail: Rgb,
    pub highlight: Rgb,
    /// Symbol size as a fraction of the icon.
    pub scale: f32,
    /// Degrees.
    pub rotation: f32,
    /// Fraction of the icon.
    pub offset: [f32; 2],
    pub flip: bool,

    // Background
    pub bg_shape: BgShape,
    pub fill: FillKind,
    pub bg1: Rgb,
    pub bg2: Rgb,
    pub bg_angle: f32,
    pub bg_size: f32,
    pub corner: f32,
    pub border: f32,
    pub border_color: Rgb,
    pub gloss: bool,

    // Effects
    pub shadow: f32,
    pub shadow_dist: f32,
    pub shadow_soft: f32,
    pub long_shadow: f32,
    pub outline: f32,
    pub outline_color: Rgb,
    /// 0 = off, otherwise the grid the whole icon is snapped to.
    pub pixelate: usize,
    pub hard_pixels: bool,

    // Hand painting
    pub pixels: PixelLayer,
}

impl Default for IconSpec {
    fn default() -> Self {
        Self {
            theme: Theme::Animals,
            motif: 0,
            mstyle: MStyle::Filled,
            show_symbol: true,
            style: SymbolStyle::Color,
            primary: [255, 159, 28],
            secondary: [255, 224, 181],
            detail: [43, 45, 66],
            highlight: [255, 255, 255],
            scale: 0.66,
            rotation: 0.0,
            offset: [0.0, 0.0],
            flip: false,
            bg_shape: BgShape::Squircle,
            fill: FillKind::Linear,
            bg1: [46, 196, 182],
            bg2: [27, 153, 139],
            bg_angle: 90.0,
            bg_size: 0.92,
            corner: 0.22,
            border: 0.0,
            border_color: [255, 255, 255],
            gloss: false,
            shadow: 0.35,
            shadow_dist: 0.025,
            shadow_soft: 0.5,
            long_shadow: 0.0,
            outline: 0.0,
            outline_color: [255, 255, 255],
            pixelate: 0,
            hard_pixels: true,
            pixels: PixelLayer::new(32),
        }
    }
}

impl IconSpec {
    /// A fully blank canvas for painting from scratch.
    pub fn blank() -> Self {
        Self {
            show_symbol: false,
            bg_shape: BgShape::None,
            shadow: 0.0,
            ..Default::default()
        }
    }
}
