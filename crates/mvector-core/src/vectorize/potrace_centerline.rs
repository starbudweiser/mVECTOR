//! Moteur Potrace (silhouette N&B haute netteté) et Trait central / Centerline (squelettisation Zhang-Suen).

use crate::vectorize::build_stats;
use crate::vectorize::deepcurve::{fit_closed_polygon, fit_open_polyline};
use crate::{CoreResult, Pt, VectorContour, VectorDocument, VectorShape, VectorizeOptions};
use image::RgbaImage;
use std::collections::HashMap;

pub fn vectorize_potrace(
    img: &RgbaImage,
    opts: &VectorizeOptions,
    centerline: bool,
) -> CoreResult<VectorDocument> {
    let w = img.width() as usize;
    let h = img.height() as usize;
    if w == 0 || h == 0 {
        return Ok(VectorDocument {
            width: 0.0,
            height: 0.0,
            shapes: Vec::new(),
            palette: Vec::new(),
            stats: build_stats(&[], if centerline { "Trait central" } else { "Potrace N&B" }, 0, 0),
        });
    }

    // 1. Binarisation automatique (Otsu) respectant la transparence
    let binary = binarize_otsu(img);
    let tolerance = opts.curve_tolerance.clamp(0.15, 3.5);
    let corner_cos = (1.0 - opts.corner_sensitivity.clamp(0.05, 0.98)) * 0.9;

    if centerline {
        let mut contours = trace_centerline_zhang_suen(&binary, w, h, tolerance, corner_cos);
        if contours.is_empty() {
            contours = trace_binary_contours(&binary, w, h, tolerance, corner_cos, opts.min_speckle_area);
        }
        let color = [20, 20, 24, 255];
        let shapes = if contours.is_empty() {
            Vec::new()
        } else {
            vec![VectorShape {
                color,
                stroke_width: Some(1.8),
                group: "centerline".to_string(),
                contours,
            }]
        };
        let stats = build_stats(&shapes, "Trait central (CNC)", img.width(), img.height());
        return Ok(VectorDocument {
            width: img.width() as f64,
            height: img.height() as f64,
            shapes,
            palette: vec![color],
            stats,
        });
    }

    // Mode Potrace silhouette : contours fermés sur grille binaire + Bézier Schneider
    let contours = trace_binary_contours(&binary, w, h, tolerance, corner_cos, opts.min_speckle_area);
    let color = [18, 18, 22, 255];
    let shapes = if contours.is_empty() {
        Vec::new()
    } else {
        vec![VectorShape {
            color,
            stroke_width: None,
            group: "#121216".to_string(),
            contours,
        }]
    };
    let stats = build_stats(&shapes, "Potrace N&B", img.width(), img.height());
    Ok(VectorDocument {
        width: img.width() as f64,
        height: img.height() as f64,
        shapes,
        palette: vec![color],
        stats,
    })
}

fn binarize_otsu(img: &RgbaImage) -> Vec<u8> {
    let w = img.width() as usize;
    let h = img.height() as usize;
    let mut hist = [0u64; 256];
    let mut total = 0u64;
    let mut lum = vec![255u8; w * h];
    let mut has_alpha = false;

    for (i, p) in img.pixels().enumerate() {
        if p[3] < 96 {
            has_alpha = true;
            continue;
        }
        let l = (0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32)
            .round()
            .clamp(0.0, 255.0) as u8;
        lum[i] = l;
        hist[l as usize] += 1;
        total += 1;
    }

    // Si l'image est déjà détourée avec transparence, prendre tout pixel opaque sombre/coloré
    if has_alpha && total > 0 {
        let mut out = vec![0u8; w * h];
        for (i, p) in img.pixels().enumerate() {
            if p[3] >= 128 {
                out[i] = 1;
            }
        }
        return out;
    }

    if total == 0 {
        return vec![0u8; w * h];
    }

    let mut sum_all = 0.0f64;
    for (t, &count) in hist.iter().enumerate() {
        sum_all += (t as f64) * (count as f64);
    }

    let mut sum_b = 0.0f64;
    let mut w_b = 0.0f64;
    let mut max_var = -1.0f64;
    let mut thresh = 128u8;

    for (t, &count) in hist.iter().enumerate() {
        w_b += count as f64;
        if w_b == 0.0 {
            continue;
        }
        let w_f = total as f64 - w_b;
        if w_f == 0.0 {
            break;
        }
        sum_b += (t as f64) * (count as f64);
        let m_b = sum_b / w_b;
        let m_f = (sum_all - sum_b) / w_f;
        let var = w_b * w_f * (m_b - m_f).powi(2);
        if var > max_var {
            max_var = var;
            thresh = t as u8;
        }
    }

    lum.into_iter().map(|v| if v <= thresh { 1 } else { 0 }).collect()
}

