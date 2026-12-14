//! Direktdruck unter Windows über GDI – ohne PDF-Viewer.
//! Die Seitengröße wird dem Treiber über DEVMODE mitgeteilt (A4 bzw.
//! Etikettgröße), gezeichnet wird in echten Millimetern unter Abzug des
//! nicht bedruckbaren Randes des Druckers.

use crate::sprache::t;
use crate::layout::{Ausrichtung, Dokument, Element, Papier, LINIENSTAERKE_MM, SCHRIFT, SCHRIFT_NAME};
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::POINT;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::Graphics::Printing::*;
use windows_sys::Win32::Storage::Xps::{
    AbortDoc, DeviceCapabilitiesW, EndDoc, EndPage, StartDocW, StartPage, DC_BINNAMES, DC_BINS, DOCINFOW,
};

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn aus_wide(p: *const u16) -> String {
    if p.is_null() {
        return String::new();
    }
    let mut n = 0;
    while *p.add(n) != 0 {
        n += 1;
    }
    String::from_utf16_lossy(std::slice::from_raw_parts(p, n))
}

/// Alle installierten Drucker (lokal und Netzwerkverbindungen).
pub fn drucker_liste() -> Vec<String> {
    unsafe {
        let flags = PRINTER_ENUM_LOCAL | PRINTER_ENUM_CONNECTIONS;
        let (mut noetig, mut anzahl) = (0u32, 0u32);
        EnumPrintersW(flags, null(), 4, null_mut(), 0, &mut noetig, &mut anzahl);
        if noetig == 0 {
            return Vec::new();
        }
        // als u64 anlegen, damit die Strukturen korrekt ausgerichtet sind
        let mut puffer = vec![0u64; (noetig as usize).div_ceil(8)];
        if EnumPrintersW(flags, null(), 4, puffer.as_mut_ptr() as *mut u8, noetig, &mut noetig, &mut anzahl) == 0 {
            return Vec::new();
        }
        let infos = std::slice::from_raw_parts(puffer.as_ptr() as *const PRINTER_INFO_4W, anzahl as usize);
        let mut namen: Vec<String> = infos.iter().map(|i| aus_wide(i.pPrinterName)).collect();
        namen.sort_by_key(|n| n.to_lowercase());
        namen
    }
}

pub fn standarddrucker() -> Option<String> {
    unsafe {
        let mut len = 0u32;
        GetDefaultPrinterW(null_mut(), &mut len);
        if len == 0 {
            return None;
        }
        let mut buf = vec![0u16; len as usize];
        if GetDefaultPrinterW(buf.as_mut_ptr(), &mut len) == 0 {
            return None;
        }
        Some(aus_wide(buf.as_ptr()))
    }
}

/// Anschluss (Port) des Druckers, z. B. „USB001“ – für DeviceCapabilitiesW.
unsafe fn drucker_port(drucker: &[u16]) -> Option<Vec<u16>> {
    let mut h = null_mut();
    if OpenPrinterW(drucker.as_ptr(), &mut h, null()) == 0 {
        return None;
    }
    let mut noetig = 0u32;
    GetPrinterW(h, 2, null_mut(), 0, &mut noetig);
    let mut port = None;
    if noetig > 0 {
        let mut puffer = vec![0u64; (noetig as usize).div_ceil(8)];
        if GetPrinterW(h, 2, puffer.as_mut_ptr() as *mut u8, noetig, &mut noetig) != 0 {
            let info = &*(puffer.as_ptr() as *const PRINTER_INFO_2W);
            port = Some(wide(&aus_wide(info.pPortName)));
        }
    }
    ClosePrinter(h);
    port
}

/// Papierfächer bzw. Einzüge, die der Drucker meldet: (Nummer, Name).
/// Die Nummer wird beim Drucken als DEVMODE.dmDefaultSource gesetzt.
pub fn einzuege(drucker: &str) -> Vec<(u16, String)> {
    unsafe {
        let name = wide(drucker);
        let port = drucker_port(&name);
        let port_ptr = port.as_ref().map_or(null(), |p| p.as_ptr());

        let anzahl = DeviceCapabilitiesW(name.as_ptr(), port_ptr, DC_BINS, null_mut(), null());
        if anzahl <= 0 {
            return Vec::new();
        }
        let mut nummern = vec![0u16; anzahl as usize];
        if DeviceCapabilitiesW(name.as_ptr(), port_ptr, DC_BINS, nummern.as_mut_ptr(), null()) <= 0 {
            return Vec::new();
        }

        // Namen: je 24 UTF-16-Zeichen, nicht zwingend nullterminiert
        let anzahl_namen = DeviceCapabilitiesW(name.as_ptr(), port_ptr, DC_BINNAMES, null_mut(), null()).max(0) as usize;
        let mut namen = vec![0u16; anzahl_namen * 24];
        if anzahl_namen > 0 {
            DeviceCapabilitiesW(name.as_ptr(), port_ptr, DC_BINNAMES, namen.as_mut_ptr(), null());
        }

        nummern
            .iter()
            .enumerate()
            .map(|(i, &nr)| {
                let text = if i < anzahl_namen {
                    let stueck = &namen[i * 24..i * 24 + 24];
                    let len = stueck.iter().position(|&c| c == 0).unwrap_or(24);
                    String::from_utf16_lossy(&stueck[..len]).trim().to_string()
                } else {
                    String::new()
                };
                let text = if text.is_empty() { format!("{} {nr}", t("Fach", "Tray")) } else { text };
                (nr, text)
            })
            .collect()
    }
}

