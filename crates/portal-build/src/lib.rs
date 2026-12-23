//! Baut die statischen Seiten des PPC-Seal-Portals (docs/portal-plan.md, Abschnitt 4).
//!
//! Eingaben unter `portal/`:
//!
//! * `seiten.toml`: welche Seiten es gibt, mit Pfad und Vorlage,
//! * `texts/<sprache>.toml`: alle kurzen Texte einer Sprache (eine Datei je Sprache),
//! * `content/<sprache>/<seite>.md`: lange Texte (Impressum, Datenschutz …) in Markdown;
//!   fehlt die Datei, steht der englische Text mit einem Hinweis auf der Seite,
//! * `templates/*.html`: Vorlagen (minijinja, HTML wird automatisch maskiert),
//! * `assets/`: CSS, Logo, Favicon; wird unverändert kopiert.
//!
//! Ausgabe: ein Verzeichnis, das Seda (oder nginx/Apache) direkt ausliefert. Kein
//! Inline-Skript, kein Inline-Stil, keine fremden Server; das prüfen die Tests.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use minijinja::{Environment, Value, context};
use pulldown_cmark::{Event, Options, Parser, html};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Fehler beim Bauen, mit verständlicher Meldung.
#[derive(Debug)]
pub struct Fehler(pub String);

impl fmt::Display for Fehler {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Fehler {}

/// `true`, wenn die Meldungen Englisch sein sollen: `SEAL_SPRACHE`, sonst `LC_ALL`,
/// `LC_MESSAGES` oder `LANG` beginnt mit `en` (wie bei `seal-api`).
pub fn englisch() -> bool {
    ["SEAL_SPRACHE", "LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|n| std::env::var(n).ok().filter(|v| !v.trim().is_empty()))
        .is_some_and(|v| v.trim().to_ascii_lowercase().starts_with("en"))
}

/// Meldung: zuerst Deutsch, dann Englisch, beide wie bei `format!`.
#[macro_export]
macro_rules! tx {
    ($de:literal, $en:literal $(,)?) => {
        if $crate::englisch() {
            format!($en)
        } else {
            format!($de)
        }
    };
}

fn fehler(text: impl Into<String>) -> Fehler {
    Fehler(text.into())
}

fn lesen(pfad: &Path) -> Result<String, Fehler> {
    fs::read_to_string(pfad).map_err(|e| fehler(format!("{}: {e}", pfad.display())))
}

fn schreiben(pfad: &Path, inhalt: &[u8]) -> Result<(), Fehler> {
    if let Some(eltern) = pfad.parent() {
        fs::create_dir_all(eltern).map_err(|e| fehler(format!("{}: {e}", eltern.display())))?;
    }
    fs::write(pfad, inhalt).map_err(|e| fehler(format!("{}: {e}", pfad.display())))
}

/// Eine Seite aus `seiten.toml`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Seite {
    /// Kennung, zugleich Schlüssel unter `[seiten.<id>]` in den Sprachdateien.
    pub id: String,
    /// Pfad unterhalb von `/<sprache>/`, leer für die Startseite, sonst mit `/` am Ende.
    pub pfad: String,
    /// Vorlage unter `templates/`.
    pub vorlage: String,
    /// Langer Text aus `content/<sprache>/<id>.md`.
    #[serde(default)]
    pub inhalt: bool,
    /// In der Fußzeile verlinken.
    #[serde(default)]
    pub fuss: bool,
    /// In der Hauptnavigation verlinken.
    #[serde(default)]
    pub navigation: bool,
}

/// Ein CRA-Dokument aus dem Repository, das unter `/cra/` ausgeliefert wird.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CraDatei {
    /// Schlüssel unter `[seiten.cra.dokumente.<schluessel>]` in den Sprachdateien.
    pub schluessel: String,
    /// Pfad im Repository, z. B. `SECURITY.md`.
    pub datei: String,
    /// Sprache des Dokuments (Kürzel), wird neben dem Dateinamen angezeigt.
    pub sprache: String,
}

#[derive(Debug, Deserialize)]
struct SeitenDatei {
    seite: Vec<Seite>,
    fehlerseite: Vec<u16>,
    #[serde(default)]
    cra: Vec<CraDatei>,
}

fn seiten_datei(quelle: &Path) -> Result<SeitenDatei, Fehler> {
    toml::from_str(&lesen(&quelle.join("seiten.toml"))?)
        .map_err(|e| fehler(format!("seiten.toml: {e}")))
}

