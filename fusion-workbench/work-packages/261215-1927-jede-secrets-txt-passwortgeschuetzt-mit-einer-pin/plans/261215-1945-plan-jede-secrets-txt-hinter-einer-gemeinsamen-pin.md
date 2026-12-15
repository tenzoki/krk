# Implementation Plan: Jede `secrets.txt` hinter einer gemeinsamen PIN

**Date:** 2026-12-15
**Spec:** none — geplant aus dem Paketdatensatz `261215-1927-jede-secrets-txt-passwortgeschuetzt-mit-einer-pin.md` und seinen zwei beantworteten Entscheidungen
**Decidability:** Die tragende Frage lautet „Ist diese PIN die gemeinsame?“. Aus der geöffneten Datei allein ist sie nicht entscheidbar, und an der Datei im Notizordner auch nicht, sobald diese fehlt, leer oder nicht erreichbar ist. Der Mechanismus wechselt deshalb: KRK hält in seiner Ablage ein Prüfstück, das mit dem gemeinsamen Schlüssel verschlossen ist. Daran ist die Frage immer entscheidbar, sobald einmal eine PIN festgelegt oder an der Notizordnerdatei geprüft ist.

## Directive

Eine Datei namens `secrets.txt` öffnet KRK in jedem Ordner allein hinter der PIN und sichert sie allein verschlüsselt. Für alle gilt dieselbe PIN, und ein Ändern stellt alle Dateien um, deren Ort KRK kennt. Wortlaut und Nutzerantworten stehen im Paketdatensatz und werden hier nicht wiederholt.

## Current State

Geprüft am Stand `b2ec17de`.

- **Erkennung.** `Heimordner::sonderdatei` vergleicht Pfadtext, `sonderdatei_genau` fragt für den Namen `secrets.txt` zusätzlich Gerät und Inode. Beide sagen außerhalb des Notizordners nein. `Editorbereich::datei_oeffnen` ruft die genaue Form auf dem Hauptfaden.
- **Verschlüsselung.** Der Kopf jeder Datei trägt Salz und Parameter. `neuer_schluessel` zieht je Festlegung ein neues Salz. Der `Schluesselmerker` hält einen abgeleiteten Schlüssel, und zu einem anderen Salz passt er nie.
- **Klartext im Notizordner ist heute eine Sackgasse.** Eine nicht leere `secrets.txt` ohne Kopf führt auf das PIN-Blatt und danach auf „Der Kopf der Datei ist beschädigt: die Kennung am Anfang fehlt“. Die Vorschau zeigt auch dafür den Hinweis „Diese Datei ist verschlüsselt“. Beides ändert dieser Plan.
- **PIN ändern.** `Pinwechsel` leitet auf dem Faden `krk-pin` ab, `pinwechsel_einziehen` schlüsselt die eine gehaltene Datei auf dem Hauptfaden um.
- **Inhaltsfilter.** Flach nimmt `zeilengrund_von` die Datei im Notizordner aus; die tiefe Suche liest jede `secrets.txt`. Beide Wege lesen über `datei_entscheiden` in `verzeichnis/durchlauf.rs`.
- **Zwei Leser fragen nach der Sonderdatei gar nicht:** `angelesener_text` der Leseprofile und `archiveintrag_laden` der Vorschau. Eine Klartext-`secrets.txt` erschiene dort mit ihrem Inhalt.

## Approach

**Ein gemeinsamer Schlüssel statt einer gemeinsamen PIN mit vielen Salzen.** Alle Dateien bekommen dasselbe Salz und dieselben Parameter wie das Prüfstück, also denselben abgeleiteten Schlüssel; die Nonce bleibt je Sicherung zufällig. Der eine Merker öffnet damit jede Datei ohne weitere Ableitung. Das Format ändert sich nicht: jede Datei trägt ihren ganzen Kopf und bleibt allein mit PIN und `README.md` entschlüsselbar.

```mermaid
flowchart TD
    UI[Anwendungsdelegierter] -->|unter_der_sperre| REG[ablage/geschuetzt.rs: protected.toml]
    UI --> ED[Editorbereich und Editormodell]
    UI --> VB[Verbindungsweg]
    ED --> TW[tresorweg.rs auf Arbeitsfaeden]
    VB --> TW
    TW --> GEM[heimordner/gemeinsam.rs: Bezug und Entscheidung]
    GEM --> TR[heimordner/tresor.rs]
    REG --> TR
    NAME[heimordner: Namensregel] --> ED
    NAME --> VS[Vorschau und Archiveintrag]
    NAME --> DL[Inhaltsdurchlauf]
    NAME --> LP[Leseprofile]
    NAME --> SI[Sitzung]
```

### Frage 1: eine PIN, ihre Bezugsgröße und fremde Dateien

Die Bezugsgröße ist das **Prüfstück**: ein leerer Text, über `tresor::verschliessen` mit dem gemeinsamen Schlüssel verschlossen. Der Datensatz `261215-1945-woran-prueft-krk-die-gemeinsame-pin-aller-secrets-txt.md` trägt die Wahl. Der Bezug wird bei jedem Öffnen so bestimmt; die Fälle sind disjunkt und vollständig:

