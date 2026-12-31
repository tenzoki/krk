# KRK — Bedienung

Diese Datei beschreibt die Arbeit **mit** KRK.

Sie ist kein Vollverzeichnis der Belegung. Die verbindliche Auskunft darüber,
welche Taste welchen Befehl auslöst, gibt `resources/default-keymap.toml`; in
der laufenden Anwendung gibt sie **F1**. Was hier steht, sind die Griffe, die
man sich schlecht merkt, und die Stellen, an denen die naheliegende Annahme
falsch ist.

---

## Vor dem Aktualisieren

Die neue Fassung über die alte kopieren und die alte **nicht vorher löschen**.
Werkzeuge, die eine App samt ihrer Stützdateien entfernen, nehmen KRKs
Ablageordner mit, und darin liegt alles, was sich das Programm merkt.

**Vor dem ersten Start einer neuen Fassung `secrets.txt` kopieren.** Gemeint ist
die Datei im Notizordner, ab Werk `~/krkhome/secrets.txt`, samt jeder anderen
`secrets.txt`, auf deren Inhalt es ankommt. KRK beenden, die Datei im Finder
duplizieren und die Kopie an einen Ort legen, an dem sie bleibt. Geht an der
Datei etwas schief, gibt es keinen anderen Weg zurück: auch die Kopie öffnet
allein die PIN, die beim Kopieren galt.

---

## Die Sprache

KRK spricht Deutsch, Französisch und Englisch, und welche Sprache gilt,
entscheidet macOS: aus der Sprachliste des Systems, oder aus einer eigenen Wahl
für KRK. Eine Einstellung in KRK selbst gibt es dafür nicht. Steht in der Liste
keine der drei Sprachen, spricht KRK Englisch.

Eine andere Sprache als die des Systems wählt man in den Systemeinstellungen
unter „Allgemein“ › „Sprache & Region“, im Abschnitt „Apps“: mit „+“ KRK
hinzufügen und die Sprache auswählen. Die Wahl wirkt beim nächsten Start; ein
laufendes KRK wechselt nicht, weil macOS die Sprache eines Programms beim
Start festlegt.

Mit derselben Wahl beschriftet macOS, was es selbst stellt: die Größenangaben
in der Dateiliste, in der Vorschau und in der Statuszeile, das Kontextmenü
eines Textfeldes, das Über-Fenster und die Rückfrage beim ersten Zugriff auf
einen geschützten Ordner. Menüs, Blätter, Statuszeile und Vorschau von KRK
folgen ihr, und diese beiden Hälften sind so immer einig.

Das Datumsformat in der Dateiliste und in der Vorschau folgt
dagegen voraussichtlich nicht der Sprachwahl, sondern der Region unter
„Allgemein“ › „Sprache & Region“: wer die Region Deutschland eingestellt und
KRK auf Französisch gestellt hat, sieht dann ein deutsches Datum neben
französischen Menüs. Am gebauten Programm geprüft ist das noch nicht.

Die französischen und die englischen Texte hat ein Agent übersetzt; wer eine
Stelle findet, die sich wie eine Übersetzung liest oder etwas anderes sagt als
die deutsche, meldet sie, denn durchgesehen ist bis dahin nur das Deutsche.

---

## Wo KRK seine eigenen Dateien ablegt

Alles liegt in `~/Library/Application Support/KRK/`, außerhalb des Bündels:

| Datei | Inhalt | Wer schreibt |
|---|---|---|
| `keymap.toml` | die eigene Tastenbelegung | KRK beim Verlassen der F1-Ansicht mit einer Änderung, und der Nutzer von Hand; von selbst legt KRK sie nie an, und „Auf Werkseinstellungen zurücksetzen…“ legt sie beiseite |
| `bookmarks.toml` | die Lesezeichen | KRK |
| `session.toml` | Ordner, Tabs, Sortierung, Spalten, sichtbare Bereiche, Breiten | KRK |
| `settings.toml` | Einstellungen ohne Oberfläche, heute die Terminal-Anwendung und der Ort des Notizordners | der Nutzer; KRK beim ersten Start, beim Zurücksetzen auf Werkseinstellungen und dazwischen allein den Ort des Notizordners, über „Ort wählen…“ |
| `readers.toml` | die Leseprofile der Vorschau | der Nutzer; KRK beim ersten Start und beim Zurücksetzen auf Werkseinstellungen |
| `reported.toml` | für welche Fassung die Neuerungen an den eigenen Dateien gemeldet sind; ein Vermerk früherer Fassungen über die alten Zettel bleibt darin stehen | KRK |
| `protected.toml` | ein Prüfwert, an dem KRK die gemeinsame PIN erkennt, und die Orte der Dateien `secrets.txt`, die unter ihr stehen | KRK, beim Öffnen, Anlegen und Umstellen einer `secrets.txt` |

Wer die Liste am Baum nachlesen will, liest sie an ihrer Quelle und nicht hier:

```sh
awk '/pub const ALLE: \[Datei;/,/\];/' crates/krk-core/src/ablage/pfade.rs
```

**Aufgaben, Geheimnisse, Protokolle und der Text der Quicknote liegen nicht
hier, sondern im Notizordner, ab Werk `~/krkhome/`** (siehe „Der Notizordner“
weiter unten). Ein Löschwerkzeug, das den Ablageordner mitnimmt, lässt den
Notizordner stehen; im Ablageordner selbst lässt KRK ihn deshalb gar nicht erst
einstellen. Wer KRK aus der Zeit des Notizblatts kennt, findet im Ablageordner
vielleicht noch `note-1.txt` und `note-2.txt`. KRK liest und schreibt sie nicht
und übernimmt sie auch nicht mehr in den Notizordner. Sie liegen ohne Leser da
und dürfen bleiben oder gehen.

**In `protected.toml` steht keine PIN und kein Inhalt einer `secrets.txt`.**
Die Datei entsteht, wenn KRK zum ersten Mal eine `secrets.txt` öffnet. Der
Prüfwert ist verschlüsselter leerer Text: KRK probiert an ihm aus, ob eine
eingegebene PIN die gemeinsame ist. Wer ihn hat, kann daran alle zehntausend
PINs durchprobieren, genau wie an einer `secrets.txt` selbst. Die Orte stehen im
Klartext da; wer die Datei liest, erfährt also, wo Geheimnisdateien liegen, aber
nicht, was darin steht. Von Hand trägt man hier nichts ein: ein Feld, das KRK
nicht kennt, geht beim nächsten Schreiben verloren. Ist die Datei beschädigt,
legt KRK sie als `protected.toml.beschaedigt` daneben, meldet es und erkennt die
gemeinsame PIN danach an der `secrets.txt` im Notizordner. Wer `protected.toml`
wegwirft, wird die PIN damit nicht los; davon handelt „Eine vergessene PIN“.

**`readers.toml` legt KRK beim ersten Start an und schreibt sie danach allein
auf ausdrücklichen Befehl**, beim Zurücksetzen auf Werkseinstellungen (siehe
unten). Von selbst schreibt KRK sie nie, weder überschreibend noch ergänzend,
gleich was darinsteht.

**`settings.toml` legt KRK ebenso beim ersten Start an und schreibt sie danach
an zwei Stellen.** „Ort wählen…“ im Menü „Home“ ersetzt darin allein den
Wert von `notizordner`; fehlt der Schlüssel, hängt es ihn mit einer
Kommentarzeile ans Ende. Jede andere Zeile bleibt Zeichen für Zeichen stehen,
jeder Kommentar eingeschlossen. „Auf Werkseinstellungen zurücksetzen…“ schreibt
dagegen die ganze Datei neu, als Auslieferungsfassung samt ihren Kommentaren, in
die allein der bisherige Wert von `notizordner` eingesetzt ist; die alte Fassung
legt es vorher beiseite. Ist die Datei beschädigt oder ein symbolischer
Verweis, schreibt KRK sie auf keinem der beiden Wege (siehe „Der Ort des
Notizordners“). Ein Feld, das die eigene Datei nicht nennt, kommt ohnehin aus
der Auslieferungsfassung.

**Eine neue KRK-Fassung bringt Einträge mit, die in den eigenen Dateien
fehlen.** Betroffen sind die drei von Hand gepflegten `keymap.toml`,
`settings.toml` und `readers.toml`. KRK meldet das beim ersten Start einer neuen
Fassung in der Statuszeile: je betroffener Datei die Zahl der Einträge, die nur
die Auslieferungsfassung führt, dahinter der Ordner, in dem die eigenen Dateien
liegen. Genannt sind nur Dateien mit einem Unterschied, und die Zeile kommt
**einmal je Fassung** — der zweite Start derselben Fassung zeigt sie nicht mehr.

Das Einzelne zeigt **„Neuerungen anzeigen"**, im Hauptmenü unter „Anwendung"
und ab Werk auf `opt+cmd+i`. Das Blatt nennt je Datei ihren vollen Pfad, die
Namen der Einträge nur in der Auslieferungsfassung, die Namen der Einträge nur
in der eigenen Datei und einen Satz darüber, was der Unterschied an dieser Datei
kostet. Wer eine `keymap.toml` von vor dieser Fassung hat, findet den Befehl bei
sich ohne Kürzel am Fuß der Gruppe „Anwendung": das ist zugleich das
nächstliegende Beispiel für den Fall, den das Blatt beschreibt.

**Der Preis ist bei den drei Dateien verschieden:**

| Datei | Was ein fehlender Eintrag kostet |
|---|---|
| `readers.toml` | Alles. Das Profil gibt es für KRK nicht, und die Vorschau zeigt an dem Ort, den es erkannt hätte, weiter die Metadaten. |
| `settings.toml` | Nur den erklärenden Kommentarblock. Die Einstellung selbst wirkt bereits, mit dem Wert aus der Auslieferungsfassung. |
| `keymap.toml` | Die ausgelieferten Tastenkombinationen. KRK hängt die Funktion unbelegt an: in ihrer Gruppe hinter die Funktionen, die die eigene Datei dort nennt, und fehlen mehrere, untereinander in der Folge der Auslieferung. Über das Hauptmenü bleibt sie erreichbar. |

**Der erste Weg ist der Befehl „Auf Werkseinstellungen zurücksetzen…“** im
Menü „KRK“, unmittelbar unter „Neuerungen anzeigen“. Ab Werk trägt er keine
Tastenkombination; in der F1-Ansicht steht er in der Gruppe „Anwendung“ und
lässt sich dort belegen wie jede andere Funktion. Er setzt alle drei Dateien in
einem Zug zurück, nach einer Rückfrage, in der „Abbrechen“ vorbelegt ist:
`return` und `esc` brechen ab, `cmd+return` bestätigt, ebenso ein Klick auf
„Zurücksetzen“. Danach gilt:

- Jede der drei, die dastand, liegt unverändert im Ablageordner unter ihrem
  Namen mit angehängtem Zeitstempel, etwa `readers.toml.260929-0815`. Ein
  zweiter Lauf in derselben Minute hängt `-2` an und überschreibt keine frühere
  Sicherung. Gelöscht wird keine. Die Statuszeile nennt den vollen Pfad jeder
  Sicherung und jede Datei, die nicht dastand.
- `readers.toml` steht als Auslieferungsfassung da, samt allen Kommentaren.
- `settings.toml` steht als Auslieferungsfassung da, mit einer Ausnahme: der
  Wert von `notizordner` bleibt der bisherige. **Der Notizordner und alle
  Dateien darin bleiben unberührt**; Aufgaben, Protokolle, der Text der
  Quicknote und `secrets.txt` liegen danach am selben Ort wie vorher. Auch
  `protected.toml` bleibt, wie sie ist: die gemeinsame PIN gilt weiter.
- `keymap.toml` fehlt, und es gilt die mitgelieferte Tastenbelegung. **Alle
  eigenen Tastenzuweisungen gehen damit aus dem Betrieb**; sie liegen danach
  allein in der Sicherung.
- KRK liest den neuen Stand sofort ein, ohne Neustart: Vorschau,
  Tastenbelegung, Hauptmenü und Terminal folgen ihm.

Die eigenen Zeilen holt man sich aus der Sicherung zurück, und das Blatt aus
„Neuerungen anzeigen" sagt unter „Nur in Ihrer Datei", welche das sind.

**Ist `settings.toml` beschädigt oder nicht lesbar, setzt der Befehl nichts
zurück**, und die Rückfrage geht gar nicht erst auf. Bei einer beschädigten
Datei sagt die Statuszeile:

> settings.toml ist zuerst von Hand zu berichtigen, KRK schreibt sie so nicht:
> … Nichts ist zurückgesetzt.

Aus einer solchen Datei lässt sich der Ort des Notizordners nicht übernehmen,
und `~/krkhome` an seine Stelle zu setzen, wäre ein stiller Umzug. Also zuerst
die Datei berichtigen, dann den Befehl noch einmal wählen. Ist eine der drei ein
symbolischer Verweis, bricht der Befehl ebenso vor jeder Änderung ab und nennt
die Datei.

**Der zweite Weg geht von Hand und nimmt sich eine Datei einzeln vor.** Für
`readers.toml` und `settings.toml` ist er derselbe: KRK beenden, die betroffene
Datei **beiseitelegen** und nicht löschen, KRK starten. Sie entsteht neu aus der
Auslieferungsfassung, samt allen Kommentaren darin. **Eine so neu entstandene
`settings.toml` nennt wieder den Vorgabeort `~/krkhome`**, anders als nach dem
Befehl; davon handelt „Der Ort des Notizordners“ weiter unten.

**Bei `keymap.toml` greift dieser Handgriff nicht**, denn KRK legt sie beim
Start nicht an: beiseitegelegt bleibt sie fort, und KRK arbeitet mit der
Auslieferungsbelegung. Steht die Datei gar nicht erst da, ist nichts zu tun.
Steht sie da und soll allein die Belegung zurück, führt der Weg durch die
Anwendung: in der F1-Ansicht **Auslieferungszustand** (`cmd+r`), und das
Verlassen der Ansicht schreibt `keymap.toml` mit dem Auslieferungsstand; die
eigenen Zuweisungen sind danach fort, wer sie behalten will, legt die Datei
vorher beiseite. Eine einzelne neue Funktion belegt man ohne jedes Zurücksetzen:
in der F1-Ansicht wählen, **Zuweisen** (`cmd+t`), die Kombination drücken und
die Ansicht verlassen. Das Zurücksetzen auf Werkseinstellungen wäre dafür der
falsche Weg, denn es nimmt alle eigenen Zuweisungen aus dem Betrieb.

Im Einzelnen stehen beide Wege in `README.md` unter „Neuerungen an den eigenen
Dateien übernehmen".

Außerhalb dieses Ordners schreibt KRK an genau eine feste Stelle: die
Markdown-Ausgabe der Tastenbelegung geht nach `~/Downloads/KRK-Tastenbelegung.md`,
mit festem Namen und ohne Laufnummer.

---

## Ordner, die macOS sperrt

Manche Ordner gibt macOS nur Programmen mit **Festplattenvollzugriff** heraus,
etwa `~/Pictures/Photos Library.photoslibrary`. Ohne ihn bleibt die Dateiliste
leer, und die Statuszeile meldet „macOS sperrt den Zugriff auf …“. Abhilfe:
Systemeinstellungen › Datenschutz & Sicherheit › Festplattenvollzugriff, KRK
einschalten und KRK neu starten. Fehlt dagegen das gewöhnliche Leserecht des
Ordners, meldet die Statuszeile wie bisher, dass er sich nicht lesen ließ; der
Festplattenvollzugriff hilft dann nicht.

---

## Wenn eine Platte langsam ist oder nicht antwortet

Beim Löschen, bei F2, bei F4 auf `secrets.txt`, beim Sprung auf einen Pfad und
bei der Auswahl eines Lesezeichens fragt KRK erst die Platte und tut bis zur
Antwort nichts Sichtbares. Das Fenster bleibt dabei bedienbar. Dauert die Antwort
länger als einen Augenblick, etwa auf einer getrennten Freigabe oder einer
Platte, die erst anlaufen muss, steht in der Statuszeile „wartet auf die
Platte …“. Der Satz verschwindet, sobald die Antwort da ist oder der Befehl durch
etwas anderes abgelöst ist, auch wenn die Platte nie antwortet. Erneutes Drücken
macht nichts schneller, und abbrechen lässt sich das Warten nicht.

Was geschieht, wenn du inzwischen etwas anderes getan hast, hängt vom Befehl ab:

- **Sprung auf einen Pfad:** Hast du im selben Dateifenster den Tab oder den Ordner
  gewechselt oder einen neuen Pfad eingegeben, geschieht mit der alten Antwort
  nichts mehr. Was du im anderen Dateifenster tust, stört ihn nicht.
- **Lesezeichen:** Hast du eine andere Zeile der Leiste gewählt, das Dateifenster,
  den Tab oder den Ordner gewechselt, geschieht mit der alten Antwort nichts mehr,
  und ebenso, wenn sie kommt, während ein Dialog offen ist. Ein Klick auf dieselbe
  Zeile fragt neu.
- **F4 auf `secrets.txt`:** Hast du im Editor inzwischen etwas anderes geöffnet oder
  neu geladen oder die Quicknote aufgemacht, geschieht mit der alten Antwort nichts
  mehr. Ein Wechsel im Dateifenster stört nicht: die Frage nach der PIN, oder ob
  KRK die Datei verschlüsseln darf, geht dann trotzdem noch auf.
- **Löschen:** Die Frage, ob du löschen willst, kann auch dann noch aufgehen,
  wenn die Platte erst viel später antwortet und du längst woanders bist. Sie nennt,
  was gelöscht würde, und ohne deine Zustimmung geschieht nichts. Allein ein neuer
  Löschbefehl löst den alten ab, und solange er das nicht getan hat, bleibt auch der
  Satz stehen. Ist bei der Antwort schon ein anderer Dialog offen, sagt die
  Statuszeile das, und du gibst den Befehl neu.
- **F2:** Was F2 auf der Platte schon angelegt hat, bleibt angelegt, und die
  Statuszeile sagt es dir auch später noch. Hast du inzwischen etwas anderes getan,
  springt KRK aber nicht mehr in den Notizordner.

---

## Zurück und vor im Tab

**`cmd+left` stellt den Tab auf den Ort zurück, den er vorher zeigte, und
`cmd+right` geht denselben Weg wieder vor**, wie in einem Browser. Im Menü
„Navigation“ heißen die zwei Befehle „Zum vorigen Ort des Tabs“ und „Zum
nächsten Ort des Tabs“.

- **Jeder Tab hat seinen eigenen Verlauf.** Hinein kommt jeder Ortswechsel, gleich
  auf welchem Weg: Hineingehen, Aufsteigen, Lesezeichen, Pfadeingabe, ein Ordner
  auf einem Server, ein Archiv. Ausgewählt ist nach der Rückkehr der Eintrag, der
  beim Verlassen ausgewählt war.
- **Gehst du zurück und dann woandershin, fällt der Weg nach vorn weg.** Am Ende
  des Verlaufs tut die Taste nichts.
- Ein neuer Tab beginnt mit leerem Verlauf, ein Neustart ebenso. Je Richtung
  behält ein Tab die letzten 100 Orte.
- Gibt es einen Ordner inzwischen nicht mehr, sagt das die Statuszeile, und du
  kannst weiter zurück- oder vorgehen.

**In Textfeldern und im Editor bewegen beide Tasten wie gewohnt die Schreibmarke**
an Anfang und Ende der Zeile; die Befehle wirken allein im Dateifenster. Damit das
so bleibt, zeigen die zwei Menüeinträge ihr Kürzel nicht an.

**Mit einer eigenen `keymap.toml` tragen die zwei Befehle keine Taste.** Weise sie
einzeln zu: **F1**, „Zum vorigen Ort des Tabs“ wählen, **Zuweisen** (`cmd+t`),
`cmd+left` drücken, dasselbe für „Zum nächsten Ort des Tabs“ mit `cmd+right`, und
die Ansicht mit „Fertig“ (`cmd+return`) verlassen. Deine übrige Belegung bleibt.

---

## Der Dateilistenfilter

Jedes Zeichen, das im Dateifenster getippt wird und keiner Funktion gehört,
hängt an den Filtertext des **sichtbaren Tabs** an, und die Liste zeigt nur
noch, was passt. Der Filtertext gehört dem Tab: ein zweiter Tab hat seinen
eigenen, und ein Ordnerwechsel lässt ihn stehen.

Aufgenommen wird, was ein Dateiname tragen kann. Steuerzeichen fallen weg, die
Zeichen der Funktionstasten auch, und der Schrägstrich ebenfalls, denn die
Namensspalte hängt ihn an jeden Ordner als Anzeige an und kein Eintrag heißt so.
Ein abgewiesenes Zeichen lässt den Filtertext unverändert; eine begonnene Suche
übersteht damit einen Anschlag, der keine Suche sein kann.

**`*` ist das eine Sonderzeichen** und steht für eine beliebige, auch leere
Zeichenfolge. Mehrere sind erlaubt und zwei nebeneinander bedeuten dasselbe wie
eines. Kein `?`, keine Zeichenklassen, kein Entkommen. Der Vergleich bleibt an
beiden Enden ungebunden: `abc` trifft an jeder Stelle des Namens, und ein `*`
am Anfang oder am Ende verankert nichts. Groß- und Kleinschreibung sind egal,
Umlaute werden nicht gefaltet.

**`cmd+f` hängt die Zwischenablage an den Filtertext an**, aber nicht so, wie
sie dort steht. Vom Text bleibt das letzte Stück nach dem letzten Schrägstrich,
Prozentzeichen aufgelöst, und daraus fällt jedes Zeichen, das die Zeichenregel
abweist, samt dem Doppelpunkt. Mehrzeiliger Text und mehrere Dateiverweise
werden ganz abgewiesen statt halb übernommen; die Statuszeile sagt es. Der
Doppelpunkt fällt dabei **nur** beim Einfügen: wer ihn tippt, bekommt ihn, denn
ein POSIX-Name trägt ihn.

Dieselbe Taste sucht im Editor im Text, und das ist kein Widerspruch: welche
der beiden Bedeutungen greift, entscheidet der Fokus. `cmd+v` tut im
Dateifenster nichts; die Kombination ist für das Einfügen einer Datei
reserviert, das eine spätere Fassung bringt. Bis zur Fassung vom 260907 lag das
Einfügen in den Filtertext auf `cmd+v`.

**`Esc` leert den Filtertext, aber erst im letzten Rang.** Steht ein Blatt,
schließt Esc das Blatt. Ist im Editor eine Zelle der Aufgabentabelle offen,
verwirft Esc das dort Getippte (siehe „Der Notizordner“). Läuft eine
Dateioperation, bricht Esc sie ab. Erst danach fällt der Filter, und dann trifft er den sichtbaren Tab des **aktiven**
Dateifensters, gleich wo der Fokus gerade steht.

**Die Rückschritt-Taste bedeutet zweierlei, und die Unterscheidung ist keine
Bequemlichkeit.** Nackt liegt sie auf „In den Papierkorb räumen":

| Lage | Was die nackte Rückschritt-Taste tut |
|---|---|
| Ein Filtertext steht | das letzte Zeichen fällt weg |
| Kein Filtertext, frischer Druck | Rückfrage, dann in den Papierkorb |
| Kein Filtertext, gehaltene Taste, die den Filter eben geleert hat | gar nichts |
| Kein Filtertext, gehaltene Taste, die nie einen sah | Rückfrage, dann in den Papierkorb |

Die dritte Zeile ist der Grund für die ganze Regel: ein gehaltener Rückschritt
trägt nicht über die Grenze, an der der Filtertext leer wird. `cmd+delete` und
`f8` gehen an dieser Unterscheidung vorbei und räumen in jeder Lage.

**An einem Ort ohne Papierkorb löscht derselbe Befehl endgültig, nach einer
eigenen Rückfrage.** Das betrifft jeden Ordner auf einem Server (siehe „Ordner
auf einem Server“ unter „Verbindungen“), jeden Ordner in einem Archiv (siehe
„Archive im Dateifenster“) und eine eingehängte Freigabe, die
keinen Papierkorb führt, etwa über `smb`. Die Rückfrage sagt dann „endgültig
löschen“ und dass sich nichts zurückholen lässt, die Schaltfläche heißt
„Endgültig löschen“, und vorbelegt ist „Abbrechen“: Return und Esc brechen ab,
`cmd+return` löscht. Bis zur Fassung vom 261016 meldete KRK an solchen Orten
nur, dass nichts gelöscht wurde. Ein Ort mit Papierkorb geht unverändert den
Weg in den Papierkorb. **Kann KRK nicht feststellen, ob ein Ort einen
Papierkorb führt**, etwa weil sich der angezeigte Ordner nicht auflösen lässt,
erscheint dieselbe endgültige Rückfrage, mit eigenem Text: sie sagt, dass KRK
es nicht feststellen konnte und deshalb endgültig gelöscht wird, und behauptet
keinen Ort ohne Papierkorb. Schaltfläche und Vorbelegung sind dieselben, und
`cmd+return` löscht endgültig. Bis zur Fassung vom 261019 löschte KRK in
diesem Fall nichts und sagte das in der Statuszeile.

**Die zwei Ankreuzfelder der Bereichsleiste am Fensterfuß gelten dem sichtbaren
Tab, nicht dem Fenster.** „Deep" dehnt die Suche auf den Unterbaum aus und
**steht ab Werk auf ein**. „Content" liest zusätzlich den Text der Dateien und
steht ab Werk auf aus. **Beide greifen ab drei getippten Zeichen**, ein `*`
zählt dabei nicht mit: unter drei Zeichen filtert KRK flach und allein über die
Namen des angezeigten Ordners, ab drei Zeichen steigt es in den Unterbaum ab und
liest — mit „Content" — den Text. Die Liste springt am dritten Zeichen deshalb
sichtbar um; das ist so gewollt und keine Störung. Keiner der beiden Schalter
trägt ab Werk eine Tastenkombination; sie stehen in der Bereichsleiste und im
Hauptmenü, und wer eine Taste will, weist sie in der Belegungsansicht zu.

---

## Dateien und Ordner kopieren (`cmd+c`, `cmd+x`)

**Mit dem Fokus in der Dateiliste legt `cmd+c` die Einträge selbst in die
Zwischenablage**, Dateien wie Ordner, ebenso „Bearbeiten › Kopieren“. Betroffen
sind die markierten Einträge, ohne Markierung der Eintrag unter der Auswahl.
Die Statuszeile nennt, was abgelegt ist, etwa „kopiert: Bericht.pdf“ oder „3
Einträge kopiert“.

**Was beim Einfügen mit `cmd+v` entsteht, entscheidet das Programm, in das man
einfügt.** KRK legt die Einträge in derselben Form ab wie der Finder:

- **im Finder** entstehen Kopien der Dateien und Ordner im Zielordner,
- **in Mail und anderen Programmen, die Dateien annehmen**, kommen sie als
  Anhang oder eingefügte Datei an,
- **in einem Textfeld** stehen die Namen, einer je Zeile.

**`cmd+x` legt dasselbe ab wie `cmd+c`**, und die Statuszeile sagt dazu
„verschieben tut das Ziel (Finder: opt+cmd+v)“. KRK selbst verschiebt und
entfernt dabei nichts: im Finder verschiebt `opt+cmd+v` die Einträge, ein
gewöhnliches `cmd+v` kopiert sie.

**In einem Archiv und in einem Ordner auf einem Server geht das nicht**; die
Statuszeile sagt es, und die Zwischenablage bleibt, wie sie war (siehe
„Archive im Dateifenster“ und „Ordner auf einem Server“).

**Pfade als Text kopieren zwei andere Befehle:** `shift+cmd+c` kopiert die
Pfade der betroffenen Einträge, `opt+cmd+c` den Pfad des angezeigten Ordners.
Sie legen allein Text ab, und ein Einfügen im Finder legt deshalb keine Datei
an.

---

## Eine Datei duplizieren

**Der Eintrag steht allein im Menü der rechten Maustaste über der Dateiliste**
und heißt „Duplizieren…“, zwischen „Unzip“ und „Auswerfen“. Eine Taste
trägt er nicht, und im Hauptmenü steht er nicht; in der Belegungsansicht (F1)
findet man ihn deshalb auch nicht, denn er ist keine Funktion, die sich einer
Taste zuweisen ließe.

**Er wirkt auf genau eine gewöhnliche Datei.** Betroffen ist, worauf auch `f5`
und `f6` wirken: die markierten Einträge, sonst die ausgewählte Zeile, und ein
Rechtsklick auf eine unmarkierte Zeile rückt die Auswahl vorher auf diese
Zeile. Ist das keine einzelne gewöhnliche Datei, geht kein Blatt auf, und die
Statuszeile sagt, warum:

| Lage | Statuszeile |
|---|---|
| nichts markiert und nichts ausgewählt | „nichts zu duplizieren: nichts markiert und nichts ausgewählt“ |
| mehrere Einträge markiert | „nichts zu duplizieren: es sind mehrere Einträge markiert, und dupliziert wird genau eine Datei“ |
| ein Ordner | „nichts zu duplizieren: „<name>“ ist ein Ordner, und dupliziert wird allein eine gewöhnliche Datei“ |
| eine Verknüpfung | „nichts zu duplizieren: „<name>“ ist eine Verknüpfung, und dupliziert wird allein eine gewöhnliche Datei“ |

