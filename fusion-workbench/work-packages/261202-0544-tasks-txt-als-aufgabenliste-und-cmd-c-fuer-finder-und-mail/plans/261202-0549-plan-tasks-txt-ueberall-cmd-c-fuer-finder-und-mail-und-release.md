# Implementation Plan: jede `tasks.txt` als Aufgabenliste, `cmd+c` für Finder und Mail, neue Version

**Date:** 2026-12-02
**Spec:** none — planned from raw request (Directive des Arbeitspakets `261202-0544-tasks-txt-als-aufgabenliste-und-cmd-c-fuer-finder-und-mail.md`, autonomer Auftrag)
**Decidability:** Zwei Fragen tragen den Plan. Die erste, „ist diese Datei eine Aufgabenliste?“, ist aus dem Pfadtext entscheidbar, nämlich am letzten Bestandteil `tasks.txt`, ohne Systemaufruf und für jeden Ort gleich; der Mechanismus (eine Eigenschaft von `Sonderdatei` plus eine Funktion im Kern, die beide Erkennungen zusammenfasst) hat genau diese Eingabe. Die zweite, „fügt Mail eine mit `cmd+c` in KRK abgelegte Datei ein?“, ist aus dem Quelltext und aus keiner Probe entscheidbar: sie hängt am Lesecode einer fremden Anwendung. Der Plan wechselt deshalb den Mechanismus von „Defekt beheben“ auf „die geschriebenen Sorten an einer Probenablage festhalten“. Die Probe entscheidet, ob KRK dieselben Sorten ablegt wie der Finder (`public.file-url` je Eintrag, `NSFilenamesPboardType` daraus abgeleitet, Ordneradresse mit Schrägstrich). Ob Mail sie annimmt, entscheidet allein ein Lauf des Nutzers am Bündel, und der Plan behauptet es nicht.

## Directive

Die Directive steht im Datensatz des Arbeitspakets und wird hier nicht wiederholt. Drei Ziele: (1) jede Datei namens `tasks.txt` zeigt in Editor und Vorschau dieselbe Aufgabentabelle bzw. dieselbe gerenderte Liste wie die `tasks.txt` im Notizordner, (2) `cmd+c` auf Datei oder Ordner im Dateifenster legt Dateiverweise ab, die Finder, Mail und andere Programme mit `cmd+v` als Datei einfügen, (3) eine neue Version über `./release.sh <zahl>`.

## Current State

### `tasks.txt` wird heute allein am Ort erkannt

Die Erkennung hat genau einen Trichter. `Dateityp::von_pfad` (`crates/krk-ui/src/editormodell.rs:430`) fragt `Heimordner::sonderdatei` (`crates/krk-core/src/heimordner/mod.rs`, Textvergleich des Elternordners gegen geschriebene und aufgelöste Form des Notizordners, ohne Systemaufruf). Antwortet sie `Some(Sonderdatei::Aufgaben)`, ist die Datei `Dateityp::Eintraege(Aufgaben)`; sonst entscheidet die Endung. Alles Weitere hängt an diesem Wert und nicht am Ort:

- die Form des Editors (`editorform`, `appkit/editor.rs:2545`: Formatansicht ergibt `Editorform::Aufgaben`),
- die Art der Eintragsansicht (`eintragsart_des_typs`, `eintragsart_der_datei`, `appkit/editor.rs:2687–2710`) und damit `Lage::eintragsdatei`, also die Zulässigkeit von „Eintrag hinzufügen“, `Wirkungsbereich::Aufgaben`, `Eintraege` und `Eintragsdatei`,
- die Zeilen der Tabelle (`appkit/editor.rs:4699`),
- der Öffnungsweg (`oeffnungsweg`, `appkit/editor.rs:2591`: Aufgaben laden wie jede Datei, keine PIN),
- die Vorschau: `vorschaumodell.rs:2295/2300` und `appkit/vorschau.rs:1837` rufen `von_pfad`, `text_als_inhalt` rendert über `Lesart::von_dateityp` (`markdown.rs:401`, `Eintraege(Aufgaben)` ergibt `Lesart::Eintragsdatei`, also Kästchen),
- die Hervorhebung (`hervorhebung.rs:520`).

Gesichert wird eine `tasks.txt` über `Editormodell::sichern_ueber` wie jede Datei; nur `ist_geheimnisdatei` zweigt ab, und das betrifft `secrets.txt`. Einen Speicherweg, der den Notizordner voraussetzt, hat die Aufgabentabelle nicht.

