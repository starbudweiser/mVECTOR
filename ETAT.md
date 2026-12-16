# ETAT — mVECTOR

Statut global : **Terminé (v1.0.0 — prêt pour contrôle local)**
Design validé : **Flat Round Design — Thème Pastel** ([maquettes-detaillees.html](maquettes/maquettes-detaillees.html))
Architecture : [ARCHITECTURE.md](ARCHITECTURE.md)

## Avancement

- [x] Maquettes comparatives (3 designs Socle)
- [x] Maquettes détaillées (6 écrans Flat Round · Pastel) et architecture validées
- [x] **Étape 1** : Workspace Cargo (`Cargo.toml`), `GEMINI.md`, structure `crates/` + `src-tauri/` + `ui/`
- [x] **Étape 2** : Cœur `mvector-core` (100 % Rust) — IO multi-formats (PNG, JPEG, WebP, TIFF, BMP, GIF, ICO, TGA, QOI, PSD, HEIC/PDF macOS), recadrage/lasso, filtre bilatéral, détourage/isolation (Fond auto CIELAB, Logo CIELAB, Texte Sauvola, Baguette magique), 4 moteurs (**DeepCurve Pro** sans interstices + Bézier Schneider, **VTracer Spline**, **Potrace N&B**, **Trait central CNC**), exports (**SVG**, **PDF 1.7**, **EPS 3.0**, **DXF**), tests unitaires passés
- [x] **Étape 3** : Crate `mvector-ai` (téléchargement vérifié SHA-256 et inférence ONNX Runtime sur CPU : BiRefNet Pro, SAM 2.1 Tiny, RMBG-1.4 ; repli algorithmique si le modèle est absent)
- [x] **Étape 4** : Application bureau **Tauri v2** (`src-tauri/` + `ui/`) — copie conforme Flat Round · Pastel (6 écrans, Sombre pastel / Clair pastel / Auto, 4 langues `fr`/`en`/`es`/`it` vérifiées, 102 clés)
- [x] **Étape 5** : Tests workspace, build `.dev` signé (`fr.stephan.mvector.dev`), essai de lancement silencieux validé
- [x] **Étape 6** : Build local production signé Developer ID installé dans `~/Applications/Applications Personnelles/mVECTOR.app`
- [x] Réglages à barre latérale (maquette A, `maquettes/reglages.html`) : police très lisible, taille du texte, taille de l'interface (⌥+ / ⌥− / ⌥0), mise à jour automatique signée (à éprouver avec la prochaine release)