Was die Liste als Datei führt und keine ist, etwa eine benannte Röhre, weist
erst der Vorgang selbst ab, mit dem Grund „keine gewöhnliche Datei“ in der
Liste der übersprungenen Einträge.

**Das Blatt fragt „Wie soll das Duplikat heißen?“** Im Feld steht der alte
Name, ganz ausgewählt: das erste getippte Zeichen ersetzt ihn samt Endung, und
wer nur den Stamm ändern will, setzt die Einfügemarke vorher mit einer
Pfeiltaste oder einem Klick ins Feld. Die Schaltflächen heißen „Duplizieren“
und „Abbrechen“; die Eingabetaste bestätigt, `Esc` schließt das Blatt, und
angelegt ist dann nichts.

**Was kein Name ist, lässt das Blatt nicht bestätigen.** Bei einem leeren
Namen, einem Namen mit Schrägstrich und bei `.` und `..` bleibt „Duplizieren“
abgeschaltet, die Eingabetaste tut nichts, und die Zeile unter dem Feld nennt
den Grund: „der Name ist leer“, „ein Name darf keinen Schrägstrich enthalten“,
„'.' und '..' sind keine Namen“. Leerzeichen an beiden Enden des Namens fallen
weg.

**Ein vergebener Name überschreibt nichts.** Ob der Name frei ist, prüft KRK
nicht vorher; das entscheidet der Datenträger beim Anlegen. Ist der Name
vergeben, geht dasselbe Blatt erneut auf, mit dem zuletzt versuchten Namen im
Feld und dem Grund „es gibt schon einen Eintrag namens „<name>““ darunter. Das
gilt auch für den unveränderten alten Namen, den häufigsten Fall, wenn die
Eingabetaste zu früh fällt, und auf einem Mac-Datenträger in der Vorgabe auch
für einen Namen, der sich vom vorhandenen nur in der Groß- und Kleinschreibung
unterscheidet. Das Blatt geht so oft wieder auf, wie ein vergebener Name
genannt wird; „Abbrechen“ oder `Esc` beenden den Vorgang, und die vorhandene
Datei ist danach unverändert.

**Das Duplikat entsteht im selben Ordner wie die Datei**, und danach steht die
Auswahl auf ihm. Blendet ein Filtertext das Duplikat aus, bleibt die Auswahl,
wo sie war.

**Das Duplizieren ist ein Vorgang wie das Kopieren.** Die Statuszeile zeigt
„Duplizieren“ mit dem Fortschritt, und `Esc` bricht ab, ohne eine halbe Datei
zu hinterlassen. Jeder andere Fehlschlag, etwa fehlende Rechte, ein voller
Datenträger oder eine inzwischen verschwundene Datei, öffnet das Blatt nicht
erneut, sondern steht mit seinem Grund in der Liste der übersprungenen
Einträge, die nach dem Vorgang aufgeht.

---

## Archive im Dateifenster

**Ein Archiv lässt sich im Dateifenster betreten wie ein Ordner.** Betreten
werden Dateien mit diesen Endungen, ohne Rücksicht auf Groß- und
Kleinschreibung:

| Endung | Was das Fenster zeigt | Schreiben |
|---|---|---|
| `.zip` | den Inhalt des Zip | ja |
| `.tar` | den Inhalt des tar | ja |
| `.tar.gz`, `.tgz` | den Inhalt des gepackten tar | ja |
| `.gz` (ohne `.tar` davor) | eine einzige Datei | nein, allein lesbar |

Andere Formate betritt KRK nicht, auch nicht Abkömmlinge des Zip wie `.jar`,
`.docx` oder `.epub`, und ebenso wenig `.tar.bz2`, `.tar.xz`, `.7z` oder
`.rar`. **Ob eine Datei betreten wird, entscheidet allein ihre Endung.** Trägt
eine Datei die Endung, ist aber kein solches Archiv, betritt KRK sie trotzdem
und sagt in der Statuszeile, dass sie kein lesbares Archiv im genannten Format
ist, und warum.

**Hinein mit Pfeil rechts oder einem Doppelklick, hinaus mit Pfeil links.**
Pfeil links (oder `cmd+up`) geht im Archiv einen Ordner höher und an der
obersten Ebene zurück in den Ordner, in dem das Archiv liegt; dort steht die
Auswahl dann auf der Archivdatei. Eine Verknüpfung auf ein Archiv wird ebenso
betreten, wenn ihr eigener Name oder der Name ihres Ziels die Endung trägt,
also auch `aktuell`, das auf `paket-1.2.zip` zeigt. **`return` öffnet ein Archiv weiter mit dem Standardprogramm**, also
mit dem Archivprogramm des Systems, so wie `return` einen Ordner im Finder
öffnet und nicht betritt. Der Fenstertitel nennt das Archiv und den Ordner
darin als `/pfad/zum/archiv.zip:/ordner/darin`.

Ein großes Archiv zeigt seinen Inhalt erst, wenn KRK sein Inhaltsverzeichnis
gelesen hat; bei einem `.tar.gz` heißt das, einmal durch das ganze Archiv. KRK
bleibt dabei bedienbar. Danach merkt es sich das Verzeichnis, solange sich die
Datei nicht ändert, und das Betreten eines Unterordners kostet nichts mehr.

**Eine `.gz`-Datei zeigt genau einen Eintrag**: ihren Namen ohne `.gz`
(`bericht.txt.gz` zeigt `bericht.txt`), mit der entpackten Größe. Diesen
Eintrag kann man herauskopieren, und er kommt dabei entpackt an. Mehr geht in
einer `.gz`-Datei nicht: Hineinkopieren, Verschieben, Umbenennen, Anlegen und
Löschen sind dort ausgegraut, ein Kopieren aus dem anderen Fenster in ein
solches Fenster meldet „Dieses Archiv ist allein lesbar.“, und einen Abwurf aus
dem Finder nimmt es nicht an.

**Was im Archiv geht:**

- **Herauskopieren** (`f5`) ins andere Dateifenster, lokal oder auf einen
  Server. Ordner kommen samt Inhalt heraus, mit Rechten und Änderungszeit;
  eine Verknüpfung im Archiv wird am Ziel wieder eine Verknüpfung. Für einen
  vorhandenen Namen am Ziel gilt dasselbe Blatt wie bei jedem Kopieren.
- **Hineinkopieren** (`f5`) aus dem anderen Dateifenster, lokal, von einem
  Server oder aus einem anderen Archiv, und durch Ziehen aus dem Finder auf
  das Archivfenster; auf eine Ordnerzeile gezogen, landet es in diesem Ordner
  im Archiv, wie in einem Ordner auf dem Mac. Eine benannte Röhre, ein Socket
  oder ein Gerät in einem Ordner auf dem Mac kommt nicht ins Archiv; die
  Abschlussliste nennt es, der Rest kommt an, und ein Verschieben lässt den
  Ordner dann stehen. Steht der Name im Archiv schon, fragt dasselbe Blatt wie
  lokal: „Überschreiben“ ersetzt den Eintrag, bei einem Ordner samt Inhalt,
  „Umbenennen“ nimmt einen freien Namen, „Überspringen“ lässt aus, und Ordner
  auf Ordner führt ohne Frage zusammen. **Alle diese Fragen kommen, bevor KRK
  das erste Byte schreibt.**
- **Verschieben** (`f6`) in jede dieser Richtungen. Innerhalb desselben
  Archivs hängt KRK nur die Namen um. **Die Quelle wird erst entfernt, wenn ihr
  Inhalt vollständig am Ziel steht**: beim Verschieben in ein Archiv also erst
  nachdem das Archiv fertig geschrieben ist. **Beim Verschieben aus einem
  Archiv entfernt KRK die Einträge dort am Ende, in einem Umbau je
  Quellarchiv**, und allein die, die vollständig angekommen sind. Scheitert
  dieser letzte Umbau, stehen die Einträge doppelt da, am Ziel und weiter im
  Archiv, und nicht nirgends; die Abschlussliste nennt sie. Dasselbe gilt,
  wenn ein anderes Programm das Archiv ersetzt hat, während KRK kopierte:
  dann entfernt KRK darin nichts.
  **Aus einem Ordner auf dem Mac, der ins Archiv verschoben wird, entfernt KRK
  allein, was beim Zusammenstellen darin stand**, Datei für Datei und nur,
  wenn sie seitdem unverändert ist. Was während einer Rückfrage oder des
  Schreibens in den Ordner kommt oder sich dort ändert, bleibt stehen, mit
  ihm der Ordner, und die Abschlussliste nennt beides.
  **Das Archiv selbst oder einen Ordner, in dem es liegt, nimmt das Archiv
  nicht auf**, weder beim Kopieren noch beim Verschieben; die Abschlussliste
  sagt „das Ziel liegt in der Quelle“.
- **Umbenennen** (`shift+f6`), **neuer Ordner** (`f7`) und **neue Datei**
  (`ctrl+cmd+n`). Ein vergebener Name wird nie überschrieben, und die
  Statuszeile meldet ihn wie in einem lokalen Ordner.
- **Löschen ist endgültig**, denn ein Archiv hat keinen Papierkorb. `delete`,
  `cmd+delete` und `f8` führen gleich zur Rückfrage „endgültig löschen“, die
  den Ort als `/pfad/zum/archiv.zip:/ordner/darin` nennt; vorbelegt ist
  „Abbrechen“.
- **Der Filtertext** filtert über die Namen des angezeigten Ordners im Archiv.

**Wie KRK in ein Archiv schreibt, und was das kostet.** KRK öffnet das Archiv
nie zum Schreiben. Jede Änderung schreibt ein vollständiges neues Archiv unter
einem Zwischennamen `.krk-umbau-…` neben das alte, in denselben Ordner, und
ersetzt das alte erst ganz am Ende in einem Schritt. Daraus folgt:

- **Bei einem Abbruch (`Esc`) oder einem Fehler bleibt das Archiv unverändert**,
  auch mit den Einträgen, die bis dahin schon geschrieben waren; der
  Zwischenname verschwindet wieder. Das ist anders als beim lokalen Kopieren,
  nach dem stehen bleibt, was fertig ist. Die Abschlussliste sagt „das Archiv
  ist unverändert geblieben“. Kommt der Abbruch erst, nachdem das neue Archiv
  an die Stelle des alten getreten ist, hält er nichts mehr auf: der Vorgang
  endet als fertig, und die Abschlussliste sagt „der Abbruch kam erst nach
  dem Ersetzen; das Archiv ist geändert“.
- **Jede Änderung schreibt das ganze Archiv neu**, auch wenn sie nur einen
  Namen ändert. Bei einem großen `.tar.gz` heißt das einmal ganz entpacken und
  ganz neu packen; ein Zip kopiert die unveränderten Einträge, ohne sie neu zu
  packen. Der Ordner des Archivs braucht dafür vorübergehend so viel freien
  Platz wie das neue Archiv, und KRK braucht dort Schreibrecht; das
  Schreibrecht an der Archivdatei allein genügt nicht. **Ohne Schreibrecht an
  der Archivdatei ändert KRK sie nicht**, auch wenn der Ordner beschreibbar
  ist: eine Datei, die mit `chmod a-w` oder über „Informationen“ gegen
  Änderungen gesperrt ist, bleibt, wie sie ist, und die Abschlussliste sagt
  „die Archivdatei ist schreibgeschützt“.
- **Beim Ersetzen geht verloren, was an der alten Datei hing**: Finder-Etiketten
  und andere erweiterte Attribute, Zugriffslisten und das Erstellungsdatum der
  Archivdatei. Die Rechte der Datei bleiben. Ein harter Verweis auf das Archiv
  zeigt danach weiter auf die alte Fassung. Eine Verknüpfung auf das Archiv
  bleibt eine Verknüpfung, geschrieben wird an ihrem Ziel.
- **Ändert ein anderes Programm das Archiv, während KRK es umbaut**, ersetzt
  KRK es nicht und meldet „das Archiv hat sich während der Änderung von außen
  geändert“. Ganz schließen lässt sich das nicht: was ein anderes Programm im
  allerletzten Augenblick vor dem Ersetzen schreibt, geht verloren.
- **Stürzt KRK mitten im Umbau ab**, bleibt der Zwischenname `.krk-umbau-…`
  als versteckte Datei im Ordner des Archivs liegen; KRK räumt ihn nicht auf,
  und man kann ihn löschen.
- **Ein Archiv mit Einträgen, die die Liste verdeckt, ändert KRK nicht**: der
  frühere von zwei Einträgen gleichen Namens, eine Datei, die einem
  gleichnamigen Ordner weichen muss, und ein Eintrag hinter einer Verknüpfung
  im selben Archiv. Jede Änderung endet dort mit „das Archiv trägt Einträge,
  die die Liste verdeckt, etwa zwei gleichen Namens, und wird nicht geändert“;
  herauskopieren lässt sich, was die Liste zeigt. Sonst ließe jede Änderung
  die verdeckten Einträge fallen, auch an ganz anderer Stelle, oder ein
  Löschen holte den früheren wieder hervor.
- **Ein tar mit harten Verweisen ändert KRK ebenso nicht** und meldet „das tar
  trägt harte Verweise und wird nicht geändert“: ein harter Verweis hat keine
  eigenen Daten, und ein Löschen oder Umbenennen seines Ziels ließe ihn ins
  Leere zeigen.
- **Eine Datei über 4 GiB** kommt in ein Zip in der ZIP64-Form, beim
  Hineinkopieren wie beim Zippen über das Kontextmenü.

**Was im Archiv nicht geht, oder nur zum Teil:**

- **Ausgegraut** sind dort „Terminal öffnen“, „Im Terminal bearbeiten“,
  „Mit dem Standardprogramm öffnen“, beide Pfadkopien, „Bearbeiten“, das
  Stapelumbenennen und die
  Schalter „Deep“ und „Content“, dazu mit dem Fokus im Dateifenster „Teilen“,
  „Lesezeichen anlegen“ und der Rundweg (`cmd+e`). In einer `.gz`-Datei kommen
  Verschieben, Papierkorb, Umbenennen und die zwei Anlegebefehle dazu.
- **Das Kontextmenü graut nichts aus**, sondern meldet: „Öffnen mit“, Zippen,
  Entpacken, Duplizieren, „Im Finder öffnen“, „Im Finder anzeigen“ und
  „Auswerfen“ sagen in der Statuszeile „Das geht in einem Archiv nicht.“
  Dasselbe sagen `cmd+c` und `cmd+x`, die aus einem Archiv keine
  Dateiverweise ablegen, und ein Doppelklick auf eine Datei im Archiv. Aus
  einem Archivfenster lässt sich nichts in den Finder ziehen.
- **Die Vorschau** zeigt eine Datei im Archiv wie dieselbe Datei auf dem Mac:
  Text bis 1 MB, Markdown gerendert, Quelltext eingefärbt, ein Bild als Bild,
  und eine `.jsonl` Datensatz für Datensatz, über 1 MB mit ihrem Anfang. KRK
  liest dafür den Anfang des Eintrags aus dem Archiv und entpackt nichts auf
  die Platte; bei einem `.tar.gz` heißt das, bis zu diesem Eintrag durch das
  Archiv. Für einen verschlüsselten Eintrag, ein PDF, einen Text über 1 MB und
  alles, was kein Text ist, zeigt sie Name, Größe, Änderungszeit und Typ aus
  der Liste, ebenso für einen Ordner. Den Inhalt einer `secrets.txt` zeigt sie
  auch hier nicht, sondern den Satz „KRK zeigt den Inhalt von secrets.txt hier
  nicht. Kopiere die Datei aus dem Archiv heraus und öffne sie dann mit F4.“
  Bearbeiten lässt sich eine Datei im Archiv nicht; dafür kopiert man sie heraus. Der Git-Bereich fragt einen
  Ordner in einem Archiv nicht.
- **Ein Archiv in einem Archiv** lässt sich nicht betreten; die Statuszeile
  sagt „erst herauskopieren“, und herauskopiert lässt es sich betreten.
- **Ein Archiv auf einem Server** lässt sich nicht betreten; die Statuszeile
  sagt „erst herunterkopieren“.
- **Verschlüsselte Zips** zeigt KRK mit allen Einträgen, kann aber keinen
  verschlüsselten Eintrag herauskopieren und schreibt in ein solches Archiv
  nicht hinein: jede Änderung endet mit „das Archiv trägt verschlüsselte
  Einträge und wird nicht geändert“. Ebenso nicht heraus kommen Einträge, die
  mit einem Verfahren gepackt sind, das KRK nicht entpackt (etwa bzip2, LZMA,
  zstd oder Deflate64), und aus einem tar harte Verweise und Gerätedateien; die
  Abschlussliste nennt jeden mit seinem Grund.
- **Unsichere Namen**, etwa mit `..`, zeigt KRK nicht; die Statuszeile nennt
  ihre Zahl. Ein Name mit `/` am Anfang erscheint ohne ihn. Ein solcher
  Eintrag hält eine Änderung nicht auf und bleibt dabei unverändert im Archiv.
- **Ein tar mit einem Namen oder einer Zusatzangabe über 16 MiB** gilt als
  kaputt und lässt sich nicht betreten; die Statuszeile nennt den Grund. So
  kann ein kleines `.tar.gz` KRK nicht dazu bringen, Gigabytes in den Speicher
  zu lesen.
- **Ein Zip ohne Zeitangaben**, wie es manche Programme unter Windows packen,
  zeigt seine Einträge mit dem Datum 1. Januar 1970.

**Änderungen von außen erscheinen von selbst**: ein Archivtab beobachtet den
Ordner, in dem die Archivdatei liegt, über eine Verknüpfung betreten auch den
Ordner ihres Ziels, und liest das Archiv neu, wenn sie sich ändert. Gibt es den angezeigten Ordner danach im Archiv nicht mehr, geht der
Tab auf den nächsten vorhandenen Ordner darüber, notfalls auf die oberste
Ebene; gibt es die Archivdatei nicht mehr, in den Ordner, in dem sie lag. Die
Statuszeile nennt beide Male, was fehlt und was jetzt gezeigt wird. **Nach
einem Neustart steht ein Tab, der ein Archiv zeigte, im Ordner
der Archivdatei** und nicht mehr im Archiv; hinein geht es wieder mit Pfeil
rechts. Die Pfadeingabe (`shift+cmd+g`) in einem Archivtab nimmt einen Pfad auf
dem Mac und verlässt damit das Archiv; vorbelegt ist der Pfad der Archivdatei.

---

## SQLite-Datenbanken im Dateifenster

**Eine SQLite-Datenbank lässt sich im Dateifenster betreten wie ein Archiv,
allein zum Durchsehen.** Betreten werden Dateien mit den Endungen `.sqlite`,
`.sqlite3`, `.db` und `.db3`, ohne Rücksicht auf Groß- und Kleinschreibung.
Auch hier entscheidet allein die Endung: eine `.db`, die keine
SQLite-Datenbank ist, etwa ein `Thumbs.db` von Windows, betritt KRK trotzdem,
und die Statuszeile sagt „Thumbs.db ist keine lesbare SQLite-Datenbank: die
Datei hat nicht das Format von SQLite“, vor dem Namen der volle Pfad.

**Hinein mit Pfeil rechts oder einem Doppelklick, hinaus mit Pfeil links**,
wie bei einem Archiv. **`return` öffnet die Datenbank weiter mit dem
Standardprogramm.** Der Fenstertitel nennt sie als
`/pfad/zur/datei.db:/name`.

**Was das Fenster zeigt:**

- Jede **Tabelle** und jede **Sicht** der Datenbank steht als Eintrag an der
  obersten Ebene, auch die inneren Tabellen, deren Name mit `sqlite_` beginnt.
  Indizes und Trigger stehen nicht da, Unterordner gibt es keine. Ein Name
  mit `/` oder `..` erscheint nicht; die Statuszeile nennt die Zahl.
- **Die Spalte „Größe“ zählt Zeilen und nicht Bytes**: für eine Tabelle steht
  dort „3 Zeilen“, für eine Sicht `--`, ebenso für eine Tabelle, deren Zeilen
  KRK nicht zählen kann, etwa eine virtuelle Tabelle. Auch der
  Markierungsstand unten zählt in einer Datenbank Zeilen.
- **Die Vorschau zeigt eine Tabelle als Tabelle**, so wie eine TSV-Datei,
  mit einer Kopfzeile „Tabelle · 3 Zeilen · 2 Spalten“ und den Spaltennamen
  in der ersten Zeile. Ergibt die Tabelle mehr als 1 MB Text, zeigt sie die
  vollständigen Zeilen dieses ersten MB, und die Kopfzeile sagt, wie viele
  von wie vielen Zeilen gezeigt sind.
- **Eine Sicht zeigt die Vorschau als ihren SQL-Text**, eingefärbt. KRK führt
  eine Sicht nie aus, auch nicht für die Vorschau.
- Eine Datenbank-Datei, die nicht betreten ist, zeigt in der Vorschau wie
  bisher ihre Angaben.

**Herauskopieren** (`f5`) ins andere Dateifenster, auf den Mac, auf einen
Server oder in ein Zip oder tar, legt eine Datei an:

| Eintrag | Datei am Ziel | Inhalt |
|---|---|---|
| Tabelle `kunden` | `kunden.tsv` | eine Zeile mit den Spaltennamen, dann jede Zeile, getrennt mit Tabulator |
| Sicht `offen` | `offen.sql` | der SQL-Text der Sicht |

Die Zeilen kommen in der Reihenfolge, in der die Datenbank sie liefert.
**Die Ausfuhr ist nicht verlustfrei**: ein leerer Wert (`NULL`) steht als
`NULL` da und ist von einer Zelle mit dem Text `NULL` nicht zu unterscheiden,
und ein Binärwert (BLOB) steht als Platzhalter wie `[BLOB, 512 Bytes]`, ohne
seinen Inhalt. Beide Wörter folgen der Sprache der Oberfläche. Beim Kopieren
in ein Zip oder tar liest KRK eine Tabelle zweimal, einmal, um die Länge zu
zählen, die das Archiv vorab braucht, und einmal zum Schreiben; eine große
Tabelle dauert dort also doppelt so lange.

**KRK schreibt nichts in eine Datenbank.** Hineinkopieren, Verschieben,
Umbenennen, Anlegen und Löschen gehen dort nicht. Die Befehle sind
ausgegraut, das Kontextmenü sagt „Das geht in einer Datenbank nicht.“, und
ein Kopieren aus dem anderen Fenster, ein Abwurf oder ein Löschen in einer
Datenbank weist KRK ab; die Statuszeile sagt dabei „Diese Datenbank ist
allein lesbar.“.

**Was beim Lesen an der Datei geschieht.** KRK öffnet eine Datenbank allein
lesend. Die Datenbankdatei selbst und ein danebenstehendes `-wal` bleiben
dabei Byte für Byte, wie sie sind, und KRK legt neben der Datenbank weder
`-wal` noch `-journal` an. **Ein leeres `-wal` ohne `-shm` liest KRK
unveränderlich und legt nichts an; ein nicht leeres `-wal` ohne `-shm`
(Absturz, Kopie) lässt SQLite eine `-shm` anlegen.** Das leere `-wal` ohne
`-shm` ist häufig, etwa bei Firefox und manchen anderen Programmen, die nie
eine `-shm` anlegen; das nicht leere bleibt nach einem Absturz des
schreibenden Programms oder in einer Kopie ohne `-shm` zurück, und die neue
`-shm` bleibt dann stehen. **Läuft das Programm, das die Datenbank hält,
gerade**, liest KRK nicht an ihm vorbei, sondern meldet in der Statuszeile,
dass sie gerade benutzt wird („die Datenbank wird gerade geschrieben“);
nach dem Beenden des Programms liest KRK sie wieder. **Steht schon ein `-shm`**, setzt SQLite beim
Lesen darin eine Lesemarke oder baut, wenn KRK als einziges Programm liest,
ihren Index neu auf. Die Daten der Datenbank berührt das nicht. Liest KRK, während ein anderes Programm in die
Datenbank schreibt, sieht es den neuesten übergebenen Stand; hält das andere
Programm die Datenbank länger gesperrt, sagt die Statuszeile „die Datenbank
wird gerade geschrieben“. Eine kopierte WAL-Datenbank ohne ihre
Begleitdateien liest KRK ebenso, ohne dabei etwas anzulegen.

**Änderungen von außen erscheinen von selbst**, wie bei einem Archiv: legt
ein anderes Programm eine Tabelle an oder schreibt Zeilen, liest KRK das
Verzeichnis neu. Nach einem Neustart steht ein Tab, der eine Datenbank
zeigte, im Ordner der Datenbankdatei.

---

## Einen Datenträger auswerfen

**Auch dieser Eintrag steht allein im Menü der rechten Maustaste über der
Dateiliste** und heißt „Auswerfen“, zwischen „Duplizieren…“ und „Im Finder
öffnen“. Eine Taste trägt er nicht, und im Hauptmenü steht er nicht.

**Er wirft eingehängte Datenträger aus**: ein geöffnetes Disk-Image (DMG), einen
USB-Stick, eine Netzfreigabe. Der gewöhnliche Weg dorthin ist `/Volumes`: dort
steht jeder eingehängte Datenträger als Ordner, und ein Rechtsklick darauf und
„Auswerfen“ wirft ihn aus. Betroffen ist, worauf auch `f5` und `f6` wirken; sind
mehrere Datenträger markiert, gehen alle. Ein Disk-Image wird dabei abgemeldet,
ein Laufwerk mit mehreren Partitionen verschwindet ganz, wie beim Auswerfen im
Finder.

**Bei einem gewöhnlichen Ordner oder einer Datei tut er nichts** und sagt es:
„nichts auszuwerfen: unter den gewählten Einträgen steht kein eingehängter
Datenträger“. Ein Ordner **auf** einem Datenträger ist kein Datenträger; wer
ihn auswerfen will, geht in den übergeordneten Ordner und klickt auf den
Datenträger selbst. Als Datenträger gilt, was auch die Leiste links unter
„Geräte und Orte“ zeigt; den Startdatenträger wirft KRK nie aus.

**Dasselbe geht in der Leiste links unter „Geräte und Orte“.** Rechts in der
Zeile jedes auswerfbaren Datenträgers steht, wie im Finder, das
Auswerfzeichen ⏏; ein Klick darauf wirft ihn aus. Ein Rechtsklick auf die
Zeile öffnet ein Menü mit dem einen Eintrag „Auswerfen“, der dasselbe tut. Die
Auswahl in der Leiste bewegt sich dabei nicht, der Ordner im Dateifenster
bleibt also, wo er war. Das Benutzerverzeichnis, der Startdatenträger und die
Lesezeichen tragen weder das Zeichen noch das Menü. Nach dem Auswurf
verschwindet die Zeile aus der Leiste; die Meldungen stehen in der Statuszeile
des aktiven Dateifensters und lauten wie beim Weg über die Dateiliste. Ein
zweiter Klick, solange der Auswurf noch läuft, gleich ob in der Leiste oder in
der Dateiliste, schickt keinen zweiten Auftrag, sondern meldet „<name> wird
schon ausgeworfen …“.

**Die Statuszeile begleitet den Auswurf.** Zuerst steht dort „<name> wird
ausgeworfen …“, danach „<name> wurde ausgeworfen“, und die Liste in `/Volumes`
verliert den Eintrag. Stand ein Tab auf dem Datenträger, wechselt er wie bei
jedem anderen Auswurf ins Benutzerverzeichnis, und die Statuszeile nennt das.
Weist das System den Auswurf ab, meist weil noch ein Programm eine Datei darauf
offen hält, steht „<name> ließ sich nicht auswerfen: …“ da, mit dem Grund in
den Worten des Systems; der Datenträger bleibt dann eingehängt.

---

## Die Tastaturbelegung

**F1** öffnet sie. Sie ist ein Blatt am Hauptfenster und kein eigenes Fenster.
Die Tabelle führt zwei Spalten, Funktion und Belegung, gruppiert nach
Funktionsbereichen; innerhalb einer Gruppe steht die Reihenfolge der
Auslieferungsdatei.

**Auch hier filtert das Tippen**, und ein Eingabefeld gibt es nicht: man tippt
direkt in die Tabelle. Gesucht wird über die zwei sichtbaren Spalten, also über
den Funktionsnamen und über den Tastentext, nicht über die interne Kennung.
Verglichen wird als Teilzeichenfolge, ohne Rücksicht auf Groß- und
Kleinschreibung, und es läuft keine Frist: der Suchtext setzt sich nicht von
selbst zurück. Die Eingabetaste springt zum nächsten Treffer.

**Gelöscht wird der Suchtext mit der Rücktaste, Zeichen für Zeichen.** `Esc`
bekommt hier ausdrücklich **keine** zweite Bedeutung: es schließt das Blatt,
auch wenn ein Suchtext steht. Wer die zweistufige Esc-Bedienung aus Suchfeldern
erwartet, greift daneben.

Drei Schaltflächen, jede mit der Befehlstaste, damit keine der Suche ein
Zeichen wegnimmt:

| Schaltfläche | Taste | Wirkung |
|---|---|---|
| Zuweisen | `cmd+t` | der nächste Tastendruck wird die Kombination der ausgewählten Funktion |
| Auslieferungszustand | `cmd+r` | setzt die ganze Belegung zurück |
| Fertig | `cmd+Eingabe` | schließt und sichert |