/// DEVMODE des Druckers holen, Papiergröße und optional den Einzug setzen.
/// Rückgabe als u64-Puffer (DEVMODE hat treiberspezifische Zusatzdaten).
unsafe fn devmode(drucker: &[u16], papier: Papier, einzug: Option<u16>) -> Result<Vec<u64>, String> {
    let mut h = null_mut();
    if OpenPrinterW(drucker.as_ptr(), &mut h, null()) == 0 {
        return Err(t("Drucker konnte nicht geöffnet werden.", "Could not open the printer.").into());
    }
    let groesse = DocumentPropertiesW(null_mut(), h, drucker.as_ptr(), null_mut(), null(), 0);
    if groesse <= 0 {
        ClosePrinter(h);
        return Err(t("Druckereinstellungen nicht lesbar.", "Could not read printer settings.").into());
    }
    let mut puffer = vec![0u64; (groesse as usize).div_ceil(8)];
    let dm = puffer.as_mut_ptr() as *mut DEVMODEW;
    if DocumentPropertiesW(null_mut(), h, drucker.as_ptr(), dm, null(), DM_OUT_BUFFER) < 0 {
        ClosePrinter(h);
        return Err(t("Druckereinstellungen nicht lesbar.", "Could not read printer settings.").into());
    }

    let p = &mut (*dm).Anonymous1.Anonymous1;
    match papier {
        Papier::A4 => {
            p.dmOrientation = DMORIENT_PORTRAIT as i16;
            p.dmPaperSize = DMPAPER_A4 as i16;
            (*dm).dmFields |= DM_ORIENTATION | DM_PAPERSIZE;
        }
        Papier::Benutzer(breite_mm, hoehe_mm) => {
            // Benutzerdefinierte Größe in 1/10 mm (Etikettendrucker, Sonderformate).
            // DMPAPER_USER ist der dafür vorgesehene Wert – 0 legt bei manchen
            // Treibern (z. B. Brother) eine unbrauchbare Seite an.
            p.dmOrientation = DMORIENT_PORTRAIT as i16;
            p.dmPaperSize = DMPAPER_USER as i16;
            p.dmPaperWidth = (breite_mm * 10.0).round() as i16;
            p.dmPaperLength = (hoehe_mm * 10.0).round() as i16;
            (*dm).dmFields |= DM_ORIENTATION | DM_PAPERSIZE | DM_PAPERWIDTH | DM_PAPERLENGTH;
        }
        Papier::Treiber => {}
    }
    if let Some(nr) = einzug {
        // Papierquelle (Fach/Einzug) wie vom Drucker gemeldet
        p.dmDefaultSource = nr as i16;
        (*dm).dmFields |= DM_DEFAULTSOURCE;
    }
    // vom Treiber prüfen/übernehmen lassen
    DocumentPropertiesW(null_mut(), h, drucker.as_ptr(), dm, dm, DM_IN_BUFFER | DM_OUT_BUFFER);
    ClosePrinter(h);
    Ok(puffer)
}

/// Druckt das Dokument direkt auf `drucker`.
/// `einzug`: Fachnummer aus [`einzuege`], `None` = Druckereinstellung.
pub fn drucken(d: &Dokument, drucker: &str, titel: &str, einzug: Option<u16>, papier: Papier) -> Result<(), String> {
    unsafe {
        let name = wide(drucker);
        let dm = devmode(&name, papier, einzug)?;
        let hdc = CreateDCW(wide("WINSPOOL").as_ptr(), name.as_ptr(), null(), dm.as_ptr() as *const DEVMODEW);
        if hdc.is_null() {
            return Err(if crate::sprache::en() { format!("Printer “{drucker}” is not available.") } else { format!("Drucker „{drucker}“ nicht verfügbar.") });
        }

        // Sicherung: passt der Druck auf die Seite, die der Treiber angelegt hat?
        // Sonst lieber abbrechen als ein leeres Blatt auszugeben.
        let mm = |dev: i32, dpi: i32| dev as f32 / dpi.max(1) as f32 * 25.4;
        let seite_b = mm(GetDeviceCaps(hdc, PHYSICALWIDTH as _), GetDeviceCaps(hdc, LOGPIXELSX as _));
        let seite_h = mm(GetDeviceCaps(hdc, PHYSICALHEIGHT as _), GetDeviceCaps(hdc, LOGPIXELSY as _));
        let (druck_b, druck_h) = d.ausdehnung();
        if seite_b < 10.0 || seite_h < 10.0 || druck_b > seite_b + 1.0 || druck_h > seite_h + 1.0 {
            DeleteDC(hdc);
            return Err(if crate::sprache::en() {
                format!(
                    "The printer set up a page of {seite_b:.0} × {seite_h:.0} mm, but the print reaches {druck_b:.0} × {druck_h:.0} mm. \
                     Change “Paper size for the printer” under “Layout & calibration” (e.g. to A4)."
                )
            } else {
                format!(
                    "Der Drucker hat eine Seite von {seite_b:.0} × {seite_h:.0} mm angelegt, der Druck reicht aber bis {druck_b:.0} × {druck_h:.0} mm. \
                     Bitte unter „Layout & Kalibrierung“ das „Papierformat für den Drucker“ ändern (z. B. auf A4)."
                )
            });
        }

        // Eingebettete Schrift nur für dieses Programm laden
        let mut anz = 0u32;
        let font_res = AddFontMemResourceEx(SCHRIFT.as_ptr() as *const c_void, SCHRIFT.len() as u32, null(), std::ptr::addr_of_mut!(anz));

        let ergebnis = seiten_drucken(hdc, d, titel);

        if !font_res.is_null() {
            RemoveFontMemResourceEx(font_res);
        }
        DeleteDC(hdc);
        ergebnis
    }
}

