# Jede tasks.txt als Aufgabenliste, Cmd+C legt Dateien und Ordner für Finder und Mail ab, neues Release

## Directive

Der Auftrag des Nutzers, wörtlich (261202-0544):

> folgende änderung autonom umsetzen:
> - jede Datei, die "tasks.txt" heißt wird mit dem gleichen editor als todo liste editiert und dargestellt wie die tasks.txt im krk-home bereich.
> - Cmd+c kopiert die Datei oder einen Folder so, dass sie in Finder oder Mail oder anderen Mac Programmen per Cmd+v eingefügt werden können.
> - alles autonom umsetzen
> - neues release machen

Erreicht ist das Ziel, wenn (1) eine Datei namens `tasks.txt` an einem beliebigen Ort im Editor und in der Vorschau dieselbe Aufgabentabelle zeigt und mit denselben Befehlen bearbeitet wird wie die `tasks.txt` im krkhome-Ordner, (2) Cmd+C auf eine gewählte Datei oder einen gewählten Ordner im Dateifenster Dateiverweise auf die Zwischenablage legt, die Finder, Mail und andere Mac-Programme mit Cmd+V als Datei bzw. Ordner einfügen, und (3) eine neue Version über `./release.sh <zahl>` ausgeliefert ist, deren Zahl aus `README.md` `### Versionsstufen` abgeleitet ist.

## Abschluss (261202, done)

Geschlossen als `done`, outcome `completed`, im autonomen Modus. Commits `d51ce5d7` (jede `tasks.txt` ist an jedem lokalen Ort eine Aufgabenliste), `720a1f7c` (Probe der Ablagesorten für `cmd+c`, `HowTo.md`), `d2473777` (Abschlussdurchsicht, Urteil accept über `52b5610e..720a1f7c`), `aa700b84` (Version 5.1.0); Tag `v5.1.0` gepusht und als Releaseseite veröffentlicht.

`cmd+c` war seit der Runde 22 gebaut; im Code fand sich kein Defekt. Die Probe `cmd_c_legt_datei_und_ordner_mit_den_sorten_des_finders_ab` hält jetzt fest, dass je Eintrag `public.file-url` steht und `NSFilenamesPboardType` abgeleitet wird; die Hülle schreibt ihn nicht selbst.

Die zehn Klauseln unter `## Where this work stops` im Plan sind nach dem autonomen Modus nicht vorgelegt worden und stehen dort unverändert; keine ist als verfehlt markiert. Offen bleibt Nutzerarbeit: das Einfügen in Mail und im Finder am laufenden Bündel 5.1.0 (Datei, Ordner, drei markierte Einträge). Ungedeckt von einer Durchsicht sind allein die Commits nach `720a1f7c` (Werkbankdateien, Ereigniszeilen, Versionscommit `aa700b84`).

Offene Defekte aus der Durchsicht: `issues/261202-0608-doc-kommentare-binden-die-aufgabentabelle-weiter-an-den-notizordner.md`, `issues/261202-0609-verschieben-in-einer-fremden-tasks-txt-ordnet-unsichtbare-ueberschriften-und-unteraufgaben-um.md`.
