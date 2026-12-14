#![cfg_attr(windows, windows_subsystem = "windows")]
//! Umweltplakettendrucker – druckt Kennzeichen auf Blanko-Umweltplaketten (Plakettenbogen, Einzelplakette, Etikettenrolle).

mod config;
mod layout;
mod pdf;
mod protokoll;
mod sprache;
mod update;

use sprache::{en, t, Sprache};

const REPO: &str = "https://github.com/areadox/Umweltplakettendrucker";

use std::sync::{Arc, Mutex};

// Direktdruck über Windows-GDI; auf anderen Systemen nur PDF
#[cfg(any(windows, gdi_check))]
mod gdi;
#[cfg(not(any(windows, gdi_check)))]
mod gdi {
    pub fn drucker_liste() -> Vec<String> { Vec::new() }
    pub fn standarddrucker() -> Option<String> { None }
    pub fn einzuege(_: &str) -> Vec<(u16, String)> { Vec::new() }
    pub fn drucken(
        _: &crate::layout::Dokument,
        _: &str,
        _: &str,
        _: Option<u16>,
        _: crate::layout::Papier,
    ) -> Result<(), String> {
        Err(crate::sprache::t("Direktdruck gibt es nur unter Windows.", "Direct printing is only available on Windows.").into())
    }
}

