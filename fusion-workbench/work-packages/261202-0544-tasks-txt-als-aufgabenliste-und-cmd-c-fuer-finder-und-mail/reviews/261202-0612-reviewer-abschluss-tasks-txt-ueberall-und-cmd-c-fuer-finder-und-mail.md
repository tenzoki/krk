# Abschlussdurchsicht: jede `tasks.txt` als Aufgabenliste, `cmd+c` für Finder und Mail

**Filed by:** reviewer, Kai Stalmann <ks@qantr.com>
**Reviewed-range:** `52b5610e..720a1f7c`
**Not-opened:** `fusion-workbench/.fusion-setup`, `fusion-workbench/orchestrator-events.jsonl`, `fusion-workbench/shared/checkouts/9be83618.md`, `261202-0544-tasks-txt-als-aufgabenliste-und-cmd-c-fuer-finder-und-mail.md`, `261202-0549-plan-tasks-txt-ueberall-cmd-c-fuer-finder-und-mail-und-release.record.json`
**Review domain:** code
**Plan:** 261202-0549-plan-tasks-txt-ueberall-cmd-c-fuer-finder-und-mail-und-release.md

Die ungeöffneten Dateien sind Werkbankdateien und liegen außerhalb des Prüfgegenstands. Geprüft sind die zwei Code-Commits `d51ce5d7` und `720a1f7c`; die zwei `chore(events)`-Commits im Bereich ändern allein das Ereignisprotokoll.

## Summary

Kein Befund hält die Auslieferung an. Die Regel „jede `tasks.txt` ist eine Aufgabenliste“ hängt an genau einem Trichter (`Dateityp::von_pfad` → `heimordner::eintragsdatei`), und kein ortsgebundener Weg hat seinen Frager gewechselt. Eine fremde `tasks.txt` verliert beim Sichern aus der Tabelle keine Bytes. Der `cmd+c`-Weg legt die Sorten ab, die eine neue Probe festhält; ob Mail sie annimmt, entscheidet allein ein Lauf am Bündel. Zwei Befunde der Stufe Low sind als Defekte abgelegt.

`make check` am Stand `720a1f7c`: grün (Bau, Proben, clippy, fmt, doc), gefahren in dieser Durchsicht.

## Totals

| Stufe | Zahl |
|---|---|
| Critical | 0 |
| High | 0 |
| Medium | 0 |
| Low | 2 |

## Befunde

### Low: Doc-Kommentare binden die Aufgabentabelle weiter an den Notizordner

Defekt: `261202-0608-doc-kommentare-binden-die-aufgabentabelle-weiter-an-den-notizordner.md`.

Der Commit hat `Dateityp::Eintraege`, `von_pfad`, `Lage::eintragsdatei` und den Modulkopf von `heimordner/mod.rs` nachgezogen, aber nicht die übrigen Stellen, die die alte Regel aussprechen. Die schärfste ist `crates/krk-ui/src/markdown.rs:265`:

```
//! es fuer jede Markdown-Datei. [`Lesart::Eintragsdatei`] gilt allein
//! `tasks.txt` im erkannten `~/krkhome/` (C4 des
```

Dazu `appkit/editor.rs:94`, `:3317`, `:4414` (`haelt_eintragsdatei`, „Eintragsdatei des Notizordners“, während das Feld `Lage::eintragsdatei`, das es füllt, im selben Commit berichtigt ist), `appkit/mod.rs:75`, `editormodell.rs:368`, `:451`, `:1254`, `kommandos/zulaessigkeit.rs:334`, `:337`, `hervorhebung.rs:507`, `krk-core/src/tasten/belegung.rs:391`. Die Liste mit dem Erhebungsbefehl steht im Defekt. `CLAUDE.md` trägt dieselbe Wendung bei `Eintragsdatei`; der Plan überlässt sie dem Kuratorlauf, und das ist richtig platziert.

### Low: Verschieben in einer fremden `tasks.txt` ordnet unsichtbare Überschriften und Unteraufgaben um

Defekt: `261202-0609-verschieben-in-einer-fremden-tasks-txt-ordnet-unsichtbare-ueberschriften-und-unteraufgaben-um.md`.

