# mVECTOR

Application de bureau macOS et Windows en Rust (Tauri v2) pour vectoriser des images bitmap localement avec précision sous-pixel.

## About

mVECTOR converts bitmap images (PNG, JPEG, WebP, TIFF, BMP, GIF, ICO, TGA, QOI, PSD, HEIC, PDF) into clean vector files (SVG, PDF, EPS, DXF) locally on macOS and Windows.

- Authors: Starbudweiser & Gemini
- License: MIT. © 2026 Starbudweiser. Provided as is, without warranty.
- Collection: Part of the DESKTOP MAC TOOLKIT.
- In-app details: see "About mVECTOR" in the application menu.

## Fonctions principales

- **Entrées multi-formats** : PNG, JPEG, WebP, TIFF, BMP, GIF, ICO, TGA, QOI, PSD, HEIC, PDF, presse-papiers et traitement par lot.
- **Sélection et recadrage** : image entière, recadrage rectangulaire, lasso libre, baguette magique couleur (CIELAB ΔE), pipette, points d'isolation.
- **Détourage et isolation** : suppression d'arrière-plan auto (CIELAB), logo / aplat, texte (seuillage adaptatif de Sauvola), gestionnaire local de modèles ONNX (BiRefNet Pro, SAM 2.1 Tiny, RMBG-2.0).
- **Quatre moteurs de vectorisation en Rust** :
  - **DeepCurve Pro** : quantification CIELAB, graphe planaire d'arêtes partagées sans interstices, détection de coins vifs et courbes de Bézier cubiques (Schneider).
  - **VTracer Spline** : illustrations couleur denses (modes découpé et empilé).
  - **Potrace N&B** : silhouettes monochromes, logos et typographie.
  - **Trait central (CNC)** : squelettisation Zhang-Suen pour esquisses au trait, gravure et découpe laser.
- **Exports vectoriels** : SVG optimisé, PDF 1.7 vectoriel, EPS 3.0, DXF (CAO/CNC).

## Compilation (macOS / Windows)

```bash
cargo test --workspace
cargo build -p mvector-app --release
```

Sur macOS : `./build_dev.sh` pour l'édition de test (`.dev`), `./build.sh` pour l'installation locale dans `~/Applications/Applications Personnelles`.

## Documentation

- **Guide utilisateur (FR) :** [GUIDE_UTILISATEUR.md](docs/GUIDE_UTILISATEUR.md) · [PDF](docs/mVECTOR_Guide_Utilisateur_FR.pdf)
- **User Guide (EN) :** [USER_GUIDE_EN.md](docs/USER_GUIDE_EN.md) · [PDF](docs/mVECTOR_User_Guide_EN.pdf)
- **Guía de usuario (ES) :** [GUIA_USUARIO_ES.md](docs/GUIA_USUARIO_ES.md) · [PDF](docs/mVECTOR_Guia_Usuario_ES.pdf)
- **Guida utente (IT) :** [GUIDA_UTENTE_IT.md](docs/GUIDA_UTENTE_IT.md) · [PDF](docs/mVECTOR_Guida_Utente_IT.pdf)
- **Documentation technique :** [DOCUMENTATION_TECHNIQUE.md](docs/DOCUMENTATION_TECHNIQUE.md) · [PDF](docs/mVECTOR_Documentation_Technique.pdf)

## Support / Soutenir

Si mVECTOR vous est utile, vous pouvez soutenir le projet sur [GitHub Sponsors](https://github.com/sponsors/starbudweiser).
