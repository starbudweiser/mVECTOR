//! Inférence ONNX locale (BiRefNet, RMBG-1.4, SAM 2.1 Tiny).

use crate::{locate, AiError, AiResult, ModelKind};
use image::{imageops::FilterType, RgbaImage};
use mvector_core::PromptPoint;
use ort::{environment::Environment, session::Session, value::Tensor};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::{Mutex, OnceLock};

const SIDE: usize = 1024;
const IMAGENET_MEAN: [f32; 3] = [0.485, 0.456, 0.406];
const IMAGENET_STD: [f32; 3] = [0.229, 0.224, 0.225];

struct Runtime {
    env: Environment,
    /// Un seul modèle de détourage en mémoire à la fois (BiRefNet pèse 490 Mo).
    sessions: Option<(ModelKind, Vec<Session>)>,
    /// Dernier masque : évite de relancer le modèle quand seul un réglage de tracé change.
    last: Option<(u64, Vec<u8>)>,
}

fn runtime() -> AiResult<&'static Mutex<Runtime>> {
    static RUNTIME: OnceLock<Mutex<Runtime>> = OnceLock::new();
    if let Some(r) = RUNTIME.get() {
        return Ok(r);
    }
    let env = ort::init().build().map_err(err)?;
    Ok(RUNTIME.get_or_init(|| Mutex::new(Runtime { env, sessions: None, last: None })))
}

fn err(e: impl std::fmt::Display) -> AiError {
    AiError::Inference(e.to_string())
}

pub(crate) fn unload() {
    if let Ok(r) = runtime() {
        let mut r = r.lock().unwrap_or_else(|e| e.into_inner());
        r.sessions = None;
        r.last = None;
    }
}

/// Masque binaire (0/255) aux dimensions de `img`.
pub(crate) fn run(img: &RgbaImage, kind: ModelKind, points: &[PromptPoint]) -> AiResult<Vec<u8>> {
    let mut hasher = DefaultHasher::new();
    (kind as u8, img.dimensions(), img.as_raw()).hash(&mut hasher);
    for p in points {
        (p.x.to_bits(), p.y.to_bits(), p.positive).hash(&mut hasher);
    }
    let key = hasher.finish();

    let mut guard = runtime()?.lock().unwrap_or_else(|e| e.into_inner());
    let rt = &mut *guard;
    if let Some((k, mask)) = &rt.last
        && *k == key
    {
        return Ok(mask.clone());
    }

    if rt.sessions.as_ref().map(|s| s.0) != Some(kind) {
        rt.sessions = None;
        let mut sessions = Vec::new();
        let paths = locate::resolve(kind).ok_or_else(|| err("modèle introuvable"))?;
        let graphs = paths.iter().zip(kind.files()).filter(|(_, f)| f.name.ends_with(".onnx"));
        for (path, _) in graphs {
            let session = Session::builder(&rt.env)
                .map_err(err)?
                .commit_from_file(path)
                .map_err(err)?;
            sessions.push(session);
        }
        rt.sessions = Some((kind, sessions));
    }
    let sessions = &mut rt.sessions.as_mut().expect("sessions chargées").1;

    let mask = match kind {
        ModelKind::BiRefNet => {
            let input = tensor(img, IMAGENET_MEAN, IMAGENET_STD)?;
            let out = sessions[0].run(ort::inputs![input]).map_err(err)?;
            let (_, logits) = out[0].try_extract_tensor::<f32>().map_err(err)?;
            let probs: Vec<f32> = logits.iter().map(|v| 1.0 / (1.0 + (-v).exp())).collect();
            to_mask(&probs, SIDE, img, 0.5)?
        }
        ModelKind::Rmbg2 => {
            let input = tensor(img, [0.5; 3], [1.0; 3])?;
            let out = sessions[0].run(ort::inputs![input]).map_err(err)?;
            let (_, probs) = out[0].try_extract_tensor::<f32>().map_err(err)?;
            to_mask(probs, SIDE, img, 0.5)?
        }
        ModelKind::Sam2Tiny => sam2(img, points, sessions)?,
    };
    rt.last = Some((key, mask.clone()));
    Ok(mask)
}

fn sam2(img: &RgbaImage, points: &[PromptPoint], sessions: &mut [Session]) -> AiResult<Vec<u8>> {
    let [encoder, decoder] = sessions else {
        return Err(err("SAM 2.1 : fichiers incomplets"));
    };
    let input = tensor(img, IMAGENET_MEAN, IMAGENET_STD)?;
    let enc = encoder.run(ort::inputs![input]).map_err(err)?;

    let sx = SIDE as f32 / img.width() as f32;
    let sy = SIDE as f32 / img.height() as f32;
    let coords: Vec<f32> = points
        .iter()
        .flat_map(|p| [p.x as f32 * sx, p.y as f32 * sy])
        .collect();
    let labels: Vec<i64> = points.iter().map(|p| i64::from(p.positive)).collect();
    let n = points.len();
    let coords = Tensor::from_array(([1usize, 1, n, 2], coords)).map_err(err)?;
    let labels = Tensor::from_array(([1usize, 1, n], labels)).map_err(err)?;
    let allocator = ort::memory::Allocator::default();
    let boxes = Tensor::<f32>::new(&allocator, [1usize, 0, 4]).map_err(err)?;

    let out = decoder
        .run(ort::inputs![
            "input_points" => coords,
            "input_labels" => labels,
            "input_boxes" => boxes,
            "image_embeddings.0" => &enc["image_embeddings.0"],
            "image_embeddings.1" => &enc["image_embeddings.1"],
            "image_embeddings.2" => &enc["image_embeddings.2"],
        ])
        .map_err(err)?;
    let (_, scores) = out["iou_scores"].try_extract_tensor::<f32>().map_err(err)?;
    let (shape, masks) = out["pred_masks"].try_extract_tensor::<f32>().map_err(err)?;
    let side = shape[shape.len() - 1] as usize;
    let best = scores
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(b.1))
        .map(|(i, _)| i)
        .ok_or_else(|| err("SAM 2.1 : aucun masque"))?;
    let logits = &masks[best * side * side..(best + 1) * side * side];
    to_mask(logits, side, img, 0.0)
}

/// Image étirée en 1024×1024, composée sur blanc, au format NCHW normalisé.
fn tensor(img: &RgbaImage, mean: [f32; 3], std: [f32; 3]) -> AiResult<Tensor<f32>> {
    let resized = image::imageops::resize(img, SIDE as u32, SIDE as u32, FilterType::Triangle);
    let mut data = vec![0f32; 3 * SIDE * SIDE];
    for (i, px) in resized.pixels().enumerate() {
        let a = f32::from(px[3]) / 255.0;
        for c in 0..3 {
            let v = f32::from(px[c]) / 255.0 * a + (1.0 - a);
            data[c * SIDE * SIDE + i] = (v - mean[c]) / std[c];
        }
    }
    Tensor::from_array(([1usize, 3, SIDE, SIDE], data)).map_err(err)
}

/// Redimensionne la carte du modèle à la taille de l'image puis la binarise (bords nets pour le tracé).
fn to_mask(map: &[f32], side: usize, img: &RgbaImage, threshold: f32) -> AiResult<Vec<u8>> {
    let buf = image::ImageBuffer::<image::Luma<f32>, _>::from_raw(side as u32, side as u32, map)
        .ok_or_else(|| err("taille de masque inattendue"))?;
    let full = image::imageops::resize(&buf, img.width(), img.height(), FilterType::Triangle);
    Ok(full.pixels().map(|p| if p[0] > threshold { 255 } else { 0 }).collect())
}
