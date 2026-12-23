//! Baut das echte Portal aus `portal/` in ein Testverzeichnis und prüft das Ergebnis:
//! gleiche Texte in allen Sprachen, keine Inline-Skripte oder -Stile, keine fremden
//! Ressourcen, alle internen Links erreichbar, Grundgerüst für Barrierefreiheit.

// Hilfsfunktion `bauen` ist kein #[test], darf aber wie ein Test abbrechen.
#![allow(clippy::expect_used)]

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use regex::Regex;

/// Alle Sprachen des Portals (docs/sprachen.md), alphabetisch.
const SPRACHEN: [&str; 22] = [
    "ca", "cs", "da", "de", "en", "es", "et", "fi", "fr", "gl", "hr", "hu", "it", "lt", "lv", "nl",
    "pl", "pt", "ro", "sk", "sl", "sv",
];

fn wurzel() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn bauen(name: &str) -> (PathBuf, Vec<PathBuf>) {
    let ziel = std::env::temp_dir().join(format!("portal-bau-test-{}-{name}", std::process::id()));
    let dateien = portal_bau::bauen(
        &wurzel().join("portal"),
        &ziel,
        &wurzel().join("Cargo.toml"),
        "9.9.9",
        time::macros::date!(2026 - 12 - 18),
    )
    .expect("Portal baut");
    (ziel, dateien)
}

/// Liest eine Seite; minijinja schreibt `/` in Attributen als `&#x2f;`.
fn html(pfad: &Path) -> String {
    fs::read_to_string(pfad)
        .expect("Seite lesbar")
        .replace("&#x2f;", "/")
}

fn html_dateien(dateien: &[PathBuf]) -> Vec<&PathBuf> {
    dateien
        .iter()
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("html"))
        .collect()
}

#[test]
fn alle_sprachen_haben_dieselben_schluessel_und_inhalte() {
    let quelle = wurzel().join("portal");
    let sprachen = portal_bau::sprachen(&quelle).unwrap();
    let kuerzel: Vec<&str> = sprachen.keys().map(String::as_str).collect();
    assert_eq!(kuerzel, SPRACHEN, "Sprachliste, siehe docs/sprachen.md");
    let de = portal_bau::schluessel(&sprachen["de"]);
    for (k, t) in &sprachen {
        assert_eq!(portal_bau::schluessel(t), de, "texte/{k}.toml");
        for s in portal_bau::seiten(&quelle).unwrap() {
            assert!(
                sprachen[k]["seiten"].get(&s.id).is_some(),
                "texte/{k}.toml: [seiten.{}] fehlt",
                s.id
            );
            // Lange Texte sind in Deutsch und Englisch Pflicht, sonst springt Englisch ein.
            if s.inhalt && (k == "de" || k == "en") {
                let md = quelle.join("inhalt").join(k).join(format!("{}.md", s.id));
                assert!(md.is_file(), "{} fehlt", md.display());
            }
        }
    }
}

