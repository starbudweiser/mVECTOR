# mVECTOR — Documentation technique

Version 1.0.0 · Workspace Cargo (Rust 2024) + Tauri v2 · macOS & Windows.

## 1. Architecture du workspace

```text
mVECTOR/
├── Cargo.toml                         # Workspace Rust (3 membres)
├── crates/
│   ├── mvector-core/                  # Moteur 100 % Rust (sans dépendance UI)
│   │   ├── src/io.rs                  # Décodage multi-formats + aperçu PNG
│   │   ├── src/color.rs               # Conversions sRGB <-> CIELAB D65 et ΔE
│   │   ├── src/preprocess.rs          # Crop, lasso, Lanczos3+Unsharp, bilatéral
│   │   ├── src/segment.rs             # Fond auto, Logo CIELAB, Sauvola, Baguette, K-Means++
│   │   ├── src/analyze.rs             # Classifieur automatique (6 profils)
│   │   ├── src/vectorize/
│   │   │   ├── deepcurve.rs           # Graphe planaire sans interstices + Schneider NR
│   │   │   ├── vtracer_engine.rs      # VTracer Spline + fusion perceptuelle CIELAB
│   │   │   └── potrace_centerline.rs  # Potrace N&B (Otsu) + Zhang-Suen Centerline
│   │   ├── src/export/mod.rs          # Exporteurs natifs SVG, PDF 1.7, EPS 3.0, DXF
│   │   └── tests/                     # auto_benchmark.rs (20 cas) & real_world_bench.rs (12 cas)
│   └── mvector-ai/                    # Gestionnaire ONNX local + Redessin IA Gemini
│       ├── src/lib.rs                 # Catalogue, cache, téléchargement streaming, inférence ONNX Runtime (CPU)
│       └── src/redraw.rs              # Client REST v1beta Gemini Interactions (Nano Banana)
├── src-tauri/                         # Hôte bureau Tauri v2
│   ├── src/lib.rs                     # Commandes IPC async, progression temps réel, lot Rayon
│   ├── tauri.conf.json                # Identifiant production fr.stephan.mvector
│   └── tauri.dev.conf.json            # Édition isolée fr.stephan.mvector.dev
└── ui/                                # Interface Flat Round Design · Pastel (4 langues)
    ├── index.html
    ├── tokens.css                     # Sombre pastel (#131316) et Clair sable (#ece3d0)
    ├── i18n.js                        # 143 clés complètes × 4 langues (fr, en, es, it)
    └── app.js                         # Canevas Retina, zoom pointeur, panoramique, undo/redo, IPC
```

## 2. Pipeline de traitement (`mvector-core`)

### 2.1 Décodage (`io.rs`)

- Formats natifs Rust via `image` 0.25 (`PNG`, `JPEG`, `WebP`, `TIFF`, `BMP`, `GIF`, `ICO`, `TGA`, `QOI`, `PNM`, `EXR`) et `psd` 0.3 (fichiers Photoshop).
- Sur macOS, repli automatique via `sips` pour `HEIC`, `HEIF`, `AVIF`, `JP2` et `PDF`.
- Aperçu envoyé à la Webview encodé en PNG base64 jusqu'à `2400 px` sur le grand côté.

### 2.2 Analyse automatique (`analyze.rs`)

