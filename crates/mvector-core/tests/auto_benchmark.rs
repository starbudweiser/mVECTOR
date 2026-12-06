//! Banc d'essai étendu (20 scénarios de qualités variées) pour calibrer le Mode Automatique ≥ 95 %.

use image::{Rgba, RgbaImage};
use mvector_core::analyze::{analyze_image, DocumentKind};
use mvector_core::export::{export_svg, ExportOptions};
use mvector_core::io::load_image_from_path;
use mvector_core::process_image;
use std::path::Path;

fn add_noise(img: &mut RgbaImage, amp: i32) {
    for (i, p) in img.pixels_mut().enumerate() {
        if p[3] < 128 {
            continue;
        }
        let n = (((i * 2654435761) >> 24) as i32 % (2 * amp + 1)) - amp;
        p[0] = (p[0] as i32 + n).clamp(0, 255) as u8;
        p[1] = (p[1] as i32 + n).clamp(0, 255) as u8;
        p[2] = (p[2] as i32 + n).clamp(0, 255) as u8;
    }
}

fn box_blur(img: &RgbaImage) -> RgbaImage {
    let w = img.width();
    let h = img.height();
    let mut out = img.clone();
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let (mut r, mut g, mut b, mut a) = (0u32, 0u32, 0u32, 0u32);
            for dy in -1i32..=1 {
                for dx in -1i32..=1 {
                    let p = img.get_pixel((x as i32 + dx) as u32, (y as i32 + dy) as u32);
                    r += p[0] as u32;
                    g += p[1] as u32;
                    b += p[2] as u32;
                    a += p[3] as u32;
                }
            }
            out.put_pixel(x, y, Rgba([(r / 9) as u8, (g / 9) as u8, (b / 9) as u8, (a / 9) as u8]));
        }
    }
    out
}

fn make_transparent_icon(colors: usize) -> RgbaImage {
    let mut img = RgbaImage::from_pixel(200, 200, Rgba([0, 0, 0, 0]));
    let pal = [
        Rgba([125, 211, 200, 255]),
        Rgba([157, 180, 255, 255]),
        Rgba([249, 196, 156, 255]),
        Rgba([229, 179, 222, 255]),
    ];
    for y in 30..170 {
        for x in 30..170 {
            let dx = x as f32 - 100.0;
            let dy = y as f32 - 100.0;
            if dx * dx + dy * dy <= 65.0 * 65.0 {
                let sector = (((x < 100) as usize) + 2 * ((y < 100) as usize)) % colors.min(4);
                img.put_pixel(x, y, pal[sector]);
            }
        }
    }
    img
}

fn make_line_art(bg: Rgba<u8>, ink: Rgba<u8>) -> RgbaImage {
    let mut img = RgbaImage::from_pixel(240, 240, bg);
    for y in 0..240 {
        for x in 0..240 {
            let dx = x as f32 - 120.0;
            let dy = y as f32 - 120.0;
            let r = (dx * dx + dy * dy).sqrt();
            if (r - 80.0).abs() <= 1.3 || ((x as i32 - y as i32).abs() <= 1 && r < 80.0) {
                img.put_pixel(x, y, ink);
            }
        }
    }
    img
}

fn make_typography(bg: Rgba<u8>, ink: Rgba<u8>, accent: Option<Rgba<u8>>) -> RgbaImage {
    let mut img = RgbaImage::from_pixel(320, 160, bg);
    for x0 in [30u32, 70, 110, 190, 230, 270] {
        for y in 40..120 {
            for x in x0..(x0 + 10) {
                img.put_pixel(x, y, ink);
            }
        }
    }
    let ac = accent.unwrap_or(ink);
    for y in 30..130 {
        for x in 145..156 {
            img.put_pixel(x, y, ac);
        }
    }
    for y in 75..85 {
        for x in 135..175 {
            img.put_pixel(x, y, ac);
        }
    }
    img
}

fn make_flat_logo(bg: Rgba<u8>, n_colors: usize) -> RgbaImage {
    let mut img = RgbaImage::from_pixel(240, 240, bg);
    let pal = [
        Rgba([30, 41, 59, 255]),
        Rgba([234, 88, 12, 255]),
        Rgba([251, 146, 60, 255]),
        Rgba([14, 165, 233, 255]),
        Rgba([16, 185, 129, 255]),
        Rgba([168, 85, 247, 255]),
    ];
    for y in 35..205 {
        for x in 35..205 {
            let idx = (((x - 35) / 57) + ((y - 35) / 85) * 3) as usize % n_colors.min(6);
            img.put_pixel(x, y, pal[idx]);
        }
    }
    img
}

