//! `seal-api`: Dienst für PPC-Seal (`seals.ppc.at`).
//!
//! Ohne Argumente läuft der Dienst (HTTP auf `SEAL_ADRESSE`, Standard `127.0.0.1:8092`).
//! Verwaltung: `seal-api hilfe`. Schnittstelle: docs/api.md.

mod anmeldung;
mod dienst;
mod konfig;
mod signatur;
mod speicher;

use std::process::ExitCode;

use konfig::Konfig;
use signatur::Signierer;
use speicher::Speicher;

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
  RUST_LOG        Standard info

Mandantenbefehle als Benutzer seal ausführen: sudo -u seal seal-api mandant liste
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let ergebnis = match args.as_slice() {
        [] => dienst_starten(),
        ["hilfe"] | ["--help"] | ["-h"] => {
            print!("{HILFE}");
            Ok(())
        }
        ["version"] | ["--version"] | ["-V"] => {
            println!("seal-api {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        ["schluessel", "erzeugen"] => Signierer::neue_datei().map(|t| print!("{t}")),
        ["schluessel", "zeigen"] => schluessel_zeigen(),
        ["mandant", rest @ ..] => mandant(rest),
        ["kopf", client, schluessel, methode, pfad, rest @ ..] if rest.len() <= 1 => {
            kopf(client, schluessel, methode, pfad, rest.first().copied())
        }
        _ => Err(format!("unbekannter Aufruf: {}\n\n{HILFE}", args.join(" "))),
    };
    match ergebnis {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("seal-api: {e}");
            ExitCode::FAILURE
        }
    }
}

fn signierer(k: &Konfig) -> Result<Signierer, String> {
    let text = std::fs::read_to_string(&k.schluessel).map_err(|e| {
        format!(
            "Schlüsseldatei {} nicht lesbar: {e} (anlegen siehe docs/installation.md, Abschnitt 10)",
            k.schluessel.display()
        )
    })?;
    Signierer::lesen(&text, &k.log_name)
        .map_err(|e| format!("Schlüsseldatei {}: {e}", k.schluessel.display()))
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
    let schluessel = hex::decode(schluessel).map_err(|_| "SCHLUESSEL: kein Hex".to_string())?;
    let rumpf = match datei {
        Some(d) => std::fs::read(d).map_err(|e| format!("{d}: {e}"))?,
        None => Vec::new(),
    };
    let zeit = time::OffsetDateTime::now_utc().unix_timestamp().to_string();
    let mut n = [0u8; 16];
    getrandom::fill(&mut n).map_err(|e| format!("Zufall: {e}"))?;
    let nonce = hex::encode(n);
    let methode = methode.to_ascii_uppercase();
    let text = anmeldung::signiertext(&methode, pfad, &zeit, &nonce, &rumpf);
    println!("PPC-Client: {client}");
    println!("PPC-Zeit: {zeit}");
    println!("PPC-Nonce: {nonce}");
    println!("PPC-Signatur: {}", anmeldung::signieren(&schluessel, &text));
    Ok(())
}

fn laufzeit() -> Result<tokio::runtime::Runtime, String> {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("Laufzeit: {e}"))
}

fn mandant(args: &[&str]) -> Result<(), String> {
    let k = Konfig::aus_umgebung()?;
    let s = Speicher::neu(&k.datenbank)?;
    laufzeit()?.block_on(async {
        s.einrichten().await?;
        match args {
            ["anlegen", name] => {
                let name = name.trim();
                if name.is_empty() || name.chars().count() > 100 {
                    return Err("NAME: 1 bis 100 Zeichen".into());
                }
                let mut schluessel = [0u8; 32];
                getrandom::fill(&mut schluessel).map_err(|e| format!("Zufall: {e}"))?;
                let id = s.mandant_anlegen(name, &schluessel).await?;
                println!("Mandant angelegt: {name}");
                println!("PPC-Client:  {id}");
                println!("Schlüssel:   {}", hex::encode(schluessel));
                println!(
                    "Den Schlüssel sicher an den Kunden geben; er wird nicht noch einmal angezeigt."
                );
                Ok(())
            }
            ["liste"] => {
                println!(
                    "{:<36}  {:<6}  {:<16}  {:>9}  NAME",
                    "PPC-CLIENT", "AKTIV", "ANGELEGT", "EINTRÄGE"
                );
                for (id, name, aktiv, angelegt, n) in s.mandanten().await? {
                    println!(
                        "{id}  {:<6}  {angelegt:<16}  {n:>9}  {name}",
                        if aktiv { "ja" } else { "nein" }
                    );
                }
                Ok(())
            }
            [was @ ("sperren" | "entsperren"), id] => {
                let id = uuid::Uuid::parse_str(id).map_err(|_| "ID ist keine UUID".to_string())?;
                if s.mandant_aktiv(id, *was == "entsperren").await? {
                    println!(
                        "Mandant {id}: {}",
                        if *was == "sperren" {
                            "gesperrt"
                        } else {
                            "zugelassen"
                        }
                    );
                    Ok(())
                } else {
                    Err(format!("Mandant {id} gibt es nicht"))
                }
            }
            _ => Err(format!(
                "unbekannter Aufruf: mandant {}\n\n{HILFE}",
                args.join(" ")
            )),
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
        let hoerer = tokio::net::TcpListener::bind(adresse)
            .await
            .map_err(|e| format!("Adresse {adresse} nicht verfügbar: {e}"))?;
        tracing::info!(
            "seal-api {} lauscht auf {adresse}",
            env!("CARGO_PKG_VERSION")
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
        tracing::info!("seal-api beendet");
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