**Was am Ort hängt und am Ort bleiben muss**, und zwar über `Heimordner::sonderdatei` direkt und nicht über `Dateityp`:

- `secrets.txt`: PIN-Sperre, Chiffratweg, `sonderdatei_genau`, Sitzungsfilter `merkbare_editordatei` (`fenstermodell.rs:113`), Inhaltsfilter-Ausnahme,
- die Sperre von „Ort wählen…“ (`heimordner::ort::gehaltene_notizdatei`),
- das Neuladen von Vorschautabs beim Ortswechsel (`vorschaumodell.rs:4652`, `appkit/vorschau.rs:1143`),
- F2 und `bereitstellen` (Anlegen von `tasks.txt` im Notizordner), `minutes/`, Quicknote.

Keine dieser Stellen ändert sich. `Heimordner::sonderdatei` behält ihre Bedeutung („die Eintragsdatei **des Notizordners**“), und ihre Proben in `crates/krk-core/tests/heimordner.rs` (etwa `heim.sonderdatei("/Users/probe/tasks.txt") == None`) bleiben grün.

**Fernen Orten und Archiven** steht der Editor nicht offen (`Ortsbedarf::Lokal`). Die Vorschau eines Archiveintrags ruft `Dateityp::von_pfad(&anzeigename, None)` (`vorschaumodell.rs:2673/2681`); eine Vorschau mit Inhalt an einem fernen Ort ist nicht gebaut.

### `cmd+c` im Dateifenster ist gebaut, und im Code findet sich kein Defekt

Gebaut hat es die Runde 22 (Arbeitspaket `260828-2349-cmd-c-und-cmd-x-legen-dateiverweise-ab`, Commit `3764fb6f`):

- `cmd+c` gehört dem Menüeintrag „Bearbeiten › Kopieren“ (`resources/default-keymap.toml:1342`, `text_kopieren`, `gehalten_von = "menue"`, Selektor `copy:` über `menuemodell.rs:169`). Keine andere Funktion liegt auf `cmd+c`.
- Mit dem Fokus in der Dateiliste endet die Antwortkette beim Anwendungsdelegierten (`appkit/anwendung.rs:1954`, `copy:`, dahinter `dateiablage_ausfuehren`). `NSTableView` beantwortet `copy:` nicht. Die `copy:`-Antworten von `Eintragstabelle` (`appkit/eintragsansicht.rs:1378`) und Betrachter (`appkit/betrachter.rs:385`) liegen nicht in der Kette des Dateifensters. Freigegeben wird über `zulaessigkeit::dateiablage_zulaessig`.
- `Tabelle::dateiverweise_ablegen` (`appkit/tabelle.rs:2880`) nimmt `operationen::betroffene` (Markierung vor Zeilenmarke, Ordner wie Dateien) und ruft die eine Hülle `zwischenablage::dateiverweise_schreiben` (`appkit/zwischenablage.rs:554`). Die legt `clearContents` ab, dann je Eintrag ein `NSURL` aus `fileURLWithPath:isDirectory:` über `writeObjects:` (je Eintrag ein Ablageeintrag mit `public.file-url`) und danach die Namen, einer je Zeile, als `NSPasteboardTypeString` am ersten Eintrag. Das ist die Form des Finders.
- Die Durchsicht der Runde 22 hat am Ablageserver gemessen, dass der Server daraus `NSFilenamesPboardType` ableitet (`260829-0051-coderev-runde-22-dateiverweise-in-der-zwischenablage.md`, Zeilen 29–34). Der Nutzer hat den Abnahmelauf am Bündel `023ee64` gefahren und den Finder bestätigt (`_c_circle.md:45`, `:50`). **Mail ist nie geprüft worden**: Schritt 9 jenes Plans zählte Mail als geprüft, „wenn der Finder annimmt“.
- Die einzige spätere Änderung an diesem Weg ist `70e843e8` (261102): `fileURLWithPath:` wich `fileURLWithPath:isDirectory:` mit der Art aus dem Ordnermodell. Ein Ordner bekommt damit eine Adresse mit Schrägstrich am Ende, eine Verknüpfung kommt als Datei herein. Beides ist die Form, die der Finder liest.
- **`HowTo.md` beschreibt `cmd+c` und `cmd+x` im Dateifenster nirgends als Dateikopie.** Die einzige Nennung steht im Archivabschnitt (`HowTo.md:532`) und sagt, was dort *nicht* geht. Das ist der greifbarste Grund, warum der Nutzer die Funktion bestellt, als gäbe es sie nicht.

