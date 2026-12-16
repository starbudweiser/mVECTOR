//! Gestionnaire de modèles locaux ONNX (BiRefNet Pro, SAM 2.1 Tiny, RMBG-2.0) et accélération matérielle.

mod infer;
mod locate;
pub use locate::set_models_folder;
pub mod redraw;

use image::RgbaImage;
use mvector_core::PromptPoint;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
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
    #[error("Erreur du modèle IA : {0}")]
    Inference(String),
    #[error("Fichier modèle corrompu : {0}")]
    Checksum(String),
}

pub type AiResult<T> = Result<T, AiError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelKind {
    BiRefNet,
    Sam2Tiny,
    Rmbg2,
}

pub(crate) struct ModelFile {
    pub name: &'static str,
    url: &'static str,
    size: u64,
    sha256: &'static str,
}

macro_rules! sam {
    ($name:literal, $size:literal, $sha:literal) => {
        ModelFile {
            name: $name,
            url: concat!("https://huggingface.co/onnx-community/sam2.1-hiera-tiny-ONNX/resolve/main/onnx/", $name),
            size: $size,
            sha256: $sha,
        }
    };
}

impl ModelKind {
    pub(crate) fn files(self) -> &'static [ModelFile] {
        match self {
            ModelKind::BiRefNet => &[ModelFile {
                name: "birefnet_fp16.onnx",
                url: "https://huggingface.co/onnx-community/BiRefNet-ONNX/resolve/main/onnx/model_fp16.onnx",
                size: 489_666_272,
                sha256: "3654c741eb80bd926ada8fed1713b506ccf8d30eb1f6487e87eb9f234f33df09",
            }],
            ModelKind::Rmbg2 => &[ModelFile {
                name: "rmbg14_quant.onnx",
                url: "https://huggingface.co/briaai/RMBG-1.4/resolve/main/onnx/model_quantized.onnx",
                size: 44_403_226,
                sha256: "a6648479275dfd0ede0f3a8abc20aa5c437b394681b05e5af6d268250aaf40f3",
            }],
            // Encodeur puis décodeur ; les .onnx référencent leurs .onnx_data par ce nom.
            ModelKind::Sam2Tiny => &[
                sam!("vision_encoder_fp16.onnx", 314_925, "7773e79d589dada8e1e630cc7eb18b17b2c5b4faeb1eaab5ebf9df618ecbd50a"),
                sam!("vision_encoder_fp16.onnx_data", 67_005_504, "a4dd3759e9b6a476d991fb3493787992e78777e51462695e1bede71ae258103e"),
                sam!("prompt_encoder_mask_decoder_fp16.onnx", 229_799, "00ac7200451f246e8307aa1a1648113f47dc45625738406403a0e6b86c69fc55"),
                sam!("prompt_encoder_mask_decoder_fp16.onnx_data", 10_454_016, "027b457a53f5bd76bb401c59555448451d04b4eab6d2f6a6758406b40133ee2c"),
            ],
        }
    }

    /// Sous-dossier utilisé dans un dossier de modèles partagé.
    fn folder(self) -> &'static str {
        match self {
            ModelKind::BiRefNet => "BiRefNet",
            ModelKind::Sam2Tiny => "SAM2.1-Tiny",
            ModelKind::Rmbg2 => "RMBG-1.4",
        }
    }

    pub fn is_installed(self) -> bool {
        locate::resolve(self).is_some()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelInfo {
    pub id: String,
    pub kind: ModelKind,
    pub name: String,
    pub size_mb: u32,
    pub installed: bool,
    pub local_size_bytes: u64,
    /// Dossier où le modèle a été trouvé.
    pub location: Option<String>,
    /// Vrai si les fichiers sont dans le dossier de l'appli : eux seuls peuvent être supprimés.
    pub removable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiStatus {
    pub accelerator: String,
    pub cache_dir: String,
    pub total_cache_bytes: u64,
    pub models: Vec<ModelInfo>,
    /// Dossier de modèles partagé (choisi ou détecté), destination des téléchargements.
    pub shared_dir: Option<String>,
    pub shared_dir_chosen: bool,
}

pub fn models_dir() -> PathBuf {
    let base = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("mVECTOR").join("models")
}

/// Matériel réellement utilisé par l'inférence (ONNX Runtime sur processeur).
pub fn detect_accelerator() -> String {
    "CPU multi-cœur".to_string()
}

fn model_info(id: &str, kind: ModelKind, name: &str) -> ModelInfo {
    let size: u64 = kind.files().iter().map(|f| f.size).sum();
    let found = locate::resolve(kind);
    let folder = found.as_ref().and_then(|p| p[0].parent());
    ModelInfo {
        id: id.to_string(),
        kind,
        name: name.to_string(),
        size_mb: (size / 1_048_576) as u32,
        installed: found.is_some(),
        local_size_bytes: if found.is_some() { size } else { 0 },
        location: folder.map(|p| p.to_string_lossy().to_string()),
        removable: folder == Some(models_dir().as_path()),
    }
}

pub fn catalog() -> Vec<ModelInfo> {
    vec![
        model_info("birefnet", ModelKind::BiRefNet, "BiRefNet Pro (FP16)"),
        model_info("sam2_tiny", ModelKind::Sam2Tiny, "SAM 2.1 Tiny (ONNX)"),
        model_info("rmbg2", ModelKind::Rmbg2, "RMBG-1.4 Quantifié"),
    ]
}

pub fn get_ai_status() -> AiStatus {
    locate::scan();
    let (shared, chosen) = locate::shared();
    let dir = models_dir();
    let models = catalog();
    let total_cache_bytes = models.iter().map(|m| m.local_size_bytes).sum();
    AiStatus {
        accelerator: detect_accelerator(),
        cache_dir: dir.to_string_lossy().to_string(),
        total_cache_bytes,
        models,
        shared_dir: shared.map(|p| p.to_string_lossy().to_string()),
        shared_dir_chosen: chosen,
    }
}

pub async fn download_model<F>(model_id: &str, mut on_progress: F) -> AiResult<ModelInfo>
where
    F: FnMut(u64, u64),
{
    use tokio::io::AsyncWriteExt;
    let info = find(model_id)?;
    if info.installed {
        return Ok(info);
    }
    let dir = locate::download_dir(info.kind);
    tokio::fs::create_dir_all(&dir).await?;
    let client = reqwest::Client::builder()
        .user_agent("mVECTOR/1.0")
        .build()?;
    let total: u64 = info.kind.files().iter().map(|f| f.size).sum();
    let mut downloaded = 0u64;

    for f in info.kind.files() {
        let tmp = dir.join(format!("{}.part", f.name));
        let mut resp = client.get(f.url).send().await?.error_for_status()?;
        let mut file = tokio::fs::File::create(&tmp).await?;
        let mut hash = Sha256::new();
        while let Some(chunk) = resp.chunk().await? {
            file.write_all(&chunk).await?;
            hash.update(&chunk);
            downloaded += chunk.len() as u64;
            on_progress(downloaded, total);
        }
        file.flush().await?;
        drop(file);
        let got: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
        if got != f.sha256 {
            tokio::fs::remove_file(&tmp).await?;
            return Err(AiError::Checksum(f.name.to_string()));
        }
        tokio::fs::rename(&tmp, dir.join(f.name)).await?;
    }
    locate::scan();
    find(model_id)
}

fn find(model_id: &str) -> AiResult<ModelInfo> {
    catalog()
        .into_iter()
        .find(|m| m.id == model_id)
        .ok_or_else(|| AiError::UnknownModel(model_id.to_string()))
}

/// Supprime un modèle du dossier de l'appli. Les fichiers partagés avec d'autres
/// outils ne sont jamais touchés.
pub fn remove_model(model_id: &str) -> AiResult<()> {
    let info = find(model_id)?;
    infer::unload();
    let mut names: Vec<&str> = info.kind.files().iter().map(|f| f.name).collect();
    if info.kind == ModelKind::Sam2Tiny {
        names.push("sam2_1_hiera_tiny.onnx"); // fichier incomplet des versions précédentes
    }
    for name in names {
        let path = models_dir().join(name);
        if path.exists() {
            std::fs::remove_file(path)?;
        }
    }
    locate::scan();
    Ok(())
}

/// Masque de détourage calculé par le modèle. `None` si le modèle n'est pas installé
/// (ou si SAM n'a reçu aucun point) : le pipeline applique alors son repli CIELAB.
pub fn compute_mask(img: &RgbaImage, kind: ModelKind, points: &[PromptPoint]) -> AiResult<Option<Vec<u8>>> {
    if !kind.is_installed() || (kind == ModelKind::Sam2Tiny && !points.iter().any(|p| p.positive)) {
        return Ok(None);
    }
    infer::run(img, kind, points).map(Some)
}
