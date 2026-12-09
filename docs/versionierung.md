# Versionierung und Dokumentation

Gilt für ppc-sealservice wie für PPCShop und ShopPlan (Vorgabe Wolfgang Preier, 9.12.2026).

* **Semantische Versionen** `MAJOR.MINOR.PATCH` im Workspace (`Cargo.toml`, `workspace.package.version`). Vor 1.0.0: MINOR für neue Funktionen oder geänderte Schnittstellen, PATCH für Korrekturen und Doku.
* **Jede Änderung**, die in `main` kommt, bekommt eine neue Version und einen Eintrag im [CHANGELOG](../CHANGELOG.md) mit Wer, Was, Wann (und dem Auftrag, aus dem sie kommt).
* **Schnittstellen** tragen eine eigene Version im Pfad (`/v1/…`) und im Format (`ppc-siegel/1`, `ppc-nachweis/1`). Eine inkompatible Änderung braucht `/v2/`; `/v1/` bleibt mindestens 24 Monate.
* **Formate auf Dauer:** Log, Kacheln, Checkpoints, Siegel und Nachweise müssen 10 Jahre prüfbar bleiben. Alte Formate werden nie entfernt, nur ergänzt.
* **Dokumentation** liegt im Repository (`docs/`), wird mit derselben Änderung angepasst und steht unter CC0.
* **Release:** Tag `vX.Y.Z` (legt Wolfgang an), Sicherheitsbericht GRÜN am Release-Commit, SBOM und Prüfsummen, Eintrag in der Update-Aufzeichnung (CRA).
* **Sicherung:** nach jedem Merge Git-Bundle im Drive-Ordner und in den Projektdateien (wie PPCShop).