Während einer laufenden Aufnahme bricht `Esc` nur die Aufnahme ab und schließt
das Blatt nicht.

**Das Zurücksetzen fragt nicht nach, und es wirkt zunächst nur in der Ansicht.**
Die Meldungszeile bestätigt es sofort, aber auf der Platte ändert sich nichts:
geschrieben wird erst beim Verlassen des Blattes, und dann wird `keymap.toml`
mit dem Auslieferungsstand **überschrieben**, nicht gelöscht. Ohne Änderung
bleibt die Datei unberührt.

Zwei Befehle gehören dazu und liegen ab Werk auf keiner Taste; ihr Weg ist das
Hauptmenü:

- **Tastaturdefinition öffnen** stellt die eigene `keymap.toml` in die Vorschau
  und holt den Fokus dorthin, sodass `cmd+e` von dort in den Editor führt.
  Gezeigt wird die Datei des Nutzers; die Auslieferungsfassung liegt im Bündel
  überhaupt nicht als Datei, sondern ist einkompiliert.
- **Tastenbelegung als Markdown sichern** schreibt
  `~/Downloads/KRK-Tastenbelegung.md`. Funktionen ohne Kombination fallen aus
  der Ausgabe, die Ankreuzfelder der Bereichsleiste also auch.

**Die Belegungsdatei hat zwei Schreiber, und sie wissen nichts voneinander.**
KRK liest sie einmal beim Start und lädt sie im Betrieb nicht nach; eine
Handänderung wirkt deshalb erst beim nächsten Start. Und das Verlassen der
F1-Ansicht **mit einer Änderung** schreibt die ganze Arbeitskopie zurück, die
sie aus dem Stand des Starts gebaut hat, womit jede Handänderung seither fort
ist.

Eine fehlerhafte `keymap.toml` wird als Ganzes verworfen und nicht teilweise
übernommen. Unbekannte Kennung, doppelte Kennung, unlesbare Tastenschreibweise
oder ein Kombinationskonflikt: KRK meldet es beim Start und fährt mit der
Auslieferungsbelegung. Die Datei selbst bleibt dabei stehen. Die eine Ausnahme
ist die Kennung `termine_richtung_umkehren` des entfallenen Befehls
„Termine: Sortierrichtung umkehren“: einen Eintrag mit ihr übergeht KRK ohne
Meldung, die übrige Datei gilt, und sobald die Belegung das nächste Mal
geschrieben wird, steht er nicht mehr darin.

**Ein Kombinationskonflikt ist nicht jede Kombination, die zweimal vorkommt.**
Eine Kombination darf auf zwei Funktionen liegen, wenn beide nie zugleich
wirken können. Das trifft auf zwei Fälle zu:

- Die eine Funktion bekommt den Tastendruck über KRK, die andere über AppKit,
  etwa in einem Textfeld. So liegt `cmd+a` auf „Alle Einträge markieren“ und auf
  „Alles auswählen“.
- Beide bekommen ihn über KRK, aber die eine wirkt allein im Editor und die
  andere allein außerhalb davon. So liegt `opt+cmd+e` auf „Im Terminal
  bearbeiten“ im Dateifenster und auf „Editor schließen“ im Editor. Welche der
  beiden ein Anschlag auslöst, entscheidet der Ort des Fokus. Ebenso liegt
  `delete` auf „In den Papierkorb räumen“ im Dateifenster und auf „Eintrag
  löschen“ in den Eintragstabellen des Editors, und `opt+return` auf
  „Verbindung herstellen“ in der Leiste und auf „Verbindung aus secrets.txt
  herstellen“ in der Tabelle der `secrets.txt`.
- Beide bekommen ihn über KRK, und die eine wirkt nur in einem Teil der Lagen,
  in denen die andere wirkt. Dann geht die engere vor. So liegt `cmd+n` auf
  „Eintrag hinzufügen“, solange der Fokus im Editor vor einer der
  Eintragsdateien des Notizordners steht, und sonst auf „Fenster einblenden“;
  ebenso `cmd+up` auf „Voriges Bild“, solange die Vorschau eine Bildfolge
  zeigt, und sonst auf „In den übergeordneten Ordner“.

Eine Funktion, die im Editor und außerhalb wirkt, schließt keine andere aus.
Drei Funktionen, die den Tastendruck auf demselben Weg bekommen, ergeben auf
einer Kombination deshalb immer einen Konflikt; eine Funktion, die ihn auf dem
anderen Weg bekommt, zählt dabei nicht mit und darf neben zweien davon liegen.
Dieselbe Regel gilt beim Zuweisen mit `cmd+t`: eine Kombination, die danach keinen
Konflikt ergibt, nimmt die Ansicht an, und beide Funktionen behalten sie; ergibt
sie einen, bleibt die Belegung, wie sie war, und die Ansicht nennt beide
Funktionen.
**Im Hauptmenü zeigt dann nur einer der beiden Einträge das Kürzel**, nämlich
der, der in der Menüleiste weiter links steht. „Im Terminal bearbeiten“ unter
„Dateioperation“ zeigt `⌥⌘E`, und „Editor schließen“ steht ohne Kürzel da,
schließt mit `opt+cmd+e` im Editor aber weiter.

### Eine Datei im Terminal bearbeiten

`ctrl+o` öffnet den angezeigten Ordner in der Terminal-Anwendung, die in
`settings.toml` unter `terminal` eingestellt ist. **`opt+cmd+e` öffnet dort die
Datei unter dem Cursor zum Bearbeiten**, und der Arbeitsordner im Terminal ist
ihr Ordner. Der Befehl heißt im Hauptmenü „Im Terminal bearbeiten“ und steht
unter „Dateioperation“.

**Welches Programm die Datei bekommt, entscheidet KRK beim Tastendruck**, und
eine zweite Taste dafür gibt es nicht. Gefragt wird, ob der Nutzer die Datei
schreiben darf und ob er ihren Ordner beschreiben darf; die Antwort berücksichtigt
Rechte, Eigentümer und Zugriffsliste zusammen.

- Darf er die Datei schreiben, öffnet sie in `vim`.
- Darf er die Datei nicht schreiben, wohl aber ihren Ordner, öffnet sie
  ebenfalls in `vim`. vim zeigt sie dann als schreibgeschützt und meldet das
  beim Sichern; `:w!` schreibt sie trotzdem, weil der Ordner es erlaubt.
- Darf er weder die Datei noch ihren Ordner schreiben, etwa unter `/etc`,
  öffnet sie mit `sudo -e`.

**Die zweite Zeile hat einen Preis, den man kennen muss.** Eine Datei, die
root gehört und in einem eigenen Ordner liegt, öffnet ebenfalls in vim und
nicht als root. `:w!` ersetzt sie dann durch eine Datei, die dem Nutzer gehört.
Als root geöffnet wird allein eine Datei, deren Ordner der Nutzer ebenfalls
nicht beschreiben darf. Eine schreibbare Datei als root zu öffnen, geht mit
diesem Befehl nicht; wer das will, öffnet mit `ctrl+o` ein Terminal und tippt
`sudo -e` selbst.

**Das Passwort fragt `sudo` im Terminal, und KRK sieht und speichert es
nicht.** Welchen Editor `sudo -e` startet, bestimmt sudo selbst, über
`SUDO_EDITOR`, `VISUAL` oder `EDITOR`; ohne diese Angaben ist es `vi`. Bei
einer Verknüpfung weigert sich sudo und sagt das im Terminal.

**Steht unter dem Cursor ein Ordner, startet nichts**, und die Statuszeile
sagt es. Ebenso, wenn sich nicht feststellen lässt, ob die Datei beschreibbar
ist: KRK macht daraus nicht stillschweigend `sudo -e`, sondern meldet den Grund
und startet nichts. An einem Ort auf einem Server und in einem Archiv ist der
Befehl ausgegraut.

**Der Weg führt über ein kurzes Skript**, das KRK im eigenen
Temporärverzeichnis anlegt und der Terminal-Anwendung übergibt; es löscht sich
beim Start selbst. Mit Terminal.app geht das. Eine andere eingestellte
Terminal-Anwendung muss Shell-Skripte mit der Endung `.command` ausführen; ob
sie das tut, entscheidet sie selbst, und KRK kann es vorher nicht feststellen.
Tut sie es nicht, bleibt das Skript im Temporärverzeichnis liegen.

**Nach dem Beenden von vim oder `sudo -e` bleibt das Terminalfenster mit
„[Prozess abgeschlossen]“ stehen, wenn das Profil der Terminal-Anwendung es so
einstellt**; KRK schließt das Fenster nicht selbst. In Terminal.app ändert man
das unter Terminal → Einstellungen → Profile → (Profil) → Shell → „Wenn die
Shell beendet wird“ auf „Schließen, wenn die Shell sauber beendet wurde“. Das
beendet kein laufendes Programm, sondern regelt allein, was mit dem Fenster
geschieht, nachdem die Shell geendet hat; endet sie mit einem Fehler, etwa nach
einem falschen sudo-Passwort, bleibt das Fenster mit der Meldung offen, und die
Einstellung gilt für jedes Fenster dieses Profils. Andere Terminal-Anwendungen
wie iTerm2 oder Ghostty haben eine eigene, gleichartige Einstellung.

**Die Taste teilt sich der Befehl mit „Editor schließen“**, nach der Regel
oben: dieser wirkt allein im Dateifenster, jener allein im Editor. Wer eine
eigene `keymap.toml` führt, findet den Befehl dort zunächst ohne Taste; er ist
über das Hauptmenü erreichbar und wird in der F1-Ansicht über **Zuweisen**
(`cmd+t`) belegt und nicht über `cmd+r`, das die ganze eigene Belegung
zurücksetzen würde.

---

## Editor und Vorschau

Beide sitzen am rechten Rand und teilen sich dort die Fläche mit dem
Git-Bereich. Nie sind zwei von ihnen zugleich zu sehen.

| Taste | Wirkung |
|---|---|
| `cmd+e` | der Rundweg, siehe unten |
| `f4` | den ausgewählten Eintrag im Editor öffnen |
| `opt+cmd+e` | Editor schließen, mit Nachfrage bei ungesichertem Stand; in der Dateiliste öffnet dieselbe Taste die Datei im Terminal, siehe „Eine Datei im Terminal bearbeiten“ |
| `opt+cmd+b` | Editor ein- und ausblenden, ohne Nachfrage, der Stand bleibt |
| `ctrl+cmd+e` | zwischen Roh- und Formatansicht wechseln |
| `shift+cmd+e` | Fokus in den Editor |
| `f3`, `cmd+y` | Vorschau ein- und ausblenden |
| `shift+cmd+y` | Fokus in die Vorschau |
| `cmd+s` | sichern |
| `cmd+plus`, `cmd+minus`, `cmd+0` | Vorschau vergrößern, verkleinern, Ausgangsgröße |
| `f10` | die Quicknote öffnen und schließen, siehe „Die Quicknote“ |

**`cmd+e` tut Verschiedenes, je nachdem, wo der Fokus steht:**

| Fokus | Wirkung |
|---|---|
| Dateifenster | der ausgewählte Eintrag geht in den Editor, wie bei `f4` |
| Vorschau | die dort angezeigte Datei geht in den Editor |
| Editor | der Editor wird geschlossen, die Vorschau kommt zurück, der Fokus geht in die Dateiliste |

**Der Rückweg schließt und blendet nicht aus.** Er gibt die Datei frei und löst
damit dieselbe Nachfrage aus wie `opt+cmd+e`. Wer den Editor nur kurz aus dem
Weg haben will und seinen Stand behalten, nimmt `opt+cmd+b`.

Im Hauptmenü zeigt „Im Terminal bearbeiten“ unter „Dateioperation“ das
Kürzel `⌥⌘E`, und „Editor schließen“ steht ohne Kürzel da. Mit dem Fokus im
Editor schließt `opt+cmd+e` den Editor trotzdem wie bisher.

**Sichern zwei laufende KRK-Instanzen dieselbe Datei zugleich, steht am Ende
eine der beiden Fassungen da, ganz.** Stürzt KRK genau beim Sichern ab, kann neben
der Datei eine `<name>.<16 Zeichen>.neu` liegen bleiben, etwa
`notiz.txt.3f0c9a1b7d2e4856.neu`; KRK liest sie nicht und räumt sie bei einem
späteren Sichern derselben Datei weg, sobald sie eine Stunde alt ist. Eine
`notiz.txt.neu` fasst KRK dagegen nicht an.

Der PDF-Betrachter der Vorschau kennt außer den drei Zoombefehlen keine eigenen
Tasten. Bild-auf, Bild-ab, Pos1 und Ende sind dort keine Befehle von KRK; sie
laufen an AppKit weiter und blättern.

**Dateien aus JSON-Zeilen (`.jsonl`, `.ndjson`) zeigt die Vorschau Datensatz
für Datensatz.** Jede nicht leere Zeile erscheint eingerückt über mehrere
Zeilen, mit zwei Leerzeichen je Ebene und als JSON eingefärbt, und über jedem
Datensatz steht eine Trennzeile mit seiner Nummer, etwa `// ── 3 ──`. Werte
bleiben, wie sie in der Datei stehen: eine Zahl wie `1.50` und ein Escape wie
`é` werden nicht umgeschrieben. Eine Zeile, die kein gültiges JSON ist,
erscheint unverändert hinter `//`, und ihre Trennzeile sagt es dazu. Eine
solche Datei darf größer sein als die 1 MB, bis zu denen die Vorschau andere
Textdateien zeigt: dann zeigt sie die vollständigen Zeilen des ersten MB und
sagt in der ersten Zeile, dass gekürzt ist. Der Editor zeigt dieselbe Datei
unverändert, eine Zeile je Datensatz. Dasselbe gilt für eine `.jsonl` in einem
Archiv, auch in einer `.jsonl.gz`.

**Eine Tabelle in einer Markdown-Datei zeigt die Vorschau mit ausgerichteten
Spalten**, anders als eine CSV-Datei, die dort als ausgerichteter Text in
Festbreitenschrift steht und waagerecht rollt. Die Kopfzeile ist fett, und
jede Spalte richtet sich nach ihrer Trennzeile: `:--` links, `:-:` mittig,
`--:` rechts. Ist die Vorschau schmal, bricht eine lange Zelle in ihrer Spalte
um. Kopiert wird der Quelltext: ein Wort in einer Zelle bringt die ganze Zeile
der Tabelle mit, samt ihren Strichen, und eine Auswahl über Kopf und erste
Zeile die Trennzeile dazwischen; allein in einer Tabelle ohne äußere Striche
liefert ein Wort nur sich selbst, mit dem Leerraum seiner Zelle und dem Strich,
der sie von der vorigen Spalte trennt, in der ersten Spalte also ohne Strich.
Eine lange Tabelle steht in Stücken zu je 100
Zeilen, und an der Grenze zweier Stücke können die Spaltenbreiten springen.
Trägt eine Datei mehr als 20 000 Tabellenzellen, zeigt die Vorschau ihre
Tabellen als Quelltext, ohne Hinweis; der übrige Text bleibt gerendert.
Beginnt ein Listenpunkt mit einer Tabelle, steht sein `•` auf eigener Zeile
davor.

**Eine Datei, die auf einem Cloudlaufwerk wie Google Drive oder iCloud Drive
nur in der Cloud liegt, lädt die Vorschau erst, wenn die Auswahl 0,2 Sekunden
auf ihr steht.** Bis dahin und während des Ladens zeigt sie die Angaben der
Datei mit dem Satz, dass sie geladen wird; wer mit den Pfeiltasten über solche
Dateien hinwegfährt, löst also keinen Download aus. Die Vorschau lädt eine
Datei zur Zeit und nur bis zu der Größe, die sie zeigen kann: Bilder und PDFs
bis 64 MB, alles andere bis 1 MB. Eine größere Datei bleibt in der Cloud, und
die Vorschau sagt es. Der Inhaltsfilter mit „Content“ und die Zusammenfassung
eines Ordners laden nichts herunter, und die Bildfolge lädt zum Ordnen nichts
herunter: ein Foto, das nur in der Cloud liegt, steht in ihr nach seinem
Änderungsdatum, und die Statuszeile des Filters nennt, wie viele Dateien nur in
der Cloud liegen und deshalb nicht durchsucht sind. Das Foto, das die Bildfolge
gerade zeigt, lädt die Vorschau dagegen wie jede andere Datei: nach 0,2
Sekunden, eines zur Zeit und bis 64 MB. Lokale Dateien zeigt die Vorschau wie
bisher sofort.

**Zeigt die Vorschau nichts, ist sie vielleicht ausgeblendet.** Die Vorschau
und der Editor teilen sich den rechten Rand: steht dort der Editor, ist in der
Leiste am Fensterfuß „Vorschau“ nicht angekreuzt, und die Auswahl in der
Dateiliste erscheint nirgends. `f3` (oder `cmd+y`) blendet die Vorschau wieder
ein, und sie zeigt dann den gewählten Eintrag.

### CSV- und TSV-Dateien

**Eine Datei mit der Endung `.csv`, `.tsv` oder `.tab` erscheint in Vorschau
und Editor als Tabelle.** Groß- und Kleinschreibung der Endung zählen nicht.
Andere Dateien mit Tabulatoren, etwa eine `.txt`, bleiben Text.

**Welches Zeichen die Felder trennt, wählt KRK nach einer festen Regel.** Eine
`.tsv` und eine `.tab` trennen immer mit dem Tabulator. Bei einer `.csv` gilt:

1. Steht in der ersten Zeile genau `sep=;`, `sep=,` oder `sep=` mit einem
   Tabulator, gilt dieses Zeichen. Die Zeile bleibt in der Datei stehen und ist
   keine Zeile der Tabelle.
2. Sonst zerlegt KRK den Anfang der Datei einmal mit Komma, einmal mit
   Semikolon und einmal mit Tabulator und nimmt das Zeichen, mit dem die meisten
   Zeilen gleich viele Felder tragen. Eine deutsche Excel-Datei mit `Name;Preis`
   und `Äpfel;1,50` trennt also mit dem Semikolon, obwohl sie Kommas enthält.
3. Greift keine der beiden Regeln, gilt das Komma.

Die Vorschau nennt das Zeichen in ihrer ersten Zeile, der Editor beim Öffnen in
der Statuszeile, dort samt der Regel, die es gewählt hat. **Hat die Regel
falsch gewählt, hilft „Trennzeichen wechseln“** im Menü „Editor“. Der Befehl
geht reihum Komma, Semikolon, Tabulator und ändert dabei kein Byte der Datei,
nur ihre Deutung. KRK merkt sich die Wahl nicht: beim nächsten Öffnen wählt
die Regel neu. Lädt der Editor dieselbe Datei nach einer Änderung von außen
neu, bleibt das gewechselte Zeichen stehen. Ab Werk liegt der Befehl auf keiner Taste; wer eine will, weist
sie mit **F1** und `cmd+t` zu. Für eine `.tsv` ist er ausgegraut.

**Gelesen wird allein UTF-8.** Eine CSV, die ein älteres Excel als
„CSV (Trennzeichen-getrennt)“ in Windows-Kodierung geschrieben hat, öffnet der
Editor nicht, und die Vorschau zeigt nur ihre Angaben. Excel schreibt UTF-8
unter „CSV UTF-8“.

**Die erste Zeile ist eine gewöhnliche Zeile der Tabelle.** KRK hält sie nie für
eine Kopfzeile: man kann sie bearbeiten, verschieben und löschen wie jede
andere. Über den Spalten steht der Buchstabe der Spalte (A bis Z, dann AA), im
Editor daneben gekürzt der Text, den die erste Zeile in dieser Spalte trägt.
So bleiben die Spaltennamen beim Rollen sichtbar, und eine Datei ohne Kopfzeile
verliert keine Zeile.

**Zeilen dürfen verschieden viele Felder haben.** Die Tabelle hat so viele
Spalten, wie die längste Zeile Felder trägt; in einer kürzeren Zeile stehen
die fehlenden Zellen leer. In die Datei kommen sie erst, wenn man in eine
solche Zelle etwas schreibt.

#### In der Vorschau

Die Vorschau zeigt die Datei als ausgerichteten Text in Festbreitenschrift:
oben eine Zeile mit Trennzeichen, Zeilen- und Spaltenzahl, darunter die
Spaltenbuchstaben, eine Trennlinie und links vor jeder Zeile ihre Nummer.

```text
Semikolon · 3 Zeilen · 2 Spalten
 │ A      │ B
─┼────────┼──────
1│ Name   │ Preis
2│ Äpfel  │ 1,50
3│ Birnen │ 2,00
```

- **Sie bricht nicht um und rollt waagerecht wie senkrecht.** Eine breite
  Tabelle reicht über den rechten Rand hinaus.
- Eine Zelle mit mehr als 40 Zeichen endet in „…“. Ein Zeilenumbruch in einer
  Zelle erscheint als `⏎`, ein Tabulator als `⇥`.
- Ist die Datei größer als 1 MB, zeigt die Vorschau die vollständigen Zeilen
  ihres ersten MB, und die erste Zeile sagt, dass gekürzt ist.
- Kopiert wird der gezeigte Text. Zellen zum Einfügen in eine
  Tabellenkalkulation kopiert der Editor.
- Eine CSV in einem Archiv erscheint ebenso als Tabelle, auch eine `.csv.gz`.
  Auf einem Server zeigt die Vorschau wie bei jeder Datei nur die Angaben.
- Als gewöhnlicher Text erscheint die Datei, wenn sie leer ist, wenn ein
  Anführungszeichen bis zum Dateiende nicht schließt oder wenn sie mehr Spalten
  trägt, als die Tabelle zeigt.

#### Im Editor

**In der Formatansicht steht die Datei als Tabelle**, vorn eine schmale Spalte
mit der Nummer jeder Zeile. `ctrl+cmd+e` wechselt zur Rohansicht, die die Datei
zeigt, wie sie auf der Platte steht, und zurück. Beide Flächen rollen
waagerecht und senkrecht. Die Breite einer Spalte lässt sich an ihrer Kante im
Kopf ziehen. Eine Zelle zeigt einen Zeilenumbruch als `⏎` und einen Tabulator
als `⇥`; bearbeitet wird der wirkliche Text.

**Die Datei steht in zwei Fällen als Text statt als Tabelle**, und die
Statuszeile nennt den Grund: wenn ein Anführungszeichen bis zum Dateiende nicht
schließt, denn dann würde der ganze Rest der Datei eine einzige Zelle, und wenn
die Datei mehr Spalten trägt, als die Tabelle zeigt (derzeit 256; die Meldung
nennt beide Zahlen). Nach einer Berichtigung im Text versucht `ctrl+cmd+e` die
Tabelle erneut. Das gilt allein für diese Datei: die nächste Datei, etwa eine
Markdown-Datei, öffnet in der Ansicht, die man zuletzt gewählt hat.

**Die Auswahl ist immer ein Rechteck aus Zellen**, nach dem Öffnen die Zelle A1.

| Griff | Wirkung |
|---|---|
| Klick auf eine Zelle | wählt die Zelle |
| `shift`-Klick, Ziehen | erweitert die Auswahl bis zu dieser Zelle |
| Klick auf den Spaltenkopf | wählt die Spalte, mit `shift` bis zu ihr |
| Klick auf die Zeilennummer | wählt die Zeile, mit `shift` bis zu ihr; Ziehen dort wählt weitere Zeilen |
| Klick auf den Kopf über den Zeilennummern | alle Zellen |
| Pfeiltasten | eine Zelle weiter |
| `shift` mit Pfeiltaste | erweitert die Auswahl um eine Zelle |
| `cmd+a` | alle Zellen |

**Eine Zelle bearbeiten:** ein Doppelklick öffnet die angeklickte Zelle,
`return` und `cmd+return` öffnen die Zelle oben links in der Auswahl. Ein
Doppelklick unter die letzte Zeile hängt eine leere Zeile an. In der offenen
Zelle gilt:

- `return`, `cmd+return` oder ein Klick daneben übernehmen den Text.
- `opt+return` schreibt einen Zeilenumbruch in die Zelle.
- `tab` übernimmt und öffnet die Zelle rechts daneben, am Zeilenende die erste
  der nächsten Zeile; `shift+tab` geht denselben Weg zurück.
- `esc` verwirft das Getippte, und die Zelle zeigt wieder den alten Text.
- `delete` nimmt ein Zeichen zurück und löscht keine Zeile.
- `cmd+c` und `cmd+v` kopieren und fügen Text innerhalb der Zelle ein.

Jeder Text ist erlaubt, auch einer mit Trennzeichen, Anführungszeichen oder
Zeilenumbruch: KRK setzt den Wert dann beim Schreiben in Anführungszeichen,
wie Excel und Numbers es lesen.

**Zeilen und Spalten:**

| Taste | Wirkung |
|---|---|
| `cmd+n`, `shift+cmd+return` | eine leere Zeile ans Ende, ihre erste Zelle gleich offen |
| `opt+cmd+return` | so viele leere Zeilen über der Auswahl, wie sie Zeilen umfasst |
| `opt+cmd+up`, `opt+cmd+down` | die Zeilen der Auswahl als Block eine Stelle nach oben oder unten |
| `delete`, `shift+cmd+delete` | die Zeilen der Auswahl löschen, ohne Rückfrage |
| `ctrl+cmd+return` | eine leere Spalte links der Auswahl |
| `ctrl+shift+cmd+return` | eine leere Spalte hinter der letzten |
| `ctrl+shift+cmd+delete` | die Spalten der Auswahl löschen, ohne Rückfrage |
| `cmd+c` | die gewählten Zellen kopieren |
| `cmd+v` | Zellen aus der Zwischenablage ab der Zelle oben links einfügen |
| `cmd+z` | jede dieser Handlungen zurücknehmen |

**`delete` löscht ganze Zeilen und nicht den Inhalt der gewählten Zellen.**
Wer eine einzelne Zelle leeren will, öffnet sie, löscht den Text und übernimmt.
Eine Tabelle behält immer mindestens eine Spalte. „Eintrag hinzufügen“ wirkt
auch in der Rohansicht: dort hängt es eine leere Zeile an, und die Schreibmarke
steht an ihrem Anfang.

„Zeile darüber einfügen“, die Spaltenbefehle und „Trennzeichen wechseln“
stehen im Menü „Editor“. Die Befehle für eine Zeile am Ende, das Verschieben
und das Löschen von Zeilen teilt die Tabelle mit den Eintragsdateien des
Notizordners, und sie stehen
deshalb im Menü „Home“ bei den Eintragsbefehlen. Sie wirken nur,
solange der Fokus im Editor steht und dieser die Tabelle einer CSV- oder
TSV-Datei zeigt; sonst sind sie ausgegraut. „Aufgabe abhaken oder öffnen“
bleibt in dieser Tabelle ausgegraut, und Suchen, Ersetzen und der Zeilensprung
wirken allein in der Rohansicht. **Mit einer eigenen `keymap.toml` tragen die
neuen Befehle keine Tasten**; sie sind über das Menü erreichbar und lassen sich
mit **F1**, `cmd+t` einzeln belegen, ohne `cmd+r`.

**Kopieren und Einfügen sprechen dieselbe Form wie Numbers und Excel.** `cmd+c`
legt die gewählten Zellen als Text ab, die Zeilen durch Zeilenumbrüche und die
Zellen durch Tabulatoren getrennt. So eingefügt, landen sie in Numbers und
Excel Zelle für Zelle. Eine einzelne Zelle ist dabei ihr bloßer Text. `cmd+v`
liest einen Bereich aus Numbers oder Excel auf demselben Weg und setzt ihn ab
der Zelle oben links in der Auswahl ein. Reicht er über das Ende der Tabelle,
hängt KRK Zeilen an oder füllt Zeilen auf. Danach ist der eingefügte Bereich
gewählt, und ein einziges `cmd+z` nimmt ihn ganz zurück. Gelesen wird allein
Text: ein im Finder kopierter Eintrag kommt mit seinem Namen und nicht als
Pfad. Trägt die Zwischenablage gar keinen Text, etwa nur ein Bild, ändert
`cmd+v` nichts, und die Statuszeile sagt es.

**Rückgängig ist ein Verlauf für Tabelle und Rohansicht zusammen.** `cmd+z`
nimmt Tabellenhandlungen und Getipptes der Rohansicht in der Reihenfolge
zurück, in der sie geschahen. Eine Spaltenhandlung ändert fast jede Zeile der
Datei. In einer großen Datei kann sie deshalb so viel Platz im Verlauf
belegen, dass ältere Schritte herausfallen und sich nicht mehr zurücknehmen
lassen.

**Jede Handlung ändert zuerst nur den Stand im Editor.** Auf die Platte kommt
sie mit `cmd+s`. Dabei ändert KRK allein die Bytes der Zellen, Zeilen und
Spalten, die man angefasst hat; jede andere Zeile kommt Byte für Byte zurück,
mit ihren Anführungszeichen und ihren Zeilenenden. Der Editor öffnet Dateien
bis 16 MB.

