//! Analyseur automatique de document : détecte le type d'image (logo, typo, dessin au trait,
//! illustration, graphisme transparent, photo) et choisit la meilleure stratégie de détourage et vectorisation.

use crate::color::{delta_e, rgb_to_lab, Lab};
use crate::{IsolationMode, LayerMode, VectorEngine, VectorizeOptions};
use image::RgbaImage;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DocumentKind {
    TransparentGraphic,
    LineArt,
    Typography,
    FlatLogo,
    Illustration,
    PhotoSubject,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutoAnalysis {
    pub kind: DocumentKind,
    pub label_key: String,
    pub summary_key: String,
    pub detected_colors: usize,
    pub suggest_ai_redraw: bool,
    pub recommended_options: VectorizeOptions,
}

/// Analyse mathématique rapide (< 15 ms) du document en espace CIELAB + gradients + structure.
pub fn analyze_image(img: &RgbaImage) -> AutoAnalysis {
    let w = img.width() as usize;
    let h = img.height() as usize;
    if w < 4 || h < 4 {
        return AutoAnalysis {
            kind: DocumentKind::FlatLogo,
            label_key: "auto.kind_logo".into(),
            summary_key: "auto.sum_logo".into(),
            detected_colors: 2,
            suggest_ai_redraw: false,
            recommended_options: VectorizeOptions::default(),
        };
    }

    // Sous-échantillonnage régulier pour garder l'analyse instantanée même sur une image 4K
    let step = ((w.max(h)) / 320).max(1);
    let mut total_sampled = 0usize;
    let mut transparent_sampled = 0usize;
    let mut chroma_sampled = 0usize;

    // Histogramme quantifié 4 bits par canal (4096 bins) pour compter les vraies couleurs dominantes
    let mut color_bins = vec![0u32; 4096];

    // Statistiques du périmètre (détection de fond uni / studio / scan)
    let mut border_labs: Vec<Lab> = Vec::new();
    for x in (0..w).step_by(step) {
        for y in [0, h - 1] {
            let p = img.get_pixel(x as u32, y as u32);
            if p[3] >= 200 {
                border_labs.push(rgb_to_lab(p[0], p[1], p[2]));
            }
        }
    }
    for y in (step..h.saturating_sub(1)).step_by(step) {
        for x in [0, w - 1] {
            let p = img.get_pixel(x as u32, y as u32);
            if p[3] >= 200 {
                border_labs.push(rgb_to_lab(p[0], p[1], p[2]));
            }
        }
    }

    let bg_lab = if border_labs.is_empty() {
        Lab { l: 100.0, a: 0.0, b: 0.0 }
    } else {
        let inv = 1.0 / border_labs.len() as f32;
        Lab {
            l: border_labs.iter().map(|c| c.l).sum::<f32>() * inv,
            a: border_labs.iter().map(|c| c.a).sum::<f32>() * inv,
            b: border_labs.iter().map(|c| c.b).sum::<f32>() * inv,
        }
    };

    let border_std = if border_labs.is_empty() {
        0.0f32
    } else {
        let var: f32 = border_labs
            .iter()
            .map(|&c| {
                let d = delta_e(c, bg_lab);
                d * d
            })
            .sum::<f32>()
            / border_labs.len() as f32;
        var.sqrt()
    };

    let mut fg_pixels = 0usize;
    let mut fg_chroma_pixels = 0usize;
    let mut fg_edge_pixels = 0usize;
    let mut soft_gradient_pixels = 0usize;

    for y in (0..h).step_by(step) {
        for x in (0..w).step_by(step) {
            total_sampled += 1;
            let p = img.get_pixel(x as u32, y as u32);
            if p[3] < 128 {
                transparent_sampled += 1;
                continue;
            }
            let lab = rgb_to_lab(p[0], p[1], p[2]);
            let chroma = (lab.a * lab.a + lab.b * lab.b).sqrt();
            if chroma > 14.0 {
                chroma_sampled += 1;
            }

            let bin = (((p[0] >> 4) as usize) << 8)
                | (((p[1] >> 4) as usize) << 4)
                | ((p[2] >> 4) as usize);
            color_bins[bin] += 1;

            let d_bg = delta_e(lab, bg_lab);
            if d_bg > 18.0 {
                fg_pixels += 1;
                if chroma > 18.0 {
                    fg_chroma_pixels += 1;
                }
                // Vérifie si ce pixel de premier plan touche un voisin de fond (mesure finesse des traits)
                let mut touches_bg = false;
                for (dx, dy) in [(-(step as isize), 0), (step as isize, 0), (0, -(step as isize)), (0, step as isize)] {
                    let nx = x as isize + dx;
                    let ny = y as isize + dy;
                    if nx >= 0 && ny >= 0 && nx < w as isize && ny < h as isize {
                        let np = img.get_pixel(nx as u32, ny as u32);
                        let nd = delta_e(rgb_to_lab(np[0], np[1], np[2]), bg_lab);
                        if np[3] < 128 || nd <= 18.0 {
                            touches_bg = true;
                            break;
                        }
                    }
                }
                if touches_bg {
                    fg_edge_pixels += 1;
                }
            }

            // Détection de dégradés continus / texture photo (petits écarts 3..14 ΔE entre voisins)
            if x + step < w {
                let rp = img.get_pixel((x + step) as u32, y as u32);
                if rp[3] >= 128 {
                    let d = delta_e(lab, rgb_to_lab(rp[0], rp[1], rp[2]));
                    if (2.5..=14.0).contains(&d) {
                        soft_gradient_pixels += 1;
                    }
                }
            }
        }
    }

    let opaque = (total_sampled - transparent_sampled).max(1);
    let transparent_ratio = transparent_sampled as f32 / total_sampled.max(1) as f32;
    let chroma_fg_ratio = if fg_pixels > 0 {
        fg_chroma_pixels as f32 / fg_pixels as f32
    } else {
        chroma_sampled as f32 / opaque as f32
    };
    let fg_ratio = fg_pixels as f32 / opaque as f32;
    let thin_stroke_ratio = if fg_pixels > 0 {
        fg_edge_pixels as f32 / fg_pixels as f32
    } else {
        0.0
    };
    let gradient_ratio = soft_gradient_pixels as f32 / opaque as f32;

    // Compte les VRAIES couleurs distinctes du sujet en fusionnant les nuances d'anti-aliasing (ΔE < 22)
    let min_bin_count = ((opaque as f32) * 0.0025).max(3.0) as u32;
    let mut active_labs: Vec<(u32, Lab)> = Vec::new();
    for (bin, &cnt) in color_bins.iter().enumerate() {
        if cnt < min_bin_count {
            continue;
        }
        let r = (((bin >> 8) & 0xF) as u8) * 17;
        let g = (((bin >> 4) & 0xF) as u8) * 17;
        let b = ((bin & 0xF) as u8) * 17;
        active_labs.push((cnt, rgb_to_lab(r, g, b)));
    }
    active_labs.sort_by(|a, b| b.0.cmp(&a.0));

    let mut distinct_clusters: Vec<Lab> = Vec::new();
    for &(_cnt, lab) in &active_labs {
        // Ignorer les nuances de fond et les gris d'anti-aliasing très proches d'une couleur déjà comptée
        if distinct_clusters.iter().all(|&c| delta_e(c, lab) >= 20.0) {
            distinct_clusters.push(lab);
        }
    }
    let significant_bins = distinct_clusters.len().max(1);
    let uniform_bg = border_std < 9.5 && transparent_ratio < 0.05;
    let is_noisy = gradient_ratio > 0.16 && border_std > 1.8;
    let is_low_res = w.min(h) < 360;

    // Classification hiérarchique calibrée sur les 6 archétypes (adaptation automatique au bruit/flou)
    let (kind, label_key, summary_key, suggest_ai_redraw, opts) = if transparent_ratio >= 0.05 {
        // 1. PNG / PSD déjà détouré sur fond transparent
        let use_vtracer = significant_bins > 14 || gradient_ratio > 0.28;
        let max_c = significant_bins.clamp(2, if use_vtracer { 24 } else { 12 });
        (
            DocumentKind::TransparentGraphic,
            "auto.kind_transparent",
            "auto.sum_transparent",
            false,
            VectorizeOptions {
                engine: if use_vtracer {
                    VectorEngine::VTracer
                } else {
                    VectorEngine::DeepCurve
                },
                isolation: IsolationMode::None,
                remove_background: false,
                max_colors: max_c,
                curve_tolerance: 0.30,
                corner_sensitivity: 0.72,
                min_speckle_area: 3,
                denoise_strength: 0.10,
                gapless: true,
                layer_mode: if use_vtracer {
                    LayerMode::Stacked
                } else {
                    LayerMode::Cutout
                },
                ..Default::default()
            },
        )
    } else if (uniform_bg && chroma_fg_ratio < 0.05 && thin_stroke_ratio > 0.40 && fg_ratio < 0.40)
        || (chroma_fg_ratio < 0.12 && significant_bins <= 6 && thin_stroke_ratio > 0.25 && fg_ratio >= 0.25)
    {
        // 2. Dessin au trait / esquisse / gravure ancienne (même sur papier jauni ou dense) : Sauvola + Potrace N&B
        (
            DocumentKind::LineArt,
            "auto.kind_lineart",
            "auto.sum_lineart",
            false,
            VectorizeOptions {
                engine: VectorEngine::Potrace,
                isolation: IsolationMode::TextSauvola,
                remove_background: true,
                max_colors: 2,
                curve_tolerance: 0.35,
                corner_sensitivity: 0.68,
                min_speckle_area: if is_noisy { 8 } else { 4 },
                denoise_strength: if is_noisy { 0.40 } else { 0.15 },
                gapless: true,
                layer_mode: LayerMode::Cutout,
                ..Default::default()
            },
        )
    } else if uniform_bg && significant_bins <= 8 && thin_stroke_ratio > 0.15 && fg_ratio < 0.38 {
        // 3. Typographie / calligraphie / logo texte sur fond uni : Sauvola (détourage net sans halo) + VTracer Spline (courbes calligraphiques fluides)
        let is_mono = chroma_fg_ratio < 0.03;
        (
            DocumentKind::Typography,
            "auto.kind_typography",
            "auto.sum_typography",
            is_low_res,
            VectorizeOptions {
                engine: VectorEngine::VTracer,
                isolation: IsolationMode::TextSauvola,
                remove_background: true,
                max_colors: if is_mono { 2 } else { significant_bins.clamp(2, 4) },
                curve_tolerance: 0.32,
                corner_sensitivity: 0.60,
                min_speckle_area: if is_low_res { 6 } else { 10 },
                denoise_strength: if is_noisy { 0.35 } else { 0.10 },
                gapless: true,
                layer_mode: LayerMode::Cutout,
                ..Default::default()
            },
        )
    } else if significant_bins <= 14 && (uniform_bg || gradient_ratio < 0.25) {
        // 4. Logo / icône / blason en aplats de couleurs (même bruité ou scanné)
        (
            DocumentKind::FlatLogo,
            "auto.kind_logo",
            "auto.sum_logo",
            false,
            VectorizeOptions {
                engine: VectorEngine::DeepCurve,
                isolation: if uniform_bg {
                    IsolationMode::LogoCielab
                } else {
                    IsolationMode::None
                },
                remove_background: uniform_bg,
                max_colors: significant_bins.clamp(2, 10),
                curve_tolerance: if is_noisy { 0.42 } else { 0.32 },
                corner_sensitivity: 0.76,
                min_speckle_area: if is_noisy { 16 } else { 4 },
                denoise_strength: if is_noisy { 0.75 } else { 0.18 },
                gapless: true,
                layer_mode: LayerMode::Cutout,
                ..Default::default()
            },
        )
    } else if uniform_bg || (gradient_ratio < 0.30 && significant_bins <= 60) {
        // 5. Illustration couleur complexe / affiche sur fond uni ou aplats multiples
        (
            DocumentKind::Illustration,
            "auto.kind_illustration",
            "auto.sum_illustration",
            false,
            VectorizeOptions {
                engine: VectorEngine::VTracer,
                isolation: if uniform_bg {
                    IsolationMode::AutoBg
                } else {
                    IsolationMode::None
                },
                remove_background: uniform_bg,
                max_colors: 20,
                curve_tolerance: 0.45,
                corner_sensitivity: 0.65,
                min_speckle_area: 6,
                denoise_strength: 0.25,
                gapless: true,
                layer_mode: LayerMode::Stacked,
                ..Default::default()
            },
        )
    } else {
        // 6. Photographie / vêtement / produit texturé (suggère aussi le Redessin IA HD si logo sur support)
        (
            DocumentKind::PhotoSubject,
            "auto.kind_photo",
            "auto.sum_photo",
            true,
            VectorizeOptions {
                engine: VectorEngine::VTracer,
                isolation: IsolationMode::None,
                remove_background: false,
                max_colors: 24,
                curve_tolerance: 0.55,
                corner_sensitivity: 0.60,
                min_speckle_area: 8,
                denoise_strength: 0.35,
                gapless: true,
                layer_mode: LayerMode::Stacked,
                ..Default::default()
            },
        )
    };

    AutoAnalysis {
        kind,
        label_key: label_key.to_string(),
        summary_key: summary_key.to_string(),
        detected_colors: significant_bins.clamp(2, 32),
        suggest_ai_redraw,
        recommended_options: opts,
    }
}
