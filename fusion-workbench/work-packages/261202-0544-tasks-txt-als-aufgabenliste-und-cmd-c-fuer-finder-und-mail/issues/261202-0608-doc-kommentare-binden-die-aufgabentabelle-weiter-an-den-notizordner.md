Doc-Kommentare binden die Aufgabentabelle weiter an den Notizordner
---
Seit `d51ce5d7` ist jede `tasks.txt` an jedem Ort eine Aufgabenliste (`krk_core::heimordner::eintragsdatei`), aber Modulköpfe und Doc-Kommentare in `krk-ui` und `krk-core` sagen weiter, die Tabelle, die Kästchen oder die Eintragsbefehle gälten allein für `tasks.txt` im erkannten `~/krkhome/`. Wer den Code an diesen Stellen liest, bekommt die alte Regel.
---
**Filed by:** reviewer, Kai Stalmann <ks@qantr.com>
**Cross-references:** 261202-0549-plan-tasks-txt-ueberall-cmd-c-fuer-finder-und-mail-und-release.md

Severity: Low (Dokumentationsdrift, kein Laufzeitfehler).

Stellen, erhoben am Stand `720a1f7c` mit `grep -rnE 'tasks\.txt.{0,60}(Notizordner|krkhome|Heimordner)|(im Notizordner|des Notizordners|im erkannten).{0,40}tasks\.txt|Eintragsdatei des Notizordners' crates/krk-ui/src crates/krk-core/src --include='*.rs'`:

- `crates/krk-ui/src/markdown.rs:265` (Modulkopf): „[`Lesart::Eintragsdatei`] gilt allein `tasks.txt` im erkannten `~/krkhome/`“, inzwischen falsch.
- `crates/krk-ui/src/appkit/editor.rs:94` (Modulkopf): „`tasks.txt` im erkannten `~/krkhome/` zeigt die Formatansicht als Tabelle“.
- `crates/krk-ui/src/appkit/editor.rs:3317`: Heimordner ordnet „`tasks.txt` und `secrets.txt` im erkannten `~/krkhome/`“ als `Dateityp::Eintraege` ein.
- `crates/krk-ui/src/appkit/editor.rs:4414`: `haelt_eintragsdatei`, „Eintragsdatei des Notizordners“. Das Feld `Lage::eintragsdatei`, dessen Wert es liefert, ist im selben Commit nachgezogen (`kommandos/zulaessigkeit.rs:252`), diese Methode nicht.
- `crates/krk-ui/src/appkit/mod.rs:75` (Modulkopf): die Tabelle von „`tasks.txt` im erkannten `~/krkhome/`“.
- `crates/krk-ui/src/editormodell.rs:368`: „`tasks.txt` und `secrets.txt` im erkannten Heimordner sind ein eigener Wert“.
- `crates/krk-ui/src/editormodell.rs:451` und `:1254`: „Eintragsdatei des Notizordners“.
- `crates/krk-ui/src/kommandos/zulaessigkeit.rs:334` und `:337`: `Editorform::Text` und `Editorform::Aufgaben` nennen „`tasks.txt` … im erkannten Heimordner“.
- `crates/krk-ui/src/hervorhebung.rs:507`: „`tasks.txt` aus `~/krkhome/` ist Markdown“.
- `crates/krk-core/src/tasten/belegung.rs:391`: `Wirkungsbereich::Eintragsdatei`, „Eintragsdatei des Notizordners“.

Daneben, nicht Gegenstand dieses Datensatzes: `CLAUDE.md` nennt `Eintragsdatei` ebenso „Eintragsdatei des Notizordners“; der Plan überlässt das dem nächsten Kuratorlauf.

Acceptance: Jede der genannten Stellen sagt, dass die Aufgabenregel an jedem Ort am Namen `tasks.txt` hängt und allein `secrets.txt` (Schutz, PIN) am Notizordner; derselbe `grep` trifft danach keine Zeile mehr, die `tasks.txt` allein dem Notizordner zuschreibt. `make check` grün (der Dokumentationslauf liest die geänderten Intra-Doc-Verweise).

---
Resolved: Die genannten Stellen sagen jetzt, dass die Aufgabenregel an jedem Ort am Namen `tasks.txt` haengt und allein `secrets.txt` (Schutz, PIN) am Notizordner: `markdown.rs` (Modulkopf und `Lesart::Eintragsdatei`), `appkit/editor.rs` (Modulkopf, `Editorbereich::bauen`, `haelt_eintragsdatei`), `appkit/mod.rs`, `appkit/eintragsansicht.rs` (Modulkopf), `editormodell.rs` (Abschnitt „Die Eintragsdateien“, `trenntextart`, Feld `trenntext`), `kommandos/zulaessigkeit.rs` (`Editorform::Text`, `Editorform::Aufgaben`), `hervorhebung.rs` (beide Stellen), `krk-core/src/tasten/belegung.rs` (`Wirkungsbereich::Eintragsdatei`). Der grep des Datensatzes trifft danach nur noch Zeilen, die „an jedem Ort“ sagen oder von `secrets.txt` handeln (`fenstermodell.rs:3286`, Probentexte). CLAUDE.md unberuehrt. `make check` exit 0.
