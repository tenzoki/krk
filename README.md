# KRK

KRK ist ein Dateimanager mit eingebautem Editor für macOS, in der Tradition der
Norton-Commander-Bedienung: zwei Dateifenster nebeneinander, Lesezeichen- und
Geräteleiste links, Vorschau rechts, alles über die Tastatur erreichbar bei
zusätzlicher Maus- und Trackpad-Unterstützung. Die Git-Anbindung liest und
schreibt nicht: ein eigener Bereich zeigt Branch, Statuszusammenfassung und
Verlauf, und die Dateiliste trägt die Git-Marke jedes Eintrags. Hinzufügen,
Committen, Änderungen verwerfen und der Versions-Schieberegler sind nicht
gebaut.

**Voraussetzung: macOS 15 oder neuer.** Das ausgelieferte Bündel ist beglaubigt
und trägt den Nachweis von Apple angeheftet; es startet deshalb ohne Rückfrage,
auch auf einem Mac ohne Netzverbindung.

## Herunterladen und installieren

Das jeweils neueste Bündel liegt als Zip auf der Releaseseite:

<https://github.com/tenzoki/krk/releases/latest>

1. `KRK-<version>.zip` herunterladen und entpacken. Der Ordner
   `KRK-<version>` trägt danach `KRK.app` und daneben die Anleitung
   `HowTo.md`.
2. KRK beenden, falls es läuft.
3. Die neue Fassung über die alte in `/Applications` kopieren und das Ersetzen
   bestätigen.

Die Anleitung reist im Paket mit, damit sie zur Hand ist, wo die App ankommt.
Sie beschreibt die Bedienung; die vollständige Tastenbelegung gibt die laufende
Anwendung selbst aus, mit **F1**. Im Quellbaum liegt dieselbe Datei als
`HowTo.md` in der Wurzel, und `xtask` backt sie beim Übersetzen ein — fehlt sie,
übersetzt das Bauwerkzeug nicht, statt ein Paket ohne sie auszuliefern.

**Die alte Fassung vorher nicht löschen.** Ein Überkopieren ist gefahrlos, ein
Löschen ist es nicht. Werkzeuge, die eine App samt ihrer Stützdateien entfernen
— der App Deleter von ForkLift ist eines —, nehmen dabei den Ordner
`~/Library/Application Support/KRK/` mit. Dort hält KRK alles, was es sich
merkt: die Lesezeichen, die gesicherte Sitzung und die abweichende
Tastenbelegung. Nach so einem Löschen sind sie fort.

Wer doch löschen will, kopiert `~/Library/Application Support/KRK/` vorher an
eine andere Stelle und schreibt die Kopie nach der Installation zurück.

Die Regel ist gemessen und nicht geraten: sie stammt aus der Untersuchung eines
Lesezeichenverlusts nach einer Installation am 260820. Wer im Quellbaum liest,
findet sie unter
`fusion-workbench/shared/analyses/260820-2242-lesezeichenverlust-nach-installation.md`;
wer nur das Zip in der Hand hat, braucht diese Datei nicht, denn die Regel steht
hier vollständig. Dasselbe sagt der Text jeder Releaseseite: er steht an **einer**
Stelle, als Konstante `RELEASETEXT` in `xtask/src/veroeffentlichung.rs`, und jede
seiner Aussagen hängt dort an einer eigenen Behauptung der Probe
`der_releasetext_traegt_jede_seiner_aussagen`.

## Die Sprache wählen

KRK bietet Deutsch, Französisch und Englisch an und trifft selbst keine Wahl
darunter: welche Sprache gilt, entscheidet macOS aus der Sprachwahl je
Programm, und ohne eine eigene Wahl für KRK aus der Sprachliste des Systems.
Steht darin keine der drei, spricht KRK Englisch. Eine andere Sprache als die
des Systems wählt man in den Systemeinstellungen unter „Allgemein“ → „Sprache
& Region“, dort im Abschnitt „Apps“: mit „+“ KRK hinzufügen, die Sprache
auswählen, und beim nächsten Start spricht KRK sie. Eine Einstellung in KRK
selbst gibt es dafür nicht, und ein Neustart ist nötig, weil macOS die
Sprache eines Programms beim Start festlegt.

Die französischen und die englischen Texte hat ein Agent am 261001 übersetzt,
und eine Durchsicht hat sie am 261014 Eintrag für Eintrag gegen die deutsche
Tabelle gelesen; die Kopfzeile von `crates/krk-core/src/sprache/tabelle/fr.rs`
und `en.rs` sagt beides. Die Durchsicht Fläche für Fläche gegen die laufende
Anwendung steht weiter aus und ist Nutzerarbeit.

Für die Arbeit am Quelltext: jeder Text, den ein Mensch durch KRKs Fenster
liest, ist ein Eintrag der drei Tabellen unter `crates/krk-core/src/sprache/`
unter einem ASCII-Schlüssel, und ein neuer Text entsteht nur so. Die Naht
zwischen Umlaut und Umschrift halten seitdem zwei Proben in
`crates/krk-core/tests/baum.rs`:
`kein_stringliteral_des_betriebscodes_traegt_einen_umlaut_ausser_in_der_sprachtabelle`
lässt im Betriebscode von `krk-core` und `krk-ui` außerhalb der Tabellen kein
Stringliteral mit `äöüÄÖÜß` durch, auch nicht in einer Diagnostik, und
`keine_senke_der_oberflaeche_bekommt_ein_literal` hält, dass die Stellen, an
denen ein Text ein Fenster erreicht, kein Literal und kein `format!` bekommen.
Was beide nicht sehen, sagt ihr Doc-Kommentar; die Regel im Einzelnen steht im
Modulkopf von `crates/krk-core/src/sprache/mod.rs`.

## Neuerungen an den eigenen Dateien übernehmen

Drei Dateien in `~/Library/Application Support/KRK/` gehören dem Nutzer:
`keymap.toml` mit der Tastenbelegung, `settings.toml` mit den Einstellungen ohne
Oberfläche und `readers.toml` mit den Leseprofilen der Vorschau. Bringt eine
neue Fassung darin einen Eintrag mit, den die eigene Datei nicht führt, kommt er
nicht von selbst an. Die eigene Datei bleibt, wie sie ist, und das ist kein
Fehler: eine unveränderte Datei ist nicht beschädigt.

**Wie die drei entstehen, ist nicht dasselbe, und daran hängt der Handgriff
weiter unten.** `readers.toml` legt KRK beim ersten Start an und schreibt sie
danach allein beim Zurücksetzen auf Werkseinstellungen, sonst nie.
`settings.toml` legt KRK ebenso beim ersten Start an und schreibt sie danach
auf zwei Wegen. „Ort wählen…“ im Menü „Home“ ersetzt allein den Wert von
`notizordner`, oder hängt ihn samt Kommentarzeile ans Ende, wenn der Schlüssel
fehlt, und jedes andere Byte bleibt stehen. Das Zurücksetzen auf
Werkseinstellungen schreibt die ganze Datei als Auslieferungsfassung neu und
behält dabei den Wert von `notizordner` in seiner alten Schreibweise. Eine
beschädigte `settings.toml` und eine, die ein symbolischer Verweis ist,
schreibt KRK auf keinem der beiden Wege; bei „Ort wählen…“ nennt die
Statuszeile im zweiten Fall die Zeile, die man von Hand in die Zieldatei
einträgt. `keymap.toml` legt KRK überhaupt nicht
an: sie entsteht erst, wenn der Nutzer seine Belegung in der F1-Ansicht ändert,
und geschrieben wird sie dann von dieser Ansicht, beim Verlassen und nur, wenn
sich etwas geändert hat. Das Zurücksetzen auf Werkseinstellungen legt sie
beiseite, und danach fehlt sie. Wer seine Belegung nie geändert hat, hat die
Datei nicht, und das Blatt aus „Neuerungen anzeigen" sagt für sie „Diese Datei
liegt nicht in Ihrer Ablage".

**KRK sagt es beim Start.** Liegt eine der drei hinter der Auslieferungsfassung
zurück, steht in der Statuszeile eine Zeile, die je betroffener Datei die Zahl
der neuen Einträge nennt und dahinter den Ordner, in dem die eigenen Dateien
liegen. Genannt sind nur die Dateien, an denen es einen Unterschied gibt, und
die Zeile kommt **einmal je Fassung**: der zweite Start derselben Fassung zeigt
sie nicht mehr.

