use crate::prelude::*;
use core::fmt;
use skia_bindings::{self as sb, SkPath};

pub enum ClipOp {
    Difference,
    Intersect,
}

pub enum BlendMode {
    Clear,
    Src,
    Dst,
    SrcOver,
    DstOver,
    SrcIn,
    DstIn,
    SrcOut,
    DstOut,
    SrcAtop,
    DstAtop,
    Xor,
    Plus,
    Modulate,
    Screen,
    Overlay,
    Darken,
    Lighten,
    ColorDodge,
    ColorBurn,
    HardLight,
    SoftLight,
    Difference,
    Exclusion,
    Multiply,
    Hue,
    Saturation,
    Color,
    Luminosity,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PointMode {
    Points,
    Lines,
    Polygon,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ColorSpace {
    SRGB,
    ExtendedSRGB,
    DisplayP3,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub a: f64, // alpha channel (0.0 to 1.0)
    pub r: f64, // red channel (0.0 to 1.0)
    pub g: f64, // green channel (0.0 to 1.0)
    pub b: f64, // blue channel (0.0 to 1.0)
    pub color_space: ColorSpace,
}

impl Color {
    /// Create color from 32-bit ARGB integer format 0xAARRGGBB.
    pub const fn from_int(value: u32) -> Self {
        Self::from_argbc(
            ((value >> 24) & 0xff) as u8,
            ((value >> 16) & 0xff) as u8,
            ((value >> 8) & 0xff) as u8,
            (value & 0xff) as u8,
            ColorSpace::SRGB,
        )
    }

    /// Create from individual ARGB components as u8.
    /// Values are in 0 to 255 range
    pub const fn from_argb(a: u8, r: u8, g: u8, b: u8) -> Self {
        Self::from_argbc(a, r, g, b, ColorSpace::SRGB)
    }

    pub const fn from_argbc(a: u8, r: u8, g: u8, b: u8, color_space: ColorSpace) -> Self {
        Self {
            a: (a as f64) / 255.0,
            r: (r as f64) / 255.0,
            g: (g as f64) / 255.0,
            b: (b as f64) / 255.0,
            color_space,
        }
    }

    /// Create from RGB and opacity (alpha) in the 0.0 to 1.0 range.
    pub fn from_rgbo(r: u8, g: u8, b: u8, opacity: f64) -> Self {
        Self {
            a: opacity.clamp(0.0, 1.0),
            r: (r & 0xff) as f64 / 255.0,
            g: (g & 0xff) as f64 / 255.0,
            b: (b & 0xff) as f64 / 255.0,
            color_space: ColorSpace::SRGB,
        }
    }

    /// Helper: convert channel float to 8-bit int, clamped [0..255].
    fn float_to_int8(x: f64) -> u8 {
        (x.clamp(0.0, 1.0) * 255.0).round() as u8
    }

    /// Convert to ARGB 32-bit integer.
    pub fn to_argb32(&self) -> u32 {
        ((Self::float_to_int8(self.a) as u32) << 24)
            | ((Self::float_to_int8(self.r) as u32) << 16)
            | ((Self::float_to_int8(self.g) as u32) << 8)
            | (Self::float_to_int8(self.b) as u32)
    }

    /// Alpha channel, 8-bit.
    pub fn alpha_8bit(&self) -> u8 {
        Self::float_to_int8(self.a)
    }

    /// Red channel, 8-bit.
    pub fn red_8bit(&self) -> u8 {
        Self::float_to_int8(self.r)
    }

    /// Green channel, 8-bit.
    pub fn green_8bit(&self) -> u8 {
        Self::float_to_int8(self.g)
    }

    /// Blue channel, 8-bit.
    pub fn blue_8bit(&self) -> u8 {
        Self::float_to_int8(self.b)
    }

    /// Returns new Color with optional updated channels and optional color space.
    pub fn with_values(
        &self,
        alpha: Option<f64>,
        red: Option<f64>,
        green: Option<f64>,
        blue: Option<f64>,
        color_space: Option<ColorSpace>,
    ) -> Self {
        let mut new = *self;
        if let Some(a) = alpha {
            new.a = a;
        }
        if let Some(r) = red {
            new.r = r;
        }
        if let Some(g) = green {
            new.g = g;
        }
        if let Some(b) = blue {
            new.b = b;
        }
        if let Some(cs) = color_space {
            if cs != new.color_space {
                // Placeholder for color space conversion
                new.color_space = cs;
            }
        }
        new
    }

    pub fn with_alpha(&self, a: u8) -> Self {
        Self::from_argbc(
            a,
            self.red_8bit(),
            self.green_8bit(),
            self.blue_8bit(),
            self.color_space,
        )
    }

    pub fn with_opacity(&self, opacity: f64) -> Self {
        assert!((0.0..=1.0).contains(&opacity));
        self.with_alpha((opacity * 255.0).round() as u8)
    }

    pub fn with_red(&self, r: u8) -> Self {
        Self::from_argbc(
            self.alpha_8bit(),
            r,
            self.green_8bit(),
            self.blue_8bit(),
            self.color_space,
        )
    }

    pub fn with_green(&self, g: u8) -> Self {
        Self::from_argbc(
            self.alpha_8bit(),
            self.red_8bit(),
            g,
            self.blue_8bit(),
            self.color_space,
        )
    }

    pub fn with_blue(&self, b: u8) -> Self {
        Self::from_argbc(
            self.alpha_8bit(),
            self.red_8bit(),
            self.green_8bit(),
            b,
            self.color_space,
        )
    }

    /// Compute relative luminance (brightness) in range [0,1].
    pub fn compute_luminance(&self) -> f64 {
        fn linearize(component: f64) -> f64 {
            if component <= 0.03928 {
                component / 12.92
            } else {
                ((component + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * linearize(self.r) + 0.7152 * linearize(self.g) + 0.0722 * linearize(self.b)
    }

    /// Linearly interpolate between two colors.
    pub fn lerp(x: Option<Self>, y: Option<Self>, t: f64) -> Option<Self> {
        match (x, y) {
            (None, None) => None,
            (Some(c), None) => Some(Self::scale_alpha(&c, 1.0 - t)),
            (None, Some(c)) => Some(Self::scale_alpha(&c, t)),
            (Some(a), Some(b)) => {
                assert_eq!(a.color_space, b.color_space);
                Some(Self::from_rgba(
                    clamp(lerp_double(a.a, b.a, t), 0.0, 1.0),
                    clamp(lerp_double(a.r, b.r, t), 0.0, 1.0),
                    clamp(lerp_double(a.g, b.g, t), 0.0, 1.0),
                    clamp(lerp_double(a.b, b.b, t), 0.0, 1.0),
                    a.color_space,
                ))
            }
        }
    }

    fn from_rgba(a: f64, r: f64, g: f64, b: f64, color_space: ColorSpace) -> Self {
        Self {
            a,
            r,
            g,
            b,
            color_space,
        }
    }

    fn scale_alpha(color: &Color, factor: f64) -> Color {
        color.with_values(
            Some(clamp(color.a * factor, 0.0, 1.0)),
            None,
            None,
            None,
            None,
        )
    }

    /// Alpha blend foreground over background with SRC-over-DST compositing.
    pub fn alpha_blend(fg: Color, bg: Color) -> Color {
        assert_eq!(fg.color_space, bg.color_space);
        if fg.a == 0.0 {
            return bg;
        }
        let inv_alpha = 1.0 - fg.a;
        if bg.a == 1.0 {
            // Background opaque
            Color::from_rgba(
                1.0,
                fg.a * fg.r + inv_alpha * bg.r,
                fg.a * fg.g + inv_alpha * bg.g,
                fg.a * fg.b + inv_alpha * bg.b,
                fg.color_space,
            )
        } else {
            let back_alpha = bg.a * inv_alpha;
            let out_alpha = fg.a + back_alpha;
            assert!(out_alpha != 0.0);
            Color::from_rgba(
                out_alpha,
                (fg.r * fg.a + bg.r * back_alpha) / out_alpha,
                (fg.g * fg.a + bg.g * back_alpha) / out_alpha,
                (fg.b * fg.a + bg.b * back_alpha) / out_alpha,
                fg.color_space,
            )
        }
    }
}

fn clamp(value: f64, min: f64, max: f64) -> f64 {
    value.clamp(min, max)
}

fn lerp_double(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Color(alpha: {:.4}, red: {:.4}, green: {:.4}, blue: {:.4}, colorSpace: {:?})",
            self.a, self.r, self.g, self.b, self.color_space
        )
    }
}

//todo!()
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Paint {}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PathFillType {
    NonZero,
    EvenOdd,
}

//todo!()
pub struct PathMetrics {}

#[derive(Debug, Clone, PartialEq)]
pub enum PathCommand {
    MoveTo {
        x: f64,
        y: f64,
    },
    RelativeMoveTo {
        dx: f64,
        dy: f64,
    },
    LineTo {
        x: f64,
        y: f64,
    },
    RelativeLineTo {
        dx: f64,
        dy: f64,
    },
    QuadraticBezierTo {
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
    },
    RelativeQuadraticBezierTo {
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
    },
    CubicTo {
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        x3: f64,
        y3: f64,
    },
    RelativeCubicTo {
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        x3: f64,
        y3: f64,
    },
    ConicTo {
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        w: f64,
    },
    RelativeConicTo {
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        w: f64,
    },
    ArcTo {
        rect: Rect,
        start_angle: f64,
        sweep_angle: f64,
        force_move_to: bool,
    },
    ArcToPoint {
        arc_end: Offset,
        radius: Radius,
        rotation: f64,
        large_arc: bool,
        clock_wise: bool,
    },
    RelativeArcToPoint {
        arc_end_delta: Offset,
        radius: Radius,
        rotation: f64,
        large_arc: bool,
        clock_wise: bool,
    },
    AddRect {
        rect: Rect,
    },
    AddOval {
        oval: Rect,
    },
    AddArc {
        oval: Rect,
        start_angle: f64,
        sweep_angle: f64,
    },
    AddPolygon {
        points: Vec<Offset>,
        close: bool,
    },
    AddRRect {
        rrect: RRect,
    },
    AddRSuperellipse {
        rsuperellipse: RSuperellipse,
    },
    AddPath {
        path: Path,
        offset: Offset,
        matrix4: Option<Vec<f64>>,
    },
    ExtendWithPath {
        path: Path,
        offset: Offset,
        matrix4: Option<Vec<f64>>,
    },
    Close,
    Reset,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PathOperation {
    Difference,
    Intersect,
    Union,
    Xor,
    ReverseDifference,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Path {
    fill_type: PathFillType,
    commands: Vec<PathCommand>,
}

impl Path {
    pub fn new() -> Self {
        Self {
            fill_type: PathFillType::NonZero,
            commands: Vec::new(),
        }
    }

    pub fn form(source: &Path) -> Self {
        Self {
            fill_type: source.fill_type,
            commands: Vec::new(),
        }
    }

    pub fn fill_type(&self) -> PathFillType {
        self.fill_type
    }

    pub fn set_fill_type(&mut self, value: PathFillType) {
        self.fill_type = value;
    }

    pub fn move_to(&mut self, x: f64, y: f64) {
        self.commands.push(PathCommand::MoveTo { x, y });
    }

    pub fn relative_move_to(&mut self, dx: f64, dy: f64) {
        self.commands.push(PathCommand::RelativeMoveTo { dx, dy });
    }

    pub fn line_to(&mut self, x: f64, y: f64) {
        self.commands.push(PathCommand::LineTo { x, y });
    }

    pub fn relative_line_to(&mut self, dx: f64, dy: f64) {
        self.commands.push(PathCommand::RelativeLineTo { dx, dy });
    }

    pub fn quadratic_bezier_to(&mut self, x1: f64, y1: f64, x2: f64, y2: f64) {
        self.commands
            .push(PathCommand::QuadraticBezierTo { x1, y1, x2, y2 });
    }

    pub fn relative_quadratic_bezier_to(&mut self, x1: f64, y1: f64, x2: f64, y2: f64) {
        self.commands
            .push(PathCommand::RelativeQuadraticBezierTo { x1, y1, x2, y2 });
    }

    pub fn cubic_to(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, x3: f64, y3: f64) {
        self.commands.push(PathCommand::CubicTo {
            x1,
            y1,
            x2,
            y2,
            x3,
            y3,
        });
    }

    pub fn relative_cubic_to(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, x3: f64, y3: f64) {
        self.commands.push(PathCommand::RelativeCubicTo {
            x1,
            y1,
            x2,
            y2,
            x3,
            y3,
        });
    }

    pub fn conic_to(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, w: f64) {
        self.commands
            .push(PathCommand::ConicTo { x1, y1, x2, y2, w });
    }

    pub fn relative_conic_to(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, w: f64) {
        self.commands
            .push(PathCommand::RelativeConicTo { x1, y1, x2, y2, w });
    }

    pub fn arc_to(&mut self, rect: Rect, start_angle: f64, sweep_angle: f64, force_move_to: bool) {
        self.commands.push(PathCommand::ArcTo {
            rect,
            start_angle,
            sweep_angle,
            force_move_to,
        });
    }

    pub fn arc_to_point(
        &mut self,
        arc_end: Offset,
        radius: Radius,
        rotation: f64,
        large_arc: bool,
        clock_wise: bool,
    ) {
        self.commands.push(PathCommand::ArcToPoint {
            arc_end,
            radius,
            rotation,
            large_arc,
            clock_wise,
        });
    }

    pub fn relative_arc_to_point(
        &mut self,
        arc_end_delta: Offset,
        radius: Radius,
        rotation: f64,
        large_arc: bool,
        clock_wise: bool,
    ) {
        self.commands.push(PathCommand::RelativeArcToPoint {
            arc_end_delta,
            radius,
            rotation,
            large_arc,
            clock_wise,
        });
    }

    pub fn add_rect(&mut self, rect: Rect) {
        self.commands.push(PathCommand::AddRect { rect });
    }

    pub fn add_oval(&mut self, oval: Rect) {
        self.commands.push(PathCommand::AddOval { oval });
    }

    pub fn add_arc(&mut self, oval: Rect, start_angle: f64, sweep_angle: f64) {
        self.commands.push(PathCommand::AddArc {
            oval,
            start_angle,
            sweep_angle,
        });
    }

    pub fn add_polygon(&mut self, points: Vec<Offset>, close: bool) {
        self.commands
            .push(PathCommand::AddPolygon { points, close });
    }

    pub fn add_rrect(&mut self, rrect: RRect) {
        self.commands.push(PathCommand::AddRRect { rrect });
    }

    pub fn add_rsuperellipse(&mut self, rsuperellipse: RSuperellipse) {
        self.commands
            .push(PathCommand::AddRSuperellipse { rsuperellipse });
    }

    //todo!("Add Floatf64List")
    pub fn add_path(&mut self, path: Path, offset: Offset, matrix4: Option<Vec<f64>>) {
        self.commands.push(PathCommand::AddPath {
            path,
            offset,
            matrix4,
        });
    }

    pub fn extend_with_path(&mut self, path: Path, offset: Offset, matrix4: Option<Vec<f64>>) {
        self.commands.push(PathCommand::ExtendWithPath {
            path,
            offset,
            matrix4,
        });
    }

    pub fn close(&mut self) {
        self.commands.push(PathCommand::Close);
    }

    pub fn reset(&mut self) {
        self.commands.clear();
    }

    pub fn contains(&self, offset: Offset) -> bool {
        todo!()
    }

    pub fn shift(&self, offset: Offset) -> Path {
        todo!()
    }

    //todo!("Add Floatf64List")
    pub fn transform(&self, matrix: Vec<f64>) -> Path {
        todo!()
    }

    pub fn get_bounds(&self) -> Rect {
        todo!()
    }

    pub fn combine(&self) -> Path {
        todo!()
    }

    pub fn compute_metrics(&self) -> PathMetrics {
        todo!()
    }
}

// pub type Path = Handle<SkPath>;
// unsafe impl Send for Path {}

// impl NativeDrop for SkPath {
//     /// Releases ownership of any shared data and deletes data if [`Path`] is sole owner.
//     ///
//     /// example: <https://fiddle.skia.org/c/@Path_destructor>
//     fn drop(&mut self) {
//         unsafe { sb::C_SkPath_destruct(self) }
//     }
// }

// impl NativeClone for SkPath {
//     /// Constructs a copy of an existing path.
//     /// Copy constructor makes two paths identical by value. Internally, path and
//     /// the returned result share pointer values. The underlying verb array, [`Point`] array
//     /// and weights are copied when modified.
//     ///
//     /// Creating a [`Path`] copy is very efficient and never allocates memory.
//     /// [`Path`] are always copied by value from the interface; the underlying shared
//     /// pointers are not exposed.
//     ///
//     /// * `path` - [`Path`] to copy by value
//     ///
//     /// Returns: copy of [`Path`]
//     ///
//     /// example: <https://fiddle.skia.org/c/@Path_copy_const_SkPath>
//     fn clone(&self) -> Self {
//         unsafe { SkPath::new1(self) }
//     }
// }

// impl NativePartialEq for SkPath {
//     /// Compares a and b; returns `true` if [`path::FillType`], verb array, [`Point`] array, and weights
//     /// are equivalent.
//     ///
//     /// * `a` - [`Path`] to compare
//     /// * `b` - [`Path`] to compare
//     ///
//     /// Returns: `true` if [`Path`] pair are equivalent
//     fn eq(&self, rhs: &Self) -> bool {
//         unsafe { sb::C_SkPath_Equals(self, rhs) }
//     }
// }

// impl Default for Handle<SkPath> {
//     /// See [`Self::new()`]
//     fn default() -> Self {
//         Self::new()
//     }
// }

// impl Path {
//     pub fn new() -> Self {
//         Self {
//             fill_type: PathFillType::NonZero,
//             commands: Vec::new(),
//         }
//     }

//     pub fn form(source: &Path) -> Self {
//         Self {
//             fill_type: source.fill_type,
//             commands: Vec::new(),
//         }
//     }

//     pub fn fill_type(&self) -> PathFillType {
//         unsafe { sb::C_SkPath_getFillType(self.native()) }
//     }

//     /// Sets FillType, the rule used to fill [`Path`]. While there is no check
//     /// that ft is legal, values outside of FillType are not supported.
//     pub fn set_fill_type(&mut self, ft: PathFillType) -> &mut Self {
//         self.native_mut().set_fFillType(ft as _);
//         self
//     }

//     pub fn move_to(&mut self, x: f64, y: f64) {
//         self.commands.push(PathCommand::MoveTo { x, y });
//     }

//     pub fn relative_move_to(&mut self, dx: f64, dy: f64) {
//         self.commands.push(PathCommand::RelativeMoveTo { dx, dy });
//     }

//     pub fn line_to(&mut self, x: f64, y: f64) {
//         self.commands.push(PathCommand::LineTo { x, y });
//     }

//     pub fn relative_line_to(&mut self, dx: f64, dy: f64) {
//         self.commands.push(PathCommand::RelativeLineTo { dx, dy });
//     }

//     pub fn quadratic_bezier_to(&mut self, x1: f64, y1: f64, x2: f64, y2: f64) {
//         self.commands
//             .push(PathCommand::QuadraticBezierTo { x1, y1, x2, y2 });
//     }

//     pub fn relative_quadratic_bezier_to(&mut self, x1: f64, y1: f64, x2: f64, y2: f64) {
//         self.commands
//             .push(PathCommand::RelativeQuadraticBezierTo { x1, y1, x2, y2 });
//     }

//     pub fn cubic_to(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, x3: f64, y3: f64) {
//         self.commands.push(PathCommand::CubicTo {
//             x1,
//             y1,
//             x2,
//             y2,
//             x3,
//             y3,
//         });
//     }

//     pub fn relative_cubic_to(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, x3: f64, y3: f64) {
//         self.commands.push(PathCommand::RelativeCubicTo {
//             x1,
//             y1,
//             x2,
//             y2,
//             x3,
//             y3,
//         });
//     }

//     pub fn conic_to(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, w: f64) {
//         self.commands
//             .push(PathCommand::ConicTo { x1, y1, x2, y2, w });
//     }

//     pub fn relative_conic_to(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, w: f64) {
//         self.commands
//             .push(PathCommand::RelativeConicTo { x1, y1, x2, y2, w });
//     }

//     pub fn arc_to(&mut self, rect: Rect, start_angle: f64, sweep_angle: f64, force_move_to: bool) {
//         self.commands.push(PathCommand::ArcTo {
//             rect,
//             start_angle,
//             sweep_angle,
//             force_move_to,
//         });
//     }

//     pub fn arc_to_point(
//         &mut self,
//         arc_end: Offset,
//         radius: Radius,
//         rotation: f64,
//         large_arc: bool,
//         clock_wise: bool,
//     ) {
//         self.commands.push(PathCommand::ArcToPoint {
//             arc_end,
//             radius,
//             rotation,
//             large_arc,
//             clock_wise,
//         });
//     }

//     pub fn relative_arc_to_point(
//         &mut self,
//         arc_end_delta: Offset,
//         radius: Radius,
//         rotation: f64,
//         large_arc: bool,
//         clock_wise: bool,
//     ) {
//         self.commands.push(PathCommand::RelativeArcToPoint {
//             arc_end_delta,
//             radius,
//             rotation,
//             large_arc,
//             clock_wise,
//         });
//     }

//     pub fn add_rect(&mut self, rect: Rect) {
//         self.commands.push(PathCommand::AddRect { rect });
//     }

//     pub fn add_oval(&mut self, oval: Rect) {
//         self.commands.push(PathCommand::AddOval { oval });
//     }

//     pub fn add_arc(&mut self, oval: Rect, start_angle: f64, sweep_angle: f64) {
//         self.commands.push(PathCommand::AddArc {
//             oval,
//             start_angle,
//             sweep_angle,
//         });
//     }

//     pub fn add_polygon(&mut self, points: Vec<Offset>, close: bool) {
//         self.commands
//             .push(PathCommand::AddPolygon { points, close });
//     }

//     pub fn add_rrect(&mut self, rrect: RRect) {
//         self.commands.push(PathCommand::AddRRect { rrect });
//     }

//     pub fn add_rsuperellipse(&mut self, rsuperellipse: RSuperellipse) {
//         self.commands
//             .push(PathCommand::AddRSuperellipse { rsuperellipse });
//     }

//     //todo!("Add Floatf64List")
//     pub fn add_path(&mut self, path: Path, offset: Offset, matrix4: Option<Vec<f64>>) {
//         self.commands.push(PathCommand::AddPath {
//             path,
//             offset,
//             matrix4,
//         });
//     }

//     pub fn extend_with_path(&mut self, path: Path, offset: Offset, matrix4: Option<Vec<f64>>) {
//         self.commands.push(PathCommand::ExtendWithPath {
//             path,
//             offset,
//             matrix4,
//         });
//     }

//     pub fn close(&mut self) {
//         self.commands.push(PathCommand::Close);
//     }

//     pub fn reset(&mut self) {
//         self.commands.clear();
//     }

//     pub fn contains(&self, offset: Offset) -> bool {
//         todo!()
//     }

//     pub fn shift(&self, offset: Offset) -> Path {
//         todo!()
//     }

//     //todo!("Add Floatf64List")
//     pub fn transform(&self, matrix: Vec<f64>) -> Path {
//         todo!()
//     }

//     pub fn get_bounds(&self) -> Rect {
//         todo!()
//     }

//     pub fn combine(&self) -> Path {
//         todo!()
//     }

//     pub fn compute_metrics(&self) -> PathMetrics {
//         todo!()
//     }
// }

#[derive(Debug, Clone)]
pub struct Image {
    pub width: u64,
    pub height: u64,
    pub bytes: Vec<u8>,
}
