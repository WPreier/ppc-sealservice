# Versionierung und Dokumentation

*English: [versionierung.md](en/versionierung.md)*

Gilt für ppc-sealservice wie für PPCShop und ShopPlan (Vorgabe Wolfgang Preier, 9.12.2026; Arbeitsweise direkt in `main` und Sicherung ergänzt am 10.12.2026).

## Regeln

* **Semantische Versionen** `MAJOR.MINOR.PATCH` im Workspace (`Cargo.toml`, `workspace.package.version`; alle Crates erben sie). Vor 1.0.0: MINOR für neue Funktionen oder geänderte Schnittstellen, PATCH für Korrekturen, Doku und CI.
* **Jede Änderung**, die in `main` kommt, bekommt eine neue Version und einen Eintrag im [CHANGELOG](../CHANGELOG.md) mit Wer, Was, Wann (und dem Auftrag, aus dem sie kommt).
* **Einheitlich:** Dieselbe Nummer steht in `Cargo.toml`, `Cargo.lock`, im obersten CHANGELOG-Eintrag (mit Datum) und in der Kopfzeile des README, jeweils auch in der englischen Fassung (`CHANGELOG.en.md`, `README.en.md`). `ci/version.sh` prüft das in der CI bei jedem Push.
* **Schnittstellen** tragen eine eigene Version im Pfad (`/v1/…`) und im Format (`ppc-seal/1`, `ppc-proof/1`). Eine inkompatible Änderung braucht `/v2/`; `/v1/` bleibt mindestens 24 Monate. Einmalige Ausnahme: Mit 0.4.0 wurden die Namen in `/v1/` vor dem öffentlichen Start auf Englisch umgestellt (Auftrag Wolfgang Preier, 23.12.2026; Zuordnung alt/neu in [api.md](api.md)).
* **Namen:** Pfade, Köpfe, Felder und Fehlercodes der API sowie alle Ordner heißen englisch (ab 0.4.0).
* **Formate auf Dauer:** Log, Kacheln, Checkpoints, Siegel und Nachweise müssen 10 Jahre prüfbar bleiben. Alte Formate werden nie entfernt, nur ergänzt.
* **Zwei Sprachen:** Jedes Dokument gibt es auf Deutsch und Englisch (`docs/x.md` und `docs/en/x.md`, sonst `X.md` und `X.en.md`); Deutsch gilt. Ein Test verlangt beide Fassungen und prüft alle Links (siehe [sprachen.md](sprachen.md)).
* **Dokumentation** liegt im Repository (`docs/`), wird mit derselben Änderung angepasst und steht wie der Code unter Apache-2.0 (bis 0.1.4: CC0).

## Ablauf einer Änderung

1. Änderung machen, Doku im selben Commit anpassen.
2. Version erhöhen: `Cargo.toml` (`workspace.package.version`), dann `cargo update -w` (zieht `Cargo.lock` nach), Kopfzeile im `README.md` und `README.en.md`, neuer Eintrag oben im `CHANGELOG.md` und `CHANGELOG.en.md` (`## [X.Y.Z] (TT.MM.JJJJ)`, unten den Vergleichslink `[X.Y.Z]: …/compare/vA.B.C...vX.Y.Z`, darunter Wer, Was).
3. Prüfen: `bash ci/version.sh`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
4. **Direkt in `main` committen und pushen** (Vorgabe Wolfgang Preier, 10.12.2026; keine Zweige für Pull Requests). Die CI und der Sicherheitsbericht laufen bei jedem Push auf `main`.
5. **Tag** `vX.Y.Z` als annotierter Tag auf den Commit der Version setzen und pushen (PowerShell, siehe unten).
6. **Sicherung** (siehe unten).

## Befehle unter Windows (PowerShell)

Wolfgang arbeitet unter Windows; alle Befehle hier sind für PowerShell geschrieben, je Befehl eine Zeile. Die Skripte unter `ci/` sind Bash-Skripte und laufen mit dem `bash` aus Git für Windows (oder in der CI).

Tag setzen und pushen:

```powershell
git fetch origin
git tag -a vX.Y.Z <commit> -m "ppc-sealservice X.Y.Z"
git push origin vX.Y.Z
```

Prüfen vor dem Commit:

```powershell
bash ci/version.sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Release

Ein gepushter Tag `vX.Y.Z` startet `.github/workflows/release.yml`:

* `ci/version.sh --tag`: Tag passt zur Version und liegt auf `main`.
* Format, Clippy, Tests.
* Sicherheitsbericht mit Ampel **GRÜN** am Release-Commit (sonst bricht das Release ab; CRA Anhang I Teil I 2 a).
* SBOM als CycloneDX je Crate (`ci/lieferkette.sh`), Quellarchiv, Sicherheitsbericht und `SHA256SUMS` über alles.
* GitHub-Release mit dem CHANGELOG-Eintrag der Version als Text.

Noch offen: signiertes Release-Manifest (Prüfliste B-07) und Eintrag in der Update-Aufzeichnung (CRA), sobald der Dienst ausgeliefert wird.

## Sicherung

Nach jeder Änderung in `main` ein Git-Bundle mit allen Zweigen und Tags:

```powershell
git bundle create ppc-sealservice-X.Y.Z.bundle --all
git bundle verify ppc-sealservice-X.Y.Z.bundle
```

Ablage im Google-Drive-Ordner **ppc-sealservice** (Datei `ppc-sealservice-X.Y.Z.bundle`, ältere bleiben liegen) und in den Projektdateien (`backup/`). Wiederherstellen: `git clone .\ppc-sealservice-X.Y.Z.bundle ppc-sealservice`.
