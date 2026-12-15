# Wie kommt der Nutzer nach einer vergessenen PIN zu einer neuen?

---
**Domain:** code
**Filed by:** implementation-planner, Kai Stalmann <ks@qantr.com>
**Cross-references:** 261215-1927-jede-secrets-txt-passwortgeschuetzt-mit-einer-pin.md, 261215-1945-woran-prueft-krk-die-gemeinsame-pin-aller-secrets-txt.md, 261215-1945-plan-jede-secrets-txt-hinter-einer-gemeinsamen-pin.md

---

## Question

Heute legt, wer die PIN vergessen hat, eine leere `secrets.txt` an und legt beim Öffnen eine neue PIN fest; der alte Inhalt ist verloren. Mit einer gemeinsamen PIN verlangt KRK auch für eine leere Datei die gemeinsame, sonst gäbe es zwei. Wer sie vergessen hat, braucht einen Ausweg.

## Options

1. **Von Hand.** Der Nutzer beendet KRK, legt `protected.toml` aus KRKs Ablageordner und jede mit der vergessenen PIN verschlossene `secrets.txt` im Notizordner beiseite. Das nächste Öffnen legt eine neue PIN fest. `HowTo.md` beschreibt es.
   - Pro: kein Weg in der Oberfläche, über den eine zweite PIN versehentlich entsteht.
   - Contra: der Weg führt in den Finder.
2. **Eine Schaltfläche „Neue PIN festlegen…“ im PIN-Blatt einer leeren Datei**, mit einer Rückfrage, dass alle anderen `secrets.txt` auf der alten PIN bleiben.
   - Pro: ohne Finder erreichbar.
   - Contra: eine Schaltfläche neben jeder gewöhnlichen Eingabe für einen seltenen Fall, der alle übrigen Dateien abhängt.

## Constraints

Keiner der Wege macht den Inhalt einer mit der vergessenen PIN verschlossenen Datei wieder lesbar.

## Recommendation

Möglichkeit 1. Möglichkeit 2 lässt sich später ergänzen, ohne dass sich an Dateien oder Ablage etwas ändert. Der Plan baut Möglichkeit 1.

---
Answered: 261215-1945-plan-jede-secrets-txt-hinter-einer-gemeinsamen-pin.md `## Open Questions` — Möglichkeit 1, von Hand, beschrieben in HowTo.md; ruled by user, Kai Stalmann <ks@qantr.com>, mit dem „ja“ zur Frage, ob der Plan so umgesetzt wird; die Möglichkeiten standen in derselben Frage, einzeln benannt hat er sie nicht

Implemented: `HowTo.md`, Abschnitt zur vergessenen PIN, Commit `91d2fe02`