Das Einzelne zeigt der Befehl **„Neuerungen anzeigen"**, im Hauptmenü unter
„Anwendung" und ab Werk auf `opt+cmd+i`. Er öffnet ein Blatt, das für jede der
drei Dateien ihren vollen Pfad nennt, die Namen der Einträge, die nur die
Auslieferungsfassung führt, die Namen der Einträge, die nur die eigene Datei
führt, und einen Satz darüber, was ein fehlender Eintrag an dieser Datei kostet.
Wer eine eigene `keymap.toml` von vor dieser Fassung hat, findet den Befehl
selbst als Beispiel: seine Datei kennt `neuerungen_zeigen` nicht, also steht der
Eintrag bei ihm ohne Kürzel am Fuß der Gruppe „Anwendung", und über das
Hauptmenü ist er trotzdem erreichbar.

**Was ein fehlender Eintrag kostet, ist bei den drei Dateien verschieden.**

- `readers.toml`: Das neue Profil gibt es für KRK nicht. Die Vorschau zeigt an
  dem Ort, den es erkannt hätte, weiter die Metadaten. So geht es etwa mit den
  zwei Profilen „Fotos: ein Jahr“ und „Fotos: ein Monat“, die die Bildfolge
  mitbringt: eine `readers.toml` von vorher führt sie nicht, die Startzeile
  zählt sie als „2 Einträge in readers.toml“, und bis zur Übernahme zeigt ein
  Ordner `…/Fotos/2008` seine Metadaten statt seiner Fotos. Übernommen werden
  sie auf einem der zwei Wege darunter; `HowTo.md` beschreibt beide unter
  „Die Bildfolge“.
- `settings.toml`: Die neue Einstellung wirkt schon, mit dem Wert der
  Auslieferungsfassung. Was fehlt, ist ihr erklärender Kommentarblock — man
  erfährt aus der eigenen Datei nicht, dass es sie gibt.
- `keymap.toml`: KRK hängt eine Funktion, die die eigene Datei nicht nennt,
  unbelegt an: in ihrer Gruppe hinter die Funktionen, die die eigene Datei dort
  nennt, und fehlen mehrere, untereinander in der Folge der Auslieferung. Der
  Befehl steht im Hauptmenü und tut, was er soll, nur ohne Tastenkombination.

**Der erste Weg ist der Befehl „Auf Werkseinstellungen zurücksetzen…“** im
Menü „KRK“, unmittelbar unter „Neuerungen anzeigen“; in der F1-Ansicht steht er
in der Gruppe „Anwendung“, ab Werk ohne Tastenkombination. Nach einer
Rückfrage, in der „Abbrechen“ vorbelegt ist (`return` und `esc` brechen ab,
`cmd+return` bestätigt), setzt er alle drei Dateien in einem Zug zurück und
liest den neuen Stand sofort ein, ohne Neustart. Seine Folgen:

- **Die alten Dateien liegen mit Zeitstempel im Ablageordner.** Jede der drei,
  die dastand, liegt unverändert unter `<name>.<JJMMTT-HHMM>`, etwa
  `readers.toml.260929-0815`; ein zweiter Lauf in derselben Minute hängt `-2`
  an. Gelöscht und überschrieben wird keine Sicherung, und die Statuszeile
  nennt den vollen Pfad jeder einzelnen.
- `readers.toml` steht danach als Auslieferungsfassung da, `settings.toml`
  ebenso bis auf den Wert von `notizordner`, und `keymap.toml` fehlt.
- **Eigene Zuweisungen gehen aus dem Betrieb.** Es gilt die mitgelieferte
  Belegung, und die eigene liegt allein in der Sicherung.
- **Der Notizordner und sein Inhalt bleiben, wie sie sind.** Der Wert von
  `notizordner` in `settings.toml` bleibt in seiner alten Schreibweise stehen,
  `f2` öffnet danach denselben Ordner, und der Befehl schreibt, verschiebt und
  löscht darin keine Datei. Auch `protected.toml` im Ablageordner bleibt, wie sie
  ist, und mit ihr die gemeinsame PIN für jede `secrets.txt`.
- **Eine beschädigte `settings.toml` ist vorher zu berichtigen.** Aus ihr lässt
  sich der Wert von `notizordner` nicht übernehmen, also setzt der Befehl dann
  keine der drei Dateien zurück, und die Rückfrage geht gar nicht erst auf; die
  Statuszeile sagt „settings.toml ist zuerst von Hand zu berichtigen, KRK
  schreibt sie so nicht: … Nichts ist zurückgesetzt.“ Ist eine der drei ein
  symbolischer Verweis, bricht er ebenso vor jeder Änderung ab und nennt sie.

**Der zweite Weg geht von Hand und nimmt sich eine Datei einzeln vor.** Die
Neuerungen an `settings.toml` und `readers.toml` holt man sich so in drei
Schritten, für jede betroffene Datei einzeln:

1. KRK beenden.
2. Die Datei beiseitelegen, etwa als `readers.toml.alt` im selben Ordner.
3. KRK starten. Die Datei entsteht neu aus der Auslieferungsfassung, samt allen
   Kommentaren darin.

Eine so neu entstandene `settings.toml` nennt wieder den Vorgabeort
`~/krkhome`, anders als nach dem Befehl. Wer den Notizordner über „Ort wählen…“
oder von Hand anderswohin gelegt hat, holt sich die Zeile `notizordner = …` wie
jede eigene Zeile aus der beiseitegelegten Datei zurück oder wählt den Ort noch
einmal.

**Bei `keymap.toml` greift dieser Handgriff nicht**, denn KRK legt sie beim
Start nicht an: beiseitegelegt bleibt sie fort, und KRK arbeitet mit der
einkompilierten Auslieferungsbelegung. Steht die Datei gar nicht erst da, ist
nichts zu tun — dann gilt die Auslieferungsbelegung ohnehin vollständig, samt
allem, was die neue Fassung mitbringt. Steht sie da, führt der Weg durch die
Anwendung: in der F1-Ansicht **Auslieferungszustand** (`cmd+r`), und das
Verlassen der Ansicht schreibt `keymap.toml` mit dem Auslieferungsstand. Die
eigenen Zuweisungen sind danach fort, und wer sie behalten will, legt die Datei
vorher beiseite.

**Eine einzelne neue Funktion belegt man ohne jedes Zurücksetzen.** In der
F1-Ansicht die Funktion wählen, **Zuweisen** (`cmd+t`), die Kombination
drücken und die Ansicht verlassen; die eigene Belegung bleibt dabei bis auf
diese eine Zuweisung, wie sie war. „Auf Werkseinstellungen zurücksetzen…“ ist
dafür der falsche Weg, denn es nimmt alle eigenen Zuweisungen aus dem Betrieb.
Das nächstliegende Beispiel ist „Protokoll anlegen“: die Auslieferung legt es
auf `cmd+m`, eine eigene `keymap.toml` von vorher führt es unbelegt, und
`cmd+m` bekommt es auf diesem Weg; die Einzelheiten stehen in `HowTo.md` unter
„Protokolle in `minutes/`“. Das
zweite Beispiel ist die Quicknote: die Auslieferung legt „Quicknote öffnen und
schließen“ auf `f10` und „Quicknote kopieren und schließen“ auf `shift+f10`,
eine eigene `keymap.toml` von vorher führt beide unbelegt, und jede bekommt
ihre Taste auf demselben Weg; die Einzelheiten, auch zur fn-Taste, stehen in
`HowTo.md` unter „Die Quicknote“. Das dritte Beispiel sind zwei Tasten für
die Eintragsdateien des Notizordners: die Auslieferung legt „Eintrag löschen“ zusätzlich auf das
nackte `delete` und „Eintrag hinzufügen“ zusätzlich auf `cmd+n`, eine eigene
`keymap.toml` von vorher führt beide Befehle mit ihren bisherigen Tasten, und
beide Tasten lassen sich einzeln zuweisen, obwohl `delete` schon „In den
Papierkorb räumen“ und `cmd+n` schon „Fenster einblenden“ gehört. Das erste
Paar trennt der Fokus, im zweiten geht „Eintrag hinzufügen“ mit dem Fokus im
Editor vor einer Eintragsdatei vor, in der Tabelle wie in der Rohansicht; die
Regel, nach der zwei Funktionen eine Kombination teilen dürfen, steht in
`HowTo.md` unter „Die Tastaturbelegung“.

