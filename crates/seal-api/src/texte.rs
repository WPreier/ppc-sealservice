//! Texte in mehreren Sprachen (docs/sprachen.md).
//!
//! * **HTTP** (Meldungen der API, Startseite): eine JSON-Datei je Sprache unter `texts/`,
//!   gewählt nach dem Kopf `Accept-Language`; ohne Kopf oder ohne passende Sprache Deutsch.
//! * **Programm** (Verwaltungsbefehle, Journal): Deutsch und Englisch mit dem Makro [`tx!`],
//!   gewählt nach `SEAL_SPRACHE`, sonst nach `LC_ALL`, `LC_MESSAGES` oder `LANG`.

use std::collections::BTreeMap;
use std::sync::LazyLock;

/// Sprache, wenn nichts anderes verlangt ist.
pub const STANDARD: &str = "de";

macro_rules! dateien {
    ($($k:literal),* $(,)?) => {
        [$(($k, include_str!(concat!("../texts/", $k, ".json")))),*]
    };
}

/// Alle Sprachdateien (dieselben Sprachen wie im Portal).
const DATEIEN: [(&str, &str); 22] = dateien![
    "ca", "cs", "da", "de", "en", "es", "et", "fi", "fr", "gl", "hr", "hu", "it", "lt", "lv", "nl",
    "pl", "pt", "ro", "sk", "sl", "sv",
];

type Tabelle = BTreeMap<String, String>;

static TEXTE: LazyLock<BTreeMap<&'static str, Tabelle>> = LazyLock::new(|| {
    DATEIEN
        .iter()
        .map(|(k, t)| (*k, serde_json::from_str(t).unwrap_or_default()))
        .collect()
});

/// Alle Sprachkürzel.
pub fn sprachen() -> impl Iterator<Item = &'static str> {
    DATEIEN.iter().map(|(k, _)| *k)
}

/// Text zu `schluessel` in `sprache`; `{0}` wird durch `wert` ersetzt.
pub fn text(sprache: &str, schluessel: &str, wert: &str) -> String {
    let t = TEXTE
        .get(sprache)
        .and_then(|t| t.get(schluessel))
        .or_else(|| TEXTE.get(STANDARD).and_then(|t| t.get(schluessel)))
        .map_or(schluessel, String::as_str);
    t.replace("{0}", wert)
}

/// Wählt die Sprache nach `Accept-Language` (RFC 9110 Abschnitt 12.5.4): höchster Wert `q`,
/// bei Gleichstand die zuerst genannte; verglichen wird nur die Hauptsprache (`fr-CA` → `fr`).
pub fn waehlen(accept_language: Option<&str>) -> &'static str {
    let mut beste: Option<(&'static str, f32)> = None;
    for teil in accept_language.unwrap_or_default().split(',') {
        let mut stuecke = teil.split(';');
        let name = stuecke.next().unwrap_or_default().trim();
        let haupt = name.split('-').next().unwrap_or_default();
        let q = stuecke
            .find_map(|s| s.trim().strip_prefix("q="))
            .map_or(1.0, |q| q.trim().parse().unwrap_or(0.0));
        let Some(k) = sprachen().find(|k| k.eq_ignore_ascii_case(haupt)) else {
            continue;
        };
        if q > 0.0 && beste.is_none_or(|(_, b)| q > b) {
            beste = Some((k, q));
        }
    }
    beste.map_or(STANDARD, |(k, _)| k)
}

/// `true`, wenn Verwaltungsbefehle und Journal Englisch sprechen sollen.
pub fn englisch() -> bool {
    static ENGLISCH: LazyLock<bool> = LazyLock::new(|| {
        ["SEAL_SPRACHE", "LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .find_map(|n| std::env::var(n).ok().filter(|v| !v.trim().is_empty()))
            .is_some_and(|v| v.trim().to_ascii_lowercase().starts_with("en"))
    });
    *ENGLISCH
}

/// Text des Programms: zuerst Deutsch, dann Englisch, beide wie bei `format!`.
macro_rules! tx {
    ($de:literal, $en:literal $(,)?) => {
        if $crate::texte::englisch() {
            format!($en)
        } else {
            format!($de)
        }
    };
}
pub(crate) use tx;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alle_sprachen_vollstaendig() {
        let de = &TEXTE["de"];
        assert!(de.len() > 20);
        for k in sprachen() {
            let t = &TEXTE[k];
            assert!(t.keys().eq(de.keys()), "texts/{k}.json: andere Schlüssel");
            for (s, w) in t {
                assert!(!w.trim().is_empty(), "{k}.{s} leer");
                assert_eq!(w.contains("{0}"), de[s].contains("{0}"), "{k}.{s}: {{0}}");
            }
        }
    }

    #[test]
    fn dieselben_sprachen_wie_das_portal() {
        let ordner = concat!(env!("CARGO_MANIFEST_DIR"), "/../../portal/texts");
        let mut portal: Vec<String> = std::fs::read_dir(ordner)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|x| x == "toml"))
            .map(|p| p.file_stem().unwrap().to_str().unwrap().to_owned())
            .collect();
        portal.sort();
        assert!(portal.iter().map(String::as_str).eq(sprachen()));
    }

    #[test]
    fn auswahl_nach_accept_language() {
        for (kopf, soll) in [
            (None, "de"),
            (Some(""), "de"),
            (Some("*"), "de"),
            (Some("ja"), "de"),
            (Some("ja, en;q=0.5"), "en"),
            (Some("fr-CA,fr;q=0.8,en;q=0.5"), "fr"),
            (Some("en;q=0.5, SL ; q=0.9"), "sl"),
            (Some("en;q=0, pl;q=0.1"), "pl"),
            (Some("en;q=kaputt"), "de"),
        ] {
            assert_eq!(waehlen(kopf), soll, "{kopf:?}");
        }
    }

    #[test]
    fn wert_wird_eingesetzt() {
        assert_eq!(
            text("en", "header_missing", "PPC-Time"),
            "header PPC-Time missing"
        );
        assert_eq!(text("xx", "no_checkpoint", ""), "kein Checkpoint");
    }
}
