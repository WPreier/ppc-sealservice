//! Kacheln nach C2SP tlog-tiles: Höhe 8, volle Breite 256.
//!
//! Eine Hash-Kachel der Ebene `L` mit Index `N` enthält die Knoten-Hashes der
//! Baumebene `8·L` an den Stellen `N·256` bis `N·256 + W − 1`, aneinandergehängt
//! (je 32 Bytes). Unvollständige Kacheln haben die Endung `.p/<W>`.

use crate::Hash;
use crate::merkle::knoten;

/// Breite einer vollen Kachel.
pub const BREITE: u64 = 256;
/// Höhe einer Kachel in Baumebenen.
pub const HOEHE: u32 = 8;

/// Index als Pfad: Gruppen zu drei Ziffern, alle außer der letzten mit `x` davor
/// (`1234067` → `x001/x234/067`).
pub fn index_pfad(n: u64) -> String {
    let mut teile = Vec::new();
    let mut r = n;
    loop {
        teile.push(r % 1000);
        r /= 1000;
        if r == 0 {
            break;
        }
    }
    teile.reverse();
    let letzte = teile.len() - 1;
    teile
        .iter()
        .enumerate()
        .map(|(i, t)| {
            if i < letzte {
                format!("x{t:03}")
            } else {
                format!("{t:03}")
            }
        })
        .collect::<Vec<_>>()
        .join("/")
}

fn endung(breite: u64) -> String {
    if breite == BREITE {
        String::new()
    } else {
        format!(".p/{breite}")
    }
}

/// Pfad einer Hash-Kachel, z. B. `tile/0/x001/234.p/17`.
pub fn hash_pfad(ebene: u32, index: u64, breite: u64) -> String {
    format!("tile/{ebene}/{}{}", index_pfad(index), endung(breite))
}

/// Pfad einer Eintragskachel, z. B. `tile/entries/000`.
pub fn eintrags_pfad(index: u64, breite: u64) -> String {
    format!("tile/entries/{}{}", index_pfad(index), endung(breite))
}

/// Alle Knoten einer Baumebene `h` (0 = Blätter) für einen Baum aus `blaetter`:
/// nur vollständige Teilbäume der Größe `2^h`.
pub fn ebene(blaetter: &[Hash], h: u32) -> Vec<Hash> {
    let mut stufe = blaetter.to_vec();
    for _ in 0..h {
        stufe = stufe
            .as_chunks::<2>()
            .0
            .iter()
            .map(|[l, r]| knoten(l, r))
            .collect();
    }
    stufe
}

/// Inhalt aller Hash-Kacheln einer Kachelebene für einen Baum der Größe `blaetter.len()`:
/// Liste aus (Pfad, Bytes).
pub fn kacheln(blaetter: &[Hash], kachelebene: u32) -> Vec<(String, Vec<u8>)> {
    let knoten = ebene(blaetter, kachelebene * HOEHE);
    knoten
        .chunks(BREITE as usize)
        .enumerate()
        .map(|(i, teil)| {
            let bytes: Vec<u8> = teil.iter().flat_map(|h| h.iter().copied()).collect();
            (hash_pfad(kachelebene, i as u64, teil.len() as u64), bytes)
        })
        .collect()
}