**Beiseitelegen und nicht löschen.** Es ist derselbe Grund wie beim
Installieren: was KRK sich merkt, liegt außerhalb des Bündels, und ein
Handgriff, der es mitnimmt, hat es genommen. In der beiseitegelegten Datei
stehen die eigenen Einträge und die eigenen Änderungen an den ausgelieferten;
wer sie löscht, hat sie nicht mehr, denn die neu angelegte Datei kennt nur die
Auslieferungsfassung. Aus der beiseitegelegten holt man sie sich Zeile für Zeile
zurück, und das Blatt aus „Neuerungen anzeigen" sagt dabei unter „Nur in Ihrer
Datei", welche Einträge das sind.

## Das Dateiformat von `secrets.txt`

Jede Datei namens `secrets.txt` hält Geheimnisse verschlüsselt, an jedem Ort auf
dem Mac und in jeder Groß- und Kleinschreibung des Namens, und alle öffnen mit
einer gemeinsamen PIN. Die eine im Notizordner trägt daneben die Verbindungen. Wo
der Notizordner liegt, steht in `settings.toml` unter `notizordner`, ab Werk
`~/krkhome`, gesetzt von Hand oder über „Ort wählen…“ im Menü „Home“; wie man die
Geheimnisse in KRK bedient und wovor die PIN schützt, steht in `HowTo.md`.
Neben dieser liegen im Notizordner `tasks.txt`, `quicknote.txt` und der
Unterordner `minutes/` mit den Protokollen; sie sind unverschlüsselter Text, und
keine davon braucht eine PIN.
**Dieser Abschnitt beschreibt die Datei so, dass sich ihr Inhalt mit der PIN
auch ohne KRK entschlüsseln lässt.** Die verbindliche Quelle ist der Modulkopf
von `crates/krk-core/src/heimordner/tresor.rs`; die Probe
`eine_von_hand_gebaute_datei_mit_kleineren_parametern_oeffnet` in
`crates/krk-core/tests/heimordner.rs` baut eine Datei allein nach dieser
Beschreibung und öffnet sie.

**Eine Datei mit null Bytes hat keinen Inhalt und keinen Kopf.** KRK legt sie so
an. Öffnet man sie, gilt für sie die gemeinsame PIN, und allein wenn es noch
keine gibt, legt das Öffnen eine fest; ihren Kopf bekommt die Datei mit dem ersten
Sichern. Eine `secrets.txt`, die nicht leer ist und nicht mit der Kennung unten
beginnt, ist für KRK Klartext: es verschlüsselt sie nach einer Rückfrage und
öffnet sie erst dann. Jede verschlüsselte Datei ist eine Binärdatei aus 60 Byte Kopf und dem Chiffrat dahinter. Zahlen stehen als
vorzeichenlose Ganzzahlen in der Bytefolge *little-endian*.

| Versatz | Länge | Inhalt |
|---:|---:|---|
| 0 | 6 | Kennung, die ASCII-Zeichen `KRKSEC` |
| 6 | 1 | Formatversion, heute `1` |
| 7 | 1 | Kennung der Ableitung, heute `1`: Argon2id in der Fassung `0x13` |
| 8 | 4 | Speicher der Ableitung in KiB (`m`) |
| 12 | 4 | Durchläufe der Ableitung (`t`) |
| 16 | 4 | Parallelität der Ableitung (`p`) |
| 20 | 16 | Salz |
| 36 | 24 | Nonce von XChaCha20-Poly1305 |
| 60 | Rest | Chiffrat, an seinem Ende 16 Byte Prüfwert von Poly1305 |

**Entschlüsseln geht in zwei Schritten.**

1. Den Schlüssel ableiten: 32 Byte aus Argon2id, Fassung `0x13`, mit `m`, `t`
   und `p` aus dem Kopf. Kennwort sind die vier Ziffern der PIN als
   ASCII-Bytes, `"0417"` also die Bytes `30 34 31 37`. Dazu das Salz aus dem
   Kopf, ohne Geheimwert und ohne zusätzliche Daten.
2. Mit XChaCha20-Poly1305 entschlüsseln: Schlüssel aus Schritt 1, Nonce aus dem
   Kopf, Chiffrat samt Prüfwert ab Byte 60. **Die ganzen 60 Byte des Kopfes sind
   die zusätzlichen authentifizierten Daten**, so wie sie in der Datei stehen.

Heraus kommt Text in UTF-8: je
Eintrag eine Zeile `## <Name>`, darunter bis zu vier Feldzeilen und danach die
Notizen, mit einem Zeilenumbruch am Ende. Ein Eintrag mit allen sechs Feldern
sieht so aus:

```text
## NAS Büro
protocol: smb
address: nas.local/daten
account: kai
password: geheim
Zugang nur im Büronetz.
```

**Die Leseregel:** Nach der Zeile `## <Name>` gilt eine ununterbrochene Folge
von Zeilen als Feldzeilen, solange jede mit `protocol`, `address`, `account`
oder `password` beginnt (ohne Rücksicht auf Groß- und Kleinschreibung), danach
ein Doppelpunkt und dann nichts oder ein Leerzeichen, und ihr Schlüssel in der
Folge noch nicht stand. Der Wert ist der Rest der Zeile nach dem einen
Leerzeichen, ohne Zeilenumbruch und ohne ein `\r` davor. Die erste andere Zeile
beendet die Folge; ab ihr stehen die Notizen. KRK schreibt die Schlüssel klein
und, sobald ein Eintrag geändert wird, alle vier Feldzeilen, eine leere als
`protocol:` ohne Leerzeichen dahinter; nach einer solchen vollen Form bleibt
eine Notizzeile, die wie eine Feldzeile aussieht, eine Notiz.

**Ein Eintrag aus der Zeit vor den Feldern ist eine gültige Form davon**: ohne
Feldzeilen ist sein Thema der Name und sein Text die Notizen. KRK schreibt
solche Einträge nicht um, solange niemand sie ändert, und eine Datei, die nur
gelesen und gesichert wird, bleibt Byte für Byte, wie sie war. Die
verbindliche Quelle der Leseregel ist der Modulkopf von
`crates/krk-core/src/heimordner/eintraege/geheimnisse.rs`.

Wer eine Zahl im Kopf ändert, bekommt beim Entschlüsseln dieselbe Abweisung wie
mit einer falschen PIN. Werkzeuge auf der Grundlage von libsodium rechnen Argon2id
allein mit einer Spur; für eine Datei mit `p = 1`, wie KRK sie heute schreibt,
genügt das.

**Die Parameter stehen im Kopf und nicht im Code.** Eine Datei öffnet mit den
Parametern, mit denen sie geschrieben wurde. Welche Parameter KRK für einen
neuen Schlüssel nimmt, sagt `Parameter::DES_CODES` in `tresor.rs`. Bei der
Aufnahme am 260926 waren es 128 MiB Speicher, sieben Durchläufe und eine Spur,
auf dem Referenzgerät gemessen mit rund 0,54 s je Ableitung; die ganze
Messreihe steht im Modulkopf derselben Datei.

**Alle Dateien unter der gemeinsamen PIN tragen dasselbe Salz und dieselben
Parameter**, denn sie liegen unter demselben Schlüssel; nur so öffnet ein einmal
abgeleiteter jede von ihnen. Jede Sicherung zieht dagegen eine eigene Nonce, 24
zufällige Bytes. Ein neues Salz entsteht allein beim Festlegen und beim Ändern der
PIN. Liegt in einer Datei ein anderes, steht sie noch unter einer früheren oder
einer eigenen PIN, und KRK stellt sie beim Öffnen um.

