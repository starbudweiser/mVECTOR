//! Moteur VTracer Spline (crate officielle `vtracer`) converti vers `VectorDocument`.

use crate::color::{delta_e, rgba_to_hex, rgb_to_lab};
use crate::vectorize::build_stats;
use crate::{
    CoreError, CoreResult, LayerMode, PathSegment, Pt, VectorContour, VectorDocument, VectorShape,
    VectorizeOptions,
};
use image::RgbaImage;
use std::collections::HashMap;
use visioncortex::PathSimplifyMode;
use vtracer::{ColorImage, ColorMode, Config, Hierarchical};

pub fn vectorize_vtracer(img: &RgbaImage, opts: &VectorizeOptions) -> CoreResult<VectorDocument> {
    let w = img.width() as usize;
    let h = img.height() as usize;
    if w == 0 || h == 0 {
        return Ok(VectorDocument {
            width: 0.0,
            height: 0.0,
            shapes: Vec::new(),
            palette: Vec::new(),
            stats: build_stats(&[], "VTracer Spline", 0, 0),
        });
    }

    let color_img = ColorImage {
        pixels: img.as_raw().clone(),
        width: w,
        height: h,
    };

    let color_precision = match opts.max_colors {
        0..=4 => 4,
        5..=12 => 5,
        _ => 5,
    };

    let config = Config {
        color_mode: ColorMode::Color,
        hierarchical: match opts.layer_mode {
            LayerMode::Stacked => Hierarchical::Stacked,
            LayerMode::Cutout => Hierarchical::Cutout,
        },
        filter_speckle: opts.min_speckle_area,
        color_precision,
        layer_difference: if opts.max_colors >= 16 { 14 } else { 16 },
        mode: PathSimplifyMode::Spline,
        corner_threshold: ((1.0 - opts.corner_sensitivity.clamp(0.05, 0.95)) * 120.0).round() as i32,
        length_threshold: (opts.curve_tolerance * 4.5).clamp(2.0, 10.0),
        max_iterations: 10,
        splice_threshold: 45,
        path_precision: Some(2),
    };

    let svg_file = vtracer::convert(color_img, config)
        .map_err(|e| CoreError::Vectorize(format!("VTracer : {e}")))?;

    let mut grouped: HashMap<[u8; 4], Vec<VectorContour>> = HashMap::new();
    let mut order: Vec<[u8; 4]> = Vec::new();

    for path in svg_file.paths {
        let color = [path.color.r, path.color.g, path.color.b, 255];
        if opts.excluded_colors.iter().any(|ex| {
            (ex[0] as i32 - color[0] as i32).abs()
                + (ex[1] as i32 - color[1] as i32).abs()
                + (ex[2] as i32 - color[2] as i32).abs()
                < 24
        }) {
            continue;
        }
        let (d_str, offset) = path
            .path
            .to_svg_string(false, visioncortex::PointF64 { x: 0.0, y: 0.0 }, Some(2));
        let mut parsed = parse_svg_path_d(&d_str);
        if offset.x.abs() > 1e-6 || offset.y.abs() > 1e-6 {
            for c in &mut parsed {
                c.start.x += offset.x;
                c.start.y += offset.y;
                for seg in &mut c.segments {
                    match seg {
                        PathSegment::Line { to } => {
                            to.x += offset.x;
                            to.y += offset.y;
                        }
                        PathSegment::Cubic { c1, c2, to } => {
                            c1.x += offset.x;
                            c1.y += offset.y;
                            c2.x += offset.x;
                            c2.y += offset.y;
                            to.x += offset.x;
                            to.y += offset.y;
                        }
                    }
                }
            }
        }
        if parsed.is_empty() {
            continue;
        }
        if !grouped.contains_key(&color) {
            order.push(color);
        }
        grouped.entry(color).or_default().extend(parsed);
    }

    // Fusion perceptuelle CIELAB des couleurs quasi identiques (évite des centaines/milliers de nuances parasites)
    let merge_de = if opts.max_colors <= 4 {
        22.0f32
    } else if opts.max_colors <= 8 {
        14.0f32
    } else if opts.max_colors <= 16 {
        10.0f32
    } else {
        8.0f32
    };

    let mut merged_groups: Vec<([u8; 4], Vec<VectorContour>)> = Vec::new();
    for color in &order {
        let Some(contours) = grouped.remove(color) else {
            continue;
        };
        if merge_de > 0.0 {
            let lab = rgb_to_lab(color[0], color[1], color[2]);
            if let Some((_, existing)) = merged_groups
                .iter_mut()
                .find(|(ec, _)| delta_e(rgb_to_lab(ec[0], ec[1], ec[2]), lab) < merge_de)
            {
                existing.extend(contours);
                continue;
            }
        }
        merged_groups.push((*color, contours));
    }

    let mut palette = Vec::with_capacity(merged_groups.len());
    let mut shapes = Vec::with_capacity(merged_groups.len());
    for (color, contours) in merged_groups {
        palette.push(color);
        shapes.push(VectorShape {
            color,
            stroke_width: None,
            group: rgba_to_hex(color),
            contours,
        });
    }

    let stats = build_stats(&shapes, "VTracer Spline", img.width(), img.height());
    Ok(VectorDocument {
        width: img.width() as f64,
        height: img.height() as f64,
        shapes,
        palette,
        stats,
    })
}

