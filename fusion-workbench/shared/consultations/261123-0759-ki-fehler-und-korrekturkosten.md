# Consultation: Fehler, Fehlentscheidungen und Fehleinschätzungen der KI und was ihre Korrektur gekostet hat

**Date:** 2026-11-23 07:59
**Status:** Complete
**Requested by:** Kai Stalmann, im Chat: „Which errors, wrong decisions, inaccuracies and misjudgements did AI make between 2026-05-04 and 2026-11-22, and what did each correction cost? Check git, entire workspace plus archive."

## Question

Welche Fehler, Fehlentscheidungen, Ungenauigkeiten und Fehleinschätzungen hat die KI zwischen dem 2026-05-04 und dem 2026-11-22 in diesem Projekt gemacht, und was hat jede Korrektur gekostet?

## Context

**Der Zeitraum deckt die ganze Projektgeschichte.** Der erste Commit ist `c0682ff1` vom 2026-08-02, der letzte `938b6975` vom 2026-11-19; das Ereignisprotokoll beginnt am 2026-08-01. Vor August liegt nichts.

**Jede Zeile im Baum stammt von einem Agenten.** Die Frage nach den Fehlern der KI ist deshalb die Frage nach allen dokumentierten Fehlern des Projekts. Drei Quellen tragen sie:

| Quelle | Bestand | Erhoben mit |
|---|---|---|
| Defektdatensätze in Werkbank und Archiv | 1278 Dateien, nach Abzug der Kopien unter `archive/migrations/` 1165 verschiedene | `find fusion-workbench -path '*/issues/*' -name '*.md'`, entdoppelt über Zeitstempel und Titel |
| git | 1457 Commits ohne Merge, davon 197 vom Typ `fix` | `git log --no-merges --numstat` |
| Ereignisprotokoll | 5009 Zeilen in `fusion-workbench/orchestrator-events.jsonl` | `jq` über das Feld `event` |

Von den 1165 Defekten stehen 1045 auf geschlossen, 116 auf offen, einer in Arbeit und drei auf zurückgestellt.

**Kosten in Geld, Tokens oder Arbeitszeit sind nicht aufgezeichnet.** Das Ereignisprotokoll führt keine Token- oder Preisfelder (seine Schlüssel sind `ts`, `event`, `detail`, `task`, `agent` und Größenangaben in Bytes), und kein Commit trägt eine Dauer. Wir messen deshalb an vier Ersatzgrößen, die der Baum hergibt:

- geänderte Zeilen (hinzugefügt plus entfernt) in Code und Proben je Korrektur-Commit,
- die Zahl der Commits, die einen Defekt beim Namen nennen,
- die Tage zwischen der Anlage des Defekts und dem letzten dieser Commits,
- Folgekosten, die ein Datensatz ausdrücklich nennt (eine verdrängte Runde, eine verlorene Datei, eine Nachlieferung).

**Die Zuordnung je Defekt hat drei Grenzen, die jede Zahl im Register betreffen.**

1. Ein Defekt gilt als einem Commit zugeordnet, wenn die Commit-Nachricht seine Kennung `JJMMTT-HHMM` nennt und der Commit vom Typ `fix`, `refactor`, `test`, `perf` oder `docs` ist. So lassen sich 505 der 1165 Defekte zuordnen. Die übrigen 660 sind entweder ohne Nennung behoben, offen oder durch Umformulieren eines Plans erledigt.
2. 1165 Defekte teilen sich 733 Kennungen, weil eine Durchsicht mehrere Befunde in derselben Minute anlegt. Die Zeilen eines Commits sind gleichmäßig auf alle Defekte verteilt, deren Kennung er nennt. Das Register nennt damit einen Anteil und kein Einzelmaß.
3. Die Klasse eines Defekts ist eine Stichwortzuordnung an seinem Titel. Gelesen haben wir rund 650 der 1165 Titel (August bis zum 14., dann September bis November vollständig); die Zuordnung der übrigen ist nicht einzeln geprüft.

Das Register mit einer Zeile je Defekt steht in `261123-0759-ki-fehler-und-korrekturkosten-register.md` neben dieser Datei.

## Analysis

### Die Gesamtrechnung

**Rund ein Fünftel aller Code-Änderungen des Projekts waren Korrekturen.** Die 197 `fix`-Commits ändern 72 393 Zeilen in Code und Proben; alle 1457 Commits zusammen ändern 382 317. Das sind 19 Prozent der Zeilen in 14 Prozent der Commits. Die 358 `feat`-Commits tragen 273 560 Zeilen.

