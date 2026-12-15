„PIN ändern“ meldet ohne angelegten Notizordner jedes Mal eine nicht umgestellte Datei, die es nie gab
---
Gibt es den Notizordner noch nicht, nennt das Hinweisblatt nach jedem „PIN ändern“ dessen `secrets.txt` als nicht umgestellt, mit dem Grund „der Ordner oder das Laufwerk ist gerade nicht erreichbar“ und dem Zusatz, welche PIN man bei ihr eingeben soll. Die Datei hat nie bestanden.
---
**Filed by:** reviewer, Kai Stalmann <ks@qantr.com>

**Schwere:** mittel. Kein Datenverlust, kein Auslieferungshindernis.

**Folge der Ereignisse:** KRK läuft ohne `~/krkhome` (nie `f2` gedrückt, nie „Verbinden…“ benutzt). Der Nutzer öffnet `~/projekt/secrets.txt` mit `f4`, legt die PIN fest, sichert und wählt „PIN ändern“. Alles gelingt, und trotzdem geht das Blatt „Eine Geheimnisdatei liegt nicht unter der neuen PIN“ auf. Jede weitere Änderung wiederholt es, weil nichts auszutragen ist.

**Beleg am Code:**

- `crates/krk-ui/src/pinumstellung.rs:193-199`: `Pinumstellung::neu` nimmt `<Notizordner>/secrets.txt` immer als ersten Ort auf, auch wenn das Register sie nicht führt.
- `crates/krk-ui/src/tresorweg.rs:871-873`: `Umschluss::bauen` macht aus `Anwesenheit::NichtErreichbar` den Grund `OrdnerFehlt`.
- `crates/krk-ui/src/pinumstellung.rs:315`: `OrdnerFehlt` geht in das Blatt.
- `crates/krk-ui/src/tresorweg.rs:540-543`: `geheimnis_im_ordner` kennt denselben Fall („Der Notizordner selbst ist noch nicht angelegt, und der Ordner darueber steht“) und antwortet dort mit `Fehlt`. Die zwei Stellen geben für denselben Zustand verschiedene Antworten.

**Nachgestellt** am 261215 an einer Kopie des Stands `3983924e`, mit einem `Heimordner::am_ort` auf einen nicht angelegten Ordner und einer schon umgestellten Datei im Register: `Bericht::blatt` lieferte den Text oben samt dem Absatz „Darunter ist die Datei des Notizordners“. Die vorhandene Probe `ausgetragen_wird_allein_was_bei_stehendem_ordner_fehlt` fährt mit `heim` gleich `None` und sieht den Fall nicht.

**Abnahme:** eine Probe in `pinumstellung.rs` mit einem Notizordner, dessen Ordner darüber steht und der selbst fehlt, und ohne Registereintrag für ihn ergibt `blatt()` gleich `None`. Liegt der Notizordner auf einem nicht eingehängten Laufwerk, steht seine Datei weiter im Blatt.

Resolved: `crates/krk-ui/src/pinumstellung.rs`, `gruppe_fahren` mit `tresorweg::ist_nicht_angelegt`; Probe `ein_nie_angelegter_notizordner_ist_kein_rest`.
