# mVECTOR — Guida utente

Versione 1.0.0 · macOS e Windows · Parte di DESKTOP MAC TOOLKIT.

## 1. Panoramica

mVECTOR converte immagini bitmap in file vettoriali puliti (`SVG`, `PDF`, `EPS`, `DXF`). Vettorializzazione, scontorno ed esportazione avvengono in locale sul computer. Nessun file originale viene modificato.

### Formati di ingresso supportati

`PNG`, `JPEG`, `WebP`, `TIFF`, `BMP`, `GIF`, `ICO`, `TGA`, `QOI`, `PSD` (Photoshop), oltre a `HEIC`, `AVIF` e `PDF` su macOS. È possibile incollare un'immagine dagli appunti (`⌘V` su macOS, `Ctrl+V` su Windows).

### Formati di esportazione

| Formato | Uso principale | Dettagli |
| --- | --- | --- |
| `SVG` | Web, Illustrator, Figma, Inkscape | Gruppi `<g>` per colore, precisione 1–3 decimali, unità `px`, `mm` o `pt`, `viewBox` adattivo |
| `PDF` | Stampa e prestampa | PDF 1.7 vettoriale nativo con curve di Bézier cubiche esatte |
| `EPS` | Impaginazione classica e serigrafia | Encapsulated PostScript 3.0 |
| `DXF` | CAD, taglio laser, incisione e CNC | Livelli separati per colore (`COLOR_0`, `COLOR_1`…), polilinee ad alta precisione |

## 2. Primi passi

1. Avviate **mVECTOR**.
2. Trascinate un'immagine nella finestra, fate clic su **Apri immagini…** oppure incollate con `⌘V` / `Ctrl+V`.
3. Una barra di avanzamento indica lo stato (`0%` – `100%`).
4. Nello Studio, la **Modalità Automatica** analizza il documento, imposta motore e parametri e avvia il tracciamento.
5. Confrontate con la tendina **Prima / Dopo** e fate clic su **Esporta**.

Trascinando più immagini insieme, vengono aggiunte alla coda di **Elaborazione in lotto**.

## 3. Navigazione nello Studio

- **Modalità di vista**: `Prima / Dopo`, `Vettore`, `Filo di ferro` e `Sorgente`.
- **Zoom**: la rotellina del mouse ingrandisce direttamente sul pixel sotto il puntatore (`15%` – `1600%`) con nitidezza Retina.
- **Spostamento**: tenete premuta la **Barra spaziatrice + trascina**, usate lo **strumento Mano** (`H`) o il tasto centrale del mouse.
- **Annulla / Ripristina**: `⌘Z` / `⇧⌘Z` su macOS (`Ctrl+Z` / `Ctrl+Y` su Windows), fino a 40 passaggi.
- **Strumenti a sinistra**: Mano, Ritaglio rettangolare (`Esc` per azzerare), Lazo libero, Isolamento con clic (`SAM 2.1`), Bacchetta magica CIELAB, Contagocce e Testo (`Sauvola`).

## 4. Modalità Automatica

All'apertura o dopo un ritaglio, mVECTOR misura trasparenza, uniformità dello sfondo, numero reale di colori percettivi, spessore dei tratti e rumore, scegliendo tra sei profili:

| Profilo | Casi tipici | Strategia applicata |
| --- | --- | --- |
| Grafica trasparente | PNG o PSD già scontornato | Trasparenza preservata, DeepCurve Pro o VTracer |
| Disegno al tratto | Schizzo, incisione, pianta | Soglia adattiva Sauvola + Potrace B/N |
| Tipografia / Logo testo | Calligrafia, scritte su fondo uniforme | Sauvola anti-aloni + VTracer Spline ritagliato + fusione CIELAB |
| Logo a tinte piatte | Stemma, icona, marchio | Scontorno CIELAB + DeepCurve Pro senza fessure |
| Illustrazione a colori | Manifesto, fumetto, disegno ricco | VTracer Spline impilato + fusione micro-sfumature |
| Foto / Supporto materico | Prodotto, tessuto, fotografia | VTracer colore + suggerimento Ridisegno IA HD |

## 5. Ridisegno IA Alta Definizione (Gemini Image)

Per loghi o testi piccoli, sfocati o fotografati su tessuto, **Ridisegno IA Alta Definizione** ricostruisce l'area in piano a 2K su bianco puro prima della vettorializzazione.

1. Inserite la chiave API Gemini in **Impostazioni > Modelli IA** (oppure `GEMINI_API_KEY`). Nessuna richiesta viene inviata senza il vostro clic.
2. Scegliete modello (`Nano Banana 2.1`, `Nano Banana Pro` o `Nano Banana 2 Lite`) e risoluzione (`2K` o `1K`).
3. Ritagliate l'area, scegliete **Logo / Stemma**, **Testo / Tipo** o **Illustrazione** e fate clic su **Ridisegna in HD (IA)**.
4. Fate clic su **Originale** per tornare alla foto sorgente e trattare un'altra area.

## 6. Motori, lotti e supporto

- **DeepCurve Pro**: grafo planare a spigoli condivisi senza fessure, levigatura sub-pixel vincolata e curve di Bézier cubiche (Schneider con Newton-Raphson), con sovracampionamento Lanczos 4× automatico sotto 440 px.
- **VTracer Spline**: curve spline fluide con fusione percettiva CIELAB.
- **Potrace B/N** e **Linea centrale (CNC)**: sagome monocromatiche e asse mediano (Zhang-Suen) per incisione e laser.
- **Lotti**: elaborazione parallela multi-core verso una cartella di uscita senza toccare gli originali.
- **Temi e lingue**: `Scuro pastello`, `Chiaro (sabbia)`, `Auto`; francese, inglese, spagnolo e italiano.
- **Supporto**: Licenza MIT. Sostenete il progetto su https://github.com/sponsors/starbudweiser.
