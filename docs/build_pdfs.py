#!/usr/bin/env python3
"""
Générateur de PDF unifiés DESKTOP MAC TOOLKIT pour mVECTOR.
Mise en page éditoriale paysage A4 bilingue (FR|EN et ES|IT) fidèle à la charte
DESKTOP MAC TOOLKIT (papier crème #f4f1ea, sable #e7d4ba, accent terre cuite #d65d24).
Rendu via Brave Browser headless (--print-to-pdf).
"""

import base64
import html
import os
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DOCS_DIR = ROOT / "docs"
ICON_PATH = ROOT / "assets" / "icon-1024.png"
VERSION = "1.0.0"
DATE_FR = "6 décembre 2026"
DATE_EN = "December 6, 2026"
DATE_ES = "6 de diciembre de 2026"
DATE_IT = "6 dicembre 2026"
REPO_URL = "github.com/starbudweiser/mVECTOR"
SPONSORS_URL = "github.com/sponsors/starbudweiser"
AUTHORS = "Starbudweiser & Gemini"

BRAVE_BIN = "/Applications/Brave Browser.app/Contents/MacOS/Brave Browser"


def icon_data_uri() -> str:
    if ICON_PATH.exists():
        b64 = base64.b64encode(ICON_PATH.read_bytes()).decode("ascii")
        return f"data:image/png;base64,{b64}"
    return ""


# =============================================================================
# ILLUSTRATIONS VECTORIELLES ÉDITORIALES (encre noire #151412 + terre cuite #d65d24)
# =============================================================================

ILLU_COVER = """
<svg viewBox="0 0 420 340" width="380" height="308" xmlns="http://www.w3.org/2000/svg">
  <!-- Stacked geometric vector plates behind the studio notebook -->
  <g stroke="#151412" stroke-width="2.2" stroke-linejoin="round" stroke-linecap="round">
    <!-- Back isometric block -->
    <polygon points="246,72 328,84 328,148 246,136" fill="#151412"/>
    <polygon points="246,72 282,52 362,64 328,84" fill="#1f1d1a"/>
    <polygon points="328,84 362,64 362,126 328,148" fill="#151412"/>
    <path d="M254,75 L322,85 M328,84 L328,144" stroke="#f4f1ea" stroke-width="1.2" opacity="0.5"/>
    <!-- Mid orange-accent block -->
    <polygon points="264,174 332,188 332,250 264,234" fill="#d65d24"/>
    <polygon points="264,174 304,152 372,166 332,188" fill="#151412"/>
    <polygon points="332,188 372,166 372,226 332,250" fill="#151412"/>
    <path d="M272,182 L324,193 M272,194 L305,201" stroke="#151412" stroke-width="1.6"/>
    <!-- Open drafting notebook -->
    <polygon points="48,228 176,124 316,162 204,274" fill="#151412"/>
    <polygon points="56,222 178,128 242,146 130,242" fill="#f4f1ea"/>
    <polygon points="130,242 242,146 308,164 202,264" fill="#f4f1ea"/>
    <!-- Spiral binding rings -->
    <g fill="none" stroke="#151412" stroke-width="2.2">
      <path d="M174,129 C170,115 184,113 186,126"/>
      <path d="M190,134 C186,120 200,118 202,131"/>
      <path d="M206,139 C202,125 216,123 218,136"/>
      <path d="M222,144 C218,130 232,128 234,141"/>
      <path d="M238,149 C234,135 248,133 250,146"/>
    </g>
    <!-- Left page: raster pixel grid transitioning to vector -->
    <g fill="#151412" stroke="none">
      <rect x="112" y="186" width="11" height="11" transform="rotate(-12 112 186)"/>
      <rect x="126" y="176" width="11" height="11" transform="rotate(-12 126 176)"/>
      <rect x="140" y="166" width="11" height="11" transform="rotate(-12 140 166)"/>
      <rect x="128" y="191" width="11" height="11" transform="rotate(-12 128 191)" fill="#d65d24"/>
      <rect x="142" y="181" width="11" height="11" transform="rotate(-12 142 181)"/>
      <rect x="100" y="200" width="11" height="11" transform="rotate(-12 100 200)" opacity="0.5"/>
    </g>
    <!-- Bookmark tab -->
    <polygon points="82,190 112,170 124,180 94,200" fill="#e7d4ba" stroke="#151412" stroke-width="2"/>
    <!-- Right page: crisp cubic Bezier curve with tangent handles & anchor nodes -->
    <path d="M176,226 C188,184 226,172 262,188" fill="none" stroke="#151412" stroke-width="3.2"/>
    <path d="M196,238 C218,214 246,216 266,204" fill="none" stroke="#d65d24" stroke-width="2.6"/>
    <!-- Tangent handle lines -->
    <line x1="176" y1="226" x2="196" y2="176" stroke="#d65d24" stroke-width="1.6"/>
    <line x1="262" y1="188" x2="232" y2="164" stroke="#d65d24" stroke-width="1.6"/>
    <!-- Control handle circles -->
    <circle cx="196" cy="176" r="4.5" fill="#d65d24"/>
    <circle cx="232" cy="164" r="4.5" fill="#d65d24"/>
    <!-- Anchor squares -->
    <rect x="171" y="221" width="10" height="10" fill="#f4f1ea" stroke="#151412" stroke-width="2.2"/>
    <rect x="257" y="183" width="10" height="10" fill="#f4f1ea" stroke="#151412" stroke-width="2.2"/>
    <rect x="218" y="218" width="9" height="9" fill="#d65d24" stroke="#151412" stroke-width="2"/>
    <!-- Vector pen nib resting in bottom-right -->
    <g transform="translate(274,250) rotate(-32)">
      <polygon points="0,0 16,-12 34,0 16,12" fill="#151412"/>
      <circle cx="15" cy="0" r="3" fill="#f4f1ea" stroke="none"/>
      <line x1="18" y1="0" x2="34" y2="0" stroke="#f4f1ea" stroke-width="1.4"/>
      <rect x="-12" y="-7" width="12" height="14" fill="#d65d24"/>
    </g>
  </g>
</svg>
"""

ILLU_ARCH = """
<svg viewBox="0 0 280 240" width="248" height="212" xmlns="http://www.w3.org/2000/svg">
  <g stroke="#151412" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
    <!-- Tree lines -->
    <line x1="140" y1="54" x2="140" y2="108"/>
    <line x1="72" y1="76" x2="208" y2="76"/>
    <line x1="72" y1="76" x2="72" y2="96"/>
    <line x1="208" y1="76" x2="208" y2="96"/>
    <line x1="36" y1="128" x2="244" y2="128"/>
    <line x1="36" y1="128" x2="36" y2="146"/>
    <line x1="88" y1="128" x2="88" y2="146"/>
    <line x1="140" y1="128" x2="140" y2="146"/>
    <line x1="192" y1="128" x2="192" y2="146"/>
    <line x1="244" y1="128" x2="244" y2="146"/>
    <line x1="140" y1="170" x2="140" y2="184"/>
    <line x1="56" y1="184" x2="224" y2="184"/>
    <line x1="56" y1="184" x2="56" y2="198"/>
    <line x1="112" y1="184" x2="112" y2="198"/>
    <line x1="168" y1="184" x2="168" y2="198"/>
    <line x1="224" y1="184" x2="224" y2="198"/>
    <!-- Root crate -->
    <path d="M124,36 L136,36 L140,40 L156,40 L156,56 L124,56 Z" fill="#151412"/>
    <!-- Level 1 crates -->
    <path d="M56,94 L68,94 L72,98 L88,98 L88,114 L56,114 Z" fill="#151412"/>
    <path d="M124,94 L136,94 L140,98 L156,98 L156,114 L124,114 Z" fill="#151412"/>
    <path d="M192,94 L204,94 L208,98 L224,98 L224,114 L192,114 Z" fill="#151412"/>
    <!-- Level 2 modules (center highlighted in terracotta) -->
    <path d="M20,146 L32,146 L36,150 L52,150 L52,166 L20,166 Z" fill="#151412"/>
    <path d="M72,146 L84,146 L88,150 L104,150 L104,166 L72,166 Z" fill="#151412"/>
    <path d="M124,146 L136,146 L140,150 L156,150 L156,166 L124,166 Z" fill="#d65d24"/>
    <path d="M176,146 L188,146 L192,150 L208,150 L208,166 L176,166 Z" fill="#151412"/>
    <path d="M228,146 L240,146 L244,150 L260,150 L260,166 L228,166 Z" fill="#151412"/>
    <!-- Level 3 leaf modules -->
    <path d="M40,196 L52,196 L56,200 L72,200 L72,216 L40,216 Z" fill="#151412"/>
    <path d="M96,196 L108,196 L112,200 L128,200 L128,216 L96,216 Z" fill="#151412"/>
    <path d="M152,196 L164,196 L168,200 L184,200 L184,216 L152,216 Z" fill="#151412"/>
    <path d="M208,196 L220,196 L224,200 L240,200 L240,216 L208,216 Z" fill="#151412"/>
  </g>
</svg>
"""

ILLU_FLOW = """
<svg viewBox="0 0 280 200" width="250" height="178" xmlns="http://www.w3.org/2000/svg">
  <g stroke="#151412" stroke-width="2" stroke-linejoin="round">
    <!-- Left input raster trapezoid -->
    <polygon points="22,64 74,78 74,132 22,132" fill="#151412"/>
    <!-- Terracotta arrow -->
    <line x1="78" y1="102" x2="112" y2="102" stroke="#d65d24" stroke-width="5.5" stroke-linecap="round"/>
    <polygon points="104,90 124,102 104,114" fill="#d65d24" stroke="none"/>
    <!-- Center vector core chevron -->
    <polygon points="122,72 158,72 198,102 158,132 122,132" fill="#151412"/>
    <path d="M122,86 L146,86 C160,86 168,94 172,102 C168,110 160,118 146,118 L122,118 Z" fill="#d65d24" stroke="none"/>
    <!-- Black arrow -->
    <line x1="200" y1="102" x2="218" y2="102" stroke="#151412" stroke-width="4.5" stroke-linecap="round"/>
    <polygon points="212,92 228,102 212,112" fill="#151412" stroke="none"/>
    <!-- Right output vector plate -->
    <polygon points="228,78 262,64 262,132 228,132" fill="#151412"/>
  </g>
</svg>
"""

ILLU_SCALE = """
<svg viewBox="0 0 260 260" width="230" height="230" xmlns="http://www.w3.org/2000/svg">
  <g stroke="#151412" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round">
    <!-- Base & pillar -->
    <path d="M84,218 C102,212 158,212 176,218 L174,224 L86,224 Z" fill="#151412"/>
    <path d="M124,214 L126,74 L134,74 L136,214 Z" fill="#151412"/>
    <polygon points="130,54 125,74 135,74" fill="#151412"/>
    <!-- Beam -->
    <path d="M56,94 Q130,78 204,94" fill="none" stroke="#151412" stroke-width="5.5"/>
    <circle cx="130" cy="86" r="9" fill="#d65d24" stroke="#151412" stroke-width="3"/>
    <!-- Left pan: Bezier jewel -->
    <line x1="60" y1="95" x2="34" y2="168"/>
    <line x1="60" y1="95" x2="86" y2="168"/>
    <path d="M26,168 L94,168 C88,178 32,178 26,168 Z" fill="#151412"/>
    <path d="M44,164 C46,146 72,142 76,160 C68,166 52,167 44,164 Z" fill="#d65d24" stroke="#151412" stroke-width="1.8"/>
    <!-- Right pan: stacked precision plates -->
    <line x1="200" y1="95" x2="174" y2="168"/>
    <line x1="200" y1="95" x2="226" y2="168"/>
    <path d="M166,168 L234,168 C228,178 172,178 166,168 Z" fill="#151412"/>
    <rect x="176" y="158" width="48" height="8" rx="1.5" fill="#d65d24"/>
    <rect x="176" y="148" width="48" height="8" rx="1.5" fill="#f4f1ea"/>
    <rect x="176" y="138" width="48" height="8" rx="1.5" fill="#151412"/>
    <rect x="176" y="128" width="48" height="8" rx="1.5" fill="#d65d24"/>
  </g>
</svg>
"""

ILLU_AUDIT = """
<svg viewBox="0 0 260 220" width="230" height="196" xmlns="http://www.w3.org/2000/svg">
  <g stroke="#151412" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round">
    <!-- Desk surface -->
    <rect x="34" y="108" width="192" height="7" rx="2" fill="#151412"/>
    <!-- Left cabinet -->
    <rect x="44" y="118" width="44" height="58" fill="#151412"/>
    <line x1="48" y1="147" x2="84" y2="147" stroke="#f4f1ea" stroke-width="1.5"/>
    <rect x="60" y="129" width="12" height="4" rx="1" fill="#f4f1ea" stroke="none"/>
    <rect x="60" y="158" width="12" height="4" rx="1" fill="#f4f1ea" stroke="none"/>
    <!-- Center drawer -->
    <rect x="98" y="138" width="48" height="38" fill="#151412"/>
    <rect x="115" y="152" width="14" height="4" rx="1" fill="#f4f1ea" stroke="none"/>
    <!-- Right cabinet -->
    <rect x="156" y="118" width="52" height="58" fill="#151412"/>
    <line x1="160" y1="147" x2="204" y2="147" stroke="#f4f1ea" stroke-width="1.5"/>
    <rect x="175" y="129" width="14" height="4" rx="1" fill="#f4f1ea" stroke="none"/>
    <rect x="175" y="158" width="14" height="4" rx="1" fill="#f4f1ea" stroke="none"/>
    <!-- Model canister on desk -->
    <rect x="50" y="72" width="28" height="34" fill="#151412"/>
    <rect x="47" y="68" width="34" height="6" fill="#151412"/>
    <!-- Magnifying glass inspecting quality bars / neural mask -->
    <rect x="120" y="96" width="10" height="12" fill="#151412"/>
    <rect x="135" y="88" width="10" height="20" fill="#d65d24" stroke="none"/>
    <rect x="150" y="80" width="10" height="28" fill="#151412"/>
    <rect x="165" y="70" width="10" height="38" fill="#d65d24" stroke="none"/>
    <circle cx="146" cy="84" r="38" fill="none" stroke="#151412" stroke-width="5"/>
    <path d="M122,68 Q126,62 132,60" fill="none" stroke="#151412" stroke-width="2.4"/>
    <line x1="118" y1="112" x2="84" y2="146" stroke="#151412" stroke-width="9" stroke-linecap="round"/>
    <line x1="115" y1="115" x2="89" y2="141" stroke="#f4f1ea" stroke-width="1.4" opacity="0.5"/>
  </g>
</svg>
"""