use config::{Einstellungen, Modus, Papierformat};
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
            Plakette::Gruen => t("4 (grün)", "4 (green)"),
            Plakette::Gelb => t("3 (gelb)", "3 (yellow)"),
            Plakette::Rot => t("2 (rot)", "2 (red)"),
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
    hilfe_offen: bool,
    ueber_offen: bool,
    /// Einzüge des gerade gewählten Druckers (Zwischenspeicher)
    einzuege: Vec<(u16, String)>,
    /// Für welchen Drucker `einzuege` geladen wurde
    einzuege_fuer: Option<String>,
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
        let e = Einstellungen::laden();
        sprache::setzen(e.sprache);
        let app = Self {
            hilfe_offen: false,
            ueber_offen: false,
            einzuege: Vec::new(),
            einzuege_fuer: None,
            update: Arc::new(Mutex::new(UpdateStatus::Aktuell)),
            ctx,
            e,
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
                        if en() {
                            format!("New version {} available (installed: {}).", r.version, update::VERSION)
                        } else {
                            format!("Neue Version {} verfügbar (installiert: {}).", r.version, update::VERSION)
                        },
                    );
                    if ui.button(t("Jetzt aktualisieren", "Update now")).clicked() {
                        self.update_installieren(r.clone());
                    }
                    if ui.link(t("Was ist neu?", "What's new?")).clicked() {
                        oeffnen(&r.seite);
                    }
                }
                UpdateStatus::Laedt(v) => {
                    ui.spinner();
                    ui.label(if en() {
                        format!("Downloading and installing version {v} …")
                    } else {
                        format!("Version {v} wird heruntergeladen und installiert …")
                    });
                }
                UpdateStatus::Installiert(v, exe) => {
                    ui.colored_label(
                        Color32::from_rgb(60, 160, 70),
                        if en() { format!("Version {v} is installed.") } else { format!("Version {v} ist installiert.") },
                    );
                    if ui.button(t("Jetzt neu starten", "Restart now")).clicked() {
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
            let drucker = self.drucker_name().ok_or(t("Kein Drucker ausgewählt.", "No printer selected."))?;
            let einzug = match *self.e.einzug_mut() {
                0 => None,
                nr => Some(nr),
            };
            let papier = match self.e.modus {
                Modus::Rolle => layout::Papier::Benutzer(d.breite, d.hoehe),
                Modus::Einzeln => layout::Papier::A4,
                Modus::Bogen => match self.e.papierformat_bogen {
                    Papierformat::A4 => layout::Papier::A4,
                    Papierformat::Bogen => layout::Papier::Benutzer(d.breite, d.hoehe),
                    Papierformat::Treiber => layout::Papier::Treiber,
                },
            };
            gdi::drucken(d, &drucker, name, einzug, papier)?;
            Ok(if en() { format!("sent to “{drucker}”") } else { format!("an „{drucker}“ gesendet") })
        } else {
            let ziel = Self::pdf_pfad(name);
            pdf::speichern(d, &ziel)?;
            oeffnen(&ziel);
            Ok(t(
                "als PDF geöffnet – beim Drucken „Tatsächliche Größe“ / 100 % wählen",
                "opened as PDF – choose “Actual size” / 100 % when printing",
            )
            .into())
        }
    }

    fn drucken(&mut self, direkt: bool) {
        if self.liste.is_empty() {
            self.fehler(t("Keine Kennzeichen in der Liste.", "No plates in the list."));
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
        let pos = self.e.naechste_position;
        let text = match (self.e.modus, en()) {
            (Modus::Bogen, false) => format!("{anzahl} Kennzeichen auf {boegen} Bogen {wie}. Nächste freie Position: {pos}"),
            (Modus::Bogen, true) => format!("{anzahl} plate(s) on {boegen} sheet(s) {wie}. Next free position: {pos}"),
            (Modus::Einzeln, false) => format!(
                "{anzahl} Seite(n) {wie}. Pro Seite eine Plakette auf das Trägerblatt legen, manuellen Einzug nutzen."
            ),
            (Modus::Einzeln, true) => format!(
                "{anzahl} page(s) {wie}. Place one badge on the carrier sheet per page, use the manual feed."
            ),
            (Modus::Rolle, false) => format!("{anzahl} Etikett(en) {wie}."),
            (Modus::Rolle, true) => format!("{anzahl} label(s) {wie}."),
        };
        match prot {
            Ok(()) => self.info(text),
            Err(err) => self.fehler(format!("{} {err}", t("Gedruckt, aber", "Printed, but"))),
        }
    }

    fn testdruck(&mut self, direkt: bool) {
        let dok = layout::testdruck(&self.e);
        match self.ausgeben(&dok, direkt, "Plaketten_Testdruck") {
            Ok(wie) => self.info(format!("{} {wie}.", t("Testdruck", "Test print"))),
            Err(err) => self.fehler(err),
        }
    }

    /// Druckerauswahl für den aktuellen Modus
    fn druckerwahl(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(t("Drucker:", "Printer:"));
            let std_name = t("Standarddrucker", "Default printer");
            let std_text = match &self.standard {
                Some(s) => format!("{std_name} ({s})"),
                None => std_name.to_string(),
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
                // Fachnummern gelten nur für den jeweiligen Drucker
                *self.e.einzug_mut() = 0;
                let _ = self.e.speichern();
            }
            if ui.small_button("⟳").on_hover_text(t("Druckerliste neu laden", "Reload printer list")).clicked() {
                self.drucker = gdi::drucker_liste();
                self.standard = gdi::standarddrucker();
                self.einzuege_fuer = None;
            }
        });
        if cfg!(windows) {
            self.einzugwahl(ui);
        }
    }

    /// Auswahl des Papiereinzugs (Fach) für den gewählten Drucker
    fn einzugwahl(&mut self, ui: &mut egui::Ui) {
        // Fächer nur neu abfragen, wenn sich der Drucker geändert hat
        let drucker = self.drucker_name();
        if self.einzuege_fuer != drucker {
            self.einzuege = drucker.as_deref().map(gdi::einzuege).unwrap_or_default();
            self.einzuege_fuer = drucker;
        }
        let einzuege = self.einzuege.clone();
        let standard = t("Druckereinstellung", "Printer setting");
        ui.horizontal(|ui| {
            ui.label(t("Einzug:", "Paper source:"));
            let aktuell = self.e.einzug_mut();
            let vorher = *aktuell;
            let anzeige = match *aktuell {
                0 => standard.to_string(),
                nr => einzuege
                    .iter()
                    .find(|(n, _)| *n == nr)
                    .map(|(_, name)| name.clone())
                    .unwrap_or_else(|| format!("{} {nr}", t("Fach", "Tray"))),
            };
            egui::ComboBox::from_id_salt("einzug")
                .selected_text(anzeige)
                .width(280.0)
                .show_ui(ui, |ui| {
                    ui.selectable_value(aktuell, 0, standard);
                    for (nr, name) in &einzuege {
                        ui.selectable_value(aktuell, *nr, name);
                    }
                });
            if *aktuell != vorher {
                let _ = self.e.speichern();
            }
            if einzuege.is_empty() {
                ui.weak(t("(Drucker meldet keine Fächer)", "(printer reports no trays)"));
            }
        });
        if self.e.modus != Modus::Rolle && *self.e.einzug_mut() == 0 && !self.einzuege.is_empty() {
            ui.weak(t(
                "Tipp: Für Plakettenbögen und Trägerblätter den manuellen Einzug bzw. das Mehrzweckfach wählen.",
                "Tip: for badge sheets and carrier sheets choose the manual feed or multi-purpose tray.",
            ));
        }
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
                if pos < start { t("belegt", "used").into() } else { format!("{pos}") }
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
            ui.heading(t("Kennzeichen", "Number plate"));
            ui.horizontal(|ui| {
                let r = ui.add(
                    egui::TextEdit::singleline(&mut self.eingabe)
                        .hint_text(t("z. B. B-AB 1234", "e.g. B-AB 1234"))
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
                if ui.button(t("Hinzufügen", "Add")).clicked() || enter {
                    self.hinzufuegen();
                    r.request_focus();
                }
            });
            ui.horizontal(|ui| {
                ui.label(t("Bemerkung:", "Note:"));
                ui.add(
                    egui::TextEdit::singleline(&mut self.bemerkung)
                        .hint_text(t("optional, z. B. Auftragsnr.", "optional, e.g. order no."))
                        .desired_width(220.0),
                );
            });
            let vorschau_kz = normalisieren(&self.eingabe);
            if !vorschau_kz.is_empty() && !sieht_gueltig_aus(&vorschau_kz) {
                ui.colored_label(Color32::from_rgb(200, 120, 0), t("⚠ Ungewöhnliches Kennzeichenformat – bitte prüfen.", "⚠ Unusual plate format – please check."));
            }

            ui.separator();
            ui.label(format!("{} ({}):", t("Warteschlange", "Queue"), self.liste.len()));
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
                ui.label(t(
                    "Einzelplakette: eine Seite pro Kennzeichen – Plakette jeweils auf das Trägerblatt legen.",
                    "Single badge: one page per plate – place each badge on the carrier sheet.",
                ));
            } else if self.e.modus == Modus::Rolle {
                ui.label(format!(
                    "{} ({} × {} mm).",
                    t("Rolle: ein Etikett pro Kennzeichen", "Roll: one label per plate"),
                    self.e.rolle_breite, self.e.rolle_hoehe
                ));
            } else { ui.horizontal(|ui| {
                ui.label(t("Startposition auf dem Bogen:", "Start position on the sheet:"));
                let max = self.e.pro_bogen();
                if ui.add(egui::DragValue::new(&mut self.e.naechste_position).range(1..=max)).changed() {
                    let _ = self.e.speichern();
                }
                ui.weak(if en() {
                    format!("of {max} (or click in the preview)")
                } else {
                    format!("von {max} (oder in der Vorschau anklicken)")
                });
            }); }
            ui.add_space(6.0);
            self.druckerwahl(ui);
            ui.horizontal(|ui| {
                let aktiv = !self.liste.is_empty();
                if ui.add_enabled(aktiv && cfg!(windows), egui::Button::new(t("Drucken", "Print"))).clicked() {
                    self.drucken(true);
                }
                if ui
                    .add_enabled(aktiv, egui::Button::new(t("Als PDF", "As PDF")))
                    .on_hover_text(t("PDF erzeugen und im Standard-Viewer öffnen", "Create PDF and open it in the default viewer"))
                    .clicked()
                {
                    self.drucken(false);
                }
                if ui.button(t("Protokoll öffnen", "Open log")).clicked() {
                    let p = protokoll::pfad();
                    if p.exists() { oeffnen(&p) } else { self.info(t("Noch kein Protokoll vorhanden.", "No log yet.")) }
                }
            });

            let ui = &mut cols[1];
            ui.heading(match self.e.modus {
                Modus::Rolle => t("Etikett (Vorschau 1. Kennzeichen)", "Label (preview of 1st plate)"),
                Modus::Einzeln => t("Trägerblatt (Vorschau 1. Kennzeichen)", "Carrier sheet (preview of 1st plate)"),
                Modus::Bogen => t("Bogen", "Sheet"),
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
        ui.label(t("Alle Maße in Millimetern, gemessen von der linken bzw. oberen Papierkante. Einmal am echten Bogen mit dem Lineal ausmessen.", "All measurements in millimetres, from the left or top paper edge. Measure once on a real sheet with a ruler."));
        ui.add_space(6.0);
        let rolle = e.modus == Modus::Rolle;
        let einzeln = e.modus == Modus::Einzeln;
        egui::Grid::new("layout").num_columns(2).spacing([16.0, 6.0]).show(ui, |ui| {
          if einzeln {
            ui.strong(t("Einzelplakette auf A4-Trägerblatt", "Single badge on A4 carrier sheet")); ui.end_row();
            mm(ui, t("Plakettenmitte – von links", "Badge centre – from left"), &mut e.einzel_mitte_x, &mut geaendert);
            mm(ui, t("Plakettenmitte – von oben (Einzugskante)", "Badge centre – from top (feed edge)"), &mut e.einzel_mitte_y, &mut geaendert);
            mm(ui, t("Plakettendurchmesser", "Badge diameter"), &mut e.durchmesser, &mut geaendert);
          } else if rolle {
            ui.strong(t("Etikett auf der Rolle", "Label on the roll")); ui.end_row();
            mm(ui, t("Etikettbreite", "Label width"), &mut e.rolle_breite, &mut geaendert);
            mm(ui, t("Etiketthöhe (in Laufrichtung)", "Label height (feed direction)"), &mut e.rolle_hoehe, &mut geaendert);
            mm(ui, t("Plakettenmitte – von links", "Badge centre – from left"), &mut e.rolle_mitte_x, &mut geaendert);
            mm(ui, t("Plakettenmitte – von oben", "Badge centre – from top"), &mut e.rolle_mitte_y, &mut geaendert);
            mm(ui, t("Plakettendurchmesser", "Badge diameter"), &mut e.durchmesser, &mut geaendert);
          } else {
            ui.strong(t("Bogen", "Sheet")); ui.end_row();
            mm(ui, t("Papierbreite", "Paper width"), &mut e.papier_breite, &mut geaendert);
            mm(ui, t("Papierhöhe", "Paper height"), &mut e.papier_hoehe, &mut geaendert);
            ui.label(t("Papierformat für den Drucker", "Paper size for the printer"));
            let text = |p: Papierformat| match p {
                Papierformat::A4 => t("A4 (empfohlen)", "A4 (recommended)"),
                Papierformat::Bogen => t("Bogenformat (benutzerdefiniert)", "Sheet size (custom)"),
                Papierformat::Treiber => t("Druckereinstellung", "Printer setting"),
            };
            let vorher = e.papierformat_bogen;
            egui::ComboBox::from_id_salt("papierformat")
                .selected_text(text(e.papierformat_bogen))
                .show_ui(ui, |ui| {
                    for p in [Papierformat::A4, Papierformat::Bogen, Papierformat::Treiber] {
                        ui.selectable_value(&mut e.papierformat_bogen, p, text(p));
                    }
                })
                .response
                .on_hover_text(t(
                    "Gilt nur für den Direktdruck. A4 versteht jeder Treiber; der Bogen ist schmaler als A4 und alles Gedruckte liegt innerhalb von 297 mm. „Bogenformat“ nur verwenden, wenn der Treiber benutzerdefinierte Größen unterstützt.",
                    "Direct printing only. Every driver understands A4; the sheet is narrower than A4 and everything printed lies within 297 mm. Use “Sheet size” only if the driver supports custom sizes.",
                ));
            geaendert |= e.papierformat_bogen != vorher;
            ui.end_row();
            ui.label(t("Spalten", "Columns"));
            geaendert |= ui.add(egui::DragValue::new(&mut e.spalten).range(1..=10)).changed();
            ui.end_row();
            ui.label(t("Reihen", "Rows"));
            geaendert |= ui.add(egui::DragValue::new(&mut e.reihen).range(1..=10)).changed();
            ui.end_row();
            mm(ui, t("Mitte 1. Plakette – von links", "Centre of 1st badge – from left"), &mut e.erste_mitte_x, &mut geaendert);
            mm(ui, t("Mitte 1. Plakette – von oben", "Centre of 1st badge – from top"), &mut e.erste_mitte_y, &mut geaendert);
            mm(ui, t("Abstand Mitte–Mitte waagerecht", "Centre-to-centre spacing horizontal"), &mut e.raster_x, &mut geaendert);
            mm(ui, t("Abstand Mitte–Mitte senkrecht", "Centre-to-centre spacing vertical"), &mut e.raster_y, &mut geaendert);
            mm(ui, t("Plakettendurchmesser", "Badge diameter"), &mut e.durchmesser, &mut geaendert);
          }

            ui.strong(t("Kennzeichenfeld", "Plate field")); ui.end_row();
            mm(ui, t("Feldmitte rechts von Plakettenmitte", "Field centre right of badge centre"), &mut e.feld_versatz_x, &mut geaendert);
            mm(ui, t("Feldmitte unter Plakettenmitte", "Field centre below badge centre"), &mut e.feld_versatz_y, &mut geaendert);
            mm(ui, t("Feldbreite", "Field width"), &mut e.feld_breite, &mut geaendert);
            mm(ui, t("Feldhöhe", "Field height"), &mut e.feld_hoehe, &mut geaendert);
            ui.label(t("Max. Schriftgröße", "Max. font size"));
            geaendert |= ui.add(egui::DragValue::new(&mut e.schrift_max_pt).speed(0.5).range(8.0..=60.0).suffix(" pt")).changed();
            ui.end_row();

            ui.strong(if rolle { t("Kalibrierung Etikettendrucker", "Label printer calibration") } else { t("Kalibrierung Drucker", "Printer calibration") }); ui.end_row();
            if einzeln {
                mm(ui, t("Versatz nach rechts (+) / links (−)", "Offset right (+) / left (−)"), &mut e.einzel_kalib_x, &mut geaendert);
                mm(ui, t("Versatz nach unten (+) / oben (−)", "Offset down (+) / up (−)"), &mut e.einzel_kalib_y, &mut geaendert);
            } else if rolle {
                mm(ui, t("Versatz nach rechts (+) / links (−)", "Offset right (+) / left (−)"), &mut e.rolle_kalib_x, &mut geaendert);
                mm(ui, t("Versatz nach unten (+) / oben (−)", "Offset down (+) / up (−)"), &mut e.rolle_kalib_y, &mut geaendert);
            } else {
                mm(ui, t("Versatz nach rechts (+) / links (−)", "Offset right (+) / left (−)"), &mut e.kalib_x, &mut geaendert);
                mm(ui, t("Versatz nach unten (+) / oben (−)", "Offset down (+) / up (−)"), &mut e.kalib_y, &mut geaendert);
            }
        });
        if self.e.modus == Modus::Bogen && self.e.naechste_position > self.e.pro_bogen() {
            self.e.naechste_position = 1;
        }
        ui.add_space(10.0);
        self.druckerwahl(ui);
        ui.horizontal(|ui| {
            let knopf = match self.e.modus {
                Modus::Rolle => t("Testdruck (ein Etikett)", "Test print (one label)"),
                Modus::Einzeln => t("Schablone / Trägerblatt drucken", "Print template / carrier sheet"),
                Modus::Bogen => t("Testdruck auf Normalpapier", "Test print on plain paper"),
            };
            if ui.add_enabled(cfg!(windows), egui::Button::new(knopf)).clicked() {
                self.testdruck(true);
            }
            if ui.button(t("Als PDF", "As PDF")).clicked() {
                self.testdruck(false);
            }
            if ui.button(t("Standardwerte", "Defaults")).clicked() {
                let (pos, modus) = (self.e.naechste_position, self.e.modus);
                self.e = Einstellungen::default();
                self.e.naechste_position = pos;
                self.e.modus = modus;
                geaendert = true;
            }
        });
        ui.add_space(6.0);
        if self.e.modus == Modus::Einzeln {
            ui.weak(t("Ablauf: Schablone auf Normalpapier drucken → das ist Ihr Trägerblatt (mehrfach verwendbar) → Plakette samt Trägerpapier auf den Kreis legen und am Rand mit ablösbarem Klebeband fixieren → Testkennzeichen drucken → Abweichung als Versatz eintragen.", "Steps: print the template on plain paper → this is your reusable carrier sheet → place the badge with its backing paper on the circle and fix it at the edge with removable tape → print a test plate → enter the deviation as offset."));
        } else if self.e.modus == Modus::Rolle {
            ui.weak(t("Ablauf: Im Treiber des Etikettendruckers dieselbe Etikettgröße einstellen → Testdruck auf ein billiges Leeretikett → Abweichung zum Kennzeichenfeld messen → Versatz eintragen.", "Steps: set the same label size in the label printer driver → test print on a cheap blank label → measure the deviation from the plate field → enter the offset."));
        } else {
        ui.weak(t("Ablauf: Testdruck drucken → auf einen Plakettenbogen legen und gegen das Licht halten → Abweichung messen → Versatz eintragen → erneut testen.", "Steps: print the test → put it on a badge sheet and hold it against the light → measure the deviation → enter the offset → test again."));
        }
        if geaendert {
            if let Err(err) = self.e.speichern() {
                self.fehler(err);
            }
        }
    }
}

impl App {
    fn sprache_setzen(&mut self, s: Sprache) {
        self.e.sprache = s;
        sprache::setzen(s);
        let _ = self.e.speichern();
    }

    /// Menü „Info“: Hilfe, Über, Sprache
    fn info_menue(&mut self, ui: &mut egui::Ui) {
        ui.menu_button("Info", |ui| {
            if ui.button(t("Hilfe  (F1)", "Help  (F1)")).clicked() {
                self.hilfe_offen = true;
                ui.close_menu();
            }
            if ui.button(t("Über Umweltplakettendrucker", "About Umweltplakettendrucker")).clicked() {
                self.ueber_offen = true;
                ui.close_menu();
            }
            if ui.button(t("Nach Updates suchen", "Check for updates")).clicked() {
                self.update_pruefen();
                ui.close_menu();
            }
            ui.separator();
            ui.label(t("Sprache / Language", "Language / Sprache"));
            let mut s = self.e.sprache;
            ui.radio_value(&mut s, Sprache::De, "Deutsch");
            ui.radio_value(&mut s, Sprache::En, "English");
            ui.radio_value(&mut s, Sprache::Auto, t("Systemsprache", "System language"));
            if s != self.e.sprache {
                self.sprache_setzen(s);
            }
        });
    }

    fn hilfe_fenster(&mut self, ctx: &egui::Context) {
        let mut offen = self.hilfe_offen;
        egui::Window::new(t("Hilfe", "Help"))
            .open(&mut offen)
            .default_size([620.0, 560.0])
            .collapsible(false)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    let abschnitt = |ui: &mut egui::Ui, titel: &str, text: &str| {
                        ui.add_space(6.0);
                        ui.strong(titel);
                        ui.label(text);
                    };
                    abschnitt(ui, t("Wofür ist das Programm?", "What is this program for?"), t(
                        "Es druckt Kennzeichen auf echte, offizielle Blanko-Umweltplaketten. Die Plakette selbst erzeugt es nicht.",
                        "It prints number plates onto genuine, official blank German emission badges (Umweltplaketten). It does not create the badge itself.",
                    ));
                    abschnitt(ui, t("Schnellstart", "Quick start"), t(
                        "1. Oben wählen, worauf gedruckt wird: Plakettenbogen, Einzelplakette oder Etikettenrolle.\n\
                         2. Beim ersten Mal unter „Layout & Kalibrierung“ die Maße eintragen und einen Testdruck machen.\n\
                         3. Unter „Drucken“ das Kennzeichen eingeben, Plakette (4/3/2) wählen, Enter drücken.\n\
                         4. Drucker wählen und „Drucken“ klicken – oder „Als PDF“.",
                        "1. At the top, choose what you print on: badge sheet, single badge or label roll.\n\
                         2. The first time, enter the measurements under “Layout & calibration” and make a test print.\n\
                         3. Under “Print”, type the plate, choose the badge (4/3/2) and press Enter.\n\
                         4. Choose the printer and click “Print” – or “As PDF”.",
                    ));
                    abschnitt(ui, t("Druckmodi", "Print modes"), t(
                        "Plakettenbogen: mehrere Plaketten auf einem Bogen. Das Programm merkt sich die nächste freie Position; in der Vorschau anklicken ändert sie.\n\
                         Einzelplakette: für schon abgetrennte Plaketten. Schablone drucken, Plakette auflegen, am Rand mit ablösbarem Klebeband fixieren, über den manuellen Einzug drucken.\n\
                         Etikettenrolle: ein Etikett pro Kennzeichen. Im Druckertreiber dieselbe Etikettgröße einstellen.",
                        "Badge sheet: several badges on one sheet. The program remembers the next free position; click in the preview to change it.\n\
                         Single badge: for badges already cut off. Print the template, place the badge on it, fix it at the edge with removable tape, print via the manual feed.\n\
                         Label roll: one label per plate. Set the same label size in the printer driver.",
                    ));
                    abschnitt(ui, t("Kalibrierung", "Calibration"), t(
                        "Plakette (Ø 80 mm, nach 35. BImSchV) und Schriftfeld (56 × 18 mm, 15,25 mm unter der Plakettenmitte, am Plakettenbogen gemessen) sind voreingestellt. Weicht Ihr Bogen ab, passen Sie die Werte an.\n\
                         Testdruck auf Normalpapier machen, auf einen Plakettenbogen legen und gegen das Licht halten. Die Abweichung in mm als Versatz eintragen und erneut testen. Jeder Modus hat einen eigenen Versatz.",
                        "Badge (Ø 80 mm, German regulation 35. BImSchV) and plate field (56 × 18 mm, 15.25 mm below the badge centre, measured on a badge sheet) are preset. Adjust the values if your sheet differs.\n\
                         Make a test print on plain paper, put it on a badge sheet and hold it against the light. Enter the deviation in mm as offset and test again. Each mode has its own offset.",
                    ));
                    abschnitt(ui, t("Angebrochene Bögen", "Partly used sheets"), t(
                        "Bogen immer gleich herum einlegen, am besten über den manuellen Einzug. Hochstehende Ränder glatt streichen – lose Plaketten können sich im Laserdrucker lösen. Werden Plaketten abgetrennt, den Modus „Einzelplakette“ verwenden.",
                        "Always insert the sheet the same way round, preferably via the manual feed. Smooth down raised edges – loose badges can come off in a laser printer. If badges are cut off, use the “Single badge” mode.",
                    ));
                    abschnitt(ui, t("Drucker", "Printers"), t(
                        "Unter Windows druckt das Programm direkt und in Originalgröße. Unter „Einzug“ wählen Sie das Fach, z. B. den manuellen Einzug für Plakettenbögen. Unter Linux und macOS gibt es nur „Als PDF“ – dort im Druckdialog „Tatsächliche Größe“ / 100 % und das Fach wählen.\n\
                         Für Plakettenrollen braucht man einen Thermotransferdrucker mit Farbband. Thermodirektdrucker wie DYMO LabelWriter 550/5XL sind nicht geeignet.",
                        "On Windows the program prints directly at actual size. Under “Paper source” choose the tray, e.g. the manual feed for badge sheets. On Linux and macOS only “As PDF” is available – choose “Actual size” / 100 % and the tray in the print dialog.\n\
                         Badge rolls need a thermal transfer printer with ribbon. Direct thermal printers such as DYMO LabelWriter 550/5XL are not suitable.",
                    ));
                    abschnitt(ui, t("Protokoll und Einstellungen", "Log and settings"), t(
                        "Jeder Druck wird in druckprotokoll.csv festgehalten (öffnet in Excel). Einstellungen liegen in plakettendruck.json.",
                        "Every print is recorded in druckprotokoll.csv (opens in Excel). Settings are stored in plakettendruck.json.",
                    ));
                    let ordner = config::daten_ordner();
                    ui.horizontal(|ui| {
                        ui.weak(ordner.display().to_string());
                        if ui.small_button(t("Ordner öffnen", "Open folder")).clicked() {
                            oeffnen(&ordner);
                        }
                    });
                    abschnitt(ui, "Updates", t(
                        "Beim Start sucht das Programm auf GitHub nach einer neuen Version. Ist eine da, erscheint oben eine grüne Leiste: „Jetzt aktualisieren“, danach „Jetzt neu starten“. Einstellungen bleiben erhalten.",
                        "On start the program checks GitHub for a new version. If there is one, a green bar appears at the top: “Update now”, then “Restart now”. Settings are kept.",
                    ));
                    ui.add_space(8.0);
                    if ui.link(t("Ausführliche Anleitung auf GitHub", "Full guide on GitHub")).clicked() {
                        oeffnen(format!("{REPO}#readme"));
                    }
                });
            });
        self.hilfe_offen = offen;
    }

    fn ueber_fenster(&mut self, ctx: &egui::Context) {
        let mut offen = self.ueber_offen;
        egui::Window::new(t("Über", "About"))
            .open(&mut offen)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.heading("Umweltplakettendrucker");
                    ui.label(format!("{} {}", t("Version", "Version"), update::VERSION));
                    ui.add_space(6.0);
                    ui.label(t(
                        "Druckt Kennzeichen auf Blanko-Umweltplaketten –\nPlakettenbogen, Einzelplakette und Etikettenrolle.",
                        "Prints number plates onto blank emission badges –\nbadge sheet, single badge and label roll.",
                    ));
                    ui.add_space(6.0);
                    ui.label("© 2026 areadox");
                    ui.label(t("Freie Software unter der MIT-Lizenz.", "Free software under the MIT License."));
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.link("GitHub").clicked() {
                            oeffnen(REPO);
                        }
                        ui.label("·");
                        if ui.link(t("Lizenz", "License")).clicked() {
                            oeffnen(format!("{REPO}/blob/main/LICENSE"));
                        }
                        ui.label("·");
                        if ui.link("Releases").clicked() {
                            oeffnen(format!("{REPO}/releases"));
                        }
                    });
                    ui.add_space(6.0);
                    ui.weak(t(
                        "Erstellt mit Rust, egui und printpdf.\nSchrift: DejaVu Sans Bold (freie Lizenz).",
                        "Built with Rust, egui and printpdf.\nFont: DejaVu Sans Bold (free license).",
                    ));
                    ui.add_space(6.0);
                    if ui.button(t("Nach Updates suchen", "Check for updates")).clicked() {
                        self.update_pruefen();
                    }
                });
            });
        self.ueber_offen = offen;
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.key_pressed(egui::Key::F1)) {
            self.hilfe_offen = true;
        }
        self.update_leiste(ctx);
        egui::TopBottomPanel::top("tabs").show(ctx, |ui| {
            ui.horizontal(|ui| {
                self.info_menue(ui);
                ui.separator();
                ui.selectable_value(&mut self.ansicht, Ansicht::Druck, t("Drucken", "Print"));
                ui.selectable_value(&mut self.ansicht, Ansicht::Layout, t("Layout & Kalibrierung", "Layout & calibration"));
                ui.separator();
                ui.label(t("Druck auf:", "Print on:"));
                let vorher = self.e.modus;
                ui.radio_value(&mut self.e.modus, Modus::Bogen, t("Plakettenbogen", "Badge sheet"));
                ui.radio_value(&mut self.e.modus, Modus::Einzeln, t("Einzelplakette", "Single badge"));
                ui.radio_value(&mut self.e.modus, Modus::Rolle, t("Etikettenrolle", "Label roll"));
                if self.e.modus != vorher {
                    let _ = self.e.speichern();
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // Sprachumschalter
                    let mut s = if en() { Sprache::En } else { Sprache::De };
                    let vorher_s = s;
                    ui.selectable_value(&mut s, Sprache::En, "EN");
                    ui.selectable_value(&mut s, Sprache::De, "DE");
                    if s != vorher_s {
                        self.sprache_setzen(s);
                    }
                    ui.separator();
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
                            if ui
                                .small_button("⟳")
                                .on_hover_text(t("Nach Updates suchen", "Check for updates"))
                                .clicked()
                            {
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
        self.hilfe_fenster(ctx);
        self.ueber_fenster(ctx);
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
    fn bogendruck_passt_auf_a4() {
        let e = Einstellungen::default();
        let kz: Vec<String> = (0..6).map(|_| "GAP-ZZ 9999H".to_string()).collect();
        let (b, h) = layout::druck(&e, &layout::verteilen(&e, 1, &kz)).ausdehnung();
        assert!(b <= 210.0 && h <= 297.0, "Druck reicht bis {b} x {h} mm");
        let (b, h) = layout::testdruck(&e).ausdehnung();
        assert!(b <= 210.0 && h <= 297.0, "Testdruck reicht bis {b} x {h} mm");
    }

    #[test]
    fn bogen_raster() {
        let mut e = Einstellungen::default();
        assert_eq!(e.seite(), (206.0, 304.5));
        assert_eq!(e.mitte(1), (51.5, 50.75));
        assert_eq!(e.mitte(6), (154.5, 253.75));
        // Plakette (Ø 80) passt in jedes Feld 103 x 101,5
        assert!(e.durchmesser <= 101.5);
        e.modus = Modus::Einzeln;
        assert_eq!(e.seite(), (210.0, 297.0));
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