| Monat | `fix`-Commits | geänderte Zeilen darin | alle Commits | geänderte Zeilen aller |
|---|---|---|---|---|
| August | 97 | 29 863 | 814 | 185 606 |
| September | 38 | 17 606 | 282 | 75 692 |
| Oktober | 36 | 16 804 | 230 | 93 806 |
| November | 26 | 8 120 | 131 | 27 213 |

Zwei Dinge fehlen in dieser Rechnung. Korrekturen, die als `docs`, `refactor` oder `test` eingetragen sind, zählen nicht mit (allein das Paket `261101-1320-appkit-proben-laufen-auf-dem-hauptfaden` trägt zwei `test`-Commits mit 3 494 Zeilen). Und der Aufwand für das Finden fehlt ganz: das Ereignisprotokoll führt 102 abgeschlossene Durchsichten, 33 Abgleiche und 692 Zustandswechsel an Datensätzen, ohne dass sich einer davon in Zeilen ausdrücken ließe.

**Die meisten Korrekturen waren klein und schnell.** Von den 505 zugeordneten Defekten kosteten 88 keine Zeile in Code oder Proben (reine Text- oder Datensatzkorrektur), 68 höchstens 20 Zeilen, 178 zwischen 21 und 100, 157 zwischen 101 und 500 und 14 mehr als 500. Der Median zwischen Anlage und letztem nennenden Commit liegt bei 0,1 Tagen, das neunte Zehntel bei 13,2 Tagen.

### Die Fehler nach Art

| Klasse | Defekte | davon offen | zugeordnet | anteilige Zeilen Code und Proben |
|---|---|---|---|---|
| Verhalten des Programms falsch oder lückenhaft | 506 | 56 | 243 | 31 163 |
| Prosa widerspricht dem Baum (CLAUDE.md, README, HowTo, Kommentare, Modulköpfe) | 229 | 12 | 104 | 8 789 |
| Plan oder Spec falsch (Dateilisten, Abnahmekriterien, Widersprüche) | 185 | 12 | 54 | 3 203 |
| Probe prüft nicht, was sie behauptet | 130 | 11 | 62 | 7 092 |
| Werkbankführung (Verweise, Zustände, Protokolle) | 85 | 24 | 32 | 2 974 |
| Messung und Zeitzusagen | 30 | 2 | 10 | 1 159 |

Die Summe der zugeordneten Zeilen ist 54 380. Weitere 27 845 Zeilen stehen in 67 `fix`-Commits, die keinen Defektdatensatz nennen; das sind Sammelbehebungen und Meldungen des Nutzers, die ohne Datensatz behoben wurden.

**Ungenauigkeit ist die häufigste Fehlerart, und sie ist billig je Stück und teuer in der Summe.** Ein typischer Befund lautet „CLAUDE.md nennt für Kommando 68 Varianten, der Baum trägt 75" (`260812-2253`). 45 Defekte tragen `claude-md` im Titel. `CLAUDE.md` ist eine Datei mit 170 Zeilen; 83 Commits haben sie angefasst und dabei 665 Zeilen hinzugefügt und 495 entfernt (`git log --numstat -- CLAUDE.md`). Die Datei ist also mehrfach vollständig umgeschrieben worden, überwiegend um Zahlen nachzuziehen. Die Gegenmaßnahme steht heute in der Datei selbst: sie nennt statt einer Zahl das Kommando, das zählt.

### Die teuersten Fehleinschätzungen

**1. Das Löschen in den Papierkorb lief ohne Rückfrage, und die Schwere war unterschätzt.** Der Nutzer meldete den Defekt am 260816-2144; der Datensatz stufte ihn als mittel ein. Elf Stunden später verschwand `fusion-workbench/shared/` aus dem Arbeitsbaum. Die Untersuchung `260817-0419-verlust-des-speichers-shared.md` misst, dass KRK selbst um 03:44:31 einen Eintrag in den Papierkorb geräumt hat (Zeile 89), und erschließt, dass dieser Eintrag `shared` war (Zeile 98, dort als `inference:` ausgewiesen). Kosten:

- 183 Dateien aus git zurückgeholt, eine unverfolgte Datei verloren (Ereignis `revert`, 2026-08-17T02:02:57).
- Eine ganze Runde, `260817-0833-jeder-loeschweg-mit-rueckfrage-und-nur-noch-papierkorb`: 11 `feat`-Commits mit 6 217 Zeilen, 2 `fix`-Commits mit 815 Zeilen, 24 `docs`-Commits.
- Die laufende Runde zum Befehlslauf mit Makros wurde dafür am 260817-0451 zurückgestellt (`CLAUDE.md`, Abschnitt über zurückgestellte Runden, Commit `b8e198e`) und ist bis heute nicht wieder aufgenommen.

