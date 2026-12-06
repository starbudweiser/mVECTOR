//! Détourage et isolation algorithmiques : fond auto, logo CIELAB, texte Sauvola, baguette magique, palette.

use crate::color::{delta_e, delta_e_sq, lab_to_rgb, rgb_to_lab, Lab};
use image::RgbaImage;
use std::collections::VecDeque;

/// Applique un masque alpha (0..255) sur l'image en conservant la transparence existante.
pub fn apply_alpha_mask(img: &mut RgbaImage, mask: &[u8]) {
    let w = img.width() as usize;
    let h = img.height() as usize;
    if mask.len() != w * h {
        return;
    }
    for (i, px) in img.pixels_mut().enumerate() {
        let m = mask[i] as u16;
        let a = px[3] as u16;
        px[3] = ((a * m) / 255) as u8;
    }
}

/// Échantillonne la couleur dominante sur les 4 bords de l'image en espace CIELAB.
fn estimate_border_lab(img: &RgbaImage) -> Lab {
    let w = img.width();
    let h = img.height();
    if w == 0 || h == 0 {
        return Lab::default();
    }
    let mut sum_l = 0.0f64;
    let mut sum_a = 0.0f64;
    let mut sum_b = 0.0f64;
    let mut count = 0usize;

    let mut sample = |x: u32, y: u32| {
        let p = img.get_pixel(x, y);
        if p[3] > 200 {
            let lab = rgb_to_lab(p[0], p[1], p[2]);
            sum_l += lab.l as f64;
            sum_a += lab.a as f64;
            sum_b += lab.b as f64;
            count += 1;
        }
    };

    for x in 0..w {
        sample(x, 0);
        sample(x, h - 1);
    }
    for y in 1..h.saturating_sub(1) {
        sample(0, y);
        sample(w - 1, y);
    }

    if count == 0 {
        return Lab::default();
    }
    Lab {
        l: (sum_l / count as f64) as f32,
        a: (sum_a / count as f64) as f32,
        b: (sum_b / count as f64) as f32,
    }
}

/// Suppression automatique d'arrière-plan par propagation depuis les bords en CIELAB ΔE.
pub fn remove_background_auto(img: &RgbaImage, tolerance_de: f32) -> Vec<u8> {
    let w = img.width() as usize;
    let h = img.height() as usize;
    let mut mask = vec![255u8; w * h];
    if w == 0 || h == 0 {
        return mask;
    }

    let bg_lab = estimate_border_lab(img);
    let mut visited = vec![false; w * h];
    let mut queue = VecDeque::with_capacity(w * 2 + h * 2);

    // Ensemencement sur tout le périmètre
    for x in 0..w {
        for y in [0, h - 1] {
            let idx = y * w + x;
            if !visited[idx] {
                let p = img.get_pixel(x as u32, y as u32);
                let lab = rgb_to_lab(p[0], p[1], p[2]);
                if p[3] < 32 || delta_e(lab, bg_lab) <= tolerance_de * 1.25 {
                    visited[idx] = true;
                    queue.push_back((x, y, lab));
                }
            }
        }
    }
    for y in 1..h.saturating_sub(1) {
        for x in [0, w - 1] {
            let idx = y * w + x;
            if !visited[idx] {
                let p = img.get_pixel(x as u32, y as u32);
                let lab = rgb_to_lab(p[0], p[1], p[2]);
                if p[3] < 32 || delta_e(lab, bg_lab) <= tolerance_de * 1.25 {
                    visited[idx] = true;
                    queue.push_back((x, y, lab));
                }
            }
        }
    }

    let step_de = tolerance_de * 0.65;
    while let Some((x, y, prev_lab)) = queue.pop_front() {
        mask[y * w + x] = 0;
        let neighbors = [
            (x.wrapping_sub(1), y),
            (x + 1, y),
            (x, y.wrapping_sub(1)),
            (x, y + 1),
        ];
        for (nx, ny) in neighbors {
            if nx < w && ny < h {
                let nidx = ny * w + nx;
                if !visited[nidx] {
                    let p = img.get_pixel(nx as u32, ny as u32);
                    let nlab = rgb_to_lab(p[0], p[1], p[2]);
                    let close_bg = delta_e(nlab, bg_lab) <= tolerance_de;
                    let close_prev = delta_e(nlab, prev_lab) <= step_de
                        && delta_e(nlab, bg_lab) <= tolerance_de * 1.6;
                    if p[3] < 32 || close_bg || close_prev {
                        visited[nidx] = true;
                        queue.push_back((nx, ny, nlab));
                    }
                }
            }
        }
    }

    mask
}

