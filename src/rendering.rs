use crate::prelude::*;

pub trait CustomPainter {
    fn paint(&self, canvas: &mut dyn Canvas, size: Size) -> DisplayList;
}
