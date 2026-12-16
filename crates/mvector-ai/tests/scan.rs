//! Affiche ce que la recherche trouve sur cette machine.
//! `cargo test --release -p mvector-ai --test scan -- --ignored --nocapture`
#[test]
#[ignore = "dépend des modèles présents sur la machine"]
fn print_detected_models() {
    let t = std::time::Instant::now();
    let st = mvector_ai::get_ai_status();
    println!("partagé : {:?} ({:.1} s)", st.shared_dir, t.elapsed().as_secs_f32());
    for m in st.models {
        println!("{} installé={} supprimable={} {:?}", m.id, m.installed, m.removable, m.location);
    }
}