Échantillonnage régulier (jusqu'à `320 px` sur le grand côté, < 10 ms) calculant en espace CIELAB :
- ratio de pixels transparents (`alpha < 128`) ;
- uniformité du périmètre (`border_std` en ΔE) ;
- nombre de couleurs perceptuelles distinctes après clustering `ΔE >= 20` (élimine les nuances d'anti-aliasing) ;
- chromatisme mesuré sur le premier plan seul (`chroma_fg_ratio`) ;
- finesse des traits (`thin_stroke_ratio`, proportion de pixels de premier plan adjacents au fond) ;
- niveau de gradient doux / bruit (`gradient_ratio`) et basse résolution (`min(w, h) < 360 px`).

Ces métriques sélectionnent l'un des six profils (`TransparentGraphic`, `LineArt`, `Typography`, `FlatLogo`, `Illustration`, `PhotoSubject`) et produisent un `VectorizeOptions` complet.

### 2.3 Pré-traitement et isolation (`preprocess.rs`, `segment.rs`)

- **Sur-échantillonnage automatique** : pour `DeepCurve` et `Potrace`, toute zone recadrée sous `220 px` est agrandie `4×` (et `2×` sous `440 px`) par `Lanczos3` suivi d'un masque flou léger (`unsharpen(1.0, 4)`). `min_speckle_area` est mis à l'échelle par `scale²` et `curve_tolerance` par `scale`, puis les coordonnées vectorielles finales sont divisées par `scale`.
- **Sauvola adaptatif** (`isolate_text_sauvola`) : calcul $O(N)$ par images intégrales (somme et somme des carrés) avec rayon adaptatif `clamp(min(w,h)/24, 7, 25)` et `k = 0.28`. Gère automatiquement les fonds sombres et les papiers jaunis/tachés.
- **Quantification CIELAB K-Means++** (`extract_palette_cielab`) : initialisation déterministe *farthest-first*, 10 itérations, puis fusion perceptuelle des centres à `ΔE < 11`.
- **Filtre bilatéral parallèle** (`rayon`) : lissage préservant les contours avant traçage sur les sources bruitées.

### 2.4 Moteurs de vectorisation

1. **DeepCurve Pro (`deepcurve.rs`)** :
   - Despeckle topologique absorbant les composantes connexes `< min_speckle_area` dans leur voisin majoritaire.
   - Construction d'un graphe planaire d'arêtes dirigées `(left_label, right_label)` sur la grille `(W+1) × (H+1)`.
   - Chaque chaîne frontière entre deux régions `(A, B)` est ajustée une seule fois dans un sens canonique et inversée exactement pour la région voisine (garantie mathématique zéro interstice).
   - Lissage itératif borné (`6` passes, déplacement maximal `±0,52 px`), détection multi-échelle des coins vifs (fenêtre `k = 3`, suppression des non-minima locaux), puis ajustement de courbes de Bézier cubiques par Philip Schneider avec `4` itérations de reparamétrisation Newton-Raphson et tangentes $G^1$ continues.
2. **VTracer Spline (`vtracer_engine.rs`)** :
   - Encapsule `vtracer` 0.6 (`PathSimplifyMode::Spline`, `Cutout` ou `Stacked`), parse les chemins dans `VectorDocument` en préservant l'offset exact, puis applique une fusion perceptuelle CIELAB (`ΔE < 8..22` selon `max_colors`) pour éliminer les centaines de micro-nuances.
3. **Potrace N&B et Trait central (`potrace_centerline.rs`)** :
   - Binarisation automatique d'Otsu (ou alpha existant), traçage exact des contours binaires + fitting Bézier Schneider.
   - Mode **Trait central** : amincissement itératif de Zhang-Suen à 1 pixel d'épaisseur puis extraction des chaînes 8-connexes en courbes ouvertes.

### 2.5 Exports vectoriels (`export/mod.rs`)

- **SVG** : `<g id="layer-N">` par couleur, fusion en `<path fill-rule="evenodd">` pour les contre-formes propres, précision décimale configurable (`1..3`), unités `px`/`mm`/`pt`.
- **PDF 1.7** : écrivain binaire natif sans dépendance externe (opérateurs `rg`/`RG`, `m`, `l`, `c`, `h`, `f*`/`S`, inversion axe Y, table `xref` exacte).
- **EPS 3.0** : PostScript vectoriel (`%%BoundingBox`, `setrgbcolor`, `moveto`, `lineto`, `curveto`, `eofill`).
- **DXF R12** : entités `POLYLINE` / `VERTEX` / `SEQEND` par calque de couleur, cubiques échantillonnées avec inversion Y.

## 3. Redessin IA et modèles locaux (`mvector-ai`)

- **Catalogue ONNX local** (`dirs::data_local_dir()/mVECTOR/models`) : `BiRefNet Pro (FP16)` (467 Mo), `SAM 2.1 Tiny` (74 Mo, 4 fichiers), `RMBG-1.4 Quantifié` (44 Mo, dépôt public Hugging Face).
- **Redessin IA Haute Définition (`redraw.rs`)** : appel REST direct vers `POST https://generativelanguage.googleapis.com/v1beta/interactions` (modèles `gemini-nano-banana-2.1`, `gemini-3-pro-image`, `gemini-3.1-flash-lite-image`, `response_modalities: ["image"]`, `image_size: "1K" | "2K"`). Clé lue depuis les réglages locaux ou `GEMINI_API_KEY`.

## 4. Commandes IPC Tauri v2 (`src-tauri/src/lib.rs`)

| Commande | Rôle |
| --- | --- |
| `load_image_path` / `load_image_bytes` | Décodage async (`spawn_blocking`), analyse auto, émission `process-progress` |
| `vectorize_current` | Exécution async du pipeline, retourne SVG responsive, fil de fer, stats et palette |
| `analyze_current` | Ré-analyse auto de l'image entière ou d'une zone recadrée |
| `ai_redraw_current` / `restore_original_image` | Redessin HD Gemini sur la zone + restauration instantanée de l'original |
| `pick_color_at` | Échantillonnage RGBA exact pour la pipette |
| `export_current` / `get_export_svg` | Écriture disque SVG/PDF/EPS/DXF ou copie presse-papiers |
| `run_batch` | Traitement parallèle `rayon` avec événements `batch-progress` |
| `get_ai_status` / `download_ai_model` / `remove_ai_model` | Gestion des poids ONNX locaux |
| `check_github_update` / `get_app_info` | Vérification GitHub Releases (`starbudweiser/mVECTOR`) et métadonnées |

## 5. Tests, compilation et distribution

### Tests automatisés

```bash
cargo test --workspace                                          # Tests unitaires (CIELAB, 4 moteurs, 4 exports)
cargo test -p mvector-core --test auto_benchmark -- --nocapture # 20 scénarios de qualités variées (20/20 = 100 %)
cargo test --release -p mvector-core --test real_world_bench -- --nocapture # 12 images réelles du web
```

### Build macOS et Windows

- **macOS (développement isolé)** : `./build_dev.sh` → `dist/mVECTOR Dev.app` (`fr.stephan.mvector.dev`, signé Developer ID).
- **macOS (local production)** : `./build.sh` → signé Developer ID et installé dans `~/Applications/Applications Personnelles/mVECTOR.app`.
- **macOS (notarisation Apple)** : `./release.sh` → soumission notarisation Apple, agrafage du ticket et archive `.zip`.
- **Windows** : `cargo build -p mvector-app --release` (ou `cargo tauri build` pour générer les installeurs `.msi` et `.exe` NSIS avec WebView2 natif).