/// Alle Seiten des Portals.
pub fn seiten(quelle: &Path) -> Result<Vec<Seite>, Fehler> {
    Ok(seiten_datei(quelle)?.seite)
}

/// Sprachdateien unter `texts/`, sortiert nach Kürzel (z. B. `de`, `en`).
pub fn sprachen(quelle: &Path) -> Result<BTreeMap<String, toml::Table>, Fehler> {
    let ordner = quelle.join("texts");
    let mut alle = BTreeMap::new();
    let eintraege =
        fs::read_dir(&ordner).map_err(|e| fehler(format!("{}: {e}", ordner.display())))?;
    for e in eintraege {
        let pfad = e.map_err(|e| fehler(e.to_string()))?.path();
        if pfad.extension().and_then(|x| x.to_str()) != Some("toml") {
            continue;
        }
        let kuerzel = pfad
            .file_stem()
            .and_then(|x| x.to_str())
            .ok_or_else(|| {
                let pfad = pfad.display();
                fehler(tx!("{pfad}: ungültiger Name", "{pfad}: invalid name"))
            })?
            .to_owned();
        let tabelle: toml::Table = toml::from_str(&lesen(&pfad)?)
            .map_err(|e| fehler(format!("{}: {e}", pfad.display())))?;
        alle.insert(kuerzel, tabelle);
    }
    if alle.is_empty() {
        return Err(fehler(tx!(
            "keine Sprachdatei unter texts/",
            "no language file under texts/"
        )));
    }
    Ok(alle)
}

/// Alle Schlüssel einer Sprachdatei in Punktschreibweise (`nav.start`).
pub fn schluessel(tabelle: &toml::Table) -> Vec<String> {
    fn sammeln(praefix: &str, t: &toml::Table, aus: &mut Vec<String>) {
        for (k, v) in t {
            let name = if praefix.is_empty() {
                k.clone()
            } else {
                format!("{praefix}.{k}")
            };
            match v {
                toml::Value::Table(unter) => sammeln(&name, unter, aus),
                _ => aus.push(name),
            }
        }
    }
    let mut aus = Vec::new();
    sammeln("", tabelle, &mut aus);
    aus.sort();
    aus
}

/// Herstellerangaben aus `[workspace.metadata.hersteller]` der Cargo.toml.
pub fn hersteller(cargo_toml: &Path) -> Result<toml::Table, Fehler> {
    let t: toml::Table = toml::from_str(&lesen(cargo_toml)?)
        .map_err(|e| fehler(format!("{}: {e}", cargo_toml.display())))?;
    t.get("workspace")
        .and_then(|w| w.get("metadata"))
        .and_then(|m| m.get("hersteller"))
        .and_then(|h| h.as_table())
        .cloned()
        .ok_or_else(|| {
            fehler(tx!(
                "Cargo.toml: [workspace.metadata.hersteller] fehlt",
                "Cargo.toml: [workspace.metadata.hersteller] missing"
            ))
        })
}

/// Markdown nach HTML; rohes HTML im Markdown wird als Text ausgegeben, damit kein
/// Inline-Skript oder -Stil in die Seiten kommt.
pub fn markdown(text: &str) -> String {
    let mut optionen = Options::empty();
    optionen.insert(Options::ENABLE_TABLES);
    let ereignisse = Parser::new_ext(text, optionen).map(|e| match e {
        Event::Html(h) | Event::InlineHtml(h) => Event::Text(h),
        anders => anders,
    });
    let mut aus = String::new();
    html::push_html(&mut aus, ereignisse);
    aus
}

fn url(sprache: &str, pfad: &str) -> String {
    format!("/{sprache}/{pfad}")
}

fn sprachname<'a>(kuerzel: &'a str, texte: &'a toml::Table) -> &'a str {
    texte
        .get("sprache")
        .and_then(|s| s.get("name"))
        .and_then(|n| n.as_str())
        .unwrap_or(kuerzel)
}

/// Sprache, deren lange Texte einspringen, wenn eine Übersetzung fehlt.
pub const ERSATZSPRACHE: &str = "en";

/// Reihenfolge für Umschalter und Sprachwahl: Deutsch, Englisch, dann nach Kürzel.
fn reihenfolge(sprachen: &BTreeMap<String, toml::Table>) -> Vec<(&String, &toml::Table)> {
    let mut liste: Vec<_> = sprachen.iter().collect();
    liste.sort_by_key(|(k, _)| match k.as_str() {
        "de" => 0,
        "en" => 1,
        _ => 2,
    });
    liste
}

