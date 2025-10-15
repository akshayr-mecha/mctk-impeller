use crate::prelude::*;
pub struct Button {}

impl Button {
    pub fn new() -> Self {
        Self {}
    }
}

impl CustomPainter for Button {
    fn paint(&self, canvas: &mut dyn Canvas, size: Size) -> DisplayList {
        let paint = Paint {};
        // canvas.draw_rect(Rect::from_ltrb(0., 0., size.width, size.height), paint)
        // canvas.draw_oval(Rect::from_ltrb(0., 0., size.width, size.height), paint)
        canvas.draw_color(Color::from_argb(1, 255, 0, 0), BlendMode::Src)
    }
}

impl Widget for Button {}
