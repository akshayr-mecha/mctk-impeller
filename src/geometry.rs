use core::f64;

pub trait OffsetBase {
    fn dx(&self) -> f64;
    fn dy(&self) -> f64;

    fn is_infinite(&self) -> bool {
        self.dx() >= f64::INFINITY || self.dy() >= f64::INFINITY
    }

    fn is_finite(&self) -> bool {
        self.dx().is_finite() && self.dy().is_finite()
    }

    fn lt(&self, other: &Self) -> bool {
        self.dx() < other.dx() && self.dy() < other.dy()
    }

    fn le(&self, other: &Self) -> bool {
        self.dx() <= other.dx() && self.dy() <= other.dy()
    }

    fn gt(&self, other: &Self) -> bool {
        self.dx() > other.dx() && self.dy() > other.dy()
    }

    fn ge(&self, other: &Self) -> bool {
        self.dx() >= other.dx() && self.dy() >= other.dy()
    }

    fn eq(&self, other: &Self) -> bool {
        self.dx() == other.dx() && self.dy() == other.dy()
    }
}

// Helper struct for 2D coordinates
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Offset {
    pub dx: f64,
    pub dy: f64,
}

impl Offset {
    pub const ZERO: Offset = Offset { dx: 0.0, dy: 0.0 };
    pub const INFINITE: Offset = Offset {
        dx: f64::INFINITY,
        dy: f64::INFINITY,
    };

    pub const fn new(dx: f64, dy: f64) -> Self {
        Self { dx, dy }
    }

    pub fn from_direction(direction: f64, distance: f64) -> Self {
        Self {
            dx: distance * direction.cos(),
            dy: distance * direction.sin(),
        }
    }

    pub fn distance(&self) -> f64 {
        (self.dx * self.dx + self.dy * self.dy).sqrt()
    }
    pub fn distance_squared(&self) -> f64 {
        self.dx * self.dx + self.dy * self.dy
    }
    pub fn direction(&self) -> f64 {
        self.dy.atan2(self.dx)
    }

    pub fn scale(&self, scale_x: f64, scale_y: f64) -> Self {
        Self {
            dx: self.dx * scale_x,
            dy: self.dy * scale_y,
        }
    }

    pub fn translate(&self, tx: f64, ty: f64) -> Self {
        Self {
            dx: self.dx + tx,
            dy: self.dy + ty,
        }
    }

    pub fn trunc_div(&self, rhs: f64) -> Offset {
        Offset {
            dx: (self.dx / rhs).trunc(),
            dy: (self.dy / rhs).trunc(),
        }
    }

    pub fn lerp(a: Option<Offset>, b: Option<Offset>, t: f64) -> Option<Offset> {
        fn lerp_f64(a: f64, b: f64, t: f64) -> f64 {
            a + (b - a) * t
        }
        match (a, b) {
            (None, None) => None,
            (Some(a), None) => Some(a * (1.0 - t)),
            (None, Some(b)) => Some(b * t),
            (Some(a), Some(b)) => Some(Offset {
                dx: lerp_f64(a.dx, b.dx, t),
                dy: lerp_f64(a.dy, b.dy, t),
            }),
        }
    }
}

// Implement operator traits
impl Neg for Offset {
    type Output = Offset;
    fn neg(self) -> Offset {
        Offset::new(-self.dx, -self.dy)
    }
}
impl Add for Offset {
    type Output = Offset;
    fn add(self, other: Offset) -> Offset {
        Offset::new(self.dx + other.dx, self.dy + other.dy)
    }
}
impl Sub for Offset {
    type Output = Offset;
    fn sub(self, other: Offset) -> Offset {
        Offset::new(self.dx - other.dx, self.dy - other.dy)
    }
}
impl Mul<f64> for Offset {
    type Output = Offset;
    fn mul(self, rhs: f64) -> Offset {
        Offset::new(self.dx * rhs, self.dy * rhs)
    }
}
impl Div<f64> for Offset {
    type Output = Offset;
    fn div(self, rhs: f64) -> Offset {
        Offset::new(self.dx / rhs, self.dy / rhs)
    }
}
impl Rem<f64> for Offset {
    type Output = Offset;
    fn rem(self, rhs: f64) -> Offset {
        Offset::new(self.dx % rhs, self.dy % rhs)
    }
}

// Display implementation for debugging
impl fmt::Display for Offset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Offset({:.1}, {:.1})", self.dx, self.dy)
    }
}

impl OffsetBase for Offset {
    fn dx(&self) -> f64 {
        self.dx
    }

    fn dy(&self) -> f64 {
        self.dy
    }
}

// Helper struct for width and height

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

impl OffsetBase for Size {
    fn dx(&self) -> f64 {
        self.width
    }
    fn dy(&self) -> f64 {
        self.height
    }
}

impl Size {
    pub const ZERO: Size = Size {
        width: 0.0,
        height: 0.0,
    };
    pub const INFINITE: Size = Size {
        width: f64::INFINITY,
        height: f64::INFINITY,
    };

    pub const fn new(width: f64, height: f64) -> Self {
        Self { width, height }
    }

    pub fn copy(source: &Size) -> Self {
        Size::new(source.width, source.height)
    }

    pub const fn square(dimension: f64) -> Self {
        Self {
            width: dimension,
            height: dimension,
        }
    }

    pub const fn from_width(width: f64) -> Self {
        Self {
            width,
            height: f64::INFINITY,
        }
    }

    pub const fn from_height(height: f64) -> Self {
        Self {
            width: f64::INFINITY,
            height,
        }
    }