unsafe fn seiten_drucken(hdc: HDC, d: &Dokument, titel: &str) -> Result<(), String> {
    let dpi_x = GetDeviceCaps(hdc, LOGPIXELSX as _) as f32;
    let dpi_y = GetDeviceCaps(hdc, LOGPIXELSY as _) as f32;
    let rand_x = GetDeviceCaps(hdc, PHYSICALOFFSETX as _) as f32;
    let rand_y = GetDeviceCaps(hdc, PHYSICALOFFSETY as _) as f32;
    // mm vom Papierrand → Geräteeinheiten im bedruckbaren Bereich
    let px = |mm: f32| (mm / 25.4 * dpi_x - rand_x).round() as i32;
    let py = |mm: f32| (mm / 25.4 * dpi_y - rand_y).round() as i32;

    let titel_w = wide(titel);
    let info = DOCINFOW {
        cbSize: std::mem::size_of::<DOCINFOW>() as i32,
        lpszDocName: titel_w.as_ptr(),
        lpszOutput: null(),
        lpszDatatype: null(),
        fwType: 0,
    };
    if StartDocW(hdc, &info) <= 0 {
        return Err(t("Druckauftrag konnte nicht gestartet werden.", "Could not start the print job.").into());
    }

    let stift = CreatePen(PS_SOLID, ((LINIENSTAERKE_MM / 25.4 * dpi_x).round() as i32).max(1), 0);
    let schriftname = wide(SCHRIFT_NAME);

    for seite in &d.seiten {
        if StartPage(hdc) <= 0 {
            AbortDoc(hdc);
            DeleteObject(stift as _);
            return Err(t("Seite konnte nicht gestartet werden.", "Could not start the page.").into());
        }
        let alter_stift = SelectObject(hdc, stift as _);
        SetBkMode(hdc, TRANSPARENT as _);
        SetTextColor(hdc, 0);

        for el in &seite.elemente {
            match el {
                Element::Linie { punkte, geschlossen } => {
                    let mut pkt: Vec<POINT> = punkte.iter().map(|&(x, y)| POINT { x: px(x), y: py(y) }).collect();
                    if *geschlossen {
                        if let Some(&erster) = pkt.first() {
                            pkt.push(erster);
                        }
                    }
                    Polyline(hdc, pkt.as_ptr(), pkt.len() as i32);
                }
                Element::Text { x, grundlinie, pt, text, ausrichtung } => {
                    // negative Höhe = Schriftgröße (Em) in Geräteeinheiten
                    let hoehe = -((pt / 72.0) * dpi_y).round() as i32;
                    let font = CreateFontW(
                        hoehe, 0, 0, 0,
                        FW_BOLD as _, 0, 0, 0,
                        DEFAULT_CHARSET as _, OUT_TT_ONLY_PRECIS as _, CLIP_DEFAULT_PRECIS as _,
                        ANTIALIASED_QUALITY as _, (DEFAULT_PITCH | FF_DONTCARE) as _,
                        schriftname.as_ptr(),
                    );
                    let alte_schrift = SelectObject(hdc, font as _);
                    let ausr = match ausrichtung {
                        Ausrichtung::Links => TA_LEFT,
                        Ausrichtung::Mitte => TA_CENTER,
                    };
                    SetTextAlign(hdc, ausr | TA_BASELINE);
                    let t: Vec<u16> = text.encode_utf16().collect();
                    TextOutW(hdc, px(*x), py(*grundlinie), t.as_ptr(), t.len() as i32);
                    SelectObject(hdc, alte_schrift);
                    DeleteObject(font as _);
                }
            }
        }

        SelectObject(hdc, alter_stift);
        if EndPage(hdc) <= 0 {
            AbortDoc(hdc);
            DeleteObject(stift as _);
            return Err(t("Seite konnte nicht gedruckt werden.", "Could not print the page.").into());
        }
    }

    DeleteObject(stift as _);
    if EndDoc(hdc) <= 0 {
        return Err(t("Druckauftrag konnte nicht abgeschlossen werden.", "Could not finish the print job.").into());
    }
    Ok(())
}