**Angehobene Parameter erreichen die bestehenden Dateien erst mit dem nächsten
Ändern der PIN**, nicht mit dem nächsten Sichern. Eine gewöhnliche Sicherung
übernimmt Salz und Parameter aus dem Schlüssel, der beim Öffnen abgeleitet
wurde. Erst „PIN ändern“ (`shift+cmd+p`) leitet mit den Parametern der
laufenden Fassung neu ab, und dann für jede Datei, die KRK kennt und erreicht.

**Woran KRK die gemeinsame PIN erkennt, steht in `protected.toml`** im
Ablageordner, und zum Entschlüsseln einer Datei braucht man es nicht. Das Feld
`pruefstueck` hält, hexadezimal geschrieben, 76 Byte: einen leeren Text, nach
genau dem Format oben verschlossen, also 60 Byte Kopf mit Salz und Parametern der
gemeinsamen PIN und 16 Byte Prüfwert. Öffnet ein Schlüssel ihn, ist er der
gemeinsame. Das Feld `orte` führt die Pfade der Dateien, die unter der
gemeinsamen PIN stehen; „PIN ändern“ stellt sie um. Weder eine PIN noch ein
Inhalt steht darin, aber am Prüfstück lassen sich die zehntausend PINs
durchprobieren wie an jeder `secrets.txt`. Die verbindliche Quelle sind die
Modulköpfe von `crates/krk-core/src/heimordner/gemeinsam.rs` und
`crates/krk-core/src/ablage/geschuetzt.rs`.

**Ein Kopf über festen Obergrenzen gilt als beschädigt**: mehr als 4 GiB
Speicher, mehr als 64 Durchläufe oder mehr als 16 Spuren. KRK meldet dann „Der
Kopf der Datei ist beschädigt“, leitet nicht ab und lässt die Datei unberührt.
Die Grenzen verhindern, dass ein beschädigter Kopf den Ladefaden für eine
Ableitung über Terabytes anhält. Sie lassen zugleich Raum, die Parameter
anzuheben. Hebt eine spätere Fassung sie über diese Grenzen, gilt ihre Datei
einem älteren KRK als beschädigt, und ihr Inhalt bleibt unberührt.

## Der gemerkte Schlüssel und die Verbindungen

Die Bedienung steht in `HowTo.md` unter „Geheimnisse in `secrets.txt`“ und
„Verbindungen“; hier stehen die Zusagen, auf die man sich beim Betrieb verlässt.

**Die Tabelle der Geheimnisse hat sechs Spalten**: Name, Protokoll, Adresse,
Konto, Passwort und Notizen, eine je Feld aus dem Format oben. Die
Passwortspalte zeigt den Klartext, wie die Rohansicht derselben Datei.

**Ein eingegebener Schlüssel gilt zehn Minuten ab der Eingabe, für jede
`secrets.txt` unter der gemeinsamen PIN.** KRK merkt sich nach dem Öffnen mit der
gemeinsamen PIN, dem Festlegen, „PIN ändern“ und der PIN, die ein Klick
auf eine Verbindung oder „Verbinden…“ abfragt, den abgeleiteten Schlüssel, nie
die PIN, im Arbeitsspeicher und nie auf der Platte. Die Frist
verlängert sich nicht durch Benutzen und läuft im Ruhezustand des Macs weiter.
Ein Schlüssel, der nicht mehr zur gemeinsamen PIN gehört, fällt beim nächsten
Öffnen, und KRK fragt nach der PIN. Der Schlüssel einer früheren PIN wird nicht
gemerkt. Getilgt, also vor dem Freigeben mit Nullen überschrieben, werden die
Schlüsselbytes beim Ablauf, beim Ersetzen und beim Beenden, das Passwort einer
Verbindung, sobald es gebraucht ist, und der entschlüsselte Text, den ein Klick
auf eine Verbindung und „Verbinden…“ lesen, sobald ihr Gang endet. Nicht
getilgt werden die eingegebenen PINs, außer der Abschrift der alten, die „PIN
ändern“ zum Umstellen hält, der entschlüsselte Text in Editor und Tabelle, was
macOS für die Felder des Blattes „Verbinden“ hält, die übrigen Felder einer
Verbindung neben dem Text, die Kopie des Passworts beim System und bei `ssh`
samt der Abschrift in der Anmeldehilfe, die inneren
Arbeitsdaten der Verfahren und Reste, die das Verschieben oder Wachsen eines
Werts im Speicher hinterlässt. Im Einzelnen steht das in `HowTo.md` unter „Was
getilgt wird und was nicht“.

**„Verbinden…“ im Kontextmenü der Dateiliste legt eine Verbindung an**: einen
Eintrag am Ende der `secrets.txt` im Notizordner und ein Lesezeichen in der Gruppe
„Verbindungen“ der Leiste, die zwischen den Lesezeichen und den Geräten steht,
sobald es eine Verbindung gibt. **Ein Mausklick auf ein solches Lesezeichen
oder `opt+return` mit dem Fokus in der Leiste stellt sie her**; die Pfeiltasten
wählen nur. Ohne Lesezeichen verbindet `opt+return` am gewählten Eintrag in der
Tabelle der `secrets.txt` des Notizordners. Welcher Eintrag gemeint ist, sagt allein sein Name, und stehen zwei
Einträge unter demselben Namen, verbindet KRK nicht. Liegt die Datei im Klartext
da oder unter einer anderen als der gemeinsamen PIN, stellt keiner dieser Wege
sie um, sondern verweist auf `f4`.

| Protokoll | Weg |
|---|---|
| `smb`, `afp`, `nfs`, `ftp`, `webdav` (über `http://`), `webdavs` (über `https://`) | KRK hängt ein, mit Konto und Passwort als eigenen Werten |
| `sftp` | KRK verbindet selbst über `/usr/bin/ssh` und zeigt den Ordner auf dem Server im aktiven Dateifenster |
| `http`, `https`, `ssh`, `vnc` | KRK übergibt die Adresse an das System, **ohne Passwort**; bei `ssh` und `vnc` mit dem Konto davor |

**Das Passwort verlässt KRK an genau zwei Stellen**: beim Einhängen als
Argument an das System, das es an den Server schickt, und bei `sftp` an `ssh`,
über die Anmeldehilfe weiter unten. In `bookmarks.toml` steht von einer
Verbindung allein ihr Name.

### Ordner auf einem Server: was das Bündel aufruft

**Für `sftp` startet KRK Programme des Systems und bringt keines mit**:
`/usr/bin/ssh` trägt die Verbindung (`ssh -s … sftp`), `/usr/bin/ssh-keygen`
fragt, ob ein Rechnerschlüssel bekannt ist, und rechnet die Fingerabdrücke,
`/usr/bin/ssh-keyscan` holt die Schlüssel eines unbekannten Rechners.
Verschlüsselung, Schlüssel, Agent und `~/.ssh/config` bleiben damit bei
OpenSSH; KRK spricht über die Leitung von `ssh` allein das Dateiprotokoll SFTP
in der Fassung 3. Verbunden wird immer mit `StrictHostKeyChecking=yes`. Einen
unbekannten Schlüssel nimmt KRK erst an, wenn der Nutzer ihn im Blatt mit den
Fingerabdrücken annimmt, und dann hängt es genau die gezeigten Zeilen an die
erste `UserKnownHostsFile` an; einen geänderten Schlüssel weist es ab. Die
Proben von `make check` brauchen dafür kein Netz: sie sprechen mit
`/usr/libexec/sftp-server` des Systems über dieselben Leitungen.

**Das Binärziel `krk` hat eine zweite Rolle, die Anmeldehilfe.** Mit Passwort
setzt KRK in der Umgebung von `ssh` `SSH_ASKPASS` auf sein eigenes Programm,
`SSH_ASKPASS_REQUIRE=force` und `KRK_ANMELDEHILFE` auf den Pfad eines Sockets
in einem Ordner mit den Rechten `0700`. Fragt `ssh` nach dem Passwort, startet
es `krk`; `main` prüft `KRK_ANMELDEHILFE` als erste Handlung, vor jeder
Berührung von AppKit, holt das Passwort einmal am Socket ab, schreibt es auf
seine Standardausgabe und endet. Kein Argument und keine Umgebungsvariable
trägt das Passwort, und KRK gibt es je Aufbau höchstens einmal heraus. **Wer am
Socket fragt, prüft KRK nicht**: ein Prozess desselben Benutzerkontos, der
zuerst fragt, bekommt das Passwort, und danach scheitert die Anmeldung
sichtbar. Wer `krk` von Hand mit gesetztem `KRK_ANMELDEHILFE` startet, bekommt
deshalb keine Anwendung, sondern die Anmeldehilfe.