    pub const fn from_radius(radius: f64) -> Self {
        Self {
            width: radius * 2.0,
            height: radius * 2.0,
        }
    }

    pub fn aspect_ratio(&self) -> f64 {
        if self.height != 0.0 {
            self.width / self.height
        } else if self.width > 0.0 {
            f64::INFINITY
        } else if self.width < 0.0 {
            f64::NEG_INFINITY
        } else {
            0.0
        }
    }

    pub fn is_empty(&self) -> bool {
        self.width <= 0.0 || self.height <= 0.0
    }

    pub fn shortest_side(&self) -> f64 {
        self.width.abs().min(self.height.abs())
    }

    pub fn longest_side(&self) -> f64 {
        self.width.abs().max(self.height.abs())
    }

    pub fn top_left(&self, origin: Offset) -> Offset {
        origin
    }
    pub fn top_center(&self, origin: Offset) -> Offset {
        Offset::new(origin.dx + self.width / 2.0, origin.dy)
    }
    pub fn top_right(&self, origin: Offset) -> Offset {
        Offset::new(origin.dx + self.width, origin.dy)
    }
    pub fn center_left(&self, origin: Offset) -> Offset {
        Offset::new(origin.dx, origin.dy + self.height / 2.0)
    }
    pub fn center(&self, origin: Offset) -> Offset {
        Offset::new(origin.dx + self.width / 2.0, origin.dy + self.height / 2.0)
    }
    pub fn center_right(&self, origin: Offset) -> Offset {
        Offset::new(origin.dx + self.width, origin.dy + self.height / 2.0)
    }
    pub fn bottom_left(&self, origin: Offset) -> Offset {
        Offset::new(origin.dx, origin.dy + self.height)
    }
    pub fn bottom_center(&self, origin: Offset) -> Offset {
        Offset::new(origin.dx + self.width / 2.0, origin.dy + self.height)
    }
    pub fn bottom_right(&self, origin: Offset) -> Offset {
        Offset::new(origin.dx + self.width, origin.dy + self.height)
    }

    pub fn contains(&self, offset: Offset) -> bool {
        offset.dx >= 0.0 && offset.dx < self.width && offset.dy >= 0.0 && offset.dy < self.height
    }

    pub fn flipped(&self) -> Size {
        Size::new(self.height, self.width)
    }

    pub fn lerp(a: Option<Size>, b: Option<Size>, t: f64) -> Option<Size> {
        let lerp_f64 = |x: f64, y: f64, t: f64| x + (y - x) * t;
        match (a, b) {
            (None, None) => None,
            (Some(a), None) => Some(a * (1.0 - t)),
            (None, Some(b)) => Some(b * t),
            (Some(a), Some(b)) => Some(Size::new(
                lerp_f64(a.width, b.width, t),
                lerp_f64(a.height, b.height, t),
            )),
        }
    }
}

// Arithmetic and comparison operator overloads
impl Sub for Size {
    type Output = Offset;
    fn sub(self, other: Size) -> Offset {
        Offset::new(self.width - other.width, self.height - other.height)
    }
}
impl Sub<Offset> for Size {
    type Output = Size;
    fn sub(self, other: Offset) -> Size {
        Size::new(self.width - other.dx, self.height - other.dy)
    }
}
impl Add<Offset> for Size {
    type Output = Size;
    fn add(self, other: Offset) -> Size {
        Size::new(self.width + other.dx, self.height + other.dy)
    }
}
impl Mul<f64> for Size {
    type Output = Size;
    fn mul(self, rhs: f64) -> Size {
        Size::new(self.width * rhs, self.height * rhs)
    }
}
impl Div<f64> for Size {
    type Output = Size;
    fn div(self, rhs: f64) -> Size {
        Size::new(self.width / rhs, self.height / rhs)
    }
}
impl Rem<f64> for Size {
    type Output = Size;
    fn rem(self, rhs: f64) -> Size {
        Size::new(self.width % rhs, self.height % rhs)
    }
}
impl Size {
    // Integer (truncating) division operator
    pub fn trunc_div(&self, rhs: f64) -> Size {
        Size::new((self.width / rhs).trunc(), (self.height / rhs).trunc())
    }
}

// Hashing
impl Hash for Size {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.width.to_bits().hash(state);
        self.height.to_bits().hash(state);
    }
}

// Display
impl fmt::Display for Size {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Size({:.1}, {:.1})", self.width, self.height)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
}

impl Rect {
    // Construct a rectangle from its left, top, right, and bottom edges.
    pub const fn from_ltrb(left: f64, top: f64, right: f64, bottom: f64) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    // Construct from left, top, width, height.
    pub fn from_ltwh(left: f64, top: f64, width: f64, height: f64) -> Self {
        Self::from_ltrb(left, top, left + width, top + height)
    }

    // Construct that bounds a circle
    pub fn from_circle(center: Offset, radius: f64) -> Self {
        Self::from_center(center, radius * 2.0, radius * 2.0)
    }

    // Construct from center, width, height
    pub fn from_center(center: Offset, width: f64, height: f64) -> Self {
        let half_w = width / 2.0;
        let half_h = height / 2.0;
        Self::from_ltrb(
            center.dx - half_w,
            center.dy - half_h,
            center.dx + half_w,
            center.dy + half_h,
        )
    }

    // Smallest rectangle enclosing two points
    pub fn from_points(a: Offset, b: Offset) -> Self {
        Self::from_ltrb(
            a.dx.min(b.dx),
            a.dy.min(b.dy),
            a.dx.max(b.dx),
            a.dy.max(b.dy),
        )
    }