Was sich am Code nicht entscheiden lässt: ob Mail auf seinem Mac die Sorten annimmt, ob eine eigene `keymap.toml` des Nutzers `cmd+c` umbelegt und ob er mit dem Fokus außerhalb der Dateiliste gedrückt hat (dann antwortet die Textfläche oder niemand). Der Plan baut daher keine Behebung auf Verdacht. Er hält die geschriebenen Sorten in einer Probe fest, ergänzt eine Sorte nur, wenn die Probe ihr Fehlen zeigt, und schreibt die Funktion in die Anleitung.

## Approach

**`tasks.txt`: eine Eigenschaft statt eines Sonderfalls.** `Sonderdatei` bekommt die Eigenschaft, ob ihre Bedeutung allein am Namen hängt: `Sonderdatei::gilt_ueberall`, vollständig über die Aufzählung und ohne Auffangzweig, `Aufgaben` ergibt `true`, `Geheimnisse` ergibt `false`. Die eine Funktion `heimordner::eintragsdatei(pfad, heim)` fasst beide Erkennungen zusammen: zuerst `heim.sonderdatei(pfad)` (der Notizordner, unverändert), sonst jede Sorte mit `gilt_ueberall()`, deren `dateiname()` der letzte Bestandteil des Pfads ist. `Dateityp::von_pfad` fragt diese Funktion statt `heim.sonderdatei`. Damit gilt die Regel an jeder Stelle, die heute an `Dateityp` hängt (Editor, Eintragsbefehle, Zulässigkeit, Vorschau, Hervorhebung), und an keiner, die am Ort hängen muss. `secrets.txt` bleibt ortsgebunden, weil ihre Eigenschaft `false` ist, und eine dritte Eintragsdatei hält den Bau an der Eigenschaft an und bekommt ihre Einordnung bewusst.

Der Name wird **genau** verglichen (`tasks.txt`, nicht `Tasks.txt`). So vergleicht der Baum jeden Namen des Notizordners: `Heimordner::sonderdatei` und `ist_protokollordner` vergleichen exakt, und allein `sonderdatei_genau` faltet die Schreibung, und zwar für `secrets.txt` und aus einem Schutzgrund, der hier fehlt. Der Pfad kommt aus der Verzeichnisliste und trägt die Schreibung, die auf der Platte steht; ein Volume ohne Unterscheidung von Groß- und Kleinschreibung ändert daran nichts. Irrt die Regel, dann zur sicheren Seite: eine `Tasks.txt` bleibt Text, und nichts wird umgedeutet.

**Archiv und ferner Ort:** Die Vorschau eines Archiveintrags `tasks.txt` zeigt die Kästchen, denn `von_pfad(&anzeigename, None)` trifft die neue Regel ohne Heimordner, und die Directive verlangt „dargestellt wie“. Lesen ist dort ohnehin der einzige Weg. Der Editor bleibt an beiden Orten gesperrt (`Ortsbedarf::Lokal`, unverändert).

**`cmd+c`:** eine Probe an einer Probenablage, die für eine Datei und einen Ordner die Sorten festhält, die Finder und Mail lesen. Fehlt `NSFilenamesPboardType` (die ältere Sorte, die Mail und ältere Cocoa-Programme fragen) an der Probenablage, schreibt die Hülle sie selbst, als eine weitere Sorte desselben Ablegens in derselben Funktion. Steht sie da, bleibt der Rumpf, wie er ist. Dazu kommt der Abschnitt in `HowTo.md`.

```mermaid
flowchart TD
    P["Pfad der Datei"] --> E["heimordner::eintragsdatei(pfad, heim)"]
    E --> H{"heim.sonderdatei(pfad)?"}
    H -- "Some(sorte)" --> S["Some(sorte)"]
    H -- "None" --> N{"Name == dateiname()\nund gilt_ueberall()?"}
    N -- "ja: tasks.txt" --> A["Some(Aufgaben)"]
    N -- "nein (secrets.txt anderswo, Tasks.txt, sonst)" --> X["None"]
    S --> D["Dateityp::von_pfad"]
    A --> D
    X --> D
    D --> ED["Editor: editorform, eintragsart, Lage::eintragsdatei"]
    D --> VO["Vorschau: Lesart::Eintragsdatei (Kästchen)"]
    HS["Heimordner::sonderdatei direkt"] --> O["secrets.txt-Schutz, Ort wählen, Sitzung, Neuladen beim Ortswechsel (unverändert)"]
```

