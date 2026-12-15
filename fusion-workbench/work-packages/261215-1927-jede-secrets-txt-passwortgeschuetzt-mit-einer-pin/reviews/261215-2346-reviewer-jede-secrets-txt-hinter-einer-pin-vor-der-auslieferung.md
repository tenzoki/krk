# Prüfung vor der Auslieferung: jede `secrets.txt` hinter einer gemeinsamen PIN

**Filed by:** reviewer, Kai Stalmann <ks@qantr.com>
**Reviewed-range:** `b757ee69..3983924e`
**Not-opened:** none

## Summary

Kein Befund hält die Auslieferung auf. Ich habe keine Folge von Ereignissen gefunden, nach der eine `secrets.txt` weder mit der alten noch mit der neuen PIN öffnet oder ein ungesicherter Stand verloren geht. Vier Befunde mit Folge für den Nutzer sind als Datensatz angelegt; einer davon, eine falsche Meldung nach „PIN ändern“, ist neu und trifft jeden ohne angelegten Notizordner.

**Was diese Aussage trägt.** Gelesen ist jede der 51 Dateien außerhalb der Werkbank, der Betriebscode ganz oder als Unterschied. Nicht Zeile für Zeile gelesen sind die Testmodule in `geheimnisgang.rs`, `tresorweg.rs` und `editormodell.rs` sowie Teile von `tests/heimordner.rs`; von ihnen kenne ich Namen und Ergebnis. Gelaufen sind an einer Kopie des Stands `3983924e` die 140 Proben dieser Module samt `pinumstellung.rs` und die vier Prüfziele `ablage`, `heimordner`, `verzeichnis` und `leseprofil` von `krk-core`, alle ohne Fehlschlag, dazu drei eigene Nachstellungen. KRK selbst lief nicht. `make check` habe ich nicht gefahren.

## Totals

| Schwere | Zahl | vor der Auslieferung |
|---|---|---|
| Kritisch | 0 | |
| Hoch | 0 | |
| Mittel | 1 | nein |
| Niedrig | 3 | nein |

Dazu kommen Beobachtungen ohne eigenen Datensatz, unten aufgeführt.

## Findings by theme

### Was „PIN ändern“ dem Nutzer sagt

**M1, mittel, nachgestellt.** Ohne angelegten Notizordner meldet jedes „PIN ändern“ dessen `secrets.txt` als nicht umgestellt, obwohl es sie nie gab. `Pinumstellung::neu` nimmt den Ort immer auf (`crates/krk-ui/src/pinumstellung.rs:193-199`), `Umschluss::bauen` hält den fehlenden Ordner für ein fehlendes Laufwerk (`crates/krk-ui/src/tresorweg.rs:871-873`), während `geheimnis_im_ordner` denselben Zustand als „fehlt“ erkennt (`:540-543`). Datensatz: `261215-2345-pin-aendern-meldet-ohne-angelegten-notizordner-jedes-mal-eine-nicht-umgestellte-datei-die-es-nie-gab.md`.

**N1, niedrig, nachgestellt.** Eine inzwischen unverschlüsselte `secrets.txt` an einem bekannten Ort heißt im Blatt „Kopf beschädigt“, und das Blatt kündigt eine Frage nach der PIN an, die nicht kommt (`crates/krk-ui/src/tresorweg.rs:976-1001`). Die Datei bleibt bytegleich. Datensatz: `261215-2345-pin-aendern-nennt-eine-unverschluesselte-secrets-txt-beschaedigt-und-kuendigt-eine-falsche-frage-an.md`.

### Gleichheit am Pfadtext

**N2, niedrig, zum Teil vermutet.** Aufteilung und Sperre erkennen dieselbe Datei unter zwei Schreibweisen nicht. Nachgestellt ist der gutartige Fall: beide Orte liegen in einer Gruppe und laufen nacheinander. Vermutet ist der schädliche: zwei Fäden teilen sich `secrets.txt.neu`, und ein Absturz im selben Augenblick lässt eine unvollständige Datei stehen. Dafür braucht es eine doppelt eingehängte Freigabe oder ein `f4` über die zweite Schreibweise mitten in der Umstellung. Datensatz: `261215-2345-pin-aendern-erkennt-eine-datei-unter-zwei-schreibweisen-ihres-pfads-nicht-als-dieselbe.md`.

### Eingaben bei „Verbinden…“

**N3, niedrig, gelesen, schon vor diesem Bereich so.** Scheitert das Schreiben oder läuft ein anderer Gang, fallen alle Felder samt Passwort (`crates/krk-ui/src/appkit/anwendung.rs:11767-11779` und `anhaengen_einziehen`, Zweig `Gescheitert`). Datensatz: `261215-2345-verbinden-verliert-alle-eingaben-wenn-das-schreiben-scheitert-oder-ein-anderer-gang-laeuft.md`.

### Beobachtungen ohne eigenen Datensatz

