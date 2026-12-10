"""Trägt den Hersteller aus Cargo.toml ([workspace.metadata.hersteller]) in die
SBOM-Dateien ein (CycloneDX 1.5: metadata.manufacture, metadata.supplier,
metadata.component.supplier). Aufruf: python3 -I ci/sbom_hersteller.py <Cargo.toml> <sbom.json>…"""
import json
import sys
import tomllib

with open(sys.argv[1], "rb") as f:
    h = tomllib.load(f)["workspace"]["metadata"]["hersteller"]

firma = {
    "name": f"{h['name']}, {h['firma']}",
    "url": [h["web"]],
    "address": {
        "country": h["land"],
        "locality": h["ort"],
        "postalCode": h["plz"],
        "streetAddress": h["strasse"],
    },
    "contact": [{"name": h["name"], "email": h["email"], "phone": h["telefon"]}],
}

for pfad in sys.argv[2:]:
    with open(pfad, encoding="utf-8") as f:
        bom = json.load(f)
    meta = bom.setdefault("metadata", {})
    meta["manufacture"] = firma
    meta["supplier"] = firma
    if "component" in meta:
        meta["component"]["supplier"] = firma
        meta["component"]["publisher"] = firma["name"]
    with open(pfad, "w", encoding="utf-8") as f:
        json.dump(bom, f, ensure_ascii=False, indent=2)
        f.write("\n")
    print(f"Hersteller eingetragen: {pfad}")