fn trace_binary_contours(
    bin: &[u8],
    w: usize,
    h: usize,
    tolerance: f64,
    corner_cos: f64,
    min_speckle: usize,
) -> Vec<VectorContour> {
    let mut adj: HashMap<(u32, u32), Vec<(u32, u32)>> = HashMap::new();
    let get = |x: isize, y: isize| -> u8 {
        if x < 0 || y < 0 || x >= w as isize || y >= h as isize {
            0
        } else {
            bin[y as usize * w + x as usize]
        }
    };

    for y in 0..=h {
        for x in 0..w {
            let t = get(x as isize, y as isize - 1);
            let b = get(x as isize, y as isize);
            if b == 1 && t == 0 {
                adj.entry((x as u32, y as u32))
                    .or_default()
                    .push(((x + 1) as u32, y as u32));
            } else if t == 1 && b == 0 {
                adj.entry(((x + 1) as u32, y as u32))
                    .or_default()
                    .push((x as u32, y as u32));
            }
        }
    }
    for y in 0..h {
        for x in 0..=w {
            let l = get(x as isize - 1, y as isize);
            let r = get(x as isize, y as isize);
            if l == 1 && r == 0 {
                adj.entry((x as u32, y as u32))
                    .or_default()
                    .push((x as u32, (y + 1) as u32));
            } else if r == 1 && l == 0 {
                adj.entry((x as u32, (y + 1) as u32))
                    .or_default()
                    .push((x as u32, y as u32));
            }
        }
    }

    let mut contours = Vec::new();
    while let Some((&start, _)) = adj.iter().find(|(_, v)| !v.is_empty()) {
        let mut pts = Vec::new();
        let mut cur = start;
        loop {
            pts.push(Pt::new(cur.0 as f64, cur.1 as f64));
            let Some(list) = adj.get_mut(&cur) else {
                break;
            };
            if list.is_empty() {
                break;
            }
            cur = list.pop().unwrap();
            if cur == start {
                break;
            }
        }
        if pts.len() >= (min_speckle * 2).max(4) {
            let c = fit_closed_polygon(&pts, tolerance, corner_cos);
            if !c.segments.is_empty() {
                contours.push(c);
            }
        }
    }
    contours
}

/// Squelettisation Zhang-Suen (1 px d'épaisseur) puis extraction des traits ouverts en courbes de Bézier.
fn trace_centerline_zhang_suen(
    bin: &[u8],
    w: usize,
    h: usize,
    tolerance: f64,
    corner_cos: f64,
) -> Vec<VectorContour> {
    let mut skel = bin.to_vec();
    let mut to_remove = Vec::new();

    for _iter in 0..64 {
        let mut changed = false;
        for step in 0..2 {
            to_remove.clear();
            for y in 1..h.saturating_sub(1) {
                for x in 1..w.saturating_sub(1) {
                    let idx = y * w + x;
                    if skel[idx] == 0 {
                        continue;
                    }
                    let p2 = skel[(y - 1) * w + x];
                    let p3 = skel[(y - 1) * w + (x + 1)];
                    let p4 = skel[y * w + (x + 1)];
                    let p5 = skel[(y + 1) * w + (x + 1)];
                    let p6 = skel[(y + 1) * w + x];
                    let p7 = skel[(y + 1) * w + (x - 1)];
                    let p8 = skel[y * w + (x - 1)];
                    let p9 = skel[(y - 1) * w + (x - 1)];

                    let n = p2 + p3 + p4 + p5 + p6 + p7 + p8 + p9;
                    if !(2..=6).contains(&n) {
                        continue;
                    }
                    let ring = [p2, p3, p4, p5, p6, p7, p8, p9, p2];
                    let mut transitions = 0u8;
                    for pair in ring.windows(2) {
                        if pair[0] == 0 && pair[1] == 1 {
                            transitions += 1;
                        }
                    }
                    if transitions != 1 {
                        continue;
                    }
                    let cond = if step == 0 {
                        (p2 * p4 * p6 == 0) && (p4 * p6 * p8 == 0)
                    } else {
                        (p2 * p4 * p8 == 0) && (p2 * p6 * p8 == 0)
                    };
                    if cond {
                        to_remove.push(idx);
                    }
                }
            }
            if !to_remove.is_empty() {
                changed = true;
                for &idx in &to_remove {
                    skel[idx] = 0;
                }
            }
        }
        if !changed {
            break;
        }
    }

    // Extraction des chaînes 8-connexes du squelette
    let mut visited = vec![false; w * h];
    let mut contours = Vec::new();
    let dirs: [(isize, isize); 8] = [
        (1, 0),
        (0, 1),
        (-1, 0),
        (0, -1),
        (1, 1),
        (-1, 1),
        (-1, -1),
        (1, -1),
    ];

    for y in 1..h.saturating_sub(1) {
        for x in 1..w.saturating_sub(1) {
            let start = y * w + x;
            if skel[start] == 0 || visited[start] {
                continue;
            }
            let mut chain = vec![Pt::new(x as f64 + 0.5, y as f64 + 0.5)];
            visited[start] = true;
            let mut cx = x as isize;
            let mut cy = y as isize;
            loop {
                let mut found = None;
                for (dx, dy) in dirs {
                    let nx = cx + dx;
                    let ny = cy + dy;
                    if nx >= 0 && ny >= 0 && nx < w as isize && ny < h as isize {
                        let nidx = ny as usize * w + nx as usize;
                        if skel[nidx] == 1 && !visited[nidx] {
                            found = Some((nx, ny, nidx));
                            break;
                        }
                    }
                }
                if let Some((nx, ny, nidx)) = found {
                    visited[nidx] = true;
                    chain.push(Pt::new(nx as f64 + 0.5, ny as f64 + 0.5));
                    cx = nx;
                    cy = ny;
                } else {
                    break;
                }
            }
            if chain.len() >= 3 {
                let segs = fit_open_polyline(&chain, tolerance, corner_cos);
                if !segs.is_empty() {
                    contours.push(VectorContour {
                        start: chain[0],
                        closed: false,
                        segments: segs,
                    });
                }
            }
        }
    }

    contours
}