```mermaid
flowchart LR
    S1["1 Kern: gilt_ueberall + eintragsdatei"] --> S2["2 UI: von_pfad fragt eintragsdatei"]
    S3["3 Hülle: Sortenprobe cmd+c"] --> S4["4 HowTo.md"]
    S2 --> S4
    S4 --> S5["5 Auslieferung (Orchestrator)"]
```

## Implementation Steps

1. **Kern: `Sonderdatei::gilt_ueberall` und `heimordner::eintragsdatei`**
   - Executor: code-implementer
   - Files: `crates/krk-core/src/heimordner/mod.rs`, `crates/krk-core/tests/heimordner.rs`
   - Changes: In `impl Sonderdatei` kommt `pub const fn gilt_ueberall(self) -> bool` mit vollständigem `match` ohne Auffangzweig (`Aufgaben => true`, `Geheimnisse => false`), Doc-Kommentar: die Bedeutung von `tasks.txt` hängt am Namen, die von `secrets.txt` am Ort, weil an ihr der Klartextschutz hängt. Daneben steht als freie Funktion `#[must_use] pub fn eintragsdatei(pfad: &Path, heim: Option<&Heimordner>) -> Option<Sonderdatei>`: erst `heim.and_then(|h| h.sonderdatei(pfad))`, sonst `Sonderdatei::ALLE` gefiltert auf `gilt_ueberall()` und genauen Namensvergleich mit `pfad.file_name()`. Kein Systemaufruf. Der Doc-Kommentar nennt den genauen Vergleich samt Grund (siehe Approach) und sagt, dass `Heimordner::sonderdatei` die Frage „Datei des Notizordners?“ bleibt und für alles Ortsgebundene weiter gefragt wird. Der Modulkopf von `heimordner/mod.rs` (Absatz „haengen mehrere Regeln: die Vorschau rendert `tasks.txt` dort …“ und „Was diese Erkennung nicht sieht“, wo es heißt, unter einer dritten Schreibweise zeige KRK `tasks.txt` wie jede andere Textdatei) wird nachgezogen: Tabelle und Kästchen gelten für jede `tasks.txt`, das Anlegen bei F2 und alles an `secrets.txt` bleibt am Ort. Proben in `crates/krk-core/tests/heimordner.rs`: `eintragsdatei` gibt `Aufgaben` für `/irgendwo/tasks.txt` mit und ohne Heimordner, `Aufgaben` für `tasks.txt` im Heimordner, `Geheimnisse` für `secrets.txt` im Heimordner, `None` für `/irgendwo/secrets.txt`, `/irgendwo/Tasks.txt`, `/irgendwo/tasks.txt.bak` und `/irgendwo/notes.txt`. Eine Probe hält, dass `gilt_ueberall` allein für `Aufgaben` wahr ist. In `ist_und_sonderdatei_stellen_keinen_systemaufruf` kommt `"eintragsdatei"` in die Namensliste der gelesenen Rümpfe. Die bestehenden Proben auf `Heimordner::sonderdatei` bleiben unverändert grün.
   - Acceptance: `make check` grün; `grep -n 'pub fn eintragsdatei\|pub const fn gilt_ueberall' crates/krk-core/src/heimordner/mod.rs` zeigt beide; `cargo test -p krk-core --test heimordner` grün einschließlich der unveränderten Proben `heim.sonderdatei(Path::new("/Users/probe/tasks.txt")) == None`.
   - Verification: `make check`
   - Dependencies: none