ILLU_RELEASE = """
<svg viewBox="0 0 260 250" width="230" height="220" xmlns="http://www.w3.org/2000/svg">
  <g stroke="#151412" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
    <!-- Sealed package box -->
    <polygon points="56,118 148,136 148,208 56,188" fill="#151412"/>
    <polygon points="148,136 218,118 218,186 148,208" fill="#151412"/>
    <polygon points="56,118 128,100 218,118 148,136" fill="#23201c"/>
    <!-- Subtle white box edges & shipping marks -->
    <polyline points="56,118 148,136 218,118" fill="none" stroke="#f4f1ea" stroke-width="1.4" opacity="0.6"/>
    <line x1="148" y1="136" x2="148" y2="208" stroke="#f4f1ea" stroke-width="1.4" opacity="0.6"/>
    <rect x="68" y="138" width="12" height="12" fill="none" stroke="#f4f1ea" stroke-width="1.3" opacity="0.7"/>
    <rect x="68" y="156" width="12" height="12" fill="none" stroke="#f4f1ea" stroke-width="1.3" opacity="0.7"/>
    <line x1="88" y1="144" x2="108" y2="148" stroke="#f4f1ea" stroke-width="1.3" opacity="0.7"/>
    <line x1="88" y1="162" x2="112" y2="167" stroke="#f4f1ea" stroke-width="1.3" opacity="0.7"/>
    <!-- Terracotta tape & notary seal -->
    <polygon points="104,108 124,103 184,126 164,132" fill="#d65d24" stroke="none"/>
    <polygon points="164,132 184,126 184,174 164,180" fill="#d65d24" stroke="none"/>
    <circle cx="174" cy="166" r="18" fill="#d65d24" stroke="#151412" stroke-width="2"/>
    <circle cx="174" cy="166" r="11" fill="none" stroke="#151412" stroke-width="1.6"/>
    <polyline points="168,166 172,170 180,161" fill="none" stroke="#151412" stroke-width="2.2"/>
    <!-- Minimalist craftsman silhouette sealing the box -->
    <path d="M120,66 C120,50 144,50 146,66 C146,78 136,86 128,84 C122,82 120,74 120,66 Z" fill="#151412"/>
    <path d="M126,64 C132,64 138,67 142,72" fill="none" stroke="#f4f1ea" stroke-width="1.2" opacity="0.5"/>
    <path d="M84,108 C92,82 118,78 142,84 C162,88 176,102 180,114 L162,118 C158,108 148,102 136,102 L112,108 Z" fill="#151412"/>
    <!-- Hands on tape -->
    <ellipse cx="116" cy="112" rx="10" ry="6" fill="#f4f1ea" stroke="#151412" stroke-width="1.8"/>
    <ellipse cx="166" cy="116" rx="10" ry="6" fill="#f4f1ea" stroke="#151412" stroke-width="1.8"/>
  </g>
</svg>
"""


# =============================================================================
# MINIATURE STUDIO UI SVG (FR / EN / ES / IT) — style capture sombre page 15
# =============================================================================

def studio_mockup_svg(lang: str) -> str:
    labels = {
        "fr": ("Recadrer", "Lasso", "Baguette", "Mode Automatique", "Profil : Logo plat", "Couleurs", "8", "Précision", "Haute", "Redessin IA", "Exporter SVG"),
        "en": ("Crop", "Lasso", "Wand", "Automatic Mode", "Profile: Flat Logo", "Colors", "8", "Precision", "High", "AI Redraw", "Export SVG"),
        "es": ("Recortar", "Lazo", "Varita", "Modo Automático", "Perfil: Logo plano", "Colores", "8", "Precisión", "Alta", "Redibujo IA", "Exportar SVG"),
        "it": ("Ritaglia", "Lazo", "Bacchetta", "Modalità Auto", "Profilo: Logo piatto", "Colori", "8", "Precisione", "Alta", "Ridisegno IA", "Esporta SVG"),
    }[lang]
    crop, lasso, wand, auto_t, prof, cols, col_n, prec, prec_v, ai_t, exp = labels
    return f"""
<svg viewBox="0 0 460 286" class="studio-shot" xmlns="http://www.w3.org/2000/svg">
  <rect x="0" y="0" width="460" height="286" rx="10" fill="#151518"/>
  <!-- Titlebar -->
  <rect x="0" y="0" width="460" height="26" rx="10" fill="#1c1c20"/>
  <rect x="0" y="16" width="460" height="10" fill="#1c1c20"/>
  <circle cx="15" cy="13" r="4" fill="#ff5f57"/>
  <circle cx="29" cy="13" r="4" fill="#febc2e"/>
  <circle cx="43" cy="13" r="4" fill="#28c840"/>
  <text x="64" y="16.5" font-family="-apple-system,sans-serif" font-size="9.5" font-weight="700" fill="#84c2ff">m<tspan fill="#e8e8ed">VECTOR</tspan></text>
  <rect x="374" y="5" width="76" height="16" rx="5" fill="#84c2ff"/>
  <text x="412" y="15.8" text-anchor="middle" font-family="-apple-system,sans-serif" font-size="7.8" font-weight="700" fill="#062847">{exp}</text>
  <!-- Left compact tool rail -->
  <rect x="8" y="34" width="64" height="244" rx="7" fill="#1c1c20"/>
  <rect x="14" y="42" width="52" height="20" rx="5" fill="#84c2ff"/>
  <text x="40" y="55" text-anchor="middle" font-family="-apple-system,sans-serif" font-size="7.8" font-weight="600" fill="#062847">{crop}</text>
  <rect x="14" y="68" width="52" height="20" rx="5" fill="#25252b"/>
  <text x="40" y="81" text-anchor="middle" font-family="-apple-system,sans-serif" font-size="7.8" fill="#c8c8d0">{lasso}</text>
  <rect x="14" y="94" width="52" height="20" rx="5" fill="#25252b"/>
  <text x="40" y="107" text-anchor="middle" font-family="-apple-system,sans-serif" font-size="7.8" fill="#c8c8d0">{wand}</text>
  <rect x="14" y="246" width="52" height="22" rx="5" fill="#2a2438"/>
  <text x="40" y="260" text-anchor="middle" font-family="-apple-system,sans-serif" font-size="7.4" font-weight="600" fill="#b8a9ff">{ai_t}</text>
  <!-- Center canvas with split raster/vector preview -->
  <rect x="80" y="34" width="246" height="244" rx="7" fill="#101013"/>
  <!-- Subtle checkerboard -->
  <g fill="#18181d">
    <rect x="92" y="46" width="222" height="200" rx="4"/>
  </g>
  <!-- Vector artwork in center -->
  <g transform="translate(132,76)">
    <rect x="0" y="0" width="140" height="140" rx="28" fill="#a6b5fc"/>
    <path d="M40,38 L70,104 L100,38" fill="none" stroke="#181a24" stroke-width="14" stroke-linecap="round" stroke-linejoin="round"/>
    <line x1="34" y1="104" x2="106" y2="104" stroke="#ffffff" stroke-width="5"/>
    <circle cx="34" cy="104" r="6.5" fill="#7be4d4" stroke="#181a24" stroke-width="2.2"/>
    <circle cx="106" cy="104" r="6.5" fill="#7be4d4" stroke="#181a24" stroke-width="2.2"/>
    <rect x="63" y="97" width="14" height="14" fill="#ffffff" stroke="#181a24" stroke-width="2.2"/>
    <rect x="33" y="31" width="14" height="14" fill="#ffffff" stroke="#181a24" stroke-width="2.2"/>
    <rect x="93" y="31" width="14" height="14" fill="#ffffff" stroke="#181a24" stroke-width="2.2"/>
  </g>
  <!-- Split comparison bar -->
  <line x1="202" y1="46" x2="202" y2="246" stroke="#84c2ff" stroke-width="1.5" stroke-dasharray="3 2"/>
  <circle cx="202" cy="146" r="8" fill="#84c2ff"/>
  <text x="202" y="149" text-anchor="middle" font-family="-apple-system,sans-serif" font-size="8" font-weight="700" fill="#062847">↔</text>
  <!-- Bottom status bar inside canvas -->
  <text x="94" y="264" font-family="ui-monospace,Menlo,monospace" font-size="7.5" fill="#8c8c96">100 % · 1024×1024 px · 148 SVG · 0.18 s</text>
  <!-- Right inspector -->
  <rect x="334" y="34" width="118" height="244" rx="7" fill="#1c1c20"/>
  <rect x="342" y="42" width="102" height="36" rx="6" fill="#232934"/>
  <text x="350" y="56" font-family="-apple-system,sans-serif" font-size="8.2" font-weight="700" fill="#84c2ff">{auto_t}</text>
  <text x="350" y="69" font-family="-apple-system,sans-serif" font-size="7.2" fill="#8ee6ad">{prof}</text>
  <!-- Palette swatches -->
  <text x="344" y="96" font-family="-apple-system,sans-serif" font-size="7.5" fill="#9c9ca6">{cols}</text>
  <text x="442" y="96" text-anchor="end" font-family="ui-monospace,Menlo,monospace" font-size="7.5" fill="#e8e8ed">{col_n}</text>
  <circle cx="350" cy="108" r="5" fill="#a6b5fc"/>
  <circle cx="364" cy="108" r="5" fill="#181a24" stroke="#444" stroke-width="1"/>
  <circle cx="378" cy="108" r="5" fill="#7be4d4"/>
  <circle cx="392" cy="108" r="5" fill="#ffffff"/>
  <circle cx="406" cy="108" r="5" fill="#84c2ff"/>
  <circle cx="420" cy="108" r="5" fill="#8ee6ad"/>
  <!-- Sliders -->
  <text x="344" y="132" font-family="-apple-system,sans-serif" font-size="7.5" fill="#9c9ca6">{prec}</text>
  <text x="442" y="132" text-anchor="end" font-family="-apple-system,sans-serif" font-size="7.5" fill="#e8e8ed">{prec_v}</text>
  <rect x="344" y="139" width="98" height="4" rx="2" fill="#2e2e36"/>
  <rect x="344" y="139" width="76" height="4" rx="2" fill="#84c2ff"/>
  <circle cx="420" cy="141" r="4.5" fill="#ffffff"/>
  <!-- Format pills -->
  <rect x="344" y="164" width="46" height="18" rx="4" fill="#84c2ff"/>
  <text x="367" y="176" text-anchor="middle" font-family="-apple-system,sans-serif" font-size="7.5" font-weight="700" fill="#062847">SVG</text>
  <rect x="396" y="164" width="46" height="18" rx="4" fill="#26262d"/>
  <text x="419" y="176" text-anchor="middle" font-family="-apple-system,sans-serif" font-size="7.5" fill="#c8c8d0">PDF</text>
  <rect x="344" y="188" width="46" height="18" rx="4" fill="#26262d"/>
  <text x="367" y="200" text-anchor="middle" font-family="-apple-system,sans-serif" font-size="7.5" fill="#c8c8d0">EPS</text>
  <rect x="396" y="188" width="46" height="18" rx="4" fill="#26262d"/>
  <text x="419" y="200" text-anchor="middle" font-family="-apple-system,sans-serif" font-size="7.5" fill="#c8c8d0">DXF</text>
</svg>
"""


# =============================================================================
# FEUILLE DE STYLE UNIFIÉE DESKTOP MAC TOOLKIT (PAYSAGE A4 BILINGUE)
# =============================================================================

