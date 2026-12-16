use base64::{engine::general_purpose::STANDARD as B64, Engine};
use image::RgbaImage;
use mvector_ai::redraw::{redraw_image_hd, RedrawRequest};
use mvector_ai::{AiStatus, ModelKind};
use mvector_core::analyze::{analyze_image, AutoAnalysis};
use mvector_core::color::rgba_to_hex;
use mvector_core::export::{
    export_dxf, export_eps, export_pdf, export_svg, ExportFormat, ExportOptions,
};
use mvector_core::io::{
    encode_preview_data_url, load_image_from_bytes, load_image_from_path, ImageMetadata,
};
use mvector_core::{
    process_image, segment, IsolationMode, PathSegment, VectorDocument, VectorStats,
    VectorizeOptions,
};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, State};

struct AppState {
    original_image: Mutex<Option<RgbaImage>>,
    original_meta: Mutex<Option<ImageMetadata>>,
    current_image: Mutex<Option<RgbaImage>>,
    current_meta: Mutex<Option<ImageMetadata>>,
    current_doc: Mutex<Option<VectorDocument>>,
}

#[derive(Debug, Serialize)]
struct LoadImageResponse {
    meta: ImageMetadata,
    preview_data_url: String,
    palette: Vec<[u8; 4]>,
    analysis: AutoAnalysis,
}

#[derive(Debug, Serialize)]
struct VectorizeResponse {
    svg: String,
    wireframe_svg: String,
    stats: VectorStats,
    palette: Vec<[u8; 4]>,
    estimated_bytes: usize,
    /// Détourage IA demandé sans modèle installé : repli CIELAB appliqué.
    model_missing: bool,
}

#[derive(Debug, Serialize)]
struct BatchItemResult {
    input_path: String,
    output_path: Option<String>,
    ok: bool,
    error: Option<String>,
    path_count: usize,
    elapsed_ms: u64,
    size_bytes: usize,
}

#[derive(Debug, Serialize)]
struct AppInfo {
    version: String,
    accelerator: String,
    os: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct UpdateCheckResult {
    available: bool,
    latest_version: String,
    release_url: Option<String>,
}

fn make_responsive_preview_svg(
    raw: &str,
    full_w: f64,
    full_h: f64,
    crop: Option<mvector_core::CropRect>,
) -> String {
    if let Some(start) = raw.find("<svg ") {
        if let Some(end_rel) = raw[start..].find('>') {
            let end = start + end_rel + 1;
            let body = raw[end..].trim_end().trim_end_matches("</svg>");
            let header = format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="100%" height="100%" viewBox="0 0 {full_w:.2} {full_h:.2}" preserveAspectRatio="xMidYMid meet" shape-rendering="geometricPrecision">"#
            );
            if let Some(c) = crop {
                return format!(
                    r#"{header}<g transform="translate({} {})">{body}</g></svg>"#,
                    c.x, c.y
                );
            }
            return format!("{header}{body}</svg>");
        }
    }
    raw.to_string()
}

fn build_wireframe_svg(
    doc: &VectorDocument,
    full_w: f64,
    full_h: f64,
    crop: Option<mvector_core::CropRect>,
) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(4096);
    let _ = writeln!(
        out,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="100%" height="100%" viewBox="0 0 {full_w:.2} {full_h:.2}" preserveAspectRatio="xMidYMid meet">"#
    );
    if let Some(c) = crop {
        let _ = writeln!(out, r#"<g transform="translate({} {})">"#, c.x, c.y);
    }
    for shape in &doc.shapes {
        for c in &shape.contours {
            let mut d = format!("M{:.2} {:.2}", c.start.x, c.start.y);
            for seg in &c.segments {
                match *seg {
                    PathSegment::Line { to } => {
                        let _ = write!(d, " L{:.2} {:.2}", to.x, to.y);
                    }
                    PathSegment::Cubic { c1, c2, to } => {
                        let _ = write!(
                            d,
                            " C{:.2} {:.2} {:.2} {:.2} {:.2} {:.2}",
                            c1.x, c1.y, c2.x, c2.y, to.x, to.y
                        );
                    }
                }
            }
            if c.closed {
                d.push('Z');
            }
            let _ = writeln!(
                out,
                r#"<path d="{d}" fill="none" stroke="currentColor" stroke-width="1.2" vector-effect="non-scaling-stroke"/>"#
            );
        }
    }
    if crop.is_some() {
        out.push_str("</g>");
    }
    out.push_str("</svg>");
    out
}