/// Isolation de logo / aplat chromatique : supprime le fond globalement en CIELAB ΔE.
pub fn isolate_logo_cielab(img: &RgbaImage, tolerance_de: f32) -> Vec<u8> {
    let w = img.width() as usize;
    let h = img.height() as usize;
    let bg_lab = estimate_border_lab(img);
    let mut mask = vec![255u8; w * h];
    for (i, p) in img.pixels().enumerate() {
        if p[3] < 24 {
            mask[i] = 0;
            continue;
        }
        let d = delta_e(rgb_to_lab(p[0], p[1], p[2]), bg_lab);
        if d <= tolerance_de {
            mask[i] = 0;
        }
    }
    mask
}

/// Isolation de texte / typographie par seuillage adaptatif local de Sauvola (intégrales d'image O(N)).
pub fn isolate_text_sauvola(img: &RgbaImage) -> Vec<u8> {
    let w = img.width() as usize;
    let h = img.height() as usize;
    let mut mask = vec![0u8; w * h];
    if w < 4 || h < 4 {
        return mask;
    }

    // Luminance + images intégrales (somme et somme des carrés)
    let mut lum = vec![0.0f64; w * h];
    let mut border_sum = 0.0f64;
    let mut border_cnt = 0usize;
    for y in 0..h {
        for x in 0..w {
            let p = img.get_pixel(x as u32, y as u32);
            let l = 0.299 * p[0] as f64 + 0.587 * p[1] as f64 + 0.114 * p[2] as f64;
            lum[y * w + x] = l;
            if x == 0 || y == 0 || x == w - 1 || y == h - 1 {
                border_sum += l;
                border_cnt += 1;
            }
        }
    }
    let dark_bg = (border_sum / border_cnt.max(1) as f64) < 128.0;
    if dark_bg {
        for v in &mut lum {
            *v = 255.0 - *v;
        }
    }

    let stride = w + 1;
    let mut integ = vec![0.0f64; (h + 1) * stride];
    let mut integ_sq = vec![0.0f64; (h + 1) * stride];
    for y in 0..h {
        let mut row_s = 0.0;
        let mut row_sq = 0.0;
        for x in 0..w {
            let v = lum[y * w + x];
            row_s += v;
            row_sq += v * v;
            let idx = (y + 1) * stride + (x + 1);
            integ[idx] = integ[y * stride + (x + 1)] + row_s;
            integ_sq[idx] = integ_sq[y * stride + (x + 1)] + row_sq;
        }
    }

    let radius = ((w.min(h) / 24).clamp(7, 25)) as isize;
    let k = 0.28f64;
    let r_dyn = 128.0f64;

    for y in 0..h {
        let y0 = (y as isize - radius).max(0) as usize;
        let y1 = (y as isize + radius).min(h as isize - 1) as usize;
        for x in 0..w {
            let x0 = (x as isize - radius).max(0) as usize;
            let x1 = (x as isize + radius).min(w as isize - 1) as usize;
            let area = ((x1 - x0 + 1) * (y1 - y0 + 1)) as f64;
            let sum = integ[(y1 + 1) * stride + (x1 + 1)]
                - integ[y0 * stride + (x1 + 1)]
                - integ[(y1 + 1) * stride + x0]
                + integ[y0 * stride + x0];
            let sum_sq = integ_sq[(y1 + 1) * stride + (x1 + 1)]
                - integ_sq[y0 * stride + (x1 + 1)]
                - integ_sq[(y1 + 1) * stride + x0]
                + integ_sq[y0 * stride + x0];
            let mean = sum / area;
            let var = (sum_sq / area - mean * mean).max(0.0);
            let std = var.sqrt();
            let thresh = mean * (1.0 + k * (std / r_dyn - 1.0));
            if lum[y * w + x] < thresh && std > 6.0 {
                mask[y * w + x] = 255;
            }
        }
    }

    mask
}

/// Baguette magique perceptuelle en espace CIELAB (contiguë ou globale).
pub fn magic_wand_mask(
    img: &RgbaImage,
    seed_x: u32,
    seed_y: u32,
    tolerance_de: f32,
    contiguous: bool,
) -> Vec<u8> {
    let w = img.width() as usize;
    let h = img.height() as usize;
    let mut mask = vec![0u8; w * h];
    if w == 0 || h == 0 || seed_x >= img.width() || seed_y >= img.height() {
        return mask;
    }

    let sp = img.get_pixel(seed_x, seed_y);
    let seed_lab = rgb_to_lab(sp[0], sp[1], sp[2]);

    if !contiguous {
        for (i, p) in img.pixels().enumerate() {
            if p[3] >= 24 && delta_e(rgb_to_lab(p[0], p[1], p[2]), seed_lab) <= tolerance_de {
                mask[i] = 255;
            }
        }
        return mask;
    }

    let mut visited = vec![false; w * h];
    let mut queue = VecDeque::new();
    let sx = seed_x as usize;
    let sy = seed_y as usize;
    visited[sy * w + sx] = true;
    queue.push_back((sx, sy));

    while let Some((x, y)) = queue.pop_front() {
        mask[y * w + x] = 255;
        for (nx, ny) in [
            (x.wrapping_sub(1), y),
            (x + 1, y),
            (x, y.wrapping_sub(1)),
            (x, y + 1),
        ] {
            if nx < w && ny < h {
                let idx = ny * w + nx;
                if !visited[idx] {
                    let p = img.get_pixel(nx as u32, ny as u32);
                    if p[3] >= 24 && delta_e(rgb_to_lab(p[0], p[1], p[2]), seed_lab) <= tolerance_de
                    {
                        visited[idx] = true;
                        queue.push_back((nx, ny));
                    }
                }
            }
        }
    }

    mask
}