`Zerlegung::lesen` (`crates/krk-core/src/heimordner/eintraege.rs`, um Zeile 203) hängt jede Nicht-Aufgabenzeile an den Block darüber; `aufgabenzeile` (Zeile 129ff.) nimmt eingerückte Aufgaben als eigene Blöcke. „Eintrag nach unten“ auf `b` in

```
## Backend
- [ ] a
- [ ] b
## Frontend
- [ ] c
```

ergibt `a, c, b, ## Frontend`: `c` steht unter „Backend“. Bytes gehen nicht verloren, `cmd+z` nimmt es zurück. Für die eigene `tasks.txt` im Notizordner war das tragbar, weil KRK sie anlegt; mit `d51ce5d7` erreicht es jede Datei dieses Namens. `HowTo.md` sagt allein „Beim Verschieben wandert sie mit ihrer Aufgabe“ und nennt den Fall nicht.

## Die gefragten Punkte

### Leckt ortsgebundenes Verhalten an eine fremde `tasks.txt`?

Nein. Alle direkten Frager von `Heimordner::sonderdatei` und `sonderdatei_genau` sind unverändert (erhoben mit `grep -rn "sonderdatei(\|sonderdatei_genau(" crates/krk-ui/src crates/krk-core/src`):

| Stelle | Frage | Wirkung auf eine fremde `tasks.txt` |
|---|---|---|
| `fenstermodell.rs:113` `merkbare_editordatei` | allein `Geheimnisse` | keine |
| `vorschaumodell.rs:2097` | allein `Geheimnisse` (Hinweis statt Inhalt) | keine |
| `vorschaumodell.rs:4692`, `appkit/vorschau.rs:1143` | Neuladen beim Ortswechsel | keine; ein Tab am alten Ort lädt höchstens unnötig neu |
| `editormodell.rs:1756`, `:1770` `ist_geheimnisdatei`, `haelt_geheimnisse` | allein `Geheimnisse` | keine; Sichern geht über `datei::sichern` wie bei jeder Datei |
| `appkit/editor.rs:5115` → `oeffnungsweg` | `Aufgaben` ergibt `Laden` | keine PIN, kein Blatt |
| `heimordner/ort.rs:404` `gehaltene_notizdatei` | Sperre von „Ort wählen…“ | bleibt ortsgebunden; eine fremde `tasks.txt` sperrt nichts |

F2 und `bereitstellen` rufen keinen der Frager über `Dateityp`. `secrets.txt` anderswo bleibt `Dateityp::Sonstiges`, belegt durch `tasks_txt_ist_an_jedem_ort_eine_aufgabenliste` (`editormodell.rs`) und `eintragsdatei_erkennt_tasks_txt_an_jedem_ort_und_secrets_txt_allein_im_heimordner` (`crates/krk-core/tests/heimordner.rs`).

An `Dateityp::Eintraege(Aufgaben)` hängen allein Darstellung und Eintragsbefehle: `editorform` (`appkit/editor.rs:2545`), `eintragsart_des_typs` (`:2687`), die Zeilen der Tabelle (`:4700`), `Lesart::von_dateityp` (`markdown.rs:401`), `hervorhebung::art` (`hervorhebung.rs:520`). Jede ist vollständig über `Sonderdatei` ohne Auffangzweig.

### Verliert eine fremde `tasks.txt` mit Nicht-Aufgabenzeilen beim Sichern aus der Tabelle Daten?

Nein. Jede Handlung in `heimordner::eintraege::aufgaben` setzt den Stand aus den rohen Zeilen zusammen (`Zerlegung::mit_kopfzeile`, `mit_block`, `in_reihenfolge`): Vorspann und fremde Zeilen bleiben Byte für Byte, Abhaken und Textändern schreiben allein die Kopfzeile in Grundform, Löschen nimmt allein die Aufgabenzeile weg. Gesichert wird über `Editormodell::sichern_ueber` wie jede Textdatei; Zeilenende und Bytefolgenmarke folgen damit der Regel jeder Textdatei vom 260808, und das galt für eine fremde `tasks.txt` als Text schon vorher. Der einzige strukturelle Effekt ist das Verschieben (zweiter Befund).

