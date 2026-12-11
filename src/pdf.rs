//! PDF-Ausgabe in Originalgröße.

use crate::sprache::t;
use crate::layout::{textbreite_mm, Ausrichtung, Dokument, Element, LINIENSTAERKE_MM, PT_PRO_MM, SCHRIFT};
use printpdf::*;
use std::io::{BufWriter, Cursor};
use std::path::Path;

pub fn speichern(d: &Dokument, ziel: &Path) -> Result<(), String> {
    let (doc, s1, l1) = PdfDocument::new("Umweltplaketten", Mm(d.breite), Mm(d.hoehe), "Druck");
    let font = doc
        .add_external_font(Cursor::new(SCHRIFT))
        .map_err(|err| format!("{}: {err}", t("Schrift einbetten", "Embedding font")))?;

    for (i, seite) in d.seiten.iter().enumerate() {
        let (s, l) = if i == 0 { (s1, l1) } else { doc.add_page(Mm(d.breite), Mm(d.hoehe), "Druck") };
        let layer = doc.get_page(s).get_layer(l);
        layer.set_fill_color(Color::Rgb(Rgb::new(0.0, 0.0, 0.0, None)));
        layer.set_outline_color(Color::Rgb(Rgb::new(0.0, 0.0, 0.0, None)));
        layer.set_outline_thickness(LINIENSTAERKE_MM * PT_PRO_MM);

        // links/oben (mm) → PDF links/unten
        let y = |v: f32| Mm(d.hoehe - v);
        for el in &seite.elemente {
            match el {
                Element::Text { x, grundlinie, pt, text, ausrichtung } => {
                    let links = match ausrichtung {
                        Ausrichtung::Links => *x,
                        Ausrichtung::Mitte => x - textbreite_mm(text, *pt) / 2.0,
                    };
                    layer.use_text(text.clone(), *pt, Mm(links), y(*grundlinie), &font);
                }
                Element::Linie { punkte, geschlossen } => {
                    let points = punkte.iter().map(|&(px, py)| (Point::new(Mm(px), y(py)), false)).collect();
                    layer.add_line(Line { points, is_closed: *geschlossen });
                }
            }
        }
    }

    let datei = std::fs::File::create(ziel).map_err(|err| format!("{}: {err}", t("PDF anlegen", "Creating PDF")))?;
    doc.save(&mut BufWriter::new(datei)).map_err(|err| format!("{}: {err}", t("PDF speichern", "Saving PDF")))
}
