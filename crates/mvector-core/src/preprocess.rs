//! Recadrage, masque polygone/lasso et filtrage bilatéral préservant les arêtes.

use crate::{CoreError, CoreResult, CropRect, Pt};
use image::{imageops, Rgba, RgbaImage};
use rayon::prelude::*;

/// Sur-échantillonnage Lanczos3 + accentuation douce (Unsharp Mask) pour les petites zones recadrées (< 480 px).
/// Transforme les traits d'1–2 px en contours lisses de 4–8 px avant vectorisation.
pub fn upscale_and_sharpen(img: &RgbaImage, scale: u32) -> RgbaImage {
    if scale <= 1 {
        return img.clone();
    }
    let nw = img.width().saturating_mul(scale);
    let nh = img.height().saturating_mul(scale);
    let up = imageops::resize(img, nw, nh, imageops::FilterType::Lanczos3);
    // Unsharp mask léger (sigma 1.0, threshold 4) pour redonner du tranchant aux bords des lettres
    imageops::unsharpen(&up, 1.0, 4)
}

pub fn crop_image(img: &RgbaImage, crop: CropRect) -> CoreResult<RgbaImage> {
    let w = img.width();
    let h = img.height();
    if crop.width == 0 || crop.height == 0 || crop.x >= w || crop.y >= h {
        return Err(CoreError::InvalidCrop);
    }
    let cw = crop.width.min(w - crop.x);
    let ch = crop.height.min(h - crop.y);
    if cw == 0 || ch == 0 {
        return Err(CoreError::InvalidCrop);
    }
    Ok(imageops::crop_imm(img, crop.x, crop.y, cw, ch).to_image())
}

/// Masque l'image hors du polygone (ray-casting even-odd).
pub fn apply_polygon_mask(img: &mut RgbaImage, poly: &[Pt]) {
    let w = img.width();
    let h = img.height();
    for y in 0..h {
        let py = y as f64 + 0.5;
        for x in 0..w {
            let px = x as f64 + 0.5;
            if !point_in_polygon(px, py, poly) {
                img.put_pixel(x, y, Rgba([0, 0, 0, 0]));
            }
        }
    }
}

fn point_in_polygon(px: f64, py: f64, poly: &[Pt]) -> bool {
    let mut inside = false;
    let n = poly.len();
    let mut j = n - 1;
    for i in 0..n {
        let xi = poly[i].x;
        let yi = poly[i].y;
        let xj = poly[j].x;
        let yj = poly[j].y;
        let intersect = ((yi > py) != (yj > py))
            && (px < (xj - xi) * (py - yi) / ((yj - yi) + 1e-12) + xi);
        if intersect {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// Filtre bilatéral rapide préservant les arêtes nettes (réduit les artefacts JPEG et le grain).
pub fn bilateral_filter(img: &RgbaImage, strength: f32) -> RgbaImage {
    let w = img.width() as i32;
    let h = img.height() as i32;
    let radius: i32 = if strength > 0.6 { 2 } else { 1 };
    let sigma_space = 1.5 + strength * 2.0;
    let sigma_color = 18.0 + strength * 35.0;
    let inv_2ss = 1.0 / (2.0 * sigma_space * sigma_space);
    let inv_2sc = 1.0 / (2.0 * sigma_color * sigma_color);

    let src = img.as_raw();
    let stride = (w * 4) as usize;

    let rows: Vec<Vec<u8>> = (0..h)
        .into_par_iter()
        .map(|y| {
            let mut row = vec![0u8; stride];
            for x in 0..w {
                let c_idx = (y as usize) * stride + (x as usize) * 4;
                let cr = src[c_idx] as f32;
                let cg = src[c_idx + 1] as f32;
                let cb = src[c_idx + 2] as f32;
                let ca = src[c_idx + 3];
                if ca < 8 {
                    row[(x as usize) * 4 + 3] = ca;
                    continue;
                }

                let mut sum_r = 0.0f32;
                let mut sum_g = 0.0f32;
                let mut sum_b = 0.0f32;
                let mut sum_w = 0.0f32;

                for dy in -radius..=radius {
                    let ny = (y + dy).clamp(0, h - 1);
                    for dx in -radius..=radius {
                        let nx = (x + dx).clamp(0, w - 1);
                        let n_idx = (ny as usize) * stride + (nx as usize) * 4;
                        if src[n_idx + 3] < 8 {
                            continue;
                        }
                        let nr = src[n_idx] as f32;
                        let ng = src[n_idx + 1] as f32;
                        let nb = src[n_idx + 2] as f32;

                        let ds = (dx * dx + dy * dy) as f32;
                        let dc = (nr - cr).powi(2) + (ng - cg).powi(2) + (nb - cb).powi(2);
                        let weight = (-ds * inv_2ss - dc * inv_2sc).exp();
                        sum_r += nr * weight;
                        sum_g += ng * weight;
                        sum_b += nb * weight;
                        sum_w += weight;
                    }
                }

                let out_idx = (x as usize) * 4;
                if sum_w > 1e-6 {
                    row[out_idx] = (sum_r / sum_w).round().clamp(0.0, 255.0) as u8;
                    row[out_idx + 1] = (sum_g / sum_w).round().clamp(0.0, 255.0) as u8;
                    row[out_idx + 2] = (sum_b / sum_w).round().clamp(0.0, 255.0) as u8;
                } else {
                    row[out_idx] = src[c_idx];
                    row[out_idx + 1] = src[c_idx + 1];
                    row[out_idx + 2] = src[c_idx + 2];
                }
                row[out_idx + 3] = ca;
            }
            row
        })
        .collect();

    let mut out_raw = Vec::with_capacity(src.len());
    for r in rows {
        out_raw.extend_from_slice(&r);
    }
    RgbaImage::from_raw(img.width(), img.height(), out_raw).unwrap_or_else(|| img.clone())
}
