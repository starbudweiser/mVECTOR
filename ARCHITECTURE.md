# Architecture de mVECTOR

Interface : suivre le design system Socle (Flat Round Design) — `/Volumes/SKYRIM/TOOLS/DESIGN/Socle/`.

## 1. Vue d'ensemble (Workspace Cargo + Tauri v2)

```text
mVECTOR/
├── Cargo.toml                 # Workspace Rust
├── crates/
│   ├── mvector-core/          # Pipeline image + moteurs de vectorisation + exports (100 % Rust)
│   │   ├── io/                # Décodage multi-formats (PNG, JPG, WebP, TIFF, AVIF, HEIC, PSD, BMP, GIF, ICO, TGA, PDF)
│   │   ├── preprocess/        # Débruitage bilatéral préservant les arêtes, anti-artefacts JPEG, redimensionnement
│   │   ├── segment/           # Isolation sans IA : CIELAB ΔE (logos/aplats), MSER + Sauvola (texte), Baguette magique
│   │   ├── vectorize/
│   │   │   ├── deepcurve.rs   # Moteur maison Pro : quantification CIELAB → graphe planaire sans interstices → primitives + Bézier cubiques
│   │   │   ├── vtracer.rs     # Moteur VTracer (splines couleur, empilé / découpé)
│   │   │   └── potrace.rs     # Moteur N&B / monocouche + squelettisation Trait central (Centerline)
│   │   └── export/            # SVG optimisé (groupes, précision, viewBox), PDF vectoriel, EPS, DXF
│   ├── mvector-ai/            # Inférence ONNX locale via `ort` (CoreML/Metal sur Mac, DirectML/CUDA sur Windows)
│   │   ├── manager.rs         # Téléchargement vérifié (SHA-256), cache local, état des modèles
│   │   ├── birefnet.rs        # Suppression d'arrière-plan haute précision (BiRefNet FP16)
│   │   ├── rmbg.rs            # Détourage rapide (RMBG-2.0)
│   │   └── sam2.rs            # Isolation d'élément par points positifs/négatifs ou rectangle (SAM 2.1 Tiny)
│   └── mvector-cli/           # CLI optionnel pour tests, benchmarks et automatisation
├── src-tauri/                 # Application bureau Tauri v2 (macOS & Windows)
│   ├── commands.rs            # Commandes IPC asynchrones, progression temps réel, traitement par lot (rayon)
│   ├── state.rs               # Cache d'images en mémoire, annulation de tâches, historique Annuler/Rétablir
│   └── updater.rs             # Mise à jour automatique via GitHub Releases signées
└── ui/                        # Interface Flat Round Design (HTML/CSS/TypeScript, copie conforme de la maquette)
    ├── tokens.css             # Tokens Socle Flat Round (sombre commun + clair sable)
    ├── i18n/                  # Traductions complètes : fr.json, en.json, es.json, it.json
    ├── canvas/                # Canevas matériel : zoom/pan, recadrage, lasso, clics SAM, rideau Avant/Après, fil de fer
    └── screens/               # Accueil, Studio, File par lot, Feuille Export, Réglages & Modèles IA, À propos
```

## 2. Pipeline de traitement (flux de données)

```text
Entrée bitmap (fichier / lot / presse-papiers)
  │
  ▼
[1. Décodage mvector-core::io]
  → ImageRGBA8 (mémoire partagée, profil ICC converti en sRGB)
  │
  ▼
[2. Portée & Recadrage]
  → Image entière | Rectangle (crop) | Polygone / Lasso
  │
  ▼
[3. Détourage / Isolation (optionnel, combinable)]
  ├─ BiRefNet Pro (ONNX)       → masque alpha doux + raffinement des bords
  ├─ RMBG-2.0 (ONNX)           → masque alpha rapide (lot)
  ├─ SAM 2.1 (ONNX)            → masque d'objet guidé par points +/- et cadre
  ├─ Isolation Texte (MSER)    → masque binaire adaptatif (Sauvola) filtré par géométrie de glyphes
  └─ Isolation Logo (CIELAB)   → séparation du fond par distance perceptuelle ΔE + composantes connexes
  │
  ▼
[4. Pré-traitement]
  → Débruitage bilatéral préservant les contours + suppression micro-taches (< seuil px²)
  │
  ▼
[5. Vectorisation (au choix)]
  ├─ DeepCurve Pro (recommandé)
  │   1. Quantification couleur perceptuelle CIELAB (K-Means++ / médiane-cut, palette verrouillable)
  │   2. Extraction du graphe topologique planaire (arêtes partagées entre régions → zéro interstice)
  │   3. Détection des coins vifs (courbure locale) et primitives exactes (segments, cercles, arcs)
  │   4. Ajustement de courbes de Bézier cubiques (Schneider / moindres carrés sous-pixel)
  ├─ VTracer Spline (empilé ou découpé, rapide sur illustrations denses)
  └─ Potrace / Centerline (monocouche N&B ou axe médian Zhang-Suen pour trait central CNC/gravure)
  │
  ▼
[6. Post-traitement & Export]
  → Simplification colinéaire, regroupement par couleur/élément, écriture SVG / PDF / EPS / DXF
```

## 3. Choix techniques clés

- **Zéro interstice (DeepCurve Pro)** : au lieu de tracer chaque couleur indépendamment (ce qui crée des fentes blanches entre formes adjacentes), le moteur construit un graphe d'arêtes partagées entre paires de régions `(A, B)`, ajuste chaque arête une seule fois, puis reconstruit les contours fermés dans le bon sens. Les courbes de deux formes voisines coïncident au niveau mathématique exact.
- **Performance Mac / Windows** :
  - Parallélisme CPU multi-cœur via `rayon` (quantification, ajustement des arêtes, traitement par lot).
  - Accélération GPU/NPU via `ort` : **CoreML** (Apple Silicon) sur macOS, **DirectML** (GPU universel) ou **CUDA** sur Windows, avec repli CPU automatique.
  - Prévisualisation rapide : sur les grandes images (> 2000 px), l'aperçu interactif dans le studio calcule d'abord à résolution de travail puis raffine à pleine résolution en tâche de fond annulable.
- **Compatibilité & distribution** :
  - **macOS** : binaire `.app` universel (`aarch64-apple-darwin` + `x86_64-apple-darwin`), édition `.dev` séparée pour les essais, signature Developer ID (`sign_app.sh`), installation dans `~/Applications/Applications Personnelles`, notarisation sur accord (`release.sh`).
  - **Windows** : build natif `x86_64-pc-windows-msvc` (installateur `.msi` / `.exe` NSIS via Tauri), WebView2 intégré à Windows 10/11.
- **Internationalisation** : `fr` (source), `en`, `es`, `it`, détection automatique de la langue système, aucun texte visible écrit en dur.
