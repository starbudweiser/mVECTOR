#!/usr/bin/env python3
"""Génère les PDF A4 de documentation mVECTOR depuis les fichiers Markdown via Brave Headless."""

import html
import os
import re
import subprocess
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DOCS = os.path.join(ROOT, "docs")
BRAVE = "/Applications/Brave Browser.app/Contents/MacOS/Brave Browser"

CSS = """
@page { size: A4; margin: 18mm 16mm 18mm 16mm; }
* { box-sizing: border-box; margin: 0; padding: 0; }
body {
  font: 10.5pt/1.5 -apple-system, "SF Pro Text", "Segoe UI", system-ui, sans-serif;
  color: #2b2619;
  background: #ffffff;
}
.doc-head {
  background: #f7f1e3;
  border: 1px solid #d6c9ab;
  border-radius: 12px;
  padding: 16px 20px;
  margin-bottom: 18px;
}
.doc-head h1 {
  font-size: 20pt;
  font-weight: 700;
  color: #1c180e;
  letter-spacing: -0.01em;
  margin-bottom: 4px;
}
.doc-head h1 .m { color: #2f8f83; }
.doc-head .meta { font-size: 9.5pt; color: #5c533d; }
h2 {
  font-size: 13pt;
  font-weight: 700;
  color: #1c180e;
  margin: 18px 0 8px;
  padding-bottom: 4px;
  border-bottom: 1px solid #d6c9ab;
  page-break-after: avoid;
}
h3 {
  font-size: 11pt;
  font-weight: 700;
  color: #3f54ab;
  margin: 12px 0 6px;
  page-break-after: avoid;
}
p { margin: 6px 0 8px; }
ul, ol { margin: 6px 0 10px 20px; }
li { margin: 3px 0; }
code {
  font-family: ui-monospace, "SF Mono", Menlo, monospace;
  font-size: 9pt;
  background: #f7f1e3;
  border: 0.5px solid #d6c9ab;
  border-radius: 4px;
  padding: 1px 4px;
  color: #2b2619;
}
pre {
  background: #f7f1e3;
  border: 1px solid #d6c9ab;
  border-radius: 8px;
  padding: 10px 12px;
  margin: 8px 0 12px;
  overflow-x: hidden;
  white-space: pre-wrap;
  page-break-inside: avoid;
}
pre code { background: none; border: 0; padding: 0; font-size: 8.5pt; line-height: 1.4; }
table {
  width: 100%;
  border-collapse: separate;
  border-spacing: 0;
  margin: 8px 0 12px;
  font-size: 9.3pt;
  border: 1px solid #d6c9ab;
  border-radius: 8px;
  overflow: hidden;
  page-break-inside: avoid;
}
th {
  background: #ece3d0;
  color: #1c180e;
  font-weight: 600;
  text-align: left;
  padding: 7px 10px;
  border-bottom: 1px solid #d6c9ab;
}
td {
  background: #fbf7ec;
  padding: 6px 10px;
  border-bottom: 0.5px solid #e3d9c1;
  vertical-align: top;
}
tr:last-child td { border-bottom: 0; }
strong { color: #1c180e; }
"""


def inline_md(text: str) -> str:
    s = html.escape(text)
    s = re.sub(r"`([^`]+)`", r"<code>\1</code>", s)
    s = re.sub(r"\*\*([^*]+)\*\*", r"<strong>\1</strong>", s)
    s = re.sub(r"\*([^*]+)\*", r"<em>\1</em>", s)
    return s


