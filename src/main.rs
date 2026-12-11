#![cfg_attr(windows, windows_subsystem = "windows")]
//! Umweltplakettendrucker – druckt Kennzeichen auf Blanko-Umweltplaketten (A4-Bogen).

mod config;
mod layout;
mod pdf;
mod protokoll;
mod update;

use std::sync::{Arc, Mutex};

// Direktdruck über Windows-GDI; auf anderen Systemen nur PDF
#[cfg(any(windows, gdi_check))]
mod gdi;
#[cfg(not(any(windows, gdi_check)))]
mod gdi {
    pub fn drucker_liste() -> Vec<String> { Vec::new() }
    pub fn standarddrucker() -> Option<String> { None }
    pub fn drucken(_: &crate::layout::Dokument, _: &str, _: &str) -> Result<(), String> {
        Err("Direktdruck gibt es nur unter Windows.".into())
    }
}

use config::{Einstellungen, Modus};
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Sense, Stroke, Vec2};

#[derive(Clone, Copy, PartialEq)]
enum Plakette {
    Gruen,
    Gelb,
    Rot,
}

impl Plakette {
    fn text(self) -> &'static str {
        match self {
            Plakette::Gruen => "4 (grün)",
            Plakette::Gelb => "3 (gelb)",
            Plakette::Rot => "2 (rot)",
        }
    }
    fn farbe(self) -> Color32 {
        match self {
            Plakette::Gruen => Color32::from_rgb(60, 160, 70),
            Plakette::Gelb => Color32::from_rgb(235, 200, 40),
            Plakette::Rot => Color32::from_rgb(210, 60, 50),
        }
    }
}

struct Auftrag {
    kennzeichen: String,
    plakette: Plakette,
    bemerkung: String,
}

#[derive(PartialEq)]
enum Ansicht {
    Druck,
    Layout,
}

struct App {
    e: Einstellungen,
    ansicht: Ansicht,
    eingabe: String,
    bemerkung: String,
    plakette: Plakette,
    liste: Vec<Auftrag>,
    meldung: String,
    drucker: Vec<String>,
    standard: Option<String>,
    fehler: bool,
    update: Arc<Mutex<UpdateStatus>>,
    ctx: egui::Context,
}

/// Großbuchstaben, Mehrfach-Leerzeichen entfernen.
fn normalisieren(s: &str) -> String {
    s.trim()
        .to_uppercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Grobe Prüfung auf deutsches Kennzeichenformat (z. B. „B-AB 1234E“).
/// Nur ein Hinweis – Sonderkennzeichen bleiben druckbar.
fn sieht_gueltig_aus(k: &str) -> bool {
    let k = k.replace(['-', ' '], "");
    let b: Vec<char> = k.chars().collect();
    let buchst = b.iter().take_while(|c| c.is_alphabetic()).count();
    let rest = &b[buchst..];
    let ziffern = rest.iter().take_while(|c| c.is_ascii_digit()).count();
    let suffix: String = rest[ziffern..].iter().collect();
    (2..=5).contains(&buchst)
        && (1..=4).contains(&ziffern)
        && (suffix.is_empty() || suffix == "E" || suffix == "H")
}

/// Zustand der Update-Prüfung (läuft im Hintergrund)
#[derive(Clone)]
enum UpdateStatus {
    Pruefe,
    Aktuell,
    Verfuegbar(update::Release),
    Laedt(String),
    Installiert(String, std::path::PathBuf),
    Fehler(String),
}

/// Öffnet eine Datei oder Webadresse mit dem Standardprogramm.
fn oeffnen(pfad: impl AsRef<std::ffi::OsStr>) {
    let pfad = pfad.as_ref();
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", ""])
            .arg(pfad)
            .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(pfad).spawn();
    }
    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(pfad).spawn();
    }
}

impl App {
    fn new(ctx: egui::Context) -> Self {
        let app = Self {
            update: Arc::new(Mutex::new(UpdateStatus::Aktuell)),
            ctx,
            e: Einstellungen::laden(),
            ansicht: Ansicht::Druck,
            eingabe: String::new(),
            bemerkung: String::new(),
            plakette: Plakette::Gruen,
            liste: Vec::new(),
            drucker: gdi::drucker_liste(),
            standard: gdi::standarddrucker(),
            meldung: String::new(),
            fehler: false,
        };
        app.update_pruefen();
        app
    }

