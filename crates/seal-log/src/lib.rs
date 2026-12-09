//! Transparenz-Log für den Dienst PPC-Siegel (`seals.ppc.at`).
//!
//! * [`merkle`]: Merkle-Baum nach RFC 9162 (Blatt `0x00`, Knoten `0x01`, SHA-256),
//!   Einschluss- und Konsistenzbeweise mit Prüfung.
//! * [`kacheln`]: Pfade und Inhalte der Kacheln nach C2SP tlog-tiles
//!   (Höhe 8, Breite 256), damit fremde Werkzeuge und Zeugen das Log lesen können.
//! * [`checkpoint`]: Text des Checkpoints nach C2SP tlog-checkpoint.
//!
//! Das Crate rechnet nur; Speicher, Signatur und Netz liegen in anderen Crates.

pub mod checkpoint;
pub mod kacheln;
pub mod merkle;

/// Ein SHA-256-Hash.
pub type Hash = [u8; 32];