    pub fn width(&self) -> f64 {
        self.right - self.left
    }

    pub fn height(&self) -> f64 {
        self.bottom - self.top
    }

    pub fn size(&self) -> Size {
        Size::new(self.width(), self.height())
    }

    pub fn has_nan(&self) -> bool {
        self.left.is_nan() || self.top.is_nan() || self.right.is_nan() || self.bottom.is_nan()
    }

    pub const ZERO: Self = Self::from_ltrb(0.0, 0.0, 0.0, 0.0);
    pub const GIANT_SCALAR: f64 = 1e9;

    pub const LARGEST: Self = Self::from_ltrb(
        -Self::GIANT_SCALAR,
        -Self::GIANT_SCALAR,
        Self::GIANT_SCALAR,
        Self::GIANT_SCALAR,
    );

    pub fn is_infinite(&self) -> bool {
        self.left.is_infinite()
            || self.top.is_infinite()
            || self.right.is_infinite()
            || self.bottom.is_infinite()
    }

    pub fn is_finite(&self) -> bool {
        self.left.is_finite()
            && self.top.is_finite()
            && self.right.is_finite()
            && self.bottom.is_finite()
    }

    pub fn is_empty(&self) -> bool {
        self.left >= self.right || self.top >= self.bottom
    }

    pub fn shift(&self, offset: Offset) -> Self {
        Self::from_ltrb(
            self.left + offset.dx,
            self.top + offset.dy,
            self.right + offset.dx,
            self.bottom + offset.dy,
        )
    }

    pub fn translate(&self, tx: f64, ty: f64) -> Self {
        Self::from_ltrb(
            self.left + tx,
            self.top + ty,
            self.right + tx,
            self.bottom + ty,
        )
    }

    pub fn inflate(&self, delta: f64) -> Self {
        Self::from_ltrb(
            self.left - delta,
            self.top - delta,
            self.right + delta,
            self.bottom + delta,
        )
    }

    pub fn deflate(&self, delta: f64) -> Self {
        self.inflate(-delta)
    }

    pub fn intersect(&self, other: &Rect) -> Self {
        Self::from_ltrb(
            self.left.max(other.left),
            self.top.max(other.top),
            self.right.min(other.right),
            self.bottom.min(other.bottom),
        )
    }

    pub fn expand_to_include(&self, other: &Rect) -> Self {
        Self::from_ltrb(
            self.left.min(other.left),
            self.top.min(other.top),
            self.right.max(other.right),
            self.bottom.max(other.bottom),
        )
    }

    pub fn overlaps(&self, other: &Rect) -> bool {
        !(self.right <= other.left
            || other.right <= self.left
            || self.bottom <= other.top
            || other.bottom <= self.top)
    }

    pub fn shortest_side(&self) -> f64 {
        self.width().abs().min(self.height().abs())
    }

    pub fn longest_side(&self) -> f64 {
        self.width().abs().max(self.height().abs())
    }

    pub fn top_left(&self) -> Offset {
        Offset::new(self.left, self.top)
    }

    pub fn top_center(&self) -> Offset {
        Offset::new(self.left + self.width() / 2.0, self.top)
    }

    pub fn top_right(&self) -> Offset {
        Offset::new(self.right, self.top)
    }

    pub fn center_left(&self) -> Offset {
        Offset::new(self.left, self.top + self.height() / 2.0)
    }

    pub fn center(&self) -> Offset {
        Offset::new(
            self.left + self.width() / 2.0,
            self.top + self.height() / 2.0,
        )
    }

    pub fn center_right(&self) -> Offset {
        Offset::new(self.right, self.top + self.height() / 2.0)
    }

    pub fn bottom_left(&self) -> Offset {
        Offset::new(self.left, self.bottom)
    }

    pub fn bottom_center(&self) -> Offset {
        Offset::new(self.left + self.width() / 2.0, self.bottom)
    }

    pub fn bottom_right(&self) -> Offset {
        Offset::new(self.right, self.bottom)
    }

    pub fn contains(&self, offset: Offset) -> bool {
        offset.dx >= self.left
            && offset.dx < self.right
            && offset.dy >= self.top
            && offset.dy < self.bottom
    }

    pub fn lerp(a: Option<Self>, b: Option<Self>, t: f64) -> Option<Self> {
        let lerp_f64 = |a: f64, b: f64, t: f64| a + (b - a) * t;

        match (a, b) {
            (None, None) => None,
            (Some(a), None) => Some(Self::from_ltrb(
                a.left * (1.0 - t),
                a.top * (1.0 - t),
                a.right * (1.0 - t),
                a.bottom * (1.0 - t),
            )),
            (None, Some(b)) => Some(Self::from_ltrb(
                b.left * t,
                b.top * t,
                b.right * t,
                b.bottom * t,
            )),
            (Some(a), Some(b)) => Some(Self::from_ltrb(
                lerp_f64(a.left, b.left, t),
                lerp_f64(a.top, b.top, t),
                lerp_f64(a.right, b.right, t),
                lerp_f64(a.bottom, b.bottom, t),
            )),
        }
    }
}

// Implement Display for Rect for easier debugging
use std::fmt;
use std::hash::{Hash, Hasher};
use std::ops::{Add, Div, Mul, Neg, Rem, Sub};
impl fmt::Display for Rect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Rect::from_ltrb({:.1}, {:.1}, {:.1}, {:.1})",
            self.left, self.top, self.right, self.bottom
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Radius {
    pub x: f64,
    pub y: f64,
}