2. **Oberfläche: `Dateityp::von_pfad` fragt `heimordner::eintragsdatei`**
   - Executor: code-implementer
   - Files: `crates/krk-ui/src/editormodell.rs`, `crates/krk-ui/src/vorschaumodell.rs`, `crates/krk-ui/src/appkit/editor.rs`, `crates/krk-ui/src/kommandos/zulaessigkeit.rs`
   - Changes: In `Dateityp::von_pfad` ersetzt `krk_core::heimordner::eintragsdatei(pfad, heim)` die Zeile `heim.and_then(|heim| heim.sonderdatei(pfad))`. Weitere Logik ändert sich nicht. Doc-Kommentare ziehen nach: `Dateityp::Eintraege` („Eine der Eintragsdateien im erkannten `~/krkhome/`“ wird zu: `tasks.txt` an jedem Ort, `secrets.txt` im erkannten Notizordner), `von_pfad`, das Feld `Lage::eintragsdatei` (`zulaessigkeit.rs:264`, „Eintragsdatei des Notizordners“ wird zu „Eintragsdatei“) und wo nötig `eintragsart_des_typs`. **Proben, die die alte Regel festhalten, werden in diesem Schritt umgestellt und sind die erwartete Röte**: in `editormodell.rs` die Probe um Zeile 4115 (`daneben` und `geschrieben.join("tasks.txt")` ohne Heimordner erwarten künftig `Dateityp::Eintraege(Sonderdatei::Aufgaben)`), in `vorschaumodell.rs` `tasks_txt_kommt_im_heimordner_gerendert_und_notes_txt_als_text` (die gleichnamige Datei daneben kommt jetzt gerendert) und `die_regeln_gelten_am_eingestellten_ort_und_am_alten_nicht` (die `tasks.txt` am alten Ort kommt jetzt gerendert, `secrets.txt` am alten Ort bleibt wie bisher ohne Hinweis), in `appkit/editor.rs` die Probe um Zeile 12546, falls sie `tasks.txt` außerhalb des Heimordners als Text erwartet. Die Prüfungen zu `notes.txt` und `secrets.txt` bleiben unverändert. Neue Proben: `von_pfad` gibt für `/anderswo/tasks.txt` ohne und mit fremdem Heimordner `Eintraege(Aufgaben)`, für `/anderswo/Tasks.txt` `Sonstiges`, für `/anderswo/secrets.txt` `Sonstiges`. Die Vorschau rendert eine `tasks.txt` in einem Prüfordner außerhalb des Heimordners mit Kästchen (gleiche Prüfform wie die bestehende C4.1-Probe). `editorform(Ansicht::Format, von_pfad("/anderswo/tasks.txt", None))` ergibt `Editorform::Aufgaben`, und `eintragsart_der_datei` dazu `Some(Eintragsart::Aufgaben)`, sodass `Lage::eintragsdatei` dort wahr ist. Kein neuer nutzersichtbarer Text. Entsteht doch einer, ist er ein Eintrag in `de.rs`, `fr.rs` und `en.rs` unter `crates/krk-core/src/sprache/tabelle/`.
   - Acceptance: `make check` grün. Rot werden dürfen in diesem Schritt allein die drei oben genannten Dateien mit ihren genannten Proben, bevor sie umgestellt sind; jede andere Röte ist ein Halt. `grep -n 'heim.sonderdatei(pfad)' crates/krk-ui/src/editormodell.rs` trifft `von_pfad` nicht mehr; die Treffer in `ist_geheimnisdatei`/`haelt_geheimnisse` (`editormodell.rs` um 1752/1766) bleiben unverändert stehen.
   - Verification: `make check`
   - Dependencies: 1

3. **Hülle: Sortenprobe für `cmd+c` an Datei und Ordner, `NSFilenamesPboardType` nur bei gemessenem Fehlen**
   - Executor: code-implementer
   - Files: `crates/krk-ui/src/appkit/zwischenablage.rs`
   - Changes: Im Prüfmodul entsteht über `proben::probenablage()` (die eine Probenablage, keine zweite) die Probe `cmd_c_legt_datei_und_ordner_mit_den_sorten_des_finders_ab`. Im `Pruefordner` liegen eine Datei und ein Ordner. Aufgerufen wird `dateiverweise_auf_ablage_schreiben(&ablage, &[(datei, false), (ordner, true)], "<datei>\n<ordner>")`. Die Probe hält fest: (a) `pasteboardItems` zählt zwei Einträge, und jeder trägt `NSPasteboardTypeFileURL`; (b) `dateiverweise(&ablage)` liefert beide Pfade in dieser Reihenfolge; (c) die Adresse des Ordnereintrags (`stringForType:` mit `NSPasteboardTypeFileURL` am zweiten Eintrag) endet auf `/`, die der Datei nicht; (d) `ablage.types()` enthält `NSFilenamesPboardType`, und `propertyListForType:` dieser Sorte ist ein Feld mit genau den zwei vollen Pfaden; (e) der erste Eintrag trägt die Namenszeilen als `NSPasteboardTypeString`, der zweite keinen Text. **Die Entscheidung in diesem Schritt hängt an (d) und wird gemessen, nicht vermutet:** Hält (d) an der Probenablage, bleibt der Rumpf von `dateiverweise_auf_ablage_schreiben` unverändert, und der Modulkopfabsatz „Welche Sorten ein Datei-`NSURL` neben dem Verweis von sich aus ablegt …“ nennt das Ergebnis mit dem Namen der Probe statt des Verweises auf den Abnahmelauf. Hält (d) nicht, schreibt der Rumpf nach `writeObjects:` und vor `setString:forType:` zusätzlich `setPropertyList:forType:` mit dem Feld der vollen Pfade unter `NSFilenamesPboardType`, mit demselben Ganz-oder-gar-nicht wie die Namenszeilen (scheitert es, folgen `clearContents` und `false`). Der Untergrenzen-Abschnitt des Modulkopfs nennt dann jeden neu angesprochenen Namen mit seiner macOS-Fassung (die Probe `jeder_frameworkimport_steht_namentlich_im_untergrenzen_abschnitt` verlangt das). In beiden Fällen bleibt `zwischenablage.rs` die eine Hülle. Kein `copy:`, `cut:` oder `paste:` kommt an einer neuen Stelle dazu, sodass `nspasteboard_steht_nicht_im_betrachter_und_copy_cut_und_paste_stehen_an_genannten_stellen` (`appkit/betrachter.rs`) unverändert grün bleibt. Kommt eine neue Nadel in die Hülle (`setPropertyList`), wird `die_huelle_um_die_zwischenablage_steht_in_genau_einer_datei` um sie erweitert, wie die Runde 22 es mit `writeObjects` tat. Das Ergebnis von (d) steht in der Commit-Nachricht.
   - Acceptance: `make check` grün; die neue Probe steht und ist grün; `grep -rn 'NSPasteboard' crates/krk-ui/src --include='*.rs' -l` nennt außerhalb von `zwischenablage.rs` keine Datei, die es vorher nicht nannte.
   - Verification: `make check`
   - Dependencies: none

