//! Druck-Layout: berechnet einmal, was wo auf jeder Seite steht.
//! PDF (pdf.rs) und Windows-Direktdruck (gdi.rs) zeichnen nur noch diese
//! Anweisungen – so sehen beide Ausgaben garantiert gleich aus.
//! Alle Koordinaten in mm, gemessen von links oben auf dem Papier.

use crate::sprache::t;
use crate::config::{Einstellungen, Modus};

pub const SCHRIFT: &[u8] = include_bytes!("../assets/DejaVuSans-Bold.ttf");
#[allow(dead_code)] // nur unter Windows (GDI) benutzt
pub const SCHRIFT_NAME: &str = "DejaVu Sans";
pub const PT_PRO_MM: f32 = 72.0 / 25.4;
pub const LINIENSTAERKE_MM: f32 = 0.3;

/// Ein Kennzeichen an einer Position auf einer Seite.
pub struct Platzierung {
    pub bogen: u32,    // 1-basiert (= Seite)
    pub position: u32, // 1-basiert
    pub kennzeichen: String,
}

pub enum Ausrichtung {
    Links,
    Mitte,
}

pub enum Element {
    /// Text; `x` ist linker Rand oder Mitte je nach Ausrichtung,
    /// `grundlinie` die Schriftgrundlinie.
    Text { x: f32, grundlinie: f32, pt: f32, text: String, ausrichtung: Ausrichtung },
    /// Linienzug, optional geschlossen
    Linie { punkte: Vec<(f32, f32)>, geschlossen: bool },
}

pub struct Seite {
    pub elemente: Vec<Element>,
}

pub struct Dokument {
    pub breite: f32,
    pub hoehe: f32,
    pub seiten: Vec<Seite>,
}

/// Papierformat, das dem Druckertreiber beim Direktdruck gemeldet wird
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Papier {
    /// DIN A4 – versteht jeder Treiber
    A4,
    /// benutzerdefinierte Größe in mm (Etiketten, Sonderformate)
    Benutzer(f32, f32),
    /// nichts vorgeben, Einstellung des Druckertreibers verwenden
    Treiber,
}

impl Dokument {
    /// Wie weit der Druck nach rechts bzw. unten reicht (mm vom Papierrand).
    #[cfg_attr(not(any(windows, gdi_check, test)), allow(dead_code))]
    pub fn ausdehnung(&self) -> (f32, f32) {
        let (mut x_max, mut y_max) = (0.0f32, 0.0f32);
        for el in self.seiten.iter().flat_map(|s| &s.elemente) {
            match el {
                Element::Text { x, grundlinie, pt, text, ausrichtung } => {
                    let b = textbreite_mm(text, *pt);
                    let rechts = match ausrichtung {
                        Ausrichtung::Links => x + b,
                        Ausrichtung::Mitte => x + b / 2.0,
                    };
                    x_max = x_max.max(rechts);
                    y_max = y_max.max(*grundlinie);
                }
                Element::Linie { punkte, .. } => {
                    for &(x, y) in punkte {
                        x_max = x_max.max(x);
                        y_max = y_max.max(y);
                    }
                }
            }
        }
        (x_max, y_max)
    }
}

/// Verteilt die Kennzeichen ab `start` auf Seiten. Reicht der angebrochene
/// Bogen nicht, geht es auf dem nächsten Bogen bei Position 1 weiter.
pub fn verteilen(e: &Einstellungen, start: u32, kennzeichen: &[String]) -> Vec<Platzierung> {
    let pro = e.pro_bogen();
    let mut bogen = 1;
    let mut pos = start.clamp(1, pro);
    let mut out = Vec::new();
    for k in kennzeichen {
        if pos > pro {
            bogen += 1;
            pos = 1;
        }
        out.push(Platzierung { bogen, position: pos, kennzeichen: k.clone() });
        pos += 1;
    }
    out
}

fn face() -> ttf_parser::Face<'static> {
    ttf_parser::Face::parse(SCHRIFT, 0).expect("eingebettete Schrift")
}

/// Textbreite in mm bei gegebener Schriftgröße in pt.
pub fn textbreite_mm(text: &str, pt: f32) -> f32 {
    let f = face();
    let upem = f.units_per_em() as f32;
    let einheiten: f32 = text
        .chars()
        .map(|c| f.glyph_index(c).and_then(|g| f.glyph_hor_advance(g)).unwrap_or(0) as f32)
        .sum();
    einheiten / upem * pt / PT_PRO_MM
}

/// Höhe der Großbuchstaben in mm bei gegebener Schriftgröße.
fn versalhoehe_mm(pt: f32) -> f32 {
    let f = face();
    let upem = f.units_per_em() as f32;
    let cap = f.capital_height().map(|c| c as f32).unwrap_or(upem * 0.72);
    cap / upem * pt / PT_PRO_MM
}