/// Sprachumschalter: dieselbe Seite in jeder Sprache.
fn umschalter(sprachen: &BTreeMap<String, toml::Table>, pfad: &str) -> Vec<Value> {
    reihenfolge(sprachen)
        .into_iter()
        .map(|(k, t)| context! { code => k, name => sprachname(k, t), url => url(k, pfad) })
        .collect()
}

fn assets_kopieren(von: &Path, nach: &Path, dateien: &mut Vec<PathBuf>) -> Result<(), Fehler> {
    let eintraege = fs::read_dir(von).map_err(|e| fehler(format!("{}: {e}", von.display())))?;
    for e in eintraege {
        let e = e.map_err(|e| fehler(e.to_string()))?;
        let typ = e.file_type().map_err(|e| fehler(e.to_string()))?;
        let ziel = nach.join(e.file_name());
        if typ.is_dir() {
            assets_kopieren(&e.path(), &ziel, dateien)?;
        } else if typ.is_file() {
            let inhalt =
                fs::read(e.path()).map_err(|x| fehler(format!("{}: {x}", e.path().display())))?;
            schreiben(&ziel, &inhalt)?;
            dateien.push(ziel);
        }
        // Verknüpfungen werden nicht kopiert (Seda lehnt sie ab).
    }
    Ok(())
}