/// Parseur léger des commandes SVG `M`, `L`, `C`, `Z` produites par VTracer.
fn parse_svg_path_d(d: &str) -> Vec<VectorContour> {
    let mut tokens: Vec<&str> = Vec::new();
    let bytes = d.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_whitespace() || b == b',' {
            i += 1;
            continue;
        }
        if b.is_ascii_alphabetic() {
            tokens.push(&d[i..i + 1]);
            i += 1;
        } else {
            let start = i;
            i += 1;
            while i < bytes.len()
                && (bytes[i].is_ascii_digit()
                    || bytes[i] == b'.'
                    || bytes[i] == b'e'
                    || bytes[i] == b'E'
                    || ((bytes[i] == b'-' || bytes[i] == b'+')
                        && (bytes[i - 1] == b'e' || bytes[i - 1] == b'E')))
            {
                i += 1;
            }
            tokens.push(&d[start..i]);
        }
    }

    let mut contours = Vec::new();
    let mut cur_contour: Option<VectorContour> = None;
    let mut cur_pt = Pt::new(0.0, 0.0);
    let mut idx = 0usize;
    let mut cmd = "";

    let read_f = |tokens: &[&str], idx: &mut usize| -> Option<f64> {
        let v = tokens.get(*idx)?.parse::<f64>().ok()?;
        *idx += 1;
        Some(v)
    };

    while idx < tokens.len() {
        let tok = tokens[idx];
        if tok.len() == 1 && tok.as_bytes()[0].is_ascii_alphabetic() {
            cmd = tok;
            idx += 1;
            if cmd == "Z" || cmd == "z" {
                if let Some(mut c) = cur_contour.take() {
                    c.closed = true;
                    if !c.segments.is_empty() {
                        contours.push(c);
                    }
                }
                continue;
            }
        }

        match cmd {
            "M" | "m" => {
                if let (Some(x), Some(y)) = (read_f(&tokens, &mut idx), read_f(&tokens, &mut idx)) {
                    if let Some(prev) = cur_contour.take() {
                        if !prev.segments.is_empty() {
                            contours.push(prev);
                        }
                    }
                    let pt = if cmd == "m" {
                        Pt::new(cur_pt.x + x, cur_pt.y + y)
                    } else {
                        Pt::new(x, y)
                    };
                    cur_pt = pt;
                    cur_contour = Some(VectorContour {
                        start: pt,
                        closed: false,
                        segments: Vec::new(),
                    });
                    cmd = if cmd == "m" { "l" } else { "L" };
                } else {
                    break;
                }
            }
            "L" | "l" => {
                if let (Some(x), Some(y)) = (read_f(&tokens, &mut idx), read_f(&tokens, &mut idx)) {
                    let pt = if cmd == "l" {
                        Pt::new(cur_pt.x + x, cur_pt.y + y)
                    } else {
                        Pt::new(x, y)
                    };
                    cur_pt = pt;
                    if let Some(c) = cur_contour.as_mut() {
                        c.segments.push(PathSegment::Line { to: pt });
                    }
                } else {
                    break;
                }
            }
            "C" | "c" => {
                if let (Some(x1), Some(y1), Some(x2), Some(y2), Some(x), Some(y)) = (
                    read_f(&tokens, &mut idx),
                    read_f(&tokens, &mut idx),
                    read_f(&tokens, &mut idx),
                    read_f(&tokens, &mut idx),
                    read_f(&tokens, &mut idx),
                    read_f(&tokens, &mut idx),
                ) {
                    let (c1, c2, to) = if cmd == "c" {
                        (
                            Pt::new(cur_pt.x + x1, cur_pt.y + y1),
                            Pt::new(cur_pt.x + x2, cur_pt.y + y2),
                            Pt::new(cur_pt.x + x, cur_pt.y + y),
                        )
                    } else {
                        (Pt::new(x1, y1), Pt::new(x2, y2), Pt::new(x, y))
                    };
                    cur_pt = to;
                    if let Some(c) = cur_contour.as_mut() {
                        c.segments.push(PathSegment::Cubic { c1, c2, to });
                    }
                } else {
                    break;
                }
            }
            _ => idx += 1,
        }
    }

    if let Some(c) = cur_contour {
        if !c.segments.is_empty() {
            contours.push(c);
        }
    }
    contours
}