| Prüfstück | `secrets.txt` im Notizordner | Bezug | Blatt |
|---|---|---|---|
| steht | beliebig | Prüfstück | PIN eingeben |
| fehlt | trägt die Kennung und einen gültigen Kopf | diese Datei; ihr Schlüssel wird der gemeinsame | PIN eingeben |
| fehlt | fehlt, ist leer oder ist Klartext | keiner | PIN festlegen, zweimal |
| fehlt | nicht erreichbar, nicht lesbar oder Kopf beschädigt | unbestimmt | Abweisung mit dem Grund |

„Fehlt“ gilt nur, wenn der Ordner über dem Notizordner steht und, bei einem Pfad unter `/Volumes` oder `/net`, auch dessen Laufwerk; sonst gilt „nicht erreichbar“. Ein Verweis ohne Ziel ist ebenfalls „nicht erreichbar“. Gilt gar kein Notizordner und auch kein Schutzort, zählt er als fehlend.

Nach der Eingabe entscheiden zwei Fragen, jede mit ja oder nein:

| PIN ist die gemeinsame | öffnet diese Datei | Folge |
|---|---|---|
| ja | ja | öffnen; trägt die Datei ein anderes Salz, gleich auf den gemeinsamen Schlüssel umstellen |
| ja | nein | nach der früheren PIN dieser Datei fragen, umstellen, öffnen |
| nein | ja | nach der gemeinsamen PIN fragen, umstellen, öffnen |
| nein | nein | „PIN falsch oder Datei verändert“, nichts geschrieben |

**Die Datei im Notizordner führt.** Öffnet sie mit der eingegebenen PIN, die nicht die gemeinsame ist, wird ihr Schlüssel der gemeinsame, und das Prüfstück wird ersetzt; die dritte Zeile gilt für sie also nicht. Das deckt den synchronisierten Notizordner, dessen PIN ein anderer Mac geändert hat, und folgt aus der Nutzerannahme, dass die PIN des Notizordners die gemeinsame ist.

Eine Datei von einem anderen Mac mit fremder PIN fällt in Zeile 2 oder 3. Abbrechen lässt sie unverändert und zu. Nach der Umstellung öffnet sie auf dem anderen Mac erst nach demselben Nachziehen.

**Merker.** Ein gemerkter Schlüssel gilt nur, wenn er das frisch gelesene Prüfstück öffnet; das kostet keine Ableitung. Sonst fällt er, etwa nach einer PIN-Änderung in einer zweiten Instanz oder nach dem Beiseitelegen der Registerdatei. Gilt er und öffnet die Datei nicht, folgt bei anderem Salz die Frage nach der früheren PIN und bei gleichem Salz „Datei verändert“. Er fällt dabei nicht, außer bei der Datei im Notizordner, für die die heutige Regel bleibt.

**Leere Dateien** bekommen den gemeinsamen Schlüssel: mit gültigem Merker ohne Blatt, sonst nach Eingabe der gemeinsamen PIN. Festgelegt wird allein in Zeile 3 der ersten Tabelle. Das Prüfstück entsteht mit der Festlegung und nicht erst mit dem ersten `cmd+s`. Den Ausweg nach einer vergessenen PIN trägt `261215-1946-wie-kommt-der-nutzer-nach-einer-vergessenen-pin-zu-einer-neuen.md`.

### Frage 2: Erkennung des Namens

Geschützt ist jede Datei, deren letzter Pfadteil ohne Rücksicht auf ASCII-Groß- und Kleinschreibung `secrets.txt` lautet. Das ist reiner Text ohne Systemaufruf und ersetzt auf dem Hauptfaden `sonderdatei_genau`. Gefaltet wird, weil `Secrets.txt` auf einem Volume ohne Unterscheidung dieselbe Datei ist; auf einem Volume mit Unterscheidung schützt die Regel eine Datei mehr. `tasks.txt` bleibt exakt. `.secrets.txt` ist nicht geschützt und wird weiter allein von F2 umbenannt.

- **Verknüpfung namens `secrets.txt`:** geschützt. Geschrieben wird an das aufgelöste Ziel, damit `rename` nicht die Verknüpfung ersetzt und am Ziel Klartext liegen lässt.
- **Verknüpfung mit anderem Namen auf eine `secrets.txt`:** nicht erkannt. Ist das Ziel verschlüsselt, ist es kein UTF-8 und öffnet nicht als Text; ist es Klartext, erscheint er. Das ist die benannte Grenze der Namensregel und steht in `HowTo.md`.
- **Harter Verweis unter anderem Namen:** das atomare Schreiben trennt ihn, und der alte Name behält den alten Inhalt. Beim Verschlüsseln von Klartext erhebt der Arbeitsfaden die Zahl der Verweise, und die Rückfrage sagt es.

### Frage 3: Klartext, Rückfrage, Verschlüsseln

Auf dem Faden der Plattenfrage liest KRK höchstens `KOPFLAENGE` Bytes: null Bytes heißt leer; `Kopf::lesen` mit `FalscheKennung` heißt Klartext; alles andere heißt Chiffrat, auch mit beschädigtem Kopf. Eine beschädigte Datei wird so nie ein zweites Mal verschlüsselt. Das gilt im Notizordner wie außerhalb.