    /// Fragt im Hintergrund das neueste Release auf GitHub ab.
    fn update_pruefen(&self) {
        *self.update.lock().unwrap() = UpdateStatus::Pruefe;
        let (status, ctx) = (self.update.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            let neu = match update::pruefen() {
                Ok(Some(r)) => UpdateStatus::Verfuegbar(r),
                Ok(None) => UpdateStatus::Aktuell,
                Err(e) => UpdateStatus::Fehler(e),
            };
            *status.lock().unwrap() = neu;
            ctx.request_repaint();
        });
    }

    fn update_installieren(&self, r: update::Release) {
        *self.update.lock().unwrap() = UpdateStatus::Laedt(r.version.clone());
        let (status, ctx) = (self.update.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            let neu = match update::installieren(&r) {
                Ok(exe) => UpdateStatus::Installiert(r.version.clone(), exe),
                Err(e) => UpdateStatus::Fehler(e),
            };
            *status.lock().unwrap() = neu;
            ctx.request_repaint();
        });
    }

    /// Update-Leiste oben; nur sichtbar, wenn es etwas zu tun gibt.
    fn update_leiste(&mut self, ctx: &egui::Context) {
        let status = self.update.lock().unwrap().clone();
        let zeigen = matches!(
            status,
            UpdateStatus::Verfuegbar(_) | UpdateStatus::Laedt(_) | UpdateStatus::Installiert(..)
        );
        if !zeigen {
            return;
        }
        egui::TopBottomPanel::top("update").show(ctx, |ui| {
            ui.horizontal(|ui| match status {
                UpdateStatus::Verfuegbar(r) => {
                    ui.colored_label(
                        Color32::from_rgb(60, 160, 70),
                        format!("Neue Version {} verfügbar (installiert: {}).", r.version, update::VERSION),
                    );
                    if ui.button("Jetzt aktualisieren").clicked() {
                        self.update_installieren(r.clone());
                    }
                    if ui.link("Was ist neu?").clicked() {
                        oeffnen(&r.seite);
                    }
                }
                UpdateStatus::Laedt(v) => {
                    ui.spinner();
                    ui.label(format!("Version {v} wird heruntergeladen und installiert …"));
                }
                UpdateStatus::Installiert(v, exe) => {
                    ui.colored_label(Color32::from_rgb(60, 160, 70), format!("Version {v} ist installiert."));
                    if ui.button("Jetzt neu starten").clicked() {
                        let _ = self.e.speichern();
                        update::neu_starten(&exe);
                    }
                }
                _ => {}
            });
        });
    }

    fn info(&mut self, m: impl Into<String>) {
        self.meldung = m.into();
        self.fehler = false;
    }
    fn fehler(&mut self, m: impl Into<String>) {
        self.meldung = m.into();
        self.fehler = true;
    }

    fn hinzufuegen(&mut self) {
        let k = normalisieren(&self.eingabe);
        if k.is_empty() {
            return;
        }
        self.liste.push(Auftrag {
            kennzeichen: k,
            plakette: self.plakette,
            bemerkung: self.bemerkung.trim().to_string(),
        });
        self.eingabe.clear();
        self.bemerkung.clear();
    }

    fn pdf_pfad(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "{name}_{}.pdf",
            chrono::Local::now().format("%Y%m%d_%H%M%S")
        ))
    }

    /// Name des Druckers für den aktuellen Modus (leer = Standarddrucker)
    fn drucker_name(&mut self) -> Option<String> {
        let gewaehlt = self.e.drucker_mut().clone();
        if gewaehlt.is_empty() { self.standard.clone() } else { Some(gewaehlt) }
    }

    /// Gibt das Dokument direkt auf dem Drucker oder als PDF aus.
    fn ausgeben(&mut self, d: &layout::Dokument, direkt: bool, name: &str) -> Result<String, String> {
        if direkt {
            let drucker = self.drucker_name().ok_or("Kein Drucker ausgewählt.")?;
            gdi::drucken(d, &drucker, name)?;
            Ok(format!("an „{drucker}“ gesendet"))
        } else {
            let ziel = Self::pdf_pfad(name);
            pdf::speichern(d, &ziel)?;
            oeffnen(&ziel);
            Ok("als PDF geöffnet – beim Drucken „Tatsächliche Größe“ / 100 % wählen".into())
        }
    }

    fn drucken(&mut self, direkt: bool) {
        if self.liste.is_empty() {
            self.fehler("Keine Kennzeichen in der Liste.");
            return;
        }
        let kz: Vec<String> = self.liste.iter().map(|a| a.kennzeichen.clone()).collect();
        let plaetze = layout::verteilen(&self.e, self.e.naechste_position, &kz);
        let dok = layout::druck(&self.e, &plaetze);
        let wie = match self.ausgeben(&dok, direkt, "Umweltplaketten") {
            Ok(w) => w,
            Err(err) => {
                // nichts protokollieren, Liste bleibt stehen
                self.fehler(err);
                return;
            }
        };

        let eintraege: Vec<protokoll::Eintrag> = plaetze
            .iter()
            .zip(&self.liste)
            .map(|(p, a)| protokoll::Eintrag {
                kennzeichen: &a.kennzeichen,
                plakette: a.plakette.text(),
                bogen: p.bogen,
                position: p.position,
                bemerkung: &a.bemerkung,
            })
            .collect();
        let prot = protokoll::anhaengen(&eintraege);

        // Nächste freie Position merken
        let letzte = plaetze.last().map(|p| p.position).unwrap_or(0);
        // (nur im Bogen-Modus – bei der Rolle bleibt die Bogenposition erhalten)
        if self.e.modus == Modus::Bogen {
            self.e.naechste_position = if letzte >= self.e.pro_bogen() { 1 } else { letzte + 1 };
        }
        let _ = self.e.speichern();

        let boegen = plaetze.last().map(|p| p.bogen).unwrap_or(1);
        let anzahl = self.liste.len();
        self.liste.clear();
        let text = match self.e.modus {
            Modus::Bogen => format!(
                "{anzahl} Kennzeichen auf {boegen} Bogen {wie}. Nächste freie Position: {}",
                self.e.naechste_position
            ),
            Modus::Einzeln => format!(
                "{anzahl} Seite(n) {wie}. Pro Seite eine Plakette auf das Trägerblatt legen, manuellen Einzug nutzen."
            ),
            Modus::Rolle => format!("{anzahl} Etikett(en) {wie}."),
        };
        match prot {
            Ok(()) => self.info(text),
            Err(err) => self.fehler(format!("Gedruckt, aber {err}")),
        }
    }

    fn testdruck(&mut self, direkt: bool) {
        let dok = layout::testdruck(&self.e);
        match self.ausgeben(&dok, direkt, "Plaketten_Testdruck") {
            Ok(wie) => self.info(format!("Testdruck {wie}.")),
            Err(err) => self.fehler(err),
        }
    }

    /// Druckerauswahl für den aktuellen Modus
    fn druckerwahl(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Drucker:");
            let std_text = match &self.standard {
                Some(s) => format!("Standarddrucker ({s})"),
                None => "Standarddrucker".to_string(),
            };
            let drucker = self.drucker.clone();
            let aktuell = self.e.drucker_mut();
            let anzeige = if aktuell.is_empty() { std_text.clone() } else { aktuell.clone() };
            let vorher = aktuell.clone();
            egui::ComboBox::from_id_salt("drucker")
                .selected_text(anzeige)
                .width(280.0)
                .show_ui(ui, |ui| {
                    ui.selectable_value(aktuell, String::new(), std_text);
                    for d in &drucker {
                        ui.selectable_value(aktuell, d.clone(), d);
                    }
                });
            if *aktuell != vorher {
                let _ = self.e.speichern();
            }
            if ui.small_button("⟳").on_hover_text("Druckerliste neu laden").clicked() {
                self.drucker = gdi::drucker_liste();
                self.standard = gdi::standarddrucker();
            }
        });
    }

    /// Bogenvorschau; Klick auf eine Plakette setzt die Startposition.
    fn vorschau(&mut self, ui: &mut egui::Ui) {
        let e = &self.e;
        let verf = ui.available_size();
        let (sb, sh) = e.seite();
        let skala = (verf.x / sb).min(verf.y / sh).clamp(0.5, 6.0);
        let groesse = Vec2::new(sb * skala, sh * skala);
        let (resp, painter) = ui.allocate_painter(groesse, Sense::click());
        let o = resp.rect.min;
        painter.rect_filled(resp.rect, 2.0, Color32::WHITE);
        painter.rect_stroke(resp.rect, 2.0, Stroke::new(1.0_f32, Color32::GRAY));

        let r = e.durchmesser / 2.0 * skala;
        let start = e.naechste_position.clamp(1, e.pro_bogen());
        let mut neue_start = None;

        for pos in 1..=e.pro_bogen() {
            let (mx, my) = e.mitte(pos);
            let c = Pos2::new(o.x + mx * skala, o.y + my * skala);
            let idx = pos as i64 - start as i64; // Index in der Liste (Bogen 1)
            let (fill, kz) = if pos < start {
                (Color32::from_gray(200), None)
            } else if idx >= 0 && (idx as usize) < self.liste.len() {
                let a = &self.liste[idx as usize];
                (a.plakette.farbe(), Some(a.kennzeichen.clone()))
            } else {
                (Color32::from_gray(245), None)
            };
            painter.circle(c, r, fill, Stroke::new(1.0_f32, Color32::DARK_GRAY));
            let (fb, fh) = (e.feld_breite * skala, e.feld_hoehe * skala);
            let fc = Pos2::new(c.x + e.feld_versatz_x * skala, c.y + e.feld_versatz_y * skala);
            let feld = egui::Rect::from_center_size(fc, Vec2::new(fb, fh));
            painter.rect_filled(feld, 1.0, Color32::WHITE);
            painter.rect_stroke(feld, 1.0, Stroke::new(0.5_f32, Color32::GRAY));
            let txt = kz.unwrap_or_else(|| {
                if pos < start { "belegt".into() } else { format!("{pos}") }
            });
            painter.text(fc, Align2::CENTER_CENTER, txt, FontId::proportional((fh * 0.55).max(8.0)), Color32::BLACK);

            if resp.clicked() {
                if let Some(p) = resp.interact_pointer_pos() {
                    if p.distance(c) <= r {
                        neue_start = Some(pos);
                    }
                }
            }
        }
        if let Some(p) = neue_start {
            self.e.naechste_position = p;
            let _ = self.e.speichern();
        }
    }

    fn druckansicht(&mut self, ui: &mut egui::Ui) {
        ui.columns(2, |cols| {
            let ui = &mut cols[0];
            ui.heading("Kennzeichen");
            ui.horizontal(|ui| {
                let r = ui.add(
                    egui::TextEdit::singleline(&mut self.eingabe)
                        .hint_text("z. B. B-AB 1234")
                        .desired_width(160.0)
                        .font(egui::TextStyle::Heading),
                );
                egui::ComboBox::from_label("")
                    .selected_text(self.plakette.text())
                    .show_ui(ui, |ui| {
                        for p in [Plakette::Gruen, Plakette::Gelb, Plakette::Rot] {
                            ui.selectable_value(&mut self.plakette, p, p.text());
                        }
                    });
                let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if ui.button("Hinzufügen").clicked() || enter {
                    self.hinzufuegen();
                    r.request_focus();
                }
            });
            ui.horizontal(|ui| {
                ui.label("Bemerkung:");
                ui.add(egui::TextEdit::singleline(&mut self.bemerkung).hint_text("optional, z. B. Auftragsnr.").desired_width(220.0));
            });
            let vorschau_kz = normalisieren(&self.eingabe);
            if !vorschau_kz.is_empty() && !sieht_gueltig_aus(&vorschau_kz) {
                ui.colored_label(Color32::from_rgb(200, 120, 0), "⚠ Ungewöhnliches Kennzeichenformat – bitte prüfen.");
            }

            ui.separator();
            ui.label(format!("Warteschlange ({}):", self.liste.len()));
            let mut loeschen = None;
            egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                for (i, a) in self.liste.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.colored_label(a.plakette.farbe(), "⬤");
                        ui.monospace(&a.kennzeichen);
                        if !a.bemerkung.is_empty() {
                            ui.weak(&a.bemerkung);
                        }
                        if ui.small_button("✖").clicked() {
                            loeschen = Some(i);
                        }
                    });
                }
            });
            if let Some(i) = loeschen {
                self.liste.remove(i);
            }

            ui.separator();
            if self.e.modus == Modus::Einzeln {
                ui.label("Einzelplakette: eine Seite pro Kennzeichen – Plakette jeweils auf das Trägerblatt legen.");
            } else if self.e.modus == Modus::Rolle {
                ui.label(format!(
                    "Rolle: ein Etikett pro Kennzeichen ({} × {} mm).",
                    self.e.rolle_breite, self.e.rolle_hoehe
                ));
            } else { ui.horizontal(|ui| {
                ui.label("Startposition auf dem Bogen:");
                let max = self.e.pro_bogen();
                if ui.add(egui::DragValue::new(&mut self.e.naechste_position).range(1..=max)).changed() {
                    let _ = self.e.speichern();
                }
                ui.weak(format!("von {max} (oder in der Vorschau anklicken)"));
            }); }
            ui.add_space(6.0);
            self.druckerwahl(ui);
            ui.horizontal(|ui| {
                let aktiv = !self.liste.is_empty();
                if ui.add_enabled(aktiv && cfg!(windows), egui::Button::new("Drucken")).clicked() {
                    self.drucken(true);
                }
                if ui.add_enabled(aktiv, egui::Button::new("Als PDF")).on_hover_text("PDF erzeugen und im Standard-Viewer öffnen").clicked() {
                    self.drucken(false);
                }
                if ui.button("Protokoll öffnen").clicked() {
                    let p = protokoll::pfad();
                    if p.exists() { oeffnen(&p) } else { self.info("Noch kein Protokoll vorhanden.") }
                }
            });

            let ui = &mut cols[1];
            ui.heading(match self.e.modus {
                Modus::Rolle => "Etikett (Vorschau 1. Kennzeichen)",
                Modus::Einzeln => "Trägerblatt (Vorschau 1. Kennzeichen)",
                Modus::Bogen => "Bogen",
            });
            self.vorschau(ui);
        });
    }

    fn layoutansicht(&mut self, ui: &mut egui::Ui) {
        let mut geaendert = false;
        let e = &mut self.e;
        fn mm(ui: &mut egui::Ui, label: &str, v: &mut f32, g: &mut bool) {
            ui.label(label);
            *g |= ui.add(egui::DragValue::new(v).speed(0.1).suffix(" mm").max_decimals(1)).changed();
            ui.end_row();
        }
        ui.label("Alle Maße in Millimetern, gemessen von der linken bzw. oberen Papierkante. Einmal am echten Bogen mit dem Lineal ausmessen.");
        ui.add_space(6.0);
        let rolle = e.modus == Modus::Rolle;
        let einzeln = e.modus == Modus::Einzeln;
        egui::Grid::new("layout").num_columns(2).spacing([16.0, 6.0]).show(ui, |ui| {
          if einzeln {
            ui.strong("Einzelplakette auf A4-Trägerblatt"); ui.end_row();
            mm(ui, "Plakettenmitte – von links", &mut e.einzel_mitte_x, &mut geaendert);
            mm(ui, "Plakettenmitte – von oben (Einzugskante)", &mut e.einzel_mitte_y, &mut geaendert);
            mm(ui, "Plakettendurchmesser", &mut e.durchmesser, &mut geaendert);
          } else if rolle {
            ui.strong("Etikett auf der Rolle"); ui.end_row();
            mm(ui, "Etikettbreite", &mut e.rolle_breite, &mut geaendert);
            mm(ui, "Etiketthöhe (in Laufrichtung)", &mut e.rolle_hoehe, &mut geaendert);
            mm(ui, "Plakettenmitte – von links", &mut e.rolle_mitte_x, &mut geaendert);
            mm(ui, "Plakettenmitte – von oben", &mut e.rolle_mitte_y, &mut geaendert);
            mm(ui, "Plakettendurchmesser", &mut e.durchmesser, &mut geaendert);
          } else {
            ui.strong("Bogen"); ui.end_row();
            mm(ui, "Papierbreite", &mut e.papier_breite, &mut geaendert);
            mm(ui, "Papierhöhe", &mut e.papier_hoehe, &mut geaendert);
            ui.label("Spalten");
            geaendert |= ui.add(egui::DragValue::new(&mut e.spalten).range(1..=10)).changed();
            ui.end_row();
            ui.label("Reihen");
            geaendert |= ui.add(egui::DragValue::new(&mut e.reihen).range(1..=10)).changed();
            ui.end_row();
            mm(ui, "Mitte 1. Plakette – von links", &mut e.erste_mitte_x, &mut geaendert);
            mm(ui, "Mitte 1. Plakette – von oben", &mut e.erste_mitte_y, &mut geaendert);
            mm(ui, "Abstand Mitte–Mitte waagerecht", &mut e.raster_x, &mut geaendert);
            mm(ui, "Abstand Mitte–Mitte senkrecht", &mut e.raster_y, &mut geaendert);
            mm(ui, "Plakettendurchmesser", &mut e.durchmesser, &mut geaendert);
          }

            ui.strong("Kennzeichenfeld"); ui.end_row();
            mm(ui, "Feldmitte rechts von Plakettenmitte", &mut e.feld_versatz_x, &mut geaendert);
            mm(ui, "Feldmitte unter Plakettenmitte", &mut e.feld_versatz_y, &mut geaendert);
            mm(ui, "Feldbreite", &mut e.feld_breite, &mut geaendert);
            mm(ui, "Feldhöhe", &mut e.feld_hoehe, &mut geaendert);
            ui.label("Max. Schriftgröße");
            geaendert |= ui.add(egui::DragValue::new(&mut e.schrift_max_pt).speed(0.5).range(8.0..=60.0).suffix(" pt")).changed();
            ui.end_row();

            ui.strong(if rolle { "Kalibrierung Etikettendrucker" } else { "Kalibrierung Drucker" }); ui.end_row();
            if einzeln {
                mm(ui, "Versatz nach rechts (+) / links (−)", &mut e.einzel_kalib_x, &mut geaendert);
                mm(ui, "Versatz nach unten (+) / oben (−)", &mut e.einzel_kalib_y, &mut geaendert);
            } else if rolle {
                mm(ui, "Versatz nach rechts (+) / links (−)", &mut e.rolle_kalib_x, &mut geaendert);
                mm(ui, "Versatz nach unten (+) / oben (−)", &mut e.rolle_kalib_y, &mut geaendert);
            } else {
                mm(ui, "Versatz nach rechts (+) / links (−)", &mut e.kalib_x, &mut geaendert);
                mm(ui, "Versatz nach unten (+) / oben (−)", &mut e.kalib_y, &mut geaendert);
            }
        });
        if self.e.modus == Modus::Bogen && self.e.naechste_position > self.e.pro_bogen() {
            self.e.naechste_position = 1;
        }
        ui.add_space(10.0);
        self.druckerwahl(ui);
        ui.horizontal(|ui| {
            let t = match self.e.modus {
                Modus::Rolle => "Testdruck (ein Etikett)",
                Modus::Einzeln => "Schablone / Trägerblatt drucken",
                Modus::Bogen => "Testdruck auf Normalpapier",
            };
            if ui.add_enabled(cfg!(windows), egui::Button::new(t)).clicked() {
                self.testdruck(true);
            }
            if ui.button("Als PDF").clicked() {
                self.testdruck(false);
            }
            if ui.button("Standardwerte").clicked() {
                let (pos, modus) = (self.e.naechste_position, self.e.modus);
                self.e = Einstellungen::default();
                self.e.naechste_position = pos;
                self.e.modus = modus;
                geaendert = true;
            }
        });
        ui.add_space(6.0);
        if self.e.modus == Modus::Einzeln {
            ui.weak("Ablauf: Schablone auf Normalpapier drucken → das ist Ihr Trägerblatt (mehrfach verwendbar) → Plakette samt Trägerpapier auf den Kreis legen und am Rand mit ablösbarem Klebeband fixieren → Testkennzeichen drucken → Abweichung als Versatz eintragen.");
        } else if self.e.modus == Modus::Rolle {
            ui.weak("Ablauf: Im Treiber des Etikettendruckers dieselbe Etikettgröße einstellen → Testdruck auf ein billiges Leeretikett → Abweichung zum Kennzeichenfeld messen → Versatz eintragen.");
        } else {
        ui.weak("Ablauf: Testdruck drucken → auf einen Plakettenbogen legen und gegen das Licht halten → Abweichung messen → Versatz eintragen → erneut testen.");
        }
        if geaendert {
            if let Err(err) = self.e.speichern() {
                self.fehler(err);
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.update_leiste(ctx);
        egui::TopBottomPanel::top("tabs").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.ansicht, Ansicht::Druck, "Drucken");
                ui.selectable_value(&mut self.ansicht, Ansicht::Layout, "Layout & Kalibrierung");
                ui.separator();
                ui.label("Druck auf:");
                let vorher = self.e.modus;
                ui.radio_value(&mut self.e.modus, Modus::Bogen, "A4-Bogen");
                ui.radio_value(&mut self.e.modus, Modus::Einzeln, "Einzelplakette");
                ui.radio_value(&mut self.e.modus, Modus::Rolle, "Etikettenrolle");
                if self.e.modus != vorher {
                    let _ = self.e.speichern();
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let status = self.update.lock().unwrap().clone();
                    match status {
                        UpdateStatus::Pruefe => {
                            ui.spinner();
                        }
                        UpdateStatus::Fehler(e) => {
                            if ui.small_button("⟳").on_hover_text(e).clicked() {
                                self.update_pruefen();
                            }
                        }
                        UpdateStatus::Aktuell => {
                            if ui.small_button("⟳").on_hover_text("Nach Updates suchen").clicked() {
                                self.update_pruefen();
                            }
                        }
                        _ => {}
                    }
                    ui.weak(format!("v{}", update::VERSION));
                });
            });
        });
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            let farbe = if self.fehler { Color32::from_rgb(210, 60, 50) } else { ui.visuals().text_color() };
            ui.colored_label(farbe, &self.meldung);
        });
        egui::CentralPanel::default().show(ctx, |ui| match self.ansicht {
            Ansicht::Druck => self.druckansicht(ui),
            Ansicht::Layout => {
                egui::ScrollArea::vertical().show(ui, |ui| self.layoutansicht(ui));
            }
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(format!("Umweltplakettendrucker {}", update::VERSION))
            .with_inner_size([980.0, 720.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Umweltplakettendrucker",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc.egui_ctx.clone())))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kennzeichen_pruefung() {
        assert!(sieht_gueltig_aus("B-AB 1234"));
        assert!(sieht_gueltig_aus("M-X 1E"));
        assert!(sieht_gueltig_aus("HH-AB 12H"));
        assert!(!sieht_gueltig_aus("1234"));
        assert_eq!(normalisieren("  b-ab   12 "), "B-AB 12");
    }

    #[test]
    fn verteilung_ueber_boegen() {
        let e = Einstellungen::default(); // 6 pro Bogen
        let kz: Vec<String> = (0..5).map(|i| format!("B-A {i}")).collect();
        let p = layout::verteilen(&e, 4, &kz);
        let v: Vec<(u32, u32)> = p.iter().map(|p| (p.bogen, p.position)).collect();
        assert_eq!(v, vec![(1, 4), (1, 5), (1, 6), (2, 1), (2, 2)]);
    }
}

#[cfg(test)]
mod pdf_tests {
    use super::*;

    #[test]
    fn pdfs_erzeugen() {
        let e = Einstellungen::default();
        let kz: Vec<String> = ["B-AB 1234", "HH-XY 99E", "M-A 1", "GAP-ZZ 9999H"]
            .iter().map(|s| s.to_string()).collect();
        let p = layout::verteilen(&e, 5, &kz);
        pdf::speichern(&layout::druck(&e, &p), &std::env::temp_dir().join("druck.pdf")).unwrap();
        pdf::speichern(&layout::testdruck(&e), &std::env::temp_dir().join("test.pdf")).unwrap();

        let mut r = Einstellungen::default();
        r.modus = Modus::Rolle;
        let p = layout::verteilen(&r, 1, &kz);
        assert!(p.iter().enumerate().all(|(i, p)| p.bogen == i as u32 + 1 && p.position == 1));
        pdf::speichern(&layout::druck(&r, &p), &std::env::temp_dir().join("rolle.pdf")).unwrap();

        let mut s = Einstellungen::default();
        s.modus = Modus::Einzeln;
        let p = layout::verteilen(&s, 1, &kz[..1]);
        pdf::speichern(&layout::druck(&s, &p), &std::env::temp_dir().join("einzel.pdf")).unwrap();
        pdf::speichern(&layout::testdruck(&s), &std::env::temp_dir().join("schablone.pdf")).unwrap();
    }
}
