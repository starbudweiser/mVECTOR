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
- **Détourage et isolation** : suppression d'arrière-plan auto (CIELAB), logo / aplat, texte (seuillage adaptatif de Sauvola), modèles ONNX exécutés en local, à télécharger dans les réglages (BiRefNet Pro, SAM 2.1 Tiny, RMBG-1.4, ce dernier réservé à un usage non commercial).
- **Modèles partagés** : avant de télécharger, l'application cherche les modèles déjà présents (dossier choisi, `~/Modèles IA`, caches Hugging Face et ComfyUI) et vérifie leur empreinte. Les nouveaux vont dans le dossier partagé quand il y en a un.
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

- **Guide utilisateur / User Guide (FR / EN) :** [PDF éditorial](docs/mVECTOR-guide-FR-EN.pdf) · [FR (MD)](docs/GUIDE_UTILISATEUR.md) · [EN (MD)](docs/USER_GUIDE_EN.md)
- **Guía de usuario / Guida utente (ES / IT) :** [PDF éditorial](docs/mVECTOR-guia-ES-IT.pdf) · [ES (MD)](docs/GUIA_USUARIO_ES.md) · [IT (MD)](docs/GUIDA_UTENTE_IT.md)
- **Développement & Architecture (FR / EN) :** [PDF éditorial](docs/mVECTOR-developpement-FR-EN.pdf) · [Technique (MD)](docs/DOCUMENTATION_TECHNIQUE.md)

## Support / Soutenir

Si mVECTOR vous est utile, vous pouvez soutenir le projet sur [GitHub Sponsors](https://github.com/sponsors/starbudweiser).
