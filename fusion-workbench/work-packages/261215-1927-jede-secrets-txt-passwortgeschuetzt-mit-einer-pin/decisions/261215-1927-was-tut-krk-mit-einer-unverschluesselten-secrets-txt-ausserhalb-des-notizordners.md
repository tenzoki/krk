# Was tut KRK mit einer unverschlüsselten secrets.txt außerhalb des Notizordners?

---
**Domain:** code
**Filed by:** orchestrator, Kai Stalmann <ks@qantr.com>
**Cross-references:** 261215-1927-jede-secrets-txt-passwortgeschuetzt-mit-einer-pin.md

---

## Question

Ab diesem Paket ist jede `secrets.txt` geschützt. Wer schon eine im Klartext liegen hat, etwa in einem Projekt, dessen Programme sie lesen, verliert nach dem Verschlüsseln den Zugriff mit jedem anderen Programm.

## Options

1. **Rückfrage vor dem Verschlüsseln; bei Nein bleibt die Datei zu.**
2. **Verschlüsseln ohne Rückfrage.**

---
Answered: 261215-1927-jede-secrets-txt-passwortgeschuetzt-mit-einer-pin.md `## Antworten des Nutzers vor der Planung` — Möglichkeit 1, Rückfrage vor dem Verschlüsseln; ruled by user, Kai Stalmann <ks@qantr.com>

Implemented: `crates/krk-ui/src/geheimnisgang.rs`, `Schritt::Zustimmung`, Commit `5b07a28a`