```mermaid
stateDiagram-v2
    [*] --> Befund: F4 auf secrets.txt
    Befund --> Rueckfrage: Klartext
    Befund --> Schluessel: leer oder Chiffrat
    Rueckfrage --> Zu: Nein
    Rueckfrage --> Schluessel: Ja
    Schluessel --> Zu: abgebrochen oder abgewiesen
    Schluessel --> FruehereFrage: gemeinsam, Datei oeffnet nicht
    Schluessel --> GemeinsameFrage: oeffnet, aber nicht gemeinsam
    Schluessel --> Umstellen: Klartext oder fremdes Salz
    Schluessel --> Offen: gemeinsamer Schluessel oeffnet
    FruehereFrage --> Umstellen: richtig
    FruehereFrage --> Zu: falsch oder abgebrochen
    GemeinsameFrage --> Umstellen: richtig
    GemeinsameFrage --> Zu: falsch oder abgebrochen
    Umstellen --> Offen: geschrieben
    Umstellen --> Zu: gescheitert, Datei unveraendert
    Zu --> [*]
    Offen --> [*]
```

Das Verschlüsseln läuft auf einem Arbeitsfaden: Stempel nehmen, Bytes lesen, Größe und UTF-8 prüfen, im Speicher verschließen, zur Gegenprobe entschlüsseln und mit den gelesenen Bytes vergleichen, Stempel erneut prüfen, atomar schreiben. Verschlossen werden die gelesenen Bytes selbst und nicht die vereinheitlichte Sicherungsform, also bleibt der Inhalt Byte für Byte. Vor dem Umbenennen steht am Pfad der Klartext, danach das vollständige Chiffrat; ein Absturz lässt genau eines von beiden. Eine falsche PIN erreicht diesen Faden nicht, weil vorher das Prüfstück gefragt ist.

Ist die Datei zu groß oder kein UTF-8, bleibt sie zu und unverändert, mit einem Satz, der den Grund nennt. Den früheren Klartext in Sicherungen, Schnappschüssen und freien Plattenblöcken erreicht KRK nicht; `HowTo.md` sagt es. Die Vorschau zeigt vor wie nach dem Verschlüsseln keinen Inhalt, und ihr Satz behauptet nicht mehr, die Datei sei verschlüsselt.

### Frage 4: das Register

`protected.toml` im Ablageordner, siebter Wert `Datei::Geschuetzt`, trägt Prüfstück und Orte.

- **Schreiber:** allein der Anwendungsdelegierte, über `unter_der_sperre`, jedes Mal als Lesen, Ändern, Schreiben. Zwei Instanzen verlieren so keinen Eintrag des anderen. Arbeitsfäden liefern Ergebnisse und schreiben es nie. Beim Start wird es nicht gelesen.
- **Hinein:** ein Ort, sobald seine Datei mit dem gemeinsamen Schlüssel geöffnet oder geschrieben ist, als aufgelöster Pfad vom Arbeitsfaden, jeder einmal.
- **Heraus:** beim Ändern der PIN, wenn die Datei fehlt, ihr Ordner aber steht. Fehlt auch der Ordner, kann das Laufwerk ausgehängt sein, und der Ort bleibt.
- **Werkseinstellungen:** `Werkszustand::Unberuehrt`, wie `bookmarks.toml`. Sonst verlöre das Zurücksetzen die gemeinsame PIN.
- **Beschädigt:** der vorhandene Ladeweg legt sie beiseite und meldet es. Danach gilt die erste Tabelle ohne Prüfstück, und die Orte kommen beim Öffnen zurück.
- **Nicht zugänglich** (kein Ablageordner, Sperre nicht zu nehmen): die Datei im Notizordner öffnet weiter wie heute; jede andere wird mit dem Grund abgewiesen.

### Frage 5: PIN ändern

```mermaid
sequenceDiagram
    participant D as Anwendungsdelegierter
    participant P as Faden krk-pin
    participant R as protected.toml
    participant E as Editormodell
    participant F as Faeden je Laufwerk
    D->>P: alte und neue PIN
    P-->>D: alte stimmt, neuer Schluessel
    D->>R: neues Pruefstueck, Orte bleiben
    D->>E: gehaltene Datei umschluesseln
    E-->>D: Erfolg oder Grund
    Note over D,R: bei Grund altes Pruefstueck zurueck, Ende
    D->>F: uebrige Orte, alter und neuer Schluessel
    F-->>D: Ergebnis je Datei
    D->>R: fehlende Orte austragen
    D->>D: eine Sammelmeldung
```

- **Je Datei:** öffnet sie schon mit dem neuen Schlüssel, ist sie erledigt. Sonst öffnet der Faden sie mit dem alten Schlüssel oder, bei anderem Salz, mit der alten PIN, prüft den Stempel und schreibt atomar. Geht keines, bleibt sie unverändert und steht in der Meldung.
- **Invariante:** jede Datei ist zu jedem Zeitpunkt genau mit der alten oder genau mit der neuen PIN verschlossen. Geschrieben wird nur ein Chiffrat unter dem neuen Schlüssel, entstanden aus einem gelungenen Entschlüsseln.
- **Absturz:** vor dem Prüfstück hat sich nichts geändert. Danach gilt die neue PIN als gemeinsame, und jede noch alte Datei zieht nach Zeile 2 der zweiten Tabelle nach. Nach der Rückkehr zum alten Prüfstück gilt dasselbe umgekehrt. Trägt allein die Datei im Notizordner noch die alte PIN und wird diese eingegeben, führt sie, und die übrigen ziehen nach.
- **Änderung von außen:** der Stempelvergleich lässt die Datei stehen; sie zieht beim nächsten Öffnen nach.
- **Ungesicherter Editorstand:** bleibt ungesichert, wie heute; umgestellt wird der Stand auf der Platte.
- **Hängende Freigabe:** je Laufwerk läuft ein Faden, also wartet allein ihre Gruppe. Nach einer Frist meldet KRK, auf welche Datei es wartet. F4 auf einen Ort in Arbeit, eine zweite PIN-Änderung und, falls die Datei des Notizordners noch in Arbeit ist, der Verbindungsweg weisen bis dahin ab. Ein Neustart löst die Lage, und die Datei zieht nach.
- **Meldung:** alles umgestellt ergibt einen Satz in der Statuszeile mit der Zahl. Bleibt etwas übrig, öffnet sich ein Hinweisblatt, das jede Datei mit Pfad und Grund nennt und sagt, dass sie beim nächsten Öffnen nach der früheren PIN fragt.
- **Zweite Instanz:** hält sie eine umgestellte Datei offen, greift beim Sichern das vorhandene Blatt zur Änderung von außen. Wählt der Nutzer dort „Überschreiben“, trägt die Datei wieder den alten Schlüssel und zieht später nach.

