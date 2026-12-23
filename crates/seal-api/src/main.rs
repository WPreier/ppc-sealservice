//! `seal-api`: Dienst für PPC-Seal (`seals.ppc.at`).
//!
//! Ohne Argumente läuft der Dienst (HTTP auf `SEAL_ADRESSE`, Standard `127.0.0.1:8092`).
//! Verwaltung: `seal-api hilfe`. Schnittstelle: docs/api.md.

mod anmeldung;
mod dienst;
mod konfig;
mod signatur;
mod speicher;
mod texte;

use std::process::ExitCode;

use konfig::Konfig;
use signatur::Signierer;
use speicher::Speicher;
use texte::tx;

const HILFE: &str = "\
seal-api – Dienst für PPC-Seal (seals.ppc.at)

Aufruf:
  seal-api                          Dienst starten (wie systemd: seal-api.service)
  seal-api schluessel erzeugen      neue Schlüsseldatei auf die Standardausgabe schreiben
  seal-api schluessel zeigen        öffentliche Schlüssel aus der Schlüsseldatei zeigen
  seal-api mandant anlegen NAME     Mandanten anlegen; zeigt Kennung und HMAC-Schlüssel (nur einmal!)
  seal-api mandant liste            alle Mandanten
  seal-api mandant sperren ID       Mandanten sperren
  seal-api mandant entsperren ID    Mandanten wieder zulassen
  seal-api kopf CLIENT SCHLUESSEL METHODE PFAD [DATEI]
                                    Anmeldeköpfe für eine Testanfrage (z. B. mit curl -H @datei)
  seal-api version                  Version zeigen
  seal-api hilfe                    diese Hilfe

Einstellungen (Umgebung, siehe /etc/seal/seal.env):
  SEAL_ADRESSE    Standard 127.0.0.1:8092
  SEAL_DATENBANK  Standard postgresql://seal@/seal?host=/run/postgresql
  SEAL_LOG_NAME   Standard seals.ppc.at/log
  SEAL_TAKT       Sekunden zwischen Checkpoints, Standard 60
  SEAL_SCHLUESSEL Schlüsseldatei; sonst systemd-Credential \"signatur\", sonst /etc/seal/signatur.key
  SEAL_SPRACHE    de oder en für Befehle und Journal; sonst nach LANG, Standard de
  RUST_LOG        Standard info

Mandantenbefehle als Benutzer seal ausführen: sudo -u seal seal-api mandant liste
English: SEAL_SPRACHE=en seal-api help
";

const HILFE_EN: &str = "\
seal-api – service for PPC-Seal (seals.ppc.at)

Usage (German command words work as well: see SEAL_SPRACHE=de seal-api hilfe):
  seal-api                          start the service (as systemd does: seal-api.service)
  seal-api key generate             write a new key file to standard output
  seal-api key show                 show the public keys from the key file
  seal-api tenant add NAME          add a tenant; shows its ID and HMAC key (only once!)
  seal-api tenant list              all tenants
  seal-api tenant block ID          block a tenant
  seal-api tenant unblock ID        allow a tenant again
  seal-api headers CLIENT KEY METHOD PATH [FILE]
                                    authentication headers for a test request (e.g. with curl -H @file)
  seal-api version                  show the version
  seal-api help                     this help

Settings (environment, see /etc/seal/seal.env):
  SEAL_ADRESSE    address and port, default 127.0.0.1:8092
  SEAL_DATENBANK  database, default postgresql://seal@/seal?host=/run/postgresql
  SEAL_LOG_NAME   name of the log, default seals.ppc.at/log
  SEAL_TAKT       seconds between checkpoints, default 60
  SEAL_SCHLUESSEL key file; otherwise systemd credential \"signatur\", otherwise /etc/seal/signatur.key
  SEAL_SPRACHE    de or en for commands and journal; otherwise from LANG, default de
  RUST_LOG        default info

Run tenant commands as user seal: sudo -u seal seal-api tenant list
";