impl Radius {
    pub const ZERO: Self = Self { x: 0., y: 0. };
    pub fn elliptical(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn circular(radius: f64) -> Self {
        Self::elliptical(radius, radius)
    }

    pub fn clamp(&self, minimum: Option<Radius>, maximum: Option<Radius>) -> Self {
        let minimum = minimum.unwrap_or(Radius::circular(f64::NEG_INFINITY));
        let maximum = maximum.unwrap_or(Radius::circular(f64::INFINITY));
        return Self::elliptical(
            f64::clamp(self.x, minimum.x, maximum.x),
            f64::clamp(self.y, minimum.y, maximum.y),
        );
    }

    pub fn clamp_values(
        &self,
        minimum_x: Option<f64>,
        minimum_y: Option<f64>,
        maximum_x: Option<f64>,
        maximum_y: Option<f64>,
    ) -> Self {
        let minimum_x = minimum_x.unwrap_or(f64::NEG_INFINITY);
        let minimum_y = minimum_y.unwrap_or(f64::NEG_INFINITY);
        let maximum_x = maximum_x.unwrap_or(f64::INFINITY);
        let maximum_y = maximum_y.unwrap_or(f64::INFINITY);
        return Self::elliptical(
            f64::clamp(self.x, minimum_x, maximum_x),
            f64::clamp(self.y, minimum_y, maximum_y),
        );
    }

    pub fn lerp(a: Option<Self>, b: Option<Self>, t: f64) -> Option<Self> {
        if b.is_none() {
            if a.is_none() {
                return None;
            } else {
                let k: f64 = 1.0 - t;
                return Some(Self::elliptical(a.unwrap().x * k, a.unwrap().y * k));
            }
        } else {
            if a.is_none() {
                return Some(Self::elliptical(b.unwrap().x * t, b.unwrap().y * t));
            } else {
                return Some(Self::elliptical(
                    lerp(a.unwrap().x, b.unwrap().x, t),
                    lerp(a.unwrap().y, b.unwrap().y, t),
                ));
            }
        }
    }

    pub fn to_string(&self) -> String {
        if self.x == self.y {
            return format!("Radius::circular({:1})", self.x);
        }
        format!("Radius::elliptical({:1}, {:1})", self.x, self.y)
    }
}

impl Neg for Radius {
    type Output = Radius;
    fn neg(self) -> Self::Output {
        Self::elliptical(-self.x, -self.y)
    }
}

impl Sub for Radius {
    type Output = Radius;
    fn sub(self, other: Self) -> Self::Output {
        Self::elliptical(self.x - other.x, self.y - other.y)
    }
}

impl Add for Radius {
    type Output = Radius;
    fn add(self, other: Self) -> Self::Output {
        Self::elliptical(self.x + other.x, self.y + other.y)
    }
}

impl Mul<f64> for Radius {
    type Output = Radius;
    fn mul(self, operand: f64) -> Self::Output {
        Self::elliptical(self.x * operand, self.y * operand)
    }
}

impl Div<f64> for Radius {
    type Output = Radius;

    fn div(self, operand: f64) -> Self::Output {
        Self::elliptical(self.x / operand, self.y / operand)
    }
}

impl Rem<f64> for Radius {
    type Output = Radius;
    fn rem(self, operand: f64) -> Self::Output {
        Self::elliptical(self.x % operand, self.y % operand)
    }
}

pub trait RRectLike: Sized + fmt::Debug + Clone {
    fn create(
        left: f64,
        top: f64,
        right: f64,
        bottom: f64,
        tl_radius_x: f64,
        tl_radius_y: f64,
        tr_radius_x: f64,
        tr_radius_y: f64,
        br_radius_x: f64,
        br_radius_y: f64,
        bl_radius_x: f64,
        bl_radius_y: f64,
    ) -> Self;
    fn left(&self) -> f64;
    fn top(&self) -> f64;
    fn right(&self) -> f64;
    fn bottom(&self) -> f64;
    fn tl_radius_x(&self) -> f64;
    fn tl_radius_y(&self) -> f64;
    fn tl_radius(&self) -> Radius {
        Radius::elliptical(self.tl_radius_x(), self.tl_radius_y())
    }
    fn tr_radius_x(&self) -> f64;
    fn tr_radius_y(&self) -> f64;

    fn tr_radius(&self) -> Radius {
        Radius::elliptical(self.tr_radius_x(), self.tr_radius_y())
    }

    fn br_radius_x(&self) -> f64;
    fn br_radius_y(&self) -> f64;
    fn br_radius(&self) -> Radius {
        Radius::elliptical(self.br_radius_x(), self.br_radius_y())
    }

    fn bl_radius_x(&self) -> f64;
    fn bl_radius_y(&self) -> f64;
    fn bl_radius(&self) -> Radius {
        Radius::elliptical(self.bl_radius_x(), self.bl_radius_y())
    }

    fn shift(&self, offset: Offset) -> Self {
        Self::create(
            self.left() + offset.dx,
            self.top() + offset.dy,
            self.right() + offset.dx,
            self.bottom() + offset.dy,
            self.tl_radius_x(),
            self.tl_radius_y(),
            self.tr_radius_x(),
            self.tr_radius_y(),
            self.br_radius_x(),
            self.br_radius_y(),
            self.bl_radius_x(),
            self.bl_radius_y(),
        )
    }