CSS = """
@page {
  size: 297mm 210mm;
  margin: 0;
}

* {
  box-sizing: border-box;
  margin: 0;
  padding: 0;
  -webkit-print-color-adjust: exact !important;
  print-color-adjust: exact !important;
}

:root {
  --paper: #f4f1ea;
  --sand: #e7d4ba;
  --ink: #211e1a;
  --ink-en: #5f5951;
  --ink-soft: #7f786f;
  --accent: #d65d24;
  --rule: #ddd6c9;
  --card-bg: #faf8f4;
  --card-border: #e3ddd1;
  --code-bg: #1c1b19;
  --code-fg: #f0ece3;
  --inline-code: #e8e2d6;
  --serif: 'Georgia', 'Iowan Old Style', 'New York', 'Times New Roman', serif;
  --sans: -apple-system, BlinkMacSystemFont, 'SF Pro Text', 'Helvetica Neue', Arial, sans-serif;
  --mono: 'SF Mono', ui-monospace, Menlo, Consolas, monospace;
}

html, body {
  width: 297mm;
  background: var(--paper);
  color: var(--ink);
  font-family: var(--sans);
  font-size: 9.8pt;
  line-height: 1.5;
}

.page {
  width: 297mm;
  height: 210mm;
  position: relative;
  overflow: hidden;
  page-break-after: always;
  break-after: page;
  background: var(--paper);
}
.page:last-child {
  page-break-after: auto;
  break-after: auto;
}

/* Warm sand kraft panel (pure vector CSS, no rasterized filter) */
.sand-panel {
  background-color: var(--sand);
  background-image:
    radial-gradient(ellipse at 25% 20%, rgba(255,255,255,0.22), transparent 60%),
    radial-gradient(ellipse at 80% 85%, rgba(160,118,74,0.12), transparent 55%);
  position: relative;
}

/* ==================== COVER PAGE ==================== */
.cover-page {
  display: flex;
}
.cover-left {
  width: 42.5%;
  height: 100%;
  background: var(--paper);
  padding: 25mm 14mm 15mm 15mm;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
}
.cover-right {
  width: 57.5%;
  height: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 16mm;
}
.kicker {
  font-family: var(--sans);
  font-size: 7.6pt;
  font-weight: 700;
  letter-spacing: 0.16em;
  text-transform: uppercase;
  color: var(--accent);
}
.cover-title {
  font-family: var(--serif);
  font-size: 42pt;
  font-weight: 700;
  letter-spacing: -0.015em;
  line-height: 1.04;
  color: var(--ink);
  margin-top: 3mm;
}
.cover-title .m {
  color: var(--accent);
}
.cover-sub-a {
  font-family: var(--serif);
  font-style: italic;
  font-size: 19.5pt;
  line-height: 1.24;
  color: var(--ink);
  margin-top: 4mm;
}
.cover-sub-b {
  font-family: var(--serif);
  font-style: italic;
  font-size: 19.5pt;
  line-height: 1.24;
  color: var(--ink-en);
  margin-top: 1mm;
}
.cover-lead-a {
  font-size: 9.8pt;
  line-height: 1.52;
  color: var(--ink);
  margin-top: 6mm;
}
.cover-lead-b {
  font-size: 9.8pt;
  line-height: 1.52;
  color: #4d4740;
  margin-top: 3.5mm;
}
.cover-meta {
  border-top: 1px solid #d5cfc3;
  padding-top: 3.5mm;
  font-size: 8.2pt;
  line-height: 1.55;
  color: #4f4a43;
}
.cover-meta strong {
  color: var(--ink);
}

/* ==================== TOC PAGE ==================== */
.toc-page {
  padding: 15mm 15mm 12mm 15mm;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
}
.toc-title {
  font-family: var(--serif);
  font-size: 25pt;
  font-weight: 700;
  color: var(--ink);
  margin-top: 1.5mm;
}
.toc-title .sub {
  font-style: italic;
  font-weight: 400;
  color: var(--ink-en);
}
.toc-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  column-gap: 16mm;
  margin-top: 7mm;
}
.toc-item {
  display: flex;
  align-items: baseline;
  border-bottom: 1px solid var(--rule);
  padding: 3.2mm 0;
}
.toc-num {
  font-family: var(--serif);
  font-size: 17pt;
  color: var(--accent);
  width: 12mm;
  flex-shrink: 0;
}
.toc-labels {
  flex: 1;
}
.toc-la {
  font-size: 10.2pt;
  font-weight: 700;
  color: var(--ink);
}
.toc-lb {
  font-size: 9.2pt;
  color: var(--ink-en);
  margin-top: 0.6mm;
}
.toc-pg {
  font-size: 9pt;
  color: var(--ink-en);
  font-variant-numeric: tabular-nums;
  padding-left: 4mm;
}
.toc-banner {
  height: 80mm;
  border-radius: 12px;
  overflow: hidden;
  display: flex;
  align-items: center;
  justify-content: center;
  margin-top: 6mm;
}
.toc-banner svg {
  transform: scale(1.12);
}

/* ==================== CHAPTER DIVIDER PAGE ==================== */
.chapter-page {
  display: flex;
}
.chapter-page.sand-right {
  flex-direction: row-reverse;
}
.chapter-illu {
  width: 38%;
  height: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 12mm;
}
.chapter-body {
  width: 62%;
  height: 100%;
  background: var(--paper);
  padding: 34mm 20mm 20mm 18mm;
  display: flex;
  flex-direction: column;
  justify-content: flex-start;
}
.chapter-num {
  font-family: var(--serif);
  font-size: 74pt;
  line-height: 0.92;
  color: var(--accent);
  margin-bottom: 5mm;
}
.chapter-title-a {
  font-family: var(--serif);
  font-size: 27pt;
  font-weight: 700;
  color: var(--ink);
  margin-top: 2mm;
  line-height: 1.12;
}
.chapter-title-b {
  font-family: var(--serif);
  font-style: italic;
  font-size: 18.5pt;
  color: var(--ink-en);
  margin-top: 1.5mm;
  margin-bottom: 6mm;
}
.chapter-lead-a {
  font-family: var(--serif);
  font-size: 11.2pt;
  line-height: 1.55;
  color: var(--ink);
  max-width: 132mm;
}
.chapter-lead-b {
  font-family: var(--serif);
  font-size: 11.2pt;
  line-height: 1.55;
  color: var(--ink-en);
  margin-top: 3.5mm;
  max-width: 132mm;
}

/* ==================== CONTENT PAGE (2-COLUMN BILINGUAL) ==================== */
.content-page {
  padding: 10.5mm 15mm 11mm 15mm;
  display: flex;
  flex-direction: column;
}
.running-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  font-size: 7.3pt;
  letter-spacing: 0.08em;
  color: var(--ink-soft);
  margin-bottom: 5.5mm;
  flex-shrink: 0;
}
.running-footer {
  display: flex;
  justify-content: space-between;
  align-items: center;
  font-size: 7.6pt;
  color: #5c564f;
  margin-top: 4.5mm;
  flex-shrink: 0;
}
.running-footer .pg-num {
  font-weight: 700;
  color: var(--ink);
  font-variant-numeric: tabular-nums;
}

.bilingual {
  display: grid;
  grid-template-columns: 1fr 1fr;
  flex: 1;
  min-height: 0;
}
.col-a {
  padding-right: 10mm;
  border-right: 1px solid var(--rule);
}
.col-b {
  padding-left: 10mm;
}

.kicker-spacer {
  height: 11pt;
}
h1.page-h1 {
  font-family: var(--serif);
  font-size: 22pt;
  font-weight: 700;
  line-height: 1.14;
  margin-top: 1.5mm;
  margin-bottom: 4.5mm;
}
.col-a h1.page-h1 {
  color: var(--ink);
}
.col-b h1.page-h1 {
  color: var(--ink-en);
}

.lang-tag {
  font-size: 6.8pt;
  font-weight: 600;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  color: var(--ink-soft);
  margin-bottom: 2mm;
}

h2.sec-h2 {
  font-family: var(--serif);
  font-size: 12.2pt;
  font-weight: 700;
  color: var(--ink);
  margin-top: 4.5mm;
  margin-bottom: 2.2mm;
}
.col-a h2.sec-h2:first-of-type,
.col-b h2.sec-h2:first-of-type {
  margin-top: 1.5mm;
}

p {
  margin-bottom: 3mm;
  font-size: 9.5pt;
  line-height: 1.52;
  color: var(--ink);
}

code {
  font-family: var(--mono);
  font-size: 8.3pt;
  background: var(--inline-code);
  padding: 0.5px 3.5px;
  border-radius: 3px;
  color: var(--ink);
}

/* Dark code block */
pre.code-block {
  background: var(--code-bg);
  color: var(--code-fg);
  font-family: var(--mono);
  font-size: 8.1pt;
  line-height: 1.48;
  padding: 3.5mm 4.2mm;
  border-radius: 7px;
  white-space: pre-wrap;
  word-break: break-word;
  margin: 2.5mm 0 4mm 0;
}

/* 2x2 Summary Cards */
.cards-2x2 {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 3mm;
  margin-top: 3.5mm;
}
.card {
  background: var(--card-bg);
  border: 1px solid var(--card-border);
  border-radius: 7px;
  padding: 3.2mm 3.8mm;
}
.card-t {
  font-weight: 700;
  font-size: 9.5pt;
  color: var(--ink);
  margin-bottom: 1.2mm;
}
.card-b {
  font-size: 8.8pt;
  line-height: 1.44;
  color: #3a3630;
}

/* Editorial Tables */
table.ed-table {
  width: 100%;
  border-collapse: collapse;
  margin: 2.5mm 0 3.5mm 0;
  font-size: 8.6pt;
  line-height: 1.42;
}
table.ed-table thead th {
  text-align: left;
  font-size: 7.2pt;
  font-weight: 700;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--ink-soft);
  padding: 0 2mm 2mm 0;
  border-bottom: 1.4px solid var(--ink);
}
table.ed-table tbody td {
  padding: 2.1mm 2mm 2.1mm 0;
  border-bottom: 1px solid var(--rule);
  vertical-align: top;
  color: var(--ink);
}
table.ed-table tbody td:first-child {
  font-weight: 700;
  white-space: nowrap;
  padding-right: 3.5mm;
}
table.ed-table.wrap-first tbody td:first-child {
  white-space: normal;
  width: 26%;
}

/* Numbered editorial steps */
.steps {
  margin-top: 2mm;
}
.step-row {
  display: flex;
  align-items: flex-start;
  margin-bottom: 4.5mm;
}
.step-num {
  font-family: var(--serif);
  font-size: 20pt;
  line-height: 1.0;
  color: var(--accent);
  width: 9mm;
  flex-shrink: 0;
  padding-top: 0.3mm;
}
.step-txt {
  flex: 1;
  font-size: 9.6pt;
  line-height: 1.5;
  color: var(--ink);
}

/* Bullet list */
ul.ed-list {
  margin: 1.5mm 0 3.5mm 4.2mm;
  padding: 0;
}
ul.ed-list li {
  margin-bottom: 2.2mm;
  font-size: 9.4pt;
  line-height: 1.48;
  color: var(--ink);
}

/* Callout box */
.callout {
  background: var(--card-bg);
  border-left: 3px solid var(--accent);
  border-radius: 0 6px 6px 0;
  padding: 3.2mm 4.2mm;
  margin-top: 3.5mm;
  font-size: 8.9pt;
  line-height: 1.48;
  color: var(--ink);
}

/* Studio screenshot box */
.studio-shot {
  width: 100%;
  height: auto;
  border-radius: 8px;
  box-shadow: 0 6px 18px rgba(0,0,0,0.16);
  display: block;
  margin-top: 3mm;
}
.caption {
  font-family: var(--serif);
  font-style: italic;
  font-size: 8.6pt;
  color: var(--ink-en);
  margin-top: 2.5mm;
}

/* Toolkit badge on final page */
.toolkit-row {
  display: flex;
  align-items: center;
  gap: 4mm;
  margin: 4.5mm 0 3.5mm 0;
}
.toolkit-icon {
  width: 12.5mm;
  height: 12.5mm;
  border-radius: 3mm;
  box-shadow: 0 2px 6px rgba(0,0,0,0.12);
  flex-shrink: 0;
}
.toolkit-txt {
  font-family: var(--serif);
  font-size: 10.6pt;
  line-height: 1.38;
  color: var(--ink);
}
"""


# =============================================================================
# COMPOSANTS DE CONSTRUCTION DE PAGES
# =============================================================================

def render_cover(
    sub_a: str, sub_b: str, lead_a: str, lead_b: str, date_a: str, date_b: str
) -> str:
    return f"""
<section class="page cover-page">
  <div class="cover-left">
    <div>
      <div class="kicker">DESKTOP MAC TOOLKIT</div>
      <div class="cover-title"><span class="m">m</span>VECTOR</div>
      <div class="cover-sub-a">{sub_a}</div>
      <div class="cover-sub-b">{sub_b}</div>
      <p class="cover-lead-a">{lead_a}</p>
      <p class="cover-lead-b">{lead_b}</p>
    </div>
    <div class="cover-meta">
      <div><strong>Version {VERSION}</strong> · {date_a} · {date_b}</div>
      <div>{AUTHORS} · MIT · {REPO_URL}</div>
    </div>
  </div>
  <div class="cover-right sand-panel">
    {ILLU_COVER}
  </div>
</section>
"""


def render_toc(kicker: str, title_a: str, title_b: str, entries: list[tuple[int, str, str, int]]) -> str:
    items_html = []
    for num, la, lb, pg in entries:
        items_html.append(f"""
        <div class="toc-item">
          <div class="toc-num">{num}</div>
          <div class="toc-labels">
            <div class="toc-la">{la}</div>
            <div class="toc-lb">{lb}</div>
          </div>
          <div class="toc-pg">{pg}</div>
        </div>""")
    return f"""
<section class="page toc-page">
  <div>
    <div class="kicker">{kicker}</div>
    <div class="toc-title">{title_a} <span class="sub">/ {title_b}</span></div>
    <div class="toc-grid">
      {''.join(items_html)}
    </div>
  </div>
  <div>
    <div class="toc-banner sand-panel">
      {ILLU_COVER}
    </div>
    <div class="running-footer">
      <span>DESKTOP MAC TOOLKIT · v{VERSION}</span>
      <span class="pg-num">2</span>
    </div>
  </div>
</section>
"""


def render_chapter(
    num: int, kicker: str, title_a: str, title_b: str, lead_a: str, lead_b: str, illu_svg: str
) -> str:
    side_cls = "sand-right" if num % 2 == 0 else "sand-left"
    return f"""
<section class="page chapter-page {side_cls}">
  <div class="chapter-illu sand-panel">
    {illu_svg}
  </div>
  <div class="chapter-body">
    <div class="chapter-num">{num}</div>
    <div class="kicker">{kicker}</div>
    <div class="chapter-title-a">{title_a}</div>
    <div class="chapter-title-b">{title_b}</div>
    <div class="chapter-lead-a">{lead_a}</div>
    <div class="chapter-lead-b">{lead_b}</div>
  </div>
</section>
"""


def render_content_page(
    doc_header: str,
    section_kicker: str,
    page_kicker: str,
    title_a: str,
    title_b: str,
    body_a: str,
    body_b: str,
    page_num: int,
) -> str:
    return f"""
<section class="page content-page">
  <div class="running-header">
    <span>{doc_header}</span>
    <span>{section_kicker}</span>
  </div>
  <div class="bilingual">
    <div class="col-a">
      <div class="kicker">{page_kicker}</div>
      <h1 class="page-h1">{title_a}</h1>
      {body_a}
    </div>
    <div class="col-b">
      <div class="kicker-spacer"></div>
      <h1 class="page-h1">{title_b}</h1>
      {body_b}
    </div>
  </div>
  <div class="running-footer">
    <span>DESKTOP MAC TOOLKIT · v{VERSION}</span>
    <span class="pg-num">{page_num}</span>
  </div>
</section>
"""


def wrap_html(title: str, pages_html: str) -> str:
    return f"""<!DOCTYPE html>
<html lang="fr">
<head>
<meta charset="utf-8"/>
<title>{html.escape(title)}</title>
<style>{CSS}</style>
</head>
<body>
{pages_html}
</body>
</html>
"""


def render_pdf(html_content: str, out_pdf: Path) -> None:
    with tempfile.NamedTemporaryFile("w", suffix=".html", delete=False, encoding="utf-8") as tmp:
        tmp.write(html_content)
        tmp_path = Path(tmp.name)
    try:
        cmd = [
            BRAVE_BIN,
            "--headless=new",
            "--disable-gpu",
            "--no-pdf-header-footer",
            f"--print-to-pdf={out_pdf}",
            tmp_path.as_uri(),
        ]
        res = subprocess.run(cmd, capture_output=True, text=True, timeout=60)
        if res.returncode != 0 or not out_pdf.exists():
            raise RuntimeError(f"Brave PDF error ({res.returncode}): {res.stderr}")
    finally:
        tmp_path.unlink(missing_ok=True)


# =============================================================================
# DOCUMENT 1 : DOCUMENT DE DÉVELOPPEMENT (FR | EN)
# =============================================================================

