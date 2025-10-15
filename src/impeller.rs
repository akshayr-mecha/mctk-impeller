use impellers::*;

use crate::canvas::Canvas;
pub struct ImpellerCanvas;

impl ImpellerCanvas {
    pub fn new() -> Self {
        Self {}
    }
}

impl Canvas for ImpellerCanvas {
    fn draw_rect(&self, rect: crate::geometry::Rect, paint: crate::painting::Paint) -> DisplayList {
        let builder = DisplayListBuilder::new(None);
        let paint: Paint = Paint::default();
        paint.set_color(Color::BLACK);
        builder.draw_paint(&paint);
        paint.set_color(Color::AIR_FORCE_BLUE);
        builder.draw_rect(
            &Rect::new(
                Point::new(rect.left as f32, rect.top as f32),
                Size::new(rect.width() as f32, rect.height() as f32),
            ),
            &paint,
        );
        let dl = builder.build().unwrap();
        dl
    }

    fn draw_oval(&self, rect: crate::prelude::Rect, paint: crate::prelude::Paint) -> DisplayList {
        let builder = DisplayListBuilder::new(None);
        let paint: Paint = Paint::default();
        paint.set_color(Color::BLACK);
        builder.draw_paint(&paint);
        paint.set_color(Color::AIR_FORCE_BLUE);
        builder.draw_oval(
            &Rect::new(
                Point::new(rect.left as f32, rect.top as f32),
                Size::new(rect.width() as f32, rect.height() as f32),
            ),
            &paint,
        );
        let dl = builder.build().unwrap();
        dl
    }

    fn draw_color(
        &self,
        color: crate::prelude::Color,
        blend_mode: crate::prelude::BlendMode,
    ) -> DisplayList {
        let builder = DisplayListBuilder::new(None);
        let paint: Paint = Paint::default();
        paint.set_color(Color::GREEN);
        paint.set_blend_mode(blend_mode.into());
        builder.draw_paint(&paint);
        let dl = builder.build().unwrap();
        dl
    }

    fn draw_rrect(&self, rrect: crate::prelude::RRect, paint: crate::prelude::Paint) {
        todo!()
    }

    fn draw_drrect(
        &self,
        outer: crate::prelude::RRect,
        inner: crate::prelude::RRect,
        paint: crate::prelude::Paint,
    ) {
        todo!()
    }

    fn draw_rsuperellipse(
        &self,
        rsuperellipse: crate::prelude::RSuperellipse,
        paint: crate::prelude::Paint,
    ) {
        todo!()
    }

    fn save(&self) {
        todo!()
    }

    fn save_layer(&self, bounds: crate::prelude::Rect, paint: crate::prelude::Paint) {
        todo!()
    }

    fn restore(&self) {
        todo!()
    }

    fn restore_to_count(&self, count: usize) {
        todo!()
    }

    fn get_save_count(&self) -> usize {
        todo!()
    }

    fn translate(&self, dx: f64, dy: f64) {
        todo!()
    }

    fn scale(&self, sx: f64, sy: f64) {
        todo!()
    }

    fn rotate(&self, degrees: f64) {
        todo!()
    }

    fn skew(&self, sx: f64, sy: f64) {
        todo!()
    }

    fn transform(&self) {
        todo!()
    }

    fn get_transform(&self) {
        todo!()
    }

    fn clip_rect(
        &self,
        rect: crate::prelude::Rect,
        clip_op: crate::prelude::ClipOp,
        do_anti_alias: bool,
    ) {
        todo!()
    }

    fn clip_rrect(&self, rrect: crate::prelude::RRect, do_anti_alias: bool) {
        todo!()
    }

    fn clip_rsuperellipse(
        &self,
        rsuperellipse: crate::prelude::RSuperellipse,
        do_anti_alias: bool,
    ) {
        todo!()
    }

    fn get_clip_bounds(&self) -> crate::prelude::Rect {
        todo!()
    }

    fn get_destination_clip_bounds(&self) -> crate::prelude::Rect {
        todo!()
    }

    fn draw_line(
        &self,
        p1: crate::prelude::Offset,
        p2: crate::prelude::Offset,
        paint: crate::prelude::Paint,
    ) {
        todo!()
    }

    fn draw_paint(&self, paint: crate::prelude::Paint) {
        todo!()
    }

    fn draw_circle(&self, c: crate::prelude::Offset, radius: f64, paint: crate::prelude::Paint) {
        todo!()
    }

    fn draw_arc(
        &self,
        rect: crate::prelude::Rect,
        start_angle: f64,
        sweep_angle: f64,
        use_ceter: bool,
        paint: crate::prelude::Paint,
    ) {
        todo!()
    }

    fn clip_path(&self, path: crate::prelude::Path, do_anti_alias: bool) {
        todo!()
    }