### Frage 6: jeder weitere Weg

| Weg | Was gilt |
|---|---|
| Vorschau lokal | Namensfrage vor dem Lesen, überall der Hinweis |
| Eintrag in einem zip, tar, tar.gz oder gz | dieselbe Namensfrage am Eintragsnamen, ohne das Archiv zu lesen. Eine Tabelle gleichen Namens in einer SQLite-Datei ist keine Datei und bleibt sichtbar |
| Inhaltsfilter, flach und tief | `datei_entscheiden` antwortet für den Namen „trägt nicht“, ohne zu öffnen; die Ordnereigenschaft `ohne_inhaltsauftrag` entfällt |
| Filter nach Namen | unverändert |
| Leseprofile | `angelesener_text` liefert für den Namen keinen Text |
| Sitzung | `merkbare_editordatei` fragt den Namen; eine früher gemerkte wird nicht geöffnet |
| Textmarken | gesperrt, wo immer der Editor Geheimnisse hält. Eine ältere Marke mit Klartextzeile in `bookmarks.toml` bleibt stehen; `HowTo.md` nennt sie |
| Tastenprotokoll | verdeckt über `haelt_geheimnisse`, jetzt an jedem Ort; das PIN-Blatt ist es schon |
| Ferne Orte | die Vorschau zeigt dort keinen Inhalt, der Editor öffnet nichts. Geschützt ist die Datei, sobald sie lokal liegt und geöffnet wird |
| Umbenennen, Kopieren, Duplizieren, Zippen, Entpacken | KRK bewegt die Bytes, wie sie sind. Der Schutz folgt dem Namen: eine zu `secrets.txt` gewordene Klartextdatei fragt beim nächsten Öffnen; ein Chiffrat unter anderem Namen öffnet erst nach dem Zurückbenennen |
| Umbenennen, während der Editor die Datei als Text hält | der Klartextweg von `sichern_ueber` weist ab; der Text bleibt im Editor und lässt sich kopieren |
| Anlegen einer leeren `secrets.txt` | bleibt leer; das erste Öffnen verlangt die gemeinsame PIN |
| Öffnen mit einem anderen Programm | außerhalb der Zusage, wie heute |

### Frage 7: Verbindungen

„Verbinden…“, der Klick auf eine Verbindung und `cmd+d` in der Tabelle bleiben an der Datei im Notizordner. Vier Stellen hängen heute an `haelt_geheimnisse`, weil es nur eine solche Datei gab: `schreibgang_gesperrt`, das Neuladen in `anhaengen_einziehen`, `gehaltene_notizdatei` und `verbindungsname`. Sie fragen künftig `haelt_notizgeheimnisse`. In der Tabelle einer anderen `secrets.txt` sagt `cmd+d`, dass Verbindungen allein aus der Datei im Notizordner entstehen.

### Frage 8: Abnahmelauf

Dieses Paket schuldet keinen eigenen Abnahmelauf gegen die zehn Zeitzusagen. `zeilengrund_von`, an dem L3 und L10 hängen, verliert eine Frage und gewinnt keine. `krk-bench` und der Messmodus messen keinen Inhaltsfilter. Beim Start kommt kein Lesen hinzu, also bleibt L4 unberührt, und die Vorschau fragt einen Namensvergleich statt zweier `stat(2)`. Alle zehn stehen ohnehin auf der Liste der späteren Messrunde. **Die Aussage fällt, sobald ein Schritt Arbeit in den Start oder in `zeilengrund_von` legt**; dann entsteht ein Entscheidungsdatensatz wie bei den Paketen davor.

## Implementation Steps

