„Verbinden…“ verliert alle Eingaben, wenn das Schreiben scheitert oder ein anderer Gang läuft
---
Scheitert der Eintrag in `secrets.txt` an der Platte, oder läuft gerade ein anderer Vorgang an der Datei, nennt allein die Statuszeile den Grund, und Name, Adresse, Konto, Passwort und Notizen sind fort. Bei jeder anderen Abweisung geht das Blatt mit allen Feldern wieder auf.
---
**Filed by:** reviewer, Kai Stalmann <ks@qantr.com>

**Schwere:** niedrig. Das Verhalten bestand schon vor diesem Paket (`b757ee69`, dieselben Zweige in `anwendung.rs`). Kein Auslieferungshindernis.

**Folge der Ereignisse:** der Nutzer tippt eine Verbindung samt Passwort, bestätigt und gibt die PIN ein; der Datenträger ist voll oder der Notizordner schreibgeschützt. Die Statuszeile sagt „„NAS“ ließ sich nicht in secrets.txt eintragen: …“, und ein zweiter Versuch beginnt mit leeren Feldern.

**Beleg am Code:** `crates/krk-ui/src/appkit/anwendung.rs:11767-11779` (laufender Gang, Schreibsperre des Editors), `:11804-11814` (Arbeitsfaden entsteht nicht), `anhaengen_einziehen`, Zweig `Anhaengausgang::Gescheitert`. Der Nachbarzweig `NameVergeben` (`:11864`) bringt das Blatt mit dem Entwurf und dem Grund zurück. Gelesen, nicht nachgestellt.

**Abnahme:** jeder dieser Zweige ruft `verbindungsblatt_zeigen` mit dem Entwurf und dem Grund, wie `NameVergeben`; eine Quelltextprobe hält, dass `verbindung_anhaengen` und `anhaengen_einziehen` keinen Entwurf fallen lassen außer nach `Angehaengt`.

Resolved: `crates/krk-ui/src/appkit/anwendung.rs`, `verbindung_abweisen`; Probe `verbinden_behaelt_die_eingaben_bei_jedem_ausgang_ohne_eintrag`.
