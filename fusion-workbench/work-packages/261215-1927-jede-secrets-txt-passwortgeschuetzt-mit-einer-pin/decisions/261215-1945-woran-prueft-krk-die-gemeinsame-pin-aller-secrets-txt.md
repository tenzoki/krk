# Woran prüft KRK, dass eine Datei die gemeinsame PIN bekommt?

---
**Domain:** code
**Filed by:** implementation-planner, Kai Stalmann <ks@qantr.com>
**Cross-references:** 261215-1927-jede-secrets-txt-passwortgeschuetzt-mit-einer-pin.md, 261215-1927-wie-erreicht-eine-geaenderte-pin-die-uebrigen-secrets-txt.md, 261215-1945-plan-jede-secrets-txt-hinter-einer-gemeinsamen-pin.md

---

## Question

Für alle `secrets.txt` soll eine PIN gelten. KRK speichert die PIN nirgends, und jede Datei trägt ihr eigenes Salz. Ob eine eingegebene PIN die gemeinsame ist, lässt sich deshalb nur an etwas prüfen, das mit ihr verschlossen ist. Fehlt die Datei im Notizordner, ist sie leer oder liegt sie auf einem Laufwerk, das gerade nicht da ist, gibt es heute keinen solchen Gegenstand, und ein Tippfehler brächte eine zweite PIN in Umlauf.

## Options

1. **Ein Prüfstück in KRKs eigener Ablage.** KRK legt neben die Liste der Orte einen leeren Text, verschlossen mit dem gemeinsamen Schlüssel, im selben Format wie `secrets.txt`.
   - Pro: die Prüfung gelingt immer, auch ohne Notizordner; alle Dateien teilen sich einen Schlüssel, eine Eingabe öffnet sie zehn Minuten lang ohne weitere Wartezeit.
   - Contra: auf dem Mac liegt ein weiterer Gegenstand, an dem jemand alle zehntausend PINs durchprobieren kann, auch wenn jede `secrets.txt` auf einem Stick liegt. Er verrät dabei die PIN und keinen Eintrag. Der Aufwand ist derselbe wie an jeder `secrets.txt` selbst.
2. **Allein die Datei im Notizordner.**
   - Pro: kein neuer Gegenstand.
   - Contra: ohne diese Datei ist die Frage nicht entscheidbar. KRK müsste dann jede andere `secrets.txt` geschlossen lassen oder eine zweite PIN hinnehmen.
3. **Irgendeine erreichbare `secrets.txt` aus der Liste der Orte.**
   - Contra: zwei Dateien mit verschiedenen PINs geben zwei Antworten, und keine ist die richtige.

## Constraints

Die PIN und der Schlüssel stehen nie auf der Platte. Jede `secrets.txt` bleibt allein mit der PIN und der Beschreibung in `README.md` ohne KRK lesbar.

## Recommendation

Möglichkeit 1. Sie ist die einzige, unter der die Frage immer eine Antwort hat, und der Plan baut sie.

---
Answered: 261215-1945-plan-jede-secrets-txt-hinter-einer-gemeinsamen-pin.md `## Open Questions` — Möglichkeit 1, ein Prüfstück in KRKs eigener Ablage; ruled by user, Kai Stalmann <ks@qantr.com>, mit dem „ja“ zur Frage, ob der Plan so umgesetzt wird; die Möglichkeiten standen in derselben Frage, einzeln benannt hat er sie nicht

Implemented: `crates/krk-core/src/ablage/geschuetzt.rs` und `crates/krk-core/src/heimordner/gemeinsam.rs`, Commit `70460bbf`
