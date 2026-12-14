//! Einstellungen: Bogen-Layout, Kalibrierung und nächste freie Position.
//! Gespeichert als `plakettendruck.json` neben der .exe.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Default)]
pub enum Modus {
    /// Plakettenbogen mit mehreren Plaketten (Laser/Tinte)
    #[default]
    Bogen,
    /// Rolle im Etikettendrucker – ein Etikett pro Kennzeichen
    Rolle,
    /// Einzelne, bereits abgetrennte Plakette auf einem A4-Trägerblatt
    /// (Schablone) – eine Seite pro Kennzeichen
    Einzeln,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Einstellungen {
    pub modus: Modus,

    /// Sprache der Oberfläche (Auto = Systemsprache)
    pub sprache: crate::sprache::Sprache,

    /// Drucker für Direktdruck (leer = Windows-Standarddrucker).
    /// Bogen und Einzelplakette teilen sich einen Drucker, die Rolle hat einen eigenen.
    pub drucker_blatt: String,
    pub drucker_rolle: String,

    /// Rolle: Etikettgröße in mm, Plakettenmitte auf dem Etikett,
    /// eigener Druckerversatz (der Etikettendrucker ist ein anderes Gerät)
    pub rolle_breite: f32,
    pub rolle_hoehe: f32,
    pub rolle_mitte_x: f32,
    pub rolle_mitte_y: f32,
    pub rolle_kalib_x: f32,
    pub rolle_kalib_y: f32,

    /// Einzelplakette: Plakettenmitte auf dem A4-Trägerblatt und eigener Versatz
    pub einzel_mitte_x: f32,
    pub einzel_mitte_y: f32,
    pub einzel_kalib_x: f32,
    pub einzel_kalib_y: f32,

    /// Format des Plakettenbogens in mm
    pub papier_breite: f32,
    pub papier_hoehe: f32,

    /// Anzahl Plaketten pro Bogen
    pub spalten: u32,
    pub reihen: u32,

    /// Mittelpunkt der ersten Plakette (oben links), gemessen von der
    /// linken bzw. oberen Papierkante in mm
    pub erste_mitte_x: f32,
    pub erste_mitte_y: f32,

    /// Abstand von Mitte zu Mitte zwischen den Plaketten in mm
    pub raster_x: f32,
    pub raster_y: f32,

    /// Durchmesser der Plakette in mm (nur für Vorschau und Testdruck)
    pub durchmesser: f32,

    /// Schriftfeld für das Kennzeichen: Mitte relativ zur Plakettenmitte
    /// (positiv = nach rechts / nach unten) und Größe in mm
    pub feld_versatz_x: f32,
    pub feld_versatz_y: f32,
    pub feld_breite: f32,
    pub feld_hoehe: f32,

    /// Maximale Schriftgröße in pt (wird bei langen Kennzeichen verkleinert)
    pub schrift_max_pt: f32,

    /// Kalibrierung: Druckerversatz in mm (positiv = nach rechts / nach unten)
    pub kalib_x: f32,
    pub kalib_y: f32,

    /// Nächste freie Position auf dem angebrochenen Bogen (1-basiert)
    pub naechste_position: u32,
}

impl Default for Einstellungen {
    fn default() -> Self {
        // Geschätzte Startwerte – bitte einmal am echten Bogen ausmessen!
        Self {
            modus: Modus::Bogen,
            sprache: crate::sprache::Sprache::Auto,
            drucker_blatt: String::new(),
            drucker_rolle: String::new(),
            rolle_breite: 90.0,
            rolle_hoehe: 90.0,
            rolle_mitte_x: 45.0,
            rolle_mitte_y: 45.0,
            rolle_kalib_x: 0.0,
            rolle_kalib_y: 0.0,
            einzel_mitte_x: 105.0,
            einzel_mitte_y: 70.0,
            einzel_kalib_x: 0.0,
            einzel_kalib_y: 0.0,
            // Plakettenbogen: 2 x 3 Felder à 103 x 101,5 mm, Plakette mittig im Feld,
            // Bogen ohne Rand (206 x 304,5 mm) – am echten Bogen gemessen.
            papier_breite: 206.0,
            papier_hoehe: 304.5,
            spalten: 2,
            reihen: 3,
            erste_mitte_x: 51.5,
            erste_mitte_y: 50.75,
            raster_x: 103.0,
            raster_y: 101.5,
            durchmesser: 80.0,
            feld_versatz_x: 0.0,
            feld_versatz_y: 11.5,
            // Schriftfeld 60 x 20 mm und Durchmesser 80 mm nach 35. BImSchV, Anhang 1.
            // Die Lage des Feldes regelt die Verordnung nicht in Zahlen – 11,5 mm
            // unter der Mitte ist am Muster gemessen.
            feld_breite: 60.0,
            feld_hoehe: 20.0,
            schrift_max_pt: 26.0,
            kalib_x: 0.0,
            kalib_y: 0.0,
            naechste_position: 1,
        }
    }
}

/// Ordner für Einstellungen und Protokoll.
/// Windows: neben der .exe (portabel). Linux/macOS: im Benutzerordner,
/// weil der Programmordner dort meist nicht beschreibbar ist.
pub fn daten_ordner() -> PathBuf {
    let exe_ordner = || {
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .unwrap_or_else(|| PathBuf::from("."))
    };
    if cfg!(windows) {
        return exe_ordner();
    }
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let ordner = if cfg!(target_os = "macos") {
        home.map(|h| h.join("Library/Application Support/Umweltplakettendrucker"))
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| home.map(|h| h.join(".config")))
            .map(|c| c.join("umweltplakettendrucker"))
    };
    match ordner {
        Some(o) if std::fs::create_dir_all(&o).is_ok() => o,
        _ => exe_ordner(),
    }
}

