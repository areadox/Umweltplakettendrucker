//! Druckprotokoll als CSV (Semikolon, UTF-8 mit BOM – öffnet direkt in Excel).

use crate::sprache::t;
use std::io::Write;
use std::path::PathBuf;

pub struct Eintrag<'a> {
    pub kennzeichen: &'a str,
    pub plakette: &'a str,
    pub bogen: u32,
    pub position: u32,
    pub bemerkung: &'a str,
}

pub fn pfad() -> PathBuf {
    crate::config::daten_ordner().join("druckprotokoll.csv")
}

fn csv_feld(s: &str) -> String {
    if s.contains([';', '"', '\n']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

pub fn anhaengen(eintraege: &[Eintrag]) -> Result<(), String> {
    let p = pfad();
    let neu = !p.exists();
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&p)
        .map_err(|e| format!("{}: {e}", t("Protokoll öffnen", "Opening log")))?;
    let jetzt = chrono::Local::now();
    let mut text = String::new();
    if neu {
        text.push('\u{FEFF}');
        text.push_str(t(
            "Datum;Uhrzeit;Kennzeichen;Plakette;Bogen;Position;Bemerkung\r\n",
            "Date;Time;Plate;Badge;Sheet;Position;Note\r\n",
        ));
    }
    for e in eintraege {
        text.push_str(&format!(
            "{};{};{};{};{};{};{}\r\n",
            jetzt.format("%d.%m.%Y"),
            jetzt.format("%H:%M:%S"),
            csv_feld(e.kennzeichen),
            csv_feld(e.plakette),
            e.bogen,
            e.position,
            csv_feld(e.bemerkung),
        ));
    }
    f.write_all(text.as_bytes())
        .map_err(|e| format!("{}: {e}", t("Protokoll schreiben", "Writing log")))
}
