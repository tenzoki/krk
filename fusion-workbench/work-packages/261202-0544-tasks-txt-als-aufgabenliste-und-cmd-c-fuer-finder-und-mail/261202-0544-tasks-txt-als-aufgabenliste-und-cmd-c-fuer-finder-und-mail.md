# Jede tasks.txt als Aufgabenliste, Cmd+C legt Dateien und Ordner für Finder und Mail ab, neues Release

## Directive

Der Auftrag des Nutzers, wörtlich (261202-0544):

> folgende änderung autonom umsetzen:
> - jede Datei, die "tasks.txt" heißt wird mit dem gleichen editor als todo liste editiert und dargestellt wie die tasks.txt im krk-home bereich.
> - Cmd+c kopiert die Datei oder einen Folder so, dass sie in Finder oder Mail oder anderen Mac Programmen per Cmd+v eingefügt werden können.
> - alles autonom umsetzen
> - neues release machen

Erreicht ist das Ziel, wenn (1) eine Datei namens `tasks.txt` an einem beliebigen Ort im Editor und in der Vorschau dieselbe Aufgabentabelle zeigt und mit denselben Befehlen bearbeitet wird wie die `tasks.txt` im krkhome-Ordner, (2) Cmd+C auf eine gewählte Datei oder einen gewählten Ordner im Dateifenster Dateiverweise auf die Zwischenablage legt, die Finder, Mail und andere Mac-Programme mit Cmd+V als Datei bzw. Ordner einfügen, und (3) eine neue Version über `./release.sh <zahl>` ausgeliefert ist, deren Zahl aus `README.md` `### Versionsstufen` abgeleitet ist.
