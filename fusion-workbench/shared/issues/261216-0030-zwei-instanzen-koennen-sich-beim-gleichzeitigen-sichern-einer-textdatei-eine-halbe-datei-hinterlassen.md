Zwei Instanzen können sich beim gleichzeitigen Sichern einer Textdatei eine halbe Datei hinterlassen
---
Jede Datei, die der Editor sichert, außer `secrets.txt`, geht über die Nachbardatei mit dem festen Namen `<ziel>.neu`. Sichern zwei KRK-Instanzen dieselbe Datei im selben Augenblick, entfernt die zweite die Nachbardatei der ersten, und die erste benennt die halb geschriebene der zweiten an das Ziel um.
---
**Filed by:** orchestrator, Kai Stalmann <ks@qantr.com>

**Beleg:** `crates/krk-core/src/ablage/atomar.rs`, `vorbereiten` (entfernen, dann neu anlegen unter `nachbarpfad`), und der Modulkopf unter „Zwei Namen für die Nachbardatei“. An `secrets.txt` ist der Schaden am alten Stand nachgestellt worden (`ein_zweiter_schreiber_bringt_nie_eine_halbe_datei_an_das_ziel` in `crates/krk-core/tests/ablage.rs`); für `tasks.txt`, `quicknote.txt` und jede andere Textdatei gilt derselbe Weg, nachgestellt ist er dort nicht. Unvollständig bleibt die Datei allein, wenn die zweite Instanz in diesem Augenblick abstürzt oder der Datenträger voll ist; sonst schreibt sie zu Ende.

**Bestand:** Der Mangel besteht schon in 5.2.1 und kommt nicht aus der Arbeit an `secrets.txt`.

**Abnahme:** Der Schreibweg des Editors benutzt für jede Datei `atomar::schreiben_je_vorgang` oder eine gleichwertige Trennung der Schreiber, und eine Probe mit zwei Schreibern an einer gewöhnlichen Textdatei ist am alten Stand rot und danach grün. Die Dateien des Ablageordners stehen unter der Schreibsperre und brauchen es nicht.
