# mVECTOR — User Guide

Version 1.0.0 · macOS and Windows · Part of the DESKTOP MAC TOOLKIT.

## 1. Overview

mVECTOR converts bitmap images into clean vector files (`SVG`, `PDF`, `EPS`, `DXF`). Vectorization, matting, and export run locally on your machine. Original files are never modified.

### Supported input formats

`PNG`, `JPEG`, `WebP`, `TIFF`, `BMP`, `GIF`, `ICO`, `TGA`, `QOI`, `PSD` (Photoshop), plus `HEIC`, `AVIF`, and `PDF` on macOS. You can also paste an image directly from the clipboard (`⌘V` on macOS, `Ctrl+V` on Windows).

### Export formats

| Format | Primary use | Details |
| --- | --- | --- |
| `SVG` | Web, Illustrator, Figma, Inkscape | `<g>` groups per color, 1 to 3 decimal places, `px`, `mm`, or `pt` units, responsive `viewBox` |
| `PDF` | Print and prepress | Native PDF 1.7 vector file with exact cubic Bézier curves |
| `EPS` | Legacy DTP and screen printing | Encapsulated PostScript 3.0 |
| `DXF` | CAD, laser cutting, engraving, CNC | Separate color layers (`COLOR_0`, `COLOR_1`…), high-precision polylines |

## 2. Quick start

1. Launch **mVECTOR**.
2. Drag and drop an image anywhere in the window, click **Open images…**, or paste from the clipboard (`⌘V` / `Ctrl+V`).
3. A progress bar tracks decoding and analysis (`0%` to `100%`).
4. Once open in the Studio, **Automatic Mode** analyzes the image, picks the best engine and settings, and traces it immediately.
5. Inspect the result with the **Before / After** slider, then click **Export**.

Dropping multiple images adds them to the **Batch processing** queue automatically.

## 3. Studio navigation

### View modes (top bar)

- **Before / After**: draggable split curtain comparing the source bitmap and vector output.
- **Vector**: vector output alone on a transparency checkerboard.
- **Wireframe**: thin path outlines to inspect curve smoothness.
- **Source**: original bitmap image.

### Zoom and pan

- **Mouse wheel**: zooms directly on the pixel under the cursor (`15%` to `1600%`) with crisp Retina vector rendering.
- **Spacebar + drag**, **Hand tool** (`H`), or **middle-click drag**: pans across the zoomed canvas.
- **`1:1` button**: resets the view to fit the window.
- **Undo / Redo**: `⌘Z` / `⇧⌘Z` on macOS (`Ctrl+Z` / `Ctrl+Y` on Windows), or the toolbar buttons (40 history states).

### Left toolbar

- **Hand**: pan the canvas.
- **Crop region**: drag a rectangle around a specific area. Releasing the mouse triggers Automatic Mode on that region. Press `Esc` or click without dragging to return to the full image.
- **Freehand lasso**: draw a polygon around an irregular shape.
- **Click isolation (SAM 2.1)**: click the object to keep (left-click `+`, right-click `−`).
- **Color magic wand**: selects a contiguous color region in perceptual CIELAB space.
- **Eyedropper**: displays the exact hex color of the clicked pixel.
- **Text (Sauvola)**: enables adaptive local thresholding for typography and lettering.

## 4. Automatic Mode

When you load an image or crop a region, mVECTOR measures transparency, background uniformity, perceptual color count (ignoring anti-aliasing shades), stroke thickness, and noise. It selects one of six profiles:

| Profile | Typical inputs | Applied strategy |
| --- | --- | --- |
| Transparent graphic | Cutout PNG or PSD | Preserves alpha, DeepCurve Pro or VTracer depending on color count |
| Line art | Sketch, woodcut engraving, blueprint | Adaptive Sauvola thresholding + Potrace B&W |
| Typography / Text logo | Calligraphy, monochrome or bicolor lettering | Anti-halo Sauvola + cutout VTracer Spline + CIELAB color merge |
| Flat color logo | Crest, icon, brand mark | CIELAB matting + gapless DeepCurve Pro (with bilateral denoise if noisy) |
| Color illustration | Poster, comic, rich artwork | Stacked VTracer Spline + micro-shade merging |
| Photo / Textured surface | Product, garment, photograph | Color VTracer + AI HD Redraw suggestion when isolating a logo |

Click **Auto Optimize** at any time to re-run analysis on the full image or current crop.

## 5. AI High-Def Redraw (Gemini Image)

When a logo or text is small, blurry, or photographed on fabric or packaging, pixel matting cannot invent missing detail. **AI High-Def Redraw** reconstructs the cropped area flat at 2K on pure white before vectorizing.

1. Enter your Gemini API key in **Settings > AI Models** (or set `GEMINI_API_KEY`). No request is sent without clicking the button.
2. Select the model (`Nano Banana 2.1` default, `Nano Banana Pro`, or `Nano Banana 2 Lite`) and resolution (`2K` or `1K`).
3. Crop the target area, pick **Logo / Emblem**, **Text / Type**, or **Illustration**, and add an optional note.
4. Click **Redraw in HD (AI)**. mVECTOR rebuilds the artwork flat, runs Automatic Mode, and traces it.
5. Click **Original** to restore the source photo and process another area.

## 6. Vectorization engines and manual controls

- **DeepCurve Pro**: native planar graph with shared edges (zero gaps between adjacent colors), bounded sub-pixel smoothing, and cubic Bézier fitting (Schneider with Newton-Raphson). Automatic 4× Lanczos upscaling for cropped regions under 440 px.
- **VTracer Spline**: smooth spline curves for calligraphy, complex illustrations, and rich color art, with CIELAB perceptual color merging.
- **Potrace B&W**: crisp monochrome silhouettes for black logos, engravings, and stamps.
- **Centerline (CNC)**: Zhang-Suen medial-axis thinning for line drawings, engraving, and laser cutting.

## 7. Batch processing, settings, and support

- **Batch processing**: queue multiple files, pick an output folder, and click **Vectorize all** (parallel multi-core execution; original files are never modified).
- **Themes**: `Pastel dark` (default), `Light (sand)`, or `Auto`.
- **Languages**: French, English, Spanish, Italian.
- **Local ONNX models**: on-demand download of `BiRefNet Pro`, `SAM 2.1 Tiny`, and `RMBG-1.4 Quantized` (CoreML on macOS, DirectML on Windows).
- **Support**: MIT License. Support the project at https://github.com/sponsors/starbudweiser.
