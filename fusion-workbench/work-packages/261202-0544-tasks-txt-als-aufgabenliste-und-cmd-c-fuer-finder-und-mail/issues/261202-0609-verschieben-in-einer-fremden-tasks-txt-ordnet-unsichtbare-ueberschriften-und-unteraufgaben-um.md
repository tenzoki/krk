Verschieben in einer fremden tasks.txt ordnet unsichtbare Überschriften und Unteraufgaben um, und HowTo.md sagt es nicht
---
Seit `d51ce5d7` bedient die Aufgabentabelle jede `tasks.txt`, auch eine fremde mit eigener Gliederung. „Eintrag nach oben/unten“ tauscht ganze Blöcke, und ein Block ist eine Aufgabenzeile samt jeder folgenden Nicht-Aufgabenzeile. Eine Abschnittsüberschrift hängt damit an der letzten Aufgabe des Abschnitts davor und wandert mit ihr; eine eingerückte Unteraufgabe ist ein eigener Block und bleibt beim Verschieben ihrer Oberaufgabe stehen. In der Tabelle ist keins von beiden zu sehen. Bytes gehen nicht verloren, und `cmd+z` nimmt es zurück, aber die Gliederung der Datei ändert sich ohne sichtbares Zeichen.
---
**Filed by:** reviewer, Kai Stalmann <ks@qantr.com>
**Cross-references:** 261202-0549-plan-tasks-txt-ueberall-cmd-c-fuer-finder-und-mail-und-release.md

Severity: Low (kein Datenverlust; dokumentiertes Verhalten, das mit dieser Änderung fremde Dateien erreicht).

Evidenz:
- `crates/krk-core/src/heimordner/eintraege.rs` `Zerlegung::lesen` (um Zeile 203): eine Zeile, die den Block nicht eröffnet, hängt an `bloecke.last_mut()`. Für Aufgaben eröffnet allein `aufgabenzeile`, die Einrückung zulässt (Zeile 129ff.), also ist `  - [ ] unter` ein eigener Block und `## Frontend` ein Anhang des Blocks davor.
- `Zerlegung::verschoben` / `in_reihenfolge` (um Zeile 300 und 234): tauscht ganze Blöcke samt Anhang.
- Beispiel: `## Backend\n- [ ] a\n- [ ] b\n## Frontend\n- [ ] c\n`. Blöcke: Vorspann `## Backend`, `[a]`, `[b, ## Frontend]`, `[c]`. „b nach unten“ ergibt `## Backend\n- [ ] a\n- [ ] c\n- [ ] b\n## Frontend\n`: `c` steht unter „Backend“, „Frontend“ am Dateiende.
- `HowTo.md` „Aufgaben in der Tabelle bearbeiten“ sagt allein „Beim Verschieben wandert sie mit ihrer Aufgabe“ und nennt weder Überschriften noch eingerückte Aufgaben; der neue Absatz unter „Jede Datei namens `tasks.txt` ist eine Aufgabenliste“ sagt „geschrieben wird allein, was man ändert“.

Richtung: Mindestens `HowTo.md` nennt beide Fälle für eine fremde `tasks.txt` mit eigener Gliederung (Rohansicht zum Umordnen). Ob die Tabelle stattdessen eine Zeile, die keine Aufgabe ist, nicht mehr an die Aufgabe darüber hängt, ist eine Formatfrage an `260926-0007_*_in-welchem-format-stehen-notes-txt-und-tasks-txt.md` und gehört dem Nutzer, nicht diesem Datensatz.

Acceptance: `HowTo.md` beschreibt im Abschnitt „Aufgaben in der Tabelle bearbeiten“ oder unter „Jede Datei namens `tasks.txt` …“, dass beim Verschieben eine Überschrift mit der Aufgabe darüber wandert und eine eingerückte Aufgabe nicht mit ihrer Oberaufgabe; oder der Nutzer entscheidet eine Formatänderung, und eine Probe in `crates/krk-core/tests/` hält das Beispiel oben.

---
Resolved: Formatentscheid des Nutzers vom 261202 umgesetzt: eine Zeile, deren erstes Zeichen `#` ist, ist in jeder `tasks.txt` ein eigener Block (`krk_core::heimordner::eintraege::ueberschriftzeile`, `kopfzeile`; `Aufgaben::lesen` eroeffnet an ihr einen Block) und haengt nie an der Aufgabe darueber. Sie ist eine sichtbare Zeile der Tabelle (fett, ohne Kaestchen, Text ohne die `#`) und in der Vorschau eine eigene fette Zeile; bearbeiten (Marke bleibt), loeschen und verschieben wie ein Eintrag, abhaken liefert keinen Umbau und meldet „eine Überschrift hat kein Kästchen“ (neuer Schluessel `EintragUeberschriftOhneKaestchen` in de/fr/en). Das Beispiel des Datensatzes ergibt mit „b nach unten“ `## Backend / a / ## Frontend / b / c`, gehalten von `eine_aufgabe_wandert_ueber_die_ueberschrift_in_den_naechsten_abschnitt` (`crates/krk-core/tests/heimordner.rs`). Eingerueckte Unteraufgaben bleiben eigene Bloecke; `HowTo.md` beschreibt Ueberschriften, den Abschnittswechsel beim Verschieben und die eingerueckten Aufgaben. `make check` exit 0.