1. **Namensregel im Kern, Inhaltsfilter und Leseprofile**
   - Executor: code-implementer
   - Files: `crates/krk-core/src/heimordner/mod.rs`, `crates/krk-core/src/verzeichnis/{durchlauf,modell}.rs`, `crates/krk-core/src/leseprofil/bausteine.rs`, `crates/krk-ui/src/tabs.rs`, `crates/krk-core/tests/{heimordner,verzeichnis}.rs`, Proben der Leseprofile
   - Changes: eine Funktion `ist_geheimnisname(&Path) -> bool`, ASCII-gefaltet, ohne Systemaufruf. `datei_entscheiden` und `angelesener_text` fragen sie vor dem Öffnen. `ohne_inhaltsauftrag` entfällt in `Heimordner`, Ordnermodell und `tabs.rs` samt Feld, Setzer und den Proben `die_ausnahme_steht_im_inhaltszweig`, `ohne_inhaltsauftrag…` und denen in `tabs.rs`. An ihre Stelle treten Proben, die flach und tief eine `secrets.txt` im Modus `000` und eine lesbare Klartextdatei mit dem gesuchten Wort zeigen: kein Treffer, kein Zähler für ungelesene Dateien. Die Systemaufrufprobe nimmt die neue Funktion auf. Der Modulkopf von `modell.rs` verliert den Absatz über die tiefe Suche.
   - Acceptance: `cargo test --workspace` grün; `grep -rn ohne_inhaltsauftrag crates` leer.
   - Dependencies: none
2. **Prüfstück, Bezug und die zwei Entscheidungstabellen im Kern**
   - Executor: code-implementer
   - Files: `crates/krk-core/src/heimordner/gemeinsam.rs` (neu), `crates/krk-core/src/heimordner/{mod,tresor}.rs`, `crates/krk-core/tests/heimordner.rs`
   - Changes: `Pruefstueck` (bauen aus einem Schlüssel, `oeffnet_mit(&Schluessel)`, `schluessel_aus(&Pin)`, Hexform hin und zurück). `Dateilage` aus den ersten Bytes. `Bezug` nach der ersten Tabelle aus Prüfstück und Befund der Notizordnerdatei. `Oeffnungsfall` nach der zweiten Tabelle samt der Regel „der Notizordner führt“. Jede Fallunterscheidung vollständig und ohne Auffangzweig, rein und ohne Uhr. Der Merker bekommt keine neue Regel; gefragt wird das Prüfstück.
   - Acceptance: je Tabellenzeile eine Probe; eine Probe öffnet zwei Dateien mit einem Schlüssel und zwei Nonces; `eine_von_hand_gebaute_datei_mit_kleineren_parametern_oeffnet` unverändert grün. Proben leiten mit kleinen Parametern ab.
   - Dependencies: none
3. **Die Ablagedatei `protected.toml`**
   - Executor: code-implementer
   - Files: `crates/krk-core/src/ablage/geschuetzt.rs` (neu), `crates/krk-core/src/ablage/{mod,pfade,neuerungen,werkszustand}.rs`, `crates/krk-core/tests/{ablage,werkszustand}.rs`
   - Changes: `Datei::Geschuetzt`, `Leerbefund::Beschaedigt`, `Ersatz::Auslieferungszustand`, `Vergleichsform::Nicht`, `Werkszustand::Unberuehrt`. Struktur `Geschuetzt { pruefstueck: Option<String>, orte: Vec<String> }` nach dem Muster von `merker.rs`, unbekannte Schlüssel geduldet. Änderungen als Lesen, Ändern, Schreiben in einem Durchgang: `ort_aufnehmen`, `orte_austragen`, `pruefstueck_setzen`, `pruefstueck_zuruecksetzen(erwartet, frueher)`, das nur ersetzt, was noch das eigene ist. Ein Pfad, der kein UTF-8 ist, wird nicht aufgenommen und gemeldet. Die Modulköpfe nennen keine Zahl der Ablagedateien mehr, sondern `Datei::ALLE`.
   - Acceptance: zwei nacheinander geöffnete `Ablage` auf demselben Ordner verlieren keinen Eintrag; das Zurücksetzen lässt die Datei Byte für Byte stehen; ein beschädigtes Prüfstück liefert „keines“ mit Meldung; die Namensliste in `baum.rs` bleibt unverändert, weil über `Zugang::sichern` geschrieben wird.
   - Dependencies: 2
4. **Die Arbeitsgänge auf den Fäden**
   - Executor: code-implementer
   - Files: `crates/krk-ui/src/tresorweg.rs`
   - Changes: `befund_erheben` (Dateilage, Bezug, Zahl der Verweise, aufgelöster Pfad, ob es die Datei des Notizordners ist, über `sonderdatei_genau`). `geheimnisse_lesen` nimmt den Bezug und liefert den `Oeffnungsfall`; eine leere Datei bekommt den gemeinsamen Schlüssel und `neuer_schluessel` allein ohne Bezug. `umstellen` für fremdes Salz, frühere PIN und Klartext in der Reihenfolge aus Frage 3. `umstellung_fahren` für eine Laufwerksgruppe aus Frage 5 mit Ergebnis je Datei. `Chiffrat` bekommt einen zweiten Eingang für unveränderte Bytes; beide gehen durch einen privaten Bau, sodass `tresor::verschliessen` eine Fundstelle behält. `Chiffrat::schreiben` löst eine Verknüpfung vor dem Schreiben auf. Was erst Schritt 6 oder 9 ruft, trägt je Punkt `#[expect(dead_code)]` mit der Schrittnummer.
   - Acceptance: Proben mit hereingereichtem Schreibweg belegen: scheitert das Schreiben oder ändert sich die Datei nach dem Lesen, ist sie Byte für Byte die alte; nach Erfolg öffnet sie mit dem neuen Schlüssel und liefert dieselben Bytes, auch mit CRLF und BOM; eine Verknüpfung bleibt eine Verknüpfung; kein Nachbar trägt Klartext.
   - Dependencies: 2, 3
