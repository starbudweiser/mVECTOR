# mVECTOR — Guía de usuario

Versión 1.0.0 · macOS y Windows · Parte de DESKTOP MAC TOOLKIT.

## 1. Descripción general

mVECTOR convierte imágenes de mapa de bits en archivos vectoriales limpios (`SVG`, `PDF`, `EPS`, `DXF`). La vectorización, el recorte y la exportación se ejecutan localmente en su equipo. Ningún archivo original se modifica.

### Formatos de entrada compatibles

`PNG`, `JPEG`, `WebP`, `TIFF`, `BMP`, `GIF`, `ICO`, `TGA`, `QOI`, `PSD` (Photoshop), además de `HEIC`, `AVIF` y `PDF` en macOS. También puede pegar imágenes desde el portapapeles (`⌘V` en macOS, `Ctrl+V` en Windows).

### Formatos de exportación

| Formato | Uso principal | Detalles |
| --- | --- | --- |
| `SVG` | Web, Illustrator, Figma, Inkscape | Grupos `<g>` por color, precisión de 1 a 3 decimales, unidades `px`, `mm` o `pt`, `viewBox` adaptable |
| `PDF` | Impresión y preimpresión | PDF 1.7 vectorial nativo con curvas Bézier cúbicas exactas |
| `EPS` | Autoedición clásica y serigrafía | PostScript Encapsulado 3.0 |
| `DXF` | CAD, corte láser, grabado y CNC | Capas separadas por color (`COLOR_0`, `COLOR_1`…), polilíneas de alta precisión |

## 2. Primeros pasos

1. Abra **mVECTOR**.
2. Arrastre y suelte una imagen en cualquier zona de la ventana, pulse **Abrir imágenes…** o pegue con `⌘V` / `Ctrl+V`.
3. Una barra de progreso muestra el avance (`0 %` a `100 %`).
4. En el Estudio, el **Modo Automático** analiza la imagen, elige el motor y los parámetros adecuados y genera el vector.
5. Compare con la cortina **Antes / Después** y pulse **Exportar**.

Si suelta varias imágenes a la vez, se añaden a la cola de **Proceso por lotes**.

## 3. Navegación en el Estudio

- **Modos de vista**: `Antes / Después`, `Vector`, `Alambre` (trazados solos) y `Origen`.
- **Zoom**: la rueda del ratón acerca o aleja exactamente sobre el píxel bajo el puntero (`15 %` a `1600 %`) con nitidez Retina.
- **Desplazamiento**: mantenga **Barra espaciadora + arrastrar**, use la **herramienta Mano** (`H`) o el botón central del ratón.
- **Deshacer / Rehacer**: `⌘Z` / `⇧⌘Z` en macOS (`Ctrl+Z` / `Ctrl+Y` en Windows), hasta 40 pasos.
- **Herramientas izquierdas**: Mano, Recorte rectangular (`Esc` para limpiar), Lazo libre, Aislamiento por clic (`SAM 2.1`), Varita mágica CIELAB, Cuentagotas y Texto (`Sauvola`).

## 4. Modo Automático

Al abrir una imagen o recortar una zona, mVECTOR mide transparencia, uniformidad del fondo, número real de colores perceptuales, grosor de trazos y ruido, y selecciona uno de seis perfiles:

| Perfil | Casos típicos | Estrategia aplicada |
| --- | --- | --- |
| Gráfico transparente | PNG o PSD recortado | Conserva transparencia, DeepCurve Pro o VTracer |
| Dibujo lineal | Boceto, grabado, plano | Umbral adaptativo Sauvola + Potrace B/N |
| Tipografía / Logo texto | Caligrafía, letras en fondo plano | Sauvola sin halos + VTracer Spline recortado + fusión CIELAB |
| Logo en colores planos | Escudo, icono, marca | Recorte CIELAB + DeepCurve Pro sin huecos |
| Ilustración a color | Cartel, cómic, dibujo rico | VTracer Spline apilado + fusión de microtonos |
| Foto / Soporte texturizado | Producto, prenda, fotografía | VTracer color + sugerencia de Redibujo IA HD |

## 5. Redibujo IA Alta Definición (Gemini Image)

Para logotipos o textos pequeños, borrosos o fotografiados sobre tela, **Redibujo IA Alta Definición** reconstruye la zona en plano a 2K sobre blanco puro antes de vectorizar.

1. Introduzca su clave API en **Ajustes > Modelos IA** (o `GEMINI_API_KEY`). No se envía ninguna petición sin su clic.
2. Elija el modelo (`Nano Banana 2.1`, `Nano Banana Pro` o `Nano Banana 2 Lite`) y la resolución (`2K` o `1K`).
3. Recorte la zona, elija **Logo / Emblema**, **Texto / Tipo** o **Ilustración** y pulse **Redibujar en HD (IA)**.
4. Pulse **Original** para volver a la fotografía inicial y procesar otra zona.

## 6. Motores, lotes y soporte

- **DeepCurve Pro**: grafo planar de aristas compartidas sin huecos, suavizado subpíxel acotado y Bézier cúbicas (Schneider con Newton-Raphson), con reescalado Lanczos 4× automático bajo 440 px.
- **VTracer Spline**: curvas spline fluidas con fusión perceptual CIELAB.
- **Potrace B/N** y **Línea central (CNC)**: siluetas monocromas y eje medio (Zhang-Suen) para grabado y láser.
- **Lotes**: procesamiento paralelo en todos los núcleos hacia una carpeta de salida sin alterar los originales.
- **Temas e idiomas**: `Oscuro pastel`, `Claro (arena)`, `Auto`; francés, inglés, español e italiano.
- **Soporte**: Licencia MIT. Apoye el proyecto en https://github.com/sponsors/starbudweiser.