4. **`HowTo.md`: jede `tasks.txt` als Aufgabenliste, `cmd+c` und `cmd+x` im Dateifenster**
   - Executor: code-implementer
   - Files: `HowTo.md`
   - Changes: (a) Notizordnerabschnitt: der Absatz „Die Kästchen gibt es nur für `tasks.txt` im Notizordner … Eine `tasks.txt` in einem anderen Ordner bleibt gewöhnlicher Text.“ (`HowTo.md:1845–1847`) wird ersetzt. Jede Datei namens `tasks.txt`, genau so geschrieben, zeigt in der Vorschau die Kästchen und in der Formatansicht des Editors (`ctrl+cmd+e`) die Aufgabentabelle mit denselben Befehlen, an jedem Ort auf dem Mac. Eine `Tasks.txt` bleibt Text. In einem Archiv zeigt die Vorschau die Kästchen, der Editor öffnet dort wie an einem Server-Ordner nicht. F2 legt `tasks.txt` weiter allein im Notizordner an, und `secrets.txt` bleibt allein dort geschützt. Die Sätze, nach denen `tasks.txt` unter einer dritten Schreibweise des Notizordners „wie eine gewöhnliche Textdatei“ erscheint (`:1869`), und der Abschnitt „Aufgaben in der Tabelle bearbeiten“ (`:2111ff.`) werden auf die neue Regel gebracht. Bei „Ort wählen…“ (`:2024–2028`) bleibt die Sperre, wie sie ist, und der Satz „eine `tasks.txt`, die am gewählten Ort noch als gewöhnlicher Text offen ist“ wird zu „die dort offen ist“. (b) Im Abschnitt über das Dateifenster kommt ein Unterabschnitt „Dateien und Ordner kopieren (`cmd+c`, `cmd+x`)“ dazu. Inhalt: mit dem Fokus in der Dateiliste legt `cmd+c` (oder „Bearbeiten › Kopieren“) die markierten Einträge ab, ohne Markierung den Eintrag unter der Auswahl, Dateien wie Ordner; `cmd+v` im Finder legt Kopien ab, in Mail Anhänge, in einem Textfeld die Namen, im Terminal die Pfade; `cmd+x` legt dasselbe ab, verschoben wird im Finder mit `opt+cmd+v`; an einem Server-Ordner und im Archiv geht es nicht (Verweis auf `:532`); `shift+cmd+c` und `opt+cmd+c` kopieren dagegen Pfade als Text. Wo Mail geprüft ist und wo nicht, schreibt der Abschnitt nicht vor; er beschreibt das Verhalten. Die Wendung „die alte … löschen“ der Betriebsregel wird nicht angefasst. Prosa auf Deutsch mit Umlauten (Nutzertext).
   - Acceptance: `grep -n 'in einem anderen Ordner bleibt gewöhnlicher Text' HowTo.md` gibt nichts aus; `grep -n 'cmd+c' HowTo.md` trifft den neuen Unterabschnitt; ``grep -rnE --exclude-dir=fusion-workbench --exclude-dir=target '[Dd]ie alte.{0,24}löschen' .`` liefert dieselben Stellen wie vorher; `make check` grün (die Proben in `xtask/src/veroeffentlichung.rs` lesen die Anleitung im Paket).
   - Verification: `make check`
   - Dependencies: 2, 3