**Eine CSV- oder TSV-Datei behält beim Sichern ihre Bytefolgenmarke und jedes
ihrer Zeilenenden.** Eine Datei, die Excel als „CSV UTF-8“ geschrieben hat,
beginnt mit einer unsichtbaren Marke, an der Excel die Kodierung erkennt, und
trennt ihre Zeilen mit `\r\n`; nach dem Sichern in KRK tut sie beides weiter,
und Umlaute erscheinen in Excel richtig. Ein Zeilenumbruch innerhalb einer
Zelle, den Excel als `\n` schreibt, bleibt `\n`; eine Datei mit gemischten
Zeilenenden behält jedes, wie es war, und eine Datei ohne Zeilenende am Schluss
bleibt ohne. Neu entsteht ein Zeilenende allein dort, wo man etwas hinzufügt:
eine neue Zeile endet wie die erste Zeile der Datei, und ein Umbruch, den man
mit `opt+return` in eine Zelle schreibt, ist ein `\n` wie bei Excel. Die
Rohansicht zeigt die Zeilenenden, wie sie in der Datei stehen; eine Zeile, die
man dort mit `return` beginnt, endet auf `\n`. **Eine Datei, deren Zeilen
allein mit `\r` enden**, wie Excel sie als „CSV (Macintosh)“ schreibt, zeigen
Vorschau und Editor ebenso als Tabelle, und beim Sichern behält sie ihre `\r`.
**Für jede andere Datei bleibt es bei der bisherigen Regel**: KRK sichert sie
ohne Marke und mit `\n`.

---

## Die Quicknote

`f10` öffnet im Editorbereich eine Quicknote: eine Schreibfläche für eine
Notiz, die man nicht erst als Datei anlegen muss. KRK sichert ihren Inhalt
selbst, siehe „Wo der Text der Quicknote liegt“. Steht der Editor nicht am
rechten Rand, kommt er hervor. Was dort vorher stand, die Vorschau oder der
Git-Bereich, kommt beim Schließen zurück, und der Fokus geht dorthin, wo er
vor `f10` stand. Solange die Quicknote offen ist, heißt der Kopf des Editors
„Quicknote“, und mit dem Fokus darin auch der Fenstertitel.

| Taste | Wirkung |
|---|---|
| `f10` | öffnen; steht der Fokus woanders, holt `f10` ihn in die offene Quicknote, steht er darin, schließt `f10` sie |
| `shift+f10` | kopieren und schließen, wie die Schaltfläche „Kopieren“ |
| `esc`, `cmd+e` | schließen, wie die Schaltfläche „Schließen“ |

Oben in der Fläche stehen fünf Schaltflächen:

- **Leeren** löscht den ganzen Text. `cmd+z` nimmt das zurück, solange die
  Quicknote offen ist.
- **Schließen** blendet sie aus. Der Text bleibt stehen und ist beim nächsten
  `f10` wieder da.
- **Kopieren** legt den **ganzen** Text in die Zwischenablage, nicht die
  Auswahl, leert die Quicknote danach und schließt sie. Die Statuszeile sagt
  „Die Quicknote ist in der Zwischenablage“ und nennt die Zahl der Zeichen. Eine
  leere Quicknote kopiert nichts: sie schließt, und die Zwischenablage bleibt,
  wie sie war. Lässt sich der Text nicht kopieren, bleibt er stehen und die
  Quicknote offen.
- **Singlestrip** macht aus einem einzelnen Shell-Befehl, der beim Kopieren
  aus einem Chat umgebrochen und eingerückt wurde, wieder eine Zeile, die im
  Terminal läuft. Für mehrere Befehle untereinander ist es nicht gedacht.
- **Format** macht aus Fließtext, den das Terminal eines Chats umgebrochen
  hat, wieder Absätze und Aufzählungspunkte auf je einer Zeile.

Beide stehen unten unter „Singlestrip und Format“ im Einzelnen.

**Kopieren, Singlestrip und Format stehen auch vor einem Protokoll.** Zeigt der
Editor den Text einer Datei unmittelbar in `minutes/`, trägt er dieselben drei
Schaltflächen, und `shift+f10` kopiert dort; Leeren und Schließen gibt es allein
in der Quicknote. Was die drei dort anders tun, steht unter „Protokolle in
`minutes/`“.

Im Hauptmenü stehen die fünf als „Quicknote öffnen und schließen“, „Quicknote
kopieren und schließen“, „Quicknote leeren“, „Quicknote: Befehl auf eine Zeile
bringen (Singlestrip)“ und „Quicknote: Fließtext formatieren (Format)“ unter
„Editor“; die letzten drei haben ab Werk keine Taste und lassen sich in **F1**
belegen. Die Namen sagen „Quicknote“, auch wo der Befehl vor einem Protokoll
wirkt: „Quicknote kopieren und schließen“ kopiert dort und schließt nichts.

**Eine im Editor offene Datei liegt unberührt darunter.** Ihr Stand, ihre
Schreibmarke und ihr Rückgängig bleiben, wie sie waren, und nach dem Schließen
ist sie wieder zu sehen. Die Befehle, die dieser Datei gelten, sind in der
Quicknote ausgegraut: „Sichern“, „Editor schließen“ (`opt+cmd+e`), „Zwischen
Roh- und Formatansicht wechseln“, Suchen und Ersetzen, „Zu Zeile springen“ und
„PIN ändern“. „Lesezeichen anlegen“ (`cmd+d`) ist nicht ausgegraut, legt aber
nichts an; die Statuszeile sagt „In der Quicknote gibt es keine Textmarken.“
„Teilen“ und „Ordner der angezeigten Datei zeigen“ sehen die Datei darunter
nicht und antworten, als zeige der Editor keine.

**Die Quicknote schließt auch ohne eigenen Befehl**: wenn `opt+cmd+b` den
Editor ausblendet oder die Vorschau oder der Git-Bereich seinen Platz
einnimmt, wenn eine Datei in den Editor kommt, etwa mit `f4`, wenn das
Hauptfenster geschlossen wird und bevor KRK nach einem ungesicherten Stand der
Datei darunter fragt. Der Text bleibt in jedem dieser Fälle stehen.

**Die Quicknote nimmt so viel Text auf, wie der Editor aus einer Datei
annimmt.** Eine Änderung, die darüber hinausginge, ob getippt, eingefügt oder
hineingezogen, unterbleibt ganz, und die Statuszeile sagt „Der Text ist zu groß
für die Quicknote; eingefügt wurde nichts.“ Ist das Fenster zu schmal, um den
Editor einzublenden, sagt sie „Für die Quicknote ist das Fenster zu schmal.“

### Wo der Text der Quicknote liegt

**Der Text steht in `quicknote.txt` im Notizordner**, neben `tasks.txt`,
`secrets.txt` und `minutes/` (ab Werk `~/krkhome`). KRK schreibt ihn ohne Zutun
dorthin: eine Sekunde nach der letzten Änderung, beim
Schließen der Quicknote und beim Beenden von KRK. Nach einem Neustart steht er
beim ersten `f10` wieder da. Ein Absturz verliert höchstens die letzte Sekunde.
Bis der Inhalt der Datei beim ersten `f10` gelesen ist, nimmt die Quicknote
für einen Augenblick keine Eingabe an. **Leeren** und **Kopieren** leeren mit
der Quicknote auch die Datei, und `cmd+z` nach dem Leeren bringt den Text in
beide zurück.

**`quicknote.txt` ist eine gewöhnliche Textdatei** und keine der Dateien, die
der Editor als Tabelle zeigt. F2 legt sie nicht an; sie entsteht beim ersten
Sichern, mit Rechten allein für das eigene Konto (`-rw-------`). Im Editor und
in der Vorschau ist sie eine Datei wie jede andere.

**Eine `scratch.txt` aus einer früheren Fassung benennt KRK beim ersten Öffnen
der Quicknote einmal in `quicknote.txt` um, und nie über eine vorhandene
`quicknote.txt` hinweg: stehen beide, bleiben beide liegen, es gilt
`quicknote.txt`, und die Statuszeile sagt, was geschehen ist.**

**Ohne Notizordner sichert die Quicknote nicht.** Fehlt der Ordner, legt die
Quicknote ihn nicht selbst an und sagt „Die Quicknote wird nicht gesichert: der
Notizordner … fehlt. F2 legt ihn an.“ Nach F2 sichert sie bei der nächsten
Änderung von selbst, und ohne weitere Änderung beim Schließen der Quicknote
oder beim Beenden von KRK. Dasselbe gilt, wenn ein Schreiben gescheitert ist,
etwa an einem vollen Datenträger: ist die Ursache behoben, landet der letzte
Stand spätestens beim Schließen oder Beenden in `quicknote.txt`.

**Nach einer Änderung von außen sichert die Quicknote bis zum nächsten Start
nicht mehr**: wenn eine zweite KRK-Instanz, der Editor von KRK oder ein anderes
Programm `quicknote.txt` geändert hat, seit die Quicknote sie gelesen oder
zuletzt geschrieben hat. Die Datei bleibt dann, wie die andere Hand sie
hinterlassen hat, und die Statuszeile sagt „quicknote.txt wurde außerhalb der
Quicknote geändert; die Quicknote sichert bis zum nächsten Start nicht mehr.“
Der Text in der Quicknote bleibt stehen; wer ihn behalten will, kopiert ihn.
Ebenso, wenn sich `quicknote.txt` nicht lesen lässt, etwa weil sie zu groß oder
kein Text ist: dann öffnet die Quicknote leer, die Datei bleibt Byte für Byte,
und die Statuszeile nennt den Grund.

**„Ort wählen…“ wirkt für die Quicknote erst nach dem nächsten Start.** Bis
dahin sichert sie weiter in `quicknote.txt` am bisherigen Ort, damit KRK am neuen
Ort keine vorhandene Datei überschreibt oder ungefragt einliest.

**Text aus `secrets.txt` darf in die Quicknote, und dann steht er im Klartext
in `quicknote.txt`.** Wer ein Passwort oder einen anderen Eintrag aus
`secrets.txt` in die Quicknote einfügt, hat ihn eine Sekunde später
unverschlüsselt im Notizordner liegen, lesbar allein für das eigene Konto, aber
ohne PIN, bis er geleert oder kopiert wird; „Leeren“ und „Kopieren“ leeren die
Datei mit. „Kopieren“ legt ihn ohne weitere Frage in die Zwischenablage, wie es
ein Kopieren aus `secrets.txt` selbst täte.

### Singlestrip und Format

Beide wirken auf die Auswahl, und ohne Auswahl auf den ganzen Text. Das
Ergebnis ist danach ausgewählt, und `cmd+z` nimmt die Umformung als eine
Handlung zurück. Ändert sich nichts, bleibt der Text unberührt, und die
Statuszeile sagt „Singlestrip: nichts zu ändern.“ oder „Format: nichts zu
ändern.“

Beide wirken in der Quicknote und ebenso vor dem Text eines Protokolls, mit
denselben Regeln und denselben Beispielen. Der Unterschied liegt im Sichern:
die Quicknote sichert das Ergebnis von selbst, ein Protokoll erst mit `cmd+s`
(siehe „Protokolle in `minutes/`“).

**Singlestrip macht aus einem einzelnen umbrochenen Befehl eine Zeile.** Es geht
davon aus, dass die Eingabe **ein** Befehl ist und keine Liste von Befehlen
untereinander. Es nimmt nachlaufende Leerzeichen und die Einrückung, und
**jeder** Zeilenumbruch wird zu einem Leerzeichen, gleich wie lang die Zeilen
sind. Eine Fortsetzung mit `\` am Zeilenende wird zu einer Zeile, wie die Shell
sie liest. Was in Anführungszeichen oder in einem Heredoc steht, bleibt mit
seinen Umbrüchen und mit dem Leerraum am Zeilenende, wie es ist; nach der
Endzeile eines Heredocs beginnt eine neue Zeile, damit sie ihn beendet. Das
Ergebnis endet ohne Zeilenumbruch, damit ein Einfügen ins Terminal nicht
sofort ausführt.

```
cd ~/Projekte/krk && export PATH="$HOME/.cargo/bin:$PATH" && cargo test
  --workspace -- --skip appkit:: && cargo clippy --workspace --all-targets
  -- -D warnings
```

wird zu

```
cd ~/Projekte/krk && export PATH="$HOME/.cargo/bin:$PATH" && cargo test --workspace -- --skip appkit:: && cargo clippy --workspace --all-targets -- -D warnings
```

**Für mehrere Befehle untereinander ist Singlestrip nicht gedacht.** Es hängt
sie aneinander, und der zweite läuft dann als Argumente des ersten: aus

```
rm -rf build/alt
  ls -la build/neu
```

wird `rm -rf build/alt ls -la build/neu`, und das löscht auch `build/neu`. Mehrere Befehle einzeln umformen und einfügen; `cmd+z` nimmt eine
Umformung zurück.

**Ein Kommentar (`# …`) fällt bei Singlestrip heraus, und alles danach mit.**
Ein Kommentar beginnt mit einem `#` am Anfang eines Wortes, außerhalb von
Anführungszeichen und Heredoc; ein `#` mitten im Wort, in `${#x}` oder `$#`
und in einer Adresse wie `https://example.org/seite#anker` bleibt stehen. Die
Zeilen danach gelten als der Rest des Kommentars, den das Terminal umgebrochen
hat, und fallen mit:

```
ls -la # zeigt alle
  dateien an
```

wird zu `ls -la`. Das ist Absicht, und es hängt an keiner Shell: die zsh von
macOS liest `#` beim Einfügen ab Werk nicht als Kommentar (erst mit
`setopt interactivecomments`), und dort bekäme `ls` sonst `#`, `zeigt`,
`alle`, `dateien` und `an` als Argumente, bei einem löschenden Befehl also
Dateien dieses Namens. Steht über dem Befehl eine Kommentarzeile, fällt der
Befehl mit, und das Ergebnis ist leer: die Kommentarzeile vorher aus der
Auswahl lassen, oder `cmd+z`. Öffnet die Zeile vor dem Kommentar einen Heredoc
(`cat <<EOF > a.txt # legt an`), fällt allein der Kommentar, und Rumpf und
Endzeile bleiben, denn die Shell liest sie als Eingabe.

Ein Wort, das breiter ist als die Zeile und das der Chat mitten im Wort
getrennt hat, etwa ein sehr langer Pfad, bekommt ein Leerzeichen zu viel.

**Format** verbindet Fließtext-Zeilen, die nur der Umbruch des Terminals
getrennt hat, nimmt die Einrückung und lässt Überschriften, Leerzeilen und
Aufzählungspunkte (`-`, `*`, `•`, `1.`, `1)`) auf eigener Zeile beginnen. Ein
Aufzählungspunkt steht danach mit einem führenden Leerzeichen da, und ein Block
zwischen drei Backticks bleibt wörtlich. Tabellen und Skizzen bleiben Zeile für
Zeile stehen, mit ihrer Ausrichtung: jede Zeile mit Kasten- oder Rahmenzeichen
(`┌ │ ├ └ ─`), jede, die mit `|` beginnt wie eine Markdown-Tabelle, und jeder
Rahmen einer Tabelle aus `+` und `-`.

```
Das ist ein langer Absatz aus dem Chat, den das Terminal bei seiner Breite
  umgebrochen hat.

  Eine Überschrift
  - Ein Punkt, der ebenfalls so lang ist, dass das Terminal ihn umbrechen
    musste.
  - Ein kurzer Punkt.
```

wird zu

```
Das ist ein langer Absatz aus dem Chat, den das Terminal bei seiner Breite umgebrochen hat.

Eine Überschrift
 - Ein Punkt, der ebenfalls so lang ist, dass das Terminal ihn umbrechen musste.
 - Ein kurzer Punkt.
```

**Ob ein Zeilenumbruch vom Terminal stammt oder gewollt ist, lässt sich am Text
allein nicht sicher sagen**, denn die Breite des Terminals reist nicht mit.
Format schätzt deshalb: es nimmt die längste Zeile als Breite, aber erst, wenn
mindestens zwei Zeilen sie fast erreichen. Ein Umbruch des Terminals
hinterlässt mehrere gleich lange Zeilen, eine einzelne lange Zeile beweist
keinen. Dann verbindet es eine Zeile mit der nächsten nur, wenn das erste Wort
der nächsten nicht mehr in die Zeile gepasst hätte und die nächste eingerückt
ist. Text ohne Einrückung und Text, dessen längste Zeile kürzer als 40 Zeichen
ist, wird deshalb nie verbunden. Diese Fälle sind so nicht zu entscheiden:

- **Ein Text, den das Terminal genau einmal umgebrochen hat**, etwa ein
  einzelner ausgewählter Absatz oder Punkt, hat nur eine volle Zeile. Format
  verbindet ihn nicht und lässt die Fortsetzungszeile mit ihrer Einrückung
  stehen. Ein späteres Format über mehr Text, in dem mindestens zwei Zeilen
  fast die volle Breite haben, verbindet sie dann noch.
- **Zwei getrennte Zeilen, die beide fast die volle Breite einnehmen**, werden
  verbunden, wenn die zweite eingerückt ist; `cmd+z` nimmt das zurück.
- Ein Wort, das breiter ist als die Zeile und das der Chat mitten im Wort
  getrennt hat, bekommt beim Verbinden ein Leerzeichen zu viel.

### Mit einer eigenen `keymap.toml`

**Mit einer eigenen `keymap.toml` trägt keine der fünf Funktionen eine
Taste.** KRK hängt sie beim Start unbelegt an; über das Hauptmenü „Editor“ und
die Schaltflächen wirken sie trotzdem. `f10` und `shift+f10` weist man einzeln
zu: **F1**, „Quicknote öffnen und schließen“ wählen, **Zuweisen** (`cmd+t`),
`f10` drücken; ebenso „Quicknote kopieren und schließen“ mit `shift+f10`; die
Ansicht mit **Fertig** verlassen. Auf Apple-Tastaturen ist die nackte `f10` ab
Werk „Ton aus“, und KRK bekommt sie dann nur mit gehaltener fn-Taste, beim
Zuweisen wie beim Benutzen. **Nicht `cmd+r`**: es brächte die Tasten zwar mit,
setzt aber die ganze eigene Belegung auf die Auslieferungsfassung zurück, also
auch jede eigene Tastenzuweisung.

---

## Der Git-Bereich

`opt+cmd+r` blendet ihn ein und aus, `shift+cmd+b` holt den Fokus hinein. **Ab
Werk ist er ausgeblendet**, denn ohne Repository hätte er nichts zu zeigen.

Er hat drei Flächen übereinander, deren Grenze sich ziehen lässt:

- **Der Kopf** trägt zwei Zeilen. Oben der Branchname, oder bei losgelöstem HEAD
  der Kurzhash mit dem Zusatz „(abgelöst)", oder der Satz, dass dieser Ordner in
  keinem Repository liegt. Darunter die Statuszusammenfassung, oder „noch kein
  Commit" in einem Repository ohne Commit.
- **Die Verlaufsliste** führt je Zeile Kurzbeschreibung, Autor, Datum und
  Kurzhash.
- **Die Einzelheiten** zeigen für den ausgewählten Commit die vollständige
  Nachricht, Autor mit E-Mail, Datum und den vollen Objektnamen. Der Text ist
  bewusst nicht markierbar und nicht kopierbar.

Solange keine Antwort da ist, steht nichts: kein Platzhaltertext und kein
Fortschrittsanzeiger.

**Bedient wird die Liste mit Auf- und Ab-Pfeil.** Am Ende angekommen, bewegt der
Ab-Pfeil nichts mehr, sondern lädt den nächsten Schwung Commits nach. Das
geschieht auf diesen Tastendruck hin und nicht von selbst beim bloßen Erreichen
des Endes; wie groß ein Schwung ist, sagt `VERLAUFSSCHRITT` in
`crates/krk-core/src/git/lauf.rs`.

**Der Verlauf gilt dem ganzen Repository, die Marken und die Zusammenfassung
gelten dem angezeigten Ordner.** Wer wissen will, ob im ganzen Repository alles
sauber ist, bekommt aus KRK keine Antwort darauf. Der Zuschnitt ist gemessen und
nicht geraten: eine repositoryweite Zahl kostet über einem großen Ordner ein
Vielfaches der ordnerweiten.

Die Spalte „Marke" der Dateiliste trägt die Git-Marke eines Eintrags, ein
Zeichen: `M` geändert, `S` vorgemerkt, `N` neu, `K` in Konflikt, `U`
umbenannt, `?` unbekannt. Ein unveränderter Eintrag trägt kein siebtes Zeichen,
sondern eine leere Zelle. **Diese Spalte steht ab Werk**, anders als der Bereich
selbst, und daran hängt eine Folge, die man sonst nicht sieht: nachgesehen wird,
sobald **entweder** der Bereich **oder** die Markenspalte sichtbar ist. Wer den
Bereich ausblendet und die Spalte stehen lässt, hat den Statuslauf weiterhin bei
jedem Ordnerwechsel.

**Eine Datei, die auf einem Cloudlaufwerk nur in der Cloud liegt, lädt die
Markenspalte nicht herunter, um ihren Inhalt zu vergleichen.** Das gilt nicht
für die Dateien `.gitignore` und `.gitattributes` des Repositorys: sie liest
KRK beim Nachsehen weiter, und liegen sie nur in der Cloud, können sie dafür
heruntergeladen werden. Ob eine ausgelagerte Datei geändert ist, liest KRK dann allein an
ihren Angaben im Dateisystem ab. Hat sie eine andere Größe als im Index, trägt
sie `M`. Stimmen Größe, Änderungsdatum und die übrigen Angaben, trägt sie keine
Marke: eine ausgelagerte Datei, an der seit dem letzten `git status` nichts
geändert ist, bleibt ohne Zeichen, auch wenn das Auslagern ihren Statuszeitpunkt
(ctime) verschoben hat. `?` trägt sie, wenn sich ohne ihren Inhalt nicht sagen
lässt, ob sie geändert ist: die Größe ist gleich, aber das Änderungsdatum oder
eine der übrigen Angaben außer dem Statuszeitpunkt weicht ab, oder sie ist so kurz vor dem letzten Auffrischen des Index geändert worden,
dass gleiche Angaben nichts beweisen. Ein Ordner trägt `?`, wenn darunter so
eine Datei liegt und nichts Gewichtigeres als „vorgemerkt" oder „neu" bekannt
ist; ein `M`, `U` oder `K` im selben Ordner geht vor. Eine Änderung, die Größe,
Änderungsdatum und Inode unberührt lässt, sieht KRK an einer ausgelagerten
Datei nicht.

**Was einen Wechsel übersteht und was nicht:**

| Anlass | Der Befund |
|---|---|
| Ordnerwechsel | fällt ganz, auch die Nachladehöhe |
| Tabwechsel | fällt ganz, die Auswahl im Verlauf eingeschlossen |
| Wechsel des aktiven Dateifensters | bleibt stehen, denn jede Tabliste hält ihren eigenen |

Vier Dinge, die ein Nutzer sonst schmerzhaft lernt:

- **KRK beobachtet `.git` nicht.** Wer in einem Terminal committet, während KRK
  denselben Ordner zeigt, sieht die Änderung erst, wenn dieser Ordner neu
  gelesen wird.
- **KRK schreibt nichts.** Kein Commit, kein Stage, kein Checkout, keine Sperre
  auf dem Repository. Gelesen wird über `gix` im eigenen Prozess, das
  `git`-Binary wird dafür nicht gerufen.
- **Submodule sind ausgenommen.** Ein geänderter Submodul-Zeiger erscheint nicht
  als Marke.
- **In einem Ordner ohne Repository bleibt es still.** Ein Satz im Kopf, eine
  leere Markenspalte, und keine Meldung in der Statuszeile. Der Bereich blendet
  sich nie selbst aus.

---

## Bereiche ein- und ausblenden

Die Fensterzeile trägt von links nach rechts die Lesezeichen- und Geräteleiste,
die zwei Dateifenster, und am rechten Rand die Vorschau, den Editor und den
Git-Bereich, die sich dort dieselbe Fläche teilen.

| Taste | Bereich |
|---|---|
| `opt+cmd+l` | Lesezeichen- und Geräteleiste |
| `opt+cmd+left` | linkes Dateifenster |
| `opt+cmd+d`, `opt+cmd+right` | zweites Dateifenster |
| `f3`, `cmd+y` | Vorschau |
| `opt+cmd+b` | Editor |
| `opt+cmd+r` | Git-Bereich |
| `ctrl+left`, `ctrl+right` | aktiven Bereich verschmälern und verbreitern |

Dieselben Schalter stehen als Ankreuzfelder in der Bereichsleiste am
Fensterfuß, zusammen mit denen für die schaltbaren Spalten der Dateilisten und
den zwei Suchschaltern „Deep" und „Content". Ein Klick dort nimmt denselben Weg
wie ein Tastendruck.

**Mindestens ein Dateifenster bleibt stehen.** Welches von beiden, ist offen:
abgewiesen wird der Befehl, der das letzte sichtbare ausblenden würde.

**Eine gespeicherte Breite ist ein Anteil und keine Zusage in Punkten.** Die
verfügbare Breite verteilt sich im Verhältnis der Wünsche aller sichtbaren
Bereiche, wobei die Mindestbreite gegen den Anteil gewinnt. Zwei Bereiche im
Verhältnis zwei zu eins stehen deshalb auch dann noch so zueinander, wenn ein
dritter dazukommt.

Die Fokusbefehle liegen auf `shift+cmd+<Buchstabe>`: `l` für die Leiste, `d`
für das Dateifenster, `y` für die Vorschau, `e` für den Editor, `b` für den
Git-Bereich. Der Rahmen um jeden Bereich sagt, wer die Tasten annimmt, und
daneben, welches Dateifenster das aktive ist.

---

## Lesezeichen

Die Leiste ganz links führt eine Liste mit bis zu drei Überschriften. Oben die
Lesezeichen aus `bookmarks.toml`, in der Reihenfolge, in der sie dort stehen;
darunter „Verbindungen“, ebenfalls aus `bookmarks.toml`, aber nur, sobald dort
mindestens eine Verbindung steht; unten „Geräte und Orte", die KRK beim System
erfragt und nie ablegt: die Datenträger kommen kurz nach dem Start hinzu, und
antwortet eine Platte nicht, bleibt die Liste beim letzten Stand. Wie eine
Verbindung entsteht und was ein Klick auf sie tut, steht unter „Verbindungen“ im Abschnitt über den
Notizordner.

| Taste | Wirkung |
|---|---|
| `cmd+d` | Lesezeichen anlegen |
| `ctrl+u` | umbenennen |
| `ctrl+delete` | löschen |
| `opt+up`, `opt+down` | in der Liste nach oben und unten verschieben |
| `shift+cmd+l` | Fokus in die Leiste |
| `shift+cmd+d` | Fokus zurück in das Dateifenster |

Löschen und Umbenennen tragen eigene Kombinationen, weil `delete` und
`shift+f6` nur im Dateifenster wirken.

**`cmd+d` legt zwei verschiedene Sorten an, je nach Fokus.** Im Dateifenster
merkt es den angezeigten Ordner. Im Editor merkt es die Zeile der Schreibmarke
als Textmarke. Beide Sorten stehen in derselben Liste, und das Sinnbild vor der
Beschriftung sagt, welche es ist. Die dritte Sorte, die Verbindung, legt
`cmd+d` allein in der Tabelle der `secrets.txt` des Notizordners an, für den
gewählten Eintrag
(unter „Verbindungen“, „Eine Verbindung anlegen“); sonst entsteht sie über
„Verbinden…“ im Kontextmenü der Dateiliste.

**Umbenennen und Verschieben wirken auf Verbindungen wie auf Lesezeichen.**
`ctrl+u` ändert allein die Beschriftung in der Leiste, und die Verbindung findet
ihren Eintrag in `secrets.txt` weiter unter dem alten Namen. `opt+up` und
`opt+down` verschieben innerhalb der eigenen Gruppe und nie über eine
Überschrift hinweg. `ctrl+delete` nimmt allein das Lesezeichen; der Eintrag in
`secrets.txt` bleibt stehen.

Ein Lesezeichen, dessen Ziel fort ist, bleibt stehen und trägt den Zusatz
„(fehlt)". Die Zeile ist zusätzlich grau, aber das Wort ist das Kennzeichen,
nicht die Farbe. Geprüft wird im Hintergrund: gleich nach dem Start und nach dem
Anlegen kann der Zusatz einen Augenblick fehlen, und auf einer Freigabe, die
nicht antwortet, so lange, bis sie antwortet. Wählst du das Lesezeichen aus,
fragt KRK sein Ziel sofort neu und nennt den Grund, falls es fehlt. Eine Verbindung trägt den Zusatz nie: ob ihr Eintrag in
`secrets.txt` noch steht, weiß KRK erst nach dem Entschlüsseln, und die Leiste
entschlüsselt nichts.

---

## Leseprofile

Wählt man im Dateifenster einen **Ordner** aus, zeigt die Vorschau seine
Metadaten. Für Orte, die KRK erkennt, steht dort stattdessen eine
Zusammenfassung des Inhalts. Eine Datei und eine Verknüpfung erreichen diese
Anzeige nie.

Welche Orte erkannt werden und was in der Zusammenfassung steht, sagt
`~/Library/Application Support/KRK/readers.toml`. Die Datei erklärt sich in
ihren eigenen Kommentaren; das Folgende ist, was man wissen muss, bevor man sie
aufschlägt.

