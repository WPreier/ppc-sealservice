//! `portal-bau [QUELLE] [ZIEL]`: baut die statischen Seiten des Portals.
//!
//! Standard: `portal` nach `portal/dist`, aufgerufen im Wurzelverzeichnis des Repositorys
//! (`cargo run -p portal-bau`).

use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let erstes = args.next();
    if matches!(erstes.as_deref(), Some("-h" | "--help" | "hilfe")) {
        println!("portal-bau [QUELLE] [ZIEL]   (Standard: portal portal/dist)");
        return ExitCode::SUCCESS;
    }
    let quelle = PathBuf::from(erstes.unwrap_or_else(|| "portal".into()));
    let ziel = args
        .next()
        .map(PathBuf::from)
        .unwrap_or_else(|| quelle.join("dist"));
    let cargo_toml = quelle
        .parent()
        .map(|p| p.join("Cargo.toml"))
        .unwrap_or_else(|| PathBuf::from("Cargo.toml"));
    let heute = time::OffsetDateTime::now_utc().date();
    match portal_bau::bauen(
        &quelle,
        &ziel,
        &cargo_toml,
        env!("CARGO_PKG_VERSION"),
        heute,
    ) {
        Ok(dateien) => {
            println!(
                "{} Dateien nach {} geschrieben.",
                dateien.len(),
                ziel.display()
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("FEHLER: {e}");
            ExitCode::FAILURE
        }
    }
}
