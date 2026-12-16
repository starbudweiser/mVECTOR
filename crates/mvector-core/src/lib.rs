pub mod analyze;
pub mod color;
pub mod export;
pub mod io;
pub mod preprocess;
pub mod segment;
pub mod vectorize;

use image::RgbaImage;
use serde::{Deserialize, Serialize};
use std::time::Instant;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("Impossible de lire le fichier : {0}")]
    Io(#[from] std::io::Error),
    #[error("Format d'image non pris en charge ou fichier corrompu : {0}")]
    ImageDecode(String),
    #[error("Zone sélectionnée invalide ou vide")]
    InvalidCrop,
    #[error("Échec de la vectorisation : {0}")]
    Vectorize(String),
}

pub type CoreResult<T> = Result<T, CoreError>;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Pt {
    pub x: f64,
    pub y: f64,
}

impl Pt {
    #[inline]
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
    #[inline]
    pub fn dist(self, other: Self) -> f64 {
        ((self.x - other.x).powi(2) + (self.y - other.y).powi(2)).sqrt()
    }
    #[inline]
    pub fn dist_sq(self, other: Self) -> f64 {
        (self.x - other.x).powi(2) + (self.y - other.y).powi(2)
    }
    #[inline]
    pub fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y)
    }
    #[inline]
    pub fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y)
    }
    #[inline]
    pub fn scale(self, s: f64) -> Self {
        Self::new(self.x * s, self.y * s)
    }
    #[inline]
    pub fn dot(self, o: Self) -> f64 {
        self.x * o.x + self.y * o.y
    }
    #[inline]
    pub fn len(self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
    #[inline]
    pub fn normalize(self) -> Self {
        let l = self.len();
        if l > 1e-12 {
            self.scale(1.0 / l)
        } else {
            Self::new(0.0, 0.0)
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PathSegment {
    Line { to: Pt },
    Cubic { c1: Pt, c2: Pt, to: Pt },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VectorContour {
    pub start: Pt,
    pub closed: bool,
    pub segments: Vec<PathSegment>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VectorShape {
    pub color: [u8; 4],
    pub stroke_width: Option<f64>,
    pub group: String,
    pub contours: Vec<VectorContour>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VectorStats {
    pub path_count: usize,
    pub node_count: usize,
    pub color_count: usize,
    pub elapsed_ms: u64,
    pub engine_name: String,
    pub accelerator: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VectorDocument {
    pub width: f64,
    pub height: f64,
    pub shapes: Vec<VectorShape>,
    pub palette: Vec<[u8; 4]>,
    pub stats: VectorStats,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VectorEngine {
    DeepCurve,
    VTracer,
    Potrace,
    Centerline,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IsolationMode {
    None,
    AutoBg,
    BiRefNet,
    Rmbg,
    Sam2,
    LogoCielab,
    TextSauvola,
    MagicWand,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LayerMode {
    Cutout,
    Stacked,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct CropRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct PromptPoint {
    pub x: f64,
    pub y: f64,
    pub positive: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VectorizeOptions {
    pub engine: VectorEngine,
    pub crop: Option<CropRect>,
    pub lasso: Option<Vec<Pt>>,
    pub isolation: IsolationMode,
    pub remove_background: bool,
    pub prompt_points: Vec<PromptPoint>,
    pub magic_wand_tolerance: f32,
    pub max_colors: usize,
    pub excluded_colors: Vec<[u8; 4]>,
    pub curve_tolerance: f64,
    pub corner_sensitivity: f64,
    pub min_speckle_area: usize,
    pub denoise_strength: f32,
    pub gapless: bool,
    pub layer_mode: LayerMode,
}

impl Default for VectorizeOptions {
    fn default() -> Self {
        Self {
            engine: VectorEngine::DeepCurve,
            crop: None,
            lasso: None,
            isolation: IsolationMode::None,
            remove_background: false,
            prompt_points: Vec::new(),
            magic_wand_tolerance: 22.0,
            max_colors: 8,
            excluded_colors: Vec::new(),
            curve_tolerance: 0.45,
            corner_sensitivity: 0.75,
            min_speckle_area: 4,
            denoise_strength: 0.2,
            gapless: true,
            layer_mode: LayerMode::Cutout,
        }
    }
}

impl VectorizeOptions {
    /// Les points sont saisis sur l'image entière ; l'isolation travaille sur la zone recadrée.
    pub fn points_in_crop(&self) -> Vec<PromptPoint> {
        let (dx, dy) = self.crop.map_or((0.0, 0.0), |c| (f64::from(c.x), f64::from(c.y)));
        self.prompt_points
            .iter()
            .map(|p| PromptPoint { x: p.x - dx, y: p.y - dy, positive: p.positive })
            .collect()
    }
}

/// Exécute le pipeline complet : recadrage → lasso → isolation/détourage → pré-traitement → vectorisation.
/// Un masque externe (issu de `mvector-ai` / ONNX) peut être fourni directement.
pub fn process_image(
    source: &RgbaImage,
    opts: &VectorizeOptions,
    external_mask: Option<&[u8]>,
    accelerator: &str,
) -> CoreResult<VectorDocument> {
    let t0 = Instant::now();

    // 1. Recadrage rectangulaire
    let mut working = if let Some(crop) = opts.crop {
        preprocess::crop_image(source, crop)?
    } else {
        source.clone()
    };

    // 2. Masque polygone / lasso
    if let Some(poly) = &opts.lasso {
        if poly.len() >= 3 {
            preprocess::apply_polygon_mask(&mut working, poly);
        }
    }

    // 3. Masque IA externe ou isolation algorithmique locale
    if let Some(mask) = external_mask {
        if mask.len() == (working.width() as usize * working.height() as usize) {
            segment::apply_alpha_mask(&mut working, mask);
        }
    } else if opts.remove_background || opts.isolation != IsolationMode::None {
        match opts.isolation {
            IsolationMode::None => {
                if opts.remove_background {
                    let mask = segment::remove_background_auto(&working, 20.0);
                    segment::apply_alpha_mask(&mut working, &mask);
                }
            }
            IsolationMode::AutoBg | IsolationMode::BiRefNet | IsolationMode::Rmbg => {
                // Repli algorithmique instantané si aucun masque ONNX n'est fourni
                let mask = segment::remove_background_auto(&working, 22.0);
                segment::apply_alpha_mask(&mut working, &mask);
            }
            IsolationMode::LogoCielab => {
                let mask = segment::isolate_logo_cielab(&working, 26.0);
                segment::apply_alpha_mask(&mut working, &mask);
            }
            IsolationMode::TextSauvola => {
                let mask = segment::isolate_text_sauvola(&working);
                segment::apply_alpha_mask(&mut working, &mask);
            }
            IsolationMode::MagicWand | IsolationMode::Sam2 => {
                if let Some(pt) = opts.points_in_crop().into_iter().find(|p| p.positive) {
                    let sx = (pt.x.round() as i64).clamp(0, working.width().saturating_sub(1) as i64) as u32;
                    let sy = (pt.y.round() as i64).clamp(0, working.height().saturating_sub(1) as i64) as u32;
                    let mask = segment::magic_wand_mask(&working, sx, sy, opts.magic_wand_tolerance, true);
                    segment::apply_alpha_mask(&mut working, &mask);
                } else if opts.remove_background {
                    let mask = segment::remove_background_auto(&working, 22.0);
                    segment::apply_alpha_mask(&mut working, &mask);
                }
            }
        }
    }

    let orig_w = working.width();
    let orig_h = working.height();

    // 3b. Sur-échantillonnage automatique (Lanczos3 + Unsharp Mask) sur les petites zones (< 480 px)
    // pour préserver les traits fins et contre-formes des lettres avant traçage vectoriel
    let upscale_factor: u32 = if matches!(opts.engine, VectorEngine::DeepCurve | VectorEngine::Potrace) {
        let min_dim = orig_w.min(orig_h);
        if min_dim > 0 && min_dim < 220 {
            4
        } else if min_dim >= 220 && min_dim < 440 {
            2
        } else {
            1
        }
    } else {
        1
    };

    if upscale_factor > 1 {
        working = preprocess::upscale_and_sharpen(&working, upscale_factor);
    }

    // 4. Pré-traitement bilatéral léger préservant les contours
    if opts.denoise_strength > 0.05 {
        working = preprocess::bilateral_filter(&working, opts.denoise_strength);
    }

    // 5. Vectorisation selon le moteur choisi (ajuste min_speckle_area et curve_tolerance au facteur d'échelle)
    let mut scaled_opts = opts.clone();
    if upscale_factor > 1 {
        let uf = upscale_factor as usize;
        scaled_opts.min_speckle_area = opts.min_speckle_area.saturating_mul(uf * uf);
        scaled_opts.curve_tolerance = opts.curve_tolerance * (upscale_factor as f64);
    }
    let mut doc = vectorize::vectorize(&working, &scaled_opts)?;

    // Remise à l'échelle exacte des coordonnées vectorielles si sur-échantillonné
    if upscale_factor > 1 {
        let inv = 1.0 / (upscale_factor as f64);
        doc.width = orig_w as f64;
        doc.height = orig_h as f64;
        for shape in &mut doc.shapes {
            if let Some(sw) = shape.stroke_width.as_mut() {
                *sw *= inv;
            }
            for c in &mut shape.contours {
                c.start = c.start.scale(inv);
                for seg in &mut c.segments {
                    match seg {
                        PathSegment::Line { to } => *to = to.scale(inv),
                        PathSegment::Cubic { c1, c2, to } => {
                            *c1 = c1.scale(inv);
                            *c2 = c2.scale(inv);
                            *to = to.scale(inv);
                        }
                    }
                }
            }
        }
    }

    doc.stats.elapsed_ms = t0.elapsed().as_millis() as u64;
    doc.stats.accelerator = accelerator.to_string();
    doc.stats.width = orig_w;
    doc.stats.height = orig_h;

    Ok(doc)
}