**Die Erkennung läuft in zwei Durchgängen, und der erste schlägt den zweiten.**
Zuerst wird bei jedem Profil das Muster `pfad` gegen den vollen Ordnerpfad
gehalten. Erst wenn keines trifft, wird bei jedem Profil das Muster
`kennzeichen` gegen die Namen der Einträge im Ordner gehalten. Innerhalb eines
Durchgangs gewinnt das erste Profil in Dateireihenfolge; die Reihenfolge der
Blöcke ist damit die Rangordnung.

Ein Profil trägt Zeilen, und jede Zeile trägt genau einen von vier Bausteinen:
`zaehlung` zählt Treffer über eine Ebene und lässt sich mit `muster`, `typ` und
`versteckt` einschränken, `juengste` nennt die N jüngsten Einträge, `feld` fängt
eine Gruppe aus dem Inhalt einer Datei, `vorhandensein` antwortet mit ja oder
nein. Jeder nimmt ein `ordner` entgegen, und darin darf **ein** `*` stehen, das
für ein ganzes Namensstück steht; `juengste` und `feld` nehmen keines, denn
beide lesen Dateien und brauchen deren Pfad.

**Trifft kein Profil, tritt ein eingebautes Default-Profil hinzu.** Es zählt den
Ordnerinhalt nach Dateien, Ordnern und Verknüpfungen, versteckte Einträge
mitgerechnet, und seine drei Zeilen treten **unter** die Metadaten, statt sie zu
ersetzen. Trifft dagegen ein Profil aus der Datei, ersetzt dessen Zusammenfassung
die Metadaten vollständig, und die drei Zählzeilen fallen weg. Abschalten oder
anpassen lässt sich das Default-Profil nicht; wer es anders will, schreibt ein
eigenes Profil mit denselben Zeilen.

**Ein Fehler kostet unterschiedlich viel.** Ein verschriebener Schlüssel in
einem Baustein kostet die **ganze Datei**: sie gilt als beschädigt, wird
beiseitegelegt, und KRK läuft ohne jedes Profil weiter. Ein kaputtes
Erkennungsmuster kostet das ganze Profil. Ein Fehler in einer Zeile kostet nur
diese Zeile, die dann ihre Beschriftung mit einem Platzhalter zeigt.

### Was die mitgelieferten Profile für eine fusion-Werkbank tun

Die Auslieferungsfassung bringt Profile für zwei Werkbank-Arten mit, fusion und
flight. Wie viele es insgesamt sind, zählt
`grep -c '^\[\[profil\]\]' resources/default-readers.toml`. Für eine
fusion-Werkbank sind es diese:

| Profil | erkennt | zeigt |
|---|---|---|
| die Wurzel | den Ordner mit `.fusion-setup` darin | Projekt, Einrichtungszeitpunkt, fusion-Fassung, Zahl der Arbeitspakete, offene gemeinsame Defekte, Nachrichten im Forum |
| Projektwurzel mit fusion-Werkbank | den Ordner, der `fusion-workbench` enthält | dieselben Angaben, eine Ebene höher gelesen |
| ein Arbeitspaket | einen Ordner unmittelbar unter `work-packages/`, an seinem Pfad | Titel des Arbeitspakets, seinen Status, die Querverweise, wer es eingetragen hat, und den Text der Directive |
| alle Arbeitspakete | `work-packages/` | Arbeitspakete gesamt und die offenen Defekte aller Arbeitspakete |
| der gemeinsame Speicher | `shared/` | je Unterspeicher die Zahl der Datensätze und das jüngste Datum, bei Verläufen und Untersuchungen nur die Zahl |
| ein Speicher | einen der Unterspeicher | Zahl der Datensätze und die jüngsten davon |
| ein Defektspeicher | `issues/` | Datensätze gesamt, offen, geschlossen, zurückgestellt, und die jüngsten davon |
| der Ablagespeicher | `archive/` | Zahl der Läufe und das Datum der letzten Ablage |

Praktisch heißt das: ein Klick auf den Projektordner beantwortet „wie viele
Arbeitspakete gibt es, wie viele Defekte sind offen, und liegt eine Nachricht",
ein Klick auf den Ordner eines Arbeitspakets beantwortet „was war die Directive
und wie weit ist sie", und ein Klick auf `issues/` beantwortet „wie viel liegt
hier offen".

Die Profile folgen den Ordnernamen ab fusion 12: `work-packages/`, `plans/` und
`consultations/`. Eine Werkbank, die ihre Speicher noch unter den Namen von
vor fusion 12 führt, erkennen sie an diesen Stellen nicht, und die Vorschau
zeigt dort die Metadaten; `/fusion:migrate` benennt die Ordner um.

**Und die Einschränkung von oben gilt hier:** neue Profile einer neuen
KRK-Fassung kommen nicht von selbst. Dass es welche gibt, meldet KRK beim ersten
Start der neuen Fassung, und „Neuerungen anzeigen" nennt sie beim Namen. Wer
schon eine eigene `readers.toml` hat, sieht die umbenannten Profile erst nach
einem Zurücksetzen. Der erste Weg ist „Auf Werkseinstellungen zurücksetzen…“ im
Menü „KRK“: die Vorschau zeigt die mitgelieferten Profile sofort, ohne
Neustart, und die eigene Datei liegt mit Zeitstempel im Ablageordner. Der
Befehl setzt dabei auch `settings.toml` und `keymap.toml` zurück, mit allen
eigenen Tastenzuweisungen. Wer allein die Profile zurückholen will, beendet
KRK, legt `readers.toml` **beiseite** und startet KRK neu; sie entsteht dann
neu aus der Auslieferungsfassung. Eigene Zeilen holt man sich auf beiden Wegen
aus der beiseitegelegten Datei zurück. Im Einzelnen stehen die Wege oben unter
den Neuerungen und in `README.md` unter „Neuerungen an den eigenen Dateien
übernehmen".

### Die Bildfolge: durch die Fotos eines Jahres oder Monats blättern

Ein Profil kann statt Zeilen eine **Bildfolge** tragen. Trifft es den
ausgewählten Ordner und liegen darunter Fotos, zeigt die Vorschau das erste
Foto statt einer Zusammenfassung. Die Auslieferungsfassung bringt dafür zwei
Profile mit: „Fotos: ein Jahr“ für einen Ordner `…/Fotos/2008` und „Fotos: ein
Monat“ für einen Ordner `…/Fotos/2008/08`, gleich wo `Fotos` liegt. Ein Ordner
`Fotos/Urlaub` oder `Fotos/2008/August` trifft keines der zwei; wer seine
Fotos unter anderen Namen ablegt, schreibt das Muster in `readers.toml` um,
und die Datei zeigt dazu ein Beispiel unter „Die Bildfolge“.

**Sie gilt für den ausgewählten Ordner**, wie jede Zusammenfassung. Die
Jahresfolge sieht man, wenn in `Fotos` die Zeile `2008` ausgewählt ist, die
Monatsfolge, wenn in `Fotos/2008` die Zeile `08` ausgewählt ist.

**Ohne ausgewählte Zeile gilt der angezeigte Ordner.** Wer in `Fotos/2008`
oder `Fotos/2008/08` hineingeht, hat dort keine Zeile ausgewählt, und die
Vorschau zeigt die Folge dieses Ordners. Cmd+Pfeil hoch blättert dann in
dieser Folge und steigt nicht nach oben; auf dem ersten Foto geschieht nichts.
Aufsteigen geht dort mit Pfeil links.

- **Welche Fotos:** Dateien mit den Endungen png, jpg, jpeg, gif, tif, tiff,
  heic, heif, bmp und icns, gleich wie geschrieben. Versteckte Dateien, deren
  Name mit einem Punkt beginnt, zählen nicht. Beim Jahr zählen allein die
  Fotos, die unmittelbar in einem Monatsordner liegen.
- **In welcher Reihenfolge:** die Monatsordner nach ihrem Namen, also alle
  Fotos aus `01` vor allen aus `02`. Innerhalb eines Monats nach dem
  Aufnahmedatum aus den Bilddaten; wo die Bilddaten keines hergeben, gilt das
  Änderungsdatum, bei gleichem Zeitpunkt der Name. Ein Monatsordner ohne Fotos
  wird übersprungen.
- **Blättern:** Cmd+Pfeil runter zeigt das nächste Foto, Cmd+Pfeil hoch das
  vorige. Am ersten und am letzten Foto tut die Taste nichts, und die Folge
  beginnt nicht von vorn. Die Auswahl in der Dateiliste bleibt dabei stehen.
- **Zum Foto springen:** Return führt die Dateiliste in den Ordner des
  angezeigten Fotos und wählt es dort aus; die Liste beginnt dort wie jeder
  betretene Ordner nach Name aufsteigend, und ein Filtertext bleibt nach derselben Regel stehen wie bei jedem
  Ordnerwechsel. Verdeckt er das Foto, sagt die Statuszeile „IMG_0970.jpg ist
  ausgefiltert.“, ist das Foto inzwischen fort, „IMG_0970.jpg ist nicht mehr
  da.“. Solange das angezeigte Foto noch vorbereitet wird, springt Return
  nicht und meldet „Die Bildfolge wird noch vorbereitet.“.
- **Nur mit dem Fokus in der Dateiliste.** Mit dem Fokus in der Vorschau
  gelten Cmd+Pfeil wie bisher.
- **Die Statuszeile** zeigt „Bild 3 von 41“, solange eine Bildfolge steht.
  Eine Folge nimmt höchstens 7.500 Fotos aus höchstens 60 Ordnern auf und
  liest je Ordner höchstens 10.000 Einträge; greift eine dieser Grenzen, enthält
  sie die ersten Fotos, und die Statuszeile nennt die Grenze, etwa „(Folge nach
  7.500 Fotos gekürzt)“, „(Folge nach 60 Ordnern gekürzt)“ oder „(Folge an
  10.000 Einträgen eines Ordners gekürzt)“. Solange die Aufnahmedaten gelesen werden, steht in der Vorschau
  „Die Bildfolge wird vorbereitet: 1.000 Fotos.“, und die Dateiliste nimmt
  jeden Tastendruck an.
- **Ein neuer Ordner, eine neue Folge:** wechselt die Auswahl und kommt sie
  zurück, beginnt die Folge wieder beim ersten Foto. Liegt in einem getroffenen
  Ordner kein einziges Foto, zeigt die Vorschau die gewohnten Metadaten mit den
  drei Zählzeilen.

**An diesen Orten wechseln Cmd+Pfeil hoch und Return ihren Sinn.** Cmd+Pfeil
hoch heißt dort „Voriges Bild“ und nicht „In den übergeordneten Ordner“, Return
heißt „Zum angezeigten Bild springen“ und nicht „Mit dem Standardprogramm
öffnen“, auch im angezeigten Jahres- oder Monatsordner ohne ausgewählte Zeile.
Überall sonst gilt die gewohnte Bedeutung, und **Pfeil links führt in
jeder Lage in den übergeordneten Ordner**. Die drei Befehle „Nächstes Bild“,
„Voriges Bild“ und „Zum angezeigten Bild springen“ stehen im Menü „Vorschau“
und in der F1-Ansicht in der Gruppe „Vorschau“; dass zwei davon eine
Kombination mit einem Befehl des Dateifensters teilen, ist kein Konflikt,
denn sie wirken allein, solange eine Bildfolge steht.

**Die zwei Profile übernehmen, wer KRK schon gestartet hat.** Eine vorhandene
`readers.toml` bekommt sie nicht von selbst; „Neuerungen anzeigen“ nennt sie
beim Namen. Zwei Wege gibt es:

1. **„Auf Werkseinstellungen zurücksetzen…“** im Menü „KRK“. Die zwei Profile
   wirken sofort, ohne Neustart. **Der Befehl setzt zugleich die Belegung und
   die Einstellungen zurück:** `keymap.toml` mit allen eigenen
   Tastenzuweisungen und `settings.toml` stehen danach im Auslieferungszustand,
   die alten Dateien liegen mit Zeitstempel im Ablageordner. **Der Notizordner
   bleibt**, samt seinem gewählten Ort und seinem Inhalt.
2. **Von Hand:** die zwei `[[profil]]`-Blöcke vom Ende der Auslieferungsfassung
   (`resources/default-readers.toml`, Abschnitt „Die Profile für Fotoordner“)
   bei ausgeschaltetem KRK in die eigene `readers.toml` kopieren. Die übrige
   Datei bleibt, wie sie ist.

**Wer eine eigene `keymap.toml` führt, findet die drei Befehle unbelegt.** Sie
stehen im Menü „Vorschau“ und wirken von dort aus, nur ohne Kombination. Belegt werden sie in
der F1-Ansicht: den Befehl wählen, **Zuweisen** (`cmd+t`), die Kombination
drücken, die Ansicht verlassen. `cmd+up` und `return` lassen sich dabei
zuweisen, obwohl „In den übergeordneten Ordner“ und „Mit dem Standardprogramm
öffnen“ sie tragen. Die Auslieferungsbelegung zurückzuholen (`cmd+r` in der
F1-Ansicht) ist dafür der falsche Weg, denn es nimmt alle eigenen
Zuweisungen mit.

---

## Der Notizordner

`f2` oder `cmd+k` führt in den Notizordner, ab Werk `~/krkhome/`, gleich wo der
Fokus gerade steht. Das aktive Dateifenster zeigt den Ordner, und der Fokus geht
dorthin. Steht in diesem Dateifenster schon ein Tab auf den Notizordner, wird er
sichtbar; sonst entsteht ein neuer. Ein Blatt geht dabei nicht auf. Der Tab ist
ein gewöhnlicher Tab der Dateiliste und steht nach einem Neustart wieder da. Wo
der Notizordner liegt, wählt man über „Ort wählen…“ oder trägt es in
`settings.toml` ein; davon handelt „Der Ort des Notizordners“ weiter unten.

**Alle Befehle zum Notizordner stehen im Hauptmenü „Home“**, gleich hinter
dem Anwendungsmenü: „Notizordner öffnen“, „Protokoll anlegen“, „Ort wählen…“,
die sechs Befehle der Tabellen im Editor und „PIN ändern“. Unter „Anwendung“ und
„Editor“ stehen sie
nicht mehr. Tasten und Wirkung der älteren Befehle sind geblieben, nur der Platz
in der Menüleiste hat sich geändert. „Ort wählen…“ hat ab Werk keine Taste; wer
eine will, weist sie in der Belegungsansicht (F1) zu. Mit einer eigenen
`keymap.toml` steht der Befehl ohne Kürzel unter „Home“, hinter den Befehlen,
die die eigene Datei dort nennt, und dafür ist an der eigenen Belegung nichts zu
tun.

**Der Notizordner führt `tasks.txt`, `secrets.txt`, `quicknote.txt` und den
Unterordner `minutes/`.** Beim ersten `f2` legt KRK den Ordner an, und darin
`tasks.txt`, `secrets.txt` und `minutes/`; `quicknote.txt` entsteht erst, wenn
die Quicknote zum ersten Mal sichert (siehe „Wo der Text der Quicknote liegt“).
Fehlt später eine der zwei Dateien oder der Unterordner, legt der nächste `f2`
sie wieder an, die Dateien leer mit null Bytes. Wer den Ordner schon aus einer
früheren Fassung hat, bekommt `minutes/` beim nächsten `f2` dazu; alles andere
bleibt, wie es ist. Eine vorhandene Datei überschreibt KRK nie. Vorhandene
`notes.txt` und `appointments.md` aus einer früheren Fassung bleiben liegen und
sind gewöhnliche Dateien, die KRK nicht mehr anlegt und nicht mehr als Tabelle
zeigt. Wer aus einer früheren Fassung noch eine `.secrets.txt`
mit Punkt hat, findet sie nach dem nächsten `f2` als `secrets.txt` wieder;
was dabei im Einzelnen geschieht, steht unter „Geheimnisse in `secrets.txt`“.
Fehlt `secrets.txt`, legt „Verbinden…“ im Kontextmenü der Dateiliste Ordner
und Dateien auf demselben Weg an wie `f2`, nur ohne einen Tab zu öffnen. Beim Start legt KRK nichts an, auch nicht für einen
wiederhergestellten Tab auf den Ordner. Steht an der Stelle des Notizordners
eine gewöhnliche Datei, oder fehlt der Ordner darüber, etwa weil ein Laufwerk
nicht eingehängt ist, nennt die Statuszeile den Grund, und kein Tab geht auf.
Steht dagegen allein an der Stelle von `minutes` eine gewöhnliche Datei, öffnet
`f2` den Notizordner trotzdem, und die Statuszeile nennt den Grund.

**Bearbeitet wird im Editor**, mit `f4` auf der ausgewählten Datei. `tasks.txt`
und die Protokolle in `minutes/` sind reiner Text und lassen sich genauso in
jedem anderen Textprogramm pflegen. `secrets.txt` ist verschlüsselt und öffnet
sich allein in KRK mit einer PIN; davon handelt „Geheimnisse in `secrets.txt`“
weiter unten.

**Eine Aufgabe in `tasks.txt`** ist eine Zeile `- [ ] <Text>`, erledigt
`- [x] <Text>`. Die Reihenfolge der Zeilen ist die Reihenfolge der Aufgaben:

```text
- [ ] Steuererklärung abgeben
- [x] Reifen wechseln
  Termin in der Werkstatt stand am Dienstag
- [ ] Zahnarzt anrufen
```

KRK liest großzügig: `- [X]`, `* [ ]`, `* [x]` und eingerückte Aufgaben gelten
ebenso. Eine eingerückte Aufgabe ist eine Aufgabe für sich und gehört nicht zur
Aufgabe über ihr. Eine Zeile, die keiner dieser Formen folgt, bleibt erhalten.
In `tasks.txt` gehört sie zur Zeile über ihr, wie die Werkstattzeile im
Beispiel.

**Eine Zeile, die mit `#` beginnt, ist eine Überschrift.** Das gilt für
`# Titel`, `## Backend` und ebenso für `#Notiz` oder einen Kommentar wie
`# erst nach Ostern`, gleich wie viele `#` dastehen. Das `#` muss das erste
Zeichen der Zeile sein; eine eingerückte Zeile mit `#` ist keine Überschrift.
Eine Überschrift gehört nie zur Aufgabe über ihr, sondern steht für sich:

```text
## Backend
- [ ] Datenbank sichern
- [ ] Protokolle aufräumen
## Frontend
- [ ] Knöpfe beschriften
```

**Die Vorschau zeigt `tasks.txt` gerendert.** Jede Aufgabe trägt ein
Kästchen: ☐ für offen, ☑ für erledigt, in der Reihenfolge der Datei. Das
Aufzählungszeichen davor fällt weg, eine Nummer wie in `1. [x] …` bleibt
stehen. Die Vorschau liest nur: ein Klick auf das Kästchen hakt nichts ab, und
die Datei wird dabei nicht geschrieben. Abgehakt wird im Editor, in der
Aufgabentabelle (siehe unten).

Eine Überschrift steht in der Vorschau als eigene fette Zeile da, ohne
Kästchen und ohne die `#` davor.

Eine andere Zeile ohne Eintragsform erscheint in der Vorschau als gewöhnlicher Text.
Wo sie steht, entscheidet, wie: unmittelbar unter einer Aufgabe zeigt die
Vorschau sie als Fortsetzungszeile dieser Aufgabe, so wie die Werkstattzeile im
Beispiel. Mit einer Leerzeile davor steht sie als eigener Absatz. KRK folgt
dabei den Regeln von CommonMark, nach denen jede Markdown-Datei gelesen wird.

**Die Formatansicht des Editors zeigt `tasks.txt` und `secrets.txt` als
Tabelle** (`ctrl+cmd+e`): `tasks.txt` mit einer Zeile je Aufgabe, `secrets.txt`
mit sechs Spalten je Eintrag. Wie man die zwei Tabellen bedient, steht am Ende
dieses Abschnitts.

**Jede Datei namens `tasks.txt` ist eine Aufgabenliste, an jedem Ort auf dem
Mac.** Die Vorschau zeigt sie mit Kästchen, und die Formatansicht des Editors
(`ctrl+cmd+e`) zeigt sie als Aufgabentabelle mit denselben Befehlen wie die
`tasks.txt` im Notizordner. Der Name muss genau so geschrieben sein: eine
`Tasks.txt` oder eine `tasks.txt.bak` bleibt gewöhnlicher Text. Eine
`.md`-Datei mit `- [ ]` zeigt die Vorschau wie bisher, ohne Kästchen. Liegt eine
`tasks.txt` in einem Archiv, zeigt die Vorschau die Kästchen; der Editor öffnet
sie dort nicht, so wenig wie in einem Ordner auf einem Server. Hat eine fremde
`tasks.txt` keine Zeilen in Aufgabenform, ist ihre Tabelle leer, und die
Rohansicht zeigt den Text unverändert; geschrieben wird allein, was man ändert.

**Jede Datei namens `secrets.txt` ist ebenso überall dieselbe Sorte Datei**: an
jedem Ort auf dem Mac öffnet sie sich allein verschlüsselt, mit der einen
gemeinsamen PIN, und die Formatansicht zeigt sie als Tabelle mit sechs Spalten.
Groß- und Kleinschreibung zählt bei ihr nicht, anders als bei `tasks.txt`: auch
`Secrets.txt` und `SECRETS.TXT` sind gemeint. Was beim Öffnen einer
unverschlüsselten geschieht, steht unter „Geheimnisse in `secrets.txt`“. Im
Notizordner hängt daran mehr als anderswo: `f2` legt `tasks.txt` und
`secrets.txt` allein dort an, und Verbindungen entstehen allein aus der
`secrets.txt` dort.

**Die Zettel des früheren Notizblatts übernimmt KRK nicht mehr.** `note-1.txt`
und `note-2.txt` bleiben unverändert im Ablageordner liegen (siehe „Wo KRK
seine eigenen Dateien ablegt“); wer ihren Text braucht, öffnet sie dort wie
jede andere Datei.

**Wer den Notizordner auf mehreren Geräten haben will, stellt ihn auf einen
Ordner in einem synchronisierten Speicher** (siehe „Der Ort des
Notizordners“). Der ältere, zweite Weg bleibt: `~/krkhome` als symbolischen
Verweis anlegen. Nötig ist er allein für den Vorgabeort, denn einen anderen Ort
wählt man über „Ort wählen…“ oder nennt ihn in `settings.toml` gleich selbst:

```sh
ln -s ~/Library/Mobile\ Documents/com~apple~CloudDocs/krkhome ~/krkhome
```

`ln -s` legt den Verweis nur an, wenn unter `~/krkhome` noch nichts steht; ein
schon angelegter Ordner zieht vorher mit seinem Inhalt an das Ziel um. KRK
behandelt dann das Ziel des Verweises als `~/krkhome/` und legt fehlende
Dateien dort an. Erkannt wird der Ordner über den Verweis `~/krkhome` und über
sein Ziel. Ein weiterer Verweis, den man selbst anderswo auf denselben Ordner
setzt, wird nicht als Notizordner erkannt: `tasks.txt` erscheint dort trotzdem
als Aufgabenliste und `secrets.txt` bleibt hinter der PIN, weil beides am Namen
der Datei hängt und nicht am Ordner; eine in `minutes/` angelegte Datei bekommt
dort aber weder Datum noch `.md`, und verloren geht nichts.

**Auch mit einer eigenen `keymap.toml` heißt der Menüeintrag „Notizordner
öffnen“.** Der Name eines Befehls kommt aus KRK selbst, in der Sprache, die
macOS für KRK gewählt hat, und nicht aus der eigenen Datei: ein Feld `name` in
`keymap.toml` wird gelesen und geduldet, aber nie angezeigt, und beim nächsten
Sichern der Belegung schreibt KRK es in der geltenden Sprache neu, damit die
Datei lesbar bleibt, wenn man sie über „Tastaturdefinition öffnen“ ansieht.
Eine `keymap.toml` aus einer früheren Fassung, die noch „Notizzettel anzeigen“
trägt, lädt deshalb ohne Fehler und ohne Meldung; die Meldung beim Start
vergleicht allein die Kennungen der Befehle, und die Kennung ist geblieben.
`f2` und `cmd+k` führen in den Notizordner, und der Eintrag steht unter dem
heutigen Namen im Menü „Home“. **Einen Handgriff an der eigenen Belegung
braucht das nicht**, und `cmd+r` in der Belegungsansicht ist dafür nicht nötig:
es setzt die ganze eigene Belegung auf die Auslieferungsfassung zurück, also
auch jede eigene Tastenzuweisung, und am Namen änderte es nichts.

### Protokolle in `minutes/`

**`minutes/` ist der Unterordner des Notizordners für Protokolle**, und `f2`
legt ihn an, wenn er fehlt. Er ist ein Ordner wie jeder andere, mit einer
Besonderheit: dem Namen einer Datei, die man dort neu anlegt.

**„Leere Datei anlegen“ (`ctrl+cmd+n`) setzt unmittelbar in `minutes/` Datum und
Uhrzeit vor den getippten Namen und hängt `.md` an.** Die Datei heißt dann
`JJMMTT-HHMM-<Name>.md`, mit der Ortszeit in dem Augenblick, in dem man den
Namen bestätigt. Wer am 11. November 2026 um 14:05 Uhr `Besprechung` tippt,
bekommt `261111-1405-Besprechung.md`. Das Namensblatt sagt es dort unter dem
Feld: „Datum, Uhrzeit und .md werden ergänzt: JJMMTT-HHMM-<Name>.md“. Getippt
wird also allein der Name:

| Getippt | Angelegt um 14:05 Uhr am 11.11.2026 |
|---|---|
| `Besprechung` | `261111-1405-Besprechung.md` |
| `Besprechung.md` | `261111-1405-Besprechung.md`, `.md` wird nicht verdoppelt |
| `Besprechung.MD` | `261111-1405-Besprechung.MD`, die Schreibweise der Endung bleibt |
| `liste.txt` | `261111-1405-liste.txt.md`, eine andere Endung bleibt, und `.md` kommt dahinter |

Ein vergebener Name wird auch hier nie überschrieben. Lässt sich die Ortszeit
nicht bestimmen, legt KRK nichts an, und die Statuszeile sagt „Das heutige
Datum ließ sich nicht bestimmen.“

**Die Regel gilt allein für „Leere Datei anlegen“, und allein unmittelbar in
`minutes/`.** In jedem anderen Ordner entsteht die Datei unter dem getippten
Namen, auch in einem Unterordner von `minutes/` und in einem Ordner, der
anderswo `minutes` heißt. „Ordner anlegen“, Umbenennen, Stapelumbenennen,
Duplizieren, Kopieren und Verschieben lassen jeden Namen, wie er ist, auch in
`minutes/`: eine hineinkopierte Datei behält ihren Namen, und wer ein Protokoll
umbenennt, bekommt genau den Namen, den er tippt.

**„Protokoll anlegen“ (`cmd+m`) führt aus jeder Lage dorthin und fragt sofort
nach dem Namen.** Der Befehl steht im Menü „Home“ gleich hinter „Notizordner
öffnen“ und wirkt wie `f2`, gleich wo der Fokus steht: das aktive Dateifenster
zeigt `minutes/`, in einem vorhandenen Tab auf diesen Ordner oder sonst in einem
neuen, und das Namensblatt von „Leere Datei anlegen“ geht auf, mit dem Hinweis
von oben. Die Eingabetaste legt die Datei mit Datum, Uhrzeit und `.md` an;
`esc` legt nichts an, und der Tab auf `minutes/` bleibt stehen. Fehlen der
Notizordner oder `minutes/`, legt der Befehl sie an wie `f2`. Lässt sich
`minutes/` nicht anlegen, etwa weil an seiner Stelle eine gewöhnliche Datei
steht, nennt die Statuszeile den Grund, und es geht weder ein Tab noch das Blatt
auf. Geschrieben wird das Protokoll danach im Editor, mit `f4` auf der neuen
Datei.

**Vor dem Text eines Protokolls trägt der Editor drei Schaltflächen: Kopieren,
Singlestrip und Format.** Sie stehen oben in der Fläche, unter dem Kopf des
Editors und über dem Text, und es sind die drei gleichnamigen der Quicknote.
Sie erscheinen für jede Datei unmittelbar in `minutes/`, gleich mit welcher
Endung, solange der Editor ihren Text zeigt; eine CSV-Datei dort trägt sie in
der Rohansicht und nicht in der Tabelle. Vor jeder anderen Datei fehlen sie,
auch vor einer in einem Unterordner von `minutes/` und in einem Ordner, der
anderswo `minutes` heißt, und die drei Befehle sind dort ausgegraut.

- **Kopieren** legt den **ganzen** Text in die Zwischenablage, nicht die
  Auswahl, und zwar so, wie er im Editor steht, auch ungesichert. Das Protokoll
  bleibt stehen und offen: anders als in der Quicknote wird nichts geleert und
  nichts geschlossen. Die Statuszeile sagt „Das Protokoll ist in der
  Zwischenablage“ und nennt die Zahl der Zeichen. Ein leeres Protokoll kopiert
  nichts, und die Zwischenablage bleibt, wie sie war. `shift+f10` tut dasselbe
  wie die Schaltfläche.