5. **Auslieferung als 5.1.0**
   - Executor: orchestrator (kein Executor; der Orchestrator fährt den Lauf selbst, auf den ausdrücklichen Auftrag der Directive)
   - Files: keine von Hand; `cargo xtask version` schreibt `Cargo.toml`, das Werkzeug setzt den Tag `v5.1.0`
   - Changes: Die Zahl ist abgeleitet aus `README.md` `### Versionsstufen`: zwei neue Fähigkeiten (Aufgabenliste an jedem Ort, die beschriebene und belegte Dateikopie), keine Kombination fällt weg, keine Bedeutung eines Tastenbefehls ändert sich, keine Datei unter `~/Library/Application Support/KRK/` wird anders gelesen. Also steigt Minor, von `5.0.0` (`grep '^version' Cargo.toml`, jüngster Tag `v5.0.0`) auf **`5.1.0`**. Die Zahl wird vor dem Lauf genannt (`260918-0842_*_wer-vergibt-die-versionszahl-und-darf-ein-agent-den-auslieferungslauf-fahren.md`). Vor dem Lauf sind alle Änderungen der Schritte 1–4 und alle Werkbankdateien committet, denn `stand_pruefen` verlangt einen sauberen Arbeitsbaum. Kein Tag wird von Hand gesetzt. Dann `./release.sh 5.1.0`. Scheitert der Lauf an der Beglaubigung, folgt `./certify-only.sh 5.1.0`, scheitert er an Station 8, `$HOME/.cargo/bin/cargo xtask veroeffentlichen 5.1.0`. Ein zweites `./release.sh` wird nicht gefahren.
   - Acceptance: `git tag -l v5.1.0` gibt den Tag aus; `grep '^version' Cargo.toml` zeigt `5.1.0`; `gh release view v5.1.0` zeigt die Releaseseite mit `KRK-5.1.0.zip`.
   - Verification: die Ausgabe von `./release.sh 5.1.0` bis Station 8
   - Dependencies: 4

## Where this work stops

- Eine Datei namens `tasks.txt` außerhalb des Notizordners ergibt `Dateityp::Eintraege(Sonderdatei::Aufgaben)`, belegt durch die Proben aus Schritt 2: ja/nein.
- `Heimordner::sonderdatei` antwortet für `tasks.txt` außerhalb des Notizordners weiter `None`, und keine ortsgebundene Regel (`secrets.txt`, „Ort wählen…“, Sitzung, F2) hat ihren Frager gewechselt: ja/nein.
- `secrets.txt` außerhalb des Notizordners ist weiter `Dateityp::Sonstiges`: ja/nein.
- Die Sortenprobe aus Schritt 3 steht und ist grün. Ob die Hülle `NSFilenamesPboardType` selbst schreibt, folgt aus ihrem Teil (d) und steht in der Commit-Nachricht (eine der zwei Lagen tritt ein: eine Klausel).
- `HowTo.md` beschreibt beide Änderungen, und der widersprechende Satz zu `tasks.txt` ist fort: ja/nein.
- `make check` ist auf dem Stand vor der Auslieferung grün: ja/nein.
- Vorbedingung der Auslieferung: der Arbeitsbaum ist sauber, HEAD trägt alle Commits der Schritte 1–4, und die Zahl `5.1.0` ist vor dem Lauf genannt: ja/nein.
- `v5.1.0` ist getaggt, gepusht und als Releaseseite veröffentlicht: ja/nein.
- **Nicht Teil dieser Arbeit und keine Vorbedingung der Auslieferung:** das Einfügen in Mail und im Finder am laufenden Bündel. Es verlangt KRK im Vordergrund und eine fremde Anwendung und ist Nutzerarbeit. Der Lauf: eine Datei, einen Ordner und drei markierte Einträge mit `cmd+c` kopieren, im Finder und in einer neuen Mail mit `cmd+v` einfügen. Kein Agent behauptet sein Ergebnis.
- Kein Abnahmelauf gegen die zehn Zeitzusagen ist geschuldet. Alle zehn stehen seit dem 261017 auf den Gegenständen der späteren Messrunde (CLAUDE.md `## Maximen`), und die Arbeit legt auf den gemessenen Wegen allein einen Namensvergleich in `von_pfad` nach: ja/nein.

