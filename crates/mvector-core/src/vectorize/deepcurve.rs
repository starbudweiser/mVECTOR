//! Moteur DeepCurve Pro (100 % Rust) :
//! 1. Quantification perceptuelle CIELAB
//! 2. Filtrage des micro-taches (despeckle topologique)
//! 3. Graphe planaire d'arêtes partagées (zéro interstice mathématique entre régions)
//! 4. Détection des coins vifs + ajustement de primitives exactes et courbes de Bézier cubiques (Schneider)

use crate::color::{delta_e_sq, rgba_to_hex, rgb_to_lab, Lab};
use crate::segment::extract_palette_cielab;
use crate::vectorize::build_stats;
use crate::{
    CoreResult, PathSegment, Pt, VectorContour, VectorDocument, VectorShape, VectorizeOptions,
};
use image::RgbaImage;
use rayon::prelude::*;
use std::collections::{HashMap, VecDeque};

const TRANSPARENT_LABEL: u16 = u16::MAX;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct GridPt {
    x: u32,
    y: u32,
}

impl GridPt {
    #[inline]
    fn to_pt(self) -> Pt {
        Pt::new(self.x as f64, self.y as f64)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct DirEdge {
    from: GridPt,
    to: GridPt,
    left: u16,
    right: u16,
}

pub fn vectorize_deepcurve(img: &RgbaImage, opts: &VectorizeOptions) -> CoreResult<VectorDocument> {
    let w = img.width() as usize;
    let h = img.height() as usize;
    if w == 0 || h == 0 {
        return Ok(VectorDocument {
            width: 0.0,
            height: 0.0,
            shapes: Vec::new(),
            palette: Vec::new(),
            stats: build_stats(&[], "DeepCurve Pro", 0, 0),
        });
    }

    // 1. Extraction de palette perceptuelle CIELAB
    let palette = extract_palette_cielab(img, opts.max_colors.clamp(2, 64));
    let pal_lab: Vec<Lab> = palette
        .iter()
        .map(|c| rgb_to_lab(c[0], c[1], c[2]))
        .collect();

    // Couleurs exclues par l'utilisateur
    let excluded_lab: Vec<Lab> = opts
        .excluded_colors
        .iter()
        .map(|c| rgb_to_lab(c[0], c[1], c[2]))
        .collect();

    // 2. Étiquetage de chaque pixel vers sa couleur CIELAB la plus proche (parallélisé)
    let raw = img.as_raw();
    let mut labels: Vec<u16> = (0..(w * h))
        .into_par_iter()
        .map(|idx| {
            let p = &raw[idx * 4..idx * 4 + 4];
            if p[3] < 96 {
                return TRANSPARENT_LABEL;
            }
            let lab = rgb_to_lab(p[0], p[1], p[2]);
            for &ex in &excluded_lab {
                if delta_e_sq(lab, ex) < 100.0 {
                    return TRANSPARENT_LABEL;
                }
            }
            let mut best = 0u16;
            let mut bd = f32::MAX;
            for (ci, &clab) in pal_lab.iter().enumerate() {
                let d = delta_e_sq(lab, clab);
                if d < bd {
                    bd = d;
                    best = ci as u16;
                }
            }
            best
        })
        .collect();

    // 3. Despeckle : absorbe les micro-composantes connexes (< min_speckle_area) dans leur voisin majoritaire
    if opts.min_speckle_area > 1 {
        despeckle_labels(&mut labels, w, h, opts.min_speckle_area);
    }

    // 4. Construction du graphe planaire d'arêtes dirigées entre régions adjacentes
    // Convention : la région `left` est à gauche de l'arête `from -> to` (sens horaire en coordonnées écran Y-down).
    let mut out_edges: HashMap<GridPt, Vec<DirEdge>> = HashMap::new();
    let mut degree: HashMap<GridPt, u32> = HashMap::new();

    let mut push_edge = |from: GridPt, to: GridPt, left: u16, right: u16| {
        if left == right {
            return;
        }
        let e = DirEdge {
            from,
            to,
            left,
            right,
        };
        out_edges.entry(from).or_default().push(e);
        *degree.entry(from).or_insert(0) += 1;
        *degree.entry(to).or_insert(0) += 1;
    };

    let get_lbl = |x: isize, y: isize| -> u16 {
        if x < 0 || y < 0 || x >= w as isize || y >= h as isize {
            TRANSPARENT_LABEL
        } else {
            labels[y as usize * w + x as usize]
        }
    };

    // Arêtes horizontales (entre pixel (x, y-1) au-dessus et (x, y) en dessous)
    for y in 0..=h {
        for x in 0..w {
            let top = get_lbl(x as isize, y as isize - 1);
            let bot = get_lbl(x as isize, y as isize);
            if top != bot {
                let p0 = GridPt {
                    x: x as u32,
                    y: y as u32,
                };
                let p1 = GridPt {
                    x: (x + 1) as u32,
                    y: y as u32,
                };
                if bot != TRANSPARENT_LABEL {
                    push_edge(p0, p1, bot, top);
                }
                if top != TRANSPARENT_LABEL {
                    push_edge(p1, p0, top, bot);
                }
            }
        }
    }

    // Arêtes verticales (entre pixel (x-1, y) à gauche et (x, y) à droite)
    for y in 0..h {
        for x in 0..=w {
            let left_px = get_lbl(x as isize - 1, y as isize);
            let right_px = get_lbl(x as isize, y as isize);
            if left_px != right_px {
                let p0 = GridPt {
                    x: x as u32,
                    y: y as u32,
                };
                let p1 = GridPt {
                    x: x as u32,
                    y: (y + 1) as u32,
                };
                if left_px != TRANSPARENT_LABEL {
                    push_edge(p0, p1, left_px, right_px);
                }
                if right_px != TRANSPARENT_LABEL {
                    push_edge(p1, p0, right_px, left_px);
                }
            }
        }
    }

    // 5. Extraction des contours fermés par étiquette de couleur + cache de chaînes partagées (sans interstices)
    let mut edges_by_label: HashMap<u16, HashMap<GridPt, Vec<DirEdge>>> = HashMap::new();
    for edges in out_edges.values() {
        for &e in edges {
            if e.left != TRANSPARENT_LABEL {
                edges_by_label
                    .entry(e.left)
                    .or_default()
                    .entry(e.from)
                    .or_default()
                    .push(e);
            }
        }
    }

    // Cache des chaînes partagées entre paires (min_label, max_label) pour garantie zéro interstice
    let tolerance = opts.curve_tolerance.clamp(0.1, 4.0);
    let corner_angle_cos = (1.0 - opts.corner_sensitivity.clamp(0.05, 0.98)) * 0.9;

    // Clé canonique d'une chaîne non orientée (start, end, mid) -> segments ajustés
    let mut shared_chains: HashMap<(GridPt, GridPt, usize, u16, u16), Vec<PathSegment>> =
        HashMap::new();

    let mut shapes: Vec<VectorShape> = Vec::new();
    let mut sorted_labels: Vec<u16> = edges_by_label.keys().copied().collect();
    sorted_labels.sort_unstable();

    for lbl in sorted_labels {
        let Some(adj) = edges_by_label.get_mut(&lbl) else {
            continue;
        };
        let mut contours: Vec<VectorContour> = Vec::new();

        while let Some((&start_pt, list)) = adj.iter().find(|(_, v)| !v.is_empty()) {
            let _ = list;
            let mut loop_edges: Vec<DirEdge> = Vec::new();
            let mut cur = start_pt;
            let mut prev_dir = (0i32, 0i32);

            loop {
                let Some(candidates) = adj.get_mut(&cur) else {
                    break;
                };
                if candidates.is_empty() {
                    break;
                }
                // En cas de croisement en damier, privilégier le virage le plus à droite (garde les régions disjointes)
                let pick_idx = if candidates.len() == 1 || prev_dir == (0, 0) {
                    0
                } else {
                    pick_rightmost_turn(candidates, prev_dir)
                };
                let edge = candidates.swap_remove(pick_idx);
                prev_dir = (
                    edge.to.x as i32 - edge.from.x as i32,
                    edge.to.y as i32 - edge.from.y as i32,
                );
                cur = edge.to;
                loop_edges.push(edge);
                if cur == start_pt {
                    break;
                }
            }

            if loop_edges.len() < 4 {
                continue;
            }

            let contour = if opts.gapless {
                fit_gapless_loop(&loop_edges, &mut shared_chains, tolerance, corner_angle_cos)
            } else {
                let pts: Vec<Pt> = loop_edges.iter().map(|e| e.from.to_pt()).collect();
                fit_closed_polygon(&pts, tolerance, corner_angle_cos)
            };

            if !contour.segments.is_empty() {
                contours.push(contour);
            }
        }

        if !contours.is_empty() {
            let color = palette[lbl as usize];
            shapes.push(VectorShape {
                color,
                stroke_width: None,
                group: rgba_to_hex(color),
                contours,
            });
        }
    }

    let stats = build_stats(&shapes, "DeepCurve Pro", img.width(), img.height());
    Ok(VectorDocument {
        width: img.width() as f64,
        height: img.height() as f64,
        shapes,
        palette,
        stats,
    })
}

fn pick_rightmost_turn(candidates: &[DirEdge], prev_dir: (i32, i32)) -> usize {
    // Ordre des virages en coordonnées écran (Y vers le bas) : droite, tout droit, gauche, demi-tour
    let right = (-prev_dir.1, prev_dir.0);
    let straight = prev_dir;
    let left = (prev_dir.1, -prev_dir.0);
    for pref in [right, straight, left] {
        if let Some(i) = candidates.iter().position(|e| {
            (e.to.x as i32 - e.from.x as i32, e.to.y as i32 - e.from.y as i32) == pref
        }) {
            return i;
        }
    }
    0
}

/// Découpe une boucle fermée aux changements de voisin `right`, ajuste chaque chaîne partagée une seule fois
/// dans un sens canonique, et inverse exactement les Bézier pour la région opposée (0.000 px d'interstice).
fn fit_gapless_loop(
    edges: &[DirEdge],
    cache: &mut HashMap<(GridPt, GridPt, usize, u16, u16), Vec<PathSegment>>,
    tolerance: f64,
    corner_cos: f64,
) -> VectorContour {
    let n = edges.len();
    // Trouver le premier indice où la région voisine change
    let mut break_idx = None;
    for i in 0..n {
        if edges[i].right != edges[(i + n - 1) % n].right {
            break_idx = Some(i);
            break;
        }
    }

    // Si toute la boucle borde un seul voisin (ex. îlot dans une couleur ou fond), ajustement fermé direct
    let Some(start_i) = break_idx else {
        let pts: Vec<Pt> = edges.iter().map(|e| e.from.to_pt()).collect();
        return fit_closed_polygon(&pts, tolerance, corner_cos);
    };

    let mut all_segments: Vec<PathSegment> = Vec::new();
    let start_pt = edges[start_i].from.to_pt();
    let mut i = 0usize;

    while i < n {
        let idx = (start_i + i) % n;
        let left_lbl = edges[idx].left;
        let right_lbl = edges[idx].right;
        let mut chain_pts: Vec<GridPt> = vec![edges[idx].from];

        while i < n {
            let cur_e = edges[(start_i + i) % n];
            if cur_e.right != right_lbl {
                break;
            }
            chain_pts.push(cur_e.to);
            i += 1;
        }

        let first = *chain_pts.first().unwrap();
        let last = *chain_pts.last().unwrap();
        let (a_lbl, b_lbl) = if left_lbl < right_lbl {
            (left_lbl, right_lbl)
        } else {
            (right_lbl, left_lbl)
        };

        let forward_canonical = (first, left_lbl) <= (last, right_lbl);
        let key = if forward_canonical {
            (first, last, chain_pts.len(), a_lbl, b_lbl)
        } else {
            (last, first, chain_pts.len(), a_lbl, b_lbl)
        };

        let fitted = if let Some(cached) = cache.get(&key) {
            if forward_canonical {
                cached.clone()
            } else {
                reverse_segments(last.to_pt(), cached)
            }
        } else {
            let mut pts: Vec<Pt> = chain_pts.iter().map(|p| p.to_pt()).collect();
            if !forward_canonical {
                pts.reverse();
            }
            let segs = fit_open_polyline(&pts, tolerance, corner_cos);
            cache.insert(key, segs.clone());
            if forward_canonical {
                segs
            } else {
                reverse_segments(last.to_pt(), &segs)
            }
        };

        all_segments.extend(fitted);
    }

    VectorContour {
        start: start_pt,
        closed: true,
        segments: all_segments,
    }
}

fn reverse_segments(canonical_start: Pt, segs: &[PathSegment]) -> Vec<PathSegment> {
    let mut starts = Vec::with_capacity(segs.len());
    let mut cur = canonical_start;
    for s in segs {
        starts.push(cur);
        cur = match *s {
            PathSegment::Line { to } => to,
            PathSegment::Cubic { to, .. } => to,
        };
    }
    let mut rev = Vec::with_capacity(segs.len());
    for (s, prev_start) in segs.iter().zip(starts.into_iter()).rev() {
        match *s {
            PathSegment::Line { .. } => rev.push(PathSegment::Line { to: prev_start }),
            PathSegment::Cubic { c1, c2, .. } => rev.push(PathSegment::Cubic {
                c1: c2,
                c2: c1,
                to: prev_start,
            }),
        }
    }
    rev
}

/// Lissage sous-pixel borné (±0.5 px) + détection multi-échelle des coins vifs + Bézier cubiques Schneider + Newton-Raphson.
pub fn fit_open_polyline(raw_pts: &[Pt], tolerance: f64, corner_cos: f64) -> Vec<PathSegment> {
    if raw_pts.len() < 2 {
        return Vec::new();
    }
    if raw_pts.len() == 2 {
        return vec![PathSegment::Line { to: raw_pts[1] }];
    }

    // 1. Si toute la chaîne est déjà une droite exacte (ex. bord droit de lettre), garder un segment unique
    if max_line_deviation(raw_pts) <= 0.15 {
        return vec![PathSegment::Line {
            to: *raw_pts.last().unwrap(),
        }];
    }

    // 2. Lissage sous-pixel borné à ±0.5 px sur les points bruts de la grille (supprime 100 % des marches d'escalier)
    let smoothed = smooth_bounded_open(raw_pts, 6, 0.52);

    // 3. Détection multi-échelle des vrais coins géométriques sur la courbe lissée (pas sur les escaliers 90° bruts)
    let corners = detect_corners_multiscale(&smoothed, corner_cos, false);

    // 4. Ajustement exact entre chaque paire de coins : droite si linéaire, sinon Bézier cubiques Schneider + Newton-Raphson
    let mut out = Vec::new();
    let eff_tol = tolerance.clamp(0.12, 3.0);
    for w in corners.windows(2) {
        let slice = &smoothed[w[0]..=w[1]];
        if slice.len() <= 2 {
            out.push(PathSegment::Line {
                to: *slice.last().unwrap(),
            });
        } else if max_line_deviation(slice) <= eff_tol * 0.7 {
            out.push(PathSegment::Line {
                to: *slice.last().unwrap(),
            });
        } else {
            fit_schneider_chain(slice, eff_tol, &mut out);
        }
    }
    out
}

/// Ajustement sans couture d'un contour fermé (ex. lettre, îlot, boucle complète).
pub fn fit_closed_polygon(raw_pts: &[Pt], tolerance: f64, corner_cos: f64) -> VectorContour {
    if raw_pts.len() < 3 {
        return VectorContour {
            start: raw_pts.first().copied().unwrap_or(Pt::new(0.0, 0.0)),
            closed: true,
            segments: Vec::new(),
        };
    }

    // 1. Lissage cyclique borné à ±0.5 px (aucune couture au point 0)
    let smoothed = smooth_bounded_closed(raw_pts, 6, 0.52);
    let n = smoothed.len();

    // 2. Détection cyclique multi-échelle des coins vifs
    let corners = detect_corners_multiscale(&smoothed, corner_cos, true);
    let eff_tol = tolerance.clamp(0.12, 3.0);

    let mut out = Vec::new();
    if corners.is_empty() {
        // Boucle 100 % courbe (ex. cercle, ovale, intérieur d'un 'o') : découper en 2 arcs symétriques à tangente G1 continue
        let mid = n / 2;
        let mut arc1 = smoothed[0..=mid].to_vec();
        let mut arc2 = Vec::with_capacity(n - mid + 1);
        arc2.extend_from_slice(&smoothed[mid..]);
        arc2.push(smoothed[0]);

        let t0 = cyclic_tangent(&smoothed, 0);
        let tm = cyclic_tangent(&smoothed, mid);
        fit_cubic_recursive(&arc1, t0, tm.scale(-1.0), eff_tol * eff_tol, 0, &mut out);
        fit_cubic_recursive(&arc2, tm, t0.scale(-1.0), eff_tol * eff_tol, 0, &mut out);
        let _ = &mut arc1;

        return VectorContour {
            start: smoothed[0],
            closed: true,
            segments: out,
        };
    }

    // Construire chaque segment entre coin[k] et coin[k+1] (cyclique)
    let c_len = corners.len();
    for k in 0..c_len {
        let a = corners[k];
        let b = corners[(k + 1) % c_len];
        let mut slice = Vec::new();
        let mut idx = a;
        loop {
            slice.push(smoothed[idx]);
            if idx == b {
                break;
            }
            idx = (idx + 1) % n;
        }
        if slice.len() <= 2 {
            out.push(PathSegment::Line {
                to: *slice.last().unwrap(),
            });
        } else if max_line_deviation(&slice) <= eff_tol * 0.7 {
            out.push(PathSegment::Line {
                to: *slice.last().unwrap(),
            });
        } else {
            fit_schneider_chain(&slice, eff_tol, &mut out);
        }
    }

    VectorContour {
        start: smoothed[corners[0]],
        closed: true,
        segments: out,
    }
}

/// Lissage itératif borné (±max_disp px) sur une chaîne ouverte : supprime l'aliasing pixel sans déplacer les extrémités.
fn smooth_bounded_open(orig: &[Pt], passes: usize, max_disp: f64) -> Vec<Pt> {
    let n = orig.len();
    if n <= 2 {
        return orig.to_vec();
    }
    let mut cur = orig.to_vec();
    let mut next = cur.clone();
    for _ in 0..passes {
        next[0] = orig[0];
        next[n - 1] = orig[n - 1];
        for i in 1..n - 1 {
            let avg_x = 0.25 * cur[i - 1].x + 0.5 * cur[i].x + 0.25 * cur[i + 1].x;
            let avg_y = 0.25 * cur[i - 1].y + 0.5 * cur[i].y + 0.25 * cur[i + 1].y;
            let dx = (avg_x - orig[i].x).clamp(-max_disp, max_disp);
            let dy = (avg_y - orig[i].y).clamp(-max_disp, max_disp);
            next[i] = Pt::new(orig[i].x + dx, orig[i].y + dy);
        }
        std::mem::swap(&mut cur, &mut next);
    }
    cur
}

/// Lissage itératif borné (±max_disp px) sur un contour fermé (sans couture au point 0).
fn smooth_bounded_closed(orig: &[Pt], passes: usize, max_disp: f64) -> Vec<Pt> {
    let n = orig.len();
    if n <= 3 {
        return orig.to_vec();
    }
    let mut cur = orig.to_vec();
    let mut next = cur.clone();
    for _ in 0..passes {
        for i in 0..n {
            let prev = cur[(i + n - 1) % n];
            let c = cur[i];
            let nxt = cur[(i + 1) % n];
            let avg_x = 0.25 * prev.x + 0.5 * c.x + 0.25 * nxt.x;
            let avg_y = 0.25 * prev.y + 0.5 * c.y + 0.25 * nxt.y;
            let dx = (avg_x - orig[i].x).clamp(-max_disp, max_disp);
            let dy = (avg_y - orig[i].y).clamp(-max_disp, max_disp);
            next[i] = Pt::new(orig[i].x + dx, orig[i].y + dy);
        }
        std::mem::swap(&mut cur, &mut next);
    }
    cur
}

fn cyclic_tangent(pts: &[Pt], i: usize) -> Pt {
    let n = pts.len();
    let k = (n / 12).clamp(1, 3);
    let prev = pts[(i + n - k) % n];
    let nxt = pts[(i + k) % n];
    nxt.sub(prev).normalize()
}

/// Détection multi-échelle des coins vifs sur une courbe lissée (ignore les marches pixel, garde les vrais serifs/angles).
fn detect_corners_multiscale(pts: &[Pt], corner_cos: f64, closed: bool) -> Vec<usize> {
    let n = pts.len();
    let k = 3usize; // Fenêtre ~3 px de chaque côté pour mesurer la vraie direction locale
    if n < 2 * k + 2 {
        return if closed { Vec::new() } else { vec![0, n - 1] };
    }

    // Seuil d'angle réel : corner_cos haut = plus sensible aux coins ; on borne pour éviter les faux coins sur les courbes
    let thresh = corner_cos.clamp(0.15, 0.72);
    let mut scores = vec![f64::MAX; n];

    let range = if closed { 0..n } else { k..(n - k) };
    for i in range {
        let p_prev = if closed { pts[(i + n - k) % n] } else { pts[i - k] };
        let p_cur = pts[i];
        let p_next = if closed { pts[(i + k) % n] } else { pts[i + k] };

        let v1 = p_cur.sub(p_prev);
        let v2 = p_next.sub(p_cur);
        if v1.len() < 1.5 || v2.len() < 1.5 {
            continue;
        }
        let cos_a = v1.normalize().dot(v2.normalize());
        if cos_a < thresh {
            scores[i] = cos_a;
        }
    }

    // Suppression des non-minima locaux dans un rayon de 4 points (un seul sommet exact par coin)
    let mut corners = Vec::new();
    if !closed {
        corners.push(0);
    }
    for i in 0..n {
        if scores[i] >= thresh {
            continue;
        }
        let mut is_min = true;
        for d in 1..=4 {
            let l = if closed {
                Some((i + n - d) % n)
            } else if i >= d {
                Some(i - d)
            } else {
                None
            };
            let r = if closed {
                Some((i + d) % n)
            } else if i + d < n {
                Some(i + d)
            } else {
                None
            };
            if let Some(li) = l {
                if scores[li] < scores[i] || (scores[li] == scores[i] && li < i) {
                    is_min = false;
                    break;
                }
            }
            if let Some(ri) = r {
                if scores[ri] < scores[i] {
                    is_min = false;
                    break;
                }
            }
        }
        if is_min && (closed || (i > 2 && i + 2 < n)) {
            corners.push(i);
        }
    }
    if !closed {
        corners.push(n - 1);
    }
    corners
}

fn max_line_deviation(pts: &[Pt]) -> f64 {
    let a = pts[0];
    let b = *pts.last().unwrap();
    let ab = b.sub(a);
    let len = ab.len();
    if len < 1e-9 {
        return pts.iter().map(|p| p.dist(a)).fold(0.0, f64::max);
    }
    pts.iter()
        .map(|p| {
            let ap = p.sub(a);
            (ap.x * ab.y - ap.y * ab.x).abs() / len
        })
        .fold(0.0, f64::max)
}

/// Tangente robuste aux extrémités (fenêtre jusqu'à 3 points pour éviter le bruit d'un seul pixel).
fn left_tangent(pts: &[Pt]) -> Pt {
    let k = (pts.len() - 1).min(3);
    let mut v = Pt::new(0.0, 0.0);
    for i in 1..=k {
        let w = (k + 1 - i) as f64;
        v = v.add(pts[i].sub(pts[0]).scale(w));
    }
    let n = v.normalize();
    if n.len() > 1e-9 {
        n
    } else {
        pts[1].sub(pts[0]).normalize()
    }
}

fn right_tangent(pts: &[Pt]) -> Pt {
    let last = pts.len() - 1;
    let k = last.min(3);
    let mut v = Pt::new(0.0, 0.0);
    for i in 1..=k {
        let w = (k + 1 - i) as f64;
        v = v.add(pts[last - i].sub(pts[last]).scale(w));
    }
    let n = v.normalize();
    if n.len() > 1e-9 {
        n
    } else {
        pts[last - 1].sub(pts[last]).normalize()
    }
}

/// Algorithme complet de Philip Schneider : moindres carrés + reparamétrisation Newton-Raphson.
fn fit_schneider_chain(pts: &[Pt], tol: f64, out: &mut Vec<PathSegment>) {
    if pts.len() < 2 {
        return;
    }
    if pts.len() == 2 {
        out.push(PathSegment::Line { to: pts[1] });
        return;
    }
    let t_hat1 = left_tangent(pts);
    let t_hat2 = right_tangent(pts);
    fit_cubic_recursive(pts, t_hat1, t_hat2, tol * tol, 0, out);
}

fn fit_cubic_recursive(
    pts: &[Pt],
    t_hat1: Pt,
    t_hat2: Pt,
    err_sq: f64,
    depth: u32,
    out: &mut Vec<PathSegment>,
) {
    let n = pts.len();
    if n == 2 {
        let dist = pts[0].dist(pts[1]) / 3.0;
        out.push(PathSegment::Cubic {
            c1: pts[0].add(t_hat1.scale(dist)),
            c2: pts[1].add(t_hat2.scale(dist)),
            to: pts[1],
        });
        return;
    }

    let mut u = chord_length_parameterize(pts);
    let mut bez = generate_bezier(pts, &u, t_hat1, t_hat2);
    let (mut max_err, mut split) = compute_max_error(pts, &bez, &u);

    if max_err <= err_sq {
        out.push(PathSegment::Cubic {
            c1: bez[1],
            c2: bez[2],
            to: bez[3],
        });
        return;
    }

    // Itérations de reparamétrisation Newton-Raphson (améliore drastiquement la fluidité avec moins de nœuds)
    let iter_err_sq = err_sq * 16.0;
    if max_err < iter_err_sq {
        for _ in 0..4 {
            reparameterize(pts, &mut u, &bez);
            bez = generate_bezier(pts, &u, t_hat1, t_hat2);
            let (e, sp) = compute_max_error(pts, &bez, &u);
            max_err = e;
            split = sp;
            if max_err <= err_sq {
                out.push(PathSegment::Cubic {
                    c1: bez[1],
                    c2: bez[2],
                    to: bez[3],
                });
                return;
            }
        }
    }

    if depth >= 10 || n <= 4 {
        out.push(PathSegment::Cubic {
            c1: bez[1],
            c2: bez[2],
            to: bez[3],
        });
        return;
    }

    let split = split.clamp(2, n - 3);
    // Tangente centrale lissée pour garantir une jonction G1 parfaitement continue sans angle cassé
    let v1 = pts[split - 1].sub(pts[split]);
    let v2 = pts[split].sub(pts[split + 1]);
    let t_center = v1.add(v2).normalize();
    let t_center = if t_center.len() > 1e-9 {
        t_center
    } else {
        pts[split - 1].sub(pts[split + 1]).normalize()
    };

    fit_cubic_recursive(&pts[..=split], t_hat1, t_center, err_sq, depth + 1, out);
    fit_cubic_recursive(
        &pts[split..],
        t_center.scale(-1.0),
        t_hat2,
        err_sq,
        depth + 1,
        out,
    );
}

fn reparameterize(pts: &[Pt], u: &mut [f64], bez: &[Pt; 4]) {
    for i in 1..pts.len() - 1 {
        u[i] = newton_raphson_root_find(bez, pts[i], u[i]).clamp(0.0, 1.0);
    }
}

fn newton_raphson_root_find(q: &[Pt; 4], p: Pt, u: f64) -> f64 {
    let q_u = eval_cubic(q, u);
    // Q'(u)
    let q1 = [
        q[1].sub(q[0]).scale(3.0),
        q[2].sub(q[1]).scale(3.0),
        q[3].sub(q[2]).scale(3.0),
    ];
    let mu = 1.0 - u;
    let q1_u = q1[0]
        .scale(mu * mu)
        .add(q1[1].scale(2.0 * mu * u))
        .add(q1[2].scale(u * u));
    // Q''(u)
    let q2 = [q1[1].sub(q1[0]).scale(2.0), q1[2].sub(q1[1]).scale(2.0)];
    let q2_u = q2[0].scale(mu).add(q2[1].scale(u));

    let diff = q_u.sub(p);
    let num = diff.dot(q1_u);
    let den = q1_u.dot(q1_u) + diff.dot(q2_u);
    if den.abs() < 1e-12 {
        u
    } else {
        u - num / den
    }
}

fn chord_length_parameterize(pts: &[Pt]) -> Vec<f64> {
    let mut u = vec![0.0; pts.len()];
    for i in 1..pts.len() {
        u[i] = u[i - 1] + pts[i].dist(pts[i - 1]);
    }
    let total = *u.last().unwrap();
    if total > 1e-12 {
        for v in &mut u {
            *v /= total;
        }
    }
    u
}

fn generate_bezier(pts: &[Pt], u: &[f64], t1: Pt, t2: Pt) -> [Pt; 4] {
    let p0 = pts[0];
    let p3 = *pts.last().unwrap();
    let mut c = [[0.0f64; 2]; 2];
    let mut x = [0.0f64; 2];

    for (i, &ui) in u.iter().enumerate() {
        let mu = 1.0 - ui;
        let b0 = mu * mu * mu;
        let b1 = 3.0 * ui * mu * mu;
        let b2 = 3.0 * ui * ui * mu;
        let b3 = ui * ui * ui;

        let a1 = t1.scale(b1);
        let a2 = t2.scale(b2);
        c[0][0] += a1.dot(a1);
        c[0][1] += a1.dot(a2);
        c[1][0] = c[0][1];
        c[1][1] += a2.dot(a2);

        let tmp = pts[i].sub(p0.scale(b0 + b1).add(p3.scale(b2 + b3)));
        x[0] += a1.dot(tmp);
        x[1] += a2.dot(tmp);
    }

    let det = c[0][0] * c[1][1] - c[1][0] * c[0][1];
    let (mut alpha1, mut alpha2) = if det.abs() > 1e-12 {
        (
            (x[0] * c[1][1] - x[1] * c[0][1]) / det,
            (c[0][0] * x[1] - c[1][0] * x[0]) / det,
        )
    } else {
        (0.0, 0.0)
    };

    let seg_len = p0.dist(p3);
    let eps = 1e-6 * seg_len;
    if alpha1 < eps || alpha2 < eps {
        alpha1 = seg_len / 3.0;
        alpha2 = seg_len / 3.0;
    }

    [p0, p0.add(t1.scale(alpha1)), p3.add(t2.scale(alpha2)), p3]
}

fn eval_cubic(bez: &[Pt; 4], t: f64) -> Pt {
    let mt = 1.0 - t;
    let b0 = mt * mt * mt;
    let b1 = 3.0 * mt * mt * t;
    let b2 = 3.0 * mt * t * t;
    let b3 = t * t * t;
    Pt::new(
        b0 * bez[0].x + b1 * bez[1].x + b2 * bez[2].x + b3 * bez[3].x,
        b0 * bez[0].y + b1 * bez[1].y + b2 * bez[2].y + b3 * bez[3].y,
    )
}

fn compute_max_error(pts: &[Pt], bez: &[Pt; 4], u: &[f64]) -> (f64, usize) {
    let mut max_d = 0.0;
    let mut split = pts.len() / 2;
    for i in 1..pts.len() - 1 {
        let p = eval_cubic(bez, u[i]);
        let d = p.dist_sq(pts[i]);
        if d > max_d {
            max_d = d;
            split = i;
        }
    }
    (max_d, split)
}

/// Supprime les petites composantes connexes (< min_area) en les fusionnant dans leur voisin majoritaire.
fn despeckle_labels(labels: &mut [u16], w: usize, h: usize, min_area: usize) {
    let mut visited = vec![false; w * h];
    let mut queue = VecDeque::new();
    let mut comp = Vec::new();
    let mut neighbor_counts: HashMap<u16, usize> = HashMap::new();

    for y in 0..h {
        for x in 0..w {
            let start = y * w + x;
            if visited[start] || labels[start] == TRANSPARENT_LABEL {
                continue;
            }
            let target = labels[start];
            comp.clear();
            neighbor_counts.clear();
            visited[start] = true;
            queue.push_back((x, y));

            while let Some((cx, cy)) = queue.pop_front() {
                let cidx = cy * w + cx;
                comp.push(cidx);
                for (nx, ny) in [
                    (cx.wrapping_sub(1), cy),
                    (cx + 1, cy),
                    (cx, cy.wrapping_sub(1)),
                    (cx, cy + 1),
                ] {
                    if nx < w && ny < h {
                        let nidx = ny * w + nx;
                        let nl = labels[nidx];
                        if nl == target {
                            if !visited[nidx] {
                                visited[nidx] = true;
                                queue.push_back((nx, ny));
                            }
                        } else {
                            *neighbor_counts.entry(nl).or_insert(0) += 1;
                        }
                    }
                }
            }

            if comp.len() < min_area {
                if let Some((&best_lbl, _)) = neighbor_counts.iter().max_by_key(|&(_, &c)| c) {
                    for &idx in &comp {
                        labels[idx] = best_lbl;
                    }
                }
            }
        }
    }
}