- **Alte `.secrets.txt`.** „PIN ändern“ stellt sie nicht um und nennt sie nicht. `HowTo.md` sagt es und verlangt einmal `f2`. Danach öffnet die Datei mit ihrer bisherigen PIN; gibt der Nutzer diese zuerst ein, wird sie wieder die gemeinsame, wie für jede Datei des Notizordners beschrieben. Kein Verlust.
- **Regeldatei.** `.claude/rules/coding-was-man-nicht-sieht.md:70` sagt, der `Editorbereich` bekomme den Schlüsselmerker zum Lesen. Seit diesem Bereich bekommt er ihn nicht mehr; der Satz gehört beim nächsten Kuratieren heraus.
- **Umstellen trennt weitere Namen derselben Datei.** Beim Verschlüsseln sagt das Blatt es dazu, bei „PIN ändern“ nicht: unter dem zweiten Namen liegt der Inhalt danach weiter unter der alten PIN. Das folgt aus dem Ersetzen durch `rename`.
- **Besitzer, Zugriffslisten und erweiterte Attribute** gehen bei jedem Ersetzen verloren. Bekannt: `260905-0406_*_das-atomare-schreiben-verliert-besitzer-attribute-und-zugriffslisten-der-ersetzten-datei.md`. Dieses Paket vergrößert die Zahl der betroffenen Dateien.
- **Eine fremde Datei namens `secrets.txt.neu`** neben einer `secrets.txt` wird ohne Frage entfernt (`crates/krk-core/src/ablage/atomar.rs:286`). Auch das ist älterer Bestand.
- **Die gehaltene Datei** liest und schreibt „PIN ändern“ auf dem Hauptfaden; auf einer hängenden Freigabe steht die Oberfläche so lange. Älterer Bestand.

### Was ich gegen die sechs Gewichte geprüft und für richtig befunden habe

1. **Datenverlust und Aussperren.** Reihenfolge Register, gehaltene Datei, übrige Dateien; die Rücknahme greift allein am eigenen Prüfstück. Vor dem `rename` steht die Gegenprobe im Speicher und der Vergleich von Stempel und Inhalt. Verknüpfungen werden aufgelöst, die Dateirechte vor dem Inhalt übertragen. Ein gescheitertes Schreiben lässt die alte Datei stehen.
2. **Nebenläufigkeit.** Ein Lauf aus der Zeit vor dem Wechsel bringt seinen Schlüssel nirgends mehr hin (`gang_angehalten`). Ein abgebrochener Arbeitsfaden löst seine Sperre. Eine zweite Instanz mit veraltetem Schlüssel wird vor dem Wechsel abgewiesen. Antwortet ein Laufwerk nie, bleibt „PIN ändern“ bis zum Neustart gesperrt; das ist beschrieben.
3. **Klartext und Schlüssel.** Vorschau, Archiveintrag, Inhaltsfilter, Leseprofile und Sitzung fragen den Namen vor dem Lesen. `Debug` und die Meldungen zu `protected.toml` zeigen weder Prüfstück noch Inhalt. Die Nachbardatei trägt allein Chiffrat.
4. **Kryptografie.** XChaCha20-Poly1305 mit 24 zufälligen Bytes Nonce je Schreiben, Argon2id, der ganze Kopf als gebundene Daten, Grenzen für die Parameter vor jeder Ableitung. Gemeinsames Salz für alle Dateien ist die Folge des einen Schlüssels und bei zufälliger Nonce unbedenklich. Vier Ziffern bleiben an jeder Kopie durchprobierbar, und `HowTo.md` sagt es.
5. **Bestand aus 5.2.1.** Ohne Prüfstück ist die Datei im Notizordner der Maßstab: sie öffnet mit der bisherigen PIN, bleibt unverändert, und ihr Schlüssel wird der gemeinsame.
6. **Anleitung und Regeldatei.** Die geprüften Aussagen stimmen mit dem Code überein, bis auf den Satz zum Schlüsselmerker. Die drei Sprachtabellen sagen dasselbe.

## Cross-cutting observations

M1 und N1 haben dieselbe Gestalt: `Umschluss` fasst Zustände zusammen, die der Öffnungsweg unterscheidet, und das Blatt setzt unter alle denselben Satz. Ein eigener Grund je Zustand, aus derselben Quelle wie `geheimnis_im_ordner` und `Dateilage`, behebt beide.

N2 und die entfernte fremde `secrets.txt.neu` hängen beide am festen Namen der Nachbardatei.

## Recommended sequencing

Vor der Auslieferung ist nichts nötig. M1 ist klein und träfe neue Nutzer bei ihrer ersten Änderung der PIN; wer ohnehin noch einmal baut, nimmt es mit N1 zusammen mit. N2 und N3 können in eine spätere Runde.

Offen bleibt, was nur am laufenden Programm zu sehen ist: die Blätter, der Fokus und die Reihenfolge der Meldungen am Bildschirm.