- **Singlestrip** und **Format** wirken auf die Auswahl, und ohne Auswahl auf
  den ganzen Text, wie unter „Singlestrip und Format“ beschrieben. `cmd+z`
  nimmt die Umformung zurück. Sie ändert zunächst allein den Text im Editor:
  in die Datei kommt sie erst mit `cmd+s`, und bis dahin zeigt der Kopf des
  Editors den ungesicherten Stand an wie nach jedem Tippen.

**Singlestrip ist auch hier für eine markierte Befehlszeile gedacht und nicht
für das ganze Protokoll.** Es liest ein `#` am Wortanfang als Kommentar eines
Befehls, und ohne Auswahl entfernt es deshalb den Text des Protokolls ab der
ersten Zeile, die mit `#` beginnt, samt allem danach. Ein Protokoll, das mit
einer Überschrift wie `# Treffen` beginnt, steht danach leer im Editor, und die
Statuszeile meldet dazu nichts; `cmd+z` holt den Text zurück, und in die Datei
kommt die Änderung erst mit `cmd+s`.

Ist die Quicknote offen, gelten die drei ihr und nicht dem Protokoll darunter.

**Mit einer eigenen `keymap.toml` trägt „Protokoll anlegen“ keine Taste.** KRK
hängt den Befehl beim Start unbelegt an, und über das Menü „Home“ wirkt er
trotzdem. Wer `cmd+m` dafür will, weist es einzeln zu: **F1**, „Protokoll
anlegen“ wählen, **Zuweisen** (`cmd+t`), `cmd+m` drücken, die Ansicht mit
„Fertig“ verlassen. **Nicht `cmd+r`**: es brächte die Taste zwar mit, setzt aber
die ganze eigene Belegung auf die Auslieferungsfassung zurück, also auch jede
eigene Tastenzuweisung.

### Der Ort des Notizordners

**Wo der Notizordner liegt, steht in `settings.toml` unter `notizordner`**, ab
Werk:

```toml
notizordner = "~/krkhome"
```

Gesetzt wird der Wert auf zwei Wegen: über „Ort wählen…“ im Menü „Home“, das
sofort gilt, oder von Hand in der Datei, was ab dem nächsten Start gilt. Beide
Wege prüfen den Ort nach denselben Regeln.

Der Wert beginnt mit `~/` für das eigene Benutzerverzeichnis oder mit `/`, etwa
`"~/Dropbox/Notizen"` oder `"/Volumes/Daten/Notizen"`. Ein leerer oder
relativer Wert, `~` allein, `~name/…` für ein fremdes Benutzerverzeichnis, ein
Wert, der kein Text ist, und ein Ort im Ablageordner von KRK gelten nicht.
**Einen Ersatzort setzt KRK dann nicht ein**: die Statuszeile nennt den Wert
beim Start, `f2` nennt ihn noch einmal, legt nichts an und öffnet keinen Tab.
Fehlt der Schlüssel in der eigenen Datei, gilt `~/krkhome`.

**„Ort wählen…“ öffnet einen Ordnerdialog am Hauptfenster**, der beim geltenden
Ort beginnt und fragt „Wo soll der Notizordner liegen?“. Wählen lässt sich
genau ein Ordner und keine Datei, übernommen wird er mit „Wählen“. Ein
Finder-Alias auf einen Ordner führt zu diesem Ordner, und einen neuen Ordner
legt man im Dialog selbst an. `esc` oder „Abbrechen“ schließt den Dialog, und
nichts ändert sich.

**Der gewählte Ort gilt sofort.** KRK trägt ihn als `notizordner` in
`settings.toml` ein: einen Ordner im eigenen Benutzerverzeichnis in der Form
`~/…`, jeden anderen mit vollem Pfad. Die Statuszeile nennt beide Orte:

> Der Notizordner ist jetzt „~/Dropbox/Notizen“; am alten Ort „~/krkhome“ bleibt
> alles liegen, und F2 führt zum neuen

Jeder Tab auf dem alten oder dem neuen Ort liest seinen Ordner neu, auch ein
verdeckter, und die Vorschau lädt eine `tasks.txt` dort ohne neue Auswahl neu;
gerendert erscheint sie an beiden Orten, weil jede `tasks.txt` eine
Aufgabenliste ist. **Angelegt
wird dabei nichts, und kein Tab geht auf.** Was am neuen Ort fehlt, legt erst
der nächste `f2` an. Ist der gewählte Ordner schon der Notizordner, bleibt alles,
wie es ist:

> „~/krkhome“ ist schon der Notizordner; settings.toml bleibt, wie sie ist

Nannte `settings.toml` seit dem Start von Hand einen anderen Ort, und man wählt
den geltenden, schreibt KRK ihn zurück und meldet: „settings.toml nannte seit
dem Start einen anderen Ort; jetzt steht dort wieder „~/krkhome“, und der
Notizordner bleibt, wo er ist“.

**Solange der Editor eine Datei des Notizordners hält, wählt KRK keinen anderen
Ort.** Gemeint sind `tasks.txt` und `secrets.txt`, am geltenden Ort wie am
gewählten, und nicht die Dateien dieser Namen in anderen Ordnern; das zweite trifft etwa eine `tasks.txt`, die am gewählten Ort offen
ist. Die Statuszeile nennt die Datei:

> Zuerst tasks.txt im Editor schließen; solange der Editor eine Datei des
> Notizordners hält, wählt KRK keinen anderen Ort

Ein gewählter Ordner, der nach den Regeln oben nicht gilt, wird mit derselben
Meldung abgewiesen wie ein Wert von Hand. Für den Ablageordner von KRK prüft
„Ort wählen…“ zusätzlich, ob der Ordner erst über einen Verweis dorthin führt.
In jedem dieser Fälle bleibt der geltende Ort.

**In eine beschädigte `settings.toml` schreibt KRK nicht**, und der Ort bleibt,
wie er ist. Die Statuszeile nennt den Befund:

> settings.toml ist zuerst von Hand zu berichtigen, KRK schreibt sie so nicht: …

**Ist `settings.toml` ein symbolischer Verweis**, etwa weil sie selbst in einem
synchronisierten Speicher liegt, ersetzt KRK den Verweis nicht durch eine Datei.
Die Statuszeile gibt stattdessen die Zeile mit, die man von Hand in die
Zieldatei einträgt:

> settings.toml ist ein symbolischer Verweis, und KRK ersetzt ihn nicht durch
> eine Datei; der Ort bleibt, wie er ist. Von Hand in die Zieldatei eintragen:
> notizordner = "~/Dropbox/Notizen"

Die eingetragene Zeile gilt dann wie jeder Wechsel von Hand ab dem nächsten
Start. Ist die Datei nicht lesbar oder lässt sie sich nicht schreiben, sagt die
Statuszeile das ebenso, und die Datei bleibt, wie sie war. Fehlt `settings.toml`
ganz, legt „Ort wählen…“ sie aus der Auslieferungsfassung an, mit dem gewählten
Ort.

**Ein Wechsel verschiebt nichts**, gleich auf welchem Weg er kommt. Die Dateien
am alten Ort bleiben liegen, und was am neuen Ort fehlt, legt erst der nächste
`f2` dort leer an; beim Start legt KRK nie etwas an. Ein Wechsel von Hand in
`settings.toml` gilt ab dem nächsten Start, und die Statuszeile nennt dann einmal
den neuen und den alten Ort. Was am Notizordner hängt, gilt danach am neuen Ort
und am alten nicht mehr: der Dateiname in `minutes/`, das Anlegen mit `f2` und
die `secrets.txt`, aus der Verbindungen entstehen. Eine `secrets.txt` am alten
Ort bleibt verschlüsselt und öffnet sich weiter mit `f4` und der PIN. Ein
Lesezeichen unter „Verbindungen“ sucht seinen Eintrag dagegen ab jetzt in der
Datei am neuen Ort. Liegt dort schon eine `secrets.txt` mit einer anderen PIN,
gilt die Regel unter „Die Datei im Notizordner geht vor“.

**Zwei Grenzen hat der sofortige Wechsel.** Eine zweite laufende KRK-Instanz,
etwa aus „Weitere Instanz starten“, kennt den neuen Ort erst nach ihrem
Neustart. Bis dahin behandelt sie den alten Ort als Notizordner, **und ihr `f2`
legt am alten Ort an, was dort fehlt.** Außerdem kann ein Textprogramm, das
`settings.toml` offen hält, den geschriebenen Wert beim eigenen Sichern wieder
überschreiben; ab dem nächsten Start gilt dann dessen Stand. Wer die Datei von
Hand bearbeitet, schließt sie deshalb vor „Ort wählen…“ oder öffnet sie danach
neu.

**Ist `settings.toml` beschädigt oder nicht lesbar, gilt kein Notizordner.**
Das gilt auch, wenn der Fehler an einer ganz anderen Zeile steht, etwa ein
Tippfehler an `terminal`: KRK weiß dann nicht, ob ein anderer Ort eingestellt
ist, und legt lieber nichts an als am falschen Ort. Die Statuszeile nennt den
Schaden beim Start, `f2` nennt ihn noch einmal samt zwei Wegen hinaus:
`settings.toml` berichtigen und KRK neu starten, oder nach dem Berichtigen den
Ort über „Home“ → „Ort wählen…“ setzen. Der zweite Weg braucht keinen Neustart.
„Ort wählen…“ liest die Datei beim Schreiben neu; ist sie berichtigt, gilt der
gewählte Ort sofort, und ist sie es nicht, nennt die Statuszeile den Befund.
Konnte KRK die Datei beim Start gar nicht lesen, weil sich der Ablageordner
nicht öffnen oder seine Sperre nicht nehmen ließ, gilt ebenfalls kein
Notizordner, und die Meldung nennt den Neustart als Weg. Fehlte die Datei nur
und ließ sich nicht anlegen, gilt `~/krkhome`, denn dann hat niemand einen
anderen Ort eingestellt. **`secrets.txt` bleibt in dieser Lage geschützt**,
denn die PIN hängt am Namen der Datei und nicht am Notizordner. Für alles andere
behandelt KRK den Ordner, der beim letzten Start galt (ohne einen solchen
`~/krkhome`), weiter als Notizordner; nur `f2` legt dort nichts an.

**Das Zurücksetzen auf Werkseinstellungen und das Beiseitelegen von Hand
wirken am Notizordner verschieden.** „Auf Werkseinstellungen zurücksetzen…“ im
Menü „KRK“ behält den eingestellten Notizordner: die neue `settings.toml` trägt
den bisherigen Wert von `notizordner` in derselben Schreibweise, `f2` öffnet
danach denselben Ordner, und keine Datei darin wird angefasst. Eine beschädigte
`settings.toml` setzt der Befehl deshalb gar nicht zurück, denn aus ihr ließe
sich der Wert nicht übernehmen. **Wer `settings.toml` dagegen von Hand
beiseitelegt**, wie es „Wo KRK seine eigenen Dateien ablegt“ als zweiten Weg
beschreibt, bekommt beim nächsten Start eine neue Datei mit `~/krkhome`, und
der Notizordner ist dann wieder `~/krkhome`. Die Dateien am alten Ort bleiben
dort liegen; die Zeile `notizordner = …` holt man sich wie jede eigene Zeile aus
der beiseitegelegten zurück, oder man wählt den Ort noch einmal.

**Eine ältere KRK-Fassung kennt den Schlüssel nicht.** Sie weist eine
`settings.toml`, die ihn führt, als beschädigt ab, lässt die Datei liegen und
arbeitet mit ihren eigenen Vorgaben weiter.

### Aufgaben in der Tabelle bearbeiten

**In der Formatansicht des Editors steht `tasks.txt` als Tabelle**, eine Zeile
je Aufgabe, vorn das Kästchen, dahinter der Text. Das gilt für jede Datei
dieses Namens, im Notizordner wie in jedem anderen Ordner auf dem Mac, und
alles in diesem Abschnitt wirkt dort genauso. `ctrl+cmd+e` wechselt
zwischen Tabelle und Rohtext, und der Fokus bleibt dabei im Editor. Die
Rohansicht zeigt die Datei so, wie sie auf der Platte steht.

**Die Tabelle zeigt die Aufgaben und die Überschriften.** Eine Überschrift, also
eine Zeile, die mit `#` beginnt, steht als eigene Zeile in Fettschrift da, ohne
Kästchen und ohne die `#` davor. Man bearbeitet, löscht und verschiebt sie wie
eine Aufgabe; abhaken lässt sie sich nicht, und `shift+cmd+x` sagt dann in der
Statuszeile, dass eine Überschrift kein Kästchen hat. Ändert man ihren Text,
bleiben die `#` davor, wie sie waren.

Jede andere Zeile ohne Aufgabenform, wie die Werkstattzeile im Beispiel oben,
sieht man nur in der Rohansicht. Verloren geht sie trotzdem nicht. Beim
Verschieben wandert sie mit der Aufgabe oder Überschrift über ihr. Beim Löschen
bleibt sie stehen und gehört danach zur Zeile darüber, bei der ersten zum
Anfang der Datei.

**Eine Aufgabe, die man über eine Überschrift hinweg verschiebt, wechselt den
Abschnitt.** Steht im Beispiel oben „Protokolle aufräumen“ gewählt, setzt
`opt+cmd+down` sie unter „Frontend“: die Überschrift rückt eine Stelle nach
oben, die Aufgabe steht jetzt als erste im nächsten Abschnitt. Es geht dabei
nichts verloren, und `cmd+z` nimmt es zurück. **Eine eingerückte Aufgabe wandert
nicht mit ihrer Oberaufgabe**, denn sie ist eine eigene Zeile der Tabelle; wer
eine Gruppe als Ganzes umordnen will, tut das in der Rohansicht.

| Griff | Wirkung |
|---|---|
| Doppelklick auf den Text | die Zelle öffnet sich, ihr Text ist ausgewählt |
| Doppelklick unter die letzte Aufgabe, auch in die leere Tabelle | eine leere Aufgabe ans Ende, ihre Zelle gleich offen |
| Klick auf das Kästchen | die Aufgabe abhaken oder wieder öffnen |
| `shift+cmd+x` | die gewählte Aufgabe abhaken oder wieder öffnen |
| `cmd+return` | die gewählte Zelle öffnen; in einer offenen Zelle den Text übernehmen |
| `cmd+n`, `shift+cmd+return` | eine leere Aufgabe ans Ende, ihre Zelle gleich offen |
| `opt+cmd+up`, `opt+cmd+down` | die gewählte Aufgabe eine Stelle nach oben oder unten |
| `delete`, `shift+cmd+delete` | die gewählte Aufgabe löschen |
| `cmd+c` | den Text der gewählten Aufgabe kopieren |
| `cmd+z` | jede dieser Handlungen zurücknehmen |

Die sechs Befehle mit Tasten stehen auch im Hauptmenü „Home“. Wirken können
sie nur, solange der Fokus im Editor steht und dieser eine der Tabellen
zeigt; das Abhaken wirkt allein in der Aufgabentabelle. Allein das Anlegen
wirkt auch in der Rohansicht einer Eintragsdatei. Sonst sind sie
ausgegraut, und ihre Tasten wirken so, als wären sie nicht belegt.
Nach dem Öffnen ist die erste Aufgabe gewählt, damit die Tasten sofort eine
Zeile vor sich haben, und ein Klick auf das Kästchen holt den Fokus in die
Tabelle wie ein Klick auf den Text.

**Jede Handlung ändert zuerst nur den Stand im Editor.** Auf die Platte kommt
sie mit `cmd+s`, wie jede andere Änderung im Editor. Abhaken schreibt allein
die Zeile der Aufgabe neu, in der Grundform `- [ ] ` oder `- [x] `. Eine
Aufgabe, die als `* [X]` dastand, kommt deshalb als `- [ ] ` zurück, wenn man
sie wieder öffnet; ihre Nachbarn bleiben Zeichen für Zeichen, wie sie waren.

**`delete` und `shift+cmd+delete` fragen nicht nach.** Beide löschen den
gewählten Eintrag, in jeder der Tabellen, und `cmd+z` holt ihn zurück;
`shift+cmd+z` löscht ihn wieder. Die Statuszeile sagt es dazu. `delete` ist die
Rückschritt-Taste (⌫). Im Dateifenster räumt sie weiter in den Papierkorb, mit
Rückfrage; welche der zwei Bedeutungen gilt, entscheidet der Fokus.
`shift+cmd+delete` heißt im Finder „Papierkorb entleeren“ und wirkt hier
allein auf den gewählten Eintrag der Tabelle.

**In einer offenen Zelle bleibt `delete` der Rückschritt.** Solange eine Zelle
bearbeitet wird, nimmt die Taste dort ein Zeichen zurück und löscht keinen
Eintrag; dasselbe gilt in der Rohansicht und in der Quicknote. Wer aus einer
offenen Zelle heraus den ganzen Eintrag löschen will, nimmt
`shift+cmd+delete`: es übernimmt die Zelle und löscht dann.

**`cmd+n` legt einen Eintrag an, gleich wo der Fokus im Editor steht.** In der
Tabelle entsteht die leere Zeile am Ende, und ihre erste Zelle ist offen; aus
einer offenen Zelle heraus wird diese zuerst übernommen, und lässt sie sich
nicht übernehmen, entsteht nichts. **In der Rohansicht einer Eintragsdatei
wirkt derselbe Befehl ebenso**, auch über `shift+cmd+return`: KRK hängt den
leeren Eintrag als Text ans Ende, also `- [ ] ` in `tasks.txt` und `## ` mit den
vier leeren Feldzeilen `protocol:`, `address:`, `account:` und `password:`
darunter in `secrets.txt`, und die Schreibmarke steht am Ende der ersten Zeile
des neuen Eintrags. Ein
`cmd+z` nimmt ihn zurück. In jeder anderen Datei, in der Quicknote und
außerhalb des Editors holt `cmd+n` wie bisher das Fenster zurück („Fenster
einblenden“); vor einer Eintragsdatei bleibt dieser Befehl über das Menü
erreichbar.

**Mit einer eigenen `keymap.toml` tragen „Eintrag löschen“ und „Eintrag
hinzufügen“ die zwei neuen Tasten nicht von selbst.** Beide behalten, was die
eigene Datei ihnen gibt. Wer `delete` und `cmd+n` dazu will, weist sie einzeln
zu: **F1**, den Befehl wählen, `cmd+t`, die Taste drücken, die Ansicht mit
„Fertig“ verlassen. Dass `delete` schon auf „In den Papierkorb räumen“ und
`cmd+n` schon auf „Fenster einblenden“ liegt, ist dabei kein Konflikt, und
beide behalten ihre Taste. **Nicht `cmd+r`**: es brächte die Tasten zwar mit,
setzt aber die ganze eigene Belegung auf die Auslieferungsfassung zurück.

**In einer offenen Zelle gelten diese Regeln:**

- `return`, `tab` oder ein Klick daneben übernehmen den Text. Der Fokus bleibt
  danach in der Tabelle, und `cmd+z` nimmt die Übernahme zurück.
- `esc` verwirft das Getippte, und die Zelle zeigt wieder den alten Text. Ein
  Filtertext im Dateifenster bleibt dabei stehen.
- Eine Aufgabe ist eine Zeile. Wer Text mit einem Zeilenumbruch einfügt, dem
  bleibt die Zelle offen, und die Statuszeile nennt den Grund.
- `cmd+s`, `ctrl+cmd+e`, das Schließen des Editors und `cmd+q` übernehmen eine
  offene Zelle zuerst; die Datei trägt danach den getippten Text. Lässt sich
  die Zelle nicht übernehmen, unterbleibt der Befehl.
- Die übrigen Befehle von KRK wirken auch während des Tippens, `f2` etwa führt
  weiter in den Notizordner.

Wer mit `shift+cmd+return` eine Aufgabe anlegt und dann `esc` drückt, behält
eine leere Aufgabe in der Datei. Das Verwerfen gilt dem Getippten und nicht dem
Anlegen; die leere Zeile nimmt ein `cmd+z` zurück.

**Suchen, Ersetzen und der Zeilensprung sind in der Tabelle ausgegraut.** Sie
arbeiten auf dem Rohtext, und der ist in der Tabellenform ausgeblendet; ein
Treffer landete unsichtbar darin. In der Rohansicht derselben Datei stehen sie
wie gewohnt bereit.

**Mit einer eigenen `keymap.toml` tragen die sechs Befehle keine Tasten.** KRK
hängt sie beim Start unbelegt an, und über das Hauptmenü „Home“ sind sie
trotzdem erreichbar, ohne jeden Handgriff an der eigenen Belegung.
Doppelklick, Kästchen, `cmd+c` und `cmd+z` wirken ohnehin. Wer eine Taste
will, weist sie in der Belegungsansicht einzeln zu: **F1**, den Befehl wählen,
`cmd+t`, die Taste drücken, „Fertig“. `cmd+r` ist dafür nicht nötig; es setzt
die ganze eigene Belegung zurück, also auch jede eigene Tastenzuweisung.

### Geheimnisse in `secrets.txt`

**`secrets.txt` hält Einträge, die kein Programm nebenbei mitlesen soll.** Jeder
Eintrag trägt sechs Felder: Name, Protokoll, Adresse, Konto, Passwort und
Notizen. Auf der Platte steht die Datei nur verschlüsselt, und geöffnet wird
sie mit einer vierstelligen PIN. **Diese eine PIN gilt für jede Datei namens
`secrets.txt`**, gleich in welchem Ordner auf dem Mac sie liegt und wie ihr Name
groß- oder kleingeschrieben ist. Die Felder Protokoll, Adresse, Konto und
Passwort braucht man nur für eine Verbindung (unter „Verbindungen“); ein
Eintrag, der allein einen Namen und Notizen trägt, ist ebenso gültig.

Im entschlüsselten Text beginnt ein Eintrag mit einer Zeile `## <Name>`, und
sein Text darunter beginnt mit bis zu vier Feldzeilen:

```text
## NAS Büro
protocol: smb
address: nas.local/daten
account: kai
password: geheim
Zugang nur im Büronetz.
```

Die Zeile `## <Name>` beginnt den Eintrag. Danach liest KRK eine
ununterbrochene Folge von Zeilen als Felder, solange jede mit `protocol:`,
`address:`, `account:` oder `password:` beginnt (Groß- und Kleinschreibung
gleich) und ihr Schlüssel in dieser Folge noch nicht stand. Die erste andere
Zeile beendet die Felder, und alles ab ihr sind die Notizen.

**Einträge aus der Zeit vor den sechs Feldern bleiben, wie sie sind.** Ihre
Zeile `## …` erscheint als Name, der Text darunter als Notizen, die vier mittleren Spalten
sind leer. KRK schreibt dafür nichts um: erst wer eine Zelle eines solchen
Eintrags ändert, gibt ihm die volle Form mit allen vier Feldzeilen, leere als
`protocol:` ohne Wert. Jeder andere Eintrag bleibt dabei Byte für Byte. Beginnt
der Text eines alten Eintrags mit einer Zeile wie `password: …`, steht diese
Zeile danach in der Spalte, die ihr Wortlaut nennt; verloren geht nichts.

**Die Datei steht in der Liste wie jede andere.** Ihr Name beginnt nicht mit
einem Punkt, der Umschalter für versteckte Einträge (`shift+cmd+h`) betrifft sie
also nicht. Ein Filtertext wirkt auf ihren Namen wie auf jeden anderen. Den
Inhalt liest der Filter nie, in keinem Ordner; mehr dazu unter „Was die PIN
schützt und was nicht“.

**Eine `.secrets.txt` aus einer früheren Fassung benennt `f2` um.** Früher hieß
die Datei `.secrets.txt`, mit Punkt, und war ein versteckter Eintrag. Steht eine
solche im Notizordner und noch keine `secrets.txt`, gibt ihr der nächste `f2`
den neuen Namen, und die Statuszeile meldet „.secrets.txt heißt jetzt
secrets.txt“. Der Inhalt bleibt Byte für Byte, wie er war, und dieselbe PIN
öffnet ihn. Drei Fälle weichen davon ab:

- **Stehen beide Dateien schon da**, benennt KRK keine um und überschreibt
  keine. Es gilt `secrets.txt`, und die Statuszeile sagt es. `.secrets.txt` ist
  für KRK dann eine versteckte Datei wie jede andere und öffnet sich nicht mehr
  mit der PIN. Wer ihren Inhalt statt des neuen haben will, legt `secrets.txt`
  beiseite; der nächste `f2` benennt dann `.secrets.txt` um.
- **Scheitert das Umbenennen**, bleibt `.secrets.txt` unverändert, und KRK legt
  daneben **keine** leere `secrets.txt` an. Die Statuszeile nennt den Grund, und
  der nächste `f2` versucht es wieder.
- **Lässt sich nur der alte Name nicht entfernen**, tragen beide Namen dieselbe
  Datei, und die Statuszeile nennt den Grund. Es gilt `secrets.txt`; den alten
  Namen legt man selbst weg, der Inhalt bleibt dabei unter dem neuen.

Solange die Datei im Notizordner noch `.secrets.txt` heißt und keine
`secrets.txt` danebensteht, gilt ihre PIN als die gemeinsame, solange KRK noch
keine andere kennt. „PIN ändern“ stellt sie nicht mit um. Wer noch eine hat,
drückt deshalb einmal `f2`, bevor er mit der PIN etwas anderes tut.

**Die Vorschau zeigt ihren Inhalt nie**, an keinem Ort und auch dann nicht, wenn
die Datei noch unverschlüsselt ist. Sie liest die Datei nicht und zeigt
stattdessen den Satz „KRK zeigt den Inhalt von secrets.txt hier nicht. F4 öffnet
die Datei im Editor mit der PIN.“ Die Sitzung merkt sich eine `secrets.txt`
ebenfalls nie: wer KRK mit der geöffneten Datei beendet, findet den Editor nach
dem Neustart ohne sie, und kein Blatt fragt nach einer PIN.

#### Die PIN festlegen und eingeben

`f4` oder `cmd+e` auf eine `secrets.txt` öffnet zuerst ein Blatt. Welches, hängt
davon ab, was in der Datei steht und ob es schon eine gemeinsame PIN gibt:

| Lage | Was KRK fragt |
|---|---|
| Die Datei ist verschlüsselt | „PIN für die Geheimnisse eingeben“, einmal |
| Die Datei hat null Bytes, und es gibt schon eine gemeinsame PIN | dieselbe Frage; die leere Datei bekommt diese PIN |
| Die Datei hat null Bytes, und es gibt noch keine gemeinsame PIN | „Neue PIN für die Geheimnisse festlegen“, zweimal einzugeben; beide Eingaben müssen gleich sein |
| Die Datei liegt unverschlüsselt da | zuerst, ob KRK sie verschlüsseln darf, dann die PIN |

Hat KRK den Schlüssel noch gemerkt, fällt die Frage nach der PIN weg (unter
„Zehn Minuten ohne erneute PIN“).

Eine PIN besteht aus genau vier Ziffern. Solange die Eingabe keine vier Ziffern
sind oder die Wiederholung abweicht, bleibt die bestätigende Schaltfläche
abgeschaltet, und eine Zeile unter den Feldern nennt den Grund. `Esc` schließt
das Blatt, und die Datei bleibt zu.

Danach steht der Inhalt im Editor, in der Formatansicht als Tabelle mit sechs
Spalten (unter „Die Tabelle der Geheimnisse“). `ctrl+cmd+e` zeigt den Rohtext.
`cmd+s` sichert verschlüsselt und dauert so lange wie bei jeder anderen Datei;
die Wartezeit von rund einer halben Sekunde je geprüfter PIN fällt allein beim
Öffnen, beim Festlegen und beim Ändern der PIN an.

**Wer KRK schon mit `secrets.txt` benutzt hat, behält seine PIN.** Beim ersten
Öffnen der Datei im Notizordner wird ihre PIN die gemeinsame. An der Datei
ändert sich dadurch nichts.

**Eine falsche PIN öffnet nichts**, und das Blatt geht nicht von selbst wieder
auf. Die Statuszeile meldet „PIN falsch oder Datei verändert“. Dieselbe Meldung
kommt, wenn jemand die Datei außerhalb von KRK verändert hat, denn beides lässt
sich meist nicht unterscheiden. Steht fest, dass die PIN stimmt, sagt die
Statuszeile stattdessen „die PIN stimmt, aber der Inhalt der Datei ist verändert
oder beschädigt“. Für einen neuen Versuch wieder `f4`. Ist schon der Anfang der
Datei unlesbar, sagt die Statuszeile „Der Kopf der Datei ist beschädigt“ und
nennt den Grund. KRK sperrt nach Fehlversuchen nicht.

**Die PIN gilt, solange die Datei im Editor offen ist, und darüber hinaus
zehn Minuten.** Wer den Editor schließt, darin eine andere Datei öffnet oder
KRK beendet, verschließt den Inhalt wieder. Ein neues Öffnen innerhalb von zehn
Minuten nach der letzten PIN-Eingabe fragt aber nicht erneut; die Einzelheiten
stehen unter „Zehn Minuten ohne erneute PIN“. Den Editor nur auszublenden
(`opt+cmd+b`) verschließt nichts.

**Eine neu festgelegte PIN gilt sofort, auch ohne `cmd+s`.** Wer eine leere
`secrets.txt` öffnet, dabei die PIN festlegt und ohne zu sichern schließt, behält
eine Datei mit null Bytes. Die PIN bleibt trotzdem die gemeinsame, und das
nächste Öffnen fragt nach ihr und nicht nach einer neuen.