**Ferne Ordner zählen nicht zu den zehn Geschwindigkeitszusagen**; sie
gelten für lokale Ordner. Jede Anfrage an den Server stellt ein Arbeitsfaden,
nie der Hauptfaden, sodass KRK auch bei einer langsamen Leitung bedienbar
bleibt.

**Eine ältere Fassung von KRK hält eine `bookmarks.toml` mit einer Verbindung
für beschädigt.** Sie legt den Inhalt als `bookmarks.toml.beschaedigt` daneben,
falls dort noch keine solche Kopie liegt, und startet ohne Lesezeichen. Zurück
auf der neuen Fassung holt man die Lesezeichen bei ausgeschaltetem KRK aus
dieser Kopie zurück; wie, steht in `HowTo.md` unter „Zurück auf eine ältere
Fassung“.

### Archive im Dateifenster: womit KRK sie liest und schreibt

KRK betritt `.zip`, `.tar`, `.tar.gz`/`.tgz` und `.gz` wie Ordner; was das für
den Nutzer heißt, steht in `HowTo.md` unter „Archive im Dateifenster“. Gelesen
und geschrieben wird im Programm selbst und nicht über `/usr/bin/zip`,
`/usr/bin/tar` oder `/usr/bin/gzip`: Zip über die Kiste `zip`, die schon das
Zippen und Entpacken des Kontextmenüs trägt, gzip über `flate2`, und **tar seit
diesem Ausbau über die Kiste `tar`**, ohne Vorgabemerkmale und auf eine Fassung
festgenagelt. Sie bringt auf keinem der beiden Mac-Ziele `cc` oder ein Paket
mit einem Namen auf `-sys` in den Baum; die Begründung steht in der
Wurzel-`Cargo.toml`. Geschrieben wird ein Archiv nie an Ort und Stelle, sondern
jedes Mal ganz neu neben dem alten, das zuletzt in einem `rename` ersetzt wird.

### CSV und TSV: womit KRK sie liest und schreibt

KRK zeigt `.csv`, `.tsv` und `.tab` in Vorschau und Editor als Tabelle; was das
für den Nutzer heißt, steht in `HowTo.md` unter „CSV- und TSV-Dateien“.
**Gelesen und geschrieben wird mit einem eigenen Leser im Kern,
`krk_core::trenntext`, und ohne fremde Kiste**: die Kiste `csv` liefert die
Byte-Bereiche der Felder nicht in der Form, die das Ersetzen genau der
berührten Bytes verlangt, und keine `Cargo.toml` hat sich dafür geändert. Der
Leser folgt RFC 4180 und liest Abweichungen wie ein Anführungszeichen mitten in
einem ungequoteten Feld so, wie sie dastehen; sie bleiben Byte für Byte stehen,
bis ihre Zelle geändert wird. Jede Tabellenhandlung ersetzt allein die Bytes
der berührten Felder und Zeilen. **Beim Sichern behält eine solche Datei ihre
Bytefolgenmarke und ihre Zeilenenden**, als einzige Ausnahme von der Regel,
dass KRK ohne Marke und mit `\n` sichert (Modulkopf von
`crates/krk-core/src/text/datei.rs`, „Der Preis dieser Wahl“).

### SQLite: womit KRK sie liest

KRK betritt `.sqlite`, `.sqlite3`, `.db` und `.db3` wie ein Archiv, das sich
allein lesen lässt; was das für den Nutzer heißt, steht in `HowTo.md` unter
„SQLite-Datenbanken im Dateifenster“. **Gelesen wird über die `libsqlite3`,
die macOS mitbringt, und ohne fremde Kiste**: `crates/krk-core/src/verzeichnis/sys.rs`
bindet ihre Funktionen von Hand mit `#[link(name = "sqlite3")]`, nach dem
Muster, mit dem `crates/krk-ui/src/appkit/verbinden.rs` NetFS bindet, und gibt
nach außen allein sichere Typen her. Dafür kommt kein `cc` und kein Paket
mit einem Namen auf `-sys` in den Baum, gebaut wird kein C-Code, und keine
`Cargo.toml` hat sich geändert. **Fremder C-Code läuft trotzdem im Prozess**,
nämlich SQLite selbst in der Fassung des Systems; das ist der Preis der Wahl
(`fusion-workbench/work-packages/261023-1305-sqlite-datenbanken-im-dateifenster-und-in-der-vorschau-durchsehen/decisions/261023-1340-wie-bindet-krk-sqlite-an-ohne-die-c-freiheits-zusage-zu-brechen.md`).

Geöffnet wird an genau einer Stelle, `crates/krk-core/src/archiv/sqlite.rs`,
mit `mode=ro`, und eine Datenbank im WAL-Betrieb mit leerem `-wal` und ohne
`-shm` oder ganz ohne `-wal` daneben mit `immutable=1`. Einen Weg, eine
Datenbank schreibend zu öffnen, hat die Bindung nicht. Hauptdatei und `-wal`
bleiben beim Lesen unverändert, und KRK legt weder `-wal` noch `-journal`
an. Ein leeres `-wal` ohne `-shm` liest KRK unveränderlich und legt nichts
an; ein nicht leeres `-wal` ohne `-shm` (Absturz, Kopie) lässt SQLite eine
`-shm` anlegen. Ein schon vorhandenes `-shm` bekommt eine Lesemarke oder
einen neu gebauten Index. So gemessen in
`messungen/261023-1556-sqlite-nur-lesend-shm.txt` und gehalten von den Proben
in `crates/krk-core/tests/archiv_sqlite.rs`, die einen laufenden Schreiber
neben das Lesen stellen. Eine Tabelle kommt als TSV, eine Sicht als ihr
SQL-Text, für Vorschau und Kopieren aus demselben Leser.

---

Alles Weitere richtet sich an den, der KRK baut, signiert und ausliefert.

## Voraussetzungen

| Werkzeug | Stand | Woher |
|---|---|---|
| Rust | festgeschrieben in `rust-toolchain.toml` | `rustup` |
| `codesign`, `plutil`, `vtool`, `security` | mit macOS ausgeliefert | Command Line Tools |
| macOS | 15 oder neuer | — |
| `gh` | nur für die Releaseseite, nicht für den Bau | `brew install gh`, danach `gh auth login` |

Ein vollständiges Xcode ist für den Bau **nicht** nötig; die Command Line Tools
genügen, und `xcode-select -p` darf auf `/Library/Developer/CommandLineTools`
zeigen.

Erst die Auslieferung an Dritte braucht dreierlei mehr: eine
Developer-ID-Identität, für die Beglaubigung das vollständige Xcode samt
Apple-Entwicklerkonto (die Command Line Tools führen weder `notarytool` noch
`stapler`), und `gh` für die Releaseseite. Fehlt eine der drei, bricht allein die
Station ab, die sie verlangt; was bis dahin gebaut ist, bleibt liegen.

## Bauen

```sh
cargo build --workspace          # übersetzt alle vier Mitglieder
cargo test  --workspace          # fährt die Tests
cargo clippy --workspace --all-targets
cargo fmt --all --check
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
```

Der Workspace hat vier Mitglieder: `crates/krk-core` (Kern, kein AppKit),
`crates/krk-ui` (das Binärziel `krk`), `crates/krk-bench` (Prüfordner und
kopflose Messstrecke) und `xtask` (dieses Bauwerkzeug). Dieselben fünf Kommandos
in einem Zug fährt `make check`; die übrigen Ziele listet `make help`.

Das fünfte, `cargo doc`, ist seit dem 260906 dabei. Es hält die Verweise in den
Dokumentationskommentaren gegen den Baum: ein Verweis auf einen Namen, den es
nicht mehr gibt, etwa nach einer Umbenennung, bricht den Lauf mit Exit 101 ab.
`--no-deps` gehört
dazu, sonst dokumentiert der Lauf auch die fremden Kisten und meldet deren
Warnungen, die dieses Projekt nicht beheben kann. Am warmen Baum kostet das Ziel
unter einer Sekunde.