    fn inflate(&self, delta: f64) -> Self {
        Self::create(
            self.left() - delta,
            self.top() - delta,
            self.right() + delta,
            self.bottom() + delta,
            f64::max(0., self.tl_radius_x() + delta),
            f64::max(0., self.tl_radius_y() + delta),
            f64::max(0., self.tr_radius_x() + delta),
            f64::max(0., self.tr_radius_y() + delta),
            f64::max(0., self.br_radius_x() + delta),
            f64::max(0., self.br_radius_y() + delta),
            f64::max(0., self.bl_radius_x() + delta),
            f64::max(0., self.bl_radius_y() + delta),
        )
    }

    fn deflate(&self, delta: f64) -> Self {
        self.inflate(-delta)
    }

    fn width(&self) -> f64 {
        self.right() - self.left()
    }

    fn height(&self) -> f64 {
        self.bottom() - self.top()
    }

    fn outer_rect(&self) -> Rect {
        Rect::from_ltrb(self.left(), self.top(), self.right(), self.bottom())
    }

    fn safe_inner_rect(&self) -> Rect {
        let k_inset_factor = 0.29289321881; // 1-cos(pi/4)
        let left_radius = f64::max(self.bl_radius_x(), self.tl_radius_x());
        let top_radius = f64::max(self.tl_radius_y(), self.tr_radius_y());
        let right_radius = f64::max(self.br_radius_x(), self.tr_radius_x());
        let bottom_radius = f64::max(self.bl_radius_y(), self.br_radius_y());

        Rect::from_ltrb(
            self.left() + left_radius * k_inset_factor,
            self.top() - top_radius * k_inset_factor,
            self.right() - right_radius * k_inset_factor,
            self.bottom() - bottom_radius * k_inset_factor,
        )
    }

    fn middle_rect(&self) -> Rect {
        let left_radius = f64::max(self.bl_radius_x(), self.tl_radius_x());
        let top_radius = f64::max(self.tl_radius_y(), self.tr_radius_y());
        let right_radius = f64::max(self.tr_radius_x(), self.br_radius_x());
        let bottom_radius = f64::max(self.br_radius_y(), self.bl_radius_y());
        Rect::from_ltrb(
            self.left() + left_radius,
            self.top() + top_radius,
            self.right() - right_radius,
            self.bottom() - bottom_radius,
        )
    }

    fn wide_middle_rect(&self) -> Rect {
        let top_radius = f64::max(self.tl_radius_y(), self.tr_radius_y());
        let bottom_radius = f64::max(self.br_radius_y(), self.bl_radius_y());
        Rect::from_ltrb(
            self.left(),
            self.top() + top_radius,
            self.right(),
            self.bottom() - bottom_radius,
        )
    }

    fn tall_middle_rect(&self) -> Rect {
        let left_radius = f64::max(self.bl_radius_x(), self.tl_radius_x());
        let right_radius = f64::max(self.tr_radius_x(), self.br_radius_x());
        Rect::from_ltrb(
            self.left() + left_radius,
            self.top(),
            self.right() - right_radius,
            self.bottom(),
        )
    }

    fn is_empty(&self) -> bool {
        self.left() >= self.right() || self.top() >= self.bottom()
    }

    fn is_finite(&self) -> bool {
        self.left().is_finite()
            && self.top().is_finite()
            && self.right().is_finite()
            && self.bottom().is_finite()
    }

    fn is_stadium(&self) -> bool {
        self.tl_radius() == self.tr_radius()
            && self.tr_radius() == self.br_radius()
            && self.br_radius() == self.bl_radius()
            && (self.width() <= 2.0 * self.tl_radius_x()
                || self.height() <= 2.0 * self.tl_radius_y())
    }

    fn is_ellipse(&self) -> bool {
        self.tl_radius() == self.tr_radius()
            && self.tr_radius() == self.br_radius()
            && self.br_radius() == self.bl_radius()
            && self.width() <= 2.0 * self.tl_radius_x()
            && self.height() <= 2.0 * self.tl_radius_y()
    }

    fn is_circle(&self) -> bool {
        self.width() == self.height() && self.is_ellipse()
    }

    fn shortest_side(&self) -> f64 {
        f64::min(self.width().abs(), self.height().abs())
    }

    fn longest_side(&self) -> f64 {
        f64::max(self.width().abs(), self.height().abs())
    }

    fn has_nan(&self) -> bool {
        self.left().is_nan()
            || self.top().is_nan()
            || self.right().is_nan()
            || self.bottom().is_nan()
            || self.tl_radius_x().is_nan()
            || self.tl_radius_y().is_nan()
            || self.tr_radius_x().is_nan()
            || self.tr_radius_y().is_nan()
            || self.br_radius_x().is_nan()
            || self.br_radius_y().is_nan()
            || self.bl_radius_x().is_nan()
            || self.bl_radius_y().is_nan()
    }

    fn center(&self) -> Offset {
        Offset::new(
            self.left() + self.width() / 2.0,
            self.top() + self.height() / 2.0,
        )
    }

    fn get_min(&self, min: f64, radius1: f64, radius2: f64, limit: f64) -> f64 {
        let sum: f64 = radius1 + radius2;
        if sum > limit && sum != 0. {
            return f64::min(min, limit / sum);
        }
        min
    }

