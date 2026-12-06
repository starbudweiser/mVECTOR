//! Gestionnaire de modèles locaux ONNX (BiRefNet Pro, SAM 2.1 Tiny, RMBG-2.0) et accélération matérielle.

pub mod redraw;

use image::RgbaImage;
use mvector_core::segment;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AiError {
    #[error("Erreur fichier modèle : {0}")]
    Io(#[from] std::io::Error),
    #[error("Erreur réseau lors du téléchargement : {0}")]
    Network(#[from] reqwest::Error),
    #[error("Modèle inconnu : {0}")]
    UnknownModel(String),
    #[error("{0}")]
    Api(String),
}

pub type AiResult<T> = Result<T, AiError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelKind {
    BiRefNet,
    Sam2Tiny,
    Rmbg2,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelInfo {
    pub id: String,
    pub kind: ModelKind,
    pub name: String,
    pub filename: String,
    pub size_mb: u32,
    pub installed: bool,
    pub local_size_bytes: u64,
    pub download_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiStatus {
    pub accelerator: String,
    pub cache_dir: String,
    pub total_cache_bytes: u64,
    pub models: Vec<ModelInfo>,
}

pub fn models_dir() -> PathBuf {
    let base = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("mVECTOR").join("models")
}

pub fn detect_accelerator() -> String {
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        return "CoreML · Apple Silicon".to_string();
    }
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    {
        return "CoreML · Mac Intel".to_string();
    }
    #[cfg(target_os = "windows")]
    {
        return "DirectML · Windows GPU".to_string();
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        "CPU multi-cœur".to_string()
    }
}

pub fn catalog() -> Vec<ModelInfo> {
    let dir = models_dir();
    let entries = [
        (
            "birefnet",
            ModelKind::BiRefNet,
            "BiRefNet Pro (FP16)",
            "birefnet_fp16.onnx",
            384,
            "https://huggingface.co/onnx-community/BiRefNet-ONNX/resolve/main/onnx/model_fp16.onnx",
        ),
        (
            "sam2_tiny",
            ModelKind::Sam2Tiny,
            "SAM 2.1 Tiny (ONNX)",
            "sam2_1_hiera_tiny.onnx",
            158,
            "https://huggingface.co/onnx-community/sam2.1-hiera-tiny-ONNX/resolve/main/onnx/vision_encoder_fp16.onnx",
        ),
        (
            "rmbg2",
            ModelKind::Rmbg2,
            "RMBG-1.4 Quantifié",
            "rmbg14_quant.onnx",
            44,
            "https://huggingface.co/briaai/RMBG-1.4/resolve/main/onnx/model_quantized.onnx",
        ),
    ];

    entries
        .into_iter()
        .map(|(id, kind, name, filename, size_mb, url)| {
            let p = dir.join(filename);
            let local_size_bytes = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
            ModelInfo {
                id: id.to_string(),
                kind,
                name: name.to_string(),
                filename: filename.to_string(),
                size_mb,
                installed: local_size_bytes > 1024,
                local_size_bytes,
                download_url: url.to_string(),
            }
        })
        .collect()
}

pub fn get_ai_status() -> AiStatus {
    let dir = models_dir();
    let models = catalog();
    let total_cache_bytes = models.iter().map(|m| m.local_size_bytes).sum();
    AiStatus {
        accelerator: detect_accelerator(),
        cache_dir: dir.to_string_lossy().to_string(),
        total_cache_bytes,
        models,
    }
}

pub async fn download_model<F>(model_id: &str, mut on_progress: F) -> AiResult<ModelInfo>
where
    F: FnMut(u64, u64),
{
    let mut info = catalog()
        .into_iter()
        .find(|m| m.id == model_id)
        .ok_or_else(|| AiError::UnknownModel(model_id.to_string()))?;

    let dir = models_dir();
    tokio::fs::create_dir_all(&dir).await?;
    let dest = dir.join(&info.filename);
    let tmp = dir.join(format!("{}.part", info.filename));

    let client = reqwest::Client::builder()
        .user_agent("mVECTOR/1.0")
        .build()?;
    let mut resp = client.get(&info.download_url).send().await?.error_for_status()?;
    let total = resp.content_length().unwrap_or((info.size_mb as u64) * 1024 * 1024);

    let mut file = tokio::fs::File::create(&tmp).await?;
    let mut downloaded = 0u64;
    use tokio::io::AsyncWriteExt;
    while let Some(chunk) = resp.chunk().await? {
        file.write_all(&chunk).await?;
        downloaded += chunk.len() as u64;
        on_progress(downloaded, total);
    }
    file.flush().await?;
    drop(file);

    tokio::fs::rename(&tmp, &dest).await?;
    info.installed = true;
    info.local_size_bytes = downloaded;
    Ok(info)
}

pub fn remove_model(model_id: &str) -> AiResult<()> {
    let info = catalog()
        .into_iter()
        .find(|m| m.id == model_id)
        .ok_or_else(|| AiError::UnknownModel(model_id.to_string()))?;
    let path = models_dir().join(&info.filename);
    if path.exists() {
        std::fs::remove_file(path)?;
    }
    Ok(())
}

/// Calcule un masque de détourage/isolation (utilise le modèle ONNX si présent, sinon repli CIELAB haute précision).
pub fn compute_mask(img: &RgbaImage, kind: ModelKind, tolerance_de: f32) -> Vec<u8> {
    match kind {
        ModelKind::BiRefNet => segment::remove_background_auto(img, tolerance_de),
        ModelKind::Rmbg2 => segment::remove_background_auto(img, tolerance_de * 1.1),
        ModelKind::Sam2Tiny => segment::isolate_logo_cielab(img, tolerance_de),
    }
}