fn hilfe() -> &'static str {
    if texte::englisch() { HILFE_EN } else { HILFE }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let ergebnis = match args.as_slice() {
        [] => dienst_starten(),
        ["hilfe"] | ["help"] | ["--help"] | ["-h"] => {
            print!("{}", hilfe());
            Ok(())
        }
        ["version"] | ["--version"] | ["-V"] => {
            println!("seal-api {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        ["schluessel", "erzeugen"] | ["key", "generate"] => {
            Signierer::neue_datei().map(|t| print!("{t}"))
        }
        ["schluessel", "zeigen"] | ["key", "show"] => schluessel_zeigen(),
        ["mandant" | "tenant", rest @ ..] => mandant(rest),
        [
            "kopf" | "headers",
            client,
            schluessel,
            methode,
            pfad,
            rest @ ..,
        ] if rest.len() <= 1 => kopf(client, schluessel, methode, pfad, rest.first().copied()),
        _ => Err(unbekannter_aufruf(&args.join(" "))),
    };
    match ergebnis {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("seal-api: {e}");
            ExitCode::FAILURE
        }
    }
}

fn unbekannter_aufruf(aufruf: &str) -> String {
    let hilfe = hilfe();
    tx!(
        "unbekannter Aufruf: {aufruf}\n\n{hilfe}",
        "unknown command: {aufruf}\n\n{hilfe}"
    )
}

fn signierer(k: &Konfig) -> Result<Signierer, String> {
    let text = std::fs::read_to_string(&k.schluessel).map_err(|e| {
        let datei = k.schluessel.display();
        tx!(
            "Schlüsseldatei {datei} nicht lesbar: {e} (anlegen siehe docs/installation.md, Abschnitt 10)",
            "key file {datei} not readable: {e} (to create it see docs/en/installation.md, section 10)"
        )
    })?;
    Signierer::lesen(&text, &k.log_name).map_err(|e| {
        let datei = k.schluessel.display();
        tx!("Schlüsseldatei {datei}: {e}", "key file {datei}: {e}")
    })
}

fn schluessel_zeigen() -> Result<(), String> {
    let k = Konfig::aus_umgebung()?;
    for s in signierer(&k)?.oeffentlich() {
        println!("{} ({}): {}", s.name, s.verfahren, s.vkey);
    }
    Ok(())
}

/// Anmeldeköpfe für eine Testanfrage (docs/api.md, „Anmeldung“).
fn kopf(
    client: &str,
    schluessel: &str,
    methode: &str,
    pfad: &str,
    datei: Option<&str>,
) -> Result<(), String> {
    let schluessel =
        hex::decode(schluessel).map_err(|_| tx!("SCHLUESSEL: kein Hex", "KEY: not hex"))?;
    let rumpf = match datei {
        Some(d) => std::fs::read(d).map_err(|e| format!("{d}: {e}"))?,
        None => Vec::new(),
    };
    let zeit = time::OffsetDateTime::now_utc().unix_timestamp().to_string();
    let mut n = [0u8; 16];
    getrandom::fill(&mut n).map_err(|e| tx!("Zufall: {e}", "random numbers: {e}"))?;
    let nonce = hex::encode(n);
    let methode = methode.to_ascii_uppercase();
    let text = anmeldung::signiertext(&methode, pfad, &zeit, &nonce, &rumpf);
    println!("PPC-Client: {client}");
    println!("PPC-Time: {zeit}");
    println!("PPC-Nonce: {nonce}");
    println!(
        "PPC-Signature: {}",
        anmeldung::signieren(&schluessel, &text)
    );
    Ok(())
}

fn laufzeit() -> Result<tokio::runtime::Runtime, String> {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|e| tx!("Laufzeit: {e}", "runtime: {e}"))
}

