# mVECTOR — Guide utilisateur

Version 1.0.0 · macOS et Windows · Fait partie du DESKTOP MAC TOOLKIT.

## 1. Présentation

mVECTOR convertit des images bitmap en fichiers vectoriels propres (`SVG`, `PDF`, `EPS`, `DXF`). Le traitement de vectorisation, de détourage et d'export s'exécute localement sur votre machine. Aucun fichier d'origine n'est modifié.

### Formats acceptés en entrée

`PNG`, `JPEG`, `WebP`, `TIFF`, `BMP`, `GIF`, `ICO`, `TGA`, `QOI`, `PSD` (Photoshop), ainsi que `HEIC`, `AVIF` et `PDF` sur macOS. Vous pouvez aussi coller une image directement depuis le presse-papiers (`⌘V` sur macOS, `Ctrl+V` sur Windows).

### Formats d'export

| Format | Usage principal | Particularités |
| --- | --- | --- |
| `SVG` | Web, Illustrator, Figma, Inkscape | Groupes `<g>` par couleur, précision décimale 1 à 3 chiffres, unités `px`, `mm` ou `pt`, `viewBox` responsive |
| `PDF` | Impression et prépresse | Document PDF 1.7 vectoriel natif avec courbes de Bézier exactes |
| `EPS` | PAO ancienne génération et sérigraphie | PostScript Encapsulé 3.0 |
| `DXF` | CAO, découpe laser, gravure et CNC | Calques séparés par couleur (`COLOR_0`, `COLOR_1`…), polylignes haute précision |

## 2. Premiers pas

1. Ouvrez **mVECTOR**.
2. Glissez-déposez une image n'importe où dans la fenêtre, cliquez sur **Ouvrir des images…**, ou collez une capture avec `⌘V` / `Ctrl+V`.
3. Une barre de progression affiche les étapes d'importation (`0 %` à `100 %`).
4. Dès l'ouverture dans le Studio, le **Mode Automatique** analyse l'image, choisit le moteur et les réglages adaptés, puis lance la vectorisation.
5. Comparez le résultat avec le rideau **Avant / Après**, puis cliquez sur **Exporter**.

Si vous déposez plusieurs images à la fois, mVECTOR les place automatiquement dans la **File de traitement par lot**.

## 3. Navigation dans le Studio

### Modes d'affichage (barre supérieure)

- **Avant / Après** : rideau vertical glissant entre le bitmap source et le résultat vectoriel.
- **Vecteur** : aperçu vectoriel seul sur damier de transparence.
- **Fil de fer** : tracés seuls en contour fin pour inspecter la propreté des courbes.
- **Source** : image bitmap d'origine.

### Zoom et déplacement

- **Roulette de la souris** : zoome directement sur le pixel situé sous le pointeur (`15 %` à `1600 %`), avec rendu vectoriel Retina net à chaque niveau.
- **Barre Espace + glisser**, **outil Main** (`H`) ou **clic molette** : déplace librement la vue zoomée.
- **Bouton `1:1`** : recadre l'image entière dans la fenêtre.
- **Annuler / Rétablir** : `⌘Z` / `⇧⌘Z` sur macOS (`Ctrl+Z` / `Ctrl+Y` sur Windows), ou les boutons dédiés dans la barre supérieure (40 états mémorisés).

### Barre d'outils gauche

- **Main** : panoramique sur le canevas.
- **Recadrage rectangulaire** : tracez un cadre sur une zone précise de l'image. Dès que vous relâchez la souris, le Mode Automatique ré-analyse la zone et relance la vectorisation. Appuyez sur `Échap` ou cliquez sans glisser pour revenir à l'image entière.
- **Lasso libre** : tracez un polygone autour d'un élément irrégulier.
- **Isolation par clic (SAM 2.1)** : cliquez sur l'objet à conserver (clic gauche `+`, clic droit `−`).
- **Baguette magique couleur** : sélectionne une zone connexe de couleur similaire en espace perceptuel CIELAB.
- **Pipette** : affiche le code hexadécimal exact du pixel cliqué.
- **Texte (Sauvola)** : active directement le détourage adaptatif pour typographie et lettrage.

## 4. Mode Automatique

À l'ouverture d'une image ou après un recadrage, mVECTOR mesure la transparence, l'uniformité du fond, le nombre de couleurs perceptuelles réelles (sans compter les nuances d'anti-aliasing), la finesse des traits et le niveau de bruit. Il classe le document parmi six profils :