## Data Structures

- `krk_core::heimordner::Sonderdatei::gilt_ueberall(self) -> bool`, `const`, vollständiges `match`.
- `krk_core::heimordner::eintragsdatei(pfad: &Path, heim: Option<&Heimordner>) -> Option<Sonderdatei>`, `#[must_use]`, ohne Systemaufruf.

Keine neue Aufzählung, kein neuer Wert in `Dateityp`, `Editorform`, `Eintragsart`, `Wirkungsbereich` oder `Kommando`, keine neue Ablagedatei.

## API Changes

Allein die zwei Kernfunktionen oben. `Dateityp::von_pfad` behält seine Signatur. Ändert Schritt 3 den Rumpf von `dateiverweise_auf_ablage_schreiben`, bleibt die Signatur gleich.

## Testing Strategy

- Kern: Namens- und Ortsfälle von `eintragsdatei`, `gilt_ueberall`, die erweiterte Systemaufrufprobe (Schritt 1).
- Oberfläche: `von_pfad`, `editorform` und `eintragsart_der_datei` für eine `tasks.txt` anderswo, Vorschau mit Kästchen anderswo. Die drei Proben der alten Regel werden umgestellt, nicht gelöscht (Schritt 2).
- Zwischenablage: Sortenprobe an der einen Probenablage, Datei und Ordner (Schritt 3).
- Jeder Schritt endet mit `make check` (Bau, Proben, clippy, fmt, doc).
- Am Bündel und nicht automatisierbar: Finder und Mail (siehe „Where this work stops“).

## Risks & Mitigations

| Risk | Mitigation |
|------|------------|
| Eine fremde `tasks.txt` in einem anderen Format (etwa eine Projektliste ohne `- [ ]`) erscheint als leere Aufgabentabelle | Die Tabelle zeigt allein Aufgabenzeilen und lässt fremde Zeilen Byte für Byte stehen (`eintraege.rs`, Vorspann und fremde Zeilen). Die Rohansicht zeigt den Text unverändert, und gesichert wird nur, was der Nutzer ändert. `HowTo.md` sagt es. |
| Eine Stelle fragt `Heimordner::sonderdatei` für Aufgaben und weicht nun von `Dateityp` ab | Erhoben: die direkten Frager sind `merkbare_editordatei` (nur Geheimnisse), `gehaltene_notizdatei` (Sperre von „Ort wählen…“, bleibt bewusst ortsgebunden) und das Neuladen beim Ortswechsel (lädt höchstens unnötig neu). Keine hängt an der Darstellung von `tasks.txt`. |
| Proben der alten Regel werden umgedeutet statt bewusst umgestellt | Schritt 2 nennt sie mit Namen als erwartete Röte; jede andere Röte ist ein Halt. |
| Die Probenablage leitet `NSFilenamesPboardType` anders ab als die allgemeine Zwischenablage | Beide gehen über denselben Ablageserver; die Messung der Runde 22 an ihm ist die Gegenprobe. Weicht (d) ab, schreibt Schritt 3 die Sorte selbst, und das ist für beide Ablagen richtig. |
| Mail nimmt die Sorten trotz Finder-Gleichheit nicht an | Am Code nicht entscheidbar; der Lauf des Nutzers in „Where this work stops“. Fällt er rot aus, ist das ein neuer Befund mit Messung (Sortenliste nach Finder-`cmd+c` gegen die nach KRK-`cmd+c`) und keine Vermutung in diesem Plan. |
| `CLAUDE.md` nennt `Eintragsdatei` „Eintragsdatei des Notizordners“ | Bleibt in diesem Plan unberührt; der nächste Kuratorlauf zieht die Wendung nach. Für den Bau ist sie folgenlos. |
| Die Auslieferung bricht an `stand_pruefen` ab, weil Werkbankdateien uncommittet sind | Schritt 5 verlangt den Commit vor dem Lauf. |

## Open Questions

- [ ] Nimmt Mail auf dem Mac des Nutzers die mit `cmd+c` in KRK abgelegten Dateien und Ordner als Anhang an? Das ist Nutzerarbeit am Bündel und keine Vorbedingung der Auslieferung.
- [ ] Soll eine `Tasks.txt` (andere Schreibung) ebenfalls als Aufgabenliste gelten? Der Plan sagt nein, mit dem Grund aus dem Approach. Ein Wunsch des Nutzers kehrt das an einer Stelle um, im Vergleich in `heimordner::eintragsdatei`.