**Eine auf null Bytes abgeschnittene `secrets.txt` öffnet sich wie eine neue,
leere Datei**, mit der gemeinsamen PIN. Der frühere Inhalt ist mit dem
Abschneiden fort, und KRK merkt davon nichts.

#### Eine `secrets.txt`, die noch nicht verschlüsselt ist

**KRK öffnet eine unverschlüsselte `secrets.txt` nicht, ohne sie zu
verschlüsseln, und fragt vorher.** Das betrifft jede Datei dieses Namens, also
auch die eines fremden Projekts, das sie für ein anderes Programm braucht. Das
Blatt heißt „„secrets.txt“ verschlüsseln und öffnen?“ und hat zwei
Schaltflächen:

- **„Abbrechen“** ist vorbelegt; `return` und `esc` wählen es. Die Datei bleibt zu
  und unverändert, kein Byte ist geschrieben. Zum Ansehen und Ändern bleibt dann
  jedes andere Textprogramm.
- **„Verschlüsseln“** fragt nach der gemeinsamen PIN, oder lässt sie festlegen,
  wenn es noch keine gibt, verschlüsselt die Datei an ihrem Platz und öffnet sie. Die Statuszeile meldet, dass die Datei jetzt
  verschlüsselt ist. Der Inhalt selbst bleibt Zeichen für Zeichen, wie er war.

**Danach kann kein anderes Programm die Datei mehr lesen.** Braucht ein Dienst,
ein Skript oder ein Kollege sie im Klartext, ist „Abbrechen“ die richtige
Antwort. Einen Befehl, der eine `secrets.txt` wieder entschlüsselt auf die Platte
legt, hat KRK nicht; den Text holt man über die Rohansicht mit `cmd+c` heraus und
legt ihn unter einem anderen Namen ab.

**Frühere Kopien bleiben lesbar.** Was Time Machine schon gesichert hat, was im
Verlauf eines Git-Repositorys steht oder in einem synchronisierten Speicher als
ältere Fassung liegt, bleibt dort im Klartext. War die Datei auf einem solchen
Weg schon unterwegs, hilft gegen das Mitlesen allein, die Passwörter darin zu
ändern. Steht derselbe Inhalt auf diesem Mac unter einem weiteren Namen (ein
harter Verweis), sagt das Blatt das dazu: unter dem anderen Namen bleibt er
ebenfalls lesbar. Ist die `secrets.txt` ein symbolischer Verweis, verschlüsselt
KRK die Datei, auf die er zeigt.

Ist die Datei zu groß für den Editor oder kein Text in UTF-8, weist KRK sie ab,
ohne zu fragen. Ändert ein anderes Programm sie genau während des
Verschlüsselns, überschreibt KRK sie nicht und bittet, sie noch einmal zu
öffnen.

#### Eine `secrets.txt` mit einer anderen PIN

Eine `secrets.txt` kann noch an einer anderen als der gemeinsamen PIN hängen:
weil sie von einem anderen Mac kommt, aus einer Sicherung, oder weil „PIN ändern“
sie nicht erreicht hat. KRK braucht dann beide PINs, fragt einzeln nach ihnen und
stellt die Datei um:

| Zuerst eingegeben | Danach fragt KRK |
|---|---|
| die gemeinsame PIN | „Frühere PIN dieser Datei eingeben“: die, mit der diese Datei zuletzt geöffnet wurde |
| die PIN dieser Datei | „Gemeinsame PIN eingeben“: die, die für jede `secrets.txt` gilt |

Stimmen beide, öffnet sich die Datei, und die Statuszeile meldet, dass sie jetzt
mit der gemeinsamen PIN öffnet. Ihre frühere PIN braucht man danach nicht mehr.
Sind beide PINs dieselben vier Ziffern, stellt KRK die Datei gleich um und fragt
nicht noch einmal.
Wer abbricht oder sich vertippt, hat nichts verändert, und `f4` beginnt von vorn.

**Die Datei im Notizordner geht vor.** Öffnet man die `secrets.txt` des
Notizordners mit ihrer eigenen PIN, und ist das nicht die gemeinsame, stellt KRK
nicht diese Datei um, sondern macht ihre PIN zur gemeinsamen. Alle anderen
Dateien fragen danach beim nächsten Öffnen nach ihrer früheren PIN. Das ist
richtig, wenn der Notizordner in einem synchronisierten Speicher liegt und man die
PIN auf einem anderen Mac geändert hat: hier gibt man dann die neue ein. Es ist
falsch, wenn man an dieser Stelle aus Versehen eine alte PIN eintippt; wie man
das nach „PIN ändern“ vermeidet, steht unter „Die PIN ändern“.

#### Wenn KRK die gemeinsame PIN nicht prüfen kann

KRK erkennt die gemeinsame PIN an `protected.toml` in seinem Ablageordner und,
solange dort noch nichts steht, an der `secrets.txt` im Notizordner. Kommt es an
beides nicht heran, öffnet es lieber nichts, als eine zweite PIN anzulegen. Die
Statuszeile nennt den Grund:

- **`protected.toml` lässt sich nicht lesen oder nicht schreiben**, oder eine
  andere laufende KRK-Instanz hält die Dateien gerade besetzt. Dann öffnet sich
  allein die schon verschlüsselte `secrets.txt` des Notizordners, mit ihrer
  eigenen PIN, und die Statuszeile sagt es dazu: „secrets.txt ist mit ihrer
  eigenen PIN geöffnet; andere Geheimnisdateien bleiben zu“. Jede andere, auch
  eine leere oder unverschlüsselte, bleibt zu und unverändert.
- **Die `secrets.txt` im Notizordner ist nicht erreichbar oder nicht lesbar**,
  etwa weil der Notizordner auf einem Laufwerk liegt, das gerade fehlt, und KRK
  kennt noch keine gemeinsame PIN. Dann bleibt jede andere zu. Ist das Laufwerk
  wieder da, genügt `f4`.

#### Die Tabelle der Geheimnisse

**Die Formatansicht zeigt sechs Spalten**: Name, Protokoll, Adresse, Konto,
Passwort und Notizen, die Einträge in der Reihenfolge der Datei. Das gilt für
jede `secrets.txt`, nicht nur die des Notizordners. Die Griffe
sind die der Aufgabentabelle (unter „Aufgaben in der Tabelle bearbeiten“), nur
ohne Kästchen: Doppelklick öffnet eine Zelle, `cmd+return` öffnet den Namen des
gewählten Eintrags, `cmd+n` und `shift+cmd+return` legen einen leeren Eintrag
ans Ende, `opt+cmd+up` und `opt+cmd+down` verschieben, `delete` und
`shift+cmd+delete` löschen den ganzen Eintrag ohne Rückfrage, `cmd+z` nimmt jede
Handlung zurück, und erst `cmd+s` schreibt. `opt+return` verbindet mit dem
gewählten Eintrag, wenn die Datei die des Notizordners ist (unter
„Verbindungen“, „Eine Verbindung herstellen“). „Aufgabe abhaken oder öffnen“ ist
hier ausgegraut, ebenso Suchen, Ersetzen und der Zeilensprung. Eine Zeile ist so
hoch wie ihr Text und wächst beim Tippen mit.

**Fünf Spalten sind einzeilig, die Notizen nicht.** In Name, Protokoll,
Adresse, Konto und Passwort beendet `return` die Zelle, ein Zeilenumbruch,
etwa aus der Zwischenablage, wird abgewiesen, und **`esc` verwirft eine
geänderte Zelle**, wie in der Aufgabentabelle. In den Notizen schreibt
`return` einen Umbruch, und die Zelle bleibt offen; `cmd+return` oder ein Klick
daneben übernehmen sie. **`esc` übernimmt dort eine geänderte Zelle und verwirft
sie nicht**, und die Statuszeile sagt dazu, dass `cmd+z` die Übernahme
zurücknimmt; der Grund ist, dass Notizen mehrere Absätze tragen können und ein
Verwerfen sie ohne Warnung mitnähme. Eine Zeile in den Notizen, die mit `## `
beginnt, weist KRK ab, denn so beginnt der nächste Eintrag; die Zelle bleibt
offen, und die Statuszeile nennt den Grund. `tab` und `shift+tab` übernehmen die
Zelle und gehen zur nächsten oder vorigen.

**Die Passwortspalte zeigt das Passwort im Klartext.** Die Rohansicht derselben
Datei zeigt es ohnehin, und eine Verdeckung allein in der Tabelle verspräche
einen Schutz, den die zweite Ansicht nicht hält. Wer neben sich jemanden
mitlesen lässt, öffnet die Datei nicht.

#### Zehn Minuten ohne erneute PIN

**Nach einer PIN-Eingabe merkt sich KRK den daraus abgeleiteten Schlüssel zehn
Minuten lang im Arbeitsspeicher, und dieser eine Schlüssel öffnet jede
`secrets.txt`.** Gemerkt wird nach dem Öffnen mit der gemeinsamen PIN, nach dem
Festlegen, nach „PIN ändern“ und nach der PIN, die ein Klick auf eine Verbindung
oder „Verbinden…“ abfragt. In diesen zehn Minuten öffnet `f4` jede Datei, die
unter der gemeinsamen PIN steht, ohne Blatt, und ein Klick auf eine Verbindung
und „Verbinden…“ fragen ebenso nicht. Eine noch unverschlüsselte Datei fragt
weiter, ob KRK sie verschlüsseln darf, und eine mit einer früheren PIN nach
dieser. Gespeichert wird der Schlüssel nirgends auf der Platte, und die PIN
selbst merkt sich KRK nicht.

- **Die Frist zählt ab der Eingabe und verlängert sich nicht.** Ein Öffnen mit
  dem gemerkten Schlüssel setzt sie nicht neu; zehn Minuten nach der letzten
  Eingabe fragt das nächste Öffnen wieder nach der PIN. „PIN ändern“ ersetzt
  den gemerkten Schlüssel durch den neuen, und die Frist beginnt dann neu.
- **Der Ruhezustand zählt mit.** Wer den Mac zuklappt und nach einer Stunde
  wieder öffnet, wird nach der PIN gefragt. Eine verstellte Uhrzeit berührt
  die Frist nicht.
- **Eine offene Datei bleibt offen.** Läuft die Frist ab, während eine
  `secrets.txt` im Editor steht, bleibt sie entsperrt, bis der Editor sie
  schließt; die Frist betrifft allein das nächste Öffnen.
- **Ein Schlüssel, der nicht mehr gilt, fällt.** Hat jemand die gemeinsame PIN in
  einer zweiten KRK-Instanz geändert, vergisst KRK den gemerkten Schlüssel beim
  nächsten Öffnen und zeigt das PIN-Blatt.
- **Vorzeitig vergessen lässt er sich allein durch Beenden.** Einen eigenen
  Befehl dafür gibt es nicht, und auch das Sperren des Bildschirms lässt den
  Schlüssel stehen.

**Was getilgt wird und was nicht.** Getilgt heißt: KRK überschreibt die Bytes
mit Nullen, bevor es den Speicher freigibt.

- Getilgt werden die 32 Bytes des Schlüssels, sobald eine Kopie davon fällt:
  beim Ablauf der Frist, beim Ersetzen durch „PIN ändern“, wenn er nicht passt,
  beim Beenden von KRK und wenn der Editor die Datei schließt.
- Getilgt wird das Passwort einer Verbindung, sobald es nicht mehr gebraucht
  wird: die Abschrift, die KRK bei jedem Tastendruck und beim Anlegen aus den
  Feldern des Blattes „Verbinden“ liest, und der Wert, den ein Klick aus
  `secrets.txt` liest, nach dem Einhängen; bei einer `sftp`-Verbindung, sobald
  KRK es an `ssh` gereicht hat oder der Aufbau endet.
- Getilgt wird der entschlüsselte Text von `secrets.txt`, den ein Klick auf
  eine Verbindung und „Verbinden…“ lesen, sobald ihr Gang endet, mit allen
  Passwörtern darin; ebenso der neue Text, den „Verbinden…“ verschlüsselt und
  schreibt. Ebenso getilgt wird der Text, den KRK beim Verschlüsseln und beim
  Umstellen einer Datei im Speicher hält.
- **Nicht** getilgt werden die eingegebenen PINs, außer der Abschrift der alten,
  die KRK nach „PIN ändern“ zum Umstellen hält; der entschlüsselte Text, solange er im
  Editor oder in der Tabelle steht; was macOS für die Felder des Blattes
  „Verbinden“ hält, das Passwortfeld eingeschlossen; Name, Protokoll, Adresse,
  Konto und Notizen, die KRK beim Verbinden und Anlegen neben dem Text hält;
  die Kopie des Passworts, die KRK an das System zum Einhängen übergibt; bei
  `sftp` die Bytes im Puffer der Verbindung zu `ssh`, die Abschrift im kurzen
  Hilfsprozess, der das Passwort an `ssh` weitergibt und danach endet, und
  was `ssh` selbst damit tut; die
  inneren Arbeitsdaten der Verschlüsselungsverfahren; und Reste, die das
  Verschieben oder Wachsen eines Werts im Speicher hinterlässt.

Die Tilgung schützt also gegen einen Schlüssel, der nach Ablauf als Rest im
Speicher steht. Gegen ein Programm, das den Speicher von KRK liest, solange die
Datei offen ist, schützt sie nicht.

#### Eine vergessene PIN

**Eine vergessene PIN verschließt den Inhalt jeder `secrets.txt` endgültig.** KRK
hat keine Hintertür und keinen Befehl, der eine PIN zurücksetzt. Die PIN steht
nirgends außer im Gedächtnis dessen, der sie festgelegt hat; in `protected.toml`
steht allein der Prüfwert, aus dem sie sich nicht ablesen lässt. Die Blätter zum
Festlegen, Eingeben und Ändern der PIN sagen dazu, dass eine vergessene PIN
endgültig ist.

**Erst nachsehen, ob noch etwas offen ist, und KRK so lange nicht beenden.**
Steht eine `secrets.txt` noch im Editor, ist ihr Text noch lesbar. Liegt die
letzte PIN-Eingabe weniger als zehn Minuten zurück, öffnet `f4` außerdem jede
andere Datei noch ohne PIN. Den Text in der Rohansicht mit `cmd+c` herausholen und
an einem sicheren Ort ablegen, für jede Datei, auf die es ankommt.

**Neu anfangen geht nur von Hand, und es holt nichts zurück.** Wer die folgenden
Schritte geht, bekommt eine neue gemeinsame PIN für neue Einträge. Vorher wissen:

- Der alte Inhalt bleibt unter der vergessenen PIN verschlossen. Keine Datei
  öffnet sich dadurch wieder.
- Jede andere `secrets.txt` auf dem Mac, die unter der vergessenen PIN steht,
  fragt danach „Frühere PIN dieser Datei eingeben“ und bleibt ohne diese PIN zu.
- Die Verbindungen in der Leiste finden ihre Einträge nicht mehr; sie stehen in
  der alten Datei.

Dann, und nur dann:

1. KRK beenden, und zwar jede laufende Instanz.
2. Im Ablageordner `~/Library/Application Support/KRK/` die Datei
   `protected.toml` umbenennen, etwa in `protected.toml.alt`.
3. Im Notizordner, ab Werk `~/krkhome/`, die Datei `secrets.txt` umbenennen, etwa
   in `secrets-alt.txt`, und ebenso eine `.secrets.txt`, falls dort noch eine
   liegt. **Umbenennen und nicht löschen**: fällt die PIN später wieder ein, ist
   die Datei noch da.
4. KRK starten, `f2` drücken und die neue, leere `secrets.txt` mit `f4` öffnen.
   KRK fragt nach einer neuen PIN, zweimal.

Beide Dateien müssen weg. Benennt man nur `protected.toml` um, erkennt KRK die
alte PIN an der `secrets.txt` im Notizordner wieder und fragt nach ihr; benennt
man nur `secrets.txt` um, erkennt es sie an `protected.toml`.

**Fällt die alte PIN wieder ein**, kommt man an den alten Inhalt so: die alte
Datei in einen Ordner außerhalb des Notizordners legen, sie dort wieder
`secrets.txt` nennen und mit `f4` öffnen. KRK fragt nach beiden PINs und stellt
sie auf die neue um. Legt man sie stattdessen in den Notizordner zurück und
öffnet sie dort mit der alten PIN, wird diese wieder die gemeinsame.

Neben `protected.toml` kann eine `protected.toml.beschaedigt` liegen, eine
Abschrift aus einer Zeit, in der die Datei einmal beschädigt war. KRK liest sie
nicht, für einen Neuanfang ist an ihr nichts zu tun. Sie kann aber noch den
Prüfwert einer früheren PIN tragen, und an dem lassen sich die zehntausend PINs
durchprobieren; wer sie nicht braucht, löscht sie.

#### Was die PIN schützt und was nicht

Die PIN soll verhindern, dass der Inhalt versehentlich gelesen wird. Mehr soll
sie nicht.

**Sie schützt vor:**

- Agenten und Kommandozeilenwerkzeugen, die über den Ordner lesen, etwa `cat`
  oder `grep`; sie sehen nur Binärdaten.
- Indexern wie Spotlight und Sicherungen wie Time Machine, die die Datei als
  Ganzes mitnehmen; auch sie bekommen nur das Chiffrat.
- KRK selbst, an jeder Stelle außer dem Editor und den Verbindungen. Der
  Inhaltsfilter „Content“ liest eine `secrets.txt` nie, auch nicht zusammen mit
  „Deep“ aus einem Ordner darüber, und zeigt sie deshalb nie als Treffer. Die
  Vorschau zeigt statt des Inhalts einen Satz, auch für eine `secrets.txt` in
  einem Archiv; die Leseprofile lesen aus ihr keine Überschrift und keine
  Zeile; die Sitzung merkt sie sich nicht. Das gilt am Namen, also auch für
  eine, die noch unverschlüsselt daliegt.
- dem beiläufigen Weitergeben, wenn der Ordner mitkopiert oder geteilt wird.

**Sie schützt nicht vor:**

- jemandem mit einer Kopie der Datei, der gezielt alle zehntausend PINs
  durchprobiert. Jeder Versuch kostet auf dem Referenz-Mac rund eine halbe
  Sekunde, alle zusammen also rund anderthalb Stunden, auf einem schnelleren
  Rechner oder mit mehreren Kernen zugleich weniger. Wer den Notizordner in
  einen synchronisierten Speicher legt, legt dort auch eine solche Kopie ab.
  Eine Kopie von `protected.toml` genügt dafür ebenso, und **eine gefundene PIN
  öffnet jede `secrets.txt`**, nicht nur die eine.
- einem Programm, das mitliest, solange die Datei im Editor offen ist; dann
  steht der Inhalt im Klartext im Speicher. Ebenso während der zehn Minuten,
  in denen KRK den Schlüssel gemerkt hält: wer dann den Speicher liest, findet
  den Schlüssel.
- Schadsoftware, die unter dem eigenen Benutzerkonto läuft.

Was KRK im Speicher tilgt und was nicht, steht unter „Zehn Minuten ohne
erneute PIN“.

**Der Schutz hängt am Namen `secrets.txt`, und das hat Grenzen:**

- **Eine Datei mit einem anderen Namen ist keine Geheimnisdatei.** `secrets.txt.bak`,
  `geheim.txt` oder `secrets.yaml` öffnet und zeigt KRK wie jeden anderen Text,
  auch wenn Passwörter darin stehen.
- **Ein Verweis oder ein weiterer Name**, der anders heißt und auf eine
  `secrets.txt` zeigt, wird ebenfalls nicht erkannt. Ist die Datei schon
  verschlüsselt, ist darunter nur Chiffrat zu sehen; ist sie es nicht, zeigt KRK
  dort den Klartext.
- **Kopieren, Verschieben, Teilen und Zippen geben die Datei weiter, wie sie
  daliegt.** Eine verschlüsselte bleibt verschlüsselt und öffnet sich anderswo nur
  in KRK und mit dieser PIN. Eine unverschlüsselte geht im Klartext hinaus, ohne
  Nachfrage.
- **In einem Archiv** erkennt KRK die Datei am letzten Teil ihres Namens. Manche
  Zip-Dateien aus Windows-Programmen trennen Ordner mit einem umgekehrten
  Schrägstrich; ein Eintrag `ordner\secrets.txt` heißt dann für KRK anders, und
  die Vorschau zeigt seinen Inhalt.
- **Auf einem Server** schützt KRK nichts: es zeigt dort von keiner Datei den
  Inhalt, verschlüsselt aber auch keine. Öffnen lässt sich eine `secrets.txt` erst,
  nachdem man sie auf den Mac kopiert hat.
- **Was früher im Klartext dalag, bleibt es in jeder Kopie**, etwa in Time Machine
  oder im Verlauf eines Git-Repositorys.
- **Eine ältere KRK-Fassung** kennt die gemeinsame PIN nicht (siehe „Zurück auf
  eine ältere Fassung“).

**Das Passwort einer Verbindung geht an den Rechner, an dem man sich
anmeldet.** Ein Klick auf eine Verbindung, die einhängt, reicht Konto und
Passwort an das System weiter, und das System schickt sie an den Server. Eine
`sftp`-Verbindung reicht das Passwort an `ssh`, und `ssh` schickt es an den
Server. Der Eintrag in `secrets.txt` bestimmt, wohin. Eine Verbindung, die KRK
an ein anderes Programm übergibt, bekommt nie ein Passwort.

**Kopierter Text liegt im Klartext in der Zwischenablage.** `cmd+c` aus der
Tabelle oder aus dem Rohtext ist erlaubt. Danach kann jedes Programm des
Benutzerkontos den Text lesen, ein Agent im Terminal etwa mit `pbpaste`. Ein
Verlauf der Zwischenablage behält ihn, und bei eingeschalteter Übergabe an
andere Geräte (Handoff) erreicht er auch diese. Wer ein Geheimnis kopiert hat,
kopiert danach etwas Harmloses darüber.

**Gezogener Text wird eine Klartextdatei.** Markierten Text aus dem Editor auf
den Schreibtisch oder in ein Finder-Fenster zu ziehen ist erlaubt wie das
Kopieren. Der Finder legt daraus aber eine Datei an, einen Textausschnitt mit
dem Klartext. Spotlight findet sie, und sie bleibt liegen, bis man sie löscht.
Wer ein Geheimnis gezogen hat, legt den Ausschnitt danach in den Papierkorb und
leert ihn.

**Eine Textmarke gibt es in einer `secrets.txt` nicht**, in keinem Ordner.
`cmd+d` legt in der Rohansicht keine an, und die Statuszeile sagt, warum: die
Textmarke schriebe eine Zeile der Geheimnisse im Klartext in die Lesezeichen.
Textmarken, die eine frühere Fassung in einer unverschlüsselten `secrets.txt`
außerhalb des Notizordners angelegt hat, bleiben dort aber stehen, samt ihrer
Zeile in `bookmarks.toml`; wer das nicht will, löscht sie in der Leiste. In der
Tabelle der `secrets.txt` des Notizordners legt `cmd+d` stattdessen ein Lesezeichen unter „Verbindungen“ auf den gewählten
Eintrag an, und das trägt allein dessen Namen (unter „Verbindungen“, „Eine
Verbindung anlegen“).

#### Die PIN ändern

**„PIN ändern“ liegt auf `shift+cmd+p`** und steht im Hauptmenü „Home“. Der
Befehl ändert die gemeinsame PIN, also die für jede `secrets.txt`. Er wirkt nur,
wenn der Editor eine `secrets.txt` offen hält, gleich welche, der Fokus im Editor
steht und die Datei **schon einmal gesichert** ist; sonst ist der Eintrag
ausgegraut. An einer leeren Datei, die noch nie gesichert wurde, geht es nicht.

Das Blatt fragt die alte PIN einmal und die neue zweimal. Ob die alte stimmt,
prüft KRK erst nach dem Blatt; stimmt sie nicht, meldet die Statuszeile „die
alte PIN stimmt nicht; die PIN bleibt, wie sie war“. Hat sich die Datei außerhalb
von KRK geändert, weist der Befehl ab wie das Sichern. Ebenso weist er ab, wenn
KRK sich die neue PIN nicht in `protected.toml` merken kann, und wenn eine zweite
KRK-Instanz die gemeinsame PIN inzwischen geändert hat: dann die Datei schließen,
neu öffnen und den Befehl wiederholen.

**Ungesicherte Änderungen bleiben dabei ungesichert.** Der Befehl verschlüsselt
den Stand, der auf der Platte steht, neu mit der neuen PIN. Was im Editor seit
dem letzten `cmd+s` dazugekommen ist, bleibt im Editor und geht erst mit dem
nächsten `cmd+s` auf die Platte, dann unter der neuen PIN.

**KRK stellt danach alle Dateien um, die es kennt.** Das sind die offene Datei,
die im Notizordner und jede `secrets.txt`, die auf diesem Mac schon einmal unter
der gemeinsamen PIN offen war. Eine, die KRK nie geöffnet hat, kennt es nicht. Wer
sie verschoben oder umbenannt hat, seit KRK sie zuletzt offen hatte, hat sie für
KRK ebenfalls unbekannt gemacht. Ab jetzt gilt die neue PIN, und für die nächsten
zehn Minuten merkt sich KRK deren Schlüssel statt des alten. Die Statuszeile nennt
die Zahl, etwa „die neue PIN gilt, und 3 Geheimnisdateien liegen darunter“.

**Was sich nicht umstellen ließ, nennt ein Hinweisblatt**, jede Datei mit ihrem
Pfad und dem Grund: das Laufwerk fehlt gerade, ein anderes Programm hat die Datei
geändert, sie liegt unter einer anderen PIN. An diesen Dateien hat KRK nichts
geändert, und verloren ist nichts. Steht an einem der Orte inzwischen eine
unverschlüsselte Datei, sagt das Blatt „die Datei ist nicht verschlüsselt; öffne
sie mit F4, damit KRK sie verschlüsselt“: ihr Inhalt ist für jedes Programm
lesbar, und `f4` auf sie fragt, ob KRK sie verschlüsseln darf. Bei jeder anderen
fragt KRK beim nächsten Öffnen nach der gemeinsamen PIN und dann nach der
früheren und stellt sie um (unter „Eine `secrets.txt` mit einer anderen PIN“). **Die alte PIN also nicht vergessen, solange
noch eine Datei aussteht**; das gilt auch für eine `secrets.txt` auf einem
USB-Stick, den man gerade nicht angesteckt hat. Eine Datei, die es nicht mehr
gibt, während ihr Ordner noch steht, vergisst KRK ohne Hinweis.

**Nennt das Blatt die Datei des Notizordners, zählt, welche PIN man dort
eingibt.** Fragt KRK beim nächsten Öffnen dieser einen Datei nach der PIN, gib
zuerst die **neue** ein und erst bei der Frage nach der früheren die alte. Gibt man
gleich die alte ein, wird sie wieder die gemeinsame für jede `secrets.txt`, denn
die Datei im Notizordner geht vor.

**Antwortet ein Laufwerk nicht, wartet KRK darauf im Hintergrund.** Die Dateien
auf den anderen Laufwerken stellt es inzwischen um. Nach etwa fünf Sekunden sagt
die Statuszeile, was schon umgestellt ist und worauf KRK noch wartet; antwortet
das Laufwerk, folgt die Meldung dazu. Bis dahin lässt sich die PIN nicht noch
einmal ändern, und `f4` auf eine Datei, die gerade umgestellt wird, sagt, dass man
es gleich noch einmal versuchen soll. Antwortet das Laufwerk nie mehr, hilft ein
Neustart von KRK. Beenden schadet auch mittendrin nicht: jede Datei liegt danach
ganz unter der alten oder ganz unter der neuen PIN, und wer sie öffnet, wird nach
der passenden gefragt.

**Auch zwei gleichzeitige Schreibvorgänge hinterlassen keine halbe Datei**, etwa
aus zwei laufenden KRK-Instanzen oder auf einer Freigabe, die zweimal eingehängt
ist: am Ende steht die zuletzt geschriebene Fassung da, ganz. Stürzt KRK genau
beim Schreiben ab, kann neben `secrets.txt` eine Datei wie
`secrets.txt.3f0c9a1b7d2e4856.neu` liegen bleiben. Sie ist verschlüsselt, KRK
liest sie nicht und räumt sie weg, wenn es dieselbe `secrets.txt` frühestens eine
Stunde später wieder schreibt. Man darf sie auch selbst löschen.

**Mit einer eigenen `keymap.toml` trägt „PIN ändern“ keine Taste.** KRK hängt
den Befehl beim Start unbelegt an, und über das Hauptmenü „Home“ ist er
trotzdem erreichbar, ohne jeden Handgriff an der eigenen Belegung. Eine Taste
bekommt er wie die Tabellenbefehle, einzeln in der Belegungsansicht: **F1**,
den Befehl wählen, `cmd+t`, die Taste drücken, „Fertig“. `cmd+r` ist dafür nicht
nötig und setzt die ganze eigene Belegung zurück.

Wie die Datei aufgebaut ist und wie man sie ohne KRK entschlüsselt, steht in
`README.md` unter „Das Dateiformat von `secrets.txt`“.

### Verbindungen