    fn scale_radii(&self) -> Self {
        let mut scale = 1.0;
        scale = self.get_min(scale, self.bl_radius_y(), self.tl_radius_y(), self.height());
        scale = self.get_min(scale, self.tl_radius_x(), self.tr_radius_x(), self.width());
        scale = self.get_min(scale, self.tl_radius_y(), self.br_radius_y(), self.height());
        scale = self.get_min(scale, self.br_radius_x(), self.bl_radius_x(), self.width());

        assert!(scale >= 0.);

        if scale < 1.0 {
            return Self::create(
                self.left(),
                self.top(),
                self.right(),
                self.bottom(),
                self.tl_radius_x() * scale,
                self.tl_radius_y() * scale,
                self.tr_radius_x() * scale,
                self.tr_radius_y() * scale,
                self.br_radius_x() * scale,
                self.br_radius_y() * scale,
                self.bl_radius_x() * scale,
                self.bl_radius_y() * scale,
            );
        }
        Self::create(
            self.left(),
            self.top(),
            self.right(),
            self.bottom(),
            self.tl_radius_x(),
            self.tl_radius_y(),
            self.tr_radius_x(),
            self.tr_radius_y(),
            self.br_radius_x(),
            self.br_radius_y(),
            self.bl_radius_x(),
            self.bl_radius_y(),
        )
    }

    fn lerp_to(&self, b: Option<Self>, t: f64) -> Option<Self> {
        if let Some(b) = b {
            Some(Self::create(
                lerp(self.left(), b.left(), t),
                lerp(self.top(), b.top(), t),
                lerp(self.right(), b.right(), t),
                lerp(self.bottom(), b.bottom(), t),
                f64::max(0., lerp(self.tl_radius_x(), b.tl_radius_x(), t)),
                f64::max(0., lerp(self.tl_radius_y(), b.tl_radius_y(), t)),
                f64::max(0., lerp(self.tr_radius_x(), b.tr_radius_x(), t)),
                f64::max(0., lerp(self.tr_radius_y(), b.tr_radius_y(), t)),
                f64::max(0., lerp(self.br_radius_x(), b.br_radius_x(), t)),
                f64::max(0., lerp(self.br_radius_y(), b.br_radius_y(), t)),
                f64::max(0., lerp(self.bl_radius_x(), b.bl_radius_x(), t)),
                f64::max(0., lerp(self.bl_radius_y(), b.bl_radius_y(), t)),
            ))
        } else {
            let k = 1.0 - t;
            Some(Self::create(
                self.left() * k,
                self.top() * k,
                self.right() * k,
                self.bottom() * k,
                f64::max(0., self.tl_radius_x() * k),
                f64::max(0., self.tl_radius_y() * k),
                f64::max(0., self.tr_radius_x() * k),
                f64::max(0., self.tr_radius_y() * k),
                f64::max(0., self.br_radius_x() * k),
                f64::max(0., self.br_radius_y() * k),
                f64::max(0., self.bl_radius_x() * k),
                f64::max(0., self.bl_radius_y() * k),
            ))
        }
    }

    fn to_string(&self, name: &str) -> String {
        let rect: String = format!(
            "left: {}, top: {}, right: {}, bottom: {}",
            self.left(),
            self.top(),
            self.right(),
            self.bottom()
        );

        format!("{}: {}", name, rect)
    }
}

pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a * (1.0 - t) + b * t
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RRect {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub tl_radius_x: f64,
    pub tl_radius_y: f64,
    pub tr_radius_x: f64,
    pub tr_radius_y: f64,
    pub br_radius_x: f64,
    pub br_radius_y: f64,
    pub bl_radius_x: f64,
    pub bl_radius_y: f64,
}

impl RRect {
    pub const ZERO: Self = Self {
        left: 0.,
        top: 0.,
        right: 0.,
        bottom: 0.,
        tl_radius_x: 0.,
        tl_radius_y: 0.,
        tr_radius_x: 0.,
        tr_radius_y: 0.,
        br_radius_x: 0.,
        br_radius_y: 0.,
        bl_radius_x: 0.,
        bl_radius_y: 0.,
    };

