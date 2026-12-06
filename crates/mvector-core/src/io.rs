//! Décodage multi-formats bitmap (PNG, JPEG, WebP, TIFF, BMP, GIF, ICO, TGA, QOI, PSD, HEIC, PDF).

use crate::{CoreError, CoreResult};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use image::{imageops::FilterType, DynamicImage, ImageFormat, RgbaImage};
use serde::{Deserialize, Serialize};
use std::io::Cursor;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageMetadata {
    pub filename: String,
    pub format: String,
    pub width: u32,
    pub height: u32,
    pub file_size_bytes: u64,
    pub has_alpha: bool,
}

pub struct LoadedImage {
    pub image: RgbaImage,
    pub meta: ImageMetadata,
}

pub fn load_image_from_path(path: &Path) -> CoreResult<LoadedImage> {
    let bytes = std::fs::read(path)?;
    let filename = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("image")
        .to_string();
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase());

    load_image_from_bytes(&bytes, &filename, ext.as_deref(), Some(path))
}

pub fn load_image_from_bytes(
    bytes: &[u8],
    filename: &str,
    hint_ext: Option<&str>,
    source_path: Option<&Path>,
) -> CoreResult<LoadedImage> {
    let ext = hint_ext.unwrap_or("").to_ascii_lowercase();

    // 1. Format Photoshop (.psd)
    if ext == "psd" || (bytes.len() >= 4 && &bytes[0..4] == b"8BPS") {
        let psd_doc = psd::Psd::from_bytes(bytes)
            .map_err(|e| CoreError::ImageDecode(format!("PSD : {e:?}")))?;
        let rgba_raw = psd_doc.rgba();
        let img = RgbaImage::from_raw(psd_doc.width(), psd_doc.height(), rgba_raw)
            .ok_or_else(|| CoreError::ImageDecode("Dimensions PSD invalides".into()))?;
        return Ok(build_loaded(img, filename, "PSD", bytes.len() as u64));
    }

    // 2. Décodage standard via `image` (PNG, JPEG, WebP, TIFF, BMP, GIF, ICO, TGA, QOI, PNM, EXR)
    if let Ok(dyn_img) = image::load_from_memory(bytes) {
        let fmt = image::guess_format(bytes)
            .ok()
            .map(format_label)
            .unwrap_or_else(|| ext.to_ascii_uppercase());
        return Ok(build_loaded(
            dyn_img.to_rgba8(),
            filename,
            &fmt,
            bytes.len() as u64,
        ));
    }

    // 3. Fallback natif macOS via `sips` pour HEIC / HEIF / AVIF / PDF
    #[cfg(target_os = "macos")]
    if matches!(ext.as_str(), "heic" | "heif" | "avif" | "pdf" | "jp2") {
        if let Some(path) = source_path {
            if let Ok(img) = decode_via_macos_sips(path) {
                return Ok(build_loaded(
                    img,
                    filename,
                    &ext.to_ascii_uppercase(),
                    bytes.len() as u64,
                ));
            }
        }
    }

    let _ = source_path;
    Err(CoreError::ImageDecode(format!(
        "Impossible de décoder {filename} (.{ext})"
    )))
}

#[cfg(target_os = "macos")]
fn decode_via_macos_sips(path: &Path) -> CoreResult<RgbaImage> {
    let tmp = std::env::temp_dir().join(format!(
        "mvector_sips_{}_{}.png",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    let status = std::process::Command::new("sips")
        .args(["-s", "format", "png"])
        .arg(path)
        .args(["--out"])
        .arg(&tmp)
        .output()?;
    if !status.status.success() {
        let _ = std::fs::remove_file(&tmp);
        return Err(CoreError::ImageDecode("sips a échoué".into()));
    }
    let png_bytes = std::fs::read(&tmp)?;
    let _ = std::fs::remove_file(&tmp);
    let dyn_img = image::load_from_memory(&png_bytes)
        .map_err(|e| CoreError::ImageDecode(e.to_string()))?;
    Ok(dyn_img.to_rgba8())
}

fn build_loaded(img: RgbaImage, filename: &str, format: &str, size: u64) -> LoadedImage {
    let has_alpha = img.pixels().any(|p| p[3] < 255);
    let meta = ImageMetadata {
        filename: filename.to_string(),
        format: if format.is_empty() {
            "BITMAP".into()
        } else {
            format.to_string()
        },
        width: img.width(),
        height: img.height(),
        file_size_bytes: size,
        has_alpha,
    };
    LoadedImage { image: img, meta }
}

fn format_label(fmt: ImageFormat) -> String {
    match fmt {
        ImageFormat::Png => "PNG",
        ImageFormat::Jpeg => "JPEG",
        ImageFormat::WebP => "WebP",
        ImageFormat::Tiff => "TIFF",
        ImageFormat::Bmp => "BMP",
        ImageFormat::Gif => "GIF",
        ImageFormat::Ico => "ICO",
        ImageFormat::Tga => "TGA",
        ImageFormat::Qoi => "QOI",
        ImageFormat::Avif => "AVIF",
        _ => "BITMAP",
    }
    .to_string()
}

/// Encode une image RGBA en data URL PNG redimensionnée (aperçu ultra rapide dans l'UI).
pub fn encode_preview_data_url(img: &RgbaImage, max_dim: u32) -> CoreResult<String> {
    let dyn_img = DynamicImage::ImageRgba8(img.clone());
    let resized = if img.width() > max_dim || img.height() > max_dim {
        dyn_img.resize(max_dim, max_dim, FilterType::Lanczos3)
    } else {
        dyn_img
    };
    let mut buf = Cursor::new(Vec::new());
    resized
        .write_to(&mut buf, ImageFormat::Png)
        .map_err(|e| CoreError::ImageDecode(e.to_string()))?;
    Ok(format!("data:image/png;base64,{}", B64.encode(buf.into_inner())))
}