`.cargo/config.toml` setzt `MACOSX_DEPLOYMENT_TARGET = "15.0"` für jeden Bau.
Nachweisen lässt sich das am fertigen Binärprogramm:

```sh
vtool -show-build-version target/KRK.app/Contents/MacOS/krk   # meldet minos 15.0
```

### Das Bündel bauen

```sh
cargo xtask bundle
```

`cargo xtask` ist kein eingebautes Cargo-Kommando, sondern der Alias aus dem
Abschnitt `[alias]` der `.cargo/config.toml`.

Der Befehl übersetzt das Binärziel im Profil `release`, legt `target/KRK.app` neu
an, kopiert `resources/Info.plist` mit eingesetzter Version, schreibt
`Contents/PkgInfo`, erzeugt das Symbol, kopiert die drei Sprachordner und
signiert das Bündel:

```text
target/KRK.app/
└── Contents/
    ├── Info.plist      Kopie von resources/Info.plist, Version eingesetzt
    ├── PkgInfo         die acht Bytes APPL????
    ├── MacOS/krk       das übersetzte Binärziel
    └── Resources/
        ├── KRK.icns    das Symbol, beim Bau aus iconset/ erzeugt
        ├── de.lproj/   Kopie von resources/de.lproj/, die Erlaubnistexte und die Hinweise in „Über KRK“ auf Deutsch
        ├── fr.lproj/   Kopie von resources/fr.lproj/, auf Französisch
        └── en.lproj/   Kopie von resources/en.lproj/, auf Englisch
```

Die drei Sprachordner sind die Sprachen, die KRK anbietet; dieselbe Liste
steht als `CFBundleLocalizations` in `resources/Info.plist` und als `SPRACHEN`
in `xtask/src/bundle.rs`, und der Bau bricht ab, wenn die beiden auseinander
laufen oder ein Ordner fehlt. Wie der Nutzer die Sprache wählt, steht unter
`## Die Sprache wählen`.

Das Profil ist `release`, weil dasselbe Bündel später die Zeitzusagen aus dem
Spec misst; Zahlen aus einem unoptimierten Bau sagen über diese Zusagen nichts
aus. Und gemessen wird am Bündel und nicht am nackten Binärprogramm, weil der
Zugriff auf Schreibtisch, Dokumente, Downloads und Netzlaufwerke über den
Systemmechanismus für Transparenz, Zustimmung und Kontrolle läuft, und der greift
am signierten Anwendungsbündel an.

### Die Bildfolge messen

Wie lange es vom Auswählen eines Jahresordners bis zum ersten gezeigten Foto
dauert, messen zwei Ziele. Keine der Zahlen ist eine Zeitzusage; die Schwelle
von zwei Sekunden bei 1.000 Fotos ist ein Haltepunkt des Spec der Bildfolge.

```sh
make fotoordner                 # 1.000 Fotos zu 1 MB unter ~/Library/Caches/krk-messplatz/fotoordner
make bildfolge RUNDEN=1         # baut das Bündel und misst darin, zwanzigmal je Runde
```

`make fotoordner` legt `Fotos/2008/01` bis `12` mit kleinen JPEG-Fotos an,
deren Aufnahmedaten gegen die Namen laufen, und `Fotos/2007` leer als zweite
Zeile; `FOTOS=` und `GROESSE=` wählen andere Zahlen. Die Größe besteht aus
echten Bytes, tausend Fotos zu einem MB belegen also ein GB.

**`make bildfolge` verlangt KRK im Vordergrund**, wie jede Messung am Bündel:
aus einem Terminalfenster im Vordergrund starten und während des Laufs nicht
in einer anderen Anwendung weiterarbeiten. Gemessen wird von der Auswahl der
Zeile `2008` bis zum Zeichendurchgang mit dem ersten Foto, mit den Profilen
der Auslieferungsfassung und nicht mit der eigenen `readers.toml`. Ein eigener
Fotoordner geht mit `make bildfolge ORDNER=/pfad/zu/Fotos ZEILE=2019`, sofern
in `Fotos` neben der Zeile eine zweite steht. Der Bericht landet unter
`messungen/`.

Ohne Fenster misst `cargo run -p krk-bench --release -- bildfolge --kopflos
~/Library/Caches/krk-messplatz/fotoordner/Fotos/2008` allein den Anteil des
Kerns: Erkennung, das Lesen der Ordner und das Ordnen der ersten Gruppe. Das
ist eine Untergrenze und ersetzt den Lauf am Bündel nicht.

## Signierung

`cargo xtask bundle` sucht die Identität in dieser Reihenfolge:

1. die Umgebungsvariable `KRK_SIGN_IDENTITY`, falls sie einen nichtleeren Wert hat;
2. eine Identität mit dem Namen `KRK Entwicklung` im Schlüsselbund;
3. die einzige gültige Identität im Schlüsselbund, falls es genau eine gibt.

Greift keine der drei, **bricht der Bau ab und baut kein Bündel**. Auf eine
Ad-hoc-Signatur (`codesign -s -`) weicht er nicht aus: die bekäme bei jedem Bau
einen anderen Hash, das System hielte jeden Bau für eine andere Anwendung und
fragte bei jedem Start erneut nach dem Zugriff auf die geschützten Ordner.

Welche Identitäten es gibt, zeigen zwei Abfragen; ihr Unterschied ist der
zwischen Stufe 2 und Stufe 3:

```sh
security find-identity -p codesigning      # alle, auch die nicht als gültig bewerteten
security find-identity -v -p codesigning   # nur die gültigen
```

### Entwicklungsidentität anlegen

Einmalig, ohne Xcode, über die Schlüsselbundverwaltung: Menü
`Schlüsselbundverwaltung` → `Zertifikatsassistent` → `Ein Zertifikat erstellen`.
Name `KRK Entwicklung`, Identitätstyp `Selbstsigniertes Root-Zertifikat`,
Zertifikatstyp `Codesignatur` — die Vorgabe des Assistenten ist eine andere.
Beim ersten Signieren fragt macOS einmal, ob `codesign` auf den privaten
Schlüssel zugreifen darf; `Immer erlauben` beantwortet das dauerhaft.

### Abgelaufene Zertifikatskette (`errSecInternalComponent`)

Der häufigste Fehler: `codesign` scheitert mit `errSecInternalComponent` und
`unable to build chain to self-signed root`, die erste Abfrage von oben zeigt die
Identität, die zweite meldet null gültige. **Die Meldung deutet in die falsche
Richtung** — sie nennt die eigene Identität, und die ist in Ordnung. Es liegt am
Apple-Zwischenzertifikat, das im System-Schlüsselbund in einer 2023 abgelaufenen
Fassung steht. Die aktuelle in den Anmeldeschlüsselbund holen genügt; das alte
muss **nicht** weichen, denn die Kette baut sich neben ihm richtig auf:

```sh
curl -fsS -o AppleWWDRCAG3.cer https://www.apple.com/certificateauthority/AppleWWDRCAG3.cer
security import AppleWWDRCAG3.cer -k ~/Library/Keychains/login.keychain-db
```

### Prüfen, was signiert wurde

```sh
codesign --verify --strict target/KRK.app   # Rückgabewert 0
codesign -dvv target/KRK.app                # Authority = die Identität,
                                            # flags=0x0(none) = nicht ad hoc
```

## Ein Release machen

Ein Kommando, ein Argument, die Versionszahl:

```sh
./release.sh 0.2.0
```

Das ist der ganze Weg. Er reicht durch drei Schichten, von denen jede genau eine
Sache beiträgt und keine zweimal:

```text
./release.sh 0.2.0
  └─ make ausliefern VERSION=0.2.0        Pfad zu cargo, Notarprofil, Reihenfolge
       ├─ cargo xtask version 0.2.0       Zahl setzen, eintragen, taggen
       └─ cargo xtask release             die acht Stationen
```

**Warum es unten zwei Kommandos sind und nicht eines.** `xtask` liest die
Versionszahl beim Übersetzen, über `env!("CARGO_PKG_VERSION")`. Zwischen dem
Setzen der Zahl und dem Bau des Bündels muss deshalb ein Prozess enden, sonst
trüge die `Info.plist` die alte Zahl, während der Tag die neue nennt.