**2. Dateisystemfragen liefen auf dem Hauptfaden.** Die Annahme, ein `metadata` oder `canonicalize` kehre sofort zurück, hält auf einem Netz- oder Cloudlaufwerk nicht; ein hängendes Laufwerk hält dann die Oberfläche an. Der Nutzer meldete die Folge als langsame Navigation auf Google Drive (`261025-1109-warum-die-navigation-auf-google-drive-zuweilen-langsam-ist.md`). Die Korrektur zog sich über vier Pakete:

| Paket | Commits, die es nennen | geänderte Zeilen |
|---|---|---|
| `261102-1304-dateisystemfragen-vom-hauptfaden-nehmen` | 16 `fix`, 2 `refactor`, 1 `feat`, 1 `test` | 5 530 + 525 + 849 + 745 |
| `261101-1320-appkit-proben-laufen-auf-dem-hauptfaden` | 2 `test`, 1 `fix` | 3 494 + 96 |
| `261025-1435-vorschau-laedt-cloud-dateien-verzoegert-einzeln-und-abbrechbar` | 4 `feat`, 2 `fix` | 1 717 + 798 |
| `261026-1159-git-markenspalte-laedt-keine-cloud-dateien-herunter` | 1 `fix`, 1 `feat` | 850 + 98 |

Das sind rund 14 700 Zeilen zwischen dem 261025 und dem 261106. Abgeschlossen ist die Korrektur nicht: der Defekt `261111-0852` (Anlegen und Umbenennen im lokalen Ordner stellen ihren Systemaufruf auf dem Hauptfaden) steht offen.

**3. Das Paket für Ordner auf einem Server und für Archive kam mit Wegen an, die Daten zerstören konnten.** Zwischen dem 261016 und dem 261019 stehen 23 `feat`-Commits mit 48 786 Zeilen und 16 `fix`-Commits mit 11 180 Zeilen, also knapp ein Viertel Nacharbeit im selben Viertagesfenster. Die Defekttitel vom 261017 nennen unter anderem „Verschieben mit Überschreiben löscht die einzige Kopie, wenn Quelle und Ziel …", „Überschreiben zerstört die Quelle, wenn Ziel und Quelle auf dem Server überlappen" und „Pfeil links im Dateifenster beendet KRK mit RefCell already borrowed". Im selben Fenster liegen die Auslieferungen `v3.5.0` (261017 09:53), `v3.5.1` (15:43) und `v3.6.0` (23:36). `inference:` Ein Teil dieser Wege war damit ausgeliefert, bevor er behoben war; je Defekt haben wir das nicht nachgeprüft.

**4. Pläne trugen Zusagen, die der Bau widerlegte.** 185 Defekte betreffen Plan oder Spec: Dateilisten, die nötige Dateien nicht nennen, Abnahmekriterien, die nicht aufgehen können (`260802-1810`, ein `grep` über `unsafe`), Schritte, die sich nicht einzeln übersetzen lassen. Das Ereignisprotokoll führt 12 `task_error` und 6 `task_blocked`; belegte Fälle sind der Ringschluss zwischen den Schritten S13 und S14 (2026-08-08), 51 rote Proben mit dem Vermerk „Plan-Zusage widerlegt" (2026-08-18) und vier rote Abnahmeläufe in der Lokalisierungsrunde am 2026-10-01, je mit einem `bugfix_success` innerhalb von fünf bis acht Minuten.

**5. Proben behaupteten mehr, als sie prüften.** 130 Defekte, zum Beispiel „Die Prüfungen bestätigen die AppKit-Bitwerte gegen sich selbst" (`260803-1536`) und „Drei Proben des Pakets behaupten mehr als sie prüfen" (`261016`). Die teuerste Folge: bis zum 260905 brach `cargo doc` mit 157 Warnungen ab, während `make check` grün durchlief (`CLAUDE.md`, Abschnitt Bauen und prüfen). Die Räumung kostete zwei `fix`-Commits mit 749 und 74 Zeilen am 260906.