### Stimmen die Aussagen in `HowTo.md`?

Ja, gegen den Code gelesen:

- „`Tasks.txt` oder `tasks.txt.bak` bleibt gewöhnlicher Text“: genauer Namensvergleich in `eintragsdatei` (`heimordner/mod.rs:258`), gehalten in beiden Proben.
- „In einem Archiv zeigt die Vorschau die Kästchen“: `vorschaumodell.rs:2673`, `:2681` rufen `von_pfad(&anzeigename, None)`, und `eintragsdatei` trifft den Namen ohne Heimordner. Gelesen, nicht durch eine Probe am Archiv gehalten.
- „Die Vorschau lädt eine `tasks.txt` beim Ortswechsel neu; gerendert an beiden Orten“: gehalten von `ein_ortswechsel_laedt_allein_die_tabs_mit_einer_eintragsdatei_neu`.
- `cmd+c`-Abschnitt: „kopiert: {name}“, „{n} Einträge kopiert“ und der `cmd+x`-Zusatz stehen so in `sprache/tabelle/de.rs:687–689`. „Im Archiv und am Server geht das nicht; die Statuszeile sagt es“: `Tabelle::dateiverweise_ablegen` (`appkit/tabelle.rs:2883`) meldet über `am_fernen_ort_melden`, und `Anspruch::Dateiablage` trägt keinen Ortsbedarf, der den Eintrag ausgraute.

Eine Aussage ist nicht belegt: „in Mail … kommen sie als Anhang an“. Sie beschreibt das erwartete Verhalten, nicht ein gemessenes (folgender Abschnitt).

### Dient der `cmd+c`-Weg Finder und Mail?

Am Code entscheidbar ist die abgelegte Form, und die hält `cmd_c_legt_datei_und_ordner_mit_den_sorten_des_finders_ab` (`appkit/zwischenablage.rs`, in dieser Durchsicht grün gefahren): je Eintrag `public.file-url`, Ordneradresse mit `/`, `NSFilenamesPboardType` vom Ablageserver aus den Verweisen abgeleitet, Namenszeilen allein am ersten Eintrag. Der Betriebsrumpf ist unverändert seit `70e843e8`; den Finder hat der Nutzer in der Runde 22 am Bündel bestätigt.

Nicht entscheidbar ist, ob Mail diese Form als Anhang einfügt; das hängt am Lesecode von Mail. inference: weil die Form der des Finders entspricht und `NSFilenamesPboardType` dasteht, ist ein Anhang zu erwarten. Die Probe vergleicht nicht gegen die gemessene Sortenliste eines Finder-`cmd+c`. Der Plan führt den Lauf am Bündel als offene Nutzerfrage und nicht als Vorbedingung der Auslieferung; diese Durchsicht ändert daran nichts. Fällt er rot aus, ist `HowTo.md` an der Mail-Zeile zu berichtigen.

## Querschnitt

- Die Doc-Drift des ersten Befunds hat dieselbe Ursache wie die `CLAUDE.md`-Wendung: die Regel stand an vielen Stellen als Prosa, der Trichter an einer. Die Prosa folgt dem Code nicht von selbst.
- Die Probe `ist_und_sonderdatei_stellen_keinen_systemaufruf` ist für die freie Funktion erweitert; ihre Nichtleer-Bedingung nimmt jetzt `self.` oder `heim.sonderdatei(` an (`crates/krk-core/tests/heimordner.rs`, um Zeile 703). Für die Methoden ist das schwächer als vorher, weil ein Methodenrumpf mit `heim.sonderdatei(` ohne `self.` nun durchkäme. Heute trägt keiner diese Form; kein Defekt.

## Reihenfolge

1. Auslieferung 5.1.0: nicht angehalten.
2. Nach der Auslieferung: der Nutzer fährt `cmd+c` → `cmd+v` in Mail am Bündel (Datei, Ordner, drei Einträge).
3. Bereinigung: die zwei Low-Defekte, wann es passt.
