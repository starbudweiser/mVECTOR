//! Essai des vrais modèles. Ignoré par défaut :
//! `MVECTOR_TEST_IMAGE=photo.heic MVECTOR_TEST_OUT=dossier cargo test --release -p mvector-ai -- --ignored --nocapture`
use mvector_ai::{compute_mask, ModelKind};
use mvector_core::{io::load_image_from_path, PromptPoint};
use std::{path::PathBuf, time::Instant};

#[test]
#[ignore = "modèles téléchargés requis"]
fn installed_models_produce_plausible_masks() {
    let src = PathBuf::from(std::env::var("MVECTOR_TEST_IMAGE").expect("MVECTOR_TEST_IMAGE"));
    let out = PathBuf::from(std::env::var("MVECTOR_TEST_OUT").expect("MVECTOR_TEST_OUT"));
    let img = load_image_from_path(&src).expect("image").image;
    let centre = [PromptPoint {
        x: f64::from(img.width()) / 2.0,
        y: f64::from(img.height()) / 2.0,
        positive: true,
    }];
    let stem = src.file_stem().unwrap().to_string_lossy().to_string();
    for kind in [ModelKind::BiRefNet, ModelKind::Rmbg2, ModelKind::Sam2Tiny] {
        assert!(kind.is_installed(), "{kind:?} absent");
        let t = Instant::now();
        let mask = compute_mask(&img, kind, &centre).expect("inférence").expect("masque");
        let ratio = mask.iter().filter(|&&v| v > 0).count() as f64 / mask.len() as f64;
        println!("{kind:?} : {:.1} s, {:.0} % conservés", t.elapsed().as_secs_f32(), ratio * 100.0);
        let mut cut = img.clone();
        for (px, m) in cut.pixels_mut().zip(&mask) {
            if *m == 0 {
                px.0 = [255, 0, 255, 255];
            }
        }
        cut.save(out.join(format!("{stem}-{kind:?}.png"))).unwrap();
        assert!((0.01..0.99).contains(&ratio), "{kind:?} : masque trivial");
    }
}