def md_to_html(md: str) -> str:
    lines = md.splitlines()
    out = []
    i = 0
    in_ul = False
    in_ol = False
    in_code = False
    code_buf = []
    title_done = False

    def close_lists():
        nonlocal in_ul, in_ol
        if in_ul:
            out.append("</ul>")
            in_ul = False
        if in_ol:
            out.append("</ol>")
            in_ol = False

    while i < len(lines):
        line = lines[i]

        if line.strip().startswith("```"):
            close_lists()
            if not in_code:
                in_code = True
                code_buf = []
            else:
                in_code = False
                out.append("<pre><code>" + html.escape("\n".join(code_buf)) + "</code></pre>")
            i += 1
            continue

        if in_code:
            code_buf.append(line)
            i += 1
            continue

        if not line.strip():
            close_lists()
            i += 1
            continue

        # En-tête principal H1 + ligne de version suivante
        if line.startswith("# ") and not title_done:
            title_done = True
            t = inline_md(line[2:].strip()).replace("mVECTOR", '<span class="m">m</span>VECTOR')
            meta = ""
            if i + 2 < len(lines) and not lines[i + 1].strip() and not lines[i + 2].startswith("#"):
                meta = inline_md(lines[i + 2].strip())
                i += 2
            out.append(f'<div class="doc-head"><h1>{t}</h1><div class="meta">{meta}</div></div>')
            i += 1
            continue

        if line.startswith("## "):
            close_lists()
            out.append(f"<h2>{inline_md(line[3:].strip())}</h2>")
            i += 1
            continue

        if line.startswith("### "):
            close_lists()
            out.append(f"<h3>{inline_md(line[4:].strip())}</h3>")
            i += 1
            continue

        # Tableau Markdown
        if line.strip().startswith("|") and i + 1 < len(lines) and "---" in lines[i + 1]:
            close_lists()
            headers = [c.strip() for c in line.strip().strip("|").split("|")]
            i += 2
            rows = []
            while i < len(lines) and lines[i].strip().startswith("|"):
                rows.append([c.strip() for c in lines[i].strip().strip("|").split("|")])
                i += 1
            tbl = ["<table><thead><tr>"]
            for h in headers:
                tbl.append(f"<th>{inline_md(h)}</th>")
            tbl.append("</tr></thead><tbody>")
            for r in rows:
                tbl.append("<tr>" + "".join(f"<td>{inline_md(c)}</td>" for c in r) + "</tr>")
            tbl.append("</tbody></table>")
            out.append("".join(tbl))
            continue

        # Liste à puces
        if line.lstrip().startswith("- "):
            if in_ol:
                out.append("</ol>")
                in_ol = False
            if not in_ul:
                out.append("<ul>")
                in_ul = True
            out.append(f"<li>{inline_md(line.lstrip()[2:].strip())}</li>")
            i += 1
            continue

        # Liste numérotée
        m_ol = re.match(r"^\s*\d+\.\s+(.*)$", line)
        if m_ol:
            if in_ul:
                out.append("</ul>")
                in_ul = False
            if not in_ol:
                out.append("<ol>")
                in_ol = True
            out.append(f"<li>{inline_md(m_ol.group(1).strip())}</li>")
            i += 1
            continue

        close_lists()
        out.append(f"<p>{inline_md(line.strip())}</p>")
        i += 1

    close_lists()
    body = "\n".join(out)
    return f"<!doctype html><html lang='fr'><head><meta charset='utf-8'><style>{CSS}</style></head><body>{body}</body></html>"


def render_pdf(md_file: str, pdf_file: str) -> None:
    with open(md_file, "r", encoding="utf-8") as f:
        doc_html = md_to_html(f.read())
    with tempfile.NamedTemporaryFile("w", suffix=".html", delete=False, encoding="utf-8") as tmp:
        tmp.write(doc_html)
        tmp_path = tmp.name
    try:
        subprocess.run(
            [
                BRAVE,
                "--headless=new",
                "--disable-gpu",
                "--no-pdf-header-footer",
                f"--print-to-pdf={pdf_file}",
                f"file://{tmp_path}",
            ],
            check=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        print(f"PDF généré : {pdf_file} ({os.path.getsize(pdf_file) // 1024} Ko)")
    finally:
        if os.path.exists(tmp_path):
            os.remove(tmp_path)


if __name__ == "__main__":
    targets = [
        ("GUIDE_UTILISATEUR.md", "mVECTOR_Guide_Utilisateur_FR.pdf"),
        ("USER_GUIDE_EN.md", "mVECTOR_User_Guide_EN.pdf"),
        ("GUIA_USUARIO_ES.md", "mVECTOR_Guia_Usuario_ES.pdf"),
        ("GUIDA_UTENTE_IT.md", "mVECTOR_Guida_Utente_IT.pdf"),
        ("DOCUMENTATION_TECHNIQUE.md", "mVECTOR_Documentation_Technique.pdf"),
    ]
    for src, dst in targets:
        render_pdf(os.path.join(DOCS, src), os.path.join(DOCS, dst))