| Profil détecté | Cas typiques | Stratégie appliquée |
| --- | --- | --- |
| Graphisme transparent | PNG ou PSD déjà détouré | Conservation de la transparence, DeepCurve Pro ou VTracer selon la richesse couleur |
| Dessin au trait | Esquisse, gravure ancienne, plan | Seuillage adaptatif Sauvola + Potrace N&B |
| Typographie / Logo texte | Calligraphie, lettrage mono ou bicolore sur fond uni | Détourage Sauvola anti-halos + VTracer Spline découpé + fusion couleurs CIELAB |
| Logo en aplats | Blason, icône, identité visuelle | Détourage CIELAB + DeepCurve Pro sans interstices (et filtrage bilatéral si bruité) |
| Illustration couleur | Affiche, BD, dessin riche | VTracer Spline empilé + fusion des micro-nuances |
| Photo / Support texturé | Produit, vêtement, scène photo | VTracer couleur + suggestion de Redessin IA HD si vous isolez un logo |

Cliquez sur **Optimiser Auto** à tout moment pour réappliquer l'analyse sur l'image entière ou sur la zone recadrée.

## 5. Redessin IA Haute Définition (Gemini Image)

Lorsqu'un logo ou un texte est petit, flou ou photographié sur un support (vêtement plié, enseigne, emballage), le détourage pixel seul ne peut pas inventer les détails absents. Le bloc **Redessin IA Haute Définition** reconstruit la zone à plat en 2K sur fond blanc pur avant de la vectoriser.

1. Renseignez votre clé API Gemini dans **Réglages > Modèles IA** (ou via la variable d'environnement `GEMINI_API_KEY`). Aucun appel n'est envoyé sans clic de votre part.
2. Choisissez le modèle (`Nano Banana 2.1` par défaut, `Nano Banana Pro` ou `Nano Banana 2 Lite`) et la résolution (`2K` ou `1K`).
3. Dans le Studio, recadrez la zone souhaitée (par exemple un logo sur un t-shirt), choisissez le type (**Logo / Emblème**, **Texte / Typo** ou **Illustration**) et ajoutez une précision si nécessaire.
4. Cliquez sur **Redessiner en HD (IA)**. mVECTOR reconstruit l'élément à plat, applique le Mode Automatique et vectorise le résultat.
5. Cliquez sur **Original** pour revenir à la photo source et traiter une autre zone du même fichier.

## 6. Moteurs de vectorisation et réglages manuels

- **DeepCurve Pro** : moteur natif à graphe planaire d'arêtes partagées (zéro interstice entre couleurs adjacentes), lissage sous-pixel borné et courbes de Bézier cubiques (algorithme de Schneider avec Newton-Raphson). Sur-échantillonnage Lanczos 4× automatique pour les zones recadrées sous 440 px.
- **VTracer Spline** : courbes splines fluides adaptées aux typographies calligraphiques, illustrations complexes et images riches, avec fusion perceptuelle CIELAB des nuances proches.
- **Potrace N&B** : contours monochromes nets pour logos noirs, gravures et tampons.
- **Trait central (CNC)** : squelettisation par axe médian (Zhang-Suen) pour dessin au trait, gravure et découpe laser.

### Palette et curseurs

- **Pastilles de palette** : cliquez sur une couleur pour l'exclure du résultat vectoriel (utile pour retirer un fond résiduel) ; cliquez de nouveau pour la rétablir.
- **Couleurs max** : limite le nombre de couleurs quantifiées (`2` à `32`).
- **Tolérance courbes** : précision d'ajustement en pixels (`0,15 px` très fidèle à `2,5 px` très lissé).
- **Coins & cercles exacts** : sensibilité de détection des angles vifs (empattements, coins droits).
- **Filtrage du bruit** : supprime les micro-taches inférieures à la surface choisie (en `px²`).
- **Jointures sans interstices** : force les formes voisines à partager exactement la même courbe mathématique.

## 7. Traitement par lot

1. Cliquez sur **Traitement par lot** depuis l'accueil ou l'icône de file en bas à gauche du Studio.
2. Ajoutez vos images (ou glissez plusieurs fichiers dans la fenêtre).
3. Choisissez le **Dossier de sortie**.
4. Cliquez sur **Tout vectoriser**. Les fichiers sont traités en parallèle sur tous les cœurs du processeur et enregistrés dans le dossier choisi sans toucher aux originaux.

## 8. Réglages, langues et mises à jour

- **Thème** : `Sombre pastel` (par défaut), `Clair (sable)` ou `Auto` (suit le système).
- **Langues** : français, anglais, espagnol, italien (détection automatique au premier lancement).
- **Modèles ONNX locaux** : téléchargement et suppression à la demande de `BiRefNet Pro`, `SAM 2.1 Tiny` et `RMBG-1.4 Quantifié` (accélération CoreML sur Mac, DirectML sur Windows).
- **Mises à jour** : vérification des versions signées publiées sur GitHub Releases dans **Réglages > Mises à jour**.

## 9. Support

mVECTOR est distribué sous licence MIT. Pour soutenir le développement : https://github.com/sponsors/starbudweiser.
