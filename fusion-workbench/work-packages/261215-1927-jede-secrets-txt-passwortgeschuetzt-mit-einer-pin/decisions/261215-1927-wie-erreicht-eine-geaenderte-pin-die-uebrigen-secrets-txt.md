# Wie erreicht eine geänderte PIN die übrigen secrets.txt?

---
**Domain:** code
**Filed by:** orchestrator, Kai Stalmann <ks@qantr.com>
**Cross-references:** 261215-1927-jede-secrets-txt-passwortgeschuetzt-mit-einer-pin.md

---

## Question

Alle `secrets.txt` tragen dieselbe PIN, aber jede Datei ist für sich verschlüsselt. Ein Ändern der PIN an einer Datei lässt die anderen auf der alten stehen.

## Options

1. **Jede Datei zieht beim nächsten Öffnen nach**, mit einer Frage nach der alten PIN.
2. **KRK merkt sich die Orte und verschlüsselt alle sofort neu.** Die Pfade stehen im Klartext in KRKs Daten; nicht erreichbare Dateien ziehen nach wie bei 1.

---
Answered: 261215-1927-jede-secrets-txt-passwortgeschuetzt-mit-einer-pin.md `## Antworten des Nutzers vor der Planung` — Möglichkeit 2, Orte merken und sofort neu verschlüsseln; ruled by user, Kai Stalmann <ks@qantr.com>

Implemented: `crates/krk-ui/src/pinumstellung.rs` und `crates/krk-core/src/ablage/geschuetzt.rs`, Commit `2c977e12`