#[tauri::command]
fn get_app_info() -> AppInfo {
    AppInfo {
        version: env!("CARGO_PKG_VERSION").to_string(),
        accelerator: mvector_ai::detect_accelerator(),
        os: std::env::consts::OS.to_string(),
    }
}

#[derive(Debug, Clone, Serialize)]
struct ProgressPayload {
    pct: u8,
    stage_key: String,
    filename: String,
}

fn emit_progress(app: &AppHandle, pct: u8, stage_key: &str, filename: &str) {
    let _ = app.emit(
        "process-progress",
        ProgressPayload {
            pct,
            stage_key: stage_key.to_string(),
            filename: filename.to_string(),
        },
    );
}

#[tauri::command]
async fn load_image_path(
    app: AppHandle,
    path: String,
    state: State<'_, AppState>,
) -> Result<LoadImageResponse, String> {
    let fname = Path::new(&path)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("image")
        .to_string();
    emit_progress(&app, 12, "prog.reading", &fname);

    let app_bg = app.clone();
    let fname_bg = fname.clone();
    let (loaded, preview_data_url, palette, analysis) = tokio::task::spawn_blocking(move || {
        emit_progress(&app_bg, 35, "prog.decoding", &fname_bg);
        let loaded = load_image_from_path(Path::new(&path)).map_err(|e| e.to_string())?;
        emit_progress(&app_bg, 68, "prog.palette", &fname_bg);
        let palette = segment::extract_palette_cielab(&loaded.image, 8);
        let analysis = analyze_image(&loaded.image);
        emit_progress(&app_bg, 90, "prog.preview", &fname_bg);
        let preview_data_url =
            encode_preview_data_url(&loaded.image, 2400).map_err(|e| e.to_string())?;
        Ok::<_, String>((loaded, preview_data_url, palette, analysis))
    })
    .await
    .map_err(|e| e.to_string())??;

    let meta = loaded.meta.clone();
    *state.original_image.lock().unwrap() = Some(loaded.image.clone());
    *state.original_meta.lock().unwrap() = Some(loaded.meta.clone());
    *state.current_image.lock().unwrap() = Some(loaded.image);
    *state.current_meta.lock().unwrap() = Some(loaded.meta);
    *state.current_doc.lock().unwrap() = None;
    emit_progress(&app, 100, "prog.done", &fname);

    Ok(LoadImageResponse {
        meta,
        preview_data_url,
        palette,
        analysis,
    })
}

