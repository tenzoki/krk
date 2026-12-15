„PIN ändern“ nennt eine unverschlüsselte `secrets.txt` beschädigt und kündigt eine falsche Frage an
---
Liegt an einem bekannten Ort inzwischen eine unverschlüsselte `secrets.txt`, steht sie im Hinweisblatt als „Der Kopf der Datei ist beschädigt: die Kennung am Anfang fehlt“, und das Blatt sagt, KRK frage beim nächsten Öffnen nach ihrer letzten PIN. KRK fragt dort stattdessen, ob es die Datei verschlüsseln darf.
---
**Filed by:** reviewer, Kai Stalmann <ks@qantr.com>

**Schwere:** niedrig. Die Datei bleibt unverändert, kein Auslieferungshindernis.

**Folge der Ereignisse:** KRK hat `~/projekt/secrets.txt` einmal verschlüsselt geöffnet. Ein `git checkout` oder ein anderes Programm legt dort wieder den Klartext hin. Nach „PIN ändern“ liest der Nutzer, die Datei sei beschädigt, und erwartet eine Frage nach einer PIN. Dass Passwörter im Klartext daliegen, sagt das Blatt nicht.

**Beleg am Code:**

- `crates/krk-ui/src/tresorweg.rs:976-989`: `Inhalt::gewinnen` hat für `Umstellquelle::Pinwechsel` einen Zweig für `Dateilage::Leer` und keinen für `Dateilage::Klartext`; der Klartext fällt in `tresor::oeffnen`.
- `crates/krk-ui/src/tresorweg.rs:1001`: daraus wird `NichtLesbar` mit der Meldung zum beschädigten Kopf.
- `crates/krk-core/src/sprache/tabelle/de.rs:950`: der Satz des Blattes gilt für jede Zeile der Liste.

**Nachgestellt** am 261215 an einer Kopie des Stands `3983924e`; die Datei war danach bytegleich. `HowTo.md:2816` beschreibt den Grund und die richtige Frage, also weicht die Anleitung vom Blatt ab und nicht vom Verhalten.

**Abnahme:** eine Probe mit Klartext an einem bekannten Ort liefert eine Zeile, die „nicht verschlüsselt“ sagt und auf `f4` verweist, in allen drei Sprachen; die Datei bleibt bytegleich, und `HowTo.md` sagt dasselbe.

Resolved: `crates/krk-ui/src/tresorweg.rs`, `Umstellhindernis::Unverschluesselt`, und `crates/krk-ui/src/pinumstellung.rs`, `Bericht::blatt`; Probe `klartext_an_einem_bekannten_ort_hat_einen_eigenen_grund`.