### Zahl, Eintrag, Tag

`cargo xtask version <version>` setzt `version` unter `[workspace.package]` der
Wurzel-`Cargo.toml`, trägt `Cargo.toml` und `Cargo.lock` als **eine** Änderung
ein und setzt den Tag `v<version>` auf HEAD. Erlaubt sind genau drei Zahlenteile
ohne führendes `v` — das trägt allein der Tag. Was wann steigt, steht unter
„Versionsstufen".

Geprüft wird vor dem ersten Schreiben:

| Vorprüfung | Abbruch, wenn |
|---|---|
| die Zahl | sie nicht aus drei Zahlenteilen besteht |
| das Git-Verzeichnis | keines zu befragen ist |
| der Arbeitsbaum | eine verfolgte Datei geändert ist |
| der Tagname | `v<zahl>` schon vergeben ist |

Der Abbruch am Arbeitsbaum nennt **jede betroffene Datei beim Namen**. Sind es
allein Dateien unter `fusion-workbench/`, ist es der bekannte Befund
`shared/issues/260813-1515_*`: vier Werkbankdateien sind versioniert, die jeder
Agentenlauf neu schreibt.

**Was ein Abbruch hinterlässt.** Bis zum ersten Schreiben nichts. Scheitert
danach das Auffrischen der `Cargo.lock` oder der Eintrag, werden beide Dateien
zurückgeschrieben. Scheitert allein das Setzen des Tags oder eine der Stationen
danach, bleiben Eintrag und Tag stehen: sie sind für sich richtig, und eine
Rücknahme schriebe Geschichte um. Der Handgriff ist derselbe — `./release.sh
<version>` noch einmal. Der Lauf sieht, dass Zahl und Tag schon stehen, trägt
nichts doppelt ein und fährt gleich weiter.

### Die acht Stationen

`cargo xtask release` baut und verteilt das Paket in acht Stationen; jede bricht
mit einer benennenden Meldung ab, wenn ihre Voraussetzung fehlt.

| | Station | Was sie tut |
|---|---|---|
| 1 | Stand prüfen | HEAD trägt `v<version>` passend zu `[workspace.package]`, keine verfolgte Datei ist geändert, `gh` ist vorhanden und angemeldet, und die Gegenseite führt noch kein Release `v<version>` |
| 2 | AppKit-Grenze | `objc2` steht außerhalb von `crates/krk-ui/src/appkit/` nirgends, weder als `use`-Zeile noch als ausgeschriebener Pfad |
| 3 | Übersetzen | `x86_64-apple-darwin` und `aarch64-apple-darwin`, dieselben zwei wie in `rust-toolchain.toml` |
| 4 | `lipo` | die zwei Binärdateien zu `target/universal/krk`, geprüft mit `lipo -archs` |
| 5 | Montage | dasselbe Bündel wie `cargo xtask bundle`, nur mit der universellen Binärdatei |
| 6 | Signieren | Developer-ID, gehärtete Laufzeitumgebung, gesicherter Zeitstempel |
| 7 | Beglaubigen | `xcrun notarytool submit --wait`, danach `xcrun stapler staple` |
| 8 | Veröffentlichen | Zip aus Bündel und Anleitung packen, HEAD und Tag schieben, Releaseseite anlegen |

Drei Dinge daran sind nicht offensichtlich:

- **Station 1 stellt zwei Fragen, die erst Station 8 braucht:** ob `gh` da und
  angemeldet ist, und ob die Gegenseite dieses Release schon führt. Eine
  fehlende Voraussetzung soll auffallen, solange noch nichts geschehen ist; am
  Kopf der achten Station wären bereits drei Übersetzungsläufe und eine
  Einreichung bei Apple gelaufen. Die zweite Frage geht dabei ins Netz und die
  erste nicht. `cargo xtask bundle` und `make check` bekommen dadurch keine
  Abhängigkeit von `gh`.
- **Station 2 trägt die Hälfte, die `#![deny(unsafe_code)]` nicht trägt.** Ein
  großer Teil der `objc2`-Bindungen ist als sicher deklariert und übersetzte
  außerhalb von `appkit/` anstandslos.
- **Station 8 ist die einzige Wirkung der ganzen Kette, die über dieses Gerät
  hinausgeht und sich nicht zurücknehmen lässt.** HEAD und `refs/tags/v<version>`
  gehen in **einem** Aufruf zur Gegenseite, damit kein Zwischenzustand entsteht,
  in dem der Zweig oben steht und der Tag nicht.

Die Zugangsdaten des Entwicklerkontos erwartet Station 7 als Schlüsselbundprofil,
dessen Name in `KRK_NOTARY_PROFILE` steht. Einmalig hinterlegen:

```sh
xcrun notarytool store-credentials <Profilname> \
  --apple-id <Apple-ID> --team-id <Team-Kennung> \
  --password <app-spezifisches-Passwort>
```

Findet die Identitätssuche keine Developer-ID, aber genau eine gültige andere
Identität, läuft der Bau mit ihr durch und sagt dazu, dass die Beglaubigung ein
so signiertes Bündel nicht annehmen wird. So bleiben Bau, `lipo` und die
Signierung mit gehärteter Laufzeitumgebung auch auf einem Gerät ohne
Entwicklerkonto prüfbar.

### Nur beglaubigen

```sh
./certify-only.sh <version>      # make beglaubigen VERSION=… → cargo xtask beglaubigen
```

Für den Fall, dass der Lauf **erst an Station 7** gescheitert ist: das
universelle, mit Developer-ID und gehärteter Laufzeitumgebung signierte Bündel
liegt fertig unter `target/KRK.app`, und allein das Ticket fehlt. So geschehen am
260820, als der Upload zu Apple in einen Zeitüberlauf lief. **Ein zweites
`./release.sh` hilft hier nicht:** es übersetzte beide Ziele neu, um dasselbe
Bündel herzustellen, und reichte es ein zweites Mal bei Apple ein. An Station 1
hält es dabei nur an, wenn seit dem ersten Lauf etwas eingetragen oder geändert
wurde — `stand_pruefen` fragt allein nach einem passenden Tag auf HEAD und einem
sauberen Arbeitsbaum, und mehrere Tags auf HEAD stören sie nicht. Auch die
vierte Frage der Station greift hier nicht: ist der Lauf an Station 7
gescheitert, hat Station 8 nie eine Releaseseite angelegt, und die Vorabfrage
danach kommt durch. Der Aufwand ist der Grund für diesen Weg, nicht ein Abbruch,
auf den man sich verlassen könnte.

Geprüft wird am Bündel, das dort liegt, und an nichts sonst:

| Prüfung | Abbruch, wenn |
|---|---|
| die Versionszahl | sie von `CFBundleShortVersionString` der `Info.plist` im Bündel abweicht |
| der Signaturstand | das Bündel nicht so signiert ist, dass Apple es annimmt und es danach auf jedem Mac läuft — was `signaturstand_pruefen` (`xtask/src/beglaubigung.rs`) fragt und der Abbruch einzeln benennt |

Die erste rechtfertigt das Argument: `target/KRK.app` überlebt jede Sitzung, und
ohne sie ginge ein Bündel von vorgestern still bei Apple ein. Die zweite spart
eine sinnlose Einreichung, denn ein mit `cargo xtask bundle` gebautes Bündel
trägt eine Entwicklungsidentität und keine gehärtete Laufzeitumgebung.

**Die zweite Zeile nennt hier keine Zahl von Teilfragen**, und der Grund ist,
dass sie schon zweimal falsch geworden ist: der Doc-Kommentar von
`signaturstand_pruefen` nennt aus demselben Grund keine mehr. Wer sie braucht,
liest sie dort.

**Gebaut wird nichts**, und **weder Tag noch Arbeitsbaum werden geprüft**. Station
1 zu übergehen ist der Zweck des Wegs und zugleich seine Grenze: es ist nicht
gesagt, dass ein Tag den Stand benennt, aus dem das Bündel gebaut wurde. Wer von
Grund auf ausliefert, nimmt `./release.sh <version>`.

### Nur veröffentlichen

```sh
~/.cargo/bin/cargo xtask veroeffentlichen <version>
```

