//! Update-Funktion: fragt das neueste GitHub-Release ab, lädt die passende
//! Programmdatei für dieses System und ersetzt die laufende Datei.

use crate::sprache::t;
use std::io::Read;
use std::path::PathBuf;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const API: &str = "https://api.github.com/repos/areadox/Umweltplakettendrucker/releases/latest";
const MAX_GROESSE: u64 = 100 * 1024 * 1024;

#[derive(Clone, Debug)]
pub struct Release {
    pub version: String,
    pub download: String,
    pub seite: String,
}

/// Name der Release-Datei für dieses System (muss zum Release-Workflow passen).
pub fn datei_name() -> Option<&'static str> {
    if cfg!(all(windows, target_arch = "x86_64")) {
        Some("umweltplakettendrucker-windows-x86_64.exe")
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        Some("umweltplakettendrucker-linux-x86_64")
    } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        Some("umweltplakettendrucker-macos-aarch64")
    } else if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
        Some("umweltplakettendrucker-macos-x86_64")
    } else {
        None
    }
}

/// „v1.2.3“ → [1, 2, 3]
fn zahlen(v: &str) -> Vec<u64> {
    v.trim()
        .trim_start_matches(['v', 'V'])
        .split(['-', '+'])
        .next()
        .unwrap_or("")
        .split('.')
        .map(|t| t.parse().unwrap_or(0))
        .collect()
}

pub fn ist_neuer(kandidat: &str, aktuell: &str) -> bool {
    let (mut a, mut b) = (zahlen(kandidat), zahlen(aktuell));
    let n = a.len().max(b.len());
    a.resize(n, 0);
    b.resize(n, 0);
    a > b
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(30))
        .user_agent(&format!("Umweltplakettendrucker/{VERSION}"))
        .build()
}

/// `Ok(None)`: kein neueres Release (oder noch gar keins).
pub fn pruefen() -> Result<Option<Release>, String> {
    let antwort = match agent().get(API).set("Accept", "application/vnd.github+json").call() {
        Ok(a) => a,
        Err(ureq::Error::Status(404, _)) => return Ok(None),
        Err(e) => return Err(format!("{}: {e}", t("Update-Prüfung fehlgeschlagen", "Update check failed"))),
    };
    let text = antwort
        .into_string()
        .map_err(|e| format!("{}: {e}", t("Antwort von GitHub nicht lesbar", "Could not read GitHub response")))?;
    let json: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", t("Antwort von GitHub nicht lesbar", "Could not read GitHub response")))?;

    let tag = json["tag_name"].as_str().unwrap_or_default().to_string();
    if tag.is_empty() || !ist_neuer(&tag, VERSION) {
        return Ok(None);
    }
    let seite = json["html_url"].as_str().unwrap_or_default().to_string();
    let name = datei_name().ok_or(t("Für dieses System gibt es keine fertige Version.", "There is no ready-made build for this system."))?;
    let download = json["assets"]
        .as_array()
        .and_then(|a| a.iter().find(|x| x["name"].as_str() == Some(name)))
        .and_then(|x| x["browser_download_url"].as_str())
        .ok_or_else(|| if crate::sprache::en() { format!("Version {tag} contains no file for this system.") } else { format!("Version {tag} enthält keine Datei für dieses System.") })?
        .to_string();
    Ok(Some(Release { version: tag.trim_start_matches('v').to_string(), download, seite }))
}

/// Lädt das Release und ersetzt die laufende Programmdatei.
/// Gibt den Pfad zurück, unter dem das Programm neu gestartet werden kann.
pub fn installieren(r: &Release) -> Result<PathBuf, String> {
    // Pfad vorher merken – unter Linux zeigt current_exe nach dem Ersetzen ins Leere
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;

    let antwort = agent()
        .get(&r.download)
        .call()
        .map_err(|e| format!("{}: {e}", t("Download fehlgeschlagen", "Download failed")))?;
    let mut daten = Vec::new();
    antwort
        .into_reader()
        .take(MAX_GROESSE)
        .read_to_end(&mut daten)
        .map_err(|e| format!("{}: {e}", t("Download abgebrochen", "Download aborted")))?;
    if daten.len() < 100 * 1024 {
        return Err(t("Heruntergeladene Datei ist unvollständig.", "Downloaded file is incomplete.").into());
    }

    let tmp = std::env::temp_dir().join(format!("umweltplakettendrucker-update-{}", std::process::id()));
    std::fs::write(&tmp, &daten).map_err(|e| format!("{}: {e}", t("Zwischenspeichern", "Temporary save")))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755));
    }
    let ergebnis = self_replace::self_replace(&tmp).map_err(|e| format!("{}: {e}", t("Programmdatei ersetzen", "Replacing program file")));
    let _ = std::fs::remove_file(&tmp);
    ergebnis.map(|_| exe)
}

/// Startet die (neue) Programmdatei und beendet diese Instanz.
pub fn neu_starten(exe: &PathBuf) -> ! {
    let _ = std::process::Command::new(exe).spawn();
    std::process::exit(0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versionsvergleich() {
        assert!(ist_neuer("v0.0.2", "0.0.1"));
        assert!(ist_neuer("0.1", "0.0.9"));
        assert!(ist_neuer("v1.0.0", "0.9.9"));
        assert!(!ist_neuer("v0.0.1", "0.0.1"));
        assert!(!ist_neuer("v0.0.1", "0.0.2"));
        assert!(!ist_neuer("v0.1.0-beta", "0.1.0"));
    }
}
