//! `portal-build [QUELLE] [ZIEL]`: baut die statischen Seiten des Portals.
//!
//! Standard: `portal` nach `portal/dist`, aufgerufen im Wurzelverzeichnis des Repositorys
//! (`cargo run -p portal-build`).

use std::path::PathBuf;
use std::process::ExitCode;

use portal_build::tx;

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let erstes = args.next();
    if matches!(erstes.as_deref(), Some("-h" | "--help" | "hilfe" | "help")) {
        println!(
            "{}",
            tx!(
                "portal-build [QUELLE] [ZIEL]   (Standard: portal portal/dist)",
                "portal-build [SOURCE] [TARGET]   (default: portal portal/dist)"
            )
        );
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
    match portal_build::bauen(
        &quelle,
        &ziel,
        &cargo_toml,
        env!("CARGO_PKG_VERSION"),
        heute,
    ) {
        Ok(dateien) => {
            let (n, ziel) = (dateien.len(), ziel.display());
            println!(
                "{}",
                tx!(
                    "{n} Dateien nach {ziel} geschrieben.",
                    "{n} files written to {ziel}."
                )
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{}", tx!("FEHLER: {e}", "ERROR: {e}"));
            ExitCode::FAILURE
        }
    }
}