    fn draw_path(&self, path: crate::prelude::Path, paint: crate::prelude::Paint) {
        let path = {
            // build a star path
            let mut path_builder = PathBuilder::default();
            path_builder.move_to([128.0, 0.0].into());
            path_builder.line_to([168.0, 80.0].into());
            path_builder.line_to([256.0, 93.0].into());
            path_builder.line_to([192.0, 155.0].into());
            path_builder.line_to([207.0, 244.0].into());
            path_builder.line_to([128.0, 202.0].into());
            path_builder.line_to([49.0, 244.0].into());
            path_builder.line_to([64.0, 155.0].into());
            path_builder.line_to([0.0, 93.0].into());
            path_builder.line_to([88.0, 80.0].into());
            path_builder.line_to([128.0, 0.0].into());
            path_builder.close();
            path_builder.take_path_new(FillType::NonZero)
        };
    }

    fn draw_shadow(
        &self,
        path: crate::prelude::Path,
        color: crate::prelude::Color,
        elevation: f64,
        transparent_occluder: bool,
    ) {
        todo!()
    }

    fn draw_image(
        &self,
        image: crate::prelude::Image,
        offset: crate::prelude::Offset,
        paint: crate::prelude::Paint,
    ) {
        todo!()
    }

    fn draw_image_rect(
        &self,
        image: crate::prelude::Image,
        src: crate::prelude::Rect,
        dst: crate::prelude::Rect,
        paint: crate::prelude::Paint,
    ) {
        todo!()
    }

    fn draw_image_nine(
        &self,
        image: crate::prelude::Image,
        center: crate::prelude::Rect,
        dst: crate::prelude::Rect,
        paint: crate::prelude::Paint,
    ) {
        todo!()
    }

    fn draw_pointd(
        &self,
        point_mode: crate::prelude::PointMode,
        points: Vec<crate::prelude::Offset>,
        paint: crate::prelude::Paint,
    ) {
        todo!()
    }

    fn draw_raw_points(
        &self,
        point_mode: crate::prelude::PointMode,
        points: Vec<f32>,
        paint: crate::prelude::Paint,
    ) {
        todo!()
    }
}

impl Into<impellers::Color> for crate::painting::Color {
    fn into(self) -> impellers::Color {
        impellers::Color::new_srgba(self.r as f32, self.g as f32, self.b as f32, self.a as f32)
    }
}

impl Into<impellers::BlendMode> for crate::painting::BlendMode {
    fn into(self) -> impellers::BlendMode {
        match self {
            crate::prelude::BlendMode::Clear => impellers::BlendMode::Clear,
            crate::prelude::BlendMode::Src => impellers::BlendMode::Source,
            crate::prelude::BlendMode::Dst => impellers::BlendMode::Destination,
            crate::prelude::BlendMode::SrcOver => impellers::BlendMode::SourceOver,
            crate::prelude::BlendMode::DstOver => impellers::BlendMode::DestinationOver,
            crate::prelude::BlendMode::SrcIn => impellers::BlendMode::SourceIn,
            crate::prelude::BlendMode::DstIn => impellers::BlendMode::DestinationIn,
            crate::prelude::BlendMode::SrcOut => impellers::BlendMode::SourceOut,
            crate::prelude::BlendMode::DstOut => impellers::BlendMode::DestinationOut,
            crate::prelude::BlendMode::SrcAtop => impellers::BlendMode::SourceATop,
            crate::prelude::BlendMode::DstAtop => impellers::BlendMode::DestinationATop,
            crate::prelude::BlendMode::Xor => impellers::BlendMode::Xor,
            crate::prelude::BlendMode::Plus => impellers::BlendMode::Plus,
            crate::prelude::BlendMode::Modulate => impellers::BlendMode::Modulate,
            crate::prelude::BlendMode::Screen => impellers::BlendMode::Screen,
            crate::prelude::BlendMode::Overlay => impellers::BlendMode::Overlay,
            crate::prelude::BlendMode::Darken => impellers::BlendMode::Darken,
            crate::prelude::BlendMode::Lighten => impellers::BlendMode::Lighten,
            crate::prelude::BlendMode::ColorDodge => impellers::BlendMode::ColorBurn,
            crate::prelude::BlendMode::ColorBurn => impellers::BlendMode::ColorBurn,
            crate::prelude::BlendMode::HardLight => impellers::BlendMode::HardLight,
            crate::prelude::BlendMode::SoftLight => impellers::BlendMode::SoftLight,
            crate::prelude::BlendMode::Difference => impellers::BlendMode::Difference,
            crate::prelude::BlendMode::Exclusion => impellers::BlendMode::Exclusion,
            crate::prelude::BlendMode::Multiply => impellers::BlendMode::Multiply,
            crate::prelude::BlendMode::Hue => impellers::BlendMode::Hue,
            crate::prelude::BlendMode::Saturation => impellers::BlendMode::Saturation,
            crate::prelude::BlendMode::Color => impellers::BlendMode::Color,
            crate::prelude::BlendMode::Luminosity => impellers::BlendMode::Luminosity,
        }
    }
}