#[test]
fn keine_inline_skripte_stile_oder_fremden_ressourcen() {
    let (ziel, dateien) = bauen("skripte");
    let skript = Regex::new(r"(?is)<script(?:\s[^>]*)?>").unwrap();
    let stil = Regex::new(r#"(?i)<style|\sstyle\s*=|\son[a-z]+\s*="#).unwrap();
    let fremd = Regex::new(r#"(?i)\s(?:src|srcset)\s*=\s*"(?:https?:)?//"#).unwrap();
    let fremd_link =
        Regex::new(r#"(?i)<link[^>]*rel="(?:stylesheet|icon|preload)"[^>]*href="(?:https?:)?//"#)
            .unwrap();
    for d in html_dateien(&dateien) {
        let s = fs::read_to_string(d).unwrap();
        assert!(
            !skript.is_match(&s),
            "{}: <script> (Stufe 1 braucht kein JavaScript)",
            d.display()
        );
        assert!(
            !stil.is_match(&s),
            "{}: Inline-Stil oder Ereignis-Attribut",
            d.display()
        );
        assert!(!fremd.is_match(&s), "{}: fremde Ressource", d.display());
        assert!(
            !fremd_link.is_match(&s),
            "{}: fremdes Stylesheet/Icon",
            d.display()
        );
    }
    fs::remove_dir_all(ziel).ok();
}

#[test]
fn grundgeruest_fuer_barrierefreiheit() {
    let (ziel, dateien) = bauen("grundgeruest");
    let h1 = Regex::new(r"(?i)<h1[\s>]").unwrap();
    let lang = Regex::new(r#"<html lang="([a-z]{2})">"#).unwrap();
    let img = Regex::new(r"(?i)<img\s[^>]*>").unwrap();
    let id = Regex::new(r#"\sid="([^"]+)""#).unwrap();
    for d in html_dateien(&dateien) {
        let s = fs::read_to_string(d).unwrap();
        assert!(lang.is_match(&s), "{}: lang fehlt", d.display());
        assert_eq!(
            h1.find_iter(&s).count(),
            1,
            "{}: genau eine h1",
            d.display()
        );
        assert!(
            s.contains("<title>") && !s.contains("<title></title>"),
            "{}: title",
            d.display()
        );
        assert!(
            s.contains(r#"id="inhalt""#),
            "{}: Sprungziel #inhalt",
            d.display()
        );
        if !d.ends_with("index.html") || d.parent() != Some(ziel.as_path()) {
            assert!(
                s.contains(r##"href="#inhalt""##),
                "{}: Sprungmarke",
                d.display()
            );
        }
        for i in img.find_iter(&s) {
            assert!(
                i.as_str().contains("alt="),
                "{}: Bild ohne alt: {}",
                d.display(),
                i.as_str()
            );
            assert!(
                i.as_str().contains("width=") && i.as_str().contains("height="),
                "{}: Bild ohne Größe",
                d.display()
            );
        }
        let mut ids = BTreeSet::new();
        for c in id.captures_iter(&s) {
            assert!(
                ids.insert(c[1].to_owned()),
                "{}: id {} doppelt",
                d.display(),
                &c[1]
            );
        }
    }
    fs::remove_dir_all(ziel).ok();
}

#[test]
fn interne_links_fuehren_zu_dateien() {
    let (ziel, dateien) = bauen("links");
    let link = Regex::new(r##"(?:href|src|srcset)="(/[^"#]*)"##).unwrap();
    let mut geprueft = 0;
    for d in html_dateien(&dateien) {
        let s = html(d);
        for c in link.captures_iter(&s) {
            let pfad = &c[1];
            // /v1/ und /portal/api/ liefert nicht das Portal aus
            if pfad.starts_with("/v1/") || pfad.starts_with("/portal/api/") {
                continue;
            }
            let mut f = ziel.join(pfad.trim_start_matches('/'));
            if pfad.ends_with('/') {
                f = f.join("index.html");
            }
            assert!(f.is_file(), "{}: Link {pfad} führt ins Leere", d.display());
            geprueft += 1;
        }
    }
    assert!(geprueft > 100, "zu wenige Links geprüft: {geprueft}");
    fs::remove_dir_all(ziel).ok();
}

#[test]
fn security_txt_nach_rfc_9116() {
    let (ziel, _) = bauen("security");
    let s = fs::read_to_string(ziel.join(".well-known/security.txt")).unwrap();
    assert!(s.contains("Contact: mailto:"));
    assert!(s.contains("Expires: 2027-06-16T00:00:00Z"), "{s}");
    assert!(s.contains("Canonical: https://seals.ppc.at/.well-known/security.txt"));
    fs::remove_dir_all(ziel).ok();
}

#[test]
fn rohes_html_im_markdown_wird_maskiert() {
    let h = portal_bau::markdown("Text <script>alert(1)</script> und <b style=\"x\">fett</b>");
    assert!(!h.contains("<script"), "{h}");
    assert!(!h.contains("<b "), "{h}");
    assert!(h.contains("&lt;script&gt;"), "{h}");
}

#[test]
fn cra_dokumente_mit_pruefsumme() {
    let (ziel, _) = bauen("cra");
    let seite = fs::read_to_string(ziel.join("de/cra/index.html")).unwrap();
    for name in [
        "SECURITY.md",
        "SECURITY.en.md",
        "CHANGELOG.md",
        "CHANGELOG.en.md",
        "NOTICE",
        "LICENSE",
    ] {
        let inhalt = fs::read(ziel.join("cra").join(name)).unwrap();
        let hash = {
            use sha2::Digest;
            hex::encode(sha2::Sha256::digest(&inhalt))
        };
        assert!(seite.contains(&hash), "{name}: SHA-256 fehlt auf der Seite");
    }
    fs::remove_dir_all(ziel).ok();
}

/// Die CSP und die übrigen Köpfe des Portals stehen wortgleich in allen drei Eingängen.
#[test]
fn sicherheitskoepfe_in_allen_eingaengen_gleich() {
    const CSP: &str = "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; connect-src 'self'; form-action 'self'; manifest-src 'self'; frame-ancestors 'none'; base-uri 'none'";
    for datei in [
        "deploy/sedat/sedat.toml",
        "deploy/nginx/ppc-seal-portal.conf",
        "deploy/apache/seals.ppc.at.conf",
    ] {
        let s = fs::read_to_string(wurzel().join(datei)).unwrap();
        assert!(
            s.contains(CSP),
            "{datei}: CSP des Portals fehlt oder weicht ab"
        );
        for kopf in [
            "X-Content-Type-Options",
            "Referrer-Policy",
            "Cross-Origin-Opener-Policy",
            "Cross-Origin-Resource-Policy",
        ] {
            assert!(s.contains(kopf), "{datei}: {kopf} fehlt");
        }
    }
}

#[test]
fn jede_seite_verlinkt_alle_sprachen() {
    let (ziel, dateien) = bauen("sprachen");
    for d in html_dateien(&dateien) {
        let s = html(d);
        for k in SPRACHEN {
            assert!(
                s.contains(&format!(
                    r#"<link rel="alternate" hreflang="{k}" href="https://seals.ppc.at/{k}/"#
                )),
                "{}: hreflang {k} fehlt",
                d.display()
            );
            assert!(
                s.contains(&format!(r#"hreflang="{k}" lang="{k}""#))
                    || s.contains(&format!(r#"<li lang="{k}">"#)),
                "{}: Umschalter {k} fehlt",
                d.display()
            );
        }
        assert!(
            s.contains(r#"hreflang="x-default" href="https://seals.ppc.at/""#),
            "{}: x-default fehlt",
            d.display()
        );
    }
    fs::remove_dir_all(ziel).ok();
}

/// Rechtstexte ohne Übersetzung zeigen den englischen Text, als Englisch ausgezeichnet und
/// mit Link auf die verbindliche deutsche Fassung; maschinelle Fassungen sind gekennzeichnet.
#[test]
fn ersatztext_und_kennzeichnung() {
    let (ziel, _) = bauen("ersatz");
    let lesen = |p: &str| html(&ziel.join(p).join("index.html"));
    let fr = lesen("fr/datenschutz");
    assert!(
        fr.contains(r#"<div lang="en">"#) && fr.contains(r#"href="/de/datenschutz/" hreflang"#)
    );
    for k in ["de", "en"] {
        assert!(!lesen(&format!("{k}/datenschutz")).contains(r#"<div lang="en">"#));
    }
    for k in SPRACHEN {
        assert_eq!(
            lesen(k).contains("fuss-uebersetzung"),
            k != "de",
            "{k}: Hinweis auf maschinelle Übersetzung"
        );
    }
    fs::remove_dir_all(ziel).ok();
}

/// Jedes deutsche Dokument hat eine englische Fassung, und alle relativen Links in den
/// Markdown-Dateien des Repositorys führen zu einer Datei.
#[test]
fn doku_zweisprachig_und_verlinkt() {
    let w = wurzel();
    let mut dateien: Vec<PathBuf> = Vec::new();
    for e in fs::read_dir(w.join("docs")).unwrap() {
        let p = e.unwrap().path();
        if p.extension().and_then(|x| x.to_str()) == Some("md") {
            let en = w.join("docs/en").join(p.file_name().unwrap());
            assert!(en.is_file(), "{} fehlt", en.display());
            dateien.extend([p, en]);
        }
    }
    for name in [
        "README",
        "CHANGELOG",
        "CONTRIBUTING",
        "SECURITY",
        "deploy/README",
        "sicherheit/audits/README",
    ] {
        dateien.push(w.join(format!("{name}.md")));
        dateien.push(w.join(format!("{name}.en.md")));
    }
    let link = Regex::new(r"\]\(([^)#\s]+)(?:#[^)]*)?\)").unwrap();
    let code = Regex::new(r"(?s)```.*?```").unwrap();
    for d in &dateien {
        assert!(d.is_file(), "{} fehlt", d.display());
        let s = fs::read_to_string(d).unwrap();
        for c in link.captures_iter(&code.replace_all(&s, "")) {
            let ziel = &c[1];
            if ziel.contains("://") || ziel.starts_with("mailto:") || ziel.contains('…') {
                continue;
            }
            assert!(
                d.parent().unwrap().join(ziel).exists(),
                "{}: Link {ziel} führt ins Leere",
                d.display()
            );
        }
    }
}

/// nginx und Apache kennen für die Fehlerseiten dieselben Sprachen wie das Portal.
#[test]
fn fehlerseiten_in_nginx_und_apache_fuer_alle_sprachen() {
    let muster = SPRACHEN.join("|");
    for datei in [
        "deploy/nginx/seals.ppc.at",
        "deploy/apache/seals.ppc.at.conf",
    ] {
        let s = fs::read_to_string(wurzel().join(datei)).unwrap();
        assert!(s.contains(&muster), "{datei}: Sprachliste {muster} fehlt");
    }
}