5. **„Hält Geheimnisse“ und „hält die Datei des Notizordners“ trennen**
   - Executor: code-implementer
   - Files: `crates/krk-ui/src/editormodell.rs`, `crates/krk-ui/src/appkit/{editor,anwendung}.rs`, `crates/krk-core/src/heimordner/ort.rs`, `crates/krk-core/tests/heimordner.rs`, `crates/krk-core/src/sprache/{schluessel.rs,tabelle/de.rs,tabelle/fr.rs,tabelle/en.rs}`
   - Changes: `Schutz::Verschluesselt` trägt, ob es die Datei des Notizordners ist, entschieden auf dem Ladefaden. `haelt_notizgeheimnisse` daneben. `schreibgang_gesperrt`, das Neuladen in `anhaengen_einziehen` und `verbindungsname` fragen es. `gehaltene_notizdatei` verliert den Parameter `haelt_geheimnisse`: der Schutz hängt künftig nicht mehr am Ort, also verliert eine Datei unter dritter Schreibweise beim Ortswechsel nichts. Textmarke und Tastenprotokoll bleiben an `haelt_geheimnisse`. Neuer Satz für `cmd+d` außerhalb.
   - Acceptance: das heutige Verhalten im Notizordner bleibt in allen vorhandenen Proben des Verbindungswegs grün; eine Probe am Modell unterscheidet beide Fragen.
   - Dependencies: 4
6. **Der Öffnungsweg des Editors für jede `secrets.txt`**
   - Executor: code-implementer
   - Files: `crates/krk-ui/src/editormodell.rs`, `crates/krk-ui/src/appkit/{editor,anwendung}.rs`, `crates/krk-ui/src/appkit/blaetter/pin.rs`, `crates/krk-ui/src/plattenwarte.rs`, `crates/krk-core/src/heimordner/mod.rs`, die drei Sprachtabellen und `schluessel.rs`
   - Changes: `ist_geheimnisdatei`, `nennt_geheimnisdatei` und `datei_oeffnen` fragen `ist_geheimnisname`; `eintragsdatei` erkennt `secrets.txt` an jedem Ort, und `gilt_ueberall` entfällt. Die Größenfrage auf dem Nebenfaden wird zur Befundfrage aus Schritt 4, mit derselben Geltungsprüfung. Die Rückfrage vor dem Verschlüsseln geht über `loeschbestaetigung::zeigen` in der Form `Laut`, „Abbrechen“ vorbelegt, mit Zusatz bei weiteren Verweisen. `Pinform` bekommt `Gemeinsame` und `Fruehere`; die Blatttexte nennen, dass die PIN für jede `secrets.txt` gilt. Der Anwendungsdelegierte liest das Register vor dem Befund, prüft den Merker am Prüfstück, trägt Ort und Prüfstück nach Erfolg ein und bleibt der eine Schreiber des Merkers. Neue Sätze: Rückfrage, zu groß, kein UTF-8, Bezug nicht erreichbar, Register nicht zugänglich, umgestellt. Alle Texte in de, fr und en.
   - Umzustellende Proben: „secrets daneben ist Text“ und die Nachbarn (`editormodell.rs`, heute um 4118, 4380, 4782, 4980), `kein_weg_schreibt_klartext_nach_secrets_txt` (Zählungen und Rufer), `die_sperre_fragt_die_sonderdatei_vor_dem_lesen`, `die_geheimnisgroesse_stellt_auf_dem_hauptfaden_keinen_systemaufruf`, `der_wortlaut_des_blattes`, in `tests/heimordner.rs` die Aussage „`secrets.txt` außerhalb ist keine Eintragsdatei“.
   - Acceptance: Modellproben für jede Zeile beider Tabellen und für Klartext mit Ja, Nein, falscher PIN und Merker; nach Nein und nach falscher PIN ist die Datei Byte für Byte unverändert; keine Hauptfadenstelle des Öffnungswegs ruft `sonderdatei_genau`, `metadata` oder `canonicalize`.
   - Dependencies: 1, 3, 4, 5
7. **Vorschau, Archiveintrag und Sitzung**
   - Executor: code-implementer
   - Files: `crates/krk-ui/src/{vorschaumodell,fenstermodell}.rs`, `crates/krk-ui/src/appkit/vorschau.rs`, die drei Sprachtabellen
   - Changes: `laden` fragt den Namen statt `sonderdatei_genau`. `archiveintrag_laden` fragt ihn am Eintragsnamen vor `Archivleser::oeffnen`, außer bei SQLite. `merkbare_editordatei` fragt den Namen, auch ohne Notizordner. Der Hinweis lautet auf Deutsch „KRK zeigt den Inhalt von secrets.txt hier nicht. F4 öffnet die Datei im Editor mit der PIN.“, sinngleich auf Französisch und Englisch. Das Neuladen beim Ortswechsel bleibt für `tasks.txt`.
   - Umzustellende Proben: `secrets_txt_anderswo_erscheint_wie_jede_textdatei` kehrt sich um; `die_regeln_gelten_am_eingestellten_ort_und_am_alten_nicht` zeigt am alten Ort den Hinweis; die Gegenprobe ohne Heimordner zeigt den Hinweis statt der Metadaten; `der_geheimnishinweis_nennt_f4_und_pin_mit_umlauten`; die Proben um `fenstermodell.rs:3248`.
   - Acceptance: Klartext im Modus `000` außerhalb ergibt den Hinweis; ein zip mit `ordner/Secrets.txt` ebenso, ohne dass der Leser geöffnet wird.
   - Dependencies: 1