**6. Schleifen, die mehr Defekte erzeugten, als sie schlossen.** Der Schutzschalter hat viermal ausgelöst. Zweimal wegen negativer Bilanz: am 2026-08-10 (in zwei Durchgängen 12 neue Defekte gegen 5 gelöste Aufgaben und 7 gegen 2) und am 2026-08-24 (5 angelegt gegen 1 geschlossen, dann 8 gegen 0). Zweimal wegen der erreichten Höchstzahl an Durchgängen. Die Nacharbeit dieser Phase steht in den Sammelbehebungen vom 260905 bis 260908: fünf `fix`-Commits über 17, 23, 12 und 62 Befunde mit zusammen 4 791 Zeilen.

### Fehlentscheidungen im engeren Sinn

Zehn Entscheidungsdatensätze tragen den Stand überholt (neun mit dem Buchstaben `_s_` im Namen, einer in der Steuerdatei). Nicht jeder davon ist ein Fehler der KI: mehrere sind vom Nutzer neu entschieden worden, nachdem er das Gebaute gesehen hatte. Belegt als Korrektur einer KI-Einschätzung sind diese:

| Entscheidung | Was falsch war | Kosten |
|---|---|---|
| Zeitzusage L9 (`260806-0014_*_l9-verfehlt-den-anteil-auch-auf-dem-ruhigen-geraet.md`) | Die Zusage wurde zweimal aus je einem einzelnen Messlauf gesenkt und musste beide Male nachgezogen werden (`CLAUDE.md`, Absatz „Die Zahl bleibt vorerst bei 65") | 8 Commits mit 773 Zeilen nennen L9; die Frage ist zurückgestellt und offen |
| Zeitzusage L1 mit 16 ms | Am Bildrand verfehlt; der Nutzer passte am 2026-08-03 das Abnahmemaß an statt die Technik zu wechseln | Datensatz `260803-1755_*_l1-verfehlt-die-16-ms-zusage-am-bildrand.md` |
| Eigene Deklaration der Artefaktsprache | Am 260819 zurückgenommen (`6be1e81d`) | Die bis dahin englisch geschriebenen Defektdatensätze bleiben als Bestand stehen |
| Zeilenenden einer CSV beim Sichern (`261018-0822-…`) | Überholt einen Tag nach der Antwort | `fix(trenntext)` vom 261019 mit 1 274 Zeilen |
| Wer die Versionszahl vergibt | `CLAUDE.md` behauptete bis zum 260918 eine Regel, die kein Entscheid trug (`CLAUDE.md`, Abschnitt Bauen und prüfen) | Entscheid `260918-0842`, Textkorrektur |
| Einfärbung der Syntax | 0,3 MB/s, hing beim Tippen in großen Dateien nach (`260810`) | Umbau auf Fortrechnen des vorigen Durchgangs (`3596e16`); die Geschwindigkeit ist auf dem Referenzgerät weiterhin ungemessen |

### Sicherheits- und Absturzbefunde

- **Drei Wege schrieben Geheimnisse im Klartext**, alle am 260926: eine Textmarke in `secrets.txt` schrieb eine Klartextzeile in die Lesezeichendatei, das Tastenprotokoll schrieb jede Eingabe in die Datei und ins PIN-Blatt mit, und eine dritte Schreibweise des Heimordners umging den Schutz. Behoben am selben Vormittag (`3c6905b5`, `e22c255a`, `ffd0d7f8`, zusammen 785 Zeilen) und damit vor der Auslieferung `v2.0.0` um 18:59.
- **Zwei Abstürze**: ein Stapelüberlauf, weil die PDF-Ansicht ihr eigener Delegierter war (gefunden im Abnahmelauf am 2026-08-28, behoben in `8a8e638`), und der Abbruch mit „RefCell already borrowed" bei Pfeil links (261017).
- **Das atomare Schreiben weitete die Rechte einer Datei von 600 auf 644** und verlor Besitzer und Zugriffslisten (`260904`, `260905`).

### Fehler im Arbeitsablauf

- Der erste Bericht zum Lesezeichenverlust vom 260820 stand nur im Rückgabetext und nicht auf der Platte; er musste nachträglich niedergeschrieben werden (`260820-2242-lesezeichenverlust-nach-installation.md`, Kopfnotiz). Der Verlust selbst ist nach dieser Untersuchung **kein** Fehler von KRK: am Baum gibt es genau einen Schreiber für `bookmarks.toml`.
- Das Ereignisprotokoll führt 23 `state_drift`-Meldungen, in denen der geführte Stand vom belegten abwich.
- Sechs Sitzungsprotokolle trugen einen Zeitstempel aus der Zukunft (`260812`), und in drei Durchgängen wurden keine Aufgabenereignisse geschrieben (`260810`).

### Was sich im Verlauf geändert hat

**Die Zahl der Defekte fällt nach dem August stark, die Schwere steigt.** 936 der 1165 Defekte stammen aus dem August, 91 aus dem September, 104 aus dem Oktober und 34 aus dem November. Der August war geprägt von Zählfehlern in Prosa und Plänen. Die Defekte ab Oktober betreffen überwiegend Verhalten unter Bedingungen, die kein Agent herstellen kann: ein hängendes Netzlaufwerk, ein Cloudlaufwerk mit Platzhalterdateien, ein Server, der die Verbindung verliert. `inference:` Die Durchsichten finden, was sich am Quelltext lesen lässt; was erst am laufenden Programm auf einem fremden Laufwerk sichtbar wird, meldet der Nutzer. Dazu passt, dass die drei letzten Behebungen vor `v5.0.0` (Sortierrichtung, Klick auf ein gewähltes Lesezeichen, Sortierung je Ordner) ohne Defektdatensatz auf Meldung des Nutzers entstanden sind.

## Recommendations

1. **Wir empfehlen, die Korrekturkosten künftig messbar zu machen, bevor die Frage wieder gestellt wird.** Heute gibt es keine Aufzeichnung von Dauer oder Tokens je Aufgabe. Eine Dauer je `task_start` und `task_done` lässt sich aus dem vorhandenen Protokoll bereits rechnen; für Tokens bräuchte es ein neues Feld. Das ist eine Frage an fusion und nicht an dieses Projekt.
2. **Der offene Rest der Hauptfaden-Korrektur gehört vor jede neue Funktion**, die Dateien anlegt oder umbenennt: Defekt `261111-0852`, für den Code-Agenten.
3. **Ein Paket, das Dateien löscht, verschiebt oder überschreibt, sollte seine Durchsicht vor der Auslieferung abschließen und nicht daneben.** Am 261017 liefen drei Auslieferungen im selben Fenster wie die Befunde über zerstörende Wege.
4. **Die Schwere eines Defekts an einem zerstörenden Weg sollte nach dem größten erreichbaren Schaden bemessen werden** und nicht nach dem wahrscheinlichen. Der Vorfall vom 260817 ist der Beleg.
5. **Die zurückgestellte Frage zu L9 bleibt ohne weitere Messläufe der Sache nach entschieden.** `CLAUDE.md` sagt das selbst; ein Abnahmelauf verlangt KRK im Vordergrund und ist Nutzerarbeit.

## Open Questions

- [ ] Sind von den Defekten des 261017 an zerstörenden Wegen einzelne in `v3.5.0` bis `v3.6.0` ausgeliefert worden? Entscheidbar je Defekt über `git tag --contains <fix-commit>`; nicht gefahren.
- [ ] 31 der 71 Versionstags tragen eine Patch-Stufe ungleich null. Ob jede davon eine Fehlerbehebung war, hängt an der Stufenregel in `README.md` unter `### Versionsstufen`; nicht gegen die einzelnen Auslieferungen geprüft.
- [ ] Die Klassenzuordnung der rund 515 nicht gelesenen Titel aus dem August ist ungeprüft.
- [ ] 116 Defekte stehen offen, 24 davon in der Werkbankführung. Ob sie noch zutreffen, hat diese Erhebung nicht geprüft.

## Sources

- `git log --no-merges --numstat` über den ganzen Verlauf, `git tag -l --sort=creatordate`, `git log --numstat -- CLAUDE.md`
- `fusion-workbench/orchestrator-events.jsonl` (Ereignisse `circuit_breaker`, `task_error`, `task_blocked`, `revert`, `bugfix_success`, `user_gate`, `state_drift`)
- Alle Defektdatensätze unter `fusion-workbench/shared/issues/`, `fusion-workbench/work-packages/*/issues/` und `fusion-workbench/archive/`; Zustände aus `fusion-record` (`{"op":"list"}`) und für archivierte Datensätze aus dem Buchstaben im Dateinamen
- `260817-0419-verlust-des-speichers-shared.md`, `260820-2242-lesezeichenverlust-nach-installation.md`, `261025-1109-warum-die-navigation-auf-google-drive-zuweilen-langsam-ist.md` (Analysen im gemeinsamen Speicher)
- `fusion-workbench/work-packages/*/package.json` für Stand und Ausgang der Pakete
- `CLAUDE.md` für die Absätze zu L9, zur Versionszahl und zu `cargo doc`; diese drei Aussagen sind aus der Datei übernommen und nicht eigens am Code nachgemessen
- Begleitdatei `261123-0759-ki-fehler-und-korrekturkosten-register.md` mit einer Zeile je Defekt