/// Baut das Portal aus `quelle` (Verzeichnis `portal/`) nach `ziel`.
///
/// `cargo_toml` liefert die Herstellerangaben, `version` steht in der Fußzeile, `heute`
/// bestimmt das Ablaufdatum in `security.txt` (180 Tage, RFC 9116). Gibt alle
/// geschriebenen Dateien zurück.
pub fn bauen(
    quelle: &Path,
    ziel: &Path,
    cargo_toml: &Path,
    version: &str,
    heute: time::Date,
) -> Result<Vec<PathBuf>, Fehler> {
    let SeitenDatei {
        seite: seiten,
        fehlerseite: fehlerseiten,
        cra,
    } = seiten_datei(quelle)?;
    let repo = cargo_toml.parent().unwrap_or(Path::new("."));
    let sprachen = sprachen(quelle)?;
    let hersteller = hersteller(cargo_toml)?;

    // Gleiche Schlüssel in allen Sprachen, sonst fehlen Texte.
    let mut bezug: Option<(String, Vec<String>)> = None;
    for (kuerzel, t) in &sprachen {
        let s = schluessel(t);
        match &bezug {
            None => bezug = Some((kuerzel.clone(), s)),
            Some((b, bs)) if *bs != s => {
                let fehlt: Vec<_> = bs.iter().filter(|k| !s.contains(k)).collect();
                let zuviel: Vec<_> = s.iter().filter(|k| !bs.contains(k)).collect();
                return Err(fehler(tx!(
                    "texts/{kuerzel}.toml passt nicht zu texts/{b}.toml: fehlt {fehlt:?}, zu viel {zuviel:?}",
                    "texts/{kuerzel}.toml does not match texts/{b}.toml: missing {fehlt:?}, too many {zuviel:?}"
                )));
            }
            _ => {}
        }
    }

    let mut env = Environment::new();
    env.set_loader(minijinja::path_loader(quelle.join("templates")));
    env.set_undefined_behavior(minijinja::UndefinedBehavior::Strict);
    env.set_trim_blocks(true);
    env.set_lstrip_blocks(true);
    // Markdown wird ohne automatisches Maskieren gerendert (Markdown maskiert selbst).
    let mut md_env = Environment::new();
    md_env.set_undefined_behavior(minijinja::UndefinedBehavior::Strict);
    md_env.set_auto_escape_callback(|_| minijinja::AutoEscape::None);

    let ablauf = heute + time::Duration::days(180);
    let ablauf_text = format!("{ablauf}T00:00:00Z");

    if ziel.exists() {
        fs::remove_dir_all(ziel).map_err(|e| fehler(format!("{}: {e}", ziel.display())))?;
    }
    let mut dateien = Vec::new();

    // CRA-Dokumente kopieren, Größe und SHA-256 für die Seite merken.
    let mut cra_liste = Vec::new();
    for c in &cra {
        let von = repo.join(&c.datei);
        let inhalt = fs::read(&von).map_err(|e| fehler(format!("{}: {e}", von.display())))?;
        let name = Path::new(&c.datei)
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| {
                let datei = &c.datei;
                fehler(tx!("{datei}: ungültiger Name", "{datei}: invalid name"))
            })?
            .to_owned();
        let nach = ziel.join("cra").join(&name);
        schreiben(&nach, &inhalt)?;
        dateien.push(nach);
        cra_liste.push(context! {
            schluessel => c.schluessel,
            name => name,
            url => format!("/cra/{name}"),
            sprache => c.sprache,
            sprachname => sprachen.get(&c.sprache).map_or(c.sprache.as_str(), |t| sprachname(&c.sprache, t)),
            groesse => inhalt.len(),
            sha256 => hex::encode(Sha256::digest(&inhalt)),
        });
    }

    // Liste der Sprachen für Umschalter und Sprachwahl.
    let sprachliste = umschalter(&sprachen, "");

    for (kuerzel, texte) in &sprachen {
        let u: BTreeMap<String, String> = seiten
            .iter()
            .map(|s| (s.id.clone(), url(kuerzel, &s.pfad)))
            .collect();
        let grund = context! {
            t => Value::from_serialize(texte),
            lang => kuerzel,
            sprachen => sprachliste.clone(),
            seiten => Value::from_serialize(&seiten),
            u => Value::from_serialize(&u),
            hersteller => Value::from_serialize(&hersteller),
            version => version,
            security_txt_ablauf => ablauf_text.clone(),
            cra => cra_liste.clone(),
        };
        for s in &seiten {
            // Fehlt der lange Text in dieser Sprache, springt Englisch ein (mit Hinweis).
            let mut inhalt_sprache = kuerzel.as_str();
            let inhalt = if s.inhalt {
                let pfad = |k: &str| quelle.join("content").join(k).join(format!("{}.md", s.id));
                if !pfad(kuerzel).is_file() {
                    inhalt_sprache = ERSATZSPRACHE;
                }
                let datei = pfad(inhalt_sprache);
                let roh = lesen(&datei)?;
                let text = md_env
                    .render_str(&roh, grund.clone())
                    .map_err(|e| fehler(format!("{}: {e:#}", datei.display())))?;
                Value::from_safe_string(markdown(&text))
            } else {
                Value::from(())
            };
            let andere = umschalter(&sprachen, &s.pfad);
            let ctx = context! { seite => Value::from_serialize(s), inhalt => inhalt, inhalt_sprache => inhalt_sprache, andere => andere, ..grund.clone() };
            let html = env
                .get_template(&s.vorlage)
                .and_then(|v| v.render(ctx))
                .map_err(|e| fehler(format!("{} ({kuerzel}): {e:#}", s.vorlage)))?;
            let datei = ziel.join(kuerzel).join(&s.pfad).join("index.html");
            schreiben(&datei, html.as_bytes())?;
            dateien.push(datei);
        }
        for code in &fehlerseiten {
            let andere = umschalter(&sprachen, "");
            let ctx = context! { code => code, andere => andere, seite => context!{ id => "fehler", pfad => "" }, ..grund.clone() };
            let html = env
                .get_template("fehler.html")
                .and_then(|v| v.render(ctx))
                .map_err(|e| fehler(format!("fehler.html ({kuerzel}, {code}): {e:#}")))?;
            let datei = ziel
                .join(kuerzel)
                .join("error")
                .join(format!("{code}.html"));
            schreiben(&datei, html.as_bytes())?;
            dateien.push(datei);
        }
    }

    // Sprachwahl unter / und security.txt (RFC 9116) in allen Sprachen gemeinsam.
    let alle_texte: BTreeMap<&String, Value> = sprachen
        .iter()
        .map(|(k, t)| (k, Value::from_serialize(t)))
        .collect();
    let gemeinsam = context! {
        sprachen => sprachliste,
        texte => Value::from_serialize(&alle_texte),
        hersteller => Value::from_serialize(&hersteller),
        version => version,
        security_txt_ablauf => ablauf_text,
    };
    for (vorlage, datei) in [
        ("sprachwahl.html", ziel.join("index.html")),
        (
            "security.txt",
            ziel.join(".well-known").join("security.txt"),
        ),
        ("robots.txt", ziel.join("robots.txt")),
    ] {
        let text = env
            .get_template(vorlage)
            .and_then(|v| v.render(gemeinsam.clone()))
            .map_err(|e| fehler(format!("{vorlage}: {e:#}")))?;
        schreiben(&datei, text.as_bytes())?;
        dateien.push(datei);
    }

    assets_kopieren(&quelle.join("assets"), &ziel.join("assets"), &mut dateien)?;
    Ok(dateien)
}