8. **Verbindungsweg an der gemeinsamen PIN**
   - Executor: code-implementer
   - Files: `crates/krk-ui/src/tresorweg.rs`, `crates/krk-ui/src/appkit/anwendung.rs`
   - Changes: Klick und „Verbinden…“ nehmen Bezug und Form aus Schritt 2, sodass eine leere oder eben angelegte Notizordnerdatei die vorhandene gemeinsame PIN bekommt und keine zweite. Nach geprüfter Eingabe setzen sie Prüfstück und Ort, denn die Datei im Notizordner führt. Klartext im Notizordner verweist auf F4. Eine Notizordnerdatei mit früherer PIN verweist ebenfalls auf F4, damit das Nachziehen eine Stelle behält.
   - Acceptance: `der_merker_hat_genau_einen_schreiber` und die Proben `der_verbindungsweg_*` grün; eine Probe hält, dass bei stehendem Prüfstück kein neues Salz entsteht.
   - Dependencies: 6
9. **PIN ändern über alle bekannten Dateien**
   - Executor: code-implementer
   - Files: `crates/krk-ui/src/editormodell.rs`, `crates/krk-ui/src/tresorweg.rs`, `crates/krk-ui/src/leistenmodell.rs`, `crates/krk-ui/src/appkit/{editor,anwendung}.rs`, die drei Sprachtabellen und `schluessel.rs`
   - Changes: `pinwechsel_einziehen` teilt sich in das Abholen des Schlüssels und das Umschlüsseln; dazwischen schreibt der Anwendungsdelegierte das Prüfstück. Ablauf, Sperren und Meldungen nach Frage 5. `plattengruppe` wird für diesen zweiten Rufer geöffnet und nicht abgeschrieben. Der Befehl weist ab, solange ein Tresorgang oder eine Umstellung läuft. Das Blatt „PIN ändern“ sagt, dass jede bekannte `secrets.txt` umgestellt wird. Die alte PIN und beide Schlüssel fallen mit dem letzten Faden. Die verbliebenen `#[expect(dead_code)]` aus Schritt 4 entfallen.
   - Acceptance: Proben mit drei Dateien für Erfolg, gescheitertes Schreiben an der zweiten, fehlende Datei bei stehendem und bei fehlendem Ordner, Änderung von außen, eine schon umgestellte und eine mit altem Salz. Nach jedem Abbruchpunkt öffnet jede Datei mit genau einer der zwei PINs. Scheitert die gehaltene Datei, steht das frühere Prüfstück. Eine Gruppe, deren Faden nie antwortet, hält die Meldung der übrigen nicht auf.
   - Dependencies: 6, 8
10. **`HowTo.md` und `README.md`**
    - Executor: code-implementer
    - Files: `HowTo.md`, `README.md`
    - Changes: in `HowTo.md` die Tabelle der Ablagedateien (`protected.toml`, Pfade im Klartext, Prüfstück), die Werkseinstellungen, die Absätze „gewöhnlicher Text“ am Notizordner (heute 1905 ff., 1932, 2122 ff., 2150 ff., 2339 ff.), „Ort wählen…“, das PIN-Blatt, leere Dateien, die zehn Minuten, was die PIN schützt und was nicht, „PIN ändern“, `cmd+d` außerhalb. Neu: vorhandener Klartext mit Rückfrage und was davon in Sicherungen bleibt, frühere und fremde PIN, Verknüpfungen und harte Verweise, alte Textmarken, der Ausweg nach einer vergessenen PIN nach dem zweiten Datensatz. Der Satz, KRK halte keine zweite Kopie der PIN, wird am Prüfstück neu gefasst. In `README.md` der Einleitungssatz „im Notizordner“, gemeinsames Salz und Schlüssel bei unverändertem Format, das Prüfstück, und der Abschnitt über den gemerkten Schlüssel. `HowTo.md` reist im Releasepaket mit und nennt deshalb keine Bauinterna.
    - Acceptance: `grep -nE 'gewöhnlich(er Text|e Datei|e Textdatei)' HowTo.md` nennt keine Stelle mehr über `secrets.txt`; jede Aussage ist am gebauten Code gelesen.
    - Dependencies: 7, 9
11. **Regeldatei, Modulköpfe und der ganze Prüflauf**
    - Executor: code-implementer
    - Files: `.claude/rules/coding-was-man-nicht-sieht.md`, Modulköpfe der berührten Dateien
    - Changes: die Absätze über Schreibweg, PIN-Sperre, `haelt_geheimnisse` und Schlüsselmerker nachführen; der Absatz „Ohne Inhaltsauftrag“ (heute Zeile 88) weicht der Namensfrage in `datei_entscheiden`. Ein neuer Absatz: wer einen Weg baut, der Dateiinhalt liest oder zeigt, fragt `ist_geheimnisname`, und das hält keine Probe für einen künftigen Weg; dazu Prüfstück, Register, ein Schreiber, Reihenfolge beim Ändern der PIN, `haelt_notizgeheimnisse` gegen `haelt_geheimnisse`. `CLAUDE.md` bleibt unberührt: keine ihrer Aussagen wird durch dieses Paket falsch.
    - Acceptance: `make check` grün, zuletzt gefahren nach allen Datensatzänderungen des Schritts.
    - Dependencies: 10

## Where this work stops

