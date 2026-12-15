# Jede secrets.txt ist an jedem Ort passwortgeschützt, mit einer gemeinsamen PIN

## Directive

Der Auftrag des Nutzers, wörtlich:

> In krkhome wird die Datei secrets.txt passwortgeschützt. Verändere KRK so, dass eine Datei namens "secrets.txt" immer passwortgeschützt ist. Verwende für alle diese Dateien das gleiche Passwort.

Erreicht ist das Ziel, wenn (1) KRK eine Datei namens `secrets.txt` in jedem Ordner, nicht allein im Notizordner, ausschließlich hinter der PIN öffnet und ausschließlich verschlüsselt sichert, (2) für alle diese Dateien dieselbe PIN gilt, und (3) ein Ändern der PIN alle KRK bekannten `secrets.txt` auf die neue PIN umstellt.

## Antworten des Nutzers vor der Planung

Vorgelegt und beantwortet am 261215 mit „1a 2b 3:ja“:

1. **Eine schon vorhandene unverschlüsselte `secrets.txt` außerhalb des Notizordners:** KRK fragt beim Öffnen vor dem Verschlüsseln nach; lehnt der Nutzer ab, bleibt die Datei zu. Verworfen: Verschlüsseln ohne Rückfrage.
2. **Beim Ändern der PIN:** KRK merkt sich die Orte aller geschützten Dateien und verschlüsselt sie sofort neu. Die Pfade stehen dann im Klartext in KRKs eigenen Daten. Verschobene Dateien und nicht eingehängte Laufwerke ziehen beim nächsten Öffnen nach: KRK fragt dann einmal nach der alten PIN und verschlüsselt mit der neuen. Verworfen: allein das Nachziehen beim nächsten Öffnen.
3. Die Arbeit wird als Arbeitspaket geführt und für diesen Checkout beansprucht.

Dem Nutzer als Annahmen genannt, ohne Widerspruch: das gemeinsame Passwort ist die vierstellige PIN, die heute für die `secrets.txt` im Notizordner gilt; einmal eingegeben, öffnet sie zehn Minuten lang jede `secrets.txt`, für die sie schon gilt; „Verbinden…“ und die Verbindungen in der Leiste nutzen weiter allein die Datei im Notizordner.

## Auftrag zum autonomen Abschluss und zur Auslieferung

Vom Nutzer am 261215 im Chat, während Schritt 6 lief, wörtlich:

> ab hier autonom abschließen und releasen

Das Paket läuft damit ohne Rückfrage bis zum Abschluss, und die Auslieferung einer neuen Version ist ausdrücklich beauftragt. Das hebt den Satz „Eine Auslieferung gehört nicht dazu“ unter `## Where this work stops` des Plans auf. Nach `README.md` `### Versionsstufen` ist es eine neue Fähigkeit, also steigt Minor: 5.2.1 auf 5.3.0.

## Abschluss am 261216: `done`

Gebaut in den Commits `b757ee69` bis `06e50df8`: Schritte 1 bis 11 in `ffca60af`, `04233760`, `70460bbf`, `33e8073f`, `0397f4d8`, `5b07a28a`, `35fcb125`, `38baa50f`, `2c977e12` und `91d2fe02`, die Durchsicht in `6b9aad31`, die Behebung ihrer vier Befunde in `06e50df8`. `make check` ist am letzten Stand grün.

Gegengelesen ist `b757ee69..3983924e` mit dem Urteil `accept`. Die Behebung in `06e50df8` liegt dahinter und ist von keiner Durchsicht erfasst.

Offen bleibt als eigener Datensatz, weil älter als dieses Paket und nicht an `secrets.txt`: `shared/issues/261216-0030-zwei-instanzen-koennen-sich-beim-gleichzeitigen-sichern-einer-textdatei-eine-halbe-datei-hinterlassen.md`.

Am Bildschirm hat niemand etwas geprüft: Blätter, Fokus, Wortlaut in drei Sprachen, „PIN ändern“ mit einem ausgehängten Laufwerk und die Verbindungen.

Die Stoppbedingungen des Plans, wörtlich und im autonomen Modus nicht vorgelegt:

- Die Schritte 1 bis 11 sind gebaut, und `make check` ist grün.
- Keine `secrets.txt` geht an irgendeinem Ort über KRK im Klartext auf die Platte, gehalten durch `kein_weg_schreibt_klartext_nach_secrets_txt`.
- Für jeden Abbruchpunkt der PIN-Änderung belegt eine Probe, dass jede Datei mit genau einer der zwei PINs öffnet.
- `HowTo.md`, `README.md` und die Regeldatei sagen an keiner Stelle mehr, eine `secrets.txt` außerhalb des Notizordners sei gewöhnlicher Text.
- Die zwei Datensätze unter `## Open Questions` sind vom Nutzer beantwortet, bevor Schritt 2 beginnt; weicht eine Antwort von der Empfehlung ab, ist dieser Plan vorher angepasst.
- Legt ein Schritt doch Arbeit in den Start oder in `zeilengrund_von`, steht ein Entscheidungsdatensatz zum Abnahmelauf.
- Eine Auslieferung gehört nicht dazu. Die Abnahme am Bildschirm ist Nutzerarbeit und hält den Abschluss der Bauarbeit nicht auf.

Die Auslieferung ist trotz der letzten Bedingung beauftragt, siehe `## Auftrag zum autonomen Abschluss und zur Auslieferung`.
