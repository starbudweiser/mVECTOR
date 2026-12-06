//! Banc d'essai sur 12 vraies images du monde réel (du pire cas JPEG Q20/gravure/manuscrit aux logos propres).
//! Génère aussi une planche comparative HTML (Source <-> Vecteur Auto) dans scratch/real_bench/rapport.html.

use base64::{engine::general_purpose::STANDARD as B64, Engine};
use mvector_core::analyze::analyze_image;
use mvector_core::export::{export_svg, ExportOptions};
use mvector_core::io::{encode_preview_data_url, load_image_from_path};
use mvector_core::process_image;
use std::path::Path;

#[test]
fn run_real_world_benchmark() {
    let dir = Path::new("/Users/stephan/.gemini/antigravity/brain/1e62dbf3-3164-4e26-9a80-80ca941c7dec/scratch/real_bench");
    if !dir.exists() {
        return;
    }

    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            matches!(
                p.extension().and_then(|s| s.to_str()).map(|s| s.to_ascii_lowercase()).as_deref(),
                Some("png" | "jpg" | "jpeg" | "webp")
            )
        })
        .collect();
    entries.sort();

    let mut cards = String::new();
    let mut ok_count = 0usize;
    let total = entries.len();

    for path in &entries {
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        let loaded = match load_image_from_path(path) {
            Ok(l) => l,
            Err(e) => {
                println!("[SKIP] {name}: {e}");
                continue;
            }
        };

        let analysis = analyze_image(&loaded.image);
        let doc = process_image(&loaded.image, &analysis.recommended_options, None, "CPU")
            .expect("process_image");
        let svg = export_svg(&doc, &ExportOptions::default());
        let src_url = encode_preview_data_url(&loaded.image, 600).unwrap_or_default();
        let svg_url = format!("data:image/svg+xml;base64,{}", B64.encode(svg.as_bytes()));

        let clean = !doc.shapes.is_empty() && doc.stats.path_count > 0 && svg.contains("<path");
        if clean {
            ok_count += 1;
        }

        println!(
            "[{:2}] {:30} {:4}x{:<4} | {:?} | {:?} + {:?} | {} cols | {} paths | {} nodes | {:.1} KB | {} ms",
            if clean { "OK" } else { "KO" },
            name,
            loaded.meta.width,
            loaded.meta.height,
            analysis.kind,
            analysis.recommended_options.engine,
            analysis.recommended_options.isolation,
            doc.stats.color_count,
            doc.stats.path_count,
            doc.stats.node_count,
            svg.len() as f64 / 1024.0,
            doc.stats.elapsed_ms
        );

        cards.push_str(&format!(
            r#"<div class="card">
              <div class="head"><b>{name}</b><span>{w}×{h} · {:?} · {:?} + {:?} · {c} coul. · {p} chemins · {ms} ms</span></div>
              <div class="pair">
                <div class="pane"><small>Source</small><img src="{src_url}"></div>
                <div class="pane checker"><small>Vecteur Auto ({kb:.1} Ko)</small><img src="{svg_url}"></div>
              </div>
            </div>"#,
            analysis.kind,
            analysis.recommended_options.engine,
            analysis.recommended_options.isolation,
            w = loaded.meta.width,
            h = loaded.meta.height,
            c = doc.stats.color_count,
            p = doc.stats.path_count,
            ms = doc.stats.elapsed_ms,
            kb = svg.len() as f64 / 1024.0,
        ));
    }

    let html = format!(
        r#"<!doctype html><html lang="fr"><head><meta charset="utf-8"><title>mVECTOR — Banc d'essai réel ({ok_count}/{total})</title>
        <style>
        *{{box-sizing:border-box;margin:0;padding:0}}
        body{{font:13px/1.4 -apple-system,sans-serif;background:#131316;color:#f4f3f7;padding:24px}}
        h1{{font-size:20px;margin-bottom:16px}} h1 span{{color:#7dd3c8}}
        .grid{{display:grid;grid-template-columns:repeat(auto-fill,minmax(560px,1fr));gap:16px}}
        .card{{background:#1c1c1f;border:1px solid rgba(255,255,255,.09);border-radius:14px;overflow:hidden}}
        .head{{padding:10px 14px;background:#232327;display:flex;justify-content:space-between;gap:10px;align-items:center;font-size:12px}}
        .head span{{color:#a1a0ad}}
        .pair{{display:grid;grid-template-columns:1fr 1fr;gap:1px;background:rgba(255,255,255,.08)}}
        .pane{{background:#0c0c0e;padding:10px;display:flex;flex-direction:column;align-items:center;gap:6px}}
        .pane small{{color:#a1a0ad;font-size:11px}}
        .pane img{{max-width:100%;max-height:260px;object-fit:contain}}
        .checker{{background-color:#26262b;background-image:linear-gradient(45deg,rgba(255,255,255,.05) 25%,transparent 25%),linear-gradient(-45deg,rgba(255,255,255,.05) 25%,transparent 25%),linear-gradient(45deg,transparent 75%,rgba(255,255,255,.05) 75%),linear-gradient(-45deg,transparent 75%,rgba(255,255,255,.05) 75%);background-size:16px 16px;background-position:0 0,0 8px,8px -8px,-8px 0}}
        </style></head><body>
        <h1><span>m</span>VECTOR — Banc d'essai réel ({ok_count}/{total} images)</h1>
        <div class="grid">{cards}</div></body></html>"#
    );
    let _ = std::fs::write(dir.join("rapport.html"), html);
    println!("=== RAPPORT VISUEL : {}/rapport.html ===", dir.display());
    assert_eq!(ok_count, total);
}