- Die Schritte 1 bis 11 sind gebaut, und `make check` ist grün.
- Keine `secrets.txt` geht an irgendeinem Ort über KRK im Klartext auf die Platte, gehalten durch `kein_weg_schreibt_klartext_nach_secrets_txt`.
- Für jeden Abbruchpunkt der PIN-Änderung belegt eine Probe, dass jede Datei mit genau einer der zwei PINs öffnet.
- `HowTo.md`, `README.md` und die Regeldatei sagen an keiner Stelle mehr, eine `secrets.txt` außerhalb des Notizordners sei gewöhnlicher Text.
- Die zwei Datensätze unter `## Open Questions` sind vom Nutzer beantwortet, bevor Schritt 2 beginnt; weicht eine Antwort von der Empfehlung ab, ist dieser Plan vorher angepasst.
- Legt ein Schritt doch Arbeit in den Start oder in `zeilengrund_von`, steht ein Entscheidungsdatensatz zum Abnahmelauf.
- Eine Auslieferung gehört nicht dazu. Die Abnahme am Bildschirm ist Nutzerarbeit und hält den Abschluss der Bauarbeit nicht auf.

## Data Structures

```toml
# protected.toml, geschrieben allein von KRK
pruefstueck = "4b524b534543…"   # Kopf und Prüfwert eines leeren Textes, als Hex
orte = ["/Users/…/krkhome/secrets.txt", "/Volumes/Stick/secrets.txt"]
```

- `Pruefstueck(Vec<u8>)`
- `Dateilage { Leer, Klartext, Chiffrat }`
- `Bezug { Pruefstueck(..), Notizdatei(..), Keiner, Unbestimmt(Grund) }`
- `Oeffnungsfall { Oeffnet { umstellen }, FruehereErfragen, GemeinsameErfragen, NotizordnerFuehrt(..), Abgewiesen }`
- `Umstellergebnis { Umgestellt, SchonNeu, Fehlt, OrdnerFehlt, Veraendert, NichtLesbar(Grund), NichtGeschrieben(Grund), PasstNicht }`

Die Namen sind Vorschläge, die Fälle nicht.

## API Changes

Kein Tastenbefehl und kein Menüeintrag kommt hinzu, `resources/default-keymap.toml` bleibt. Keine neue Kiste. Im Kern entfallen `Heimordner::ohne_inhaltsauftrag`, `Ordnermodell::ohne_inhaltsauftrag(_setzen)` und `Sonderdatei::gilt_ueberall`; `gehaltene_notizdatei` verliert einen Parameter.

## Testing Strategy

Die zwei Tabellen und die Abbruchpunkte der PIN-Änderung sind rein oder mit hereingereichtem Schreibweg prüfbar und tragen je Zeile eine Probe. Proben arbeiten in Prüfordnern und mit kleinen Ableitungsparametern; keine berührt `~/krkhome` oder den wirklichen Ablageordner.

Am Bildschirm prüft der Nutzer: eine `secrets.txt` mit Klartext auf dem Schreibtisch öffnen, einmal mit Nein, einmal mit Ja; danach die Datei im Notizordner ohne Blatt öffnen; „Content“ flach und „Deep“ mit einem Wort aus der Klartextdatei; PIN ändern mit einer weiteren Datei auf einem ausgeworfenen Stick, den Stick wieder einstecken und die Datei mit der früheren PIN nachziehen; Verbindung herstellen; KRK in einer der drei Sprachen außer Deutsch ansehen. Vorher legt er eine Kopie der vorhandenen `secrets.txt` an.

## Risks & Mitigations

| Risk | Mitigation |
|------|------------|
| Verlust von Klartext beim ersten Verschlüsseln | Gegenprobe im Speicher, Stempelvergleich, atomares Schreiben, unveränderte Bytes |
| Zwischen letztem Stempelvergleich und `rename` schreibt ein fremdes Programm | Das Fenster bleibt; es ist dasselbe wie bei jedem Sichern des Editors, und kein Mittel des Dateisystems schließt es |
| Eine falsch eingegebene alte PIN an der Notizordnerdatei macht diese wieder zur gemeinsamen | Nur möglich, wenn die Datei wirklich diese PIN trägt; die übrigen ziehen nach, nichts geht verloren |
| Ein gemeinsamer Schlüssel: wer ihn aus einer Datei gewinnt, hat alle | Folgt aus der einen PIN; `HowTo.md` sagt es |
| Nonce-Wiederholung unter einem Schlüssel über viele Dateien | 24 Byte Zufall je Sicherung bei XChaCha20; unverändert gegenüber heute |
| Ein künftiger Lese- oder Anzeigeweg vergisst die Namensfrage | Absatz in der Regeldatei; eine Probe kann einen unbekannten Weg nicht sehen |
| Zwischen Schritt 6 und 8 könnte „Verbinden…“ an einer leeren Notizordnerdatei eine zweite PIN festlegen | Beide Schritte gehen vor jeder Auslieferung; das Nachziehen heilt einen solchen Stand |

## Open Questions

- [ ] `261215-1945-woran-prueft-krk-die-gemeinsame-pin-aller-secrets-txt.md`: Prüfstück in KRKs Ablage. Empfohlen und geplant: ja.
- [ ] `261215-1946-wie-kommt-der-nutzer-nach-einer-vergessenen-pin-zu-einer-neuen.md`: Empfohlen und geplant: von Hand über die Registerdatei.