def build_dev_doc(icon_uri: str) -> str:
    hdr = "mVECTOR · DOCUMENT DE DÉVELOPPEMENT · DEVELOPMENT DOCUMENT"
    pages = []

    # Page 1 — Couverture
    pages.append(render_cover(
        sub_a="Document de développement",
        sub_b="Development document",
        lead_a="Architecture Rust et Tauri v2, moteur de vectorisation hybride, Mode Automatique, redessin IA, compilation, signature et publication. De quoi reprendre le code ou y ajouter une fonction.",
        lead_b="Rust and Tauri v2 architecture, hybrid vectorization engine, Automatic Mode, AI redraw, build, signing and release. Enough to pick up the code or add a feature.",
        date_a=DATE_FR,
        date_b=DATE_EN,
    ))

    # Page 2 — Sommaire
    pages.append(render_toc(
        kicker="SOMMAIRE · CONTENTS",
        title_a="Sommaire",
        title_b="Contents",
        entries=[
            (1, "Vue d'ensemble", "Overview", 3),
            (2, "Pipeline et données", "Pipeline and data", 6),
            (3, "Algorithmes et Mode Auto", "Algorithms and Auto Mode", 9),
            (4, "Redessin IA et modèles", "AI Redraw and models", 12),
            (5, "Construire et publier", "Build and release", 15),
        ],
    ))

    # Page 3 — Chapitre 1
    pages.append(render_chapter(
        num=1,
        kicker="VUE D'ENSEMBLE · OVERVIEW",
        title_a="Vue d'ensemble",
        title_b="Overview",
        lead_a="Un espace de travail Rust à trois crates : moteur géométrique pur, couche IA locale ou cloud, et interface Tauri v2 sans bundler.",
        lead_b="A three-crate Rust workspace: pure geometry engine, local or cloud AI layer, and a bundler-free Tauri v2 interface.",
        illu_svg=ILLU_ARCH,
    ))

    # Page 4 — Les choix de départ
    pages.append(render_content_page(
        doc_header=hdr,
        section_kicker="VUE D'ENSEMBLE · OVERVIEW",
        page_kicker="ARCHITECTURE · ARCHITECTURE",
        title_a="Les choix de départ",
        title_b="The starting choices",
        body_a="""
        <div class="lang-tag">FRANÇAIS</div>
        <p>mVECTOR est une appli desktop macOS et Windows construite en Rust (édition 2024) et Tauri v2. Tout le traitement d'image, la segmentation CIELAB, le tracé topologique et les exports SVG, PDF, EPS et DXF tournent en code natif parallélisé avec Rayon.</p>
        <p>L'interface suit le design Flat Round Pastel de Socle, en thème sombre et clair sable, sans framework JavaScript ni étape de build front-end. Les textes existent en 4 langues (fr, en, es, it) dans une table unique de 143 clés.</p>
        <div class="cards-2x2">
          <div class="card"><div class="card-t">Moteur</div><div class="card-b">Rust 2024, Rayon, CIELAB D65, sans service cloud requis.</div></div>
          <div class="card"><div class="card-t">Interface</div><div class="card-b">Tauri v2, HTML/CSS/JS statique, 4 langues, 2 thèmes.</div></div>
          <div class="card"><div class="card-t">IA optionnelle</div><div class="card-b">ONNX local (CoreML / DirectML) et Gemini Interactions API.</div></div>
          <div class="card"><div class="card-t">Exports</div><div class="card-b">SVG 1.1, PDF 1.7, EPS 3.0 et DXF R12 générés en natif.</div></div>
        </div>
        """,
        body_b="""
        <div class="lang-tag">ENGLISH</div>
        <p>mVECTOR is a macOS and Windows desktop app built in Rust (2024 edition) and Tauri v2. All image decoding, CIELAB segmentation, planar tracing and SVG, PDF, EPS and DXF exports run in native Rust parallelized with Rayon.</p>
        <p>The UI follows Socle's Flat Round Pastel design, in dark and sand-light themes, with no JavaScript framework or front-end bundler. All strings exist in 4 languages (fr, en, es, it) in a single 143-key table.</p>
        <div class="cards-2x2">
          <div class="card"><div class="card-t">Engine</div><div class="card-b">Rust 2024, Rayon, CIELAB D65, no cloud service required.</div></div>
          <div class="card"><div class="card-t">Interface</div><div class="card-b">Tauri v2, static HTML/CSS/JS, 4 languages, 2 themes.</div></div>
          <div class="card"><div class="card-t">Optional AI</div><div class="card-b">Local ONNX (CoreML / DirectML) and Gemini Interactions API.</div></div>
          <div class="card"><div class="card-t">Exports</div><div class="card-b">Native SVG 1.1, PDF 1.7, EPS 3.0 and DXF R12 writers.</div></div>
        </div>
        """,
        page_num=4,
    ))

    # Page 5 — Les fichiers et leur rôle
    pages.append(render_content_page(
        doc_header=hdr,
        section_kicker="VUE D'ENSEMBLE · OVERVIEW",
        page_kicker="ARCHITECTURE · ARCHITECTURE",
        title_a="Les crates et leurs fichiers",
        title_b="Crates and files",
        body_a="""
        <table class="ed-table wrap-first">
          <thead><tr><th>FICHIER / CRATE</th><th>RÔLE</th></tr></thead>
          <tbody>
            <tr><td>mvector-core/io.rs</td><td>Décodage 14 formats (PNG, JPEG, WebP, PSD, HEIC/PDF via <code>sips</code>), aperçu 2400 px</td></tr>
            <tr><td>color.rs · preprocess.rs</td><td>Conversion sRGB ↔ CIELAB D65, recadrage, lasso, sur-échantillonnage Lanczos3, filtre bilatéral</td></tr>
            <tr><td>segment.rs</td><td>Suppression de fond, isolation logo CIELAB, texte Sauvola O(N), baguette magique, K-Means++</td></tr>
            <tr><td>analyze.rs</td><td>Mode Automatique : classification en 6 profils et calcul des paramètres optimaux</td></tr>
            <tr><td>vectorize/deepcurve.rs</td><td>Graphe planaire topologique (zéro espace), lissage sous-pixel, courbes cubiques de Schneider</td></tr>
            <tr><td>vtracer_engine.rs</td><td>Intégration VTracer 0.6, gestion exacte de l'offset, fusion perceptuelle CIELAB</td></tr>
            <tr><td>potrace_centerline.rs</td><td>Binarisation d'Otsu, silhouettes Potrace et squelettisation Zhang-Suen</td></tr>
            <tr><td>export/mod.rs</td><td>Générateurs natifs SVG, PDF 1.7, EPS 3.0 et DXF R12</td></tr>
            <tr><td>mvector-ai</td><td>Catalogue ONNX (BiRefNet, SAM 2.1, RMBG-1.4) et client REST Gemini Redessin IA</td></tr>
            <tr><td>src-tauri · ui/</td><td>Commandes async, événements <code>process-progress</code>, Studio zoom/pan, 143 clés i18n</td></tr>
          </tbody>
        </table>
        """,
        body_b="""
        <table class="ed-table wrap-first">
          <thead><tr><th>FILE / CRATE</th><th>ROLE</th></tr></thead>
          <tbody>
            <tr><td>mvector-core/io.rs</td><td>14-format decoder (PNG, JPEG, WebP, PSD, HEIC/PDF via <code>sips</code>), 2400 px preview</td></tr>
            <tr><td>color.rs · preprocess.rs</td><td>sRGB ↔ CIELAB D65 math, crop, lasso, Lanczos3 upscaling, parallel bilateral filter</td></tr>
            <tr><td>segment.rs</td><td>Background removal, CIELAB logo isolation, O(N) Sauvola text, magic wand, K-Means++</td></tr>
            <tr><td>analyze.rs</td><td>Automatic Mode: 6-profile classifier and optimal parameter synthesis</td></tr>
            <tr><td>vectorize/deepcurve.rs</td><td>Planar topological graph (zero gaps), sub-pixel smoothing, Schneider cubic Bézier fitting</td></tr>
            <tr><td>vtracer_engine.rs</td><td>VTracer 0.6 spline backend, exact offset translation, perceptual CIELAB merging</td></tr>
            <tr><td>potrace_centerline.rs</td><td>Otsu thresholding, Potrace silhouettes and Zhang-Suen centerline thinning</td></tr>
            <tr><td>export/mod.rs</td><td>Native SVG, PDF 1.7, EPS 3.0 and DXF R12 emitters</td></tr>
            <tr><td>mvector-ai</td><td>ONNX manager (BiRefNet, SAM 2.1, RMBG-1.4) and Gemini AI Redraw REST client</td></tr>
            <tr><td>src-tauri · ui/</td><td>Async commands, <code>process-progress</code> events, zoom/pan Studio, 143 i18n keys</td></tr>
          </tbody>
        </table>
        """,
        page_num=5,
    ))

    # Page 6 — Chapitre 2
    pages.append(render_chapter(
        num=2,
        kicker="PIPELINE · PIPELINE",
        title_a="Pipeline et données",
        title_b="Pipeline and data",
        lead_a="De l'image brute au tracé vectoriel propre : un flux non destructif avec historique 40 états et progression temps réel.",
        lead_b="From raw pixels to clean vector paths: a non-destructive flow with 40-step history and live progress reporting.",
        illu_svg=ILLU_FLOW,
    ))

    # Page 7 — Ce qui est stocké, comment ça circule
    pages.append(render_content_page(
        doc_header=hdr,
        section_kicker="PIPELINE · PIPELINE",
        page_kicker="DONNÉES · DATA",
        title_a="Modèle de données et état",
        title_b="Data model and state",
        body_a="""
        <h2 class="sec-h2">Structures principales</h2>
        <pre class="code-block">AppState {
  current_image: Option&lt;RgbaImage&gt;,
  source_path: Option&lt;PathBuf&gt;,
  last_document: Option&lt;VectorDocument&gt;,
  last_svg: Option&lt;String&gt;,
}
VectorDocument { width, height, paths: Vec&lt;VectorPath&gt;, stats }
VectorPath { color: [u8; 4], segments: Vec&lt;PathSegment&gt;, closed }
VectorizeOptions {
  engine, mode, auto_mode, max_colors, precision,
  despeckle, smoothing, remove_bg, crop_rect, lasso_polygon
}</pre>
        <h2 class="sec-h2">Stockage local et IPC</h2>
        <p>L'état applicatif reste en mémoire côté Rust (<code>Mutex&lt;AppState&gt;</code>) et chaque commande lourde s'exécute sur un thread dédié via <code>tauri::async_runtime::spawn_blocking</code>. Les préférences (langue, thème, clé API optionnelle) résident dans <code>localStorage</code> et les modèles ONNX dans <code>~/Library/Application Support/mVECTOR/models/</code>.</p>
        """,
        body_b="""
        <h2 class="sec-h2">Core structures</h2>
        <pre class="code-block">AppState {
  current_image: Option&lt;RgbaImage&gt;,
  source_path: Option&lt;PathBuf&gt;,
  last_document: Option&lt;VectorDocument&gt;,
  last_svg: Option&lt;String&gt;,
}
VectorDocument { width, height, paths: Vec&lt;VectorPath&gt;, stats }
VectorPath { color: [u8; 4], segments: Vec&lt;PathSegment&gt;, closed }
VectorizeOptions {
  engine, mode, auto_mode, max_colors, precision,
  despeckle, smoothing, remove_bg, crop_rect, lasso_polygon
}</pre>
        <h2 class="sec-h2">Local storage and IPC</h2>
        <p>Runtime state lives in Rust memory (<code>Mutex&lt;AppState&gt;</code>) and every heavy command runs on a worker thread via <code>tauri::async_runtime::spawn_blocking</code>. Preferences (language, theme, optional API key) live in <code>localStorage</code> and ONNX models in <code>~/Library/Application Support/mVECTOR/models/</code>.</p>
        """,
        page_num=7,
    ))

    # Page 8 — Flux d'une vectorisation
    pages.append(render_content_page(
        doc_header=hdr,
        section_kicker="PIPELINE · PIPELINE",
        page_kicker="PIPELINE · PIPELINE",
        title_a="Flux d'une vectorisation",
        title_b="Flow of a vectorization",
        body_a="""
        <div class="steps">
          <div class="step-row"><div class="step-num">1</div><div class="step-txt"><strong>Décodage :</strong> ouverture par glisser-déposer natif (<code>onDragDropEvent</code>) ou sélecteur. Les formats HEIC, AVIF et PDF basculent sur <code>sips</code> sous macOS. Un aperçu PNG 2400 px est renvoyé au Studio.</div></div>
          <div class="step-row"><div class="step-num">2</div><div class="step-txt"><strong>Prétraitement :</strong> application du recadrage, du masque lasso et du sur-échantillonnage Lanczos3 (×4 sous 220 px, ×2 sous 440 px) suivi d'un masque flou pour récupérer les contours nets.</div></div>
          <div class="step-row"><div class="step-num">3</div><div class="step-txt"><strong>Analyse et segmentation :</strong> le Mode Automatique mesure transparence, saturation, bruit et palette CIELAB, choisit l'un des 6 profils et isole fond, logo ou texte.</div></div>
          <div class="step-row"><div class="step-num">4</div><div class="step-txt"><strong>Tracé et export :</strong> génération des courbes cubiques (DeepCurve, VTracer ou Potrace), sérialisation SVG transmise au canvas et mise en cache de <code>VectorDocument</code> pour l'export PDF, EPS ou DXF instantané.</div></div>
        </div>
        """,
        body_b="""
        <div class="steps">
          <div class="step-row"><div class="step-num">1</div><div class="step-txt"><strong>Decoding:</strong> opened via native drag-and-drop (<code>onDragDropEvent</code>) or file picker. HEIC, AVIF and PDF fall back to macOS <code>sips</code>. A 2400 px PNG preview is returned to the Studio.</div></div>
          <div class="step-row"><div class="step-num">2</div><div class="step-txt"><strong>Preprocessing:</strong> applies crop rectangle, polygon lasso mask and Lanczos3 upscaling (4× under 220 px, 2× under 440 px) with unsharp masking to sharpen edges.</div></div>
          <div class="step-row"><div class="step-num">3</div><div class="step-txt"><strong>Analysis and segmentation:</strong> Automatic Mode measures alpha coverage, chroma, noise and CIELAB palette, picks one of 6 profiles and isolates background, logo or text.</div></div>
          <div class="step-row"><div class="step-num">4</div><div class="step-txt"><strong>Tracing and export:</strong> fits cubic Bézier curves (DeepCurve, VTracer or Potrace), returns the SVG to the canvas and caches <code>VectorDocument</code> for instant PDF, EPS or DXF export.</div></div>
        </div>
        """,
        page_num=8,
    ))

    # Page 9 — Chapitre 3
    pages.append(render_chapter(
        num=3,
        kicker="ALGORITHMES · ALGORITHMS",
        title_a="Algorithmes et Mode Auto",
        title_b="Algorithms and Auto Mode",
        lead_a="Graphe planaire sans interstice, ajustement de courbes cubiques de Schneider et classification perceptuelle en six profils.",
        lead_b="Gap-free planar graph, Philip Schneider cubic Bézier fitting and six-profile perceptual classification.",
        illu_svg=ILLU_SCALE,
    ))

    # Page 10 — Les 3 moteurs et le Mode Automatique
    pages.append(render_content_page(
        doc_header=hdr,
        section_kicker="ALGORITHMES · ALGORITHMS",
        page_kicker="MOTEURS · ENGINES",
        title_a="Moteurs et profils automatiques",
        title_b="Engines and automatic profiles",
        body_a="""
        <table class="ed-table wrap-first">
          <thead><tr><th>PROFIL AUTO</th><th>STRATÉGIE ET MOTEUR</th></tr></thead>
          <tbody>
            <tr><td>TransparentGraphic</td><td>PNG détouré : préservation alpha, fond conservé, <code>DeepCurve</code> ou <code>VTracer</code> selon la palette</td></tr>
            <tr><td>LineArt</td><td>Dessin au trait / croquis : binarisation adaptative, <code>Potrace</code> silhouette ou trait central Zhang-Suen</td></tr>
            <tr><td>Typography</td><td>Texte et logotypes : seuillage local de Sauvola O(N) par images intégrales, courbes tendues</td></tr>
            <tr><td>FlatLogo</td><td>Logo en aplats (ΔE ≥ 20, ≤ 12 couleurs) : K-Means++ CIELAB et graphe planaire <code>DeepCurve</code></td></tr>
            <tr><td>Illustration</td><td>Affiche, icône riche ou dégradé : filtre bilatéral léger, <code>VTracer</code> splines + fusion ΔE &lt; 10</td></tr>
            <tr><td>PhotoSubject</td><td>Photographie : détourage sujet, quantification perceptuelle étendue, <code>VTracer</code> haute fidélité</td></tr>
          </tbody>
        </table>
        <div class="callout">
          <strong>Banc d'essai vérifié :</strong> 20/20 profils synthétiques classés exactement (<code>tests/auto_benchmark.rs</code>) et 12/12 images réelles du web validées sans fuite de couleur ni artefacts.
        </div>
        """,
        body_b="""
        <table class="ed-table wrap-first">
          <thead><tr><th>AUTO PROFILE</th><th>STRATEGY AND ENGINE</th></tr></thead>
          <tbody>
            <tr><td>TransparentGraphic</td><td>Alpha PNG: keeps transparency intact, routes to <code>DeepCurve</code> or <code>VTracer</code> by palette size</td></tr>
            <tr><td>LineArt</td><td>Ink drawing / sketch: adaptive binarization, <code>Potrace</code> silhouette or Zhang-Suen centerline</td></tr>
            <tr><td>Typography</td><td>Text and wordmarks: O(N) Sauvola local thresholding via integral images, tight corners</td></tr>
            <tr><td>FlatLogo</td><td>Flat color logo (ΔE ≥ 20, ≤ 12 colors): CIELAB K-Means++ and planar <code>DeepCurve</code> graph</td></tr>
            <tr><td>Illustration</td><td>Poster, rich icon or gradients: light bilateral filter, <code>VTracer</code> splines + ΔE &lt; 10 merge</td></tr>
            <tr><td>PhotoSubject</td><td>Photograph: subject isolation, extended perceptual palette, high-fidelity <code>VTracer</code></td></tr>
          </tbody>
        </table>
        <div class="callout">
          <strong>Verified benchmark:</strong> 20/20 synthetic profiles classified accurately (<code>tests/auto_benchmark.rs</code>) and 12/12 real-world web images validated with zero color bleed.
        </div>
        """,
        page_num=10,
    ))

    # Page 11 — DeepCurve et Studio
    pages.append(render_content_page(
        doc_header=hdr,
        section_kicker="ALGORITHMES · ALGORITHMS",
        page_kicker="GÉOMÉTRIE · GEOMETRY",
        title_a="DeepCurve et rendu Studio",
        title_b="DeepCurve and Studio canvas",
        body_a="""
        <p><code>DeepCurve</code> extrait les frontières exactes entre régions quantifiées sur un graphe planaire partagé : deux formes adjacentes réutilisent la même arête orientée, ce qui élimine définitivement les fentes blanches d'anti-crénelage entre aplats. Chaque chaîne subit 6 passes de lissage sous-pixel borné (±0,52 px), une détection d'angles multi-échelle et un ajustement cubique de Schneider avec 4 itérations de Newton-Raphson.</p>
        """ + studio_mockup_svg("fr") + """
        <div class="caption">Le Studio en mode sombre : zoom pixel réel (15 % à 1600 %) ancré sous le pointeur, comparaison avant/après et inspecteur Flat Round Pastel.</div>
        """,
        body_b="""
        <p><code>DeepCurve</code> extracts exact boundaries between quantized regions on a shared planar graph: adjacent shapes reuse the exact same directed edge, eliminating anti-aliasing white seams between flat colors. Each chain runs 6 bounded sub-pixel smoothing passes (±0.52 px), multi-scale corner detection and Philip Schneider cubic fitting with 4 Newton-Raphson iterations.</p>
        """ + studio_mockup_svg("en") + """
        <div class="caption">The Studio in dark mode: true-pixel zoom (15% to 1600%) anchored under the cursor, split comparison and Flat Round Pastel inspector.</div>
        """,
        page_num=11,
    ))

    # Page 12 — Chapitre 4
    pages.append(render_chapter(
        num=4,
        kicker="IA & MODÈLES · AI & MODELS",
        title_a="Redessin IA et modèles",
        title_b="AI Redraw and models",
        lead_a="Détourage neuronal local optionnel via ONNX et redessin vectoriel haute définition via l'API Gemini Interactions.",
        lead_b="Optional local neural cutouts via ONNX and high-definition vector redraw via the Gemini Interactions API.",
        illu_svg=ILLU_AUDIT,
    ))

    # Page 13 — Modèles locaux et Redessin IA
    pages.append(render_content_page(
        doc_header=hdr,
        section_kicker="IA & MODÈLES · AI & MODELS",
        page_kicker="MODÈLES · MODELS",
        title_a="Modèles locaux et API Gemini",
        title_b="Local models and Gemini API",
        body_a="""
        <h2 class="sec-h2">Modèles ONNX locaux (optionnels)</h2>
        <table class="ed-table wrap-first">
          <thead><tr><th>MODÈLE</th><th>TAILLE</th><th>USAGE</th></tr></thead>
          <tbody>
            <tr><td>RMBG-1.4 Quantifié</td><td>~44 Mo</td><td>Détourage rapide sans authentification (Hugging Face public)</td></tr>
            <tr><td>BiRefNet Pro FP16</td><td>~440 Mo</td><td>Détourage haute précision (cheveux, contours complexes)</td></tr>
            <tr><td>SAM 2.1 Tiny</td><td>~155 Mo</td><td>Segmentation interactive par zone ou point</td></tr>
          </tbody>
        </table>
        <h2 class="sec-h2">Redessin IA (Gemini)</h2>
        <p>Le module <code>mvector-ai/src/redraw.rs</code> appelle <code>POST /v1beta/interactions</code> avec <code>response_modalities: ["image"]</code> (modèles <code>gemini-nano-banana-2.1</code>, <code>gemini-3-pro-image</code> ou <code>gemini-3.1-flash-lite-image</code> en 1K ou 2K) pour reconstruire un logo flou ou pixelisé avant vectorisation.</p>
        <div class="callout">La clé API Gemini reste strictement locale sur la machine de l'utilisateur et n'est jamais journalisée ni incluse dans un export.</div>
        """,
        body_b="""
        <h2 class="sec-h2">Local ONNX models (optional)</h2>
        <table class="ed-table wrap-first">
          <thead><tr><th>MODEL</th><th>SIZE</th><th>USE CASE</th></tr></thead>
          <tbody>
            <tr><td>RMBG-1.4 Quantized</td><td>~44 MB</td><td>Fast background removal without auth (public Hugging Face)</td></tr>
            <tr><td>BiRefNet Pro FP16</td><td>~440 MB</td><td>High-precision matting (hair, complex silhouettes)</td></tr>
            <tr><td>SAM 2.1 Tiny</td><td>~155 MB</td><td>Interactive point or region segmentation</td></tr>
          </tbody>
        </table>
        <h2 class="sec-h2">AI Redraw (Gemini)</h2>
        <p><code>mvector-ai/src/redraw.rs</code> calls <code>POST /v1beta/interactions</code> with <code>response_modalities: ["image"]</code> (<code>gemini-nano-banana-2.1</code>, <code>gemini-3-pro-image</code> or <code>gemini-3.1-flash-lite-image</code> in 1K or 2K) to rebuild a blurry or low-res logo before tracing.</p>
        <div class="callout">The Gemini API key stays strictly local on the user's machine and is never logged or embedded in any export.</div>
        """,
        page_num=13,
    ))

    # Page 14 — Pièges rencontrés et garde-fous
    pages.append(render_content_page(
        doc_header=hdr,
        section_kicker="IA & MODÈLES · AI & MODELS",
        page_kicker="FIABILITÉ · RELIABILITY",
        title_a="Pièges rencontrés et garde-fous",
        title_b="Traps hit and safeguards",
        body_a="""
        <div class="callout">
          Aucune image n'est envoyée sur le réseau sans clic explicite sur « Redessin IA ». Toute la vectorisation de base fonctionne hors ligne.
        </div>
        <h2 class="sec-h2">Points de vigilance résolus</h2>
        <ul class="ed-list">
          <li><strong>Offset VTracer :</strong> <code>vtracer::convert</code> renvoie un tuple <code>(String, PointF64)</code> ; ignorer l'offset décale les formes par rapport au recadrage.</li>
          <li><strong>Zoom net sur Retina :</strong> <code>transform: scale()</code> floute le SVG ; le Studio redimensionne les dimensions CSS réelles de <code>#artboard</code> ancrées sous le pointeur.</li>
          <li><strong>Point d'entrée Gemini :</strong> <code>response_modalities</code> exige <code>/v1beta/interactions</code> (400 sur <code>/v1/interactions</code>).</li>
          <li><strong>Icône macOS Tahoe :</strong> une marge transparente dans l'icône génère un cadre noir système ; le PNG 1024×1024 plein fond <code>#a6b5fc</code> règle le problème.</li>
          <li><strong>APFS insensible à la casse :</strong> la règle <code>.gitignore</code> doit cibler <code>/Icon?</code> et non <code>Icon?</code> pour ne pas masquer <code>src-tauri/icons</code>.</li>
        </ul>
        """,
        body_b="""
        <div class="callout">
          No image leaves the Mac unless the user explicitly clicks “AI Redraw”. All core vectorization runs completely offline.
        </div>
        <h2 class="sec-h2">Solved pitfalls</h2>
        <ul class="ed-list">
          <li><strong>VTracer offset:</strong> <code>vtracer::convert</code> returns a <code>(String, PointF64)</code> tuple; dropping the offset shifts paths relative to the crop box.</li>
          <li><strong>Crisp Retina zoom:</strong> <code>transform: scale()</code> blurs SVG; the Studio resizes <code>#artboard</code> real CSS width/height anchored under the pointer.</li>
          <li><strong>Gemini endpoint:</strong> <code>response_modalities</code> requires <code>/v1beta/interactions</code> (returns 400 on <code>/v1/interactions</code>).</li>
          <li><strong>macOS Tahoe icon:</strong> transparent padding produces a system black frame; a full-bleed <code>#a6b5fc</code> 1024×1024 PNG resolves it.</li>
          <li><strong>Case-insensitive APFS:</strong> <code>.gitignore</code> must anchor <code>/Icon?</code> so it never hides <code>src-tauri/icons</code>.</li>
        </ul>
        """,
        page_num=14,
    ))

    # Page 15 — Chapitre 5
    pages.append(render_chapter(
        num=5,
        kicker="LIVRAISON · RELEASE",
        title_a="Construire et publier",
        title_b="Build and release",
        lead_a="Une copie de développement pour tester, la version installée pour contrôler, la notarisation Apple et la release GitHub seulement sur demande.",
        lead_b="A development copy to test, the installed copy to verify, Apple notarization and GitHub release only on request.",
        illu_svg=ILLU_RELEASE,
    ))

    # Page 16 — Compilation, signature et marche à suivre
    pages.append(render_content_page(
        doc_header=hdr,
        section_kicker="LIVRAISON · RELEASE",
        page_kicker="LIVRAISON · RELEASE",
        title_a="De la compilation à la publication",
        title_b="From build to release",
        body_a="""
        <h2 class="sec-h2">Tests et compilation</h2>
        <pre class="code-block">cargo test --offline -p mvector-core
./build_dev.sh       # mVECTOR Dev.app (test isolé)
./build.sh           # installation locale signée Developer ID
./release.sh         # notarisation Apple + archive mVECTOR.zip</pre>
        <h2 class="sec-h2">Marche à suivre</h2>
        <div class="steps">
          <div class="step-row"><div class="step-num">1</div><div class="step-txt">Modifier le code, lancer les tests unitaires et le banc d'essai <code>auto_benchmark</code>, puis vérifier dans <code>mVECTOR Dev.app</code> en arrière-plan (<code>open -g</code>).</div></div>
          <div class="step-row"><div class="step-num">2</div><div class="step-txt">Mettre à jour la copie installée dans <code>~/Applications/Applications Personnelles/mVECTOR.app</code> avec <code>./build.sh</code>.</div></div>
          <div class="step-row"><div class="step-num">3</div><div class="step-txt">Sur validation explicite : <code>./release.sh</code> (notarisation Apple + agrafage), mise à jour du catalogue <code>mHUB</code>, commit, tag et publication GitHub.</div></div>
        </div>
        """,
        body_b="""
        <h2 class="sec-h2">Tests and build</h2>
        <pre class="code-block">cargo test --offline -p mvector-core
./build_dev.sh       # mVECTOR Dev.app (isolated test)
./build.sh           # local install signed with Developer ID
./release.sh         # Apple notarization + mVECTOR.zip archive</pre>
        <h2 class="sec-h2">Workflow</h2>
        <div class="steps">
          <div class="step-row"><div class="step-num">1</div><div class="step-txt">Edit code, run unit tests and <code>auto_benchmark</code>, then verify in <code>mVECTOR Dev.app</code> in the background (<code>open -g</code>).</div></div>
          <div class="step-row"><div class="step-num">2</div><div class="step-txt">Update the installed copy in <code>~/Applications/Applications Personnelles/mVECTOR.app</code> with <code>./build.sh</code>.</div></div>
          <div class="step-row"><div class="step-num">3</div><div class="step-txt">On explicit approval: <code>./release.sh</code> (Apple notarization + stapling), <code>mHUB</code> catalogue refresh, commit, tag and GitHub release.</div></div>
        </div>
        """,
        page_num=16,
    ))

    # Page 17 — Pistes et licence
    pages.append(render_content_page(
        doc_header=hdr,
        section_kicker="ÉVOLUTION · NEXT STEPS",
        page_kicker="ÉVOLUTION · NEXT STEPS",
        title_a="Pistes et licence",
        title_b="Ideas and license",
        body_a=f"""
        <h2 class="sec-h2">Pistes</h2>
        <ul class="ed-list">
          <li>Traitement par lots (dossier complet vers SVG ou PDF en un clic).</li>
          <li>Éditeur direct de nœuds et de poignées Bézier dans le Studio.</li>
          <li>Export de calques nommés par couleur pour Illustrator, Affinity et Figma.</li>
          <li>Support natif Windows signé (installeur MSIX / NSIS avec DirectML).</li>
        </ul>
        <div class="toolkit-row">
          <img class="toolkit-icon" src="{icon_uri}" alt="mVECTOR"/>
          <div class="toolkit-txt">mVECTOR fait partie du DESKTOP MAC TOOLKIT.</div>
        </div>
        <div class="lang-tag">FRANÇAIS</div>
        <p>Licence <strong>MIT</strong>, en l'état et sans garantie. Code : <strong>{REPO_URL}</strong>.</p>
        <div class="callout">
          <strong>♥ Soutenir le projet :</strong> facultatif, aucune fonction bloquée. Lien dans la fenêtre « À propos » : {SPONSORS_URL}.
        </div>
        """,
        body_b=f"""
        <h2 class="sec-h2">Ideas</h2>
        <ul class="ed-list">
          <li>Batch processing (convert an entire folder to SVG or PDF in one click).</li>
          <li>Direct Bézier node and tangent handle editor inside the Studio.</li>
          <li>Named color layers export for Illustrator, Affinity and Figma.</li>
          <li>Signed Windows build (MSIX / NSIS installer with DirectML acceleration).</li>
        </ul>
        <div class="toolkit-row">
          <img class="toolkit-icon" src="{icon_uri}" alt="mVECTOR"/>
          <div class="toolkit-txt">mVECTOR is part of the DESKTOP MAC TOOLKIT.</div>
        </div>
        <div class="lang-tag">ENGLISH</div>
        <p><strong>MIT</strong> license, as is and without warranty. Code: <strong>{REPO_URL}</strong>.</p>
        <div class="callout">
          <strong>♥ Support the project:</strong> optional, no feature locked. Link in the “About” window: {SPONSORS_URL}.
        </div>
        """,
        page_num=17,
    ))

    return wrap_html("mVECTOR — Document de développement / Development document", "".join(pages))


