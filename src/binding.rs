use crate::prelude::*;
use crate::renderer::SdlGlImpellerFrameWork;
pub fn run_app(root: impl Widget) {
    let framework = SdlGlImpellerFrameWork::new();
    let mut canvas = ImpellerCanvas::new();
    let dl = root.paint(&mut canvas, Size::new(200., 200.));
    framework.enter_event_loop(Some(dl), None);
}
