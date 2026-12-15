„PIN ändern“ erkennt eine Datei unter zwei Schreibweisen ihres Pfads nicht als dieselbe
---
Das Register, die Aufteilung auf Arbeitsfäden und die Sperre gegen ein gleichzeitiges `f4` vergleichen Pfadtexte. Dieselbe Datei unter `/Users/…` und `/System/Volumes/Data/Users/…`, oder über zwei Einhängepunkte derselben Freigabe, gilt als zwei.
---
**Filed by:** reviewer, Kai Stalmann <ks@qantr.com>

**Schwere:** niedrig. Kein Auslieferungshindernis.

**Beleg am Code:** `crates/krk-ui/src/pinumstellung.rs:193-199` (Aufteilung), `:272` (`in_arbeit`); `crates/krk-ui/src/leistenmodell.rs`, `plattengruppe`; `crates/krk-ui/src/appkit/anwendung.rs:12962-12964` (Sperre). `std::fs::canonicalize` gleicht die zwei Schreibweisen nicht an.

**Nachgestellt** am 261215 an einer Kopie des Stands `3983924e`: eine Datei, im Register unter beiden Schreibweisen. `canonicalize("/System/Volumes/Data/Users/…")` gab den Pfad unverändert zurück. Beide Orte lagen in einer Gruppe, die Datei stand danach richtig unter der neuen PIN, und der Satz meldete „2 Geheimnisdateien“. Die Zahl schließt die gehaltene Datei ein und ist deshalb in dieser Nachstellung richtig; gezeigt ist allein, dass die zwei Schreibweisen nacheinander und ohne Schaden laufen.

**Vermutet, nicht nachgestellt:** liegen die zwei Orte in zwei Gruppen (eine Freigabe, zweimal unter `/Volumes` eingehängt), schreiben zwei Fäden über dieselbe Nachbardatei `secrets.txt.neu` (`crates/krk-core/src/ablage/atomar.rs:285-287`: entfernen, neu anlegen). Der eine kann dann die halb geschriebene Datei des anderen an den Platz der `secrets.txt` umbenennen. Schreibt der andere zu Ende, ist sie wieder ganz; beschädigt bleibt sie allein bei einem Absturz oder vollem Datenträger in diesem Augenblick. Dieselbe Enge hat ein `f4` über die andere Schreibweise während einer Umstellung, weil `in_arbeit` sie nicht erkennt, und hatten zwei Schreiber an einer Datei schon vor diesem Paket.

**Abnahme:** die Umstellung erkennt dieselbe Datei an Gerät und Inode, erhoben auf dem Arbeitsfaden, oder die Nachbardatei trägt einen je Schreiber eigenen Namen. Eine Probe hält, dass zwei gleichzeitige Umstellungen derselben Datei über zwei Pfade nie eine unvollständige Datei am Ziel hinterlassen.

Resolved: `crates/krk-core/src/ablage/atomar.rs`, `schreiben_je_vorgang`: eine eigene Nachbardatei je Schreibvorgang. Die Einteilung vergleicht weiter Pfade, darauf ruht keine Sicherheit mehr. Proben `ein_zweiter_schreiber_bringt_nie_eine_halbe_datei_an_das_ziel`, `zwei_prozesse_hinterlassen_nie_eine_halbe_datei`, `zwei_faeden_an_derselben_datei_hinterlassen_nie_eine_halbe`.
