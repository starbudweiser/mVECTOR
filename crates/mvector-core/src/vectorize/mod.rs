pub mod deepcurve;
pub mod potrace_centerline;
pub mod vtracer_engine;

use crate::{CoreResult, PathSegment, VectorDocument, VectorEngine, VectorShape, VectorStats, VectorizeOptions};
use image::RgbaImage;

pub fn vectorize(img: &RgbaImage, opts: &VectorizeOptions) -> CoreResult<VectorDocument> {
    match opts.engine {
        VectorEngine::DeepCurve => deepcurve::vectorize_deepcurve(img, opts),
        VectorEngine::VTracer => vtracer_engine::vectorize_vtracer(img, opts),
        VectorEngine::Potrace => potrace_centerline::vectorize_potrace(img, opts, false),
        VectorEngine::Centerline => potrace_centerline::vectorize_potrace(img, opts, true),
    }
}

pub fn build_stats(shapes: &[VectorShape], engine_name: &str, width: u32, height: u32) -> VectorStats {
    let mut path_count = 0usize;
    let mut node_count = 0usize;
    for s in shapes {
        for c in &s.contours {
            path_count += 1;
            node_count += 1 + c.segments.iter().map(|seg| match seg {
                PathSegment::Line { .. } => 1,
                PathSegment::Cubic { .. } => 3,
            }).sum::<usize>();
        }
    }
    VectorStats {
        path_count,
        node_count,
        color_count: shapes.len(),
        elapsed_ms: 0,
        engine_name: engine_name.to_string(),
        accelerator: "CPU".to_string(),
        width,
        height,
    }
}
