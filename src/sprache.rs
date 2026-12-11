//! Zweisprachigkeit (Deutsch/Englisch).
//! Die aktive Sprache liegt global, damit auch Layout, Update und
//! Druckausgabe ohne Durchreichen übersetzen können.

use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Default)]
pub enum Sprache {
    /// Systemsprache (Deutsch, wenn das System auf Deutsch steht, sonst Englisch)
    #[default]
    Auto,
    De,
    En,
}

static ENGLISCH: AtomicBool = AtomicBool::new(false);

/// Systemsprache erkennen.
fn system_ist_deutsch() -> bool {
    sys_locale::get_locale()
        .map(|l| l.to_lowercase().starts_with("de"))
        .unwrap_or(true)
}

/// Aktive Sprache setzen.
pub fn setzen(s: Sprache) {
    let en = match s {
        Sprache::De => false,
        Sprache::En => true,
        Sprache::Auto => !system_ist_deutsch(),
    };
    ENGLISCH.store(en, Ordering::Relaxed);
}

/// Ist gerade Englisch aktiv?
pub fn en() -> bool {
    ENGLISCH.load(Ordering::Relaxed)
}

/// Text in der aktiven Sprache.
pub fn t(de: &'static str, en_text: &'static str) -> &'static str {
    if en() {
        en_text
    } else {
        de
    }
}