/// Extraction rapide et déterministe d'une palette dominante par K-Means++ en espace CIELAB.
pub fn extract_palette_cielab(img: &RgbaImage, max_colors: usize) -> Vec<[u8; 4]> {
    let k = max_colors.clamp(2, 64);
    let total = (img.width() as usize) * (img.height() as usize);
    let step = (total / 12_000).max(1);

    let mut samples: Vec<Lab> = Vec::with_capacity(total / step + 1);
    for (i, p) in img.pixels().enumerate() {
        if i % step == 0 && p[3] >= 128 {
            samples.push(rgb_to_lab(p[0], p[1], p[2]));
        }
    }
    if samples.is_empty() {
        return vec![[0, 0, 0, 255]];
    }

    // Initialisation déterministe K-Means++ (farthest-first)
    let mut centers = Vec::with_capacity(k);
    centers.push(samples[samples.len() / 2]);
    let mut min_dists = vec![f32::MAX; samples.len()];

    while centers.len() < k {
        let last = *centers.last().unwrap();
        let mut best_idx = 0usize;
        let mut best_d = -1.0f32;
        for (i, &s) in samples.iter().enumerate() {
            let d = delta_e_sq(s, last);
            if d < min_dists[i] {
                min_dists[i] = d;
            }
            if min_dists[i] > best_d {
                best_d = min_dists[i];
                best_idx = i;
            }
        }
        if best_d < 4.0 {
            break;
        }
        centers.push(samples[best_idx]);
    }

    let c_len = centers.len();
    let mut counts = vec![0usize; c_len];
    for _ in 0..10 {
        let mut sums = vec![(0.0f64, 0.0f64, 0.0f64); c_len];
        counts.fill(0);
        for &s in &samples {
            let mut best = 0;
            let mut bd = f32::MAX;
            for (ci, &c) in centers.iter().enumerate() {
                let d = delta_e_sq(s, c);
                if d < bd {
                    bd = d;
                    best = ci;
                }
            }
            sums[best].0 += s.l as f64;
            sums[best].1 += s.a as f64;
            sums[best].2 += s.b as f64;
            counts[best] += 1;
        }
        for ci in 0..c_len {
            if counts[ci] > 0 {
                let inv = 1.0 / counts[ci] as f64;
                centers[ci] = Lab {
                    l: (sums[ci].0 * inv) as f32,
                    a: (sums[ci].1 * inv) as f32,
                    b: (sums[ci].2 * inv) as f32,
                };
            }
        }
    }

    let mut indexed: Vec<(usize, Lab)> = centers
        .into_iter()
        .zip(counts)
        .filter(|(_, cnt)| *cnt > 0)
        .map(|(lab, cnt)| (cnt, lab))
        .collect();
    indexed.sort_by(|a, b| b.0.cmp(&a.0));

    // Fusion perceptuelle des couleurs quasi identiques (ΔE < 11) pour éviter les éclats sur aplats bruités
    let mut merged: Vec<(usize, Lab)> = Vec::new();
    for (cnt, lab) in indexed {
        if let Some(existing) = merged.iter_mut().find(|(_, ml)| delta_e(*ml, lab) < 11.0) {
            let total = (existing.0 + cnt) as f32;
            existing.1 = Lab {
                l: (existing.1.l * existing.0 as f32 + lab.l * cnt as f32) / total,
                a: (existing.1.a * existing.0 as f32 + lab.a * cnt as f32) / total,
                b: (existing.1.b * existing.0 as f32 + lab.b * cnt as f32) / total,
            };
            existing.0 += cnt;
        } else {
            merged.push((cnt, lab));
        }
    }

    merged
        .into_iter()
        .map(|(_, lab)| {
            let rgb = lab_to_rgb(lab);
            [rgb[0], rgb[1], rgb[2], 255]
        })
        .collect()
}
