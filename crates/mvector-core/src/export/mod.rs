//! Exports professionnels 100 % Rust : SVG optimisé, PDF 1.7 vectoriel, EPS 3.0, DXF (CAO/CNC).

use crate::color::rgba_to_hex;
use crate::{PathSegment, Pt, VectorContour, VectorDocument};
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportFormat {
    Svg,
    Pdf,
    Eps,
    Dxf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportUnit {
    Px,
    Mm,
    Pt,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportOptions {
    pub format: ExportFormat,
    pub precision: u8,
    pub unit: ExportUnit,
    pub group_by_color: bool,
    pub optimize_paths: bool,
}

impl Default for ExportOptions {
    fn default() -> Self {
        Self {
            format: ExportFormat::Svg,
            precision: 2,
            unit: ExportUnit::Px,
            group_by_color: true,
            optimize_paths: true,
        }
    }
}

fn fmt_num(v: f64, prec: u8) -> String {
    let p = prec.clamp(1, 3) as usize;
    let s = format!("{v:.p$}");
    if s.contains('.') {
        let trimmed = s.trim_end_matches('0').trim_end_matches('.');
        if trimmed == "-0" {
            "0".to_string()
        } else {
            trimmed.to_string()
        }
    } else {
        s
    }
}

fn contour_to_svg_d(c: &VectorContour, prec: u8) -> String {
    let mut d = String::with_capacity(c.segments.len() * 24 + 16);
    let _ = write!(d, "M{} {}", fmt_num(c.start.x, prec), fmt_num(c.start.y, prec));
    for seg in &c.segments {
        match *seg {
            PathSegment::Line { to } => {
                let _ = write!(d, " L{} {}", fmt_num(to.x, prec), fmt_num(to.y, prec));
            }
            PathSegment::Cubic { c1, c2, to } => {
                let _ = write!(
                    d,
                    " C{} {} {} {} {} {}",
                    fmt_num(c1.x, prec),
                    fmt_num(c1.y, prec),
                    fmt_num(c2.x, prec),
                    fmt_num(c2.y, prec),
                    fmt_num(to.x, prec),
                    fmt_num(to.y, prec)
                );
            }
        }
    }
    if c.closed {
        d.push('Z');
    }
    d
}

/// Export SVG propre, optimisé, avec viewBox responsive et groupes par couleur.
pub fn export_svg(doc: &VectorDocument, opts: &ExportOptions) -> String {
    let prec = opts.precision.clamp(1, 3);
    let (scale, unit_str) = match opts.unit {
        ExportUnit::Px => (1.0, "px"),
        ExportUnit::Pt => (0.75, "pt"),
        ExportUnit::Mm => (25.4 / 96.0, "mm"),
    };
    let w_u = fmt_num(doc.width * scale, prec);
    let h_u = fmt_num(doc.height * scale, prec);
    let vb_w = fmt_num(doc.width, prec);
    let vb_h = fmt_num(doc.height, prec);

    let mut out = String::with_capacity(4096);
    let _ = writeln!(
        out,
        r#"<?xml version="1.0" encoding="UTF-8"?>"#
    );
    let _ = writeln!(
        out,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w_u}{unit_str}" height="{h_u}{unit_str}" viewBox="0 0 {vb_w} {vb_h}" shape-rendering="geometricPrecision">"#
    );

    for (idx, shape) in doc.shapes.iter().enumerate() {
        let hex = rgba_to_hex(shape.color);
        let opacity = if shape.color[3] < 255 {
            format!(r#" fill-opacity="{:.2}""#, shape.color[3] as f64 / 255.0)
        } else {
            String::new()
        };

        if opts.group_by_color {
            let _ = writeln!(out, r#"  <g id="layer-{idx}" data-color="{hex}">"#);
        }

        if let Some(sw) = shape.stroke_width {
            for c in &shape.contours {
                let d = contour_to_svg_d(c, prec);
                let _ = writeln!(
                    out,
                    r#"    <path d="{d}" fill="none" stroke="{hex}" stroke-width="{}" stroke-linecap="round" stroke-linejoin="round"/>"#,
                    fmt_num(sw, prec)
                );
            }
        } else {
            // Fusionne tous les contours de même couleur en un seul <path fill-rule="evenodd"> (trous propres)
            let mut combined_d = String::new();
            for (ci, c) in shape.contours.iter().enumerate() {
                if ci > 0 {
                    combined_d.push(' ');
                }
                combined_d.push_str(&contour_to_svg_d(c, prec));
            }
            if !combined_d.is_empty() {
                let _ = writeln!(
                    out,
                    r#"    <path d="{combined_d}" fill="{hex}"{opacity} fill-rule="evenodd"/>"#
                );
            }
        }

        if opts.group_by_color {
            out.push_str("  </g>\n");
        }
    }

    out.push_str("</svg>\n");
    out
}

/// Export PDF 1.7 vectoriel natif (aucune dépendance externe, compatible Illustrator / Aperçu / Acrobat).
pub fn export_pdf(doc: &VectorDocument, opts: &ExportOptions) -> Vec<u8> {
    let prec = opts.precision.clamp(1, 3);
    let w = doc.width.max(1.0);
    let h = doc.height.max(1.0);

    let mut stream = String::with_capacity(4096);
    for shape in &doc.shapes {
        let r = shape.color[0] as f64 / 255.0;
        let g = shape.color[1] as f64 / 255.0;
        let b = shape.color[2] as f64 / 255.0;
        if let Some(sw) = shape.stroke_width {
            let _ = writeln!(stream, "{r:.4} {g:.4} {b:.4} RG {} w 1 J 1 j", fmt_num(sw, prec));
        } else {
            let _ = writeln!(stream, "{r:.4} {g:.4} {b:.4} rg");
        }
        for c in &shape.contours {
            let _ = writeln!(stream, "{} {} m", fmt_num(c.start.x, prec), fmt_num(h - c.start.y, prec));
            for seg in &c.segments {
                match *seg {
                    PathSegment::Line { to } => {
                        let _ = writeln!(stream, "{} {} l", fmt_num(to.x, prec), fmt_num(h - to.y, prec));
                    }
                    PathSegment::Cubic { c1, c2, to } => {
                        let _ = writeln!(
                            stream,
                            "{} {} {} {} {} {} c",
                            fmt_num(c1.x, prec),
                            fmt_num(h - c1.y, prec),
                            fmt_num(c2.x, prec),
                            fmt_num(h - c2.y, prec),
                            fmt_num(to.x, prec),
                            fmt_num(h - to.y, prec)
                        );
                    }
                }
            }
            if c.closed {
                stream.push_str("h\n");
            }
        }
        if shape.stroke_width.is_some() {
            stream.push_str("S\n");
        } else {
            stream.push_str("f*\n");
        }
    }

    let mut pdf = Vec::with_capacity(stream.len() + 1024);
    let mut offsets = Vec::new();
    pdf.extend_from_slice(b"%PDF-1.7\n%\xE2\xE3\xCF\xD3\n");

    let objects = [
        "1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n".to_string(),
        "2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n".to_string(),
        format!(
            "3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {} {}] /Contents 4 0 R >>\nendobj\n",
            fmt_num(w, prec),
            fmt_num(h, prec)
        ),
        format!(
            "4 0 obj\n<< /Length {} >>\nstream\n{}endstream\nendobj\n",
            stream.len(),
            stream
        ),
    ];

    for obj in &objects {
        offsets.push(pdf.len());
        pdf.extend_from_slice(obj.as_bytes());
    }

    let xref_pos = pdf.len();
    let _ = writeln!(
        &mut String::new(),
        ""
    );
    let mut trailer = format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1);
    for off in offsets {
        let _ = writeln!(trailer, "{off:010} 00000 n ");
    }
    let _ = writeln!(
        trailer,
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_pos}\n%%EOF",
        objects.len() + 1
    );
    pdf.extend_from_slice(trailer.as_bytes());
    pdf
}

/// Export EPS 3.0 (Encapsulated PostScript) pour PAO et sérigraphie.
pub fn export_eps(doc: &VectorDocument, opts: &ExportOptions) -> String {
    let prec = opts.precision.clamp(1, 3);
    let w = doc.width.ceil() as i64;
    let h = doc.height;

    let mut out = String::with_capacity(4096);
    let _ = writeln!(out, "%!PS-Adobe-3.0 EPSF-3.0");
    let _ = writeln!(out, "%%Creator: mVECTOR");
    let _ = writeln!(out, "%%BoundingBox: 0 0 {w} {}", h.ceil() as i64);
    let _ = writeln!(out, "%%EndComments");

    for shape in &doc.shapes {
        let r = shape.color[0] as f64 / 255.0;
        let g = shape.color[1] as f64 / 255.0;
        let b = shape.color[2] as f64 / 255.0;
        let _ = writeln!(out, "{r:.4} {g:.4} {b:.4} setrgbcolor");
        if let Some(sw) = shape.stroke_width {
            let _ = writeln!(out, "{} setlinewidth 1 setlinecap 1 setlinejoin", fmt_num(sw, prec));
        }
        out.push_str("newpath\n");
        for c in &shape.contours {
            let _ = writeln!(out, "{} {} moveto", fmt_num(c.start.x, prec), fmt_num(h - c.start.y, prec));
            for seg in &c.segments {
                match *seg {
                    PathSegment::Line { to } => {
                        let _ = writeln!(out, "{} {} lineto", fmt_num(to.x, prec), fmt_num(h - to.y, prec));
                    }
                    PathSegment::Cubic { c1, c2, to } => {
                        let _ = writeln!(
                            out,
                            "{} {} {} {} {} {} curveto",
                            fmt_num(c1.x, prec),
                            fmt_num(h - c1.y, prec),
                            fmt_num(c2.x, prec),
                            fmt_num(h - c2.y, prec),
                            fmt_num(to.x, prec),
                            fmt_num(h - to.y, prec)
                        );
                    }
                }
            }
            if c.closed {
                out.push_str("closepath\n");
            }
        }
        if shape.stroke_width.is_some() {
            out.push_str("stroke\n");
        } else {
            out.push_str("eofill\n");
        }
    }
    out.push_str("%%EOF\n");
    out
}

/// Export DXF (AutoCAD R12) par calque de couleur, courbes échantillonnées avec précision pour laser/CNC.
pub fn export_dxf(doc: &VectorDocument, opts: &ExportOptions) -> String {
    let prec = opts.precision.clamp(1, 3);
    let h = doc.height;
    let mut out = String::with_capacity(8192);
    out.push_str("0\nSECTION\n2\nENTITIES\n");

    for (idx, shape) in doc.shapes.iter().enumerate() {
        let layer = format!("COLOR_{idx}");
        for c in &shape.contours {
            let pts = flatten_contour(c, 8);
            if pts.len() < 2 {
                continue;
            }
            let flag = if c.closed { 1 } else { 0 };
            let _ = write!(
                out,
                "0\nPOLYLINE\n8\n{layer}\n66\n1\n70\n{flag}\n"
            );
            for p in pts {
                let _ = write!(
                    out,
                    "0\nVERTEX\n8\n{layer}\n10\n{}\n20\n{}\n",
                    fmt_num(p.x, prec),
                    fmt_num(h - p.y, prec)
                );
            }
            let _ = write!(out, "0\nSEQEND\n8\n{layer}\n");
        }
    }

    out.push_str("0\nENDSEC\n0\nEOF\n");
    out
}

fn flatten_contour(c: &VectorContour, steps_per_cubic: usize) -> Vec<Pt> {
    let mut pts = vec![c.start];
    let mut cur = c.start;
    for seg in &c.segments {
        match *seg {
            PathSegment::Line { to } => {
                pts.push(to);
                cur = to;
            }
            PathSegment::Cubic { c1, c2, to } => {
                for s in 1..=steps_per_cubic {
                    let t = s as f64 / steps_per_cubic as f64;
                    let mt = 1.0 - t;
                    let x = mt.powi(3) * cur.x
                        + 3.0 * mt.powi(2) * t * c1.x
                        + 3.0 * mt * t.powi(2) * c2.x
                        + t.powi(3) * to.x;
                    let y = mt.powi(3) * cur.y
                        + 3.0 * mt.powi(2) * t * c1.y
                        + 3.0 * mt * t.powi(2) * c2.y
                        + t.powi(3) * to.y;
                    pts.push(Pt::new(x, y));
                }
                cur = to;
            }
        }
    }
    pts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{process_image, VectorEngine, VectorizeOptions};
    use image::{Rgba, RgbaImage};

    fn sample_logo_image() -> RgbaImage {
        let mut img = RgbaImage::from_pixel(64, 64, Rgba([245, 245, 245, 255]));
        for y in 12..52 {
            for x in 12..52 {
                let dx = x as f32 - 32.0;
                let dy = y as f32 - 32.0;
                if dx * dx + dy * dy <= 18.0 * 18.0 {
                    img.put_pixel(x, y, Rgba([234, 88, 12, 255]));
                }
            }
        }
        img
    }

    #[test]
    fn all_engines_and_exports_succeed() {
        let img = sample_logo_image();
        for engine in [
            VectorEngine::DeepCurve,
            VectorEngine::VTracer,
            VectorEngine::Potrace,
            VectorEngine::Centerline,
        ] {
            let opts = VectorizeOptions {
                engine,
                max_colors: 4,
                remove_background: true,
                ..Default::default()
            };
            let doc = process_image(&img, &opts, None, "CPU").expect("vectorize");
            assert!(!doc.shapes.is_empty(), "engine {engine:?} produced no shapes");
            let svg = export_svg(&doc, &ExportOptions::default());
            assert!(svg.contains("<svg") && svg.contains("<path"));
            let pdf = export_pdf(&doc, &ExportOptions::default());
            assert!(pdf.starts_with(b"%PDF-1.7"));
            let eps = export_eps(&doc, &ExportOptions::default());
            assert!(eps.starts_with("%!PS-Adobe-3.0 EPSF-3.0"));
            let dxf = export_dxf(&doc, &ExportOptions::default());
            assert!(dxf.contains("POLYLINE") && dxf.contains("EOF"));
        }
    }
}