# =============================================================================
# DOCUMENT 2 : GUIDE UTILISATEUR (FR | EN)
# =============================================================================

def build_guide_fr_en(icon_uri: str) -> str:
    hdr = "mVECTOR · GUIDE UTILISATEUR · USER GUIDE"
    pages = []

    pages.append(render_cover(
        sub_a="Guide utilisateur",
        sub_b="User guide",
        lead_a="Vectorisation locale de haute précision pour logos, illustrations, typographies et photos. Prise en main, outils de sélection, Mode Automatique, Redessin IA et exports.",
        lead_b="High-precision local vectorization for logos, illustrations, typography and photos. Getting started, selection tools, Automatic Mode, AI Redraw and exports.",
        date_a=DATE_FR,
        date_b=DATE_EN,
    ))

    pages.append(render_toc(
        kicker="SOMMAIRE · CONTENTS",
        title_a="Sommaire",
        title_b="Contents",
        entries=[
            (1, "Prise en main et Studio", "Getting started and Studio", 3),
            (2, "Importer et préparer", "Import and prepare", 6),
            (3, "Modes et réglages", "Modes and settings", 8),
            (4, "Redessin IA et modèles", "AI Redraw and models", 11),
            (5, "Exports et raccourcis", "Exports and shortcuts", 13),
        ],
    ))

    # Ch 1
    pages.append(render_chapter(
        num=1,
        kicker="DÉMARRAGE · GETTING STARTED",
        title_a="Prise en main et Studio",
        title_b="Getting started and Studio",
        lead_a="Déposez une image, laissez le Mode Automatique régler la vectorisation et exportez un fichier propre en quelques secondes.",
        lead_b="Drop an image, let Automatic Mode tune the trace and export a clean vector file in seconds.",
        illu_svg=ILLU_ARCH,
    ))

    # Page 4
    pages.append(render_content_page(
        doc_header=hdr,
        section_kicker="DÉMARRAGE · GETTING STARTED",
        page_kicker="PRÉSENTATION · OVERVIEW",
        title_a="Pourquoi mVECTOR",
        title_b="Why mVECTOR",
        body_a="""
        <div class="lang-tag">FRANÇAIS</div>
        <p>mVECTOR transforme n'importe quelle image bitmap en courbes de Bézier propres, directement sur votre Mac, sans abonnement ni envoi obligatoire sur un serveur distant.</p>
        <p>L'interface existe en français, anglais, espagnol et italien, avec un thème Sombre et un thème Clair sable sélectionnables dans les Réglages.</p>
        <div class="cards-2x2">
          <div class="card"><div class="card-t">100 % local</div><div class="card-b">Traitement natif Rust, rapide et confidentiel sur Apple Silicon.</div></div>
          <div class="card"><div class="card-t">Mode Automatique</div><div class="card-b">Détecte le type d'image (logo, trait, texte, photo) et règle tout.</div></div>
          <div class="card"><div class="card-t">Zéro interstice</div><div class="card-b">Le moteur DeepCurve partage les bords entre aplats voisins.</div></div>
          <div class="card"><div class="card-t">4 formats natifs</div><div class="card-b">SVG, PDF vectoriel, EPS 3.0 et DXF R12 (CAO / découpe).</div></div>
        </div>
        """,
        body_b="""
        <div class="lang-tag">ENGLISH</div>
        <p>mVECTOR turns any bitmap image into crisp Bézier curves directly on your Mac, with no subscription and no mandatory cloud upload.</p>
        <p>The interface is available in French, English, Spanish and Italian, with Dark and Sand Light themes selectable in Settings.</p>
        <div class="cards-2x2">
          <div class="card"><div class="card-t">100% local</div><div class="card-b">Native Rust engine, fast and private on Apple Silicon.</div></div>
          <div class="card"><div class="card-t">Automatic Mode</div><div class="card-b">Detects image type (logo, line art, text, photo) and tunes parameters.</div></div>
          <div class="card"><div class="card-t">Zero gaps</div><div class="card-b">DeepCurve shares exact edges between adjacent color shapes.</div></div>
          <div class="card"><div class="card-t">4 native formats</div><div class="card-b">SVG, vector PDF, EPS 3.0 and DXF R12 (CAD / laser cutting).</div></div>
        </div>
        """,
        page_num=4,
    ))

    # Page 5 — Interface Studio
    pages.append(render_content_page(
        doc_header=hdr,
        section_kicker="DÉMARRAGE · GETTING STARTED",
        page_kicker="INTERFACE · INTERFACE",
        title_a="L'espace de travail Studio",
        title_b="The Studio workspace",
        body_a="""
        <p>La fenêtre s'organise en trois zones : la barre d'outils à gauche (recadrage, lasso, baguette magique, main, Redessin IA), le canvas central avec comparateur avant/après et zoom de 15 % à 1600 %, et l'inspecteur à droite pour les réglages et l'export.</p>
        """ + studio_mockup_svg("fr") + """
        <div class="caption">Maintenez la barre d'espace pour déplacer l'image à la souris ; utilisez la molette ou le pincement pour zoomer sous le curseur.</div>
        """,
        body_b="""
        <p>The window is arranged in three areas: the left tool rail (crop, lasso, magic wand, hand, AI Redraw), the center canvas with split before/after comparison and 15% to 1600% zoom, and the right inspector for settings and export.</p>
        """ + studio_mockup_svg("en") + """
        <div class="caption">Hold Spacebar to pan with the mouse; scroll or pinch to zoom directly under the pointer.</div>
        """,
        page_num=5,
    ))

    # Ch 2
    pages.append(render_chapter(
        num=2,
        kicker="PRÉPARATION · PREPARATION",
        title_a="Importer et préparer",
        title_b="Import and prepare",
        lead_a="Quatorze formats d'entrée acceptés, recadrage précis, détourage au lasso ou à la baguette magique avant de tracer.",
        lead_b="Fourteen input formats supported, precise cropping, lasso or magic wand masking before tracing.",
        illu_svg=ILLU_FLOW,
    ))

    # Page 7 — Importer & outils de sélection
    pages.append(render_content_page(
        doc_header=hdr,
        section_kicker="PRÉPARATION · PREPARATION",
        page_kicker="IMPORT · IMPORT",
        title_a="Formats et outils de sélection",
        title_b="Formats and selection tools",
        body_a="""
        <h2 class="sec-h2">Formats pris en charge</h2>
        <p>PNG, JPEG, WebP, TIFF, BMP, GIF, ICO, TGA, QOI, PSD (aplatis), ainsi que HEIC, AVIF et PDF sous macOS. Glissez le fichier sur la fenêtre ou cliquez sur « Ouvrir une image ».</p>
        <h2 class="sec-h2">Outils de préparation</h2>
        <table class="ed-table wrap-first">
          <thead><tr><th>OUTIL</th><th>EFFET</th></tr></thead>
          <tbody>
            <tr><td>Recadrer</td><td>Isole une zone rectangulaire ; les petits extraits (&lt; 440 px) sont automatiquement sur-échantillonnés avant vectorisation.</td></tr>
            <tr><td>Lasso polygonal</td><td>Trace un contour libre pour ne vectoriser que le sujet à l'intérieur du polygone.</td></tr>
            <tr><td>Baguette magique</td><td>Cliquez sur un fond uni ou une zone de couleur pour la masquer selon la tolérance CIELAB.</td></tr>
            <tr><td>Annuler / Rétablir</td><td>Historique complet de 40 états (<code>⌘Z</code> / <code>⇧⌘Z</code>) sur tous les outils.</td></tr>
          </tbody>
        </table>
        """,
        body_b="""
        <h2 class="sec-h2">Supported formats</h2>
        <p>PNG, JPEG, WebP, TIFF, BMP, GIF, ICO, TGA, QOI, PSD (flattened), plus HEIC, AVIF and PDF on macOS. Drop any file onto the window or click “Open image”.</p>
        <h2 class="sec-h2">Preparation tools</h2>
        <table class="ed-table wrap-first">
          <thead><tr><th>TOOL</th><th>EFFECT</th></tr></thead>
          <tbody>
            <tr><td>Crop</td><td>Isolates a rectangular area; small crops (&lt; 440 px) are automatically upscaled before tracing.</td></tr>
            <tr><td>Polygon lasso</td><td>Draws a freeform polygon so only the subject inside is vectorized.</td></tr>
            <tr><td>Magic wand</td><td>Clicks on a solid background or color region to mask it using CIELAB tolerance.</td></tr>
            <tr><td>Undo / Redo</td><td>Full 40-step history (<code>⌘Z</code> / <code>⇧⌘Z</code>) across all tools.</td></tr>
          </tbody>
        </table>
        """,
        page_num=7,
    ))

    # Ch 3
    pages.append(render_chapter(
        num=3,
        kicker="VECTORISATION · VECTORIZATION",
        title_a="Modes et réglages",
        title_b="Modes and settings",
        lead_a="Un Mode Automatique qui choisit le bon profil, et des réglages fins dès que vous voulez reprendre la main.",
        lead_b="An Automatic Mode that picks the right profile, plus fine controls whenever you want full manual override.",
        illu_svg=ILLU_SCALE,
    ))

    # Page 9 — Mode Automatique & moteurs
    pages.append(render_content_page(
        doc_header=hdr,
        section_kicker="VECTORISATION · VECTORIZATION",
        page_kicker="MODES · MODES",
        title_a="Choisir son mode",
        title_b="Choosing a mode",
        body_a="""
        <p>Par défaut, <strong>Mode Automatique</strong> analyse l'image (transparence, couleurs dominantes, contraste, bruit) et affiche le profil retenu dans l'inspecteur. Vous pouvez le désactiver à tout moment pour régler manuellement.</p>
        <table class="ed-table wrap-first">
          <thead><tr><th>MOTEUR</th><th>QUAND L'UTILISER</th></tr></thead>
          <tbody>
            <tr><td>DeepCurve (recommandé)</td><td>Logos, icônes, typographies et aplats : courbes de Bézier cubiques sans aucun interstice entre deux couleurs.</td></tr>
            <tr><td>VTracer</td><td>Illustrations riches, affiches, dégradés et photographies comportant de nombreuses nuances.</td></tr>
            <tr><td>Potrace / Trait central</td><td>Croquis, plans techniques, signatures et gravures laser (silhouette ou squelette mono-trait).</td></tr>
          </tbody>
        </table>
        """,
        body_b="""
        <p>By default, <strong>Automatic Mode</strong> inspects the image (alpha, dominant colors, contrast, noise) and displays the detected profile in the inspector. Turn it off at any time for full manual control.</p>
        <table class="ed-table wrap-first">
          <thead><tr><th>ENGINE</th><th>WHEN TO USE IT</th></tr></thead>
          <tbody>
            <tr><td>DeepCurve (recommended)</td><td>Logos, icons, typography and flat shapes: cubic Bézier curves with zero seams between colors.</td></tr>
            <tr><td>VTracer</td><td>Rich illustrations, posters, gradients and photographs with many color tones.</td></tr>
            <tr><td>Potrace / Centerline</td><td>Sketches, technical drawings, signatures and laser engraving (silhouette or single-stroke skeleton).</td></tr>
          </tbody>
        </table>
        """,
        page_num=9,
    ))

    # Page 10 — Réglages fins
    pages.append(render_content_page(
        doc_header=hdr,
        section_kicker="VECTORISATION · VECTORIZATION",
        page_kicker="RÉGLAGES · SETTINGS",
        title_a="Réglages manuels clés",
        title_b="Key manual controls",
        body_a="""
        <table class="ed-table wrap-first">
          <thead><tr><th>PARAMÈTRE</th><th>EFFET SUR LE RENDU</th></tr></thead>
          <tbody>
            <tr><td>Nombre de couleurs</td><td>Limite la palette quantifiée en CIELAB (2 à 64). Moins de couleurs = tracé plus léger et propre.</td></tr>
            <tr><td>Précision</td><td>Contrôle la tolérance d'erreur des courbes de Bézier et la finesse des petits détails.</td></tr>
            <tr><td>Lissage</td><td>Adoucit les marches d'escalier sur les images compressées JPEG tout en préservant les angles vifs.</td></tr>
            <tr><td>Anti-poussière</td><td>Supprime les micro-îlots isolés (en pixels²) pour alléger le SVG final.</td></tr>
            <tr><td>Supprimer le fond</td><td>Retire automatiquement la couleur de bordure dominante pour produire un vecteur transparent.</td></tr>
          </tbody>
        </table>
        <div class="callout">Astuce : pour un logo flou ou très petit, activez le recadrage serré ou utilisez le Redessin IA avant de vectoriser.</div>
        """,
        body_b="""
        <table class="ed-table wrap-first">
          <thead><tr><th>PARAMETER</th><th>VISUAL EFFECT</th></tr></thead>
          <tbody>
            <tr><td>Color count</td><td>Caps the CIELAB quantized palette (2 to 64). Fewer colors produce a cleaner, lighter vector.</td></tr>
            <tr><td>Precision</td><td>Controls Bézier curve error tolerance and how tightly small details are followed.</td></tr>
            <tr><td>Smoothing</td><td>Reduces JPEG stair-stepping while preserving sharp geometric corners.</td></tr>
            <tr><td>Despeckle</td><td>Drops tiny isolated speckles (in px²) to keep the final SVG lean.</td></tr>
            <tr><td>Remove background</td><td>Automatically strips the dominant border color for a transparent vector output.</td></tr>
          </tbody>
        </table>
        <div class="callout">Tip: for a blurry or tiny logo, crop tightly around it or run AI Redraw before vectorizing.</div>
        """,
        page_num=10,
    ))

    # Ch 4
    pages.append(render_chapter(
        num=4,
        kicker="IA & MODÈLES · AI & MODELS",
        title_a="Redessin IA et modèles",
        title_b="AI Redraw and models",
        lead_a="Reconstruisez une source très dégradée grâce au Redessin IA, ou téléchargez des modèles ONNX locaux pour le détourage complexe.",
        lead_b="Rebuild a degraded source with AI Redraw, or download local ONNX models for complex cutouts.",
        illu_svg=ILLU_AUDIT,
    ))

    # Page 12 — Utiliser l'IA
    pages.append(render_content_page(
        doc_header=hdr,
        section_kicker="IA & MODÈLES · AI & MODELS",
        page_kicker="IA · AI",
        title_a="Redessin IA et détourage local",
        title_b="AI Redraw and local cutouts",
        body_a="""
        <h2 class="sec-h2">Redessin IA (Gemini)</h2>
        <div class="steps">
          <div class="step-row"><div class="step-num">1</div><div class="step-txt">Ouvrez <strong>Réglages → Clé API Gemini</strong> et collez votre clé personnelle (stockée uniquement sur votre Mac).</div></div>
          <div class="step-row"><div class="step-num">2</div><div class="step-txt">Cliquez sur <strong>Redessin IA</strong> dans la barre d'outils : choisissez le style (Logo épuré, Illustration, Trait noir, Fidèle) et la définition (1K ou 2K).</div></div>
          <div class="step-row"><div class="step-num">3</div><div class="step-txt">L'image reconstruite remplace la source dans l'historique (annulable avec <code>⌘Z</code>) et se vectorise aussitôt avec des bords nets.</div></div>
        </div>
        <h2 class="sec-h2">Modèles ONNX locaux</h2>
        <p>Dans <strong>Réglages → Modèles IA locaux</strong>, téléchargez <code>RMBG-1.4</code> (44 Mo), <code>BiRefNet Pro</code> ou <code>SAM 2.1 Tiny</code> pour détourer des sujets photographiques hors ligne avec accélération CoreML.</p>
        """,
        body_b="""
        <h2 class="sec-h2">AI Redraw (Gemini)</h2>
        <div class="steps">
          <div class="step-row"><div class="step-num">1</div><div class="step-txt">Open <strong>Settings → Gemini API Key</strong> and paste your personal key (stored strictly on your Mac).</div></div>
          <div class="step-row"><div class="step-num">2</div><div class="step-txt">Click <strong>AI Redraw</strong> in the toolbar: choose a preset (Clean Logo, Illustration, Black Line, Faithful) and resolution (1K or 2K).</div></div>
          <div class="step-row"><div class="step-num">3</div><div class="step-txt">The rebuilt image enters the undo stack (reversible with <code>⌘Z</code>) and vectorizes immediately with crisp edges.</div></div>
        </div>
        <h2 class="sec-h2">Local ONNX models</h2>
        <p>In <strong>Settings → Local AI Models</strong>, download <code>RMBG-1.4</code> (44 MB), <code>BiRefNet Pro</code> or <code>SAM 2.1 Tiny</code> for offline photographic cutouts with CoreML acceleration.</p>
        """,
        page_num=12,
    ))

    # Ch 5
    pages.append(render_chapter(
        num=5,
        kicker="EXPORTS · EXPORTS",
        title_a="Exports et raccourcis",
        title_b="Exports and shortcuts",
        lead_a="Quatre formats vectoriels prêts pour le web, l'impression et la découpe, plus les raccourcis essentiels du Studio.",
        lead_b="Four vector formats ready for web, print and cutting, plus the essential Studio shortcuts.",
        illu_svg=ILLU_RELEASE,
    ))

    # Page 14 — Exports & Raccourcis
    pages.append(render_content_page(
        doc_header=hdr,
        section_kicker="EXPORTS · EXPORTS",
        page_kicker="EXPORTS & RACCOURCIS · EXPORTS & SHORTCUTS",
        title_a="Formats d'export et clavier",
        title_b="Export formats and keyboard",
        body_a="""
        <table class="ed-table wrap-first">
          <thead><tr><th>FORMAT</th><th>USAGE RECOMMANDÉ</th></tr></thead>
          <tbody>
            <tr><td>SVG 1.1</td><td>Web, Figma, Illustrator, Inkscape, icônes évolutives.</td></tr>
            <tr><td>PDF 1.7</td><td>Impression professionnelle, PAO, partage sans perte.</td></tr>
            <tr><td>EPS 3.0</td><td>Flux print traditionnels, broderie et signalétique.</td></tr>
            <tr><td>DXF R12</td><td>Découpe laser, vinyle, CNC, AutoCAD et Fusion 360.</td></tr>
          </tbody>
        </table>
        <h2 class="sec-h2">Raccourcis clavier</h2>
        <table class="ed-table">
          <thead><tr><th>TOUCHE</th><th>ACTION</th></tr></thead>
          <tbody>
            <tr><td><code>⌘O</code> / <code>⌘S</code></td><td>Ouvrir une image / Exporter le vecteur</td></tr>
            <tr><td><code>⌘Z</code> / <code>⇧⌘Z</code></td><td>Annuler / Rétablir (40 états)</td></tr>
            <tr><td><code>Espace</code> + glisser</td><td>Déplacer le canvas (outil Main temporaire)</td></tr>
            <tr><td><code>⌘+</code> / <code>⌘-</code> / <code>⌘0</code></td><td>Zoom avant, arrière, ajuster à la fenêtre</td></tr>
          </tbody>
        </table>
        """,
        body_b="""
        <table class="ed-table wrap-first">
          <thead><tr><th>FORMAT</th><th>RECOMMENDED USE</th></tr></thead>
          <tbody>
            <tr><td>SVG 1.1</td><td>Web, Figma, Illustrator, Inkscape, scalable icons.</td></tr>
            <tr><td>PDF 1.7</td><td>Professional print, layout software, lossless sharing.</td></tr>
            <tr><td>EPS 3.0</td><td>Legacy print workflows, embroidery and signage.</td></tr>
            <tr><td>DXF R12</td><td>Laser cutting, vinyl plotters, CNC, AutoCAD, Fusion 360.</td></tr>
          </tbody>
        </table>
        <h2 class="sec-h2">Keyboard shortcuts</h2>
        <table class="ed-table">
          <thead><tr><th>KEY</th><th>ACTION</th></tr></thead>
          <tbody>
            <tr><td><code>⌘O</code> / <code>⌘S</code></td><td>Open image / Export vector</td></tr>
            <tr><td><code>⌘Z</code> / <code>⇧⌘Z</code></td><td>Undo / Redo (40 states)</td></tr>
            <tr><td><code>Space</code> + drag</td><td>Pan canvas (temporary Hand tool)</td></tr>
            <tr><td><code>⌘+</code> / <code>⌘-</code> / <code>⌘0</code></td><td>Zoom in, zoom out, fit to window</td></tr>
          </tbody>
        </table>
        """,
        page_num=14,
    ))

    # Page 15 — Dépannage & Licence
    pages.append(render_content_page(
        doc_header=hdr,
        section_kicker="SUPPORT · SUPPORT",
        page_kicker="AIDE & LICENCE · HELP & LICENSE",
        title_a="Dépannage et licence",
        title_b="Troubleshooting and license",
        body_a=f"""
        <h2 class="sec-h2">Questions fréquentes</h2>
        <ul class="ed-list">
          <li><strong>Tracé trop chargé :</strong> réduisez le nombre de couleurs ou augmentez légèrement l'anti-poussière.</li>
          <li><strong>Petit logo flou :</strong> recadrez serré autour du logo ou lancez un Redessin IA en 2K.</li>
          <li><strong>Fonds complexes :</strong> utilisez la Baguette magique ou un modèle ONNX local (RMBG-1.4 / BiRefNet).</li>
        </ul>
        <div class="toolkit-row">
          <img class="toolkit-icon" src="{icon_uri}" alt="mVECTOR"/>
          <div class="toolkit-txt">mVECTOR fait partie du DESKTOP MAC TOOLKIT.</div>
        </div>
        <div class="lang-tag">FRANÇAIS</div>
        <p>Licence <strong>MIT</strong>, en l'état et sans garantie. Code : <strong>{REPO_URL}</strong>.</p>
        <div class="callout">
          <strong>♥ Soutenir le projet :</strong> facultatif, aucune fonction bloquée. Lien dans la fenêtre « À propos » : {SPONSORS_URL}.
        </div>
        """,
        body_b=f"""
        <h2 class="sec-h2">Common questions</h2>
        <ul class="ed-list">
          <li><strong>Too many paths:</strong> lower the color count or raise despeckle slightly.</li>
          <li><strong>Blurry small logo:</strong> crop tightly around the logo or run AI Redraw at 2K.</li>
          <li><strong>Complex backgrounds:</strong> use the Magic Wand or a local ONNX model (RMBG-1.4 / BiRefNet).</li>
        </ul>
        <div class="toolkit-row">
          <img class="toolkit-icon" src="{icon_uri}" alt="mVECTOR"/>
          <div class="toolkit-txt">mVECTOR is part of the DESKTOP MAC TOOLKIT.</div>
        </div>
        <div class="lang-tag">ENGLISH</div>
        <p><strong>MIT</strong> license, as is and without warranty. Code: <strong>{REPO_URL}</strong>.</p>
        <div class="callout">
          <strong>♥ Support the project:</strong> optional, no feature locked. Link in the “About” window: {SPONSORS_URL}.
        </div>
        """,
        page_num=15,
    ))

    return wrap_html("mVECTOR — Guide utilisateur / User guide", "".join(pages))


