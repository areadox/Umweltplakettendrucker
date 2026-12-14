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

/// Welches Papierformat beim Direktdruck des Plakettenbogens an den Treiber geht
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Default)]
pub enum Papierformat {
    /// A4 melden – funktioniert mit praktisch jedem Treiber; der Bogen ist
    /// schmaler als A4 und alles Gedruckte liegt innerhalb von 297 mm
    #[default]
    A4,
    /// die eingetragene Bogengröße als benutzerdefiniertes Format melden
    Bogen,
    /// nichts vorgeben, Papierformat aus dem Druckertreiber
    Treiber,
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

    /// Papiereinzug (Fachnummer, wie der Drucker sie meldet; 0 = Druckereinstellung).
    /// Gehört zum jeweiligen Drucker, daher ebenfalls getrennt nach Blatt und Rolle.
    pub einzug_blatt: u16,
    pub einzug_rolle: u16,

    /// Papierformat, das beim Direktdruck des Plakettenbogens gemeldet wird
    pub papierformat_bogen: Papierformat,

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
            einzug_blatt: 0,
            einzug_rolle: 0,
            papierformat_bogen: Papierformat::A4,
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
            // Durchmesser 80 mm nach 35. BImSchV, Anhang 1. Das Schriftfeld ist am
            // echten Plakettenbogen gemessen: das weiße Feld ist 56 x 18 mm groß
            // (die Verordnung nennt 60 x 20 mm) und sitzt 15,25 mm unter der Mitte.
            feld_versatz_y: 15.25,
            feld_breite: 56.0,
            feld_hoehe: 18.0,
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

    /// Gewählter Einzug des aktuellen Modus (0 = Druckereinstellung)
    pub fn einzug_mut(&mut self) -> &mut u16 {
        match self.modus {
            Modus::Rolle => &mut self.einzug_rolle,
            _ => &mut self.einzug_blatt,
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
        let mut e: Self = std::fs::read_to_string(Self::pfad())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        if e.alte_schaetzwerte_ersetzen() {
            let _ = e.speichern();
        }
        e
    }

    /// Ersetzt noch unveränderte Schätzwerte früherer Versionen durch die am
    /// echten Plakettenbogen gemessenen Standardwerte. Selbst eingetragene Werte
    /// bleiben unangetastet. Gibt zurück, ob sich etwas geändert hat.
    pub fn alte_schaetzwerte_ersetzen(&mut self) -> bool {
        let gleich = |a: f32, b: f32| (a - b).abs() < 0.001;
        let neu = Self::default();
        let mut geaendert = false;
        // Bogen-Layout bis 0.0.3: A4, erste Mitte 57,5 / 58,5 mm, Raster 95 x 90 mm
        if gleich(self.papier_breite, 210.0)
            && gleich(self.papier_hoehe, 297.0)
            && gleich(self.erste_mitte_x, 57.5)
            && gleich(self.erste_mitte_y, 58.5)
            && gleich(self.raster_x, 95.0)
            && gleich(self.raster_y, 90.0)
        {
            self.papier_breite = neu.papier_breite;
            self.papier_hoehe = neu.papier_hoehe;
            self.erste_mitte_x = neu.erste_mitte_x;
            self.erste_mitte_y = neu.erste_mitte_y;
            self.raster_x = neu.raster_x;
            self.raster_y = neu.raster_y;
            geaendert = true;
        }
        // Schriftfeld bis 0.0.4: 60 x 20 mm, 11,5 mm unter der Mitte
        if gleich(self.feld_versatz_x, 0.0)
            && gleich(self.feld_versatz_y, 11.5)
            && gleich(self.feld_breite, 60.0)
            && gleich(self.feld_hoehe, 20.0)
        {
            self.feld_versatz_y = neu.feld_versatz_y;
            self.feld_breite = neu.feld_breite;
            self.feld_hoehe = neu.feld_hoehe;
            geaendert = true;
        }
        geaendert
    }

    pub fn speichern(&self) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(Self::pfad(), json).map_err(|e| format!("{}: {e}", crate::sprache::t("Einstellungen speichern", "Saving settings")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alte_schaetzwerte_werden_ersetzt() {
        let mut e = Einstellungen {
            papier_breite: 210.0,
            papier_hoehe: 297.0,
            erste_mitte_x: 57.5,
            erste_mitte_y: 58.5,
            raster_x: 95.0,
            raster_y: 90.0,
            feld_versatz_y: 11.5,
            feld_breite: 60.0,
            feld_hoehe: 20.0,
            kalib_x: 0.7,
            naechste_position: 4,
            ..Default::default()
        };
        assert!(e.alte_schaetzwerte_ersetzen());
        let d = Einstellungen::default();
        assert_eq!((e.papier_breite, e.papier_hoehe), (d.papier_breite, d.papier_hoehe));
        assert_eq!((e.erste_mitte_x, e.erste_mitte_y, e.raster_x, e.raster_y), (51.5, 50.75, 103.0, 101.5));
        assert_eq!((e.feld_versatz_y, e.feld_breite, e.feld_hoehe), (15.25, 56.0, 18.0));
        // Versatz und Position bleiben
        assert_eq!((e.kalib_x, e.naechste_position), (0.7, 4));
        assert!(!e.alte_schaetzwerte_ersetzen());
    }

    #[test]
    fn eigene_werte_bleiben() {
        let mut e = Einstellungen { erste_mitte_x: 60.0, feld_versatz_y: 12.0, ..Default::default() };
        assert!(!e.alte_schaetzwerte_ersetzen());
        assert_eq!((e.erste_mitte_x, e.feld_versatz_y), (60.0, 12.0));
        // aktuelle Standardwerte sind keine alten Schätzwerte
        assert!(!Einstellungen::default().alte_schaetzwerte_ersetzen());
    }
}