/// Größte Schriftgröße, bei der das Kennzeichen ins Feld passt.
pub fn passende_groesse(e: &Einstellungen, text: &str) -> f32 {
    let mut pt = e.schrift_max_pt;
    while pt > 6.0 {
        if textbreite_mm(text, pt) <= e.feld_breite * 0.94 && versalhoehe_mm(pt) <= e.feld_hoehe * 0.8 {
            break;
        }
        pt -= 0.5;
    }
    pt
}

fn linie(el: &mut Vec<Element>, punkte: &[(f32, f32)], geschlossen: bool) {
    el.push(Element::Linie { punkte: punkte.to_vec(), geschlossen });
}

fn text(el: &mut Vec<Element>, x: f32, grundlinie: f32, pt: f32, t: &str, ausrichtung: Ausrichtung) {
    el.push(Element::Text { x, grundlinie, pt, text: t.to_string(), ausrichtung });
}

fn kreis(el: &mut Vec<Element>, cx: f32, cy: f32, r: f32) {
    let pkt: Vec<(f32, f32)> = (0..72)
        .map(|i| {
            let a = i as f32 / 72.0 * std::f32::consts::TAU;
            (cx + r * a.cos(), cy + r * a.sin())
        })
        .collect();
    linie(el, &pkt, true);
}

fn rechteck(el: &mut Vec<Element>, cx: f32, cy: f32, b: f32, h: f32) {
    let (x0, y0, x1, y1) = (cx - b / 2.0, cy - h / 2.0, cx + b / 2.0, cy + h / 2.0);
    linie(el, &[(x0, y0), (x1, y0), (x1, y1), (x0, y1)], true);
}

/// Seiten mit den Kennzeichen.
pub fn druck(e: &Einstellungen, plaetze: &[Platzierung]) -> Dokument {
    let (breite, hoehe) = e.seite();
    let (kx, ky) = e.kalib();
    let anzahl = plaetze.iter().map(|p| p.bogen).max().unwrap_or(1);
    let mut seiten: Vec<Seite> = (0..anzahl).map(|_| Seite { elemente: Vec::new() }).collect();
    for p in plaetze {
        let (mx, my) = e.mitte(p.position);
        let fx = mx + e.feld_versatz_x + kx;
        let fy = my + e.feld_versatz_y + ky;
        let pt = passende_groesse(e, &p.kennzeichen);
        // vertikal im Feld zentrieren: Grundlinie = Feldmitte + halbe Versalhöhe
        let el = &mut seiten[(p.bogen - 1) as usize].elemente;
        text(el, fx, fy + versalhoehe_mm(pt) / 2.0, pt, &p.kennzeichen, Ausrichtung::Mitte);
    }
    Dokument { breite, hoehe, seiten }
}

/// Testdruck bzw. Schablone: Umrisse, Felder, Fadenkreuz auf allen Positionen.
pub fn testdruck(e: &Einstellungen) -> Dokument {
    let (breite, hoehe) = e.seite();
    let (kx, ky) = e.kalib();
    let mut el = Vec::new();
    let r = e.durchmesser / 2.0;
    for pos in 1..=e.pro_bogen() {
        let (mx, my) = e.mitte(pos);
        let (mx, my) = (mx + kx, my + ky);
        kreis(&mut el, mx, my, r);
        rechteck(&mut el, mx + e.feld_versatz_x, my + e.feld_versatz_y, e.feld_breite, e.feld_hoehe);
        linie(&mut el, &[(mx - 3.0, my), (mx + 3.0, my)], false);
        linie(&mut el, &[(mx, my - 3.0), (mx, my + 3.0)], false);
        text(&mut el, mx, (my - r + 8.0).max(4.0), 9.0, &format!("{} {pos}", t("Pos.", "Pos.")), Ausrichtung::Mitte);

        if e.modus == Modus::Einzeln {
            // Eckmarken zum genauen Auflegen der Plakette
            for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let (x, y) = (mx + dx * (r + 2.0), my + dy * (r + 2.0));
                linie(&mut el, &[(x, y - dy * 8.0), (x, y), (x - dx * 8.0, y)], false);
            }
            for (i, zeile) in [
                t("SCHABLONE – Plakette hier mit Trägerpapier auflegen,", "TEMPLATE – place the badge here together with its backing paper,"),
                t("nur am Rand mit ablösbarem Klebeband fixieren (nicht über das Feld).", "fix it at the edge only with removable tape (not over the field)."),
                t("Blatt mit dieser Seite nach oben, Pfeil zuerst einziehen.", "Feed the sheet with this side up, arrow first."),
            ]
            .iter()
            .enumerate()
            {
                text(&mut el, 20.0, my + r + 14.0 + i as f32 * 5.0, 9.0, zeile, Ausrichtung::Links);
            }
            text(&mut el, mx, 10.0, 14.0, t("↑ EINZUG", "↑ FEED"), Ausrichtung::Mitte);
        }
    }
    Dokument { breite, hoehe, seiten: vec![Seite { elemente: el }] }
}
