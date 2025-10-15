use crate::prelude::*;

pub trait Canvas {
    fn save(&self);
    fn save_layer(&self, bounds: Rect, paint: Paint);
    fn restore(&self);
    fn restore_to_count(&self, count: usize);
    fn get_save_count(&self) -> usize;
    fn translate(&self, dx: f64, dy: f64);
    fn scale(&self, sx: f64, sy: f64);
    fn rotate(&self, degrees: f64);
    fn skew(&self, sx: f64, sy: f64);
    /// todo!()
    fn transform(&self);
    /// todo!()
    fn get_transform(&self);
    fn clip_rect(&self, rect: Rect, clip_op: ClipOp, do_anti_alias: bool);
    fn clip_rrect(&self, rrect: RRect, do_anti_alias: bool);
    fn clip_rsuperellipse(&self, rsuperellipse: RSuperellipse, do_anti_alias: bool);
    fn clip_path(&self, path: Path, do_anti_alias: bool);
    fn get_clip_bounds(&self) -> Rect;
    fn get_destination_clip_bounds(&self) -> Rect;
    fn draw_color(&self, color: Color, blend_mode: BlendMode) -> DisplayList;
    fn draw_line(&self, p1: Offset, p2: Offset, paint: Paint);
    fn draw_paint(&self, paint: Paint);
    fn draw_rect(&self, rect: Rect, paint: Paint) -> DisplayList;
    fn draw_rrect(&self, rrect: RRect, paint: Paint);
    fn draw_drrect(&self, outer: RRect, inner: RRect, paint: Paint);
    fn draw_rsuperellipse(&self, rsuperellipse: RSuperellipse, paint: Paint);
    fn draw_oval(&self, rect: Rect, paint: Paint) -> DisplayList;
    fn draw_circle(&self, c: Offset, radius: f64, paint: Paint);
    fn draw_arc(
        &self,
        rect: Rect,
        start_angle: f64,
        sweep_angle: f64,
        use_ceter: bool,
        paint: Paint,
    );
    fn draw_path(&self, path: Path, paint: Paint);
    fn draw_image(&self, image: Image, offset: Offset, paint: Paint);
    fn draw_image_rect(&self, image: Image, src: Rect, dst: Rect, paint: Paint);
    fn draw_image_nine(&self, image: Image, center: Rect, dst: Rect, paint: Paint);
    // fn draw_picture(&self, picture: Picture);
    // fn draw_paragraph(&self, paragraph: Paragraph, offset: Offset);
    fn draw_pointd(&self, point_mode: PointMode, points: Vec<Offset>, paint: Paint);
    fn draw_raw_points(&self, point_mode: PointMode, points: Vec<f32>, paint: Paint);
    // fn draw_vertices(&self, vertices: Vertices, blend_mode: BlendMode, paint: Paint);
    // fn draw_atlas(
    //     &self,
    //     atlas: Image,
    //     transforms: Vec<RSTransform>,
    //     rects: Vec<Rect>,
    //     colors: Vec<Color>,
    //     blend_mode: BlendMode,
    //     cull_rect: Rect,
    //     paint: Paint,
    // );
    // fn draw_raw_atlas(
    //     &self,
    //     atlas: Image,
    //     rst_transforms: Float32List,
    //     rects: Float32List,
    //     colors: Int32List,
    //     blend_mode: BlendMode,
    //     cull_rect: Rect,
    //     paint: Paint,
    // );
    fn draw_shadow(&self, path: Path, color: Color, elevation: f64, transparent_occluder: bool);
}