fn make_illustration() -> RgbaImage {
    let mut img = RgbaImage::from_pixel(240, 200, Rgba([248, 246, 240, 255]));
    // 18 bandes/formes colorées riches
    for y in 20..180 {
        for x in 20..220 {
            let band = ((x - 20) / 12) as u8;
            let row = ((y - 20) / 40) as u8;
            let r = (35 + band * 12).min(245);
            let g = (60 + row * 45).min(240);
            let b = (210u8).saturating_sub(band * 10);
            img.put_pixel(x, y, Rgba([r, g, b, 255]));
        }
    }
    img
}

fn make_photo(noise_amp: i32) -> RgbaImage {
    let mut img = RgbaImage::new(240, 180);
    for y in 0..180 {
        for x in 0..240 {
            let r = ((x as f32 / 240.0) * 210.0) as u8;
            let g = ((y as f32 / 180.0) * 195.0) as u8;
            let b = (110.0 + ((x as f32 - y as f32).abs() / 240.0) * 120.0) as u8;
            img.put_pixel(x, y, Rgba([r, g, b, 255]));
        }
    }
    add_noise(&mut img, noise_amp);
    img
}

#[test]
fn benchmark_20_scenarios_95_percent() {
    let mut noisy_logo = make_flat_logo(Rgba([250, 250, 250, 255]), 4);
    add_noise(&mut noisy_logo, 6);

    let blurred_logo = box_blur(&make_flat_logo(Rgba([255, 255, 255, 255]), 4));

    let mut scanned_line = make_line_art(Rgba([244, 238, 224, 255]), Rgba([32, 30, 28, 255]));
    add_noise(&mut scanned_line, 5);

    let blurred_typo = box_blur(&make_typography(
        Rgba([255, 255, 255, 255]),
        Rgba([18, 18, 22, 255]),
        Some(Rgba([204, 28, 96, 255])),
    ));

    let mut noisy_typo = make_typography(
        Rgba([252, 252, 252, 255]),
        Rgba([16, 16, 20, 255]),
        Some(Rgba([204, 28, 96, 255])),
    );
    add_noise(&mut noisy_typo, 5);

    let cases: Vec<(&str, RgbaImage, Vec<DocumentKind>, usize)> = vec![
        ("01_Transparent_2c", make_transparent_icon(2), vec![DocumentKind::TransparentGraphic], 50),
        ("02_Transparent_4c", make_transparent_icon(4), vec![DocumentKind::TransparentGraphic], 80),
        ("03_LineArt_Clean", make_line_art(Rgba([255, 255, 255, 255]), Rgba([15, 15, 18, 255])), vec![DocumentKind::LineArt, DocumentKind::Typography], 40),
        ("04_LineArt_DarkBg", make_line_art(Rgba([18, 18, 22, 255]), Rgba([245, 245, 248, 255])), vec![DocumentKind::LineArt, DocumentKind::Typography], 40),
        ("05_LineArt_Scanned", scanned_line, vec![DocumentKind::LineArt, DocumentKind::Typography], 80),
        ("06_Typo_Mono_Clean", make_typography(Rgba([255, 255, 255, 255]), Rgba([15, 15, 18, 255]), None), vec![DocumentKind::Typography, DocumentKind::LineArt], 40),
        ("07_Typo_Bicolor_Clean", make_typography(Rgba([255, 255, 255, 255]), Rgba([15, 15, 18, 255]), Some(Rgba([198, 24, 92, 255]))), vec![DocumentKind::Typography, DocumentKind::FlatLogo], 40),
        ("08_Typo_Bicolor_Blur", blurred_typo, vec![DocumentKind::Typography, DocumentKind::FlatLogo], 80),
        ("09_Typo_Bicolor_Noisy", noisy_typo, vec![DocumentKind::Typography, DocumentKind::FlatLogo], 80),
        ("10_Typo_DarkBg", make_typography(Rgba([20, 22, 30, 255]), Rgba([245, 245, 248, 255]), Some(Rgba([125, 211, 200, 255]))), vec![DocumentKind::Typography, DocumentKind::FlatLogo], 40),
        ("11_Logo_4c_White", make_flat_logo(Rgba([255, 255, 255, 255]), 4), vec![DocumentKind::FlatLogo], 40),
        ("12_Logo_6c_White", make_flat_logo(Rgba([255, 255, 255, 255]), 6), vec![DocumentKind::FlatLogo], 60),
        ("13_Logo_4c_DarkBg", make_flat_logo(Rgba([18, 20, 26, 255]), 4), vec![DocumentKind::FlatLogo], 40),
        ("14_Logo_4c_SandBg", make_flat_logo(Rgba([236, 227, 208, 255]), 4), vec![DocumentKind::FlatLogo], 40),
        ("15_Logo_4c_Noisy", noisy_logo, vec![DocumentKind::FlatLogo], 120),
        ("16_Logo_4c_Blurred", blurred_logo, vec![DocumentKind::FlatLogo, DocumentKind::Illustration], 120),
        ("17_Illustration_18c", make_illustration(), vec![DocumentKind::Illustration, DocumentKind::FlatLogo], 250),
        ("18_Photo_Smooth", make_photo(4), vec![DocumentKind::PhotoSubject, DocumentKind::Illustration], 500),
        ("19_Photo_Noisy", make_photo(14), vec![DocumentKind::PhotoSubject, DocumentKind::Illustration], 500),
        ("20_Logo_2c_HighContrast", make_flat_logo(Rgba([255, 255, 255, 255]), 2), vec![DocumentKind::FlatLogo], 40),
    ];

    let mut passed = 0usize;
    let total = cases.len();

    for (name, img, expected_kinds, max_paths) in cases {
        let analysis = analyze_image(&img);
        let doc = process_image(&img, &analysis.recommended_options, None, "CPU")
            .expect("process_image");
        let svg = export_svg(&doc, &ExportOptions::default());
        let kind_ok = expected_kinds.contains(&analysis.kind);
        let quality_ok = !doc.shapes.is_empty() && doc.stats.path_count <= max_paths && svg.contains("<path");
        let ok = kind_ok && quality_ok;
        if ok {
            passed += 1;
        }
        println!(
            "[{}] {} | detected={:?} engine={:?} paths={}/{} colors={} {}ms",
            if ok { "OK  " } else { "FAIL" },
            name,
            analysis.kind,
            analysis.recommended_options.engine,
            doc.stats.path_count,
            max_paths,
            doc.stats.color_count,
            doc.stats.elapsed_ms
        );
    }

    let rate = (passed as f64 / total as f64) * 100.0;
    println!("=== SCORE MODE AUTOMATIQUE : {passed}/{total} ({rate:.1} %) ===");
    assert!(rate >= 95.0, "Taux de réussite insuffisant : {rate:.1} % (< 95 %)");

    // Validation sur les vraies images de Stéphan
    let reals = [
        "/Users/stephan/.gemini/antigravity/brain/1e62dbf3-3164-4e26-9a80-80ca941c7dec/.user_uploaded/media_1796430615813_52048bb2.jpg",
        "/Users/stephan/.gemini/antigravity/brain/1e62dbf3-3164-4e26-9a80-80ca941c7dec/.user_uploaded/media_1796430615815_45a3b732.jpg",
        "/Users/stephan/.gemini/antigravity/brain/1e62dbf3-3164-4e26-9a80-80ca941c7dec/.user_uploaded/media_1796587372889_c585c169.jpg",
    ];
    for p in reals {
        if Path::new(p).exists() {
            let loaded = load_image_from_path(Path::new(p)).expect("load real");
            let a = analyze_image(&loaded.image);
            let d = process_image(&loaded.image, &a.recommended_options, None, "CPU").expect("vec");
            println!(
                "[REAL] {} -> {:?} ({:?}) paths={} nodes={} colors={} {}ms",
                loaded.meta.filename, a.kind, a.recommended_options.engine, d.stats.path_count, d.stats.node_count, d.stats.color_count, d.stats.elapsed_ms
            );
            assert_eq!(a.kind, DocumentKind::Typography);
            assert!(d.stats.path_count <= 200, "Trop de micro-chemins résiduels : {}", d.stats.path_count);
        }
    }

    // Test direct sur le VRAI crop basse résolution du logo cœur sur le t-shirt (media_1796430551602_ac4de890.png)
    let tshirt_path = "/Users/stephan/.gemini/antigravity/brain/1e62dbf3-3164-4e26-9a80-80ca941c7dec/.user_uploaded/media_1796430551602_ac4de890.png";
    if Path::new(tshirt_path).exists() {
        let loaded = load_image_from_path(Path::new(tshirt_path)).expect("load tshirt");
        let w = loaded.image.width();
        let h = loaded.image.height();
        let crop = mvector_core::CropRect {
            x: (w as f32 * 0.25) as u32,
            y: (h as f32 * 0.26) as u32,
            width: (w as f32 * 0.11) as u32,
            height: (h as f32 * 0.12) as u32,
        };
        let sub = mvector_core::preprocess::crop_image(&loaded.image, crop).expect("crop");
        let a = analyze_image(&sub);
        let mut opts = a.recommended_options.clone();
        opts.crop = Some(crop);
        let d = process_image(&loaded.image, &opts, None, "CPU").expect("vec tshirt crop");
        println!(
            "[REAL TSHIRT CROP {}x{}] -> {:?} ({:?}) colors={} paths={} nodes={} suggest_ai={} {}ms",
            sub.width(),
            sub.height(),
            a.kind,
            opts.engine,
            d.stats.color_count,
            d.stats.path_count,
            d.stats.node_count,
            a.suggest_ai_redraw,
            d.stats.elapsed_ms
        );
        assert!(matches!(a.kind, DocumentKind::Typography | DocumentKind::FlatLogo));
        assert!(d.stats.color_count <= 4, "Trop de couleurs d'anti-aliasing : {}", d.stats.color_count);
    }
}