#[tauri::command]
async fn load_image_bytes(
    app: AppHandle,
    filename: String,
    data_base64: String,
    state: State<'_, AppState>,
) -> Result<LoadImageResponse, String> {
    emit_progress(&app, 15, "prog.reading", &filename);
    let app_bg = app.clone();
    let fname_bg = filename.clone();

    let (loaded, preview_data_url, palette, analysis) = tokio::task::spawn_blocking(move || {
        let clean = data_base64
            .split_once(",")
            .map(|(_, b)| b)
            .unwrap_or(&data_base64);
        let bytes = B64.decode(clean).map_err(|e| e.to_string())?;
        let ext = Path::new(&fname_bg)
            .extension()
            .and_then(|s| s.to_str())
            .map(|s| s.to_ascii_lowercase());
        emit_progress(&app_bg, 40, "prog.decoding", &fname_bg);
        let loaded = load_image_from_bytes(&bytes, &fname_bg, ext.as_deref(), None)
            .map_err(|e| e.to_string())?;
        emit_progress(&app_bg, 72, "prog.palette", &fname_bg);
        let palette = segment::extract_palette_cielab(&loaded.image, 8);
        let analysis = analyze_image(&loaded.image);
        emit_progress(&app_bg, 92, "prog.preview", &fname_bg);
        let preview_data_url =
            encode_preview_data_url(&loaded.image, 2400).map_err(|e| e.to_string())?;
        Ok::<_, String>((loaded, preview_data_url, palette, analysis))
    })
    .await
    .map_err(|e| e.to_string())??;

    let meta = loaded.meta.clone();
    *state.original_image.lock().unwrap() = Some(loaded.image.clone());
    *state.original_meta.lock().unwrap() = Some(loaded.meta.clone());
    *state.current_image.lock().unwrap() = Some(loaded.image);
    *state.current_meta.lock().unwrap() = Some(loaded.meta);
    *state.current_doc.lock().unwrap() = None;
    emit_progress(&app, 100, "prog.done", &filename);

    Ok(LoadImageResponse {
        meta,
        preview_data_url,
        palette,
        analysis,
    })
}

#[tauri::command]
fn pick_color_at(x: u32, y: u32, state: State<'_, AppState>) -> Result<[u8; 4], String> {
    let guard = state.current_image.lock().unwrap();
    let img = guard.as_ref().ok_or("Aucune image chargée")?;
    let cx = x.min(img.width().saturating_sub(1));
    let cy = y.min(img.height().saturating_sub(1));
    Ok(img.get_pixel(cx, cy).0)
}

/// Masque du modèle IA correspondant à l'isolation choisie, et indicateur « modèle absent ».
fn ai_mask(img: &image::RgbaImage, options: &VectorizeOptions) -> Result<(Option<Vec<u8>>, bool), String> {
    let kind = match options.isolation {
        IsolationMode::BiRefNet => ModelKind::BiRefNet,
        IsolationMode::Rmbg => ModelKind::Rmbg2,
        IsolationMode::Sam2 => ModelKind::Sam2Tiny,
        _ => return Ok((None, false)),
    };
    let cropped = match options.crop {
        Some(c) => Some(mvector_core::preprocess::crop_image(img, c).map_err(|e| e.to_string())?),
        None => None,
    };
    let mask = mvector_ai::compute_mask(cropped.as_ref().unwrap_or(img), kind, &options.points_in_crop())
        .map_err(|e| e.to_string())?;
    let missing = mask.is_none() && !kind.is_installed();
    Ok((mask, missing))
}

#[tauri::command]
async fn vectorize_current(
    app: AppHandle,
    options: VectorizeOptions,
    state: State<'_, AppState>,
) -> Result<VectorizeResponse, String> {
    let (img, fname) = {
        let guard = state.current_image.lock().unwrap();
        let meta_g = state.current_meta.lock().unwrap();
        let img = guard.clone().ok_or("Aucune image chargée")?;
        let fname = meta_g
            .as_ref()
            .map(|m| m.filename.clone())
            .unwrap_or_else(|| "image".to_string());
        (img, fname)
    };

    emit_progress(&app, 15, "prog.crop", &fname);
    let accel = mvector_ai::detect_accelerator();
    let app_bg = app.clone();
    let fname_bg = fname.clone();

    let (doc, svg, wireframe_svg, model_missing) = tokio::task::spawn_blocking(move || {
        emit_progress(&app_bg, 38, "prog.segment", &fname_bg);
        let (ext_mask, model_missing) = ai_mask(&img, &options)?;
        emit_progress(&app_bg, 65, "prog.vectorize", &fname_bg);
        let doc = process_image(&img, &options, ext_mask.as_deref(), &accel)
            .map_err(|e| e.to_string())?;
        emit_progress(&app_bg, 90, "prog.render", &fname_bg);
        let raw_svg = export_svg(&doc, &ExportOptions::default());
        // Si une zone recadrée est active, cale l'aperçu vectoriel aux coordonnées exactes sur l'image source
        let svg = make_responsive_preview_svg(
            &raw_svg,
            img.width() as f64,
            img.height() as f64,
            options.crop,
        );
        let wireframe_svg = build_wireframe_svg(&doc, img.width() as f64, img.height() as f64, options.crop);
        Ok::<_, String>((doc, svg, wireframe_svg, model_missing))
    })
    .await
    .map_err(|e| e.to_string())??;

    let estimated_bytes = svg.len();
    let stats = doc.stats.clone();
    let palette = doc.palette.clone();

    *state.current_doc.lock().unwrap() = Some(doc);
    emit_progress(&app, 100, "prog.done", &fname);

    Ok(VectorizeResponse {
        svg,
        wireframe_svg,
        stats,
        palette,
        estimated_bytes,
        model_missing,
    })
}