# =============================================================================
# DOCUMENT 3 : GUÍA DE USUARIO / GUIDA UTENTE (ES | IT)
# =============================================================================

def build_guide_es_it(icon_uri: str) -> str:
    hdr = "mVECTOR · GUÍA DE USUARIO · GUIDA UTENTE"
    pages = []

    pages.append(render_cover(
        sub_a="Guía de usuario",
        sub_b="Guida utente",
        lead_a="Vectorización local de alta precisión para logotipos, ilustraciones, tipografías y fotos. Primeros pasos, herramientas de selección, Modo Automático, Redibujo IA y exportación.",
        lead_b="Vettorializzazione locale ad alta precisione per loghi, illustrazioni, tipografie e foto. Primi passi, strumenti di selezione, Modalità Automatica, Ridisegno IA ed esportazione.",
        date_a=DATE_ES,
        date_b=DATE_IT,
    ))

    pages.append(render_toc(
        kicker="ÍNDICE · SOMMARIO",
        title_a="Índice",
        title_b="Sommario",
        entries=[
            (1, "Primeros pasos y Estudio", "Primi passi e Studio", 3),
            (2, "Importar y preparar", "Importare e preparare", 6),
            (3, "Modos y ajustes", "Modalità e regolazioni", 8),
            (4, "Redibujo IA y modelos", "Ridisegno IA e modelli", 10),
            (5, "Exportación y atajos", "Esportazione e scorciatoie", 12),
        ],
    ))

    # Ch 1
    pages.append(render_chapter(
        num=1,
        kicker="INICIO · AVVIO",
        title_a="Primeros pasos y Estudio",
        title_b="Primi passi e Studio",
        lead_a="Arrastra una imagen, deja que el Modo Automático ajuste el trazado y exporta un archivo vectorial limpio en segundos.",
        lead_b="Trascina un'immagine, lascia che la Modalità Automatica regoli il tracciato ed esporta un file vettoriale pulito in pochi secondi.",
        illu_svg=ILLU_ARCH,
    ))

    # Page 4
    pages.append(render_content_page(
        doc_header=hdr,
        section_kicker="INICIO · AVVIO",
        page_kicker="PRESENTACIÓN · PANORAMICA",
        title_a="Por qué mVECTOR",
        title_b="Perché mVECTOR",
        body_a="""
        <div class="lang-tag">ESPAÑOL</div>
        <p>mVECTOR convierte cualquier imagen mapa de bits en curvas de Bézier limpias directamente en tu Mac, sin suscripción ni envío obligatorio a la nube.</p>
        <p>La interfaz está disponible en francés, inglés, español e italiano, con tema Oscuro y Claro arena configurables en Ajustes.</p>
        <div class="cards-2x2">
          <div class="card"><div class="card-t">100 % local</div><div class="card-b">Motor nativo en Rust, rápido y privado en Apple Silicon.</div></div>
          <div class="card"><div class="card-t">Modo Automático</div><div class="card-b">Detecta el tipo de imagen (logo, trazo, texto, foto) y ajusta todo.</div></div>
          <div class="card"><div class="card-t">Cero huecos</div><div class="card-b">DeepCurve comparte bordes exactos entre formas adyacentes.</div></div>
          <div class="card"><div class="card-t">4 formatos nativos</div><div class="card-b">SVG, PDF vectorial, EPS 3.0 y DXF R12 (CAD / láser).</div></div>
        </div>
        """,
        body_b="""
        <div class="lang-tag">ITALIANO</div>
        <p>mVECTOR trasforma qualsiasi immagine bitmap in curve di Bézier pulite direttamente sul tuo Mac, senza abbonamento né caricamento obbligatorio nel cloud.</p>
        <p>L'interfaccia è disponibile in francese, inglese, spagnolo e italiano, con tema Scuro e Chiaro sabbia selezionabili nelle Impostazioni.</p>
        <div class="cards-2x2">
          <div class="card"><div class="card-t">100% locale</div><div class="card-b">Motore nativo in Rust, veloce e privato su Apple Silicon.</div></div>
          <div class="card"><div class="card-t">Modalità Auto</div><div class="card-b">Riconosce il tipo di immagine (logo, tratto, testo, foto) e regola tutto.</div></div>
          <div class="card"><div class="card-t">Zero fessure</div><div class="card-b">DeepCurve condivide i bordi esatti tra campiture adiacenti.</div></div>
          <div class="card"><div class="card-t">4 formati nativi</div><div class="card-b">SVG, PDF vettoriale, EPS 3.0 e DXF R12 (CAD / laser).</div></div>
        </div>
        """,
        page_num=4,
    ))

    # Page 5
    pages.append(render_content_page(
        doc_header=hdr,
        section_kicker="INICIO · AVVIO",
        page_kicker="INTERFAZ · INTERFACCIA",
        title_a="El espacio Estudio",
        title_b="L'area di lavoro Studio",
        body_a="""
        <p>La ventana se divide en tres zonas: barra de herramientas a la izquierda (recorte, lazo, varita mágica, mano, Redibujo IA), lienzo central con comparador antes/después y zoom del 15 % al 1600 %, e inspector a la derecha.</p>
        """ + studio_mockup_svg("es") + """
        <div class="caption">Mantén pulsada la barra espaciadora para desplazar el lienzo; usa la rueda para hacer zoom bajo el cursor.</div>
        """,
        body_b="""
        <p>La finestra è divisa in tre aree: barra degli strumenti a sinistra (ritaglio, lazo, bacchetta magica, mano, Ridisegno IA), tela centrale con confronto prima/dopo e zoom dal 15% al 1600%, e ispettore a destra.</p>
        """ + studio_mockup_svg("it") + """
        <div class="caption">Tieni premuta la barra spaziatrice per spostare la tela; usa la rotellina per ingrandire sotto il cursore.</div>
        """,
        page_num=5,
    ))

    # Ch 2
    pages.append(render_chapter(
        num=2,
        kicker="PREPARACIÓN · PREPARAZIONE",
        title_a="Importar y preparar",
        title_b="Importare e preparare",
        lead_a="Catorce formatos admitidos, recorte preciso, lazo poligonal y varita mágica CIELAB antes de vectorizar.",
        lead_b="Quattordici formati supportati, ritaglio preciso, lazo poligonale e bacchetta magica CIELAB prima della vettorializzazione.",
        illu_svg=ILLU_FLOW,
    ))

    # Page 7
    pages.append(render_content_page(
        doc_header=hdr,
        section_kicker="PREPARACIÓN · PREPARAZIONE",
        page_kicker="IMPORTAR · IMPORTAZIONE",
        title_a="Formatos y selección",
        title_b="Formati e selezione",
        body_a="""
        <h2 class="sec-h2">Formatos compatibles</h2>
        <p>PNG, JPEG, WebP, TIFF, BMP, GIF, ICO, TGA, QOI, PSD, además de HEIC, AVIF y PDF en macOS. Arrastra el archivo sobre la ventana o pulsa «Abrir imagen».</p>
        <table class="ed-table wrap-first">
          <thead><tr><th>HERRAMIENTA</th><th>ACCIÓN</th></tr></thead>
          <tbody>
            <tr><td>Recortar</td><td>Aísla una zona rectangular; los recortes pequeños (&lt; 440 px) se reescalan automáticamente.</td></tr>
            <tr><td>Lazo poligonal</td><td>Define un contorno libre para vectorizar solo el interior.</td></tr>
            <tr><td>Varita mágica</td><td>Enmascara un fondo o zona de color según tolerancia CIELAB.</td></tr>
            <tr><td>Deshacer / Rehacer</td><td>Historial de 40 estados (<code>⌘Z</code> / <code>⇧⌘Z</code>).</td></tr>
          </tbody>
        </table>
        """,
        body_b="""
        <h2 class="sec-h2">Formati supportati</h2>
        <p>PNG, JPEG, WebP, TIFF, BMP, GIF, ICO, TGA, QOI, PSD, più HEIC, AVIF e PDF su macOS. Trascina il file nella finestra o clicca su «Apri immagine».</p>
        <table class="ed-table wrap-first">
          <thead><tr><th>STRUMENTO</th><th>AZIONE</th></tr></thead>
          <tbody>
            <tr><td>Ritaglia</td><td>Isola un'area rettangolare; i ritagli piccoli (&lt; 440 px) vengono ingranditi automaticamente.</td></tr>
            <tr><td>Lazo poligonale</td><td>Traccia un contorno libero per vettorializzare solo il soggetto interno.</td></tr>
            <tr><td>Bacchetta magica</td><td>Maschera uno sfondo o una zona di colore con tolleranza CIELAB.</td></tr>
            <tr><td>Annulla / Ripristina</td><td>Cronologia completa di 40 stati (<code>⌘Z</code> / <code>⇧⌘Z</code>).</td></tr>
          </tbody>
        </table>
        """,
        page_num=7,
    ))

    # Ch 3
    pages.append(render_chapter(
        num=3,
        kicker="VECTORIZACIÓN · VETTORIALIZZAZIONE",
        title_a="Modos y ajustes",
        title_b="Modalità e regolazioni",
        lead_a="Modo Automático con seis perfiles y control manual completo sobre motores, paleta, precisión y suavizado.",
        lead_b="Modalità Automatica con sei profili e controllo manuale completo su motori, tavolozza, precisione e levigatura.",
        illu_svg=ILLU_SCALE,
    ))

    # Page 9
    pages.append(render_content_page(
        doc_header=hdr,
        section_kicker="VECTORIZACIÓN · VETTORIALIZZAZIONE",
        page_kicker="MOTORES · MOTORI",
        title_a="Motores y parámetros",
        title_b="Motori e parametri",
        body_a="""
        <table class="ed-table wrap-first">
          <thead><tr><th>MOTOR</th><th>USO IDEAL</th></tr></thead>
          <tbody>
            <tr><td>DeepCurve</td><td>Logotipos, iconos, tipografía y colores planos: curvas cúbicas sin separaciones.</td></tr>
            <tr><td>VTracer</td><td>Ilustraciones ricas, carteles, degradados y fotografías.</td></tr>
            <tr><td>Potrace / Línea central</td><td>Bocetos, planos técnicos y grabado láser (silueta o trazo central).</td></tr>
          </tbody>
        </table>
        <h2 class="sec-h2">Ajustes manuales</h2>
        <ul class="ed-list">
          <li><strong>Colores (2–64) :</strong> reduce la paleta CIELAB para trazados más limpios.</li>
          <li><strong>Precisión y Suavizado :</strong> equilibrio entre fidelidad y fluidez de curvas.</li>
          <li><strong>Quitar fondo / Anti-ruido :</strong> elimina el fondo dominante y micro-islas.</li>
        </ul>
        """,
        body_b="""
        <table class="ed-table wrap-first">
          <thead><tr><th>MOTORE</th><th>USO IDEALE</th></tr></thead>
          <tbody>
            <tr><td>DeepCurve</td><td>Loghi, icone, tipografia e campiture piatte: curve cubiche senza fessure.</td></tr>
            <tr><td>VTracer</td><td>Illustrazioni ricche, poster, sfumature e fotografie.</td></tr>
            <tr><td>Potrace / Linea centrale</td><td>Schizzi, disegni tecnici e incisione laser (sagoma o linea centrale).</td></tr>
          </tbody>
        </table>
        <h2 class="sec-h2">Regolazioni manuali</h2>
        <ul class="ed-list">
          <li><strong>Colori (2–64):</strong> limita la tavolozza CIELAB per tracciati più puliti.</li>
          <li><strong>Precisione e Levigatura:</strong> equilibrio tra fedeltà e fluidità delle curve.</li>
          <li><strong>Rimuovi sfondo / Anti-polvere:</strong> elimina lo sfondo dominante e i micro-punti.</li>
        </ul>
        """,
        page_num=9,
    ))

    # Ch 4
    pages.append(render_chapter(
        num=4,
        kicker="IA & MODELOS · IA & MODELLI",
        title_a="Redibujo IA y modelos",
        title_b="Ridisegno IA e modelli",
        lead_a="Reconstruye imágenes borrosas con Gemini Redibujo IA o descarga modelos ONNX locales para recortes complejos.",
        lead_b="Ricostruisci immagini sfocate con Gemini Ridisegno IA o scarica modelli ONNX locali per scontorni complessi.",
        illu_svg=ILLU_AUDIT,
    ))

    # Page 11
    pages.append(render_content_page(
        doc_header=hdr,
        section_kicker="IA & MODELOS · IA & MODELLI",
        page_kicker="IA · IA",
        title_a="Redibujo IA y recorte local",
        title_b="Ridisegno IA e scontorno locale",
        body_a="""
        <div class="steps">
          <div class="step-row"><div class="step-num">1</div><div class="step-txt">En <strong>Ajustes → Clave API Gemini</strong>, introduce tu clave personal (guardada solo en tu Mac).</div></div>
          <div class="step-row"><div class="step-num">2</div><div class="step-txt">Pulsa <strong>Redibujo IA</strong>, elige el estilo (Logo limpio, Ilustración, Trazo negro, Fiel) y resolución (1K o 2K).</div></div>
          <div class="step-row"><div class="step-num">3</div><div class="step-txt">Para recortes fotográficos sin conexión, descarga <code>RMBG-1.4</code>, <code>BiRefNet Pro</code> o <code>SAM 2.1 Tiny</code> en <strong>Modelos IA locales</strong>.</div></div>
        </div>
        <div class="callout">Ninguna imagen sale del equipo sin pulsar explícitamente en «Redibujo IA».</div>
        """,
        body_b="""
        <div class="steps">
          <div class="step-row"><div class="step-num">1</div><div class="step-txt">In <strong>Impostazioni → Chiave API Gemini</strong>, inserisci la tua chiave personale (salvata solo sul tuo Mac).</div></div>
          <div class="step-row"><div class="step-num">2</div><div class="step-txt">Clicca su <strong>Ridisegno IA</strong>, scegli lo stile (Logo pulito, Illustrazione, Tratto nero, Fedele) e la risoluzione (1K o 2K).</div></div>
          <div class="step-row"><div class="step-num">3</div><div class="step-txt">Per scontorni fotografici offline, scarica <code>RMBG-1.4</code>, <code>BiRefNet Pro</code> o <code>SAM 2.1 Tiny</code> in <strong>Modelli IA locali</strong>.</div></div>
        </div>
        <div class="callout">Nessuna immagine lascia il computer senza un clic esplicito su «Ridisegno IA».</div>
        """,
        page_num=11,
    ))

    # Ch 5
    pages.append(render_chapter(
        num=5,
        kicker="EXPORTACIÓN · ESPORTAZIONE",
        title_a="Exportación y atajos",
        title_b="Esportazione e scorciatoie",
        lead_a="Formatos SVG, PDF, EPS y DXF listos para diseño, imprenta y corte, más los atajos de teclado y licencia.",
        lead_b="Formati SVG, PDF, EPS e DXF pronti per grafica, stampa e taglio, più le scorciatoie da tastiera e la licenza.",
        illu_svg=ILLU_RELEASE,
    ))

    # Page 13 — Exportación, atajos y licencia
    pages.append(render_content_page(
        doc_header=hdr,
        section_kicker="EXPORTACIÓN · ESPORTAZIONE",
        page_kicker="EXPORTACIÓN & LICENCIA · ESPORTAZIONE & LICENZA",
        title_a="Formatos, atajos y licencia",
        title_b="Formati, scorciatoie e licenza",
        body_a=f"""
        <table class="ed-table">
          <thead><tr><th>FORMATO / ATAJO</th><th>DESCRIPCIÓN</th></tr></thead>
          <tbody>
            <tr><td>SVG · PDF · EPS · DXF</td><td>Web, diseño gráfico, imprenta y corte láser/CNC.</td></tr>
            <tr><td><code>⌘O</code> / <code>⌘S</code></td><td>Abrir imagen / Exportar vector.</td></tr>
            <tr><td><code>⌘Z</code> / <code>⇧⌘Z</code></td><td>Deshacer / Rehacer (40 estados).</td></tr>
            <tr><td><code>Espacio</code> + arrastrar</td><td>Desplazar el lienzo.</td></tr>
          </tbody>
        </table>
        <div class="toolkit-row">
          <img class="toolkit-icon" src="{icon_uri}" alt="mVECTOR"/>
          <div class="toolkit-txt">mVECTOR forma parte de DESKTOP MAC TOOLKIT.</div>
        </div>
        <div class="lang-tag">ESPAÑOL</div>
        <p>Licencia <strong>MIT</strong>, tal cual y sin garantía. Código: <strong>{REPO_URL}</strong>.</p>
        <div class="callout">
          <strong>♥ Apoyar el proyecto:</strong> opcional, ninguna función bloqueada. Enlace en «Acerca de»: {SPONSORS_URL}.
        </div>
        """,
        body_b=f"""
        <table class="ed-table">
          <thead><tr><th>FORMATO / TASTO</th><th>DESCRIZIONE</th></tr></thead>
          <tbody>
            <tr><td>SVG · PDF · EPS · DXF</td><td>Web, grafica vettoriale, stampa e taglio laser/CNC.</td></tr>
            <tr><td><code>⌘O</code> / <code>⌘S</code></td><td>Apri immagine / Esporta vettore.</td></tr>
            <tr><td><code>⌘Z</code> / <code>⇧⌘Z</code></td><td>Annulla / Ripristina (40 stati).</td></tr>
            <tr><td><code>Spazio</code> + trascina</td><td>Sposta la tela.</td></tr>
          </tbody>
        </table>
        <div class="toolkit-row">
          <img class="toolkit-icon" src="{icon_uri}" alt="mVECTOR"/>
          <div class="toolkit-txt">mVECTOR fa parte di DESKTOP MAC TOOLKIT.</div>
        </div>
        <div class="lang-tag">ITALIANO</div>
        <p>Licenza <strong>MIT</strong>, così com'è e senza garanzia. Codice: <strong>{REPO_URL}</strong>.</p>
        <div class="callout">
          <strong>♥ Sostieni il progetto:</strong> facoltativo, nessuna funzione bloccata. Link in «Informazioni»: {SPONSORS_URL}.
        </div>
        """,
        page_num=13,
    ))

    return wrap_html("mVECTOR — Guía de usuario / Guida utente", "".join(pages))


def main() -> None:
    if not Path(BRAVE_BIN).exists():
        raise SystemExit(f"Brave Browser introuvable : {BRAVE_BIN}")

    icon_uri = icon_data_uri()
    jobs = [
        ("mVECTOR-developpement-FR-EN.pdf", build_dev_doc(icon_uri)),
        ("mVECTOR-guide-FR-EN.pdf", build_guide_fr_en(icon_uri)),
        ("mVECTOR-guia-ES-IT.pdf", build_guide_es_it(icon_uri)),
    ]

    for filename, html_doc in jobs:
        out_path = DOCS_DIR / filename
        render_pdf(html_doc, out_path)
        size_kb = out_path.stat().st_size / 1024
        print(f"OK {filename} ({size_kb:.1f} Ko)")


if __name__ == "__main__":
    main()