**Eine Verbindung ist ein Eintrag in `secrets.txt`; ein Lesezeichen in der
Leiste, das ihn beim Namen nennt, ist der kurze Weg dorthin, aber nicht
nötig.** Gemeint ist immer die `secrets.txt` im
Notizordner; aus einer in einem anderen Ordner entsteht keine Verbindung. Ein
Klick auf das Lesezeichen oder `opt+return` am gewählten Eintrag der Tabelle
liest den
Eintrag und stellt die Verbindung her, etwa zu einer Freigabe auf einem
Netzlaufwerk oder, über `sftp`, zu einem Ordner auf einem Server, der dann im
Dateifenster steht wie ein lokaler.

#### Eine Verbindung anlegen

**„Verbinden…“ steht im Kontextmenü der Dateiliste**, gleich was angeklickt
ist. Es öffnet ein Blatt mit sechs Feldern, denselben wie in der Tabelle; das
Passwortfeld zeigt Punkte statt Zeichen, und die Notizen sind hier eine Zeile
(Absätze schreibt man danach in der Tabelle). „Anlegen“ bleibt abgeschaltet,
bis der Name nicht leer ist, das Protokoll eines aus der Tabelle unten ist, die
Adresse nicht leer ist und kein `://` enthält, Protokoll und Adresse zusammen
eine gültige Adresse ergeben (kein Leerzeichen im Rechnernamen, ein Port nur
aus Ziffern) und kein Feld einen Zeilenumbruch trägt. Leerzeichen und Umlaute
im Pfad sind erlaubt, ebenso `#` und `?`: beim Einhängen gehören sie zum
Ordnernamen. Die Zeile unter den Feldern nennt den Grund für einen
Zeilenumbruch und für eine ungültige Adresse schon beim Tippen, denn
Weitertippen heilt beide nicht; für einen leeren Namen, eine leere Adresse und
ein unbekanntes Protokoll erst, wenn man die Eingabetaste drückt.

Nach „Anlegen“ fragt KRK nach der gemeinsamen PIN, außer der Schlüssel ist noch
gemerkt. Dann hängt es den Eintrag in der vollen Form ans Ende von `secrets.txt` und legt
das Lesezeichen in der Gruppe „Verbindungen“ an. Was dabei schiefgehen kann:

| Lage | Was geschieht |
|---|---|
| Der Name steht in `secrets.txt` schon | Das Blatt geht mit allen Feldern wieder auf und nennt den Grund; geschrieben ist nichts. |
| Die PIN ist falsch | Das PIN-Blatt geht wieder auf; die Felder bleiben erhalten. |
| `secrets.txt` fehlt | KRK legt sie an wie `f2`, ohne sie zu öffnen. Sie bekommt die gemeinsame PIN. Nur wenn es noch keine gibt, fragt KRK nach einer neuen, zweimal. |
| `secrets.txt` ist leer | Wie eben: die gemeinsame PIN, und eine neue allein, wenn es noch keine gibt. |
| `secrets.txt` liegt unverschlüsselt da | „secrets.txt im Notizordner ist nicht verschlüsselt. Öffne sie einmal mit F4, damit KRK sie verschlüsselt, und verbinde danach noch einmal.“ Das Blatt geht mit allen Feldern wieder auf. |
| `secrets.txt` hat noch eine andere PIN als die gemeinsame, und eingegeben ist die gemeinsame | „secrets.txt im Notizordner liegt noch nicht unter der gemeinsamen PIN. Öffne sie einmal mit F4 und verbinde danach noch einmal.“ Das Blatt geht mit allen Feldern wieder auf. |
| KRK kommt an `protected.toml` nicht heran | In eine schon verschlüsselte `secrets.txt` trägt KRK den Eintrag mit deren eigener PIN ein. Fehlt sie oder ist sie leer, lehnt es ab und legt auch keine an, weil es ihr keine PIN geben kann; das Blatt geht mit allen Feldern und dem Grund wieder auf. |
| `secrets.txt` hat im Editor ungesicherte Änderungen | „Verbinden…“ weist ab, bevor das Blatt aufgeht: erst sichern. |
| `secrets.txt` war leer, steht im Editor offen und ist noch nie gesichert | „Verbinden…“ weist ab, bevor das Blatt aufgeht: erst sichern. |
| `secrets.txt` wird im Editor gerade geöffnet | „Verbinden…“ weist ab: erst warten, bis sie offen ist. |
| Die Datei lässt sich nicht schreiben, etwa weil der Datenträger voll oder der Notizordner schreibgeschützt ist | Das Blatt geht mit allen Feldern wieder auf und nennt den Grund; `secrets.txt` ist unverändert. |
| KRK arbeitet gerade für eine andere Verbindung an `secrets.txt` | Das Blatt geht mit allen Feldern wieder auf und sagt es; einen Moment später noch einmal „Anlegen“. |
| Der Eintrag steht, das Lesezeichen ließ sich nicht anlegen | Die Statuszeile sagt genau das. |

Wer auf das Blatt mit dem Grund hin erst `secrets.txt` mit `f4` in Ordnung bringen
will, bricht es ab und verliert dabei die Felder; die Zugangsdaten also vorher
herauskopieren oder bereithalten.

Die drei Lagen des Editors aus der Tabelle prüft KRK zweimal: bevor das Blatt
aufgeht und noch einmal nach „Anlegen“ und der PIN, unmittelbar vor dem
Schreiben. Ist der Editor in der Zwischenzeit in eine davon geraten, schreibt
KRK nichts, und das Blatt geht mit allen Feldern und dem Grund wieder auf. Steht
in diesem Augenblick ein anderes Blatt, kommt es, sobald jenes zu ist.

Hält der Editor `secrets.txt` ohne ungesicherte Änderungen, lädt er sie nach
dem Anlegen neu und zeigt den neuen Eintrag. Umgekehrt fragt der Editor nicht
nach der PIN, solange „Verbinden…“ schreibt oder eine Verbindung `secrets.txt`
liest: die Statuszeile sagt, dass man erst warten soll.

**Ein Eintrag, der schon in `secrets.txt` steht, bekommt sein Lesezeichen mit
`cmd+d` in der Tabelle.** Man öffnet `secrets.txt` im Editor in der
Formatansicht, wählt die Zeile des Eintrags und drückt `cmd+d` (im Menü
„Lesezeichen anlegen“). Ein Blatt geht nicht auf: das Lesezeichen heißt wie der
Eintrag und steht danach unten in der Gruppe „Verbindungen“; umbenennen lässt
es sich wie jedes andere mit `ctrl+u`. Eine laufende Zelle übernimmt `cmd+d`
vorher. In der Rohansicht legt `cmd+d` nichts an. Kein Lesezeichen entsteht,
und die Statuszeile nennt den Grund, in diesen Lagen:

| Lage | Was geschieht |
|---|---|
| Die offene `secrets.txt` liegt nicht im Notizordner | „Verbindungen entstehen allein aus der secrets.txt im Notizordner; die Datei im Editor liegt in einem anderen Ordner.“ |
| Keine Zeile gewählt | Die Statuszeile bittet um eine Auswahl. |
| `secrets.txt` hat im Editor ungesicherte Änderungen oder war leer und ist noch nie gesichert | Erst sichern: ein Klick auf das Lesezeichen liest die Datei von der Platte und fände den Eintrag dort noch nicht. |
| `secrets.txt` wird im Editor gerade geöffnet | Erst warten, bis sie offen ist. |
| Der Eintrag hat keinen Namen | Ein Lesezeichen findet seinen Eintrag allein über den Namen. |
| Der Eintrag nennt kein Protokoll oder eines, das KRK nicht kennt | Ein Klick verbände nicht; die Statuszeile nennt die bekannten Protokolle. |
| Mehrere Einträge tragen denselben Namen | Ein Klick fände keinen davon; erst einen umbenennen. |
| Unter „Verbindungen“ zeigt schon ein Lesezeichen auf diesen Namen | Ein zweites entsteht nicht, auch wenn das erste umbenannt ist. |

**In `bookmarks.toml` steht von der Verbindung allein ihr Name.** Protokoll,
Adresse, Konto, Passwort und Notizen stehen nur verschlüsselt in
`secrets.txt`, gleich ob das Lesezeichen über „Verbinden…“ oder über `cmd+d`
entstanden ist.

#### Eine Verbindung herstellen

**Ein Mausklick auf die Zeile verbindet**, auch auf eine schon gewählte. Von
der Tastatur verbindet **„Verbindung herstellen“** auf `opt+return`, mit dem
Fokus in der Leiste. **Die Pfeiltasten wählen nur**: eine Auswahl, die mit
`up` und `down` über eine Verbindung läuft, stellt keine her. Ordner und
Textmarken öffnen dagegen weiter schon bei der Auswahl.

**Ein Eintrag ohne Lesezeichen verbindet mit `opt+return` in der Tabelle von
`secrets.txt`.** Man öffnet die `secrets.txt` des Notizordners im Editor in der
Formatansicht, wählt die Zeile des Eintrags und drückt `opt+return`; im
Hauptmenü heißt der Befehl **„Verbindung aus secrets.txt herstellen“** und steht
unmittelbar unter „Verbindung herstellen“. Ein Lesezeichen entsteht dabei
nicht. Ab dem Tastendruck geschieht dasselbe wie nach einem Klick in der
Leiste. **Solange eine Zelle offen ist, schreibt `opt+return` dort weiter einen
Zeilenumbruch** und verbindet nicht; erst die Zelle übernehmen, sichern, dann
verbinden. Zeigt der Editor etwas anderes, auch `secrets.txt` in der
Rohansicht, ist der Befehl ausgegraut. KRK verbindet nicht, und die Statuszeile
nennt den Grund, in diesen Lagen:

| Lage | Was zu tun ist |
|---|---|
| Die offene `secrets.txt` liegt nicht im Notizordner | Verbindungen entstehen allein aus der im Notizordner. |
| Keine Zeile gewählt | Den Eintrag wählen. |
| `secrets.txt` hat im Editor ungesicherte Änderungen oder ist noch nie gesichert | Erst sichern: gelesen wird der Stand auf der Platte. |
| `secrets.txt` wird im Editor gerade geöffnet | Warten, bis sie offen ist. |
| Der Eintrag hat keinen Namen | Einen vergeben; KRK findet ihn allein über den Namen. |
| Der Eintrag nennt kein Protokoll oder eines, das KRK nicht kennt | Eines aus der Tabelle unten eintragen. |
| Mehrere Einträge tragen denselben Namen | Erst einen umbenennen. |

KRK liest `secrets.txt` dafür mit dem gemerkten Schlüssel oder fragt nach der
PIN, sucht den Eintrag mit dem Namen der Verbindung und verbindet je nach
Protokoll auf einem von drei Wegen. Gelesen wird der gesicherte Stand auf der
Platte, nicht ein ungesicherter im Editor. Groß- und Kleinschreibung des
Protokolls zählen nicht.

| Protokoll | Weg | Was geschieht |
|---|---|---|
| `smb`, `afp`, `nfs`, `ftp` | einhängen | KRK hängt `<protokoll>://<adresse>` ein, mit Konto und Passwort |
| `webdav`, `webdavs` | einhängen | ebenso, über `http://` beziehungsweise `https://` |
| `http`, `https` | an das System | der Browser öffnet `<protokoll>://<adresse>`, ohne Konto und ohne Passwort |
| `sftp` | im Dateifenster | KRK verbindet selbst über `ssh` und zeigt den Ordner auf dem Server im aktiven Dateifenster; siehe „Ordner auf einem Server“ |
| `ssh`, `vnc` | an das System | das zuständige Programm öffnet `<protokoll>://<konto>@<adresse>`, ohne Passwort; ohne Konto fehlt `<konto>@` |

**Das Passwort verlässt KRK allein beim Einhängen und bei `sftp`**: beim
Einhängen als eigener Wert an das System, bei `sftp` an `ssh`, und nie in einer
Adresse. Die Programme, an die KRK übergibt, fragen selbst danach, wenn sie es
brauchen. Die Adresse trägt kein Schema: `nas.local/daten`
und nicht `smb://nas.local/daten`. **Beim Einhängen gehören `#` und `?` zum
Pfad**: `nas.local/Daten#1` hängt den Ordner `Daten#1` ein und nicht `Daten`.
An das System übergeben bleiben sie, was sie in einer Webadresse sind, also
beginnt mit `?` die Anfrage und mit `#` die Sprungmarke.

Nach einem gelungenen Einhängen zeigt das aktive Dateifenster den
Einhängepunkt. Ist die Freigabe schon eingehängt, zeigt KRK den vorhandenen
Einhängepunkt, oder meldet „schon verbunden“, wenn es ihn nicht findet. Alle
anderen Ausgänge meldet die Statuszeile:

- kein Eintrag mit diesem Namen, auch wenn `secrets.txt` fehlt oder leer ist
  (dann fragt KRK gar nicht erst nach der PIN);
- **`secrets.txt` liegt unverschlüsselt da oder noch nicht unter der gemeinsamen
  PIN**: KRK verbindet nicht und verweist auf `f4`. Dort fragt es nach der
  Zustimmung oder der früheren PIN, und danach wirkt der Klick;
- **mehrere Einträge mit diesem Namen**: KRK verbindet dann nicht, denn es
  wüsste nicht, mit welchem; Abhilfe ist ein eindeutiger Name in
  `secrets.txt`;
- ein Protokoll, das KRK nicht kennt;
- eine abgewiesene Anmeldung, ein nicht erreichbarer Rechner, sonst die
  Fehlernummer des Systems.

Ein zweiter Klick, während eine Verbindung noch hergestellt wird, meldet das
und startet keine zweite. Das Einhängen läuft im Hintergrund; KRK bleibt dabei
bedienbar, abbrechen lässt es sich aber nicht.

**Mit einer eigenen `keymap.toml` tragen „Verbindung herstellen“ und
„Verbindung aus secrets.txt herstellen“ keine Taste, solange sie nicht darin
stehen.** Der Klick und die Einträge im Hauptmenü wirken trotzdem. `opt+return`
weist man jedem der beiden einzeln zu: **F1**, den Befehl
in der Gruppe „Leiste“ wählen, `cmd+t`, `opt+return` drücken,
„Fertig“. Beide behalten die Taste, denn der eine wirkt allein in der Leiste
und der andere allein im Editor. **Nicht `cmd+r`**: es brächte die Tasten zwar
mit, setzt aber die ganze eigene Belegung zurück.

#### Ordner auf einem Server

**Eine `sftp`-Verbindung zeigt den Ordner auf dem Server im aktiven
Dateifenster**, und Kopieren, Verschieben, Umbenennen, Anlegen und Löschen
wirken dort wie in einem lokalen Ordner. KRK spricht dafür selbst mit dem
Server, über das `ssh` des Systems (`/usr/bin/ssh`); ein weiteres Programm
braucht es nicht, und was in `~/.ssh/config` steht, gilt weiter.

**Die Adresse lautet `rechner[:port][/pfad]`**, das Konto steht in seinem
eigenen Feld und nicht als `konto@` vor dem Rechner. Eine IPv6-Adresse mit Port
schreibt man `[adresse]:port`.

| Adresse | Was das Fenster zeigt |
|---|---|
| `ssh.example.org` oder `ssh.example.org:22` | das Anmeldeverzeichnis |
| `ssh.example.org/~/htdocs` | `htdocs` unter dem Anmeldeverzeichnis |
| `ssh.example.org/htdocs` | `/htdocs`, vom obersten Ordner des Servers aus |

Das Blatt „Verbinden…“ weist schon beim Anlegen ab, was `ssh` anders läse als
gemeint: einen leeren Rechner, einen Rechner mit `-` am Anfang, einen Port
außerhalb von 1 bis 65535 und jeden Rechner mit einem Zeichen, das in keinem
Rechnernamen und keiner IP-Adresse steht, etwa ein Leerzeichen, `@`, `,`, `*`,
`?` oder `!`. Erlaubt sind Buchstaben ohne Umlaut, Ziffern, `.`, `-` und `_`,
eine IPv6-Adresse in eckigen Klammern. Ein Name mit `,` oder `*` würde beim
Annehmen seines Schlüssels sonst in `~/.ssh/known_hosts` für fremde Rechner
gelten. Steht am angegebenen
Pfad kein Ordner, zeigt das Fenster das Anmeldeverzeichnis, und die
Statuszeile sagt, welcher Pfad gefehlt hat.

**Angemeldet wird mit dem Passwort aus dem Eintrag oder, bei leerem
Passwortfeld, mit Schlüssel.** Steht ein Passwort im Eintrag, meldet sich KRK
damit an und versucht keinen Schlüssel. Ist das Feld leer, meldet sich `ssh`
mit einem Schlüssel oder über den Agenten an, wie im Terminal, und fragt dabei
nach nichts: ein Schlüssel mit Passphrase muss dafür im Agenten liegen. Fragt
der Server nach dem Passwort ein zweites Mal, etwa nach einem zweiten Faktor,
scheitert die Anmeldung; für einen solchen Server ist der Schlüssel im Agenten
mit leerem Passwortfeld der Weg.

**Das Passwort steht dabei in keinem Befehl, keiner Datei und keiner
Umgebungsvariable.** KRK startet sich selbst als Anmeldehilfe für `ssh`, und
die Hilfe holt das Passwort genau einmal über eine Verbindung in einem Ordner
ab, den allein das eigene Benutzerkonto öffnen kann. **Wer dort fragt, prüft
KRK nicht**: ein Programm, das unter demselben Benutzerkonto läuft und während
des Aufbaus zuerst fragt, bekommt das Passwort. Danach bekommt niemand mehr
etwas, auch `ssh` nicht, und die Anmeldung scheitert sichtbar. Ein solches
Programm könnte ebenso `secrets.txt` lesen, solange KRK den Schlüssel gemerkt
hält; was getilgt wird und was nicht, steht unter „Zehn Minuten ohne erneute
PIN“.

**Beim ersten Verbinden mit einem Rechner fragt KRK, ob es seinen Schlüssel
annehmen soll.** Kennt `ssh` den Rechner noch nicht, holt KRK dessen Schlüssel
und zeigt ein Blatt mit Rechner, Port und je Schlüssel dem Fingerabdruck
`SHA256:…`. Diese Fingerabdrücke vergleicht man mit denen, die der Betreiber des
Servers nennt. **Return und Esc brechen ab, `cmd+return` nimmt an**: KRK trägt
genau die gezeigten Schlüssel in die erste Datei ein, die `ssh` für bekannte
Rechner nennt (`UserKnownHostsFile`, ab Werk `~/.ssh/known_hosts`), und
verbindet. Eingetragen wird angehängt, die Datei wird nie neu geschrieben;
fehlen Ordner oder Datei, legt KRK sie mit den Rechten an, die `ssh` erwartet.
Nach „Abbrechen“ sagt die Statuszeile, dass der Schlüssel unbekannt ist, und
verbunden wird nicht.

- **Ein Rechner hinter `ProxyJump` oder `ProxyCommand`** aus `~/.ssh/config`
  lässt sich so nicht abfragen; die Statuszeile nennt den Grund. Den Schlüssel
  trägt man dann selbst ein, etwa mit einem ersten `ssh` im Terminal.
- **Mit `UserKnownHostsFile none`** gibt es kein Blatt, denn KRK wüsste nicht,
  wohin es eintragen soll; die Statuszeile sagt, dass der Schlüssel unbekannt
  ist.
- **Hat sich der Schlüssel eines bekannten Rechners geändert, weist KRK die
  Verbindung ab** und zeigt die Zeile, mit der `ssh` abgelehnt hat. Ein
  Überschreiben bietet KRK nicht an. Wer sicher ist, dass der neue Schlüssel
  stimmt, entfernt den alten im Terminal mit `ssh-keygen -R <rechner>` und
  verbindet neu.

**Was im Ordner auf dem Server geht:**

- **Bewegen** wie lokal: hineingehen, aufwärts bis `/`, ein neuer Tab zeigt
  denselben Ordner, „Ordner angleichen“ (`opt+cmd+s`) stellt das andere Fenster
  auf ihn. Die Pfadeingabe (`shift+cmd+g`) nimmt einen Pfad auf demselben
  Server, absolut oder mit `~/` vom Anmeldeverzeichnis aus. Zurück zu einem
  lokalen Ordner geht es über ein Lesezeichen, die Geräteleiste oder „Ordner
  angleichen“ aus einem lokalen Fenster, und mit `cmd+left`, wenn der Tab
  vorher dort stand. Solange der Ordner auf dem Server im Verlauf eines Tabs
  steht, bleibt die Verbindung offen, damit der Weg dorthin zurück ohne PIN geht;
  sie endet mit dem Tab. **„Zur Zwischenablage springen“
  (`opt+cmd+g`) ist im Ordner auf dem Server ausgegraut**: der Pfad in der
  Zwischenablage ist ein Pfad auf dem Mac und nie einer auf dem Server, und
  KRK liest ihn dort deshalb gar nicht.
- **Der Fenstertitel** nennt `konto@rechner:/pfad`, mit abweichendem Port
  `konto@rechner:port:/pfad`.
- **Kopieren und Verschieben** in jede Richtung: vom Mac auf den Server, vom
  Server auf den Mac, zwischen zwei Ordnern desselben Servers und zwischen
  zwei Servern, über „Kopieren“ (`f5`) und „Verschieben“ (`f6`) ins andere
  Dateifenster oder durch Ziehen aus dem Finder auf das Fenster. Aus einem
  Dateifenster heraus lässt sich nichts ziehen. Fortschritt, Abbruch und das
  Blatt bei einem vorhandenen Namen sind dieselben wie lokal; eine
  abgebrochene Datei wird am Ziel entfernt. **„Überschreiben“ legt den Ersatz
  erst vollständig neben das Ziel, benennt dann das Ziel um, gibt dem Ersatz
  seinen Namen und entfernt das alte Ziel zuletzt**: kommt der Ersatz nicht
  vollständig an, bleibt das Ziel, wie es war, und die Abschlussliste sagt es.
  Lässt sich vom alten Ziel etwas nicht entfernen, etwa ein Ordner ohne
  Schreibrecht darin, steht der Ersatz trotzdem am Ziel, und die
  Abschlussliste nennt den Namen `.krk-alt-…`, unter dem der Rest liegt.
  Lehnt der Server nur Rechte und Änderungszeit ab, wird trotzdem ersetzt,
  mit einem Hinweis. **Beim Verschieben zwischen Mac und Server oder zwischen
  zwei Servern wird die Quelle erst entfernt, wenn alles angekommen ist**;
  ein solcher Hinweis oder ein Rest `.krk-alt-…` hält sie nicht auf, denn
  der Inhalt steht dann vollständig am Ziel, und die Abschlussliste nennt
  den Hinweis unter dem Namen am Ziel. Fehlt dagegen ein Teil, bleibt die
  Quelle mit dem Grund „nicht vollständig kopiert, in der Quelle geblieben“.
  Bricht die Verbindung ab, während KRK beim Überschreiben einen Eintrag
  umbenennt, weiß KRK nicht, ob der Server das Umbenennen noch ausgeführt
  hat; die Abschlussliste nennt dann beide Namen, unter denen der Eintrag
  liegen kann. Benennen Quelle und Ziel auf dem Server über eine Verknüpfung
  denselben Eintrag, wird nichts überschrieben. Erreichen beide Seiten
  denselben Speicher auf zwei Wegen, etwa ein NAS, das eingehängt und
  zugleich über sftp geöffnet ist, fragt KRK zwar nach, verliert aber
  nichts: beim Kopieren bleibt der Inhalt am Ziel erhalten, beim Verschieben
  bleibt die Quelle, und die Abschlussliste sagt es. **Liegt die Seite auf
  dem Mac auf einem Netzlaufwerk, ersetzt „Verschieben“ ein vorhandenes Ziel
  nie**, auch wenn es ein anderer Eintrag ist: dort kann der Mac nicht
  sicher sagen, ob die Quelle noch unter ihrem Namen steht. Die
  Abschlussliste nennt den Eintrag; dann erst kopieren und danach die Quelle
  löschen. **Mit gehen Rechte und Änderungszeit, nicht aber erweiterte
  Attribute**: Finder-Etiketten,
  Kommentare und andere Zusatzdaten einer Datei gehen auf dem Weg zum Server
  verloren. Verknüpfungen bleiben Verknüpfungen; auf einen Server, der sich
  nicht als OpenSSH ausweist, legt KRK keine an und nennt sie in der
  Abschlussliste. Die Abschlussliste nennt Einträge auf einem Server als
  `konto@rechner:/pfad`.
- **Umbenennen, neuer Ordner und neue Datei** laufen als Vorgang wie ein
  Kopieren, also einer zur Zeit. Ein vergebener Name wird nie überschrieben,
  und die Statuszeile meldet ihn wie lokal. Auf einem Server, dessen
  Dateisystem Groß- und Kleinschreibung nicht unterscheidet, scheitert deshalb
  auch das Umbenennen von `a` in `A`.
- **Löschen ist endgültig**, nach der eigenen Rückfrage aus „Der
  Dateilistenfilter“: ein Ordner auf einem Server hat keinen Papierkorb.
- **Der Filtertext** filtert über die Namen des angezeigten Ordners.

**Was im Ordner auf dem Server nicht geht:**

- **Ausgegraut** sind dort „Terminal öffnen“, „Im Terminal bearbeiten“,
  „Mit dem Standardprogramm öffnen“, beide Pfadkopien, „Bearbeiten“ und das
  Stapelumbenennen, dazu mit
  dem Fokus im Dateifenster „Teilen“, „Lesezeichen anlegen“ und der Rundweg
  (`cmd+e`), außerdem „Zur Zwischenablage springen“. Die Ankreuzfelder „Deep“ und „Content“ lassen sich nicht
  bedienen.
- **Das Kontextmenü graut nichts aus**, sondern meldet: „Öffnen mit“, Zippen,
  Entpacken, Duplizieren, „Im Finder öffnen“, „Im Finder anzeigen“ und
  „Auswerfen“ sagen in der Statuszeile „Das geht an einem Ort auf einem Server
  nicht.“ Dasselbe sagen `cmd+c` und `cmd+x`, die von dort keine
  Dateiverweise ablegen, und ein Doppelklick auf eine Datei. Ein Doppelklick
  auf eine Verknüpfung tritt ein, wenn sie auf einen Ordner zeigt. „Teilen“
  steht dort gar nicht im Kontextmenü.
- **Die Vorschau** zeigt Name, Größe, Änderungszeit und Typ aus der Liste und
  liest keinen Inhalt. Der Git-Bereich fragt einen Ordner auf einem Server
  nicht.
- **Änderungen, die jemand anders auf dem Server macht, erscheinen nicht von
  selbst.** KRK liest den Ordner nach jedem eigenen Vorgang neu und sonst
  beim nächsten Betreten.
- **Große Ordner und große Dateien brauchen länger als lokal**, weil jede
  Antwort über die Leitung kommt. KRK bleibt dabei bedienbar; die
  Geschwindigkeitszusagen gelten für lokale Ordner.

**Eine Verbindung je Server.** Ein zweiter Klick auf dieselbe Verbindung, ein
neuer Tab und das andere Fenster nutzen die bestehende. **Reißt sie ab, baut
KRK sie nicht von selbst neu auf**, denn dafür bräuchte es unter Umständen die
PIN: der Tab sagt, dass die Verbindung getrennt ist, und ein Klick auf die
Verbindung verbindet neu; danach liest jeder Tab auf diesem Server neu.

**Nach einem Neustart steht ein Tab, der einen Ordner auf einem Server zeigte,
wieder an dem lokalen Ordner, den er vor dem Verbinden zeigte.** KRK verbindet
beim Start nicht und fragt dort nicht nach der PIN.

#### Zurück auf eine ältere Fassung

**Eine Fassung von KRK von vor der gemeinsamen PIN kennt diese nicht.** Die
`secrets.txt` im Notizordner öffnet sie weiter, mit der PIN, unter der die Datei
zuletzt stand, denn am Aufbau der Datei hat sich nichts geändert. Eine
`secrets.txt` in einem anderen Ordner behandelt sie dagegen ohne PIN, und weil
dort jetzt verschlüsselte Daten und kein Text stehen, öffnet sie sie gar nicht. Wer deren Inhalt in
der alten Fassung braucht, holt ihn vorher mit der neuen heraus. „PIN ändern“
ändert in der alten Fassung allein die Datei des Notizordners; zurück in der
neuen, gibt man beim Öffnen dieser Datei die zuletzt gesetzte PIN ein, und sie
wird die gemeinsame.

**Eine Fassung von KRK von vor den Verbindungen versteht eine `bookmarks.toml`
mit einer Verbindung nicht.** Sie hält die Datei für beschädigt, legt ihren
Inhalt als `bookmarks.toml.beschaedigt` daneben und startet ohne Lesezeichen;
was sie danach in `bookmarks.toml` schreibt, kennt die früheren Lesezeichen
nicht mehr. Steht schon eine `bookmarks.toml.beschaedigt` aus einem früheren
Anlass da, bleibt die ältere und die neue Kopie entfällt. Wer zur neuen Fassung
zurückkehrt, beendet KRK, legt `bookmarks.toml` beiseite und benennt
`bookmarks.toml.beschaedigt` in `bookmarks.toml` um. Wer vorher weiß, dass er
zurückgeht, löscht die Verbindungen in der Leiste zuerst; die Einträge in
`secrets.txt` bleiben dabei stehen.