    pub fn raw(
        left: f64,
        top: f64,
        right: f64,
        bottom: f64,
        tl_radius_x: f64,
        tl_radius_y: f64,
        tr_radius_x: f64,
        tr_radius_y: f64,
        br_radius_x: f64,
        br_radius_y: f64,
        bl_radius_x: f64,
        bl_radius_y: f64,
    ) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
            tl_radius_x,
            tl_radius_y,
            tr_radius_x,
            tr_radius_y,
            br_radius_x,
            br_radius_y,
            bl_radius_x,
            bl_radius_y,
        }
    }

    pub fn from_ltrbxy(
        left: f64,
        top: f64,
        right: f64,
        bottom: f64,
        radius_x: f64,
        radius_y: f64,
    ) -> Self {
        Self::raw(
            left, top, right, bottom, radius_x, radius_y, radius_x, radius_y, radius_x, radius_y,
            radius_x, radius_y,
        )
    }

    pub fn from_ltrbr(left: f64, top: f64, right: f64, bottom: f64, radius: Radius) -> Self {
        Self::raw(
            left, top, right, bottom, radius.x, radius.y, radius.x, radius.y, radius.x, radius.y,
            radius.x, radius.y,
        )
    }

    pub fn from_rect_xy(rect: Rect, radius_x: f64, radius_y: f64) -> Self {
        Self::raw(
            rect.left,
            rect.top,
            rect.right,
            rect.bottom,
            radius_x,
            radius_y,
            radius_x,
            radius_y,
            radius_x,
            radius_y,
            radius_x,
            radius_y,
        )
    }

    pub fn from_rect_and_radius(rect: Rect, radius: Radius) -> Self {
        Self::raw(
            rect.left,
            rect.top,
            rect.right,
            rect.bottom,
            radius.x,
            radius.y,
            radius.x,
            radius.y,
            radius.x,
            radius.y,
            radius.x,
            radius.y,
        )
    }

    pub fn from_ltrb_and_corners(
        left: f64,
        top: f64,
        right: f64,
        bottom: f64,
        top_left: Radius,
        top_right: Radius,
        bottom_right: Radius,
        bottom_left: Radius,
    ) -> Self {
        Self::raw(
            left,
            top,
            right,
            bottom,
            top_left.x,
            top_left.y,
            top_right.x,
            top_right.y,
            bottom_right.x,
            bottom_right.y,
            bottom_left.x,
            bottom_left.y,
        )
    }

    pub fn from_rect_and_corners(
        rect: Rect,
        top_left: Radius,
        top_right: Radius,
        bottom_right: Radius,
        bottom_left: Radius,
    ) -> Self {
        Self::raw(
            rect.left,
            rect.top,
            rect.right,
            rect.bottom,
            top_left.x,
            top_left.y,
            top_right.x,
            top_right.y,
            bottom_right.x,
            bottom_right.y,
            bottom_left.x,
            bottom_left.y,
        )
    }

    //todo!("create Float32List")
    pub fn get_value32(&self) -> Vec<f32> {
        let mut result = Vec::new();
        result.push(self.left as f32);
        result.push(self.top as f32);
        result.push(self.right as f32);
        result.push(self.bottom as f32);
        result.push(self.tl_radius_x as f32);
        result.push(self.tl_radius_y as f32);
        result.push(self.tr_radius_x as f32);
        result.push(self.tr_radius_y as f32);
        result.push(self.br_radius_x as f32);
        result.push(self.br_radius_y as f32);
        result.push(self.bl_radius_x as f32);
        result.push(self.bl_radius_y as f32);
        result
    }

    pub fn contains(&self, point: Offset) -> bool {
        if point.dx < self.left
            || point.dx >= self.right
            || point.dy < self.top
            || point.dy >= self.bottom
        {
            return false;
        }

        let scaled: Self = self.scale_radii();

        let mut x: f64;
        let mut y: f64;
        let mut radius_x: f64;
        let mut radius_y: f64;

        // check whether point is in one of the rounded corner areas
        // x, y -> translate to ellipse center
        if point.dx < self.left + scaled.tl_radius_x && point.dy < self.top + scaled.tl_radius_y {
            x = point.dx - self.left - scaled.tl_radius_x;
            y = point.dy - self.top - scaled.tl_radius_y;
            radius_x = scaled.tl_radius_x;
            radius_y = scaled.tl_radius_y;
        } else if point.dx > self.right - scaled.tr_radius_x
            && point.dy < self.top + scaled.tr_radius_y
        {
            x = point.dx - self.right + scaled.tr_radius_x;
            y = point.dy - self.top - scaled.tr_radius_y;
            radius_x = scaled.tr_radius_x;
            radius_y = scaled.tr_radius_y;
        } else if point.dx > self.right - scaled.br_radius_x
            && point.dy > self.bottom - scaled.br_radius_y
        {
            x = point.dx - self.right + scaled.br_radius_x;
            y = point.dy - self.bottom + scaled.br_radius_y;
            radius_x = scaled.br_radius_x;
            radius_y = scaled.br_radius_y;
        } else if point.dx < self.left + scaled.bl_radius_x
            && point.dy > self.bottom - scaled.bl_radius_y
        {
            x = point.dx - self.left - scaled.bl_radius_x;
            y = point.dy - self.bottom + scaled.bl_radius_y;
            radius_x = scaled.bl_radius_x;
            radius_y = scaled.bl_radius_y;
        } else {
            return true; // inside and not within the rounded corner area
        }
        x = x / radius_x;
        y = y / radius_y;
        // check if the point is outside the unit circle
        if x * x + y * y > 1.0 {
            return false;
        }
        return true;
    }

    pub fn lerp(a: Option<RRect>, b: Option<RRect>, t: f64) -> Option<RRect> {
        if a.is_none() {
            if b.is_none() {
                return None;
            }
            return b.unwrap().lerp_to(None, 1. - t);
        }
        return a.unwrap().lerp_to(b, t);
    }

    pub fn to_string(&self) -> String {
        RRectLike::to_string(self, "RRect")
    }
}

impl RRectLike for RRect {
    fn create(
        left: f64,
        top: f64,
        right: f64,
        bottom: f64,
        tl_radius_x: f64,
        tl_radius_y: f64,
        tr_radius_x: f64,
        tr_radius_y: f64,
        br_radius_x: f64,
        br_radius_y: f64,
        bl_radius_x: f64,
        bl_radius_y: f64,
    ) -> Self {
        Self::raw(
            left,
            top,
            right,
            bottom,
            tl_radius_x,
            tl_radius_y,
            tr_radius_x,
            tr_radius_y,
            br_radius_x,
            br_radius_y,
            bl_radius_x,
            bl_radius_y,
        )
    }

    fn left(&self) -> f64 {
        self.left
    }

    fn top(&self) -> f64 {
        self.top
    }

    fn right(&self) -> f64 {
        self.right
    }

    fn bottom(&self) -> f64 {
        self.bottom
    }

    fn tl_radius_x(&self) -> f64 {
        self.tl_radius_x
    }

    fn tl_radius_y(&self) -> f64 {
        self.tl_radius_y
    }

    fn tr_radius_x(&self) -> f64 {
        self.tr_radius_x
    }

    fn tr_radius_y(&self) -> f64 {
        self.tr_radius_y
    }

    fn br_radius_x(&self) -> f64 {
        self.br_radius_x
    }

    fn br_radius_y(&self) -> f64 {
        self.br_radius_y
    }