impl Einstellungen {
    /// Plaketten pro Seite (Rolle: immer 1 Etikett = 1 Seite)
    pub fn pro_bogen(&self) -> u32 {
        match self.modus {
            Modus::Bogen => (self.spalten * self.reihen).max(1),
            Modus::Rolle | Modus::Einzeln => 1,
        }
    }

    /// Seitengröße in mm (Bogen: Papier, Rolle: Etikett)
    pub fn seite(&self) -> (f32, f32) {
        match self.modus {
            Modus::Bogen => (self.papier_breite, self.papier_hoehe),
            // Trägerblatt für Einzelplaketten ist immer A4 – unabhängig vom Plakettenbogen
            Modus::Einzeln => (210.0, 297.0),
            Modus::Rolle => (self.rolle_breite, self.rolle_hoehe),
        }
    }

    /// Gewählter Drucker des aktuellen Modus
    pub fn drucker_mut(&mut self) -> &mut String {
        match self.modus {
            Modus::Rolle => &mut self.drucker_rolle,
            _ => &mut self.drucker_blatt,
        }
    }

    /// Druckerversatz des aktuellen Modus
    pub fn kalib(&self) -> (f32, f32) {
        match self.modus {
            Modus::Bogen => (self.kalib_x, self.kalib_y),
            Modus::Rolle => (self.rolle_kalib_x, self.rolle_kalib_y),
            Modus::Einzeln => (self.einzel_kalib_x, self.einzel_kalib_y),
        }
    }

    /// Mittelpunkt der Plakette an Position `pos` (1-basiert, zeilenweise
    /// von links oben) in mm von links/oben, ohne Kalibrierung.
    pub fn mitte(&self, pos: u32) -> (f32, f32) {
        match self.modus {
            Modus::Rolle => return (self.rolle_mitte_x, self.rolle_mitte_y),
            Modus::Einzeln => return (self.einzel_mitte_x, self.einzel_mitte_y),
            Modus::Bogen => {}
        }
        let i = pos.saturating_sub(1);
        let spalte = i % self.spalten.max(1);
        let reihe = i / self.spalten.max(1);
        (
            self.erste_mitte_x + spalte as f32 * self.raster_x,
            self.erste_mitte_y + reihe as f32 * self.raster_y,
        )
    }

    pub fn pfad() -> PathBuf {
        daten_ordner().join("plakettendruck.json")
    }

    pub fn laden() -> Self {
        std::fs::read_to_string(Self::pfad())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn speichern(&self) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(Self::pfad(), json).map_err(|e| format!("{}: {e}", crate::sprache::t("Einstellungen speichern", "Saving settings")))
    }
}