#[tauri::command]
fn get_export_svg(options: ExportOptions, state: State<'_, AppState>) -> Result<String, String> {
    let guard = state.current_doc.lock().unwrap();
    let doc = guard.as_ref().ok_or("Aucun résultat vectoriel")?;
    Ok(export_svg(doc, &options))
}

#[tauri::command]
fn export_current(
    output_path: String,
    options: ExportOptions,
    state: State<'_, AppState>,
) -> Result<usize, String> {
    let guard = state.current_doc.lock().unwrap();
    let doc = guard.as_ref().ok_or("Aucun résultat vectoriel")?;
    let bytes: Vec<u8> = match options.format {
        ExportFormat::Svg => export_svg(doc, &options).into_bytes(),
        ExportFormat::Pdf => export_pdf(doc, &options),
        ExportFormat::Eps => export_eps(doc, &options).into_bytes(),
        ExportFormat::Dxf => export_dxf(doc, &options).into_bytes(),
    };
    let len = bytes.len();
    std::fs::write(&output_path, bytes).map_err(|e| e.to_string())?;
    Ok(len)
}

#[tauri::command]
async fn run_batch(
    app: AppHandle,
    paths: Vec<String>,
    output_dir: String,
    options: VectorizeOptions,
    export_options: ExportOptions,
) -> Result<Vec<BatchItemResult>, String> {
    let out_dir = PathBuf::from(&output_dir);
    std::fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;
    let accel = mvector_ai::detect_accelerator();
    let ext = match export_options.format {
        ExportFormat::Svg => "svg",
        ExportFormat::Pdf => "pdf",
        ExportFormat::Eps => "eps",
        ExportFormat::Dxf => "dxf",
    };

    let results = tokio::task::spawn_blocking(move || {
        paths
            .par_iter()
            .map(|p| {
                let path = Path::new(p);
                let stem = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("vector");
                let out_path = out_dir.join(format!("{stem}.{ext}"));

                let res = match load_image_from_path(path) {
                    Ok(loaded) => match ai_mask(&loaded.image, &options).and_then(|(mask, _)| {
                        process_image(&loaded.image, &options, mask.as_deref(), &accel)
                            .map_err(|e| e.to_string())
                    }) {
                        Ok(doc) => {
                            let bytes = match export_options.format {
                                ExportFormat::Svg => export_svg(&doc, &export_options).into_bytes(),
                                ExportFormat::Pdf => export_pdf(&doc, &export_options),
                                ExportFormat::Eps => export_eps(&doc, &export_options).into_bytes(),
                                ExportFormat::Dxf => export_dxf(&doc, &export_options).into_bytes(),
                            };
                            let sz = bytes.len();
                            match std::fs::write(&out_path, bytes) {
                                Ok(_) => BatchItemResult {
                                    input_path: p.clone(),
                                    output_path: Some(out_path.to_string_lossy().to_string()),
                                    ok: true,
                                    error: None,
                                    path_count: doc.stats.path_count,
                                    elapsed_ms: doc.stats.elapsed_ms,
                                    size_bytes: sz,
                                },
                                Err(e) => BatchItemResult {
                                    input_path: p.clone(),
                                    output_path: None,
                                    ok: false,
                                    error: Some(e.to_string()),
                                    path_count: 0,
                                    elapsed_ms: 0,
                                    size_bytes: 0,
                                },
                            }
                        }
                        Err(e) => BatchItemResult {
                            input_path: p.clone(),
                            output_path: None,
                            ok: false,
                            error: Some(e.to_string()),
                            path_count: 0,
                            elapsed_ms: 0,
                            size_bytes: 0,
                        },
                    },
                    Err(e) => BatchItemResult {
                        input_path: p.clone(),
                        output_path: None,
                        ok: false,
                        error: Some(e.to_string()),
                        path_count: 0,
                        elapsed_ms: 0,
                        size_bytes: 0,
                    },
                };
                let _ = app.emit("batch-progress", &res);
                res
            })
            .collect::<Vec<_>>()
    })
    .await
    .map_err(|e| e.to_string())?;

    Ok(results)
}