    fn bl_radius_x(&self) -> f64 {
        self.bl_radius_x
    }

    fn bl_radius_y(&self) -> f64 {
        self.bl_radius_y
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RSuperellipse {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
    tl_radius_x: f64,
    tl_radius_y: f64,
    tr_radius_x: f64,
    tr_radius_y: f64,
    br_radius_x: f64,
    br_radius_y: f64,
    bl_radius_x: f64,
    bl_radius_y: f64,
}

impl RSuperellipse {
    pub const ZERO: Self = Self {
        left: 0.,
        top: 0.,
        right: 0.,
        bottom: 0.,
        tl_radius_x: 0.,
        tl_radius_y: 0.,
        tr_radius_x: 0.,
        tr_radius_y: 0.,
        br_radius_x: 0.,
        br_radius_y: 0.,
        bl_radius_x: 0.,
        bl_radius_y: 0.,
    };

    pub fn raw(
        left: f64,
        top: f64,
        right: f64,
        bottom: f64,
        tl_radius_x: f64,
        tl_radius_y: f64,
        tr_radius_x: f64,
        tr_radius_y: f64,
        br_radius_x: f64,
        br_radius_y: f64,
        bl_radius_x: f64,
        bl_radius_y: f64,
    ) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
            tl_radius_x,
            tl_radius_y,
            tr_radius_x,
            tr_radius_y,
            br_radius_x,
            br_radius_y,
            bl_radius_x,
            bl_radius_y,
        }
    }

    pub fn from_ltrbxy(
        left: f64,
        top: f64,
        right: f64,
        bottom: f64,
        radius_x: f64,
        radius_y: f64,
    ) -> Self {
        Self::raw(
            left, top, right, bottom, radius_x, radius_y, radius_x, radius_y, radius_x, radius_y,
            radius_x, radius_y,
        )
    }

    pub fn from_ltrbr(left: f64, top: f64, right: f64, bottom: f64, radius: Radius) -> Self {
        Self::raw(
            left, top, right, bottom, radius.x, radius.y, radius.x, radius.y, radius.x, radius.y,
            radius.x, radius.y,
        )
    }

    pub fn from_rectxy(rect: Rect, radius_x: f64, radius_y: f64) -> Self {
        Self::raw(
            rect.left,
            rect.top,
            rect.right,
            rect.bottom,
            radius_x,
            radius_y,
            radius_x,
            radius_y,
            radius_x,
            radius_y,
            radius_x,
            radius_y,
        )
    }

    pub fn from_rect_and_radius(rect: Rect, radius: Radius) -> Self {
        Self::raw(
            rect.left,
            rect.top,
            rect.right,
            rect.bottom,
            radius.x,
            radius.y,
            radius.x,
            radius.y,
            radius.x,
            radius.y,
            radius.x,
            radius.y,
        )
    }

    pub fn from_ltrb_and_corners(
        left: f64,
        top: f64,
        right: f64,
        bottom: f64,
        top_left: Radius,
        top_right: Radius,
        bottom_right: Radius,
        bottom_left: Radius,
    ) -> Self {
        Self::raw(
            left,
            top,
            right,
            bottom,
            top_left.x,
            top_left.y,
            top_right.x,
            top_right.y,
            bottom_right.x,
            bottom_right.y,
            bottom_left.x,
            bottom_left.y,
        )
    }

    pub fn from_rect_and_corners(
        rect: Rect,
        top_left: Radius,
        top_right: Radius,
        bottom_right: Radius,
        bottom_left: Radius,
    ) -> Self {
        Self::raw(
            rect.left,
            rect.top,
            rect.right,
            rect.bottom,
            top_left.x,
            top_left.y,
            top_right.x,
            top_right.y,
            bottom_right.x,
            bottom_right.y,
            bottom_left.x,
            bottom_left.y,
        )
    }

    pub fn to_string(&self) -> String {
        RRectLike::to_string(self, "RSuperellipse")
    }
}

impl RRectLike for RSuperellipse {
    fn create(
        left: f64,
        top: f64,
        right: f64,
        bottom: f64,
        tl_radius_x: f64,
        tl_radius_y: f64,
        tr_radius_x: f64,
        tr_radius_y: f64,
        br_radius_x: f64,
        br_radius_y: f64,
        bl_radius_x: f64,
        bl_radius_y: f64,
    ) -> Self {
        Self::raw(
            left,
            top,
            right,
            bottom,
            tl_radius_x,
            tl_radius_y,
            tr_radius_x,
            tr_radius_y,
            br_radius_x,
            br_radius_y,
            bl_radius_x,
            bl_radius_y,
        )
    }

    fn left(&self) -> f64 {
        self.left
    }

    fn top(&self) -> f64 {
        self.top
    }

    fn right(&self) -> f64 {
        self.right
    }

    fn bottom(&self) -> f64 {
        self.bottom
    }

    fn tl_radius_x(&self) -> f64 {
        self.tl_radius_x
    }

    fn tl_radius_y(&self) -> f64 {
        self.tl_radius_y
    }

    fn tr_radius_x(&self) -> f64 {
        self.tr_radius_x
    }

    fn tr_radius_y(&self) -> f64 {
        self.tr_radius_y
    }

    fn br_radius_x(&self) -> f64 {
        self.br_radius_x
    }

    fn br_radius_y(&self) -> f64 {
        self.br_radius_y
    }

    fn bl_radius_x(&self) -> f64 {
        self.bl_radius_x
    }

    fn bl_radius_y(&self) -> f64 {
        self.bl_radius_y
    }
}
