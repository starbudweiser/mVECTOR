//! Redessin IA Haute Définition via l'API Gemini Interactions (Nano Banana 2.1 / Pro / 2 Lite).

use crate::{AiError, AiResult};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use image::{ImageFormat, RgbaImage};
use serde::{Deserialize, Serialize};
use std::io::Cursor;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RedrawPreset {
    Logo,
    Text,
    Illustration,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RedrawRequest {
    pub api_key: String,
    pub model: String,
    pub image_size: String,
    pub preset: RedrawPreset,
    pub custom_instruction: String,
}

fn build_prompt(preset: RedrawPreset, custom: &str) -> String {
    let base = match preset {
        RedrawPreset::Logo => {
            "Extract and redraw completely flat in crisp high definition on a pure solid white background (#FFFFFF) ONLY the graphic logo or emblem visible in this image. Completely remove the background, fabric, clothing, folds, perspective distortion, lighting shadows, and grain. Preserve the exact shapes, typography, proportions, and exact colors with razor-sharp vector-ready edges and solid flat colors."
        }
        RedrawPreset::Text => {
            "Extract and redraw completely flat in crisp high definition on a pure solid white background (#FFFFFF) ONLY the text and lettering visible in this image. Flatten perspective, remove any fabric, surface, folds, shadows, and noise. Faithfully preserve the exact spelling, font style, calligraphy curves, layout, and exact colors with razor-sharp edges ready for vectorization."
        }
        RedrawPreset::Illustration => {
            "Redraw completely flat in crisp high definition on a pure solid white background (#FFFFFF) the illustration or drawing visible in this image. Remove background clutter, surface texture, shadows, and compression artifacts. Keep clean, sharp edges and uniform colors ideal for professional vectorization."
        }
    };
    let trimmed = custom.trim();
    if trimmed.is_empty() {
        base.to_string()
    } else {
        format!("{base}\nAdditional user instruction: {trimmed}")
    }
}

pub async fn redraw_image_hd(img: &RgbaImage, req: &RedrawRequest) -> AiResult<RgbaImage> {
    let api_key = if !req.api_key.trim().is_empty() {
        req.api_key.trim().to_string()
    } else {
        std::env::var("GEMINI_API_KEY").unwrap_or_default()
    };

    if api_key.is_empty() {
        return Err(AiError::Api(
            "Clé API Gemini manquante. Ajoutez-la dans Réglages > Modèles IA (ou variable GEMINI_API_KEY).".into(),
        ));
    }

    let model = if req.model.trim().is_empty() {
        "gemini-nano-banana-2.1"
    } else {
        req.model.trim()
    };
    let size = if req.image_size.trim().is_empty() {
        "2K"
    } else {
        req.image_size.trim()
    };

    // Encode la zone d'entrée en PNG
    let mut png_buf = Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(img.clone())
        .write_to(&mut png_buf, ImageFormat::Png)
        .map_err(|e| AiError::Api(format!("Encodage PNG : {e}")))?;
    let b64_in = B64.encode(png_buf.into_inner());

    let prompt = build_prompt(req.preset, &req.custom_instruction);

    let payload = serde_json::json!({
        "model": model,
        "input": [
            {
                "type": "image",
                "data": b64_in,
                "mime_type": "image/png"
            },
            {
                "type": "text",
                "text": prompt
            }
        ],
        "response_modalities": ["image"],
        "generation_config": {
            "image_config": {
                "image_size": size
            }
        }
    });

    let client = reqwest::Client::builder()
        .user_agent("mVECTOR/1.0")
        .build()?;

    let resp = client
        .post("https://generativelanguage.googleapis.com/v1beta/interactions")
        .header("x-goog-api-key", &api_key)
        .header("content-type", "application/json")
        .body(payload.to_string())
        .send()
        .await?;

    let status = resp.status();
    let text = resp.text().await?;
    if !status.is_success() {
        let clean_msg = serde_json::from_str::<serde_json::Value>(&text)
            .ok()
            .and_then(|v| v.pointer("/error/message").and_then(|m| m.as_str()).map(|s| s.to_string()))
            .unwrap_or(text);
        return Err(AiError::Api(format!("Gemini ({status}) : {clean_msg}")));
    }

    let json: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| AiError::Api(format!("JSON invalide : {e}")))?;

    // Extraction de l'image retournée dans `steps[]` -> `model_output` -> `content[]` -> `type == "image"`
    let mut out_b64: Option<String> = None;
    if let Some(steps) = json.get("steps").and_then(|s| s.as_array()) {
        for step in steps {
            if let Some(content) = step.get("content").and_then(|c| c.as_array()) {
                for item in content {
                    if item.get("type").and_then(|t| t.as_str()) == Some("image") {
                        if let Some(data) = item.get("data").and_then(|d| d.as_str()) {
                            out_b64 = Some(data.to_string());
                        }
                    }
                }
            }
        }
    }
    // Compatibilité éventuelle `outputs[]`
    if out_b64.is_none() {
        if let Some(outputs) = json.get("outputs").and_then(|s| s.as_array()) {
            for item in outputs {
                if item.get("type").and_then(|t| t.as_str()) == Some("image") {
                    if let Some(data) = item.get("data").and_then(|d| d.as_str()) {
                        out_b64 = Some(data.to_string());
                    }
                }
            }
        }
    }

    let b64_img = out_b64.ok_or_else(|| {
        AiError::Api("Aucune image générée dans la réponse Gemini.".into())
    })?;

    let raw_bytes = B64
        .decode(b64_img.trim())
        .map_err(|e| AiError::Api(format!("Décodage base64 : {e}")))?;
    let dyn_img = image::load_from_memory(&raw_bytes)
        .map_err(|e| AiError::Api(format!("Décodage image HD : {e}")))?;

    Ok(dyn_img.to_rgba8())
}