Für den Fall, dass der Lauf **erst an Station 8** gescheitert ist: das
beglaubigte Bündel liegt fertig unter `target/KRK.app`, und allein die Weitergabe
fehlt. Der Weg ist Station 8 allein, so wie `cargo xtask beglaubigen` Station 7
allein ist.

**Für diesen Weg gibt es keine Hülle**, weder ein Skript noch ein Ziel im
`Makefile`; ob er eine bekommt, liegt dem Nutzer vor
(`fusion-workbench/shared/decisions/260821-1115_*_bekommt-der-veroeffentlichungsbefehl-eine-eigene-huelle-wie-certify-only-sh.md`).
Solange es keine gibt, trägt der Aufruf den vollen Pfad zu `cargo`, denn auf
diesem Gerät steht `cargo` nicht auf dem Standard-`PATH`. Wer den Pfad lieber
einmal setzt, tut es mit `export PATH="$HOME/.cargo/bin:$PATH"`.

| Schritt | Was geschieht |
|---|---|
| `gh` prüfen | vorhanden (`gh --version` startet) und angemeldet (`gh auth status` gibt null zurück) |
| Tag prüfen | `v<zahl>` steht auf HEAD |
| Ticket prüfen | `target/KRK.app/Contents/CodeResources` beginnt mit den vier Bytes `s8ch` |
| packen | `target/KRK-<zahl>.zip` mit `ditto -c -k --keepParent`, gepackt wird der Ordner `KRK-<zahl>` aus `KRK.app` und `HowTo.md` |
| schieben | `git push origin HEAD refs/tags/v<zahl>`, ein Aufruf |
| anlegen | `gh release create v<zahl>`, öffentlich, mit dem Zip als einziger Datei |

Die drei Prüfungen stehen vorn, und das ist die Zusage des Wegs: bricht er an
einer von ihnen ab, liegt danach kein Zip da und es ist nichts geschoben. Ob das
Ticket hängt, fragt der Befehl an einer Datei und nicht bei Apple — `xcrun
stapler validate` bräuchte Netz, während hier gerade zu prüfen ist, ob das Bündel
den Nachweis *mitbringt*. Fehlt das Ticket, nennt der Abbruch
`./certify-only.sh <zahl>`; fehlt das Bündel, `./release.sh <zahl>`. **Ein
zweiter Lauf mit derselben Zahl legt nichts doppelt an:** vor dem Anlegen steht
die Existenzfrage `gh release view v<zahl>`.

**Den Arbeitsbaum prüft er nicht**, mit derselben Grenze wie beim
Nur-Beglaubigungsweg.

#### Einmal vor dem ersten Lauf: die alten Tags nachschieben

Der Befehl schiebt je Lauf genau den einen Tag, den er veröffentlicht. Die Tags
der Runden davor stehen deshalb nur lokal, solange sie niemand nachgeschoben hat.
Was fehlt, sagt der Vergleich beider Seiten; gibt er nichts aus, ist der Handgriff
getan:

```sh
comm -23 <(git tag -l | sort) \
         <(git ls-remote --tags origin | sed 's|.*refs/tags/||' | sort)
```

**Jeder ausgegebene Name ist einzeln zu prüfen und einzeln zu schieben:**

```sh
git push origin refs/tags/v<zahl>
```

`git push origin --tags` steht hier bewusst nicht. Es schiebt jeden lokalen Tag
und damit auch einen verwaisten. Ein verwaister entsteht so: `cargo xtask
version` setzt den Tag, bevor gebaut wird; scheitert danach eine Station, bleiben
Eintrag und Tag stehen, und wählt der Nutzer für den nächsten Anlauf eine andere
Zahl, sieht dieser Lauf den alten Tag nicht mehr an. Er benennt dann einen lokal
eingetragenen, nie ausgelieferten Stand. **Ein Tag, zu dem keine Releaseseite
gehört, wird nicht nachgeschoben, sondern gelöscht** — `git tag -d v<zahl>`.

Dieselbe Sammelmarke `--tags` steht in `xtask/src/git.rs` in der Liste `MARKEN`,
die das Bauwerkzeug sich selbst untersagt: aus dem Werkzeug käme sie nie hinaus.
Von Hand ist sie so wenig am Platz.

## Versionspflege

Die Version steht an **einer** Stelle: im Feld `version` unter
`[workspace.package]` der `Cargo.toml`. Jedes Mitglied erbt sie über
`version.workspace = true`.

`resources/Info.plist` trägt bei `CFBundleShortVersionString` nur den Platzhalter
`__KRK_VERSION__`. `cargo xtask bundle` ersetzt ihn beim Kopieren durch die
geerbte Version; die Quelldatei bleibt unangetastet. Findet der Bau den
Platzhalter nicht, bricht er ab und baut kein Bündel — so kann weder eine
veraltete Zahl noch ein versionsloses Bündel unbemerkt entstehen. Nachprüfen:

```sh
plutil -extract CFBundleShortVersionString raw target/KRK.app/Contents/Info.plist
```

`CFBundleVersion` in der `Info.plist` ist etwas anderes: die Baunummer. Sie steht
nirgends ein zweites Mal und wird von Hand gepflegt.

**Die Zahl, die KRK anzeigt, ist an jedem Bau dieselbe.** Sie stammt immer aus
der `Cargo.toml`, gleich ob der Bau aus einem getaggten Stand kommt oder nicht.
Die Deckung durch einen Tag hängt deshalb an der Auslieferung und nicht an jedem
Bau: ein Entwicklungsbündel darf eine Zahl zeigen, ohne dass der Tag existiert,
ein ausgeliefertes nicht.

### Versionsstufen

Wann welche der drei Zahlen steigt, misst sich an KRKs eigenen Flächen und nicht
an einer Programmierschnittstelle: KRK ist eine Anwendung und keine Bibliothek,
und die Stelle des Vertrags nehmen die Flächen ein, die der Nutzer sieht und
speichert.

- **Major** steigt, wenn KRK etwas hergibt, worauf sich der Nutzer eingerichtet
  hat: die Bedeutung eines Tastenbefehls ändert sich oder eine Kombination fällt
  weg, eine Datei unter `~/Library/Application Support/KRK/` wird nicht mehr
  gelesen, wie sie geschrieben wurde, das Mindest-Zielsystem steigt, oder ein
  Befehl des Bauwerkzeugs verschwindet oder bedeutet etwas anderes.
- **Minor** steigt bei jeder neuen Fähigkeit, also bei jeder Runde, die eine
  bringt. Ein neuer Befehl in der Tastenbelegung und ein neuer Unterbefehl des
  Bauwerkzeugs zählen dazu.
- **Patch** steigt bei Behebungen ohne neue Fähigkeit.

**Jede Auslieferung bekommt einen Tag `v<version>`, und den setzt das Werkzeug**
(`260813-1534_*_darf-das-bauwerkzeug-den-tag-setzen-und-die-auslieferung-in-einem-kommando-fahren.md`).
Der Tag bleibt ein bewusster Akt, nur liegt der Vorsatz im Auftrag und nicht in
der Hand am Argument: die Zahl folgt den drei Stufen darüber, und wer sie daraus
ableitet, darf sie vergeben — auch ein Agent, sofern er sie vor dem Lauf nennt
und die Auslieferung auf ausdrücklichen Auftrag fährt
(`260918-0842_*_wer-vergibt-die-versionszahl-und-darf-ein-agent-den-auslieferungslauf-fahren.md`).
Der Tag folgt aus der Zahl mechanisch. Verschoben wird nie einer — ein vergebener
Name hält den Lauf an.

Station 1 von `cargo xtask release` prüft, dass HEAD einen Tag mit genau diesem
Namen trägt und dass keine verfolgte Datei geändert ist; vorgemerkte und nicht
vorgemerkte Änderungen zählen gleich, gelöschte verfolgte Dateien zählen mit.
**Unbeachtete Dateien prüft sie nicht** — ein Bauergebnis, eine Notiz oder ein
Messbericht, der nie eingetragen wurde, hält die Auslieferung nicht auf. Und die
Prüfung hängt allein an `release`: `cargo xtask bundle` baut jederzeit ohne Tag,
ebenso jedes Ziel des `Makefile`, das an `bundle` hängt, und `make check` bleibt
unberührt.