/// La recherche des modèles lit le disque : hors du fil principal.
#[tauri::command]
async fn get_ai_status() -> Result<AiStatus, String> {
    tokio::task::spawn_blocking(mvector_ai::get_ai_status)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn set_models_folder(path: Option<String>) -> Result<AiStatus, String> {
    tokio::task::spawn_blocking(move || {
        mvector_ai::set_models_folder(path.map(PathBuf::from));
        mvector_ai::get_ai_status()
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn download_ai_model(app: AppHandle, model_id: String) -> Result<AiStatus, String> {
    let mid = model_id.clone();
    mvector_ai::download_model(&model_id, |done, total| {
        let pct = if total > 0 {
            ((done as f64 / total as f64) * 100.0).round() as u32
        } else {
            0
        };
        let _ = app.emit("ai-download-progress", serde_json::json!({ "id": mid, "pct": pct }));
    })
    .await
    .map_err(|e| e.to_string())?;
    Ok(mvector_ai::get_ai_status())
}

#[tauri::command]
fn remove_ai_model(model_id: String) -> Result<AiStatus, String> {
    mvector_ai::remove_model(&model_id).map_err(|e| e.to_string())?;
    Ok(mvector_ai::get_ai_status())
}

#[tauri::command]
async fn check_github_update() -> Result<UpdateCheckResult, String> {
    let current = env!("CARGO_PKG_VERSION");
    let client = reqwest::Client::builder()
        .user_agent("mVECTOR/1.0")
        .build()
        .map_err(|e| e.to_string())?;
    let resp = client
        .get("https://api.github.com/repos/starbudweiser/mVECTOR/releases/latest")
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !resp.status().is_success() {
        return Ok(UpdateCheckResult {
            available: false,
            latest_version: current.to_string(),
            release_url: None,
        });
    }
    let body = resp.text().await.map_err(|e| e.to_string())?;
    let json: serde_json::Value = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    let tag = json["tag_name"]
        .as_str()
        .unwrap_or(current)
        .trim_start_matches('v')
        .to_string();
    let url = json["html_url"].as_str().map(|s| s.to_string());
    Ok(UpdateCheckResult {
        available: tag != current && !tag.is_empty(),
        latest_version: tag,
        release_url: url,
    })
}

#[tauri::command]
async fn ai_redraw_current(
    app: AppHandle,
    crop: Option<mvector_core::CropRect>,
    request: RedrawRequest,
    state: State<'_, AppState>,
) -> Result<LoadImageResponse, String> {
    let (img, fname) = {
        let guard = state.current_image.lock().unwrap();
        let meta_g = state.current_meta.lock().unwrap();
        let img = guard.clone().ok_or("Aucune image chargée")?;
        let fname = meta_g
            .as_ref()
            .map(|m| m.filename.clone())
            .unwrap_or_else(|| "image".to_string());
        (img, fname)
    };

    emit_progress(&app, 15, "prog.crop", &fname);
    let working = if let Some(c) = crop {
        mvector_core::preprocess::crop_image(&img, c).map_err(|e| e.to_string())?
    } else {
        img
    };

    emit_progress(&app, 42, "prog.ai_redraw", &fname);
    let hd_img = redraw_image_hd(&working, &request)
        .await
        .map_err(|e| e.to_string())?;

    emit_progress(&app, 82, "prog.palette", &fname);
    let (preview_data_url, palette, meta, analysis) = tokio::task::spawn_blocking(move || {
        let palette = segment::extract_palette_cielab(&hd_img, 8);
        let analysis = analyze_image(&hd_img);
        let preview_data_url =
            encode_preview_data_url(&hd_img, 2400).map_err(|e| e.to_string())?;
        let meta = ImageMetadata {
            filename: format!("HD_{fname}"),
            format: "HD IA".to_string(),
            width: hd_img.width(),
            height: hd_img.height(),
            file_size_bytes: (hd_img.width() as u64) * (hd_img.height() as u64) * 4,
            has_alpha: false,
        };
        Ok::<_, String>((hd_img, preview_data_url, palette, meta, analysis))
    })
    .await
    .map_err(|e| e.to_string())?
    .map(|(hd_img, preview_data_url, palette, meta, analysis)| {
        *state.current_image.lock().unwrap() = Some(hd_img);
        *state.current_meta.lock().unwrap() = Some(meta.clone());
        *state.current_doc.lock().unwrap() = None;
        (preview_data_url, palette, meta, analysis)
    })?;

    emit_progress(&app, 100, "prog.done", &meta.filename);
    Ok(LoadImageResponse {
        meta,
        preview_data_url,
        palette,
        analysis,
    })
}

#[tauri::command]
fn analyze_current(
    crop: Option<mvector_core::CropRect>,
    state: State<'_, AppState>,
) -> Result<AutoAnalysis, String> {
    let guard = state.current_image.lock().unwrap();
    let img = guard.as_ref().ok_or("Aucune image chargée")?;
    if let Some(c) = crop {
        let sub = mvector_core::preprocess::crop_image(img, c).map_err(|e| e.to_string())?;
        Ok(analyze_image(&sub))
    } else {
        Ok(analyze_image(img))
    }
}

#[tauri::command]
fn restore_original_image(state: State<'_, AppState>) -> Result<LoadImageResponse, String> {
    let orig = state
        .original_image
        .lock()
        .unwrap()
        .clone()
        .ok_or("Aucune image d'origine")?;
    let meta = state
        .original_meta
        .lock()
        .unwrap()
        .clone()
        .ok_or("Métadonnées absentes")?;
    let palette = segment::extract_palette_cielab(&orig, 8);
    let analysis = analyze_image(&orig);
    let preview_data_url = encode_preview_data_url(&orig, 2400).map_err(|e| e.to_string())?;
    *state.current_image.lock().unwrap() = Some(orig);
    *state.current_meta.lock().unwrap() = Some(meta.clone());
    *state.current_doc.lock().unwrap() = None;
    Ok(LoadImageResponse {
        meta,
        preview_data_url,
        palette,
        analysis,
    })
}

#[tauri::command]
fn format_hex(c: [u8; 4]) -> String {
    rgba_to_hex(c)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(AppState {
            original_image: Mutex::new(None),
            original_meta: Mutex::new(None),
            current_image: Mutex::new(None),
            current_meta: Mutex::new(None),
            current_doc: Mutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![
            get_app_info,
            load_image_path,
            load_image_bytes,
            pick_color_at,
            vectorize_current,
            analyze_current,
            ai_redraw_current,
            restore_original_image,
            get_export_svg,
            export_current,
            run_batch,
            get_ai_status,
            set_models_folder,
            download_ai_model,
            remove_ai_model,
            check_github_update,
            format_hex,
        ])
        .run(tauri::generate_context!())
        .expect("Erreur au démarrage de mVECTOR");
}