fn mandant(args: &[&str]) -> Result<(), String> {
    let k = Konfig::aus_umgebung()?;
    let s = Speicher::neu(&k.datenbank)?;
    laufzeit()?.block_on(async {
        s.einrichten().await?;
        match args {
            ["anlegen" | "add", name] => {
                let name = name.trim();
                if name.is_empty() || name.chars().count() > 100 {
                    return Err(tx!("NAME: 1 bis 100 Zeichen", "NAME: 1 to 100 characters"));
                }
                let mut schluessel = [0u8; 32];
                getrandom::fill(&mut schluessel).map_err(|e| tx!("Zufall: {e}", "random numbers: {e}"))?;
                let id = s.mandant_anlegen(name, &schluessel).await?;
                let schluessel = hex::encode(schluessel);
                println!(
                    "{}",
                    tx!(
                        "Mandant angelegt: {name}\nPPC-Client:  {id}\nSchlüssel:   {schluessel}\nDen Schlüssel sicher an den Kunden geben; er wird nicht noch einmal angezeigt.",
                        "Tenant added: {name}\nPPC-Client:  {id}\nKey:         {schluessel}\nPass the key to the customer securely; it will not be shown again."
                    )
                );
                Ok(())
            }
            ["liste" | "list"] => {
                println!(
                    "{:<36}  {:<6}  {:<16}  {:>9}  NAME",
                    "PPC-CLIENT",
                    tx!("AKTIV", "ACTIVE"),
                    tx!("ANGELEGT", "CREATED"),
                    tx!("EINTRÄGE", "ENTRIES")
                );
                for (id, name, aktiv, angelegt, n) in s.mandanten().await? {
                    println!(
                        "{id}  {:<6}  {angelegt:<16}  {n:>9}  {name}",
                        if aktiv { tx!("ja", "yes") } else { tx!("nein", "no") }
                    );
                }
                Ok(())
            }
            [was @ ("sperren" | "entsperren" | "block" | "unblock"), id] => {
                let sperren = matches!(*was, "sperren" | "block");
                let id = uuid::Uuid::parse_str(id).map_err(|_| tx!("ID ist keine UUID", "ID is not a UUID"))?;
                if s.mandant_aktiv(id, !sperren).await? {
                    let stand = if sperren {
                        tx!("gesperrt", "blocked")
                    } else {
                        tx!("zugelassen", "allowed")
                    };
                    println!("{}", tx!("Mandant {id}: {stand}", "Tenant {id}: {stand}"));
                    Ok(())
                } else {
                    Err(tx!("Mandant {id} gibt es nicht", "tenant {id} does not exist"))
                }
            }
            _ => Err(unbekannter_aufruf(&format!("mandant {}", args.join(" ")))),
        }
    })
}

fn dienst_starten() -> Result<(), String> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .with_ansi(false)
        .without_time() // Zeit setzt journald
        .init();
    let k = Konfig::aus_umgebung()?;
    let signierer = signierer(&k)?;
    let s = Speicher::neu(&k.datenbank)?;
    laufzeit()?.block_on(async move {
        s.einrichten().await?;
        let adresse = k.adresse;
        let takt = k.takt;
        let z = dienst::Zustand::laden(k, s, signierer).await?;
        let hoerer = tokio::net::TcpListener::bind(adresse).await.map_err(|e| {
            tx!(
                "Adresse {adresse} nicht verfügbar: {e}",
                "address {adresse} not available: {e}"
            )
        })?;
        let version = env!("CARGO_PKG_VERSION");
        tracing::info!(
            "{}",
            tx!(
                "seal-api {version} lauscht auf {adresse}",
                "seal-api {version} listening on {adresse}"
            )
        );

        let zt = z.clone();
        tokio::spawn(async move {
            let mut uhr = tokio::time::interval(takt);
            loop {
                uhr.tick().await;
                if let Err(e) = zt.takt().await {
                    tracing::error!("Checkpoint: {e}");
                }
            }
        });

        axum::serve(hoerer, dienst::router(z))
            .with_graceful_shutdown(ende())
            .await
            .map_err(|e| format!("HTTP: {e}"))?;
        tracing::info!("{}", tx!("seal-api beendet", "seal-api stopped"));
        Ok(())
    })
}

async fn ende() {
    let term = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut s) => {
                s.recv().await;
            }
            Err(_) => std::future::pending::<()>().await,
        }
    };
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {},
        _ = term => {},
    }
}
