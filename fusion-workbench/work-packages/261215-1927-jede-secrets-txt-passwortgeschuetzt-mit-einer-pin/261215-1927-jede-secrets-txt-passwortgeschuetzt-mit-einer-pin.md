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
