//! Das Modell des Vorschaufensters: seine Tabs, ihr Inhalt und das
//! Halteverhalten (C6, C10).
//!
//! **Keine Zeile AppKit.** In dieser Datei steht keine `use objc2`-Zeile, wie
//! in `fenstermodell` und `tabs` daneben. Die Ansicht dazu ist
//! `crate::appkit::vorschau`, die aus einem [`Inhalt`] Text, ein `NSImage`
//! oder die Metadatenzeilen macht.
//!
//! # Das Halteverhalten, aus dem Zustandsdiagramm des Specs
//!
//! ```text
//! [*] ──> Aktiv ──(neue Auswahl im Dateifenster)──> Aktiv, Inhalt ersetzt
//!           │ ▲
//!  (Tabwechsel)│(Rueckkehr, Inhalt unveraendert)
//!           ▼ │
//!         Inaktiv ──(Auswahl wechselt)──> Inaktiv, Inhalt bleibt stehen
//! ```
//!
//! Getragen wird es von einer einzigen Regel: **jede Quelle schreibt in den
//! aktiven Tab und in keinen anderen.** [`Vorschaumodell::datei_anzeigen`] und
//! [`Vorschaumodell::zwischenablage_anzeigen`] nehmen keine Tabstelle
//! entgegen; ein inaktiver Tab ist von keiner der beiden erreichbar und
//! behaelt seinen Inhalt, bis der Nutzer auf ihn zurueckwechselt und dort
//! selbst ueberschreibt. Eine Tab-Sorte mit eigener Regel entsteht nicht, auch
//! nicht fuer die Zwischenablage aus C10.
//!
//! # Die Dreiteilung der Anzeige (C6)
//!
//! Textdateien bis 1 MB erscheinen als reiner Inhalt, die
//! gaengigen Bildformate bis 64 MB als Bild, alles andere, einschliesslich
//! Ordner, als Metadaten mit Name, vollstaendigem Pfad, Groesse,
//! Aenderungsdatum, Rechten und Typ. Eine Textdatei ueber 1 MB faellt auf die
//! Metadaten; das Abnahmekriterium des Schritts laesst beide Wege zu, und die
//! Metadaten sind der ohne zweite Leseregel.
//!
//! **Seit der Runde 20 hat eine Datei vier Wege, und der Abschnitt behaelt
//! seinen Namen, weil C6 der Runde 1 so heisst.** Der vierte ist der
//! Betrachter: eine Datei mit der Endung `pdf` bis 64 MB reist als
//! [`Inhalt::Pdf`] mit ihren Bytes in die Ansicht, die sie PDFKit zum Deuten
//! gibt. Die drei Wege der Runde 1 gelten unveraendert; der dritte traegt
//! weiter alles Uebrige, und das PDF ueber der Grenze, das kein PDF ist oder
//! ein Kennwort verlangt, faellt auf ihn zurueck wie ein Bild, das `NSImage`
//! nicht liest (C2.1 bis C2.6 der Runde 20). Die Grenze ist [`BILDGRENZE`]
//! und keine zweite Zahl daneben.
//!
//! **Beide Grenzen sind dieselbe Regel mit zwei Zahlen.** Bis zum 260806 trug
//! allein der Text eine; eine Bilddatei wurde ohne jede Pruefung vollstaendig
//! gelesen, und ein TIFF-Export von mehreren Gigabyte lief damit als Ganzes in
//! den Arbeitsspeicher des Referenzgeraets von 2018
//! (`issues/260806-0834_*_die-vorschau-liest-bilddateien-ohne-groessengrenze-
//! vollstaendig-in-den-speicher.md`). Der Rueckfallweg ist derselbe wie beim
//! Text und war schon da: [`Inhalt::Bild`] fuehrt die Metadaten ohnehin mit,
//! damit die Ansicht bei einer nicht dekodierbaren Datei auf sie zurueckfallen
//! kann. Ueber der Grenze faellt sie eine Stufe frueher darauf zurueck, ohne
//! gelesen zu haben.
//!
//! **Die Bildgrenze gilt auf beiden Wegen in dieselbe Flaeche.** In die Anzeige
//! fuehren zwei Wege, der Dateiweg ueber [`laden`] und der der Zwischenablage
//! aus C10 ueber [`Vorschaumodell::zwischenablage_anzeigen`]. Bis zum 260806
//! trug allein der erste die Grenze; ein kopiertes TIFF ueber 100 MB lief am
//! zweiten vorbei in den Speicher
//! (`issues/260806-1332_*_das-bild-aus-der-zwischenablage-umgeht-beide-
//! groessengrenzen.md`). Gemessen wird jetzt auch dort vor dem Kopieren, an der
//! Laenge des `NSData`, und mit derselben Konstanten. Eine Textgrenze braucht
//! der zweite Weg nicht: was aus der Zwischenablage als Text kommt, ist bereits
//! eine `String` im Speicher, und eine Pruefung danach spart nichts mehr.
//!
//! **Die Rechte erhebt der Arbeitsfaden beim Anzeigen**, mit einem `stat(2)`
//! auf den einen angezeigten Pfad. `Eintrag` aus S2 bleibt so schmal, wie L10
//! es verlangt; das ist Weg 2 aus `issues/260803-2007_*_die-metadatenvorschau-
//! aus-c6-verlangt-rechte-die-der-eintrag-nicht-traegt.md`.
//!
//! # Die Zusammenfassung ist ein weiterer Weg und eine weitere Antwort nicht
//!
//! Seit der Runde 16 steht neben den drei Wegen ein weiterer: ein Ordner, den
//! ein Leseprofil aus `readers.toml` an seinem Pfad oder an einer
//! Kennzeichendatei darin erkennt, zeigt statt der Metadatenzeilen die Zeilen
//! seines Profils ([`Inhalt::Zusammenfassung`]). **Er teilt die Dreiteilung
//! nicht in vier, sondern besetzt einen Teil des dritten:** Text und Bild
//! bleiben unberuehrt, und was sich aendert, ist allein, was an der Stelle
//! „alles Uebrige" fuer einen **erkannten** Ordner steht. Auf eine **Datei**
//! greift kein Profil, auch dann nicht, wenn ihr Pfad ein Pfadmuster erfuellt
//! (C2.6). Die Kopfzeile mit Name und vollem Pfad ist die eine Auskunft der
//! Metadaten, die die Ersetzung ueberlebt; sie steckt in der
//! [`Zusammenfassung`](krk_core::leseprofil::Zusammenfassung) selbst
//! (Festlegung A6).
//!
//! **Seit der Runde 19 gibt es fuer einen Ordner ohne Profiltreffer zwei
//! Antworten, und sie unterscheiden sich in ihrer Richtung.** Die
//! Zusammenfassung des erkannten Ordners **ersetzt** die sechs
//! Metadatenangaben; die drei Zaehlzeilen des eingebauten Default-Profils
//! (Dateien, Ordner, Verknuepfungen) **treten unter** sie (C2.1, C2.2). Die
//! sechs Angaben aus C2.5 der Runde 16 stehen weiter unveraendert da, und
//! ihre Anzeige waechst um drei Zeilen. Der Kern sagt in der
//! [`Auskunft`], welche der beiden es ist,
//! und [`laden`] verzweigt darueber vollstaendig; die Zeilen reisen an
//! [`Inhalt::Metadaten`] strukturiert mit und werden erst in der Ansicht zu
//! Text, an derselben Stelle wie die sechs Angaben. Eine Verknuepfung
//! bekommt keine Zaehlzeile, und eine Datei erst recht nicht (C1.6, C1.7):
//! beides entscheidet der Kern, nicht dieses Modul.
//!
//! **Sie entsteht auf demselben Arbeitsfaden wie das Lesen einer Textdatei,
//! und aus demselben Grund.** Eine Zusammenfassung kostet bis zu zwoelf
//! Verzeichnisleselaeufe und bis zu vierundzwanzig Dateioeffnungen
//! ([`krk_core::leseprofil::HOECHSTENS_LESELAEUFE`],
//! [`krk_core::leseprofil::HOECHSTENS_OEFFNUNGEN`]) — also mehr Platte als
//! jede einzelne Textdatei dieser Anzeige. Auf dem Hauptfaden gerechnet ginge
//! L7 auf Kosten von L1, und genau das verhindert der Faden aus dem Abschnitt
//! `# Der Arbeitsfaden` seit der Runde 1. Ein zweiter Faden neben ihm entsteht
//! nicht: die Zusammenfassung ist Teil dessen, was `laden` fuer **einen**
//! ausgewaehlten Eintrag liefert, und sie hat kein anderes Ende als er.
//!
//! Daraus folgt C4.7 ohne eine eigene Vorkehrung: [`laden`] ist der eine
//! Aufrufer von [`krk_core::leseprofil::zusammenfassen`] im ausgelieferten
//! Programm, und
//! [`laden`] laeuft allein auf dem Faden, den
//! [`Vorschaumodell::datei_anzeigen`] fuer den ausgewaehlten Eintrag startet.
//! Ein Ordner, den der Nutzer nie auswaehlt, wird damit nie zusammengefasst.
//!
//! # Gelesen wird ueber den Deskriptor und nicht ueber den Pfad
//!
//! Der eine Weg von einem Pfad zu den Bytes ist
//! [`krk_core::text::datei::bis_zur_grenze_lesen`],
//! und er oeffnet ueber
//! [`krk_core::verzeichnis::sys::ohne_warten_oeffnen`]
//! — dasselbe Stueck, das
//! [`krk_core::text::datei::oeffnen`] fuer den
//! Editor nimmt. Ein eigener Oeffnungsweg der Vorschau entsteht damit nicht:
//! es ist derselbe Eingang mit einer anderen Grenze, und die beiden Grenzen
//! sind der eine Unterschied zwischen Ansehen und Bearbeiten (siehe
//! [`TEXTGRENZE`]).
//!
//! **Die Reihenfolge ist seit dem 261025: erst der Pfad nach Groesse und
//! Kennzeichen, dann der Deskriptor nach Typ und Groesse.** Die Huelle fragt
//! vor dem Oeffnen `stat(2)`, sodass eine Datei ueber der Grenze nicht
//! geoeffnet wird (und auf einem Cloudlaufwerk nicht heruntergeladen), und
//! liest danach in Stuecken zu `LESESTUECK`. Die Vorschau ruft sie fuer jede
//! Datei, auch eine lokale, mit `Platzhalterregel::Laden` und einem `weiter`
//! an der Abbruchmarke ihres Vorgangs; siehe `# Eine Datei, die nur in der
//! Cloud liegt`.
//!
//! **Die eine Ausnahme ist eine Datei aus JSON-Zeilen**: sie geht ueber
//! [`krk_core::text::datei::anlesen`], dieselbe Tuer mit einem Deckel statt
//! einer Abweisung, und zeigt ueber der Grenze ihren Anfang
//! ([`jsonzeilen_aus_bytes`]). **Eine CSV- oder TSV-Datei nimmt dieselbe
//! Tuer** und zeigt ueber der Grenze ihre vollstaendigen Saetze
//! ([`trenntext_aus_bytes`]); zerlegt und ausgerichtet wird sie auf diesem
//! Faden und vor der Endbedingung von [`Vorschaumodell::laedt_noch`].
//!
//! **Eine Datei in einem lokalen Archiv liest derselbe Faden an**
//! ([`archiveintrag_laden`]), ueber den `Archivleser` des Herauskopierens und
//! bis zur selben Grenze, und bereitet sie auf wie eine Datei derselben
//! Endung auf der Platte ([`Leseart`]); was nicht herauskommt, zeigt die
//! Angaben aus dem Eintrag.
//!
//! **Die Huelle wohnt seit der Runde 11 in `krk-core` und nicht mehr hier.**
//! Bis dahin stand ihr Rumpf in dieser Datei, und er stand damit an einer
//! Stelle, die der Inhaltsfilter der Dateiliste nicht erreicht; der Rumpf ist
//! unveraendert umgezogen. Die Vorschau uebersetzt jedes
//! [`Lesehindernis`] in ihre
//! Metadatenanzeige — jeder Grund, eine Antwort, siehe [`laden`] — und ist
//! damit der eine Aufrufer, den die Unterscheidung der Gruende nichts
//! angeht.
//!
//! **Zwei Fragen stehen hier nebeneinander, und sie sind verschieden.** Wer sie
//! zusammenzieht, hat entweder eine Verknuepfung, die als ihr Ziel erscheint,
//! oder eine Roehre, die gelesen wird:
//!
//! - **Was die Vorschau anzeigt**, entscheidet [`typ_von`] am `lstat(2)` des
//!   Pfades. Drei Zweige, denn eine Verknuepfung erscheint als sie selbst und
//!   nicht als das, worauf sie zeigt.
//! - **Ob sich etwas lesen laesst**, entscheidet `fstat(2)` am Deskriptor in
//!   der Huelle aus `krk-core`. Eine benannte Roehre, ein Zeichengeraet, ein
//!   Blockgeraet und ein Socket sind fuer [`typ_von`] `Typ::Datei`, melden alle
//!   `st_size == 0` und kaemen damit durch jede Groessenschranke; heraus fallen
//!   sie am Typ des Deskriptors.
//!
//! Bis zum 260810 stand an beiden Lesestellen `std::fs::read(pfad)`, also
//! `File::open` plus `read_to_end`. Auf einer benannten Roehre ohne Schreiber
//! blieb der Faden `krk-vorschau` fuer die Lebensdauer des Programms im `open`
//! stehen, einer je beruehrter Roehre, und auf `/dev/zero` wuchs der Puffer
//! ohne Grenze. Der Defekt dazu ist `260810-1247`; sein Gegenstueck am Editor
//! ist `260809-1652`, und dort steht die ausfuehrliche Begruendung der
//! Reihenfolge.
//!
//! # Der Arbeitsfaden
//!
//! [`Vorschaumodell::datei_anzeigen`] kehrt sofort zurueck: das Lesen der
//! Vorschaudatei laeuft je Anfrage auf einem eigenen Faden, damit L7 nicht auf
//! Kosten von L1 geht. Der Faden schickt fuer eine lokale Datei genau eine
//! Meldung ueber einen Kanal und endet. **Fuer eine Datei, die nur in der
//! Cloud liegt, kann er zwei schicken**: vorlaeufig die Metadaten mit
//! [`Cloudhinweis::Laedt`] und danach die endgueltige; nach einem
//! Auswahlwechsel keine weitere ([`Geladen::vorlaeufig`], und der naechste
//! Abschnitt). Der [`Ladevorgang`] wohnt **im Tab**, so wie der `Lesevorgang`
//! aus [`crate::tabs`] im Tabinhalt wohnt: eine neue Anfrage an denselben Tab
//! laesst den alten Empfaenger fallen, das `send` des ueberholten Fadens
//! scheitert still, und eine Generationspruefung braucht es nicht. Die
//! Zwischenablage liegt im Arbeitsspeicher und braucht keinen Faden.
//!
//! # Eine Datei, die nur in der Cloud liegt
//!
//! Eine Datei mit dem Kennzeichen `SF_DATALESS` laedt jedes Oeffnen herunter.
//! Die Vorschau der Auswahl laedt sie trotzdem, weil der Nutzer sie sehen will
//! (Narrativ des Arbeitspakets
//! `261025-1435-vorschau-laedt-cloud-dateien-verzoegert-einzeln-und-abbrechbar`),
//! aber erst nach einer Ruhezeit, hoechstens eine zur Zeit und nur unter der
//! Grenze ihrer Leseart. Wer liest, entscheidet, was geschieht (Entscheid
//! `261025-1444-welche-leser-duerfen-eine-platzhalterdatei-herunterladen.md`,
//! Moeglichkeit 1):
//!
//! | Wer liest | Was mit einer Platzhalterdatei geschieht |
//! |---|---|
//! | die Vorschau der ausgewaehlten Datei, auch das Foto an der Stelle einer Bildfolge | laedt, wenn die Groesse unter der Grenze ihrer Leseart liegt, nach 0,2 s Ruhe, ueber den einen Ladeplatz, abbrechbar bis zum Oeffnen und zwischen zwei Lesestuecken |
//! | ein Hintergrundleser: Aufnahmedatum der Bildfolge, Inhaltsfilter, Profilwerte einer Zusammenfassung | oeffnet nicht und gilt als ungelesen |
//! | ein Weg, den der Nutzer ausdruecklich auf eine Datei richtet: Editor, Kopieren, Zippen, Entpacken, Teilen, Oeffnen mit, `secrets.txt` | unveraendert |
//!
//! **Das Tor steht in [`laden`] zwischen dem Zweig fuer Ordner und
//! Verknuepfungen und der [`Leseart`]**, also hinter der Frage nach
//! `secrets.txt` und vor jedem Oeffnen einer Datei. Gefragt wird die
//! [`Cloudregel`] des Modells am `lstat(2)`, das `laden` ohnehin stellt:
//!
//! ```text
//! lstat ──> kein SF_DATALESS ──> heutiger Weg, sofort ──────────────> Geliefert
//!      └──> Groesse ueber Grenze der Leseart ──> Metadaten, ZuGross ──> Geliefert
//!      └──> vorlaeufig: Metadaten, Laedt
//!            ──> 200 ms warten ──(Marke gesetzt)──> Verworfen
//!            ──> Ladeplatz belegen ──(Marke gesetzt)──> Verworfen
//!            ──> lesen in Stuecken ──(Marke gesetzt)──> Verworfen
//!                                  └──> Inhalt oder NichtGeladen ──> Geliefert
//! ```
//!
//! Alle Wege enden in `Geliefert` oder `Verworfen`; allein das Lesen haelt
//! den Ladeplatz ([`cloudladen::Ladeplatz`]), und nur aus ihm heraus laeuft
//! ein Download. Die Marke ist die [`Abbruchmarke`] des [`Ladevorgang`]s, die
//! jeder neue Auftrag an denselben Tab setzt, indem er den alten fallen
//! laesst; die vorlaeufige Meldung laesst den Vorgang stehen
//! ([`Vorschaumodell::einziehen`]), sodass [`Vorschaumodell::laedt_noch`]
//! wahr bleibt, bis die endgueltige kommt.
//!
//! **„Abbrechen“ heisst: es beginnt keiner mehr, und hoechstens einer laeuft**
//! (Entscheid
//! `261025-1444-was-heisst-abbrechen-fuer-einen-download-den-die-vorschau-schon-angestossen-hat.md`,
//! Moeglichkeit 1). Ein Faden, der schon im `open(2)` oder `read(2)` steht,
//! gibt den Platz erst frei, wenn dieser Systemaufruf zurueckkehrt; ob der
//! Provider seinen Abruf dann beendet, liegt nicht bei KRK, und was ein
//! ueberholter Download noch kostet, begrenzt die Grenze der Leseart.
//!
//! **Die Grenze bekommt keine neue Zahl**: es sind [`BILDGRENZE`] fuer Bild
//! und PDF und [`TEXTGRENZE`] fuer alles andere ([`Leseart::grenze`]), fuer
//! einen Platzhalter an der Dateigroesse gemessen, auch fuer JSON-Zeilen und
//! Trenntext, die eine lokale Datei ueber der Grenze anlesen: ein Provider,
//! der ganze Dateien holt, holte fuer das Anlesen die ganze Datei.
//!
//! **Eine lokale Datei wartet nicht.** L7 sagt die Vorschau einer lokalen
//! Datei in 100 ms im Perzentil zu, und 200 ms Ruhezeit vor jeder Vorschau
//! braechen sie bei jedem Cursorschritt; auf der lokalen Platte kostet ein
//! uebersprungenes Lesen auch nichts, was eine Wartezeit sparen koennte. Eine
//! lokale Datei belegt deshalb auch den Ladeplatz nicht.
//!
//! # Die Bildfolge liefert nach
//!
//! Seit der Bildfolge schickt der Faden fuer einen Ordner mit Bildfolge
//! **mehr als eine Meldung** (Spec
//! `260929-1313_*_spec-vorschau-blaettert-fotos-nach-aufnahmedatum.md`). Die
//! erste ist wie jede andere ein [`Inhalt`], hier [`Inhalt::Bildfolge`] mit
//! den erhobenen Gruppen und dem Hinweis, dass die Folge vorbereitet wird.
//! Danach ordnet derselbe Faden Gruppe fuer Gruppe nach Aufnahmedatum und
//! schickt jede ueber einen zweiten Kanal, sobald sie geordnet ist.
//!
//! ```text
//! Faden krk-vorschau: laden ──> Geladen { Inhalt::Bildfolge, Nachlieferung }
//!                     └─ je Gruppe: gruppe_ordnen ──> Gruppenmeldung
//! Tab:  ladevorgang ──(erste Meldung)──> inhalt, folge.nachlieferung
//!       folge.nachlieferung ──> Folgeanzeige::gruppen
//!       folge.bildvorgang  ──> Folgeanzeige::bild   (derselbe laden-Weg)
//! ```
//!
//! **Die Nachlieferung beendet das Laden im Sinne von L7 nicht.**
//! [`Vorschaumodell::laedt_noch`] beantwortet weiterhin allein, ob ein Tab auf
//! seinen ersten Inhalt wartet, und ist falsch, sobald die Folge mit ihrem
//! Hinweis steht; ob danach noch Gruppen oder ein Foto ausstehen, sagt
//! [`Vorschaumodell::wartet_noch`], und daran haengt allein der Takt der
//! Ansicht (Entscheidung 10 des Plans).
//!
//! **Der Abbruch ist eine Marke und keine zweite Leitung** (Entscheidung 9).
//! Der Vorgang haelt eine [`Abbruchmarke`]; faellt sie, etwa weil der Nutzer
//! einen anderen Eintrag waehlt, fragt der Faden sie vor jedem Foto und hoert
//! auf (C5.4). Das stille Scheitern des `send` bleibt der zweite, groebere
//! Halt.
//!
//! **Das Foto an einer Stelle laedt `laden` selbst**, ueber einen weiteren
//! [`Ladevorgang`] in [`Folgebetrieb::bildvorgang`] (Entscheidung 11). So
//! bekommt ein Foto ueber [`BILDGRENZE`] an seiner Stelle die Metadaten (C2.7),
//! und `laden` behaelt genau einen Rufer. Das Ergebnis ersetzt allein das Bild
//! der Folge und nie den Inhalt des Tabs.
//!
//! **Derselbe Pfad erneut gemeldet startet eine stehende Folge nicht neu**
//! (Entscheidung 8): eine Auffrischung meldet die Auswahl ein zweites Mal, und
//! der Nutzer verloere sonst seine Stelle. Ein Auswahlwechsel und die Rueckkehr
//! (C3.6) sowie das Neuladen beim Zuruecksetzen laden neu.

use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, SyncSender, channel, sync_channel};
use std::thread;
use std::time::{Duration, SystemTime};

use krk_core::archiv::{
    Archivformat, Archivleser, Dateikennung, Fundstelle, Lesefehler, Verzeichnisfehler,
};
use krk_core::bild::Aufnahmezeit;
use krk_core::fern::Fernfaden;
use krk_core::heimordner::ist_geheimnisname;
use krk_core::leseprofil::bildfolge::{Bildverzeichnis, Foto, Kuerzung};
use krk_core::leseprofil::{Auskunft, Profile, Zusammenfassungszeile, zusammenfassen};
use krk_core::ort::Archivort;
use krk_core::sprache::{Text, Zahlwort, anzahl, satz, text};
use krk_core::text::datei::{Lesehindernis, Platzhalterregel, anlesen, bis_zur_grenze_lesen};
use krk_core::trenntext::{self, dialekt_erkennen, vollstaendig_bis};
use krk_core::verzeichnis::Typ;

use crate::cloudladen::{self, CLOUDVERZOEGERUNG, Ladeplatz};
use crate::editormodell::Dateityp;
use crate::hervorhebung::{self, Darstellungsart, Tafel};
use crate::jsonzeilen;
use crate::markdown::{self, Gerendert, Lesart};
use crate::trenntextvorschau;

/// Bis zu welcher Groesse eine Textdatei als Inhalt erscheint (C6).
pub const TEXTGRENZE: u64 = 1024 * 1024;

/// Bis zu welcher Groesse eine Bilddatei als Bild erscheint (C6).
///
/// **Warum 64 MB und nicht die Textgrenze.** Die Zahl trennt die gaengigen
/// Bildformate, die C6 mit ihrem Inhalt zusagt, von den Ausreissern, die den
/// Speicher fuellen. Ein Bildschirmfoto eines Retina-Schirms liegt bei wenigen
/// MB, ein Foto aus einer Kamera als JPEG unter 20 MB, ein HEIC darunter; ein
/// TIFF- oder PSD-Export dagegen leicht ueber 100 MB. Mit der Textgrenze von
/// 1 MB fiele ein gewoehnliches Foto aus der Anzeige, und das Abnahmekriterium
/// von C6 waere gebrochen; ohne jede Grenze wird eine beliebig grosse Datei
/// gelesen, und genau das war der Defekt.
pub const BILDGRENZE: u64 = 64 * 1024 * 1024;

/// Die Bildgrenze liegt ueber der Textgrenze, sonst fiele jedes gewoehnliche
/// Foto aus der Anzeige, die C6 zusagt. Beim Uebersetzen geprueft und nicht
/// erst beim Pruefen: die Aussage haengt allein an den beiden Zahlen darueber.
const _: () = assert!(BILDGRENZE > TEXTGRENZE);

/// Der Editor nimmt mehr an als die Vorschau, und genau das war der Grund fuer
/// seine eigene Zahl (`krk_core::text::datei::EDITORGRENZE`, 16 MB).
///
/// **Die Zusicherung steht hier, weil nur hier beide Zahlen benennbar sind.**
/// `krk-core` kennt `krk-ui` nicht — die Abhaengigkeit laeuft allein in die
/// andere Richtung —, und die Zusicherung dort vergleicht deshalb gegen die
/// 1 MB als Zahl statt als Bezug. Sie faengt damit ein **Absenken** von
/// `EDITORGRENZE`; ein **Anheben** von [`TEXTGRENZE`] ueber 16 MB faengt allein
/// diese hier. Zusammen sind es beide Richtungen, und die halbe drueben bleibt
/// stehen: sie schuetzt `krk-core` fuer sich genommen und kostet nichts. Der
/// Defekt, der die fehlende Haelfte gemeldet hat, ist `260809-1610`.
const _: () = assert!(krk_core::text::datei::EDITORGRENZE > TEXTGRENZE);

/// Die eine Dateiendung, die den Betrachter erreicht (Runde 20, A10).
///
/// Verglichen ohne Ruecksicht auf Gross- und Kleinschreibung ([`endung_klein`]).
/// Die Bildendungen stehen seit der Arbeit an der Bildfolge im Kern
/// (`krk_core::bild::ENDUNGEN`), weil die Bildfolge eines Leseprofils dieselbe
/// Liste braucht. Magic Bytes liest die
/// Vorschau nicht, so wenig wie beim Bild: eine Datei mit dieser Endung, die
/// kein PDF ist, faellt in der Ansicht auf die Metadaten zurueck, die jede
/// [`Inhalt::Pdf`]-Meldung dafuer mitfuehrt.
const PDFENDUNG: &str = "pdf";

/// Was die Vorschau statt des Inhalts einer `secrets.txt` zeigt, an jedem Ort
/// ausser in einem Archiv ([`geheimnishinweis_im_archiv`]).
///
/// **Ein Satz an den Nutzer und kein Inhalt**, und er behauptet nicht, die
/// Datei sei verschluesselt: ob sie es ist, hat die Vorschau nicht gelesen
/// ([`laden`], [`archiveintrag_laden`]). Was sich in ihr markieren und kopieren
/// laesst, ist ebenfalls allein dieser Text. Eine
/// Funktion und keine Konstante, weil kein `const` einen Tabellentext haelt.
#[must_use]
fn geheimnishinweis() -> &'static str {
    text(Text::VorschauGeheimnishinweis)
}

/// Dasselbe fuer einen Eintrag in einem Archiv. F4 oeffnet dort nichts, also
/// nennt dieser Satz den Weg ueber eine Kopie.
#[must_use]
fn geheimnishinweis_im_archiv() -> &'static str {
    text(Text::VorschauGeheimnishinweisArchiv)
}

/// Was die Vorschau fuer ein Dateifenster zu beschreiben hat: einen lokalen
/// Pfad, die Angaben eines Eintrags oder Ordners auf einem Server, oder eine
/// Datei in einem lokalen Archiv.
///
/// **Ein ferner Eintrag wird nicht gelesen** (Entscheidung 13 des Plans
/// `261016-1956-plan-sftp-ordner-im-dateifenster-wie-lokal.md`): die Vorschau
/// zeigt, was das Ordnermodell ueber ihn weiss, und stellt keine Anfrage. Der
/// lokale Fall geht den Weg, den die Vorschau ohne ferne Orte ging.
///
/// **Eine Datei in einem lokalen Archiv wird angelesen** ([`Archivangaben`]),
/// seit dem 261018 und anders, als E14 des Plans
/// `261017-1036-plan-zip-und-gz-wie-ordner-im-dateifenster.md` es noch sagte:
/// die Bytequelle, die E14 vermisste, ist der [`Archivleser`] des
/// Herauskopierens. Ein Ordner im Archiv und die Wurzel bleiben bei den
/// Angaben ([`Beschreibung::Fern`]), denn ein Ordner hat keine Bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Beschreibung {
    /// Ein lokaler Eintrag oder Ordner.
    Lokal(PathBuf),
    /// Ein Eintrag oder Ordner auf einem Server, oder ein Ordner in einem
    /// Archiv: keiner hat einen lokalen Pfad oder Bytes, die die Vorschau
    /// liest, und sie zeigt allein die Angaben aus dem Eintrag.
    Fern(Fernangaben),
    /// Eine Datei in einem lokalen Archiv: die Vorschau liest ihren Anfang
    /// auf einem Arbeitsfaden und zeigt sonst die Angaben.
    Archiv(Archivangaben),
}

/// Eine Datei in einem lokalen Archiv, wie die Vorschau sie beschreibt: die
/// Angaben aus dem Eintrag als Rueckfall und der Ort, an dem ihr Anfang
/// gelesen wird.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Archivangaben {
    /// Was ohne lesbaren Inhalt erscheint, dieselben Angaben wie fern.
    pub angaben: Fernangaben,
    /// Der Eintrag im Archiv; sein Zugang ist der des Tabs.
    pub ort: Archivort,
}

/// Was die Vorschau ueber einen Eintrag oder Ordner auf einem Server zeigt.
///
/// Alles stammt aus dem `Eintrag` des Ordnermodells, also aus dem Lesen des
/// Ordners; fuer den angezeigten Ordner selbst, der kein Eintrag ist, fehlen
/// Groesse und Aenderungszeit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fernangaben {
    /// Der Name ohne Pfad, an der Wurzel `/`.
    pub name: String,
    /// Der Ort als `konto@rechner:/pfad`, in einem Archiv als
    /// `/pfad/zum/archiv.zip:/innen`.
    pub ort: String,
    /// Die Groesse in ihrer Einheit, falls bekannt.
    pub groesse: Option<Groessenangabe>,
    /// Die Aenderungszeit, falls bekannt.
    pub geaendert: Option<SystemTime>,
    /// Ordner, Datei oder Verknuepfung.
    pub typ: Typ,
}

/// Die Groesse in den [`Fernangaben`], mit ihrer Einheit.
///
/// **Die Einheit steht am Wert und nicht beim Leser**, weil
/// `Eintrag::groesse` in einer SQLite-Datenbank die Zeilenzahl traegt und ein
/// nackter `u64` sie als Bytes formatieren liesse, ohne dass der Uebersetzer
/// etwas meldet (Issue
/// `261024-2114-die-ersatzangaben-der-vorschau-zeigen-die-zeilenzahl-einer-tabelle-als-bytes.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Groessenangabe {
    /// Bytes: eine lokale, ferne oder Archivdatei ausser in einer Datenbank.
    Bytes(u64),
    /// Die Zeilen einer Tabelle in einer SQLite-Datenbank.
    Zeilen(u64),
}

/// Die Metadaten eines Eintrags, wie C6 sie fuer alles Uebrige verlangt.
///
/// Fuenf der sechs Angaben kennt auch `Eintrag` aus S2; die Rechte kommen
/// allein hier vor und werden erst beim Anzeigen erhoben (siehe Modulkopf).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Metadaten {
    /// Der Name ohne Pfad.
    pub name: String,
    /// Der vollstaendige Pfad.
    pub pfad: PathBuf,
    /// Die Groesse der Daten in Bytes. Fuer einen Ordner ohne Aussage,
    /// die Ansicht zeigt dort `--` wie die Groessenspalte aus C1.
    pub groesse: u64,
    /// Der Zeitpunkt der letzten Aenderung.
    pub geaendert: SystemTime,
    /// Die Zugriffsrechte als Unix-Modus, wie `stat(2)` sie liefert.
    pub rechte: u32,
    /// Ordner, Datei oder symbolische Verknuepfung.
    pub typ: Typ,
}

/// Was ein Vorschau-Tab zeigt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inhalt {
    /// Noch nichts: der Tab ist neu und keine Quelle hat ihn gefuellt.
    ///
    /// Die Ansicht zeigt dafuer einen Satz und keine leere Flaeche, aus
    /// demselben Grund, aus dem C10 das fuer die leere Zwischenablage
    /// verlangt.
    Leer,
    /// Reiner Text: eine Textdatei bis 1 MB oder Text aus der Zwischenablage.
    ///
    /// Markdown aus einer **Datei** steht seit der Runde 6 nicht mehr hier,
    /// sondern in [`Inhalt::Markdown`]. Aus der Zwischenablage kommt es
    /// weiterhin als Text: dort gibt es keinen Pfad, an dem eine Endung
    /// haengt, und `hervorhebung::art` entscheidet die Darstellung nach dem
    /// Pfad.
    Text(String),
    /// Eine CSV- oder TSV-Datei als ausgerichteter Text mit Kopfzeile,
    /// Spaltenbuchstaben und Zeilennummern (E17 des Plans
    /// `261018-0822_*_plan-csv-und-tsv-als-tabelle-in-vorschau-und-editor.md`).
    ///
    /// **Ein eigener Wert und kein [`Inhalt::Text`]**, weil die Ansicht ihn
    /// anders stellt: ohne Umbruch, mit waagerechtem Rollbalken, ohne
    /// Einfaerbung und ohne Nummernspalte, denn die Nummern stehen schon im
    /// Text. Aufbereitet hat ihn [`trenntextvorschau::aufbereiten_aus`] auf dem
    /// Arbeitsfaden.
    Trenntext(String),
    /// Gerendertes Markdown aus einer Datei: der Text ohne seine
    /// Auszeichnungszeichen und die Stellen, die eine Auszeichnung tragen
    /// (C4 der Runde 6).
    ///
    /// **In einem `Box`, weil dieser Wert die uebrigen sonst aufbliese.** Ein
    /// [`Gerendert`] traegt eine `String` und drei Listen; [`Inhalt`] wird bei
    /// jedem Neuzeichnen des aktiven Tabs geklont, und jeder Wert der
    /// Aufzaehlung ist so gross wie der groesste.
    Markdown(Box<Gerendert>),
    /// Ein Bild, als rohe Daten eines Formats, das `NSImage` liest.
    ///
    /// Die Metadaten fahren mit, damit die Ansicht bei einer Datei, deren
    /// Dekodierung scheitert, auf sie zurueckfallen kann, ohne ein zweites
    /// Mal zu lesen. Fuer ein Bild aus der Zwischenablage sind sie leer.
    Bild {
        /// Die Bytes der Bilddatei oder der Zwischenablage.
        ///
        /// **Geteilt und nicht kopiert.** Die Ansicht klont den [`Inhalt`] des
        /// aktiven Tabs bei jedem Neuzeichnen, um die Ausleihe des Modells vor
        /// dem ersten Objective-C-Aufruf zu beenden; ein blosser `Vec<u8>`
        /// legte dabei jedes Mal eine zweite Kopie der ganzen Bilddatei an.
        /// `Arc` macht denselben Klon zu einem Zaehlerschritt. Er und nicht
        /// `Rc`, weil der Arbeitsfaden den Wert baut und durch einen Kanal
        /// schickt.
        daten: Arc<Vec<u8>>,
        /// Die Metadaten der Datei, falls das Bild aus einer kommt.
        metadaten: Option<Metadaten>,
    },
    /// Ein PDF, als rohe Bytes fuer den Betrachter der Ansicht (Runde 20).
    ///
    /// **Gedeutet wird in der Ansicht und nicht hier.** Ein `PDFDocument` ist
    /// ein AppKit-Wert, der den Kanal des Arbeitsfadens nicht ueberschreiten
    /// darf, und diese Datei traegt keine Zeile AppKit. Das Modell sagt
    /// allein: die Endung ist `pdf`, die Datei liegt unter der Grenze, und
    /// das sind ihre Bytes. Ob sie ein PDF sind, ob das Dokument gesperrt
    /// oder beschaedigt ist, entscheidet die Ansicht (C2.3 bis C2.5).
    ///
    /// Die Metadaten fahren mit, damit die Ansicht bei jedem dieser
    /// Rueckfaelle auf sie zurueckfallen kann, ohne ein zweites Mal zu lesen
    /// (C2.6). Anders als bei [`Inhalt::Bild`] sind sie kein `Option`: ein
    /// PDF kommt allein vom Dateiweg, und die Zwischenablage aus C10 liefert
    /// keines.
    Pdf {
        /// Die Bytes der PDF-Datei.
        ///
        /// **Geteilt und nicht kopiert**, aus demselben Grund wie bei
        /// [`Inhalt::Bild`]: die Ansicht klont den [`Inhalt`] des aktiven
        /// Tabs bei jedem Neuzeichnen, und `Arc` macht den Klon zu einem
        /// Zaehlerschritt.
        daten: Arc<Vec<u8>>,
        /// Die Metadaten der Datei, fuer den Rueckfall in der Ansicht.
        metadaten: Metadaten,
    },
    /// Die Metadaten: alles, was weder Text noch Bild ist, auch Ordner (C6).
    ///
    /// **Seit der Runde 19 fahren die Zaehlzeilen des eingebauten
    /// Default-Profils mit**, und die leere Folge heisst „keine Zaehlzeilen".
    /// Ein Ordner ohne Profiltreffer bekommt die drei Zeilen des
    /// [`defaultprofil`](fn@krk_core::leseprofil::defaultprofil), eine Datei
    /// und eine Verknuepfung bekommen keine (C1.6, C1.7). Ein eigener Wert
    /// von [`Inhalt`] dafuer waere der teurere Weg und der schlechtere: jede
    /// vollstaendige Fallunterscheidung ueber `Inhalt` — die Nummernspalte,
    /// die Einfaerbung, die Anzeige — muesste eine Frage beantworten, deren
    /// Antwort ausnahmslos „wie bei den Metadaten" lautet. Der Unterschied
    /// besteht an genau einer Stelle, beim Bauen des Textes in der Ansicht,
    /// und dort steht er als Zweiteilung ueber die leere und die nicht leere
    /// Folge.
    Metadaten {
        /// Die sechs Angaben aus C6.
        metadaten: Metadaten,
        /// Die drei Zeilen des eingebauten Default-Profils, oder keine.
        zaehlzeilen: Vec<Zusammenfassungszeile>,
        /// Fuer eine Datei, die nur in der Cloud liegt, was die Vorschau mit
        /// ihr tut oder warum sie sie nicht zeigt; sonst `None`. Siehe den
        /// Modulkopf unter „Eine Datei, die nur in der Cloud liegt“.
        cloud: Option<Cloudhinweis>,
    },
    /// Die Zeilen eines Leseprofils fuer einen **erkannten** Ordner (C4 der
    /// Runde 16).
    ///
    /// **Er ersetzt die Metadaten und tritt nicht neben sie.** Ein Ordner, den
    /// ein Profil aus `readers.toml` an seinem Pfad oder an einer
    /// Kennzeichendatei darin erkennt, zeigt statt Name, Pfad, Groesse,
    /// Aenderungsdatum, Rechten und Typ die Zeilen seines Profils. Ohne
    /// Treffer bleibt es bei [`Inhalt::Metadaten`] mit allen sechs Angaben
    /// (C2.5), und eine **Datei** erreicht diesen Wert nie (C2.6).
    ///
    /// **Die Kopfzeile aus Festlegung A6 steckt in ihm** und nicht daneben:
    /// [`Zusammenfassung::name`](krk_core::leseprofil::Zusammenfassung::name)
    /// und [`Zusammenfassung::pfad`](krk_core::leseprofil::Zusammenfassung::pfad)
    /// sind die eine Auskunft der Metadatenanzeige, die die Ersetzung
    /// ueberlebt. Deshalb faehrt hier kein [`Metadaten`] als Rueckfall mit, wie
    /// es [`Inhalt::Bild`] tut: es gibt keinen zweiten Weg, auf den die Ansicht
    /// zurueckfallen koennte, und die eine Angabe, die sie braucht, hat sie.
    ///
    /// Der Wert wandert **strukturiert** bis in die Ansicht und wird erst dort
    /// zu Text; der Grund steht an seinem Typ im Kern.
    Zusammenfassung(krk_core::leseprofil::Zusammenfassung),
    /// Die Bildfolge eines erkannten Ordners: seine Fotos in der Reihenfolge
    /// der Folge, und was an der Stelle steht, die der Nutzer ansieht.
    ///
    /// **In einem `Box`**, aus demselben Grund wie [`Inhalt::Markdown`]. Die
    /// schweren Teile, Verzeichnis und geordnete Gruppen, liegen darin noch
    /// einmal unter `Arc`, damit der Klon beim Neuzeichnen keine Fotoliste
    /// kopiert.
    Bildfolge(Box<Folgeanzeige>),
    /// Ein Satz an den Nutzer: die leere Zwischenablage, ein Lesefehler.
    Hinweis(String),
}

/// Was die Metadaten einer Datei, die nur in der Cloud liegt (`SF_DATALESS`),
/// ueber ihr Laden sagen.
///
/// Die Ansicht macht daraus eine Zeile unter den sechs Angaben; die Zahlen
/// reisen als Bytes und werden erst dort formatiert, wie die Groesse der
/// Metadaten selbst.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cloudhinweis {
    /// Die Vorschau laedt die Datei: die Auswahl ruht noch nicht lange
    /// genug, der Ladeplatz ist belegt, oder der Download laeuft. Eine
    /// vorlaeufige Meldung; die endgueltige ersetzt sie.
    Laedt,
    /// Die Datei ist groesser als die Grenze ihrer Leseart und wird nicht
    /// geladen; `grenze` in Bytes ([`TEXTGRENZE`] oder [`BILDGRENZE`]).
    ZuGross {
        /// Die Grenze der Leseart in Bytes.
        grenze: u64,
    },
    /// Das Laden ist gescheitert: der Provider hat die Datei nicht
    /// geliefert, oder sie liess sich danach nicht lesen.
    NichtGeladen,
}

/// Was eine Bildfolge zeigt: die erhobenen Gruppen, die davon schon
/// geordneten, die Stelle und das Bild dort.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Folgeanzeige {
    /// Die erhobenen Gruppen, noch ungeordnet.
    verzeichnis: Arc<Bildverzeichnis>,
    /// Je Gruppe ihre geordneten Fotos, sobald die Nachlieferung sie gebracht
    /// hat; `None` heisst „wird noch vorbereitet".
    gruppen: Vec<Option<Arc<Vec<Foto>>>>,
    /// Die Stelle in der ganzen Folge, von null gezaehlt.
    stelle: usize,
    /// Was an der Stelle steht: der Hinweis, solange das Foto nicht geladen
    /// ist, danach [`Inhalt::Bild`] oder, ueber [`BILDGRENZE`] oder
    /// unlesbar, [`Inhalt::Metadaten`].
    bild: Inhalt,
}

impl Folgeanzeige {
    /// Eine Folge auf ihrer ersten Stelle, ohne geordnete Gruppe.
    pub(crate) fn neu(verzeichnis: Bildverzeichnis) -> Self {
        let hinweis = vorbereitungshinweis(verzeichnis.gesamt());
        Self {
            gruppen: vec![None; verzeichnis.gruppen().len()],
            verzeichnis: Arc::new(verzeichnis),
            stelle: 0,
            bild: Inhalt::Hinweis(hinweis),
        }
    }

    /// Was an der Stelle steht; siehe das Feld.
    #[must_use]
    pub fn bild(&self) -> &Inhalt {
        &self.bild
    }

    /// Die Stelle von eins gezaehlt, die Zahl der Fotos und an welchen
    /// Grenzen die Folge gekuerzt ist: die drei Angaben des Zaehlers in der
    /// Statuszeile.
    #[must_use]
    pub fn stand(&self) -> (usize, usize, Kuerzung) {
        (
            self.stelle + 1,
            self.verzeichnis.gesamt(),
            self.verzeichnis.kuerzung(),
        )
    }

    /// Das Foto an der Stelle, sobald seine Gruppe geordnet ist.
    #[must_use]
    pub fn foto(&self) -> Option<&Foto> {
        let (gruppe, index) = self.verzeichnis.ort_der_stelle(self.stelle)?;
        self.gruppen.get(gruppe)?.as_ref()?.get(index)
    }

    /// Versetzt die Stelle um eins; am Anfang und am Ende nichts (C3.3 des
    /// Spec der Bildfolge). Liefert, ob sie sich bewegt hat.
    ///
    /// Die Stelle wandert auch in eine noch nicht geordnete Gruppe; dort steht
    /// der Hinweis, bis die Gruppe eintrifft (Entscheidung 15 des Plans). Liegt
    /// sie in einer geordneten, bleibt das bisherige Bild stehen, bis das neue
    /// geladen ist.
    fn stelle_versetzen(&mut self, richtung: Blaetterrichtung) -> bool {
        let neu = match richtung {
            Blaetterrichtung::Vor => self.stelle + 1,
            Blaetterrichtung::Zurueck => match self.stelle.checked_sub(1) {
                Some(neu) => neu,
                None => return false,
            },
        };
        if neu >= self.verzeichnis.gesamt() {
            return false;
        }
        self.stelle = neu;
        if self.foto().is_none() {
            self.bild = Inhalt::Hinweis(vorbereitungshinweis(self.verzeichnis.gesamt()));
        }
        true
    }

    /// Nimmt eine geordnete Gruppe auf. Liefert, ob sie die Stelle traegt,
    /// also ob die Anzeige jetzt ein Foto laden kann.
    fn gruppe_aufnehmen(&mut self, meldung: Gruppenmeldung) -> bool {
        let Some(platz) = self.gruppen.get_mut(meldung.index) else {
            return false;
        };
        *platz = Some(Arc::new(meldung.fotos));
        self.verzeichnis
            .ort_der_stelle(self.stelle)
            .is_some_and(|(gruppe, _)| gruppe == meldung.index)
    }
}

/// In welche Richtung eine Bildfolge blaettert (C3 des Spec der Bildfolge).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Blaetterrichtung {
    /// Zum naechsten Foto, `cmd+down`.
    Vor,
    /// Zum vorigen Foto, `cmd+up`.
    Zurueck,
}

/// Der Satz, der dasteht, solange das Foto an der Stelle nicht geladen ist
/// (C5.3 des Spec der Bildfolge). Die Zahl geht durch dasselbe Zahlenformat
/// wie der Zaehler der Statuszeile.
fn vorbereitungshinweis(gesamt: usize) -> String {
    anzahl(
        Zahlwort::BildfolgeVorbereitet,
        u64::try_from(gesamt).unwrap_or(u64::MAX),
        &[],
    )
}

/// Eine geordnete Gruppe, wie der Faden sie nachliefert.
#[derive(Debug)]
struct Gruppenmeldung {
    /// Welche Gruppe des Verzeichnisses.
    index: usize,
    /// Ihr Beitrag zur Folge, geordnet.
    fotos: Vec<Foto>,
}

/// Die Marke, an der der Faden einer Bildfolge sein Aufhoeren abliest.
///
/// **Faellt sie, ist die Marke gesetzt**: wer den Vorgang oder den Betrieb
/// einer Folge fallen laesst, bricht das Lesen der Aufnahmedaten ab, ohne
/// dass eine Stelle daran denken muesste (C5.4).
#[derive(Debug)]
struct Abbruchmarke(Arc<AtomicBool>);

impl Drop for Abbruchmarke {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

/// Der Betrieb einer stehenden Bildfolge in einem Tab: was noch nachkommt und
/// welches Foto gerade geladen wird.
///
/// **Ein eigenes Feld neben dem [`Ladevorgang`] des Tabs** (Entscheidung 10
/// des Plans), damit [`Vorschaumodell::laedt_noch`] weiter allein nach dem
/// ersten Inhalt fragt.
#[derive(Debug)]
struct Folgebetrieb {
    /// Die noch ausstehenden Gruppen; `None`, sobald der Faden fertig ist.
    nachlieferung: Option<Receiver<Gruppenmeldung>>,
    /// Die Marke des Fadens; faellt mit dem Betrieb.
    _abbruch: Option<Abbruchmarke>,
    /// Das Laden des Fotos an der Stelle, falls eines laeuft.
    bildvorgang: Option<Ladevorgang>,
    /// Die Tafel des Auftrags, fuer das Laden der Fotos.
    tafel: Tafel,
}

/// Was der Arbeitsfaden fuer einen Tab geladen hat.
#[derive(Debug)]
struct Geladen {
    inhalt: Inhalt,
    /// Bei einer Bildfolge der Kanal, ueber den ihre Gruppen nachkommen.
    nachlieferung: Option<Receiver<Gruppenmeldung>>,
    /// Bei einem Eintrag in einem Archiv der Name, nach dem der Tab ihn
    /// darstellt, wenn es nicht der Name des Eintrags ist: fuer eine Sicht
    /// einer SQLite-Datenbank `<name>.sql`, damit die Einfaerbung SQL
    /// erkennt ([`archiveintrag_laden`]). Sonst `None`.
    archivname: Option<PathBuf>,
    /// Ob der Tab sich die [`Archivquelle`] des Vorgangs merken darf, sodass
    /// dieselbe Auswahl im unveraenderten Archiv nicht neu laedt. Falsch
    /// allein nach einem voruebergehenden Lesefehler an einem Archiveintrag
    /// ([`voruebergehend`]); jede andere Lieferung, auch die Angaben nach
    /// einem bleibenden Fehler, darf.
    merkbar: bool,
    /// Ob eine endgueltige Meldung folgt: wahr allein fuer die Metadaten mit
    /// [`Cloudhinweis::Laedt`], die der Faden fuer eine Datei, die nur in der
    /// Cloud liegt, vor dem Laden schickt. Der Tab zeigt sie und behaelt
    /// seinen [`Ladevorgang`] samt Abbruchmarke ([`Vorschaumodell::einziehen`]).
    vorlaeufig: bool,
}

/// Was das Lesen eines Archiveintrags fuer den Tab ergibt
/// ([`archiveintrag_laden`]).
#[derive(Debug)]
struct Eintragsergebnis {
    inhalt: Inhalt,
    /// Der Darstellungsname, falls er nicht der des Eintrags ist
    /// ([`Geladen::archivname`]).
    archivname: Option<PathBuf>,
    /// Ob das Ergebnis gemerkt werden darf ([`Geladen::merkbar`]).
    merkbar: bool,
}

impl Eintragsergebnis {
    /// Ein fertiger Text statt des Inhalts, die Angaben aus dem Eintrag oder
    /// der [`geheimnishinweis`]; `merkbar` sagt, ob der Grund bleibt.
    fn ersatz(ersatz: String, merkbar: bool) -> Self {
        Eintragsergebnis {
            inhalt: Inhalt::Hinweis(ersatz),
            archivname: None,
            merkbar,
        }
    }
}

/// Ein Eintrag in einem Archiv zusammen mit der Kennung des Archivs, deren
/// Verzeichnis beim Auftrag im Zugang stand (Issue
/// `261024-2113-die-vorschau-einer-wal-tabelle-loest-ueber-die-shm-ihre-eigene-auffrischung-aus.md`).
///
/// **Gleich heisst: derselbe Eintrag im unveraenderten Archiv**, und dann
/// laedt [`Vorschaumodell::archiv_anzeigen`] nicht neu. Die Kennung kommt
/// aus `Archivzugang::gespeichertes`, also ohne Systemaufruf; sie ist die,
/// unter der das Dateifenster den Ordner zuletzt gelesen hat. Aendert ein
/// anderes Programm die Hauptdatei oder, bei einer SQLite-Datenbank, ihr
/// `-wal`, liest die Auffrischung des Tabs ein neues Verzeichnis mit neuer
/// Kennung, und die naechste Meldung der Auswahl laedt neu. Eine Aenderung
/// allein an `-shm` steht nicht in der Kennung und laedt nicht neu; genau
/// die setzt jedes Lesen ueber `mode=ro` selbst.
///
/// **Nach einem voruebergehenden Lesefehler merkt sich der Tab die Quelle
/// nicht** ([`Geladen::merkbar`]), und die naechste Meldung derselben Auswahl
/// laedt neu, auch bei gleicher Kennung; nach einem bleibenden Grund steht
/// die Angabe bis zum Auswahlwechsel oder bis zur naechsten Kennung.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Archivquelle {
    ort: Archivort,
    kennung: Dateikennung,
}

impl Archivquelle {
    /// Die Quelle des Eintrags `ort` im Stand, den sein Zugang gerade haelt,
    /// oder `None`, wenn der Zugang noch kein Verzeichnis gelesen hat; dann
    /// gleicht sie keiner, und es wird geladen. Stellt keinen Systemaufruf.
    fn von(ort: &Archivort) -> Option<Self> {
        let kennung = ort.zugang.gespeichertes()?.kennung();
        Some(Archivquelle {
            ort: ort.clone(),
            kennung,
        })
    }
}

/// Ein laufendes Laden einer Vorschaudatei.
///
/// Faellt der Vorgang, faellt sein Empfaenger, und das `send` des Fadens
/// scheitert still; siehe den Modulkopf.
#[derive(Debug)]
pub struct Ladevorgang {
    empfaenger: Receiver<Geladen>,
    /// Welche Datei geladen wird. Beim Eintreffen der Meldung wird sie zum
    /// angezeigten Pfad des Tabs; bei einer Datei in einem Archiv ist es ihr
    /// Name und wird zum [`Vorschautab::archivname`].
    pfad: PathBuf,
    /// Ob der Vorgang eine Datei in einem Archiv liest
    /// ([`Ladevorgang::archiv_starten`]). Dann ist [`Self::pfad`] kein Pfad
    /// auf der Platte, und kein lokaler Weg darf ihn lesen, teilen oder neu
    /// laden.
    im_archiv: bool,
    /// Welcher Archiveintrag in welchem Stand des Archivs geladen wird, falls
    /// der Stand beim Auftrag bekannt war ([`Archivquelle`]); bei einer
    /// Datei auf der Platte immer `None`. Beim Eintreffen der Meldung wird
    /// sie zur [`Vorschautab::archivquelle`].
    archivquelle: Option<Archivquelle>,
    /// Die Marke des Fadens. Kommt eine Bildfolge, wandert sie in den
    /// [`Folgebetrieb`]; sonst faellt sie mit dem Vorgang.
    abbruch: Option<Abbruchmarke>,
    /// Die Tafel des Auftrags, die eine Bildfolge fuer ihre Fotos mitnimmt.
    tafel: Tafel,
}

impl Ladevorgang {
    /// Startet den Arbeitsfaden fuer den genannten Pfad.
    ///
    /// Die Tafel faehrt mit, weil das Rendern von Markdown auf diesem Faden
    /// laeuft und die Farbe eines Verweises aus ihr kommt; siehe [`laden`].
    ///
    /// **Die Profile fahren als `Arc` mit und nicht als Kopie**, aus demselben
    /// Grund, aus dem [`Inhalt::Bild`] seine Bytes teilt: der Satz wird bei
    /// jeder Auswahl an einen neuen Faden gereicht, er traegt je Profil einen
    /// uebersetzten regulaeren Ausdruck, und ein Klon legte jedes Mal eine
    /// zweite Fassung aller Profile an. `Arc` macht denselben Klon zu einem
    /// Zaehlerschritt. Er und nicht `Rc`, weil der Wert diesen Faden erreicht.
    ///
    /// **Der Datumsleser faehrt als Funktionszeiger mit**: im Betrieb ist es
    /// [`krk_core::bild::aufnahmedatum()`], eine Probe reicht einen eigenen
    /// herein ([`Vorschaumodell::datumsleser`]).
    ///
    /// **Die [`Cloudregel`] faehrt als Abschrift mit**, ihr Ladeplatz als
    /// geteilter `Arc`: jeder Faden, den das Modell startet, wartet auf
    /// denselben einen Platz. Die Abbruchmarke des Vorgangs ist dabei die
    /// Frage `weiter` des Fadens, an der Wartezeit, am Platz und an jedem
    /// Lesestueck.
    fn starten(
        pfad: PathBuf,
        tafel: Tafel,
        profile: Arc<Profile>,
        datumsleser: Datumsleserfunktion,
        cloud: Cloudregel,
    ) -> Self {
        // Tiefe 1 genuegt: der Faden schickt hoechstens eine vorlaeufige und
        // eine endgueltige Meldung, die zweite wartet, bis der Takt der
        // Ansicht die erste abgeholt hat, und was eine Bildfolge nachliefert,
        // geht ueber ihren eigenen Kanal.
        let (sender, empfaenger) = sync_channel(1);
        let marke = Arc::new(AtomicBool::new(false));
        let fuer_faden = pfad.clone();
        let marke_im_faden = Arc::clone(&marke);
        let ergebnis = thread::Builder::new()
            .name("krk-vorschau".to_owned())
            .spawn(move || {
                let weiter = || !marke_im_faden.load(Ordering::Relaxed);
                let vorlaeufig = |inhalt| {
                    // Ein gescheitertes `send` heisst, dass niemand mehr
                    // zuhoert; das Laden danach fragt die Marke und endet.
                    let _ = SyncSender::send(
                        &sender,
                        Geladen {
                            inhalt,
                            nachlieferung: None,
                            archivname: None,
                            merkbar: true,
                            vorlaeufig: true,
                        },
                    );
                };
                let umstand = Ladeumstand {
                    regel: &cloud,
                    weiter: &weiter,
                    vorlaeufig: &vorlaeufig,
                };
                // Ohne Inhalt hat ein Auswahlwechsel das Laden verworfen, und
                // es gibt nichts zu melden.
                let Some(inhalt) = laden(&fuer_faden, tafel, &profile, &umstand) else {
                    return;
                };
                let verzeichnis = match &inhalt {
                    Inhalt::Bildfolge(folge) => Some(Arc::clone(&folge.verzeichnis)),
                    Inhalt::Leer
                    | Inhalt::Text(_)
                    | Inhalt::Trenntext(_)
                    | Inhalt::Markdown(_)
                    | Inhalt::Bild { .. }
                    | Inhalt::Pdf { .. }
                    | Inhalt::Metadaten { .. }
                    | Inhalt::Zusammenfassung(_)
                    | Inhalt::Hinweis(_) => None,
                };
                let Some(verzeichnis) = verzeichnis else {
                    let _ = SyncSender::send(
                        &sender,
                        Geladen {
                            inhalt,
                            nachlieferung: None,
                            archivname: None,
                            merkbar: true,
                            vorlaeufig: false,
                        },
                    );
                    return;
                };
                let (nachsender, nachempfaenger) = channel();
                let gesendet = SyncSender::send(
                    &sender,
                    Geladen {
                        inhalt,
                        nachlieferung: Some(nachempfaenger),
                        archivname: None,
                        merkbar: true,
                        vorlaeufig: false,
                    },
                );
                if gesendet.is_ok() {
                    nachliefern(&verzeichnis, &nachsender, datumsleser, &marke_im_faden);
                }
            });
        if let Err(fehler) = ergebnis {
            // Ohne Faden kommt nie eine Meldung; der Kanal ist zu diesem
            // Zeitpunkt schon wieder ohne Sender, und `einziehen` raeumt den
            // Vorgang beim naechsten Takt ab. Der Hinweis hier ist die
            // einzige Spur, die der Fall hinterlaesst.
            eprintln!("krk: der Vorschau-Arbeitsfaden liess sich nicht starten: {fehler}");
        }
        Self {
            empfaenger,
            pfad,
            im_archiv: false,
            archivquelle: None,
            abbruch: Some(Abbruchmarke(marke)),
            tafel,
        }
    }

    /// Startet den Arbeitsfaden, der den Anfang einer Datei in einem Archiv
    /// liest ([`archiveintrag_laden`]).
    ///
    /// **Ein Faden mit dem Pfand [`Fernfaden`]**, den allein
    /// [`krk_core::fern::faden()`] startet: jeder Zugriff auf eine Archivdatei
    /// verlangt es (E9 des Plans der Archive), und so erreicht keiner davon
    /// den Hauptfaden. Die Marke des Vorgangs ist zugleich das
    /// Abbruchkennzeichen des [`Archivleser`]s: waehlt der Nutzer weiter,
    /// faellt der Vorgang, und das Lesen des Verzeichnisses und das Vorspulen
    /// in einem tar-Strom hoeren auf.
    ///
    /// `ersatz` ist der fertige Text der Angaben, der erscheint, wenn der
    /// Eintrag nicht herauskommt (verschluesselt, unbekanntes Verfahren), zu
    /// gross ist oder nichts Lesbares enthaelt.
    fn archiv_starten(eintrag: &Archivangaben, ersatz: String, tafel: Tafel) -> Self {
        let (sender, empfaenger) = sync_channel(1);
        let marke = Arc::new(AtomicBool::new(false));
        let marke_im_faden = Arc::clone(&marke);
        let ort = eintrag.ort.clone();
        let ergebnis = krk_core::fern::faden("krk-vorschau".to_owned(), move |pfand| {
            let ergebnis = archiveintrag_laden(pfand, &ort, tafel, ersatz, marke_im_faden);
            let _ = SyncSender::send(
                &sender,
                Geladen {
                    inhalt: ergebnis.inhalt,
                    nachlieferung: None,
                    archivname: ergebnis.archivname,
                    merkbar: ergebnis.merkbar,
                    vorlaeufig: false,
                },
            );
        });
        if let Err(fehler) = ergebnis {
            // Dieselbe Spur und derselbe Grund wie in `starten`.
            eprintln!("krk: der Vorschau-Arbeitsfaden liess sich nicht starten: {fehler}");
        }
        Self {
            empfaenger,
            pfad: PathBuf::from(&eintrag.angaben.name),
            im_archiv: true,
            archivquelle: Archivquelle::von(&eintrag.ort),
            abbruch: Some(Abbruchmarke(marke)),
            tafel,
        }
    }
}

/// Wie der Faden an ein Aufnahmedatum kommt: ein Funktionszeiger, der den
/// Faden erreicht und keinen Wert des Rufers leiht.
type Datumsleserfunktion = fn(&Path) -> Option<Aufnahmezeit>;

/// Ob eine Datei nur in der Cloud liegt, gefragt am Pfad und an seinem
/// `lstat(2)`. Im Betrieb [`ist_platzhalter_im_betrieb`], das allein die
/// Angaben liest; eine Probe reicht eine Frage herein, die am Namen
/// entscheidet, weil sich `SF_DATALESS` ohne File-Provider-Domaene nicht
/// setzen laesst.
type Platzhalterfrage = fn(&Path, &std::fs::Metadata) -> bool;

/// Die Platzhalterfrage des Betriebs: das Kennzeichen `SF_DATALESS` in den
/// Angaben, gedeutet von [`krk_core::verzeichnis::ist_platzhalter`]. Der Pfad
/// geht nicht ein.
fn ist_platzhalter_im_betrieb(_pfad: &Path, angaben: &std::fs::Metadata) -> bool {
    krk_core::verzeichnis::ist_platzhalter(angaben)
}

/// Wie die Vorschau eine Datei laedt, die nur in der Cloud liegt: der eine
/// geteilte Ladeplatz, die Ruhezeit davor und die Frage, ob eine Datei ein
/// Platzhalter ist.
///
/// Das Modell haelt einen Wert davon ([`Vorschaumodell::cloud`]) und reicht
/// je Auftrag eine Abschrift an den Faden; die Abschrift teilt den Platz.
/// Im Betrieb [`Cloudregel::betrieb`], eine Probe setzt eine eigene, wie den
/// Datumsleser.
#[derive(Debug, Clone)]
struct Cloudregel {
    /// Der eine Platz, den ein Download der Vorschau belegt.
    ladeplatz: Arc<Ladeplatz>,
    /// Wie lange die Auswahl ruhen muss, bevor geladen wird.
    wartezeit: Duration,
    /// Ob eine Datei ein Platzhalter ist.
    ist_platzhalter: Platzhalterfrage,
}

impl Cloudregel {
    /// Die Regel des Betriebs: ein neuer Platz, [`CLOUDVERZOEGERUNG`] und das
    /// Kennzeichen am `lstat(2)`.
    fn betrieb() -> Self {
        Self {
            ladeplatz: Arc::new(Ladeplatz::neu()),
            wartezeit: CLOUDVERZOEGERUNG,
            ist_platzhalter: ist_platzhalter_im_betrieb,
        }
    }
}

/// Was [`laden`] neben dem Pfad vom Faden bekommt: die [`Cloudregel`], die
/// Frage `weiter` an der Abbruchmarke und den Weg fuer die vorlaeufige
/// Meldung.
struct Ladeumstand<'a> {
    regel: &'a Cloudregel,
    /// Ob niemand abgebrochen hat; nein heisst, die Auswahl ist weiter.
    weiter: &'a dyn Fn() -> bool,
    /// Schickt die vorlaeufige Meldung an den Tab ([`Geladen::vorlaeufig`]).
    vorlaeufig: &'a dyn Fn(Inhalt),
}

/// Ordnet die Gruppen einer Bildfolge der Reihe nach und schickt jede,
/// sobald sie geordnet ist.
///
/// **Der eine Rufer von `gruppe_ordnen` im ausgelieferten Programm**, und er
/// laeuft allein auf dem Faden, den [`Ladevorgang::starten`] fuer den
/// ausgewaehlten Ordner startet. Vor jeder Gruppe und, in `gruppe_ordnen`,
/// vor jedem Foto fragt er die Marke; ein gescheitertes `send` heisst, dass
/// niemand mehr zuhoert, und beendet ihn ebenso.
fn nachliefern(
    verzeichnis: &Bildverzeichnis,
    sender: &Sender<Gruppenmeldung>,
    datumsleser: Datumsleserfunktion,
    marke: &AtomicBool,
) {
    let weiter = || !marke.load(Ordering::Relaxed);
    for index in 0..verzeichnis.gruppen().len() {
        if !weiter() {
            return;
        }
        let Some(fotos) = verzeichnis.gruppe_ordnen(index, &datumsleser, &weiter) else {
            return;
        };
        if sender.send(Gruppenmeldung { index, fotos }).is_err() {
            return;
        }
    }
}

/// Ein Tab des Vorschaufensters.
#[derive(Debug)]
struct Vorschautab {
    /// Die Beschriftung in der Tableiste.
    titel: String,
    /// Was der Tab zeigt.
    inhalt: Inhalt,
    /// Welche Datei [`Vorschautab::inhalt`] zeigt; `None` fuer alles, was
    /// keine Datei ist, etwa die Zwischenablage oder den leeren Tab.
    ///
    /// Der Pfad wechselt erst, wenn der Arbeitsfaden geliefert hat — genau
    /// wie der Inhalt. Waehrend eines Ladens sagt er also weiterhin, was auf
    /// dem Schirm steht, und die Endbedingung von L7 fragt genau das.
    ///
    /// **Eine Datei in einem Archiv hat hier keinen Pfad**, denn sie liegt
    /// nicht auf der Platte: Teilen, „Ordner der angezeigten Datei zeigen“
    /// und das Neuladen fragen dieses Feld und faenden sonst einen Pfad, den
    /// es nicht gibt. Ihr Name steht in [`Vorschautab::archivname`].
    pfad: Option<PathBuf>,
    /// Der Name der Datei in einem Archiv, deren Anfang der Tab zeigt; allein
    /// fuer die Frage, wie ihr Text dargestellt wird (Endung), und fuer die
    /// Nummernspalte ([`Vorschaumodell::darstellungspfad`]).
    archivname: Option<PathBuf>,
    /// Welcher Archiveintrag in welchem Stand des Archivs den
    /// [`Vorschautab::inhalt`] geliefert hat ([`Archivquelle`]); `None` fuer
    /// alles andere und fuer einen Eintrag, dessen Stand beim Auftrag nicht
    /// bekannt war. Wechselt wie der Pfad erst mit der Lieferung.
    archivquelle: Option<Archivquelle>,
    /// Das laufende Laden, falls eines laeuft.
    ladevorgang: Option<Ladevorgang>,
    /// Der Betrieb einer stehenden Bildfolge, falls der Tab eine zeigt und
    /// noch etwas nachkommen kann.
    folge: Option<Folgebetrieb>,
}

impl Vorschautab {
    fn leer() -> Self {
        Self {
            titel: text(Text::VorschautabLeer).to_owned(),
            inhalt: Inhalt::Leer,
            pfad: None,
            archivname: None,
            archivquelle: None,
            ladevorgang: None,
            folge: None,
        }
    }

    /// Ob der Tab fuer genau diesen Pfad eine Bildfolge zeigt und nichts
    /// anderes laedt (Entscheidung 8 des Plans).
    fn zeigt_folge_von(&self, pfad: &Path) -> bool {
        self.ladevorgang.is_none()
            && self.pfad.as_deref() == Some(pfad)
            && matches!(self.inhalt, Inhalt::Bildfolge(_))
    }

    /// Ob der Tab den Eintrag `quelle` im selben Stand des Archivs zeigt oder
    /// gerade laedt ([`Archivquelle`]). Ein laufender Auftrag geht vor: er
    /// ersetzt, was steht.
    fn zeigt_archiveintrag(&self, quelle: &Archivquelle) -> bool {
        match self.ladevorgang.as_ref() {
            Some(vorgang) => vorgang.archivquelle.as_ref() == Some(quelle),
            None => self.archivquelle.as_ref() == Some(quelle),
        }
    }

    /// Holt ab, was die Bildfolge des Tabs nachliefert, und startet das
    /// Laden des Fotos an der Stelle, sobald seine Gruppe da ist.
    ///
    /// Liefert, ob sich die Anzeige geaendert hat.
    fn folge_nachziehen(&mut self, datumsleser: Datumsleserfunktion, cloud: &Cloudregel) -> bool {
        let (Some(betrieb), Inhalt::Bildfolge(anzeige)) = (self.folge.as_mut(), &mut self.inhalt)
        else {
            return false;
        };
        let mut geaendert = false;
        let mut foto_laden = false;
        if let Some(empfaenger) = betrieb.nachlieferung.as_ref() {
            loop {
                match empfaenger.try_recv() {
                    Ok(meldung) => {
                        foto_laden |= anzeige.gruppe_aufnehmen(meldung);
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        betrieb.nachlieferung = None;
                        break;
                    }
                }
            }
        }
        if let Some(vorgang) = betrieb.bildvorgang.as_ref() {
            match vorgang.empfaenger.try_recv() {
                Ok(geladen) => {
                    if anzeige
                        .foto()
                        .is_some_and(|foto| foto.pfad() == vorgang.pfad)
                    {
                        anzeige.bild = geladen.inhalt;
                        geaendert = true;
                    }
                    // Nach einer vorlaeufigen Meldung laedt das Foto, das nur
                    // in der Cloud liegt, weiter, und der Vorgang bleibt
                    // samt seiner Marke stehen.
                    if !geladen.vorlaeufig {
                        betrieb.bildvorgang = None;
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    betrieb.bildvorgang = None;
                }
            }
        }
        if foto_laden && let Some(foto) = anzeige.foto() {
            betrieb.bildvorgang = Some(Ladevorgang::starten(
                foto.pfad().to_path_buf(),
                betrieb.tafel,
                Arc::default(),
                datumsleser,
                cloud.clone(),
            ));
        }
        geaendert
    }

    /// Blaettert die Bildfolge des Tabs und startet das Laden des Fotos an der
    /// neuen Stelle, wenn seine Gruppe geordnet ist. Liefert, ob sich die
    /// Stelle bewegt hat.
    fn blaettern(
        &mut self,
        richtung: Blaetterrichtung,
        datumsleser: Datumsleserfunktion,
        cloud: &Cloudregel,
    ) -> bool {
        let (Some(betrieb), Inhalt::Bildfolge(anzeige)) = (self.folge.as_mut(), &mut self.inhalt)
        else {
            return false;
        };
        if !anzeige.stelle_versetzen(richtung) {
            return false;
        }
        betrieb.bildvorgang = anzeige.foto().map(|foto| {
            Ladevorgang::starten(
                foto.pfad().to_path_buf(),
                betrieb.tafel,
                Arc::default(),
                datumsleser,
                cloud.clone(),
            )
        });
        true
    }

    /// Ob an der Bildfolge des Tabs noch etwas aussteht.
    fn folge_wartet(&self) -> bool {
        self.folge
            .as_ref()
            .is_some_and(|betrieb| betrieb.nachlieferung.is_some() || betrieb.bildvorgang.is_some())
    }
}

/// Was die Trefferfrage von [`Vorschaumodell::neu_laden_wo`] an einem Tab
/// sieht.
#[derive(Debug)]
pub struct Tabstand<'a> {
    /// Die Datei, die der Tab gerade laedt, sonst die, die er zeigt.
    pub pfad: &'a Path,
    inhalt: &'a Inhalt,
    laedt: bool,
}

impl Tabstand<'_> {
    /// Ob dieser Tab unter einem anderen Profilsatz etwas anderes zeigen
    /// koennte.
    ///
    /// `laden` liest den Satz allein im Zweig fuer alles, was keine Datei ist,
    /// und dieser Zweig liefert eine [`Inhalt::Zusammenfassung`] oder
    /// [`Inhalt::Metadaten`] eines Ordners oder einer Verknuepfung; eine
    /// Verknuepfung auf einen Ordner kann unter einem anderen Satz erkannt
    /// werden. Metadaten einer **Datei** entstehen allein im Dateizweig als
    /// Rueckfall und haengen nicht daran.
    ///
    /// **Ein laufender Auftrag haengt immer daran.** Er haelt keinen Verweis
    /// auf seinen Satz, und das braucht er nicht: wer einen neuen Satz
    /// uebernimmt, setzt ihn vor dieser Frage, also traegt jeder Auftrag, der
    /// dann laeuft, den alten, auch einer, dessen Ergebnis schon im Kanal
    /// wartet.
    #[must_use]
    pub fn haengt_an_den_profilen(&self) -> bool {
        if self.laedt {
            return true;
        }
        match self.inhalt {
            // Die Bildfolge steht allein, weil ein Profil sie nennt.
            Inhalt::Zusammenfassung(_) | Inhalt::Bildfolge(_) => true,
            Inhalt::Metadaten { metadaten, .. } => metadaten.typ != Typ::Datei,
            Inhalt::Leer
            | Inhalt::Text(_)
            | Inhalt::Trenntext(_)
            | Inhalt::Markdown(_)
            | Inhalt::Bild { .. }
            | Inhalt::Pdf { .. }
            | Inhalt::Hinweis(_) => false,
        }
    }
}

/// Die Tabs des Vorschaufensters (C6).
///
/// Dieselben Regeln wie die [`Tabliste`](crate::tabs::Tabliste) eines
/// Dateifensters: nie weniger als ein Tab, ein neuer oeffnet hinter dem
/// aktiven, der naechste und der vorige laufen um.
#[derive(Debug)]
pub struct Vorschaumodell {
    tabs: Vec<Vorschautab>,
    aktiv: usize,
    /// Wie eine Bildfolge an ihre Aufnahmedaten kommt. Im Betrieb
    /// [`krk_core::bild::aufnahmedatum()`]; eine Probe setzt einen eigenen.
    datumsleser: Datumsleserfunktion,
    /// Wie eine Datei geladen wird, die nur in der Cloud liegt: der eine
    /// Ladeplatz, die Ruhezeit und die Platzhalterfrage. Im Betrieb
    /// [`Cloudregel::betrieb`]; eine Probe setzt eine eigene.
    cloud: Cloudregel,
}

impl Default for Vorschaumodell {
    fn default() -> Self {
        Self::neu()
    }
}

impl Vorschaumodell {
    /// Ein Vorschaufenster mit einem leeren Tab.
    #[must_use]
    pub fn neu() -> Self {
        Self {
            tabs: vec![Vorschautab::leer()],
            aktiv: 0,
            datumsleser: krk_core::bild::aufnahmedatum,
            cloud: Cloudregel::betrieb(),
        }
    }

    /// Wie viele Tabs es gibt. Nie null.
    ///
    /// Heute allein von den Pruefungen gelesen; die Ansicht kommt ueber
    /// [`Vorschaumodell::titel`] an dieselbe Zahl.
    #[cfg(test)]
    #[must_use]
    pub fn zahl(&self) -> usize {
        self.tabs.len()
    }

    /// Die Stelle des aktiven Tabs.
    #[must_use]
    pub fn aktive_stelle(&self) -> usize {
        self.aktiv
    }

    /// Was der aktive Tab zeigt.
    #[must_use]
    pub fn aktiver_inhalt(&self) -> &Inhalt {
        &self.tabs[self.aktiv].inhalt
    }

    /// Die Beschriftungen aller Tabs, in der Reihenfolge der Leiste.
    #[must_use]
    pub fn titel(&self) -> Vec<String> {
        self.tabs.iter().map(|tab| tab.titel.clone()).collect()
    }

    /// Oeffnet einen neuen, leeren Tab hinter dem aktiven (C1 wie C6).
    pub fn oeffnen(&mut self) {
        let stelle = self.aktiv + 1;
        self.tabs.insert(stelle, Vorschautab::leer());
        self.aktiv = stelle;
    }

    /// Schliesst den aktiven Tab.
    ///
    /// Beim letzten Tab bleibt das Vorschaufenster stehen und zeigt wieder
    /// einen leeren Tab, wie C1 es fuer die Dateifenster verlangt. Liefert,
    /// ob sich etwas geaendert hat.
    #[must_use]
    pub fn schliessen(&mut self) -> bool {
        if self.tabs.len() == 1 {
            if self.tabs[0].inhalt == Inhalt::Leer && self.tabs[0].ladevorgang.is_none() {
                return false;
            }
            self.tabs[0] = Vorschautab::leer();
            return true;
        }
        self.tabs.remove(self.aktiv);
        if self.aktiv >= self.tabs.len() {
            self.aktiv = self.tabs.len() - 1;
        }
        true
    }

    /// Wechselt zum naechsten Tab und laeuft am Ende auf den ersten um.
    #[must_use]
    pub fn naechster(&mut self) -> bool {
        self.waehlen((self.aktiv + 1) % self.tabs.len())
    }

    /// Wechselt zum vorigen Tab und laeuft am Anfang auf den letzten um.
    #[must_use]
    pub fn voriger(&mut self) -> bool {
        self.waehlen((self.aktiv + self.tabs.len() - 1) % self.tabs.len())
    }

    /// Wechselt auf den Tab an der genannten Stelle.
    ///
    /// Eine Stelle ausserhalb der Liste und die des aktiven Tabs werden
    /// uebergangen. Der Inhalt des verlassenen Tabs bleibt unveraendert
    /// stehen; genau das ist das Halteverhalten aus dem Modulkopf.
    #[must_use]
    pub fn waehlen(&mut self, stelle: usize) -> bool {
        if stelle >= self.tabs.len() || stelle == self.aktiv {
            return false;
        }
        self.aktiv = stelle;
        true
    }

    /// Zeigt den genannten Eintrag im aktiven Tab (C6).
    ///
    /// Kehrt sofort zurueck; das Lesen laeuft auf dem Arbeitsfaden aus dem
    /// Modulkopf. Bis die Meldung eintrifft, steht der bisherige Inhalt, der
    /// Titel wechselt sofort: der Nutzer sieht damit, dass seine Auswahl
    /// angekommen ist, ohne dass eine halbgelesene Anzeige aufblitzt.
    ///
    /// Die Profile gehen an den Faden weiter und werden dort nur gelesen; ein
    /// leerer Satz heisst „keine Profile" und ist kein Fehlerfall, dann zeigt
    /// ein Ordner seine Metadaten. Warum sie als `Arc` und nicht als Kopie
    /// reisen, steht an [`Ladevorgang::starten`].
    ///
    /// **Eine stehende Bildfolge fuer genau diesen Pfad bleibt stehen**
    /// (Entscheidung 8 des Plans); siehe den Modulkopf. Jeder andere Auftrag
    /// laesst den Betrieb einer Folge fallen und bricht ihr Lesen damit ab.
    pub fn datei_anzeigen(&mut self, pfad: &Path, tafel: Tafel, profile: Arc<Profile>) {
        let datumsleser = self.datumsleser;
        let tab = &mut self.tabs[self.aktiv];
        if tab.zeigt_folge_von(pfad) {
            return;
        }
        tab.titel = titel_von(pfad);
        tab.folge = None;
        // Der vorige Vorgang faellt hier und setzt seine Marke: ein Faden, der
        // noch auf die Ruhezeit oder den Ladeplatz wartet, oeffnet nichts.
        tab.ladevorgang = Some(Ladevorgang::starten(
            pfad.to_path_buf(),
            tafel,
            profile,
            datumsleser,
            self.cloud.clone(),
        ));
    }

    /// Startet fuer jeden Tab, den `treffer` annimmt, einen neuen Ladeauftrag
    /// mit dem hereingereichten Profilsatz.
    ///
    /// **Zwei Anlaesse gehen diesen einen Weg.** Ein Wechsel des Notizordners
    /// fragt nach dem Pfad (Schritt 3.4 des Plans
    /// `260926-1506_*_plan-home-menue-und-einstellbarer-ort.md`), das
    /// Zuruecksetzen auf Werkseinstellungen nach
    /// [`Tabstand::haengt_an_den_profilen`] (Entscheidung 1 des Plans
    /// `260929-1025_*_plan-werkseinstellungen-zuruecksetzen-und-neu-einlesen.md`).
    /// Die Frage ist **ein** Praedikat je Tab, und je Treffer startet genau ein
    /// Auftrag.
    ///
    /// **Der Ladeauftrag haelt den Profilsatz vom Auftrag**, ein neuer Satz
    /// erreicht einen Tab also erst mit einem neuen Auftrag. Vom Notizordner
    /// traegt er seit dem 261215 nichts mehr: `tasks.txt` und `secrets.txt`
    /// erkennt [`laden`] am Namen, an jedem Ort. Gefragt
    /// wird die Datei, die gerade geladen wird, sonst die angezeigte: ein
    /// laufender Auftrag traegt noch den alten Satz und wird ersetzt, und sein
    /// Ergebnis faellt mit seinem Empfaenger. Ein Tab ohne Datei und ohne
    /// Auftrag, der leere oder die Zwischenablage, wird nicht gefragt. Titel,
    /// Inhalt und der aktive Tab bleiben bis zur Lieferung stehen, wie bei
    /// [`Vorschaumodell::datei_anzeigen`]. Liefert die Zahl der neuen
    /// Auftraege.
    #[must_use = "die Zahl sagt, ob der Ladetakt anzuwerfen ist"]
    pub fn neu_laden_wo(
        &mut self,
        treffer: impl Fn(&Tabstand<'_>) -> bool,
        tafel: Tafel,
        profile: &Arc<Profile>,
    ) -> usize {
        let mut auftraege = 0;
        for tab in &mut self.tabs {
            // Eine Datei in einem Archiv haengt weder an den Profilen noch am
            // Notizordner, und ihr Name ist kein Pfad, den `laden` lesen
            // koennte; der Tab bleibt, wie er ist.
            let pfad = match tab.ladevorgang.as_ref() {
                Some(vorgang) if vorgang.im_archiv => continue,
                Some(vorgang) => Some(vorgang.pfad.clone()),
                None => tab.pfad.clone(),
            };
            let Some(pfad) = pfad else {
                continue;
            };
            let stand = Tabstand {
                pfad: &pfad,
                inhalt: &tab.inhalt,
                laedt: tab.ladevorgang.is_some(),
            };
            if !treffer(&stand) {
                continue;
            }
            tab.folge = None;
            tab.ladevorgang = Some(Ladevorgang::starten(
                pfad,
                tafel,
                Arc::clone(profile),
                self.datumsleser,
                self.cloud.clone(),
            ));
            auftraege += 1;
        }
        auftraege
    }

    /// Zeigt im aktiven Tab die Angaben eines Eintrags auf einem Server, als
    /// fertigen Text der Ansicht.
    ///
    /// Ohne Arbeitsfaden und ohne Anfrage, wie die Zwischenablage darunter:
    /// die Angaben stammen aus dem Ordnermodell. Ein noch laufendes Laden des
    /// Tabs faellt, denn der ferne Eintrag ist die neuere Auswahl.
    pub fn fern_anzeigen(&mut self, titel: String, angaben: String) {
        let tab = &mut self.tabs[self.aktiv];
        tab.titel = titel;
        tab.ladevorgang = None;
        tab.folge = None;
        tab.pfad = None;
        tab.archivname = None;
        tab.archivquelle = None;
        tab.inhalt = Inhalt::Hinweis(angaben);
    }

    /// Zeigt im aktiven Tab den Anfang einer Datei in einem lokalen Archiv.
    ///
    /// Kehrt sofort zurueck wie [`Vorschaumodell::datei_anzeigen`]: gelesen
    /// wird auf dem Arbeitsfaden ([`Ladevorgang::archiv_starten`]), und Titel
    /// und Inhalt des Tabs bleiben bis zur Lieferung stehen. `ersatz` ist der
    /// Text der Angaben, den der Faden zeigt, wenn der Eintrag nichts
    /// Lesbares hergibt.
    ///
    /// **Derselbe Eintrag im unveraenderten Archiv laedt nicht neu**
    /// ([`Archivquelle`]): eine Auffrischung des Archivtabs meldet die Auswahl
    /// erneut, und ohne diese Regel loeste das Lesen einer Tabelle in einer
    /// WAL-Datenbank ueber die `-shm`, die es selbst beruehrt, die naechste
    /// Auffrischung aus (Issue
    /// `261024-2113-die-vorschau-einer-wal-tabelle-loest-ueber-die-shm-ihre-eigene-auffrischung-aus.md`).
    /// Dasselbe Muster wie die stehende Bildfolge in
    /// [`Vorschaumodell::datei_anzeigen`].
    pub fn archiv_anzeigen(&mut self, eintrag: &Archivangaben, ersatz: String, tafel: Tafel) {
        let tab = &mut self.tabs[self.aktiv];
        if Archivquelle::von(&eintrag.ort).is_some_and(|quelle| tab.zeigt_archiveintrag(&quelle)) {
            return;
        }
        tab.titel = eintrag.angaben.name.clone();
        tab.folge = None;
        tab.ladevorgang = Some(Ladevorgang::archiv_starten(eintrag, ersatz, tafel));
    }

    /// Zeigt den Inhalt der Zwischenablage im aktiven Tab (C10).
    ///
    /// Ohne Arbeitsfaden: die Zwischenablage liegt im Arbeitsspeicher. Ein
    /// noch laufendes Laden des Tabs faellt, denn die Zwischenablage ist die
    /// neuere Quelle.
    pub fn zwischenablage_anzeigen(&mut self, inhalt: Zwischenablageinhalt) {
        let tab = &mut self.tabs[self.aktiv];
        tab.titel = text(Text::VorschautabZwischenablage).to_owned();
        tab.ladevorgang = None;
        tab.folge = None;
        tab.pfad = None;
        tab.archivname = None;
        tab.archivquelle = None;
        tab.inhalt = match inhalt {
            Zwischenablageinhalt::Text(text) => Inhalt::Text(text),
            Zwischenablageinhalt::Bild(daten) => Inhalt::Bild {
                daten: Arc::new(daten),
                metadaten: None,
            },
            Zwischenablageinhalt::BildZuGross(groesse) => Inhalt::Hinweis(zu_gross_text(groesse)),
            Zwischenablageinhalt::Leer => {
                Inhalt::Hinweis(text(Text::VorschauZwischenablageLeer).to_owned())
            }
        };
    }

    /// Ob irgendein Tab noch auf seinen ersten Inhalt wartet.
    ///
    /// **Die Nachlieferung einer Bildfolge zaehlt nicht dazu**: sobald die
    /// Folge mit ihrem Hinweis steht, ist diese Antwort falsch, auch wenn
    /// Gruppen ausstehen. Daran haengt die Endbedingung von L7; siehe den
    /// Modulkopf.
    #[must_use]
    pub fn laedt_noch(&self) -> bool {
        self.tabs.iter().any(|tab| tab.ladevorgang.is_some())
    }

    /// Ob irgendein Tab noch etwas erwartet: seinen ersten Inhalt, eine Gruppe
    /// seiner Bildfolge oder ihr Foto an der Stelle. Daran haengt der Takt der
    /// Ansicht.
    #[must_use]
    pub fn wartet_noch(&self) -> bool {
        self.laedt_noch() || self.tabs.iter().any(Vorschautab::folge_wartet)
    }

    /// Blaettert die Bildfolge des aktiven Tabs um ein Foto (C3 des Spec der
    /// Bildfolge). Am Anfang und am Ende tut es nichts und liefert `false`,
    /// ebenso ohne Bildfolge.
    ///
    /// Die Auswahl der Dateiliste beruehrt es nicht: das Modell der Vorschau
    /// kennt sie gar nicht (C3.1).
    #[must_use = "die Antwort sagt, ob die Ansicht neu zu zeichnen und der Takt anzuwerfen ist"]
    pub fn blaettern(&mut self, richtung: Blaetterrichtung) -> bool {
        let datumsleser = self.datumsleser;
        self.tabs[self.aktiv].blaettern(richtung, datumsleser, &self.cloud)
    }

    /// Der Pfad des Fotos an der Stelle der Bildfolge des aktiven Tabs,
    /// sobald seine Gruppe geordnet ist; sonst keiner (C4, Entscheidung 16
    /// des Plans der Bildfolge).
    #[must_use]
    pub fn folgebild(&self) -> Option<PathBuf> {
        match self.aktiver_inhalt() {
            Inhalt::Bildfolge(folge) => folge.foto().map(|foto| foto.pfad().to_path_buf()),
            Inhalt::Leer
            | Inhalt::Text(_)
            | Inhalt::Trenntext(_)
            | Inhalt::Markdown(_)
            | Inhalt::Bild { .. }
            | Inhalt::Pdf { .. }
            | Inhalt::Metadaten { .. }
            | Inhalt::Zusammenfassung(_)
            | Inhalt::Hinweis(_) => None,
        }
    }

    /// Das Foto an der Stelle der Bildfolge des aktiven Tabs, sobald es
    /// **gezeigt** wird: geladen, als Bild oder, ueber [`BILDGRENZE`], als
    /// Metadaten, und nicht mehr als Hinweis „wird vorbereitet". Die
    /// Endbedingung der Messung der Bildfolge im Messmodus; [`Self::folgebild`]
    /// antwortet schon, sobald die Gruppe geordnet ist.
    #[must_use]
    pub fn gezeigtes_folgebild(&self) -> Option<PathBuf> {
        match self.aktiver_inhalt() {
            Inhalt::Bildfolge(folge) => match folge.bild() {
                // Ein Foto, das nur in der Cloud liegt und noch laedt, ist
                // noch nicht gezeigt.
                Inhalt::Hinweis(_)
                | Inhalt::Metadaten {
                    cloud: Some(Cloudhinweis::Laedt),
                    ..
                } => None,
                Inhalt::Leer
                | Inhalt::Text(_)
                | Inhalt::Trenntext(_)
                | Inhalt::Markdown(_)
                | Inhalt::Bild { .. }
                | Inhalt::Pdf { .. }
                | Inhalt::Metadaten { .. }
                | Inhalt::Zusammenfassung(_)
                | Inhalt::Bildfolge(_) => folge.foto().map(|foto| foto.pfad().to_path_buf()),
            },
            Inhalt::Leer
            | Inhalt::Text(_)
            | Inhalt::Trenntext(_)
            | Inhalt::Markdown(_)
            | Inhalt::Bild { .. }
            | Inhalt::Pdf { .. }
            | Inhalt::Metadaten { .. }
            | Inhalt::Zusammenfassung(_)
            | Inhalt::Hinweis(_) => None,
        }
    }

    /// Ob der aktive Tab eine Bildfolge **fuer genau diesen Pfad** zeigt und
    /// kein neuerer Auftrag in ihm wartet.
    ///
    /// Eine Frage der Zulaessigkeit von Blaettern und Sprung
    /// (`zulaessigkeit::Lage::bildfolge`); gefragt wird mit dem Pfad, den das
    /// aktive Dateifenster jetzt beschreibt. Der Inhalt allein genuegt nicht:
    /// nach einem Fensterwechsel steht die Folge des anderen Fensters noch da,
    /// und nach einem Auswahlwechsel bleibt die alte Folge stehen, bis der neue
    /// Auftrag geliefert hat. In beiden Lagen gehoeren die geteilten
    /// Kombinationen dem Dateifenster
    /// (`issues/260929-1646_*_lage-bildfolge-fragt-allein-den-vorschauinhalt-*.md`).
    /// Ob noch Gruppen nachkommen, fragt sie nicht. Die Regel ist dieselbe, die
    /// eine stehende Folge vor dem Neuladen bewahrt ([`Vorschautab::zeigt_folge_von`]).
    #[must_use]
    pub fn zeigt_bildfolge_von(&self, pfad: &Path) -> bool {
        self.tabs[self.aktiv].zeigt_folge_von(pfad)
    }

    /// Die Stelle von eins gezaehlt, die Zahl der Fotos und an welchen
    /// Grenzen die Folge gekuerzt ist, falls der aktive Tab eine Bildfolge
    /// zeigt.
    #[must_use]
    pub fn bildstand(&self) -> Option<(usize, usize, Kuerzung)> {
        match self.aktiver_inhalt() {
            Inhalt::Bildfolge(folge) => Some(folge.stand()),
            Inhalt::Leer
            | Inhalt::Text(_)
            | Inhalt::Trenntext(_)
            | Inhalt::Markdown(_)
            | Inhalt::Bild { .. }
            | Inhalt::Pdf { .. }
            | Inhalt::Metadaten { .. }
            | Inhalt::Zusammenfassung(_)
            | Inhalt::Hinweis(_) => None,
        }
    }

    /// Welche Datei der aktive Tab zeigt; `None`, wenn keine Datei.
    ///
    /// Nur zum Ablesen, fuer die Endbedingung von L7 im Messmodus.
    #[must_use]
    pub fn aktiver_pfad(&self) -> Option<PathBuf> {
        self.tabs[self.aktiv].pfad.clone()
    }

    /// Welche Datei oder welchen Ordner der aktive Tab zeigt, und ob es ein
    /// Ordner ist; `None` wie bei [`Self::aktiver_pfad`].
    ///
    /// **Die Art ist die, die der Tab schon haelt, und keine neue Frage an die
    /// Platte.** Der Lesefaden hat sie in [`laden`] mit `symlink_metadata`
    /// erhoben, und sie steht im [`Inhalt`], der mit dem Pfad im selben Schritt
    /// wechselt (`einziehen`). Wer daraus eine Dateiadresse ueber
    /// `fileURLWithPath:isDirectory:` baut, etwa das Teilen, fragt damit auf
    /// dem Hauptfaden nichts.
    ///
    /// Ein Ordner zeigt sich als [`Inhalt::Zusammenfassung`],
    /// [`Inhalt::Bildfolge`] oder als [`Inhalt::Metadaten`] mit
    /// [`Typ::Ordner`]; eine Verknuepfung zaehlt, wie im Ordnermodell, nicht als
    /// Ordner. **[`Inhalt::Hinweis`] zaehlt als Nicht-Ordner, und das ist eine
    /// Folgerung und kein Befund:** ein Ordner, dessen `symlink_metadata`
    /// gelingt, verlaesst [`laden`] immer ueber den Ordnerzweig und nie als
    /// Hinweis, auch einer namens `secrets.txt`; ein Hinweis mit Pfad steht damit fuer eine Datei (Lesefehler,
    /// `secrets.txt`) oder fuer einen Pfad, den `symlink_metadata` nicht
    /// erreicht hat und dessen Art niemand kennt.
    #[must_use]
    pub fn aktive_adresse(&self) -> Option<(PathBuf, bool)> {
        let tab = &self.tabs[self.aktiv];
        let ist_ordner = match &tab.inhalt {
            Inhalt::Zusammenfassung(_) | Inhalt::Bildfolge(_) => true,
            Inhalt::Metadaten { metadaten, .. } => metadaten.typ == Typ::Ordner,
            Inhalt::Leer
            | Inhalt::Text(_)
            | Inhalt::Trenntext(_)
            | Inhalt::Markdown(_)
            | Inhalt::Bild { .. }
            | Inhalt::Pdf { .. }
            | Inhalt::Hinweis(_) => false,
        };
        tab.pfad.clone().map(|pfad| (pfad, ist_ordner))
    }

    /// Woran die Darstellung des Textes im aktiven Tab haengt: der Pfad der
    /// angezeigten Datei, oder der Name einer Datei in einem Archiv. Allein
    /// fuer Endung und Nummernspalte; wer eine Datei auf der Platte braucht,
    /// fragt [`Self::aktiver_pfad`].
    #[must_use]
    pub fn darstellungspfad(&self) -> Option<PathBuf> {
        let tab = &self.tabs[self.aktiv];
        tab.pfad.clone().or_else(|| tab.archivname.clone())
    }

    /// Ob der aktive Tab den rohen Inhalt einer **Datei** zeigt (C10).
    ///
    /// Die eine Stelle, die entscheidet, ob die Nummernspalte in der Vorschau
    /// steht. Sie ist wahr allein fuer [`Inhalt::Text`], und auch dort nur,
    /// wenn der Tab einen Pfad hat: derselbe Wert traegt nach seinem eigenen
    /// Doc-Kommentar auch den Text aus der Zwischenablage, und das dritte
    /// Abnahmekriterium von C10 nimmt ihn ausdruecklich aus. Ein Text ohne
    /// Datei hat keine Dateizeilen, die zu nummerieren waeren.
    ///
    /// **Gerendertes Markdown traegt keine Nummern** (C4, neuntes Kriterium
    /// der Runde 6), und der Grund ist nicht Platz, sondern Wahrheit: die
    /// Zahlen zaehlten die Zeilen des gerenderten Textes, und das sind andere
    /// als die der Datei, die danebensteht. Eine Zahl, die etwas anderes zaehlt
    /// als das, was neben ihr steht, ist eine falsche Auskunft.
    ///
    /// **Die Fallunterscheidung ist vollstaendig und hat keinen
    /// Auffangzweig**, wie die uebrigen dieser Art im Programm: ein
    /// weiterer Wert von [`Inhalt`] haelt den Bau an und erzwingt die Antwort
    /// auf die Frage, ob neben ihm Zeilennummern stehen.
    #[must_use]
    pub fn zeigt_dateitext(&self) -> bool {
        match self.aktiver_inhalt() {
            Inhalt::Text(_) => self.darstellungspfad().is_some(),
            // **Ein Trenntext traegt seine Nummern selbst** (E17): links jeder
            // Zeile steht die Nummer des Satzes, und die Zeilen der Anzeige
            // sind nicht die Zeilen der Datei — ueber ihnen stehen Kopfzeile,
            // Buchstaben und Trennlinie, und ein Satz mit einem Umbruch in
            // Anfuehrungszeichen ist eine Zeile der Anzeige und zwei der Datei.
            Inhalt::Trenntext(_) => false,
            // **Eine Zusammenfassung traegt keine Nummern**, aus demselben
            // Grund wie gerendertes Markdown darueber: die Zahlen zaehlten die
            // Zeilen der Zusammenfassung, und daneben steht keine Datei mit
            // diesen Zeilen. Der Tab zeigt einen Ordner, und ein Ordner hat
            // keine Zeilen; die Zeilen daneben sind die des Profils.
            Inhalt::Zusammenfassung(_) => false,
            // Der Betrachter zeichnet Seiten und keine Zeilen; eine
            // Nummernspalte daneben zaehlte nichts, was dasteht.
            Inhalt::Pdf { .. } => false,
            // Eine Bildfolge zeigt ein Foto oder dessen Metadaten, und keines
            // von beiden hat Dateizeilen.
            Inhalt::Bildfolge(_) => false,
            Inhalt::Leer
            | Inhalt::Markdown(_)
            | Inhalt::Bild { .. }
            | Inhalt::Metadaten { .. }
            | Inhalt::Hinweis(_) => false,
        }
    }

    /// Holt die wartenden Meldungen aller Tabs ab.
    ///
    /// Liefert, ob sich der **aktive** Tab dabei geaendert hat; nur dann muss
    /// die Ansicht neu zeichnen. Ein inaktiver Tab fuellt sich still, wie die
    /// verdeckten Tabs eines Dateifensters.
    #[must_use = "die Antwort sagt, ob sich etwas geaendert hat; nur dann muss die Ansicht neu zeichnen"]
    ///
    /// Seit der Bildfolge holt er dabei auch ab, was eine stehende Folge
    /// nachliefert, und startet das Laden ihres Fotos ([`Vorschautab::folge_nachziehen`]).
    pub fn einziehen(&mut self) -> bool {
        let mut aktiver_geaendert = false;
        let datumsleser = self.datumsleser;
        for (stelle, tab) in self.tabs.iter_mut().enumerate() {
            let mut geaendert = false;
            if let Some(vorgang) = tab.ladevorgang.as_mut() {
                let geladener_pfad = vorgang.pfad.clone();
                match vorgang.empfaenger.try_recv() {
                    // Die vorlaeufige Meldung einer Datei, die nur in der
                    // Cloud liegt: Inhalt und Pfad wechseln, der Vorgang samt
                    // Marke bleibt, und `laedt_noch` bleibt wahr, bis die
                    // endgueltige kommt. Ein Archiveintrag schickt keine.
                    Ok(geladen) if geladen.vorlaeufig => {
                        tab.inhalt = geladen.inhalt;
                        tab.pfad = Some(geladener_pfad);
                        tab.archivname = None;
                        tab.archivquelle = None;
                        geaendert = true;
                    }
                    Ok(geladen) => {
                        let abbruch = vorgang.abbruch.take();
                        tab.folge = geladen.nachlieferung.map(|nachlieferung| Folgebetrieb {
                            nachlieferung: Some(nachlieferung),
                            _abbruch: abbruch,
                            bildvorgang: None,
                            tafel: vorgang.tafel,
                        });
                        tab.inhalt = geladen.inhalt;
                        // Nach einem voruebergehenden Lesefehler bleibt die
                        // Quelle ungemerkt, und die naechste Meldung derselben
                        // Auswahl laedt neu (`Geladen::merkbar`).
                        tab.archivquelle = if geladen.merkbar {
                            vorgang.archivquelle.take()
                        } else {
                            None
                        };
                        if vorgang.im_archiv {
                            tab.pfad = None;
                            tab.archivname = Some(geladen.archivname.unwrap_or(geladener_pfad));
                        } else {
                            tab.pfad = Some(geladener_pfad);
                            tab.archivname = None;
                        }
                        tab.ladevorgang = None;
                        geaendert = true;
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => {}
                    // Der Faden ist ohne Meldung gefallen; darauf zu warten hat
                    // keinen Sinn mehr.
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        tab.ladevorgang = None;
                    }
                }
            }
            geaendert |= tab.folge_nachziehen(datumsleser, &self.cloud);
            if geaendert && stelle == self.aktiv {
                aktiver_geaendert = true;
            }
        }
        aktiver_geaendert
    }
}

/// Die Beschriftung eines Tabs, der den genannten Pfad zeigt.
///
/// Der letzte Namensteil, fuer die Wurzel der Pfad selbst; dieselbe Regel wie
/// bei den Tabs eines Dateifensters.
fn titel_von(pfad: &Path) -> String {
    match pfad.file_name() {
        Some(name) => name.to_string_lossy().into_owned(),
        None => pfad.to_string_lossy().into_owned(),
    }
}

/// Was in der Zwischenablage lag, aus der Sicht der Vorschau (C10).
///
/// Die Dreiteilung aus C10: Text als Text, ein Bild als Bild, und eine leere
/// Zwischenablage sagt das ausdruecklich. Gelesen wird sie in
/// `appkit/zwischenablage.rs`, der einen Huelle um `NSPasteboard`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Zwischenablageinhalt {
    /// Text, einschliesslich eines Dateiverweises als `file:`-Zeichenkette.
    Text(String),
    /// Die rohen Daten eines Bildes in einem Format, das `NSImage` liest.
    Bild(Vec<u8>),
    /// Ein Bild ueber [`BILDGRENZE`], mit seiner Groesse in Bytes.
    ///
    /// **Ein eigener Fall und keine Variante von [`Leer`].** Die
    /// Zwischenablage traegt ja ein Bild; nur die Vorschau zeigt es nicht.
    /// Wer beides in einen Fall zoege, koennte dem Nutzer den Unterschied
    /// zwischen "nichts kopiert" und "zu gross" nicht sagen.
    ///
    /// [`Leer`]: Zwischenablageinhalt::Leer
    BildZuGross(u64),
    /// Weder Text noch Bild.
    Leer,
}

/// Der Satz, den ein Bild ueber der Bildgrenze statt seiner selbst zeigt.
///
/// Beide Zahlen kommen aus je einer Quelle: die Groesse aus dem `NSData` der
/// Zwischenablage, die Grenze aus [`BILDGRENZE`]. Eine zweite Zahl im Text
/// entsteht nicht, und wer die Konstante aendert, aendert den Satz mit.
fn zu_gross_text(groesse: u64) -> String {
    let in_mb = |bytes: u64| bytes / (1024 * 1024);
    satz(
        Text::VorschauBildZuGross,
        &[("groesse", &in_mb(groesse)), ("grenze", &in_mb(BILDGRENZE))],
    )
}

/// Liest den Eintrag und ordnet ihn in die Dreiteilung aus C6 ein.
///
/// Innerhalb des Textes entscheidet danach `hervorhebung::art` ueber die drei
/// Wege der Anzeige aus C4 der Runde 6; die Tafel geht dabei allein in die
/// Farbe eines Verweises.
///
/// Laeuft auf dem Arbeitsfaden. Der `lstat(2)` hier ist die eine Stelle, die
/// die Rechte erhebt; siehe den Modulkopf.
///
/// **Jeder Grund, aus dem sich der Inhalt nicht zeigen laesst, endet in den
/// Metadaten.** Zu gross, keine gewoehnliche Datei, nicht lesbar, kein UTF-8:
/// die Metadaten sind fuer alle vier die Antwort, und sie waren es schon fuer
/// die letzten drei. Deshalb steht die Groessenschranke nicht mehr als eigener
/// Zweig hier, sondern in
/// [`krk_core::text::datei::bis_zur_grenze_lesen`]
/// neben den anderen Gruenden; vier Wege zu derselben Antwort brauchen keine
/// vier Verzweigungen.
///
/// **Der eine Aufrufer von [`krk_core::leseprofil::zusammenfassen`] im
/// ausgelieferten Programm** (C4.7). „Im Baum" waere zu weit gegriffen: die
/// Proben in `krk-core/tests` rufen ihn zehnmal, und keiner dieser Rufe laeuft
/// in einem Vorschaufenster. Gezaehlt wird deshalb `crates/krk-ui`, und die
/// Zaehlprobe sagt das ausdruecklich. Weil er hier steht und diese Funktion allein auf dem
/// Arbeitsfaden eines ausgewaehlten Eintrags laeuft, kostet ein Ordner, den der
/// Nutzer nie auswaehlt, keinen Verzeichnisleselauf und keine Dateioeffnung.
///
/// **`tasks.txt` kommt als Markdown mit Kaestchen**, an jedem Ort
/// (C4 des Arbeitspakets `260925-2356-f2-oeffnet-krkhome-statt-notizfenster`,
/// seit dem 261202 am Namen erkannt); gelesen wird mit demselben
/// `bis_zur_grenze_lesen` wie jede Textdatei, also nur lesend.
///
/// **Eine `secrets.txt` wird an keinem Ort gelesen**, auch nicht eine leere
/// und auch nicht eine im Klartext ([`ist_geheimnisname`]). Die Frage steht
/// gleich hinter dem `lstat(2)` und vor jedem anderen Zweig, also vor dem
/// Oeffnen einer Datei, vor dem Herunterladen aus der Cloud, vor dem Lesen
/// eines Ordners fuer die Zusammenfassung und vor dem Dateityp, der weiter
/// unten ueber die Darstellung entscheidet. Das Bedrohungsmodell ist das
/// versehentliche Lesen ([`geheimnishinweis`]); eine Vorschau, die die Datei
/// liest, um sie dann nicht zu zeigen, haette sie schon beruehrt.
///
/// **Ein Ordner dieses Namens ist keine solche Datei** und erscheint wie jeder
/// Ordner; was der `lstat(2)` sagt, steht dafuer schon da. Eine Verknuepfung
/// dieses Namens bekommt den Hinweis: F4 folgt ihr zu einer geschuetzten Datei.
///
/// **Eine Datei, die nur in der Cloud liegt, laeuft durch ein Tor**, das
/// hinter dem Zweig fuer Ordner und Verknuepfungen steht; siehe den Modulkopf
/// unter „Eine Datei, die nur in der Cloud liegt“. Liefert `None`, wenn die
/// Frage `weiter` des [`Ladeumstand`]s nein gesagt hat: die Auswahl ist
/// weiter, und es gibt nichts zu melden.
fn laden(
    pfad: &Path,
    tafel: Tafel,
    profile: &Profile,
    umstand: &Ladeumstand<'_>,
) -> Option<Inhalt> {
    // `symlink_metadata`, damit eine Verknuepfung als sie selbst erscheint
    // und nicht als ihr Ziel: der Leser aus S2 folgt ihr auch nicht.
    let roh = match std::fs::symlink_metadata(pfad) {
        Ok(roh) => roh,
        Err(fehler) => {
            return Some(Inhalt::Hinweis(satz(
                Text::VorschauNichtLesbar,
                &[("pfad", &pfad.display()), ("fehler", &fehler)],
            )));
        }
    };
    if !roh.is_dir() && ist_geheimnisname(pfad) {
        return Some(Inhalt::Hinweis(geheimnishinweis().to_owned()));
    }
    let metadaten = Metadaten {
        name: titel_von(pfad),
        pfad: pfad.to_path_buf(),
        groesse: roh.len(),
        geaendert: roh.modified().unwrap_or(SystemTime::UNIX_EPOCH),
        rechte: modus_von(&roh),
        typ: typ_von(&roh),
    };
    if metadaten.typ != Typ::Datei {
        // Der Zusammenfassungszweig steht **vor** dem Rueckgabezweig fuer
        // Ordner und Verknuepfungen, und die Reihenfolge traegt beide Zusagen
        // der Runde 16 auf einmal: gefragt wird allein hier drin, also greift
        // kein Profil auf eine Datei (C2.6), und ohne Treffer faellt der Weg
        // in denselben Zweig zurueck, der vor der Runde der einzige war —
        // Metadaten mit allen sechs Angaben und kein zweiter Zweig daneben
        // (C2.5).
        //
        // Seit der Runde 19 hat der Kern mehrere Ausgaenge, und die
        // Verzweigung ist vollstaendig ohne Auffangzweig: die Zusammenfassung
        // eines erkannten Ordners ersetzt die Metadaten, seine Bildfolge
        // ebenso (Spec der Bildfolge, C1.1), die Zeilen des
        // Default-Profils treten unter sie (C2.1), und eine Verknuepfung
        // oder ein Ordner, den der Kern nicht lesen kann, behaelt die sechs
        // Angaben allein (C1.7). Welcher Ausgang es ist, entscheidet der Kern
        // und nicht dieser Zweig; deshalb faellt hier nirgends ein Ordner
        // ohne Zaehlzeilen durch, den der Kern zaehlen wollte.
        return Some(match zusammenfassen(profile, pfad) {
            Some(Auskunft::Erkannt(zusammenfassung)) => Inhalt::Zusammenfassung(zusammenfassung),
            // Die Bildfolge steht mit ihrem Hinweis da; die Gruppen ordnet
            // derselbe Faden danach, siehe den Modulkopf.
            Some(Auskunft::Bildfolge(verzeichnis)) => {
                Inhalt::Bildfolge(Box::new(Folgeanzeige::neu(verzeichnis)))
            }
            Some(Auskunft::Default(zaehlzeilen)) => Inhalt::Metadaten {
                metadaten,
                zaehlzeilen,
                cloud: None,
            },
            // Ordner und Verknuepfungen erscheinen als Metadaten (C6).
            None => Inhalt::Metadaten {
                metadaten,
                zaehlzeilen: Vec::new(),
                cloud: None,
            },
        });
    }
    let leseart = Leseart::von(pfad);
    // Das Tor fuer eine Datei, die nur in der Cloud liegt, siehe den
    // Modulkopf unter „Eine Datei, die nur in der Cloud liegt“. Eine lokale
    // Datei geht daran vorbei und nimmt sofort den Weg darunter (L7).
    let platzhalter = (umstand.regel.ist_platzhalter)(pfad, &roh);
    let belegung = if platzhalter {
        let grenze = leseart.grenze();
        // Die Groessengrenze der Leseart, an der Dateigroesse gemessen, auch
        // fuer die zwei anlesenden Wege: ueber ihr wird nichts geoeffnet.
        if metadaten.groesse > grenze {
            return Some(Inhalt::Metadaten {
                metadaten,
                zaehlzeilen: Vec::new(),
                cloud: Some(Cloudhinweis::ZuGross { grenze }),
            });
        }
        (umstand.vorlaeufig)(Inhalt::Metadaten {
            metadaten: metadaten.clone(),
            zaehlzeilen: Vec::new(),
            cloud: Some(Cloudhinweis::Laedt),
        });
        if !cloudladen::abwarten(umstand.regel.wartezeit, umstand.weiter) {
            return None;
        }
        Some(umstand.regel.ladeplatz.belegen(umstand.weiter)?)
    } else {
        None
    };
    let gelesen = roh_lesen(pfad, leseart, umstand.weiter);
    // Der Waechter haelt den Platz allein ueber das Lesen darueber, auch ein
    // abgebrochenes, und gibt ihn frei, sobald es zurueckgekehrt ist: das
    // Aufbereiten darunter (Markdown, JSON-Zeilen, Trenntext) laedt nichts
    // mehr herunter, und die naechste Cloud-Vorschau soll nicht darauf warten.
    drop(belegung);
    let gelesen = match gelesen {
        Ok(gelesen) => Ok(aufbereiten(gelesen, metadaten, pfad, tafel)),
        // Jeder der Gruende von `Lesehindernis` endet in den Metadaten, auch
        // eine Datei ueber der Grenze ihrer Leseart; welcher es war, fragt die
        // Vorschau allein fuer eine Datei, die nur in der Cloud liegt.
        Err(hindernis) => Err((hindernis, metadaten)),
    };
    match gelesen {
        Ok(inhalt) => Some(inhalt),
        // Die Auswahl ist weiter: das Ergebnis wird verworfen, gemeldet wird
        // nichts.
        Err((Lesehindernis::Abgebrochen, _)) => None,
        Err((hindernis, metadaten)) => Some(Inhalt::Metadaten {
            metadaten,
            zaehlzeilen: Vec::new(),
            cloud: platzhalter
                .then(|| cloudhinweis_nach(hindernis, leseart))
                .flatten(),
        }),
    }
}

/// Die Bytes einer Datei, wie [`laden`] sie je [`Leseart`] liest, noch
/// nicht aufbereitet.
///
/// **Die Trennung ist die Grenze des Ladeplatzes**: [`roh_lesen`] laeuft fuer
/// eine Datei, die nur in der Cloud liegt, unter der Belegung, [`aufbereiten`]
/// erst nach ihrer Freigabe (Modulkopf unter „Eine Datei, die nur in der Cloud
/// liegt“).
enum Rohlesung {
    /// Bis [`BILDGRENZE`] gelesen.
    Bild(Vec<u8>),
    /// Bis [`BILDGRENZE`] gelesen.
    Pdf(Vec<u8>),
    /// Angelesen bis ein Byte ueber [`TEXTGRENZE`].
    Jsonzeilen(Vec<u8>),
    /// Angelesen bis ein Byte ueber [`TEXTGRENZE`], dazu die Zeilenenden der
    /// Datei. [`endzeichen_der_datei`] liest eine angelesene Datei ein zweites
    /// Mal und steht deshalb hier beim Lesen und nicht beim Aufbereiten.
    Trenntext {
        bytes: Vec<u8>,
        endzeichen: trenntext::Endzeichen,
        art: trenntext::Art,
    },
    /// Bis [`TEXTGRENZE`] gelesen.
    Text(Vec<u8>),
}

/// Liest die Bytes einer Datei nach ihrer [`Leseart`], abbrechbar ueber
/// `weiter`; jeder Weg ist [`Platzhalterregel::Laden`].
fn roh_lesen(
    pfad: &Path,
    leseart: Leseart,
    weiter: &dyn Fn() -> bool,
) -> Result<Rohlesung, Lesehindernis> {
    let regel = Platzhalterregel::Laden;
    Ok(match leseart {
        Leseart::Bild => Rohlesung::Bild(bis_zur_grenze_lesen(pfad, BILDGRENZE, regel, weiter)?),
        // Dieselbe Grenze und dieselbe Huelle wie beim Bild, und keine zweite
        // Zahl daneben (C2.1, C2.7 der Runde 20).
        Leseart::Pdf => Rohlesung::Pdf(bis_zur_grenze_lesen(pfad, BILDGRENZE, regel, weiter)?),
        // Ueber der Grenze angelesen statt abgewiesen, siehe
        // [`jsonzeilen_aus_bytes`].
        Leseart::Jsonzeilen => Rohlesung::Jsonzeilen(anlesen(pfad, TEXTGRENZE + 1, regel, weiter)?),
        // Angelesen wie JSON-Zeilen, siehe [`trenntext_aus_bytes`].
        Leseart::Trenntext(art) => {
            let bytes = anlesen(pfad, TEXTGRENZE + 1, regel, weiter)?;
            let endzeichen = endzeichen_der_datei(pfad, &bytes);
            Rohlesung::Trenntext {
                bytes,
                endzeichen,
                art,
            }
        }
        Leseart::Text => Rohlesung::Text(bis_zur_grenze_lesen(pfad, TEXTGRENZE, regel, weiter)?),
    })
}

/// Macht aus gelesenen Bytes den Inhalt der Vorschau; liest nichts mehr.
///
/// Ueber der Bildgrenze wird nicht gelesen, sondern beschrieben, dieselbe
/// Antwort wie beim Text; das entscheidet schon [`roh_lesen`]. Hier faellt
/// auf die Metadaten, was keine Anzeige ergibt: eine Textdatei, die kein
/// UTF-8 ist, also keine Textdatei im Sinne von C6, und JSON-Zeilen oder
/// Trenntext, aus denen kein Text und keine Tabelle wird.
fn aufbereiten(gelesen: Rohlesung, metadaten: Metadaten, pfad: &Path, tafel: Tafel) -> Inhalt {
    match gelesen {
        Rohlesung::Bild(daten) => Inhalt::Bild {
            daten: Arc::new(daten),
            metadaten: Some(metadaten),
        },
        // Unter der Grenze reisen die Bytes ungedeutet in die Ansicht.
        Rohlesung::Pdf(daten) => Inhalt::Pdf {
            daten: Arc::new(daten),
            metadaten,
        },
        Rohlesung::Jsonzeilen(bytes) => match jsonzeilen_aus_bytes(bytes) {
            Some(text) => Inhalt::Text(text),
            None => auf_die_metadaten(metadaten),
        },
        Rohlesung::Trenntext {
            bytes,
            endzeichen,
            art,
        } => trenntext_aus_bytes(
            bytes,
            endzeichen,
            art,
            pfad,
            Dateityp::von_pfad(pfad),
            tafel,
        )
        .unwrap_or_else(|| auf_die_metadaten(metadaten)),
        Rohlesung::Text(bytes) => match String::from_utf8(bytes) {
            Ok(text) => text_als_inhalt(pfad, text, Dateityp::von_pfad(pfad), tafel),
            Err(_) => auf_die_metadaten(metadaten),
        },
    }
}

/// Die Metadaten einer Datei ohne Zaehlzeilen und ohne Cloudhinweis: der
/// Rueckfall jedes Lesewegs fuer eine Datei, deren Bytes keine Anzeige
/// ergeben.
fn auf_die_metadaten(metadaten: Metadaten) -> Inhalt {
    Inhalt::Metadaten {
        metadaten,
        zaehlzeilen: Vec::new(),
        cloud: None,
    }
}

/// Was die Metadaten einer Datei, die nur in der Cloud liegt, nach einem
/// gescheiterten Lesen sagen.
///
/// **Vollstaendig und ohne Auffangzweig.** Ueber der Grenze sagt dasselbe wie
/// das Tor davor (die Datei kann zwischen `lstat` und `stat` gewachsen sein);
/// keine gewoehnliche Datei ist kein Download, also kein Hinweis; jeder andere
/// Grund heisst, dass das Laden gescheitert ist. `Abgebrochen` erreicht diese
/// Stelle nicht, weil [`laden`] es vorher verwirft; es steht der
/// Vollstaendigkeit halber bei „nicht geladen“.
fn cloudhinweis_nach(hindernis: Lesehindernis, leseart: Leseart) -> Option<Cloudhinweis> {
    match hindernis {
        Lesehindernis::ZuGross => Some(Cloudhinweis::ZuGross {
            grenze: leseart.grenze(),
        }),
        Lesehindernis::KeineDatei => None,
        Lesehindernis::Deskriptormangel
        | Lesehindernis::Fehler
        | Lesehindernis::Platzhalter
        | Lesehindernis::Abgebrochen => Some(Cloudhinweis::NichtGeladen),
    }
}

/// Welchen der vier Wege eine Datei in der Vorschau nimmt, allein nach ihrem
/// Namen; Magic Bytes liest die Vorschau nicht.
///
/// **Die eine Stelle fuer die Datei auf der Platte und die Datei im Archiv**
/// ([`laden`], [`archiveintrag_laden`]): beide Wege fragen hier, und eine
/// Datei im Archiv erscheint damit wie eine lokale derselben Endung.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Leseart {
    /// Eines der gaengigen Bildformate ([`ist_bildpfad`]).
    Bild,
    /// Ein PDF fuer den Betrachter ([`ist_pdfpfad`]).
    Pdf,
    /// Eine Datei aus JSON-Zeilen ([`jsonzeilen::ist_jsonzeilenpfad`]).
    Jsonzeilen,
    /// Eine CSV- oder TSV-Datei ([`trenntext::Art::aus_namen`], E1); die
    /// Endung entscheidet hier wie im Editor an derselben Stelle des Kerns.
    Trenntext(trenntext::Art),
    /// Alles Uebrige: Text, wenn es UTF-8 unter [`TEXTGRENZE`] ist.
    Text,
}

impl Leseart {
    fn von(pfad: &Path) -> Self {
        if ist_bildpfad(pfad) {
            Leseart::Bild
        } else if ist_pdfpfad(pfad) {
            Leseart::Pdf
        } else if jsonzeilen::ist_jsonzeilenpfad(pfad) {
            Leseart::Jsonzeilen
        } else if let Some(art) = pfad.file_name().and_then(trenntext::Art::aus_namen) {
            Leseart::Trenntext(art)
        } else {
            Leseart::Text
        }
    }

    /// Wie viele Bytes dieser Weg hoechstens braucht; ein Byte mehr sagt
    /// dem Archivweg, dass die Datei darueber liegt.
    fn grenze(self) -> u64 {
        match self {
            Leseart::Bild | Leseart::Pdf => BILDGRENZE,
            Leseart::Jsonzeilen | Leseart::Trenntext(_) | Leseart::Text => TEXTGRENZE,
        }
    }
}

/// Ein Text, wie die Vorschau ihn zeigt: Markdown gerendert, alles Uebrige
/// als der Text, der dasteht.
///
/// Die drei Wege der Anzeige entscheidet die **eine** vorhandene Stelle (C4,
/// fuenfzehntes Kriterium der Runde 6): Markdown wird gerendert, was die
/// Syntaxkiste als Sprache kennt und alles Uebrige bleibt der Text, der
/// dasteht. Eine zweite Endungsliste neben `Dateityp` und `hervorhebung::art`
/// entsteht hier nicht.
///
/// Eingefaerbt wird der Quelltext **nicht** hier: das gehoert hinter die
/// Endbedingung von L7 und damit in die Ansicht, denn `syntect` ist mit
/// 0,3 MB/s zu langsam, um darauf zu warten.
fn text_als_inhalt(pfad: &Path, text: String, typ: Dateityp, tafel: Tafel) -> Inhalt {
    match hervorhebung::art(Some(pfad), typ) {
        Darstellungsart::Markdown => Inhalt::Markdown(Box::new(markdown::rendern(
            &text,
            tafel,
            Lesart::von_dateityp(typ),
        ))),
        Darstellungsart::Code | Darstellungsart::EinfacherText => Inhalt::Text(text),
    }
}

/// Bereitet die angelesenen Bytes einer Datei aus JSON-Zeilen als Text auf
/// ([`jsonzeilen::aufbereiten`]); `None`, wenn sie kein UTF-8 sind.
///
/// **Ueber [`TEXTGRENZE`] wird angelesen und nicht abgewiesen**, anders als
/// bei jeder anderen Textdatei: ein Protokoll aus JSON-Zeilen ist gewoehnlich
/// groesser als 1 MB, und sein Anfang ist eine vollstaendige Auskunft, weil
/// jede Zeile fuer sich steht. Der Rufer liest hoechstens `TEXTGRENZE + 1`
/// Bytes; das eine Byte mehr sagt, ob gekuerzt ist, ohne eine zweite Frage
/// nach der Groesse, die zwischen `lstat(2)` und dem Lesen veralten koennte.
/// Gekuerzt wird an das letzte Zeilenende vor der Grenze, sodass kein
/// angeschnittener Datensatz als ungueltig erscheint und kein mehrbytiges
/// UTF-8-Zeichen zerschnitten wird (ein `\n` steht nie mitten in einem).
fn jsonzeilen_aus_bytes(mut bytes: Vec<u8>) -> Option<String> {
    let gekuerzt = bytes.len() as u64 > TEXTGRENZE;
    if gekuerzt {
        bytes.truncate(TEXTGRENZE as usize);
        let bis = bytes
            .iter()
            .rposition(|&b| b == b'\n')
            .map_or(0, |stelle| stelle + 1);
        bytes.truncate(bis);
    }
    let text = String::from_utf8(bytes).ok()?;
    Some(jsonzeilen::aufbereiten(
        &text,
        gekuerzt.then_some(TEXTGRENZE / (1024 * 1024)),
    ))
}

/// Bereitet die angelesenen Bytes einer CSV- oder TSV-Datei als
/// ausgerichteten Text auf ([`trenntextvorschau::aufbereiten_aus`], E17), oder als
/// den Text, der dasteht, wenn daraus keine Tabelle wird; `None`, wenn sie
/// kein UTF-8 sind oder ueber der Grenze keine Tabelle ergeben.
///
/// **Ueber [`TEXTGRENZE`] wird angelesen und nicht abgewiesen**, wie bei
/// [`jsonzeilen_aus_bytes`] und mit demselben einen Byte mehr als Auskunft,
/// dass gekuerzt ist. Gekuerzt wird in drei Schritten: auf die Grenze, dann
/// zurueck an die letzte Zeichengrenze davor (ein unvollstaendiges Zeichen am
/// Ende ist der Schnitt, ein ungueltiges davor heisst „kein UTF-8“), dann an
/// das Ende des letzten vollstaendigen Satzes ([`vollstaendig_bis`]), mit
/// Ruecksicht auf Umbrueche in Anfuehrungszeichen. Das Trennzeichen waehlt
/// [`dialekt_erkennen`] vor dem letzten Schritt, weil dieser es braucht.
///
/// **Keine Tabelle wird daraus** bei einem offenen Anfuehrungszeichen, mehr
/// als [`trenntext::HOECHSTENS_SPALTEN`] Spalten oder keiner Zeile. Unter der
/// Grenze erscheint die Datei dann als Text wie vor diesem Paket
/// ([`text_als_inhalt`], eingefaerbt nach ihrer Endung); ueber ihr stuende ein
/// angeschnittener Text da, und es bleibt bei den Metadaten wie fuer jede
/// Textdatei ueber 1 MB.
///
/// **`endzeichen` sind die der Datei und nicht die der gelesenen Bytes**, also
/// die Eingabe von [`trenntext::Endzeichen::cr_als_satzende`] an derselben
/// Datei, an der der Editor sie fragt ([`endzeichen_der_datei`]); unter der
/// Grenze sind beide dasselbe.
fn trenntext_aus_bytes(
    bytes: Vec<u8>,
    endzeichen: trenntext::Endzeichen,
    art: trenntext::Art,
    pfad: &Path,
    typ: Dateityp,
    tafel: Tafel,
) -> Option<Inhalt> {
    trenntext_aus_bytes_von(
        bytes,
        endzeichen,
        art,
        trenntextvorschau::Herkunft::Datei,
        pfad,
        typ,
        tafel,
    )
}

/// [`trenntext_aus_bytes`] mit der Herkunft der Zeilen als Wert: eine Datei
/// wie dort, oder eine Tabelle einer SQLite-Datenbank, deren Kopfzeile
/// „Tabelle“ und ihre Zeilen sagt ([`trenntextvorschau::aufbereiten_aus`]).
/// Gelesen, gekuerzt und zerlegt wird fuer beide auf demselben Weg.
fn trenntext_aus_bytes_von(
    mut bytes: Vec<u8>,
    endzeichen: trenntext::Endzeichen,
    art: trenntext::Art,
    herkunft: trenntextvorschau::Herkunft,
    pfad: &Path,
    typ: Dateityp,
    tafel: Tafel,
) -> Option<Inhalt> {
    if bytes.len() as u64 <= TEXTGRENZE {
        let text = String::from_utf8(bytes).ok()?;
        // Dieselbe Eingabe wie im Editor: ein Text mit `\r` als einzigem
        // Satzende bekommt es als `\n` (`trenntext::lesbar`).
        let lesbar = trenntext::lesbar_nach(&text, endzeichen);
        let dialekt = dialekt_erkennen(art, &lesbar);
        let tabelle = trenntextvorschau::aufbereiten_aus(&lesbar, &dialekt, herkunft, None);
        return Some(match tabelle {
            Some(tabelle) => Inhalt::Trenntext(tabelle),
            None => text_als_inhalt(pfad, text, typ, tafel),
        });
    }
    bytes.truncate(TEXTGRENZE as usize);
    let gueltig = match std::str::from_utf8(&bytes) {
        Ok(_) => bytes.len(),
        // Ein Zeichen, das der Schnitt zerteilt hat; was davor steht, gilt.
        Err(fehler) if fehler.error_len().is_none() => fehler.valid_up_to(),
        Err(_) => return None,
    };
    bytes.truncate(gueltig);
    // An den Endzeichen der Datei und nicht an denen des Anfangs, damit ein
    // `\n` hinter der Grenze dieselbe Antwort gibt wie im Editor.
    let mut angelesen =
        trenntext::lesbar_nach(std::str::from_utf8(&bytes).ok()?, endzeichen).into_owned();
    let dialekt = dialekt_erkennen(art, &angelesen);
    let bis = vollstaendig_bis(angelesen.as_bytes(), dialekt.trennzeichen);
    angelesen.truncate(bis);
    trenntextvorschau::aufbereiten_aus(
        &angelesen,
        &dialekt,
        herkunft,
        Some(TEXTGRENZE / (1024 * 1024)),
    )
    .map(Inhalt::Trenntext)
}

/// Die Endzeichen einer Datei, von der `angelesen` der Anfang ist, gesammelt
/// bis zu der Grenze, bis zu der der Editor liest; laeuft auf dem Faden der
/// Vorschau.
///
/// **Eine Datei bis [`TEXTGRENZE`] ist ganz gelesen**, und ein `\n` im Anfang
/// entscheidet die Regel endgueltig; in beiden Faellen bleibt es bei den
/// gelesenen Bytes. Allein eine groessere Datei ohne `\n` im Anfang wird ein
/// zweites Mal gelesen, bis zur Editorgrenze und durch dieselbe Tuer
/// ([`anlesen`]): erst dann sagt die Regel dasselbe wie im Editor, der die
/// ganze Datei fragt (`krk_core::text::datei::trenntext_oeffnen`). Eine Datei
/// ueber der Editorgrenze oeffnet der Editor nicht; fuer sie entscheiden ihre
/// ersten 16 MB. Scheitert das zweite Lesen, bleibt es beim Anfang.
///
/// Das zweite Lesen kostet bis zu 16 MB auf diesem Faden, aber allein fuer
/// eine Datei ueber 1 MB, deren erstes MB kein `\n` traegt.
fn endzeichen_der_datei(pfad: &Path, angelesen: &[u8]) -> trenntext::Endzeichen {
    let anfang = trenntext::Endzeichen::von(angelesen);
    if angelesen.len() as u64 <= TEXTGRENZE || anfang.traegt_lf() {
        return anfang;
    }
    match anlesen(
        pfad,
        krk_core::text::datei::EDITORGRENZE,
        Platzhalterregel::Laden,
        &|| true,
    ) {
        Ok(ganz) => trenntext::Endzeichen::von(&ganz),
        Err(_) => anfang,
    }
}

/// Liest den Anfang einer Datei in einem lokalen Archiv und bereitet ihn auf
/// wie eine Datei derselben Endung auf der Platte; laeuft allein auf dem
/// Faden aus [`Ladevorgang::archiv_starten`] und braucht deshalb das Pfand.
///
/// **Dieselbe Lesegrenze wie lokal** ([`Leseart::grenze`]): gelesen wird
/// hoechstens ein Byte ueber sie, dann bricht der Empfang ab und der Strom
/// wird nicht weiter entpackt. Eine Datei aus JSON-Zeilen zeigt ueber der
/// Grenze ihren Anfang, jede andere ueber der Grenze die Angaben.
///
/// **Die Angaben (`ersatz`) erscheinen**, wenn der Eintrag nicht herauskommt
/// (verschluesselt, ein unbekanntes Verfahren, ein harter Verweis), wenn das
/// Archiv nicht mehr das gelesene ist, wenn die Daten kein UTF-8 sind und fuer
/// ein PDF: den Betrachter erreicht ein PDF mit seinen Metadaten, und die
/// Rechte und den Pfad, die sie tragen, hat eine Datei im Archiv nicht. Ein
/// Bild geht ohne Metadaten in die Ansicht, wie ein Bild aus der
/// Zwischenablage.
///
/// **In einer SQLite-Datenbank entscheidet nicht der Name, sondern die
/// Fundstelle** im Verzeichnis des geoeffneten [`Archivleser`]s
/// ([`leseart_in_der_datenbank`]): eine Tabelle heisst nicht `.tsv` und kann
/// `bild.png` heissen. Fuer jedes andere Format bleibt es bei
/// [`Leseart::von`] am Namen, vor dem Oeffnen, sodass ein PDF wie bisher kein
/// Verzeichnis lesen laesst.
///
/// **Ein Eintrag namens `secrets.txt` zeigt den Hinweis wie lokal**
/// ([`ist_geheimnisname`], in welchem Ordner des Archivs auch immer), gefragt
/// vor `Archivleser::oeffnen`: das Archiv wird dafuer nicht beruehrt. Eine
/// Tabelle dieses Namens in einer SQLite-Datenbank ist keine Datei und bleibt
/// sichtbar.
///
/// Neben dem Inhalt kommt der Name zurueck, nach dem der Tab den Eintrag
/// darstellt, wenn er nicht der des Eintrags ist (`Geladen::archivname`),
/// und ob der Tab sich das Ergebnis merken darf (`Geladen::merkbar`): nein
/// allein, wenn `Archivleser::oeffnen` oder das Lesen mit einem
/// voruebergehenden Fehler endet ([`voruebergehend`]). **Die Angaben nach
/// einem bleibenden Grund (PDF, kein UTF-8, ueber der Grenze, verschluesselt)
/// werden gemerkt**, sonst laese jede Auffrischung denselben Eintrag erneut,
/// und ueber die `-shm` einer WAL-Datenbank kaeme die Schleife aus Issue
/// `261024-2113-die-vorschau-einer-wal-tabelle-loest-ueber-die-shm-ihre-eigene-auffrischung-aus.md`
/// zurueck (Issue
/// `261025-0031-nach-einem-lesefehler-laedt-die-vorschau-denselben-archiveintrag-bei-gleicher-kennung-nie-wieder.md`).
fn archiveintrag_laden(
    pfand: &Fernfaden,
    ort: &Archivort,
    tafel: Tafel,
    ersatz: String,
    abbruch: Arc<AtomicBool>,
) -> Eintragsergebnis {
    let name = PathBuf::from(ort.innen.name().unwrap_or_default());
    let datenbank = match ort.zugang.format() {
        Archivformat::Sqlite => true,
        Archivformat::Zip | Archivformat::Tar | Archivformat::TarGz | Archivformat::Gz => false,
    };
    if !datenbank && ist_geheimnisname(&name) {
        return Eintragsergebnis::ersatz(geheimnishinweis_im_archiv().to_owned(), true);
    }
    if !datenbank && Leseart::von(&name) == Leseart::Pdf {
        return Eintragsergebnis::ersatz(ersatz, true);
    }
    let mut leser = match Archivleser::oeffnen(pfand, Arc::clone(&ort.zugang), abbruch) {
        Ok(leser) => leser,
        Err(fehler) => return Eintragsergebnis::ersatz(ersatz, !voruebergehend(&fehler)),
    };
    let (art, herkunft, darstellung) = if datenbank {
        let fundstelle = leser
            .verzeichnis()
            .eintrag(&ort.innen)
            .map(|eintrag| eintrag.fundstelle);
        leseart_in_der_datenbank(fundstelle, &name)
    } else {
        (
            Leseart::von(&name),
            trenntextvorschau::Herkunft::Datei,
            None,
        )
    };
    if art == Leseart::Pdf {
        return Eintragsergebnis::ersatz(ersatz, true);
    }
    // Eingefaerbt und benannt wird nach dem Darstellungsnamen, also eine
    // Sicht als `<name>.sql`.
    let anzeigename = darstellung.clone().unwrap_or_else(|| name.clone());
    let grenze = art.grenze();
    let mut bytes = Vec::new();
    let mut voll = false;
    let ergebnis = leser.lesen(pfand, &ort.innen, |block| {
        let platz = usize::try_from(grenze + 1)
            .unwrap_or(usize::MAX)
            .saturating_sub(bytes.len());
        bytes.extend_from_slice(&block[..block.len().min(platz)]);
        voll = bytes.len() as u64 > grenze;
        if voll {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    });
    match ergebnis {
        Ok(_) => {}
        // Den Abbruch hat der Empfang selbst ausgeloest, weil die Grenze
        // erreicht ist; jeder andere Abbruch kommt von der Marke.
        Err(Lesefehler::Abgebrochen) if voll => {}
        Err(fehler) => return Eintragsergebnis::ersatz(ersatz, !voruebergehend(&fehler)),
    }
    let inhalt = match art {
        Leseart::Bild if !voll => Some(Inhalt::Bild {
            daten: Arc::new(bytes),
            metadaten: None,
        }),
        Leseart::Jsonzeilen => jsonzeilen_aus_bytes(bytes).map(Inhalt::Text),
        Leseart::Trenntext(art) => {
            // Der Editor oeffnet keinen Eintrag eines Archivs, und es gibt keine
            // zweite Antwort, mit der die Vorschau uebereinstimmen muesste:
            // entschieden wird am gelesenen Anfang.
            let endzeichen = trenntext::Endzeichen::von(&bytes);
            trenntext_aus_bytes_von(
                bytes,
                endzeichen,
                art,
                herkunft,
                &anzeigename,
                Dateityp::von_pfad(&anzeigename),
                tafel,
            )
        }
        Leseart::Text if !voll => String::from_utf8(bytes).ok().map(|text| {
            text_als_inhalt(&anzeigename, text, Dateityp::von_pfad(&anzeigename), tafel)
        }),
        Leseart::Bild | Leseart::Pdf | Leseart::Text => None,
    };
    match inhalt {
        Some(inhalt) => Eintragsergebnis {
            inhalt,
            archivname: darstellung,
            merkbar: true,
        },
        None => Eintragsergebnis::ersatz(ersatz, true),
    }
}

/// Ob ein Fehler beim Oeffnen oder Lesen eines Archiveintrags voruebergehend
/// ist, sodass dieselbe Auswahl im unveraenderten Archiv beim naechsten Mal
/// gelingen kann: die Sperre eines Schreibers (`Belegt`), ein Fehler des
/// Systems an der Datei (`Lesen`), ein Archiv, das waehrend des Lesens ein
/// anderes wurde, und ein Abbruch. Jeder andere Grund haengt am Eintrag oder
/// am Archiv selbst und bleibt, bis sich die Kennung aendert. Vollstaendig
/// ueber [`Lesefehler`] und [`Verzeichnisfehler`] und ohne Auffangzweig.
fn voruebergehend(fehler: &Lesefehler) -> bool {
    match fehler {
        Lesefehler::Abgebrochen | Lesefehler::VonAussenVeraendert(_) | Lesefehler::Lesen(_) => true,
        Lesefehler::Verzeichnis(verzeichnisfehler) => match verzeichnisfehler {
            Verzeichnisfehler::Abgebrochen
            | Verzeichnisfehler::Belegt
            | Verzeichnisfehler::Lesen(_) => true,
            Verzeichnisfehler::KeineDatei
            | Verzeichnisfehler::Ungueltig(_)
            | Verzeichnisfehler::ZuGross => false,
        },
        Lesefehler::Fehlt(_)
        | Lesefehler::KeineDaten
        | Lesefehler::Unlesbar(_)
        | Lesefehler::Ungueltig(_) => false,
    }
}

/// Wie die Vorschau einen Eintrag einer SQLite-Datenbank liest, an seiner
/// Fundstelle (Schritt 7 des Plans
/// `261023-1507-plan-sqlite-datenbanken-im-dateifenster-und-in-der-vorschau.md`):
/// eine Tabelle als TSV mit ihrer Zeilenzahl aus dem Verzeichnis, eine Sicht
/// als Text mit dem Dateityp von `<name>.sql`, denn sie wird nicht ausgefuehrt
/// und liefert ihren SQL-Text (Entscheid
/// `261023-1340-zeigt-krk-sichten-einer-sqlite-datenbank-oder-nur-ihren-sql-text.md`).
///
/// Die Fundstellen der anderen Formate kommen in einer Datenbank nicht vor;
/// fuer sie und fuer einen Eintrag, den das Verzeichnis nicht mehr fuehrt,
/// bleibt es beim Namen, und das Lesen meldet dann, was fehlt.
fn leseart_in_der_datenbank(
    fundstelle: Option<Fundstelle>,
    name: &Path,
) -> (Leseart, trenntextvorschau::Herkunft, Option<PathBuf>) {
    match fundstelle {
        Some(Fundstelle::SqliteTabelle { zeilen }) => (
            Leseart::Trenntext(trenntext::Art::Tsv),
            trenntextvorschau::Herkunft::Tabelle { zeilen },
            None,
        ),
        Some(Fundstelle::SqliteSicht) => {
            let mut sql = name.as_os_str().to_owned();
            sql.push(".sql");
            (
                Leseart::Text,
                trenntextvorschau::Herkunft::Datei,
                Some(PathBuf::from(sql)),
            )
        }
        Some(
            Fundstelle::Zip(_)
            | Fundstelle::Tar { .. }
            | Fundstelle::GzGanz
            | Fundstelle::Erschlossen,
        )
        | None => (Leseart::von(name), trenntextvorschau::Herkunft::Datei, None),
    }
}

/// Die Endung des Pfades in Kleinschreibung, oder keine.
///
/// Die Stelle, an der die Gross- und Kleinschreibung der PDF-Endung faellt
/// (A10 der Runde 20); [`ist_pdfpfad`] vergleicht gegen ihr Ergebnis. Fuer die
/// Bildendungen faellt sie in `krk_core::bild::ist_fotoname`, das
/// [`ist_bildpfad`] fragt.
fn endung_klein(pfad: &Path) -> Option<String> {
    pfad.extension()
        .map(|endung| endung.to_string_lossy().to_ascii_lowercase())
}

/// Ob der Pfad auf eines der gaengigen Bildformate endet (C6).
///
/// Die Liste steht im Kern, `krk_core::bild::ENDUNGEN`; ein Format, das die
/// Dekodierung dann doch nicht nimmt, faellt in der Ansicht auf die Metadaten
/// zurueck, die jede [`Inhalt::Bild`]-Meldung dafuer mitfuehrt.
fn ist_bildpfad(pfad: &Path) -> bool {
    pfad.file_name()
        .is_some_and(|name| krk_core::bild::ist_fotoname(&name.to_string_lossy()))
}

/// Ob der Pfad auf `pdf` endet und damit den Betrachter erreicht.
fn ist_pdfpfad(pfad: &Path) -> bool {
    endung_klein(pfad).is_some_and(|endung| endung == PDFENDUNG)
}

/// Der Unix-Modus des Eintrags.
#[cfg(unix)]
fn modus_von(roh: &std::fs::Metadata) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    roh.permissions().mode()
}

/// Die Eintragsart, in der Sprache von S2.
fn typ_von(roh: &std::fs::Metadata) -> Typ {
    let art = roh.file_type();
    if art.is_symlink() {
        Typ::Verknuepfung
    } else if art.is_dir() {
        Typ::Ordner
    } else {
        Typ::Datei
    }
}

/// Die Rechte in der Schreibweise von `ls -l`, ohne das fuehrende Typzeichen.
///
/// Reines Rust und deshalb hier und nicht in der Ansicht: die Zeile ist ohne
/// Fenster pruefbar. Die Sonderbits erscheinen wie bei `ls`: setuid und
/// setgid als `s` beziehungsweise `S` auf der Ausfuehrstelle, das Sticky-Bit
/// als `t` beziehungsweise `T`.
#[must_use]
pub fn rechte_text(modus: u32) -> String {
    let mut zeichen = String::with_capacity(9);
    let gruppen = [
        (modus >> 6 & 0o7, modus & 0o4000 != 0, 's'),
        (modus >> 3 & 0o7, modus & 0o2000 != 0, 's'),
        (modus & 0o7, modus & 0o1000 != 0, 't'),
    ];
    for (bits, sonderbit, sonderzeichen) in gruppen {
        zeichen.push(if bits & 0o4 != 0 { 'r' } else { '-' });
        zeichen.push(if bits & 0o2 != 0 { 'w' } else { '-' });
        let ausfuehrbar = bits & 0o1 != 0;
        zeichen.push(match (sonderbit, ausfuehrbar) {
            (true, true) => sonderzeichen,
            (true, false) => sonderzeichen.to_ascii_uppercase(),
            (false, true) => 'x',
            (false, false) => '-',
        });
    }
    zeichen
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use krk_core::heimordner::Heimordner;

    use super::*;
    use crate::pruefordner::Pruefordner;

    /// [`super::laden`] fuer die Proben, die eine lokale Datei ohne
    /// Abbruchmarke lesen: mit der Cloudregel des Betriebs, einem `weiter`,
    /// das nie nein sagt, und ohne Empfaenger fuer eine vorlaeufige Meldung.
    ///
    /// **Ein Schatten mit demselben Namen**, damit die Proben dieses Moduls
    /// weiter `laden(pfad, tafel, profile)` schreiben; er verdeckt den
    /// Namen aus `use super::*` allein in diesem Modul. Ohne Abbruch liefert
    /// `laden` immer einen Inhalt.
    fn laden(pfad: &Path, tafel: Tafel, profile: &Profile) -> Inhalt {
        let regel = Cloudregel::betrieb();
        let umstand = Ladeumstand {
            regel: &regel,
            weiter: &|| true,
            vorlaeufig: &|_| {},
        };
        super::laden(pfad, tafel, profile, &umstand)
            .expect("ohne Abbruch liefert laden einen Inhalt")
    }

    /// Fuellt den aktiven Tab ohne Arbeitsfaden.
    fn text_zeigen(modell: &mut Vorschaumodell, text: &str) {
        modell.zwischenablage_anzeigen(Zwischenablageinhalt::Text(text.to_owned()));
    }

    #[test]
    fn ein_neues_vorschaufenster_hat_einen_leeren_tab() {
        let modell = Vorschaumodell::neu();
        assert_eq!(modell.zahl(), 1);
        assert_eq!(*modell.aktiver_inhalt(), Inhalt::Leer);
    }

    /// Das Halteverhalten aus dem Zustandsdiagramm des Specs: ein inaktiver
    /// Tab behaelt seinen Inhalt, und die Rueckkehr zeigt ihn unveraendert.
    #[test]
    fn ein_inaktiver_tab_behaelt_seinen_inhalt() {
        let mut modell = Vorschaumodell::neu();
        text_zeigen(&mut modell, "erster Inhalt");
        modell.oeffnen();
        text_zeigen(&mut modell, "zweiter Inhalt");
        assert!(modell.waehlen(0));
        assert_eq!(
            *modell.aktiver_inhalt(),
            Inhalt::Text("erster Inhalt".to_owned()),
            "die Rueckkehr zeigt genau den Inhalt beim Verlassen"
        );
        // Eine neue Quelle ersetzt den Inhalt des aktiven Tabs, der inaktive
        // bleibt stehen.
        text_zeigen(&mut modell, "dritter Inhalt");
        assert!(modell.waehlen(1));
        assert_eq!(
            *modell.aktiver_inhalt(),
            Inhalt::Text("zweiter Inhalt".to_owned())
        );
    }

    #[test]
    fn der_naechste_und_der_vorige_tab_laufen_um() {
        let mut modell = Vorschaumodell::neu();
        modell.oeffnen();
        modell.oeffnen();
        assert_eq!(modell.aktive_stelle(), 2);
        assert!(modell.naechster());
        assert_eq!(
            modell.aktive_stelle(),
            0,
            "der letzte laeuft auf den ersten"
        );
        assert!(modell.voriger());
        assert_eq!(
            modell.aktive_stelle(),
            2,
            "der erste laeuft auf den letzten"
        );
    }

    #[test]
    fn das_schliessen_des_letzten_tabs_laesst_das_fenster_stehen() {
        let mut modell = Vorschaumodell::neu();
        text_zeigen(&mut modell, "Inhalt");
        assert!(modell.schliessen());
        assert_eq!(modell.zahl(), 1, "das Vorschaufenster bleibt bestehen");
        assert_eq!(*modell.aktiver_inhalt(), Inhalt::Leer);
        assert!(
            !modell.schliessen(),
            "ein leerer letzter Tab aendert nichts"
        );
    }

    #[test]
    fn das_schliessen_ruecht_die_aktive_stelle_nach() {
        let mut modell = Vorschaumodell::neu();
        modell.oeffnen();
        modell.oeffnen();
        assert_eq!(modell.aktive_stelle(), 2);
        assert!(modell.schliessen());
        assert_eq!(modell.zahl(), 2);
        assert_eq!(modell.aktive_stelle(), 1, "der letzte Tab war aktiv");
    }

    #[test]
    fn die_leere_zwischenablage_sagt_das_ausdruecklich() {
        let mut modell = Vorschaumodell::neu();
        modell.zwischenablage_anzeigen(Zwischenablageinhalt::Leer);
        assert_eq!(
            *modell.aktiver_inhalt(),
            Inhalt::Hinweis("Die Zwischenablage ist leer.".to_owned()),
            "C10: keine leere Flaeche"
        );
        assert_eq!(modell.titel()[0], "Zwischenablage");
    }

    /// Ein Bild ueber der Grenze wird benannt und nicht gezeigt.
    ///
    /// Geprueft wird die Zuordnung im Modell; dass die Groesse vor dem Kopieren
    /// erhoben wird, entscheidet `appkit/zwischenablage.rs`, wo kein Pruefcode
    /// hinkommt.
    #[test]
    fn ein_bild_ueber_der_bildgrenze_erscheint_als_hinweis() {
        let mut modell = Vorschaumodell::neu();
        modell.zwischenablage_anzeigen(Zwischenablageinhalt::BildZuGross(100 * 1024 * 1024));
        assert_eq!(
            *modell.aktiver_inhalt(),
            Inhalt::Hinweis(
                "Das Bild in der Zwischenablage ist 100 MB groß. \
                 Die Vorschau zeigt Bilder bis 64 MB."
                    .to_owned()
            ),
            "C10: der Nutzer erfaehrt, warum sein Bild fehlt"
        );
        assert_eq!(modell.titel()[0], "Zwischenablage");
    }

    #[test]
    fn eine_textdatei_erscheint_mit_ihrem_inhalt() {
        let ordner = Pruefordner::neu("text");
        let pfad = ordner.pfad().join("notiz.txt");
        std::fs::write(&pfad, "Erste Zeile\nZweite").expect("Probendatei");
        assert_eq!(
            laden(&pfad, Tafel::Hell, &Profile::default()),
            Inhalt::Text("Erste Zeile\nZweite".to_owned())
        );
    }

    /// Ein Pruef-krkhome: `zuhause/krkhome` als Verweis auf `ziel`, mit
    /// `tasks.txt` und einer `notes.txt` aus der Zeit, als sie eine
    /// Eintragsdatei war; geliefert werden die geschriebene und die
    /// aufgeloeste Form.
    fn pruef_krkhome(ordner: &Pruefordner) -> (PathBuf, PathBuf) {
        let zuhause = ordner.ordner("zuhause");
        let ziel = ordner.ordner("ziel");
        let geschrieben = zuhause.join(krk_core::heimordner::ORDNERNAME);
        std::os::unix::fs::symlink(&ziel, &geschrieben).expect("der Verweis laesst sich anlegen");
        std::fs::write(ziel.join("notes.txt"), NOTIZBESTAND).expect("notes.txt");
        std::fs::write(
            ziel.join("tasks.txt"),
            "- [ ] offen\n- [x] erledigt\nfremd\n",
        )
        .expect("tasks.txt");
        (geschrieben, ziel)
    }

    /// Eine `notes.txt`, wie die Fassungen bis zum 261111 sie fuehrten, mit
    /// einer Zeile, die als Eintragsdatei ein Kaestchen bekaeme.
    const NOTIZBESTAND: &str = "## Einkauf\n- [ ] Brot\n";

    /// Der gerenderte Text, oder ein Abbruch mit dem, was statt dessen kam.
    fn gerenderter_text(inhalt: Inhalt) -> String {
        match inhalt {
            Inhalt::Markdown(gerendert) => gerendert.text,
            anderes => panic!("erwartet war Markdown, gekommen ist {anderes:?}"),
        }
    }

    /// C4.1: `tasks.txt` im erkannten Ordner kommt als Markdown mit Kaestchen,
    /// ueber die geschriebene und ueber die aufgeloeste Form; **seit dem 261202
    /// auch eine gleichnamige Datei daneben**, denn die Darstellung von
    /// `tasks.txt` haengt am Namen und nicht am Ort. **C3.3 des Spec
    /// `261111-0809-spec-menue-navigation-und-notizordner-mit-minutes.md`:
    /// `notes.txt` erscheint im erkannten Ordner wie jede andere Textdatei**,
    /// Byte fuer Byte und ohne Kaestchen, ueber beide Formen.
    #[test]
    fn tasks_txt_kommt_im_heimordner_gerendert_und_notes_txt_als_text() {
        let ordner = Pruefordner::neu("eintraege-gerendert");
        let (geschrieben, ziel) = pruef_krkhome(&ordner);
        for basis in [&geschrieben, &ziel] {
            let notizen = laden(&basis.join("notes.txt"), Tafel::Hell, &Profile::default());
            assert_eq!(
                notizen,
                Inhalt::Text(NOTIZBESTAND.to_owned()),
                "notes.txt unter {}",
                basis.display()
            );
            let aufgaben = laden(&basis.join("tasks.txt"), Tafel::Hell, &Profile::default());
            assert_eq!(gerenderter_text(aufgaben), "☐ offen\n☑ erledigt\nfremd");
        }
        let daneben = ordner.datei("tasks.txt", "- [ ] offen\n");
        assert_eq!(
            gerenderter_text(laden(&daneben, Tafel::Hell, &Profile::default())),
            "☐ offen",
            "eine gleichnamige Datei in einem anderen Ordner kommt ebenso gerendert"
        );
    }

    /// H2.12, seit dem 261215 umgekehrt: am eingestellten Ort und am alten
    /// Vorgabeort gilt dasselbe, weil beide Regeln am Namen haengen.
    /// `tasks.txt` kommt gerendert, und `secrets.txt` zeigt den Hinweis statt
    /// ihres Inhalts.
    #[test]
    fn die_regeln_gelten_am_eingestellten_ort_und_am_alten() {
        let ordner = Pruefordner::neu("eintraege-anderswo");
        let (alt, _) = pruef_krkhome(&ordner);
        let anderswo = ordner.ordner("anderswo");
        std::fs::write(anderswo.join("tasks.txt"), "- [ ] Brot\n").expect("tasks.txt");
        std::fs::write(anderswo.join("secrets.txt"), "klar\n").expect("secrets.txt");
        std::fs::write(alt.join("secrets.txt"), "klar\n").expect("secrets.txt");

        let lies = |pfad: &Path| laden(pfad, Tafel::Hell, &Profile::default());
        assert_eq!(
            gerenderter_text(lies(&anderswo.join("tasks.txt"))),
            "☐ Brot"
        );
        assert_eq!(
            gerenderter_text(lies(&alt.join("tasks.txt"))),
            "☐ offen\n☑ erledigt\nfremd"
        );
        assert_eq!(
            lies(&anderswo.join("secrets.txt")),
            Inhalt::Hinweis(geheimnishinweis().to_owned())
        );
        assert_eq!(
            lies(&alt.join("secrets.txt")),
            Inhalt::Hinweis(geheimnishinweis().to_owned())
        );
    }

    /// Seit dem 261202: eine `tasks.txt` in einem Pruefordner ausserhalb jedes
    /// Notizordners kommt mit Kaestchen; eine
    /// `Tasks.txt` daneben bleibt Text.
    #[test]
    fn tasks_txt_ausserhalb_des_heimordners_kommt_mit_kaestchen() {
        let ordner = Pruefordner::neu("tasks-anderswo");
        let anderswo = ordner.ordner("projekt");
        let aufgaben = anderswo.join("tasks.txt");
        std::fs::write(&aufgaben, "- [ ] offen\n- [x] erledigt\n").expect("tasks.txt");
        // In einem eigenen Ordner, weil ein Volume ohne Unterscheidung von
        // Gross- und Kleinschreibung beide Namen als eine Datei fuehrt.
        let gross = ordner.ordner("gross").join("Tasks.txt");
        std::fs::write(&gross, "- [ ] offen\n").expect("Tasks.txt");
        assert_eq!(
            gerenderter_text(laden(&aufgaben, Tafel::Hell, &Profile::default())),
            "☐ offen\n☑ erledigt"
        );
        assert_eq!(
            laden(&gross, Tafel::Hell, &Profile::default()),
            Inhalt::Text("- [ ] offen\n".to_owned())
        );
    }

    /// C4.2: eine `.md` mit `- [ ]` an einem anderen Ort bekommt keine
    /// Kaestchen, und eine `.md` im Heimordner ebenso nicht.
    #[test]
    fn eine_markdown_datei_anderswo_bleibt_ohne_kaestchen() {
        let ordner = Pruefordner::neu("md-ohne-kaestchen");
        let (geschrieben, _) = pruef_krkhome(&ordner);
        let anderswo = ordner.datei("liste.md", "- [ ] a\n- [x] b\n");
        let im_heim = geschrieben.join("liste.md");
        std::fs::write(&im_heim, "- [ ] a\n- [x] b\n").expect("liste.md");
        for pfad in [anderswo, im_heim] {
            assert_eq!(
                gerenderter_text(laden(&pfad, Tafel::Hell, &Profile::default())),
                "• [ ] a\n• [x] b",
                "{}",
                pfad.display()
            );
        }
    }

    /// C4.3: die Vorschau schreibt weder `tasks.txt` noch `notes.txt`. Gemessen an
    /// Bytes und Aenderungszeit vor und nach dem Laden.
    #[test]
    fn das_laden_laesst_beide_eintragsdateien_unberuehrt() {
        let ordner = Pruefordner::neu("eintraege-unberuehrt");
        let (geschrieben, ziel) = pruef_krkhome(&ordner);
        let stand = |name: &str| {
            let pfad = ziel.join(name);
            let bytes = std::fs::read(&pfad).expect("lesbar");
            let zeit = std::fs::metadata(&pfad)
                .and_then(|daten| daten.modified())
                .expect("Aenderungszeit");
            (bytes, zeit)
        };
        let vorher = [stand("notes.txt"), stand("tasks.txt")];
        for name in ["notes.txt", "tasks.txt"] {
            let _ = laden(&geschrieben.join(name), Tafel::Hell, &Profile::default());
        }
        assert_eq!([stand("notes.txt"), stand("tasks.txt")], vorher);
    }

    /// Eine fruehere Termindatei mit Vorspann, drei Terminen ausser der Reihe
    /// und einer ungueltigen Kopfzeile, ohne Schlussumbruch.
    const TERMINDATEI: &str = "Vorspann\n\n## 261003\nDrei\n\n## xyz\nKaputt\n\n\
                               ## 261001 09:30\nEins\n\n## 261002\nZwei";

    /// C3.3 des Spec
    /// `261111-0809-spec-menue-navigation-und-notizordner-mit-minutes.md`:
    /// `appointments.md` ist im erkannten Notizordner gewoehnliches Markdown
    /// und kommt in der Reihenfolge der Datei, ueber die geschriebene und die
    /// aufgeloeste Form des Ordners gleich und genau wie dieselbe Datei
    /// anderswo. Bis zum 261111 ordnete die Vorschau sie im Notizordner nach
    /// dem Datum um.
    #[test]
    fn appointments_md_kommt_ueberall_in_dateireihenfolge() {
        let ordner = Pruefordner::neu("termine-dateireihenfolge");
        let (geschrieben, ziel) = pruef_krkhome(&ordner);
        std::fs::write(ziel.join("appointments.md"), TERMINDATEI).expect("appointments.md");
        let daneben = ordner.datei("appointments.md", TERMINDATEI);
        for pfad in [
            geschrieben.join("appointments.md"),
            ziel.join("appointments.md"),
            daneben,
        ] {
            assert_eq!(
                gerenderter_text(laden(&pfad, Tafel::Hell, &Profile::default())),
                "Vorspann\n\n261003\n\nDrei\n\nxyz\n\nKaputt\n\n261001 09:30\n\nEins\n\n261002\n\nZwei",
                "{}",
                pfad.display()
            );
        }
    }

    /// C3.6: die Vorschau schreibt nichts; Bytes, Groesse und Aenderungszeit
    /// einer `appointments.md` im Notizordner stehen nach dem Laden wie vorher.
    #[test]
    fn das_laden_laesst_die_termindatei_unberuehrt() {
        let ordner = Pruefordner::neu("termine-unberuehrt");
        let (geschrieben, ziel) = pruef_krkhome(&ordner);
        let pfad = ziel.join("appointments.md");
        std::fs::write(&pfad, TERMINDATEI).expect("appointments.md");
        let stand = || {
            let daten = std::fs::metadata(&pfad).expect("Metadaten");
            (
                std::fs::read(&pfad).expect("lesbar"),
                daten.len(),
                daten.modified().expect("Aenderungszeit"),
            )
        };
        let vorher = stand();
        let _ = laden(
            &geschrieben.join("appointments.md"),
            Tafel::Hell,
            &Profile::default(),
        );
        assert_eq!(stand(), vorher);
    }

    /// Legt eine Datei mit dem genannten Inhalt an und nimmt ihr jedes Recht
    /// (Modus `000`).
    ///
    /// **Der Modus ist der Beleg, dass nichts geoeffnet wurde**: jeder Versuch,
    /// die Datei zu lesen, scheiterte an ihm und endete in den Metadaten und
    /// nicht im Hinweis. Die Gegenprobe unter einem anderen Namen zeigt genau
    /// das.
    fn gesperrte_datei(pfad: &Path, inhalt: &[u8]) {
        use std::os::unix::fs::PermissionsExt;
        std::fs::write(pfad, inhalt).expect("Probendatei");
        std::fs::set_permissions(pfad, std::fs::Permissions::from_mode(0o000))
            .expect("der Modus 000 laesst sich setzen");
    }

    /// C7.9: die Vorschau zeigt fuer `secrets.txt` im erkannten Ordner den
    /// Hinweis und liest nichts, ueber die geschriebene und ueber die
    /// aufgeloeste Form, fuer eine gefuellte und fuer eine leere Datei.
    #[test]
    fn secrets_txt_im_heimordner_zeigt_den_hinweis_ohne_zu_lesen() {
        for (name, inhalt) in [
            ("secrets-gefuellt", b"KRKSEC geheimer Eintrag".as_slice()),
            ("secrets-leer", b"".as_slice()),
        ] {
            let ordner = Pruefordner::neu(name);
            let (geschrieben, ziel) = pruef_krkhome(&ordner);
            gesperrte_datei(&ziel.join("secrets.txt"), inhalt);
            for basis in [&geschrieben, &ziel] {
                assert_eq!(
                    laden(&basis.join("secrets.txt"), Tafel::Hell, &Profile::default()),
                    Inhalt::Hinweis(geheimnishinweis().to_owned()),
                    "{name} ueber {}",
                    basis.display()
                );
            }
        }
    }

    /// Eine `secrets.txt` zeigt an jedem Ort den Hinweis, im Klartext, leer
    /// und als Chiffrat, in jeder Schreibung und ohne gelesen zu werden (Modus
    /// `000`). Die Gegenprobe unter einem anderen Namen versucht zu lesen,
    /// scheitert am Modus und zeigt die Metadaten; der Hinweis kommt also
    /// nicht aus einem gescheiterten Lesen.
    #[test]
    fn jede_secrets_txt_zeigt_an_jedem_ort_den_hinweis_ohne_zu_lesen() {
        let ordner = Pruefordner::neu("secrets-anderswo");
        let hinweis = Inhalt::Hinweis(geheimnishinweis().to_owned());
        for (stelle, (name, inhalt)) in [
            ("secrets.txt", b"kein Chiffrat\n".as_slice()),
            ("Secrets.TXT", b"kein Chiffrat\n".as_slice()),
            ("SECRETS.txt", b"KRKSEC geheimer Eintrag".as_slice()),
            ("secrets.txt", b"".as_slice()),
        ]
        .into_iter()
        .enumerate()
        {
            // Je ein eigener Ordner, weil ein Volume ohne Unterscheidung von
            // Gross- und Kleinschreibung die Namen als eine Datei fuehrt.
            let pfad = ordner.ordner(&format!("ort-{stelle}")).join(name);
            gesperrte_datei(&pfad, inhalt);
            assert_eq!(
                laden(&pfad, Tafel::Hell, &Profile::default()),
                hinweis,
                "{}",
                pfad.display()
            );
        }
        let lesbar = ordner.datei("secrets.txt", "kein Chiffrat\n");
        assert_eq!(laden(&lesbar, Tafel::Hell, &Profile::default()), hinweis);
        let verweis = ordner.ordner("verweis").join("secrets.txt");
        std::os::unix::fs::symlink(&lesbar, &verweis).expect("Verweis");
        assert_eq!(laden(&verweis, Tafel::Hell, &Profile::default()), hinweis);

        let anders = ordner.pfad().join("anders.txt");
        gesperrte_datei(&anders, b"kein Chiffrat\n");
        assert!(matches!(
            laden(&anders, Tafel::Hell, &Profile::default()),
            Inhalt::Metadaten { .. }
        ));
    }

    /// Ein Ordner namens `secrets.txt` ist keine Geheimnisdatei: er erscheint
    /// wie jeder Ordner, und [`Vorschaumodell::aktive_adresse`] haelt ihn fuer
    /// einen.
    #[test]
    fn ein_ordner_namens_secrets_txt_erscheint_als_ordner() {
        let ordner = Pruefordner::neu("secrets-ordner");
        let pfad = ordner.ordner("secrets.txt");
        let mut modell = Vorschaumodell::neu();
        modell.datei_anzeigen(&pfad, Tafel::Hell, Arc::default());
        bis_geliefert(&mut modell);
        assert!(matches!(modell.aktiver_inhalt(), Inhalt::Metadaten { .. }));
        assert_eq!(modell.aktive_adresse(), Some((pfad, true)));
    }

    /// Ein Eintrag namens `secrets.txt` zeigt in einem Archiv jeden Formats
    /// den Hinweis, in jeder Schreibung und in jedem Ordner darin, und das
    /// Ergebnis wird gemerkt.
    #[test]
    fn secrets_txt_in_einem_archiv_zeigt_den_hinweis() {
        let ordner = Pruefordner::neu("archiv-secrets");
        let quelle = ordner.ordner("quelle");
        std::fs::create_dir(quelle.join("ordner")).expect("Unterordner");
        std::fs::write(quelle.join("ordner/Secrets.txt"), "klar\n").expect("Probendatei");
        std::fs::write(quelle.join("ordner/offen.txt"), "offen\n").expect("Probendatei");
        std::fs::write(quelle.join("secrets.txt"), "klar\n").expect("Probendatei");
        let ordnerpfad = ordner.pfad();
        let packen = |programm: &str, argumente: &[&str]| {
            let stand = std::process::Command::new(programm)
                .current_dir(&quelle)
                .args(argumente)
                .status()
                .expect("das Packprogramm laeuft");
            assert!(stand.success(), "{programm} packt");
        };
        packen("/usr/bin/zip", &["-q", "-r", "../a.zip", "."]);
        packen(
            "/usr/bin/tar",
            &["-cf", "../a.tar", "ordner", "secrets.txt"],
        );
        packen(
            "/usr/bin/tar",
            &["-czf", "../a.tar.gz", "ordner", "secrets.txt"],
        );
        packen("/usr/bin/gzip", &["-k", "secrets.txt"]);

        let eintrag = |datei: PathBuf, format: Archivformat, glieder: &[&str]| {
            let mut angaben = archivdatei(&datei, format, glieder[0]);
            for glied in &glieder[1..] {
                angaben.ort = angaben.ort.kind(glied).expect("ein einzelner Name");
                angaben.angaben.name = (*glied).to_owned();
            }
            angaben
        };
        let hinweis = Inhalt::Hinweis(geheimnishinweis_im_archiv().to_owned());
        for (datei, format) in [
            ("a.zip", Archivformat::Zip),
            ("a.tar", Archivformat::Tar),
            ("a.tar.gz", Archivformat::TarGz),
        ] {
            let pfad = ordnerpfad.join(datei);
            for glieder in [["ordner", "Secrets.txt"].as_slice(), &["secrets.txt"]] {
                let modell = archiv_geladen(&eintrag(pfad.clone(), format, glieder));
                assert_eq!(*modell.aktiver_inhalt(), hinweis, "{datei} {glieder:?}");
            }
            // Der Nachbar kommt heraus, also ist das Archiv lesbar.
            let modell = archiv_geladen(&eintrag(pfad, format, &["ordner", "offen.txt"]));
            assert_eq!(
                *modell.aktiver_inhalt(),
                Inhalt::Text("offen\n".to_owned()),
                "{datei}"
            );
        }
        let modell = archiv_geladen(&archivdatei(
            &quelle.join("secrets.txt.gz"),
            Archivformat::Gz,
            "secrets.txt",
        ));
        assert_eq!(*modell.aktiver_inhalt(), hinweis, "gz");
    }

    /// Der Hinweis im Archiv kommt, **ohne dass der Leser geoeffnet wird**: an
    /// einem Archiv im Modus `000`, an dem `Archivleser::oeffnen` scheitert und
    /// ein anderer Name die Angaben zeigt.
    #[test]
    fn der_hinweis_im_archiv_oeffnet_das_archiv_nicht() {
        let ordner = Pruefordner::neu("archiv-secrets-gesperrt");
        let archiv = ordner.pfad().join("zu.zip");
        gesperrte_datei(&archiv, b"kein Zip");
        for (name, erwartet) in [
            ("Secrets.txt", geheimnishinweis_im_archiv()),
            ("anders.txt", "ANGABEN"),
        ] {
            let mut eintrag = archivdatei(&archiv, Archivformat::Zip, "ordner");
            eintrag.ort = eintrag.ort.kind(name).expect("ein einzelner Name");
            let modell = archiv_geladen(&eintrag);
            assert_eq!(
                *modell.aktiver_inhalt(),
                Inhalt::Hinweis(erwartet.to_owned()),
                "{name}"
            );
        }
    }

    /// Eine Tabelle namens `secrets.txt` in einer SQLite-Datenbank ist keine
    /// Datei und bleibt sichtbar.
    #[test]
    fn eine_tabelle_namens_secrets_txt_bleibt_sichtbar() {
        let ordner = Pruefordner::neu("sqlite-secrets");
        let datenbank = datenbank_anlegen(
            &ordner,
            "namen.db",
            "CREATE TABLE \"secrets.txt\" (a TEXT); INSERT INTO \"secrets.txt\" VALUES ('sichtbar');",
        );
        let modell = archiv_geladen(&archivdatei(
            &datenbank,
            Archivformat::Sqlite,
            "secrets.txt",
        ));
        let Inhalt::Trenntext(text) = modell.aktiver_inhalt() else {
            panic!("die Tabelle erscheint: {:?}", modell.aktiver_inhalt());
        };
        assert!(text.contains("sichtbar"), "{text}");
    }

    /// Der Hinweis traegt den Wortlaut mit Umlauten, wie jede Zeichenkette,
    /// die ein Mensch durch KRKs Oberflaeche liest, und nennt Taste und PIN.
    /// Gelesen ueber die Funktion dieser Datei, die in `cargo test` den
    /// deutschen Tabelleneintrag liefert; das Literal bleibt, weil die Probe
    /// den Wortlaut haelt.
    #[test]
    fn der_geheimnishinweis_nennt_f4_und_pin_mit_umlauten() {
        assert_eq!(
            geheimnishinweis(),
            "KRK zeigt den Inhalt von secrets.txt hier nicht. F4 öffnet die Datei im Editor mit der PIN."
        );
        // Im Archiv wirkt F4 nicht; der Satz nennt den Weg dahin.
        assert_eq!(
            geheimnishinweis_im_archiv(),
            "KRK zeigt den Inhalt von secrets.txt hier nicht. Kopiere die Datei aus dem \
             Archiv heraus und öffne sie dann mit F4."
        );
        // Auch eine Datei im Klartext bekommt ihn; er darf sie nicht
        // verschluesselt nennen.
        for falsch in ["oeffnet", "verschlüsselt"] {
            assert!(!geheimnishinweis().contains(falsch), "{falsch}");
            assert!(!geheimnishinweis_im_archiv().contains(falsch), "{falsch}");
        }
    }

    /// Die Frage nach dem Geheimnisnamen steht in [`laden`] vor jedem Zweig, der
    /// liest: vor der Zusammenfassung eines Ordners, vor `roh_lesen`, das
    /// jedes Lesen einer Datei traegt, und vor `aufbereiten`, das den Dateityp
    /// fragt. Die Proben oben messen es an einer Datei; diese haelt die
    /// Reihenfolge fuer jeden kuenftigen Zweig fest, der vor ihnen eingefuegt
    /// wuerde.
    ///
    /// **Blind** ist sie fuer einen Lesezweig unter einem Namen, den sie nicht
    /// kennt; die drei Nadeln sind die Lesewege, die `laden` heute hat.
    #[test]
    fn laden_fragt_den_geheimnisnamen_vor_jedem_lesen() {
        let (_, datei) = crate::quellbaum::quelldateien()
            .into_iter()
            .find(|(datei, _)| datei == "krk-ui/src/vorschaumodell.rs")
            .expect("diese Datei steht im Quellbaum");
        let kopf = concat!("fn la", "den(");
        let beginn = datei.find(kopf).expect("laden steht in dieser Datei");
        let rest = &datei[beginn..];
        let ende = rest.find("\n}\n").expect("der Rumpf von laden endet");
        let rumpf: String = crate::quellbaum::codezeilen(&rest[..ende])
            .collect::<Vec<_>>()
            .join("\n");
        let stelle = |nadel: &str| {
            rumpf
                .find(nadel)
                .unwrap_or_else(|| panic!("{nadel} steht nicht im Rumpf von laden"))
        };
        let frage = stelle(concat!("ist_geheim", "nisname(pfad)"));
        for leseweg in [
            concat!("zusammen", "fassen("),
            concat!("roh_", "lesen("),
            concat!("aufbe", "reiten("),
        ] {
            assert!(
                frage < stelle(leseweg),
                "die Frage nach dem Geheimnisnamen steht hinter {leseweg}"
            );
        }
    }

    /// Die drei Wege der Anzeige aus C4 der Runde 6, an drei Dateien.
    ///
    /// Entschieden werden sie von der **einen** vorhandenen Stelle,
    /// `hervorhebung::art`; die Probe misst, dass `laden` sie fragt und keine
    /// zweite Endungsliste fuehrt.
    #[test]
    fn die_drei_wege_der_anzeige_haengen_an_der_endung() {
        let ordner = Pruefordner::neu("wege");

        let markdown = ordner.pfad().join("notiz.md");
        std::fs::write(&markdown, "# Ueberschrift\n").expect("Probendatei");
        let Inhalt::Markdown(gerendert) = laden(&markdown, Tafel::Hell, &Profile::default()) else {
            panic!("eine .md-Datei wird gerendert");
        };
        assert_eq!(
            gerendert.text, "Ueberschrift",
            "das Doppelkreuz ist verschwunden"
        );

        // Quelltext bleibt der Text, der dasteht; eingefaerbt wird er erst in
        // der Ansicht, hinter der Endbedingung von L7.
        let quelltext = ordner.pfad().join("quelle.rs");
        std::fs::write(&quelltext, "fn main() {}\n").expect("Probendatei");
        assert_eq!(
            laden(&quelltext, Tafel::Hell, &Profile::default()),
            Inhalt::Text("fn main() {}\n".to_owned())
        );

        // Das dreizehnte Abnahmekriterium von C4: lokale HTML-Dateien bleiben
        // Quelltext und werden nicht gerendert.
        let html = ordner.pfad().join("seite.html");
        std::fs::write(&html, "<p>Hallo</p>\n").expect("Probendatei");
        assert_eq!(
            laden(&html, Tafel::Hell, &Profile::default()),
            Inhalt::Text("<p>Hallo</p>\n".to_owned())
        );
    }

    /// Eine Datei aus JSON-Zeilen kommt aufbereitet als Text und wird als
    /// JSON eingefaerbt; eine ungueltige Zeile laesst die Vorschau nicht
    /// scheitern.
    #[test]
    fn eine_jsonl_datei_kommt_eingerueckt_und_als_json_eingefaerbt() {
        let ordner = Pruefordner::neu("jsonl");
        for name in ["protokoll.jsonl", "STROM.NDJSON"] {
            let pfad = ordner.pfad().join(name);
            std::fs::write(&pfad, "{\"a\":[1,{}]}\nkein json\n").expect("Probendatei");
            let Inhalt::Text(text) = laden(&pfad, Tafel::Hell, &Profile::default()) else {
                panic!("{name} erscheint als Text");
            };
            assert_eq!(
                text,
                jsonzeilen::aufbereiten("{\"a\":[1,{}]}\nkein json\n", None)
            );
            assert!(text.starts_with("// ── 1 ──\n{\n  \"a\": [\n    1,\n    {}\n  ]\n}\n"));
            assert_eq!(
                hervorhebung::art(Some(&pfad), Dateityp::von_pfad(&pfad)),
                Darstellungsart::Code,
                "{name} wird eingefaerbt"
            );
        }
    }

    /// Ueber der Lesegrenze faellt eine Datei aus JSON-Zeilen nicht auf die
    /// Metadaten, sondern zeigt ihren Anfang bis zum letzten vollstaendigen
    /// Zeilenende und sagt, dass gekuerzt ist.
    #[test]
    fn eine_jsonl_datei_ueber_der_grenze_zeigt_ihren_anfang_mit_hinweis() {
        let ordner = Pruefordner::neu("jsonl-gross");
        let pfad = ordner.pfad().join("gross.jsonl");
        let zeile = "{\"n\":\"äöü\"}\n";
        let mal = (TEXTGRENZE as usize / zeile.len()) + 10;
        std::fs::write(&pfad, zeile.repeat(mal)).expect("Probendatei");
        let Inhalt::Text(text) = laden(&pfad, Tafel::Hell, &Profile::default()) else {
            panic!("eine grosse jsonl-Datei erscheint gekuerzt als Text");
        };
        let hinweis = satz(Text::VorschauJsonzeilenGekuerzt, &[("grenze", &1)]);
        assert!(text.starts_with(&format!("// {hinweis}\n\n// ── 1 ──\n")));
        let ganze = TEXTGRENZE as usize / zeile.len();
        assert!(text.contains(&format!("// ── {ganze} ──\n")));
        assert!(!text.contains(&format!("// ── {} ──", ganze + 1)));
        assert!(
            !text.contains(krk_core::sprache::text(Text::VorschauJsonzeileUngueltig)),
            "kein angeschnittener Datensatz erscheint als ungueltig"
        );
    }

    /// Wartet, bis der aktive Tab seinen Auftrag geliefert hat, hoechstens
    /// zehn Sekunden.
    fn bis_geliefert(modell: &mut Vorschaumodell) {
        let beginn = std::time::Instant::now();
        while modell.laedt_noch() {
            let _ = modell.einziehen();
            assert!(
                beginn.elapsed() < Duration::from_secs(10),
                "der Arbeitsfaden liefert nicht"
            );
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// Der Inhalt einer grossen Datei aus JSON-Zeilen: mehr als die
    /// Lesegrenze, jede Zeile ein Datensatz.
    fn grosse_jsonzeilen() -> String {
        let zeile = "{\"n\":\"äöü\",\"liste\":[1,2,{\"x\":null}]}\n";
        zeile.repeat(TEXTGRENZE as usize / zeile.len() + 10)
    }

    /// Datensatz `261018-0106-eine-jsonl-erscheint-nicht-in-der-vorschau.md`: der Weg, den die Auswahl einer lokalen
    /// `.jsonl` in der Oberflaeche nimmt, und nicht allein die Aufbereitung.
    /// `datei_anzeigen` startet den Arbeitsfaden, `einziehen` holt seine
    /// Meldung ab, und danach traegt der aktive Tab den aufbereiteten Text,
    /// den Pfad fuer die Einfaerbung und die Nummernspalte.
    ///
    /// **Diese Probe war vor der Arbeit am Defekt nicht rot**, und das ist
    /// ihre Aussage: der Weg zeigt eine `.jsonl` ueber und unter der Grenze
    /// und eine `.ndjson`. Was der Nutzer sah, lag nicht an diesem Weg,
    /// sondern daran, dass die Vorschau ausgeblendet war; der Datensatz
    /// fuehrt die Belege.
    #[test]
    fn die_auswahl_einer_jsonl_datei_zeigt_sie_ueber_den_arbeitsfaden() {
        let ordner = Pruefordner::neu("jsonl-weg");
        let gross = ordner.pfad().join("entries.jsonl");
        std::fs::write(&gross, grosse_jsonzeilen()).expect("Probendatei");
        let klein = ordner.pfad().join("strom.ndjson");
        std::fs::write(&klein, "{\"a\":1}\n\n{\"b\":[true]}\n").expect("Probendatei");
        for pfad in [&gross, &klein] {
            let mut modell = Vorschaumodell::neu();
            modell.datei_anzeigen(pfad, Tafel::Hell, Arc::default());
            bis_geliefert(&mut modell);
            let Inhalt::Text(text) = modell.aktiver_inhalt() else {
                panic!("{} erscheint nicht als Text", pfad.display());
            };
            assert_eq!(
                *modell.aktiver_inhalt(),
                laden(pfad, Tafel::Hell, &Profile::default())
            );
            assert!(text.contains("// ── 1 ──\n{\n"));
            assert_eq!(modell.aktiver_pfad().as_deref(), Some(pfad.as_path()));
            assert!(modell.zeigt_dateitext(), "die Nummernspalte steht");
            assert_eq!(
                hervorhebung::art(Some(pfad), Dateityp::von_pfad(pfad)),
                Darstellungsart::Code
            );
        }
    }

    /// Packt `dateien` (Name, Inhalt) mit `/usr/bin/zip` in `ziel`, auf
    /// Wunsch verschluesselt.
    fn zip_packen(
        ordner: &Pruefordner,
        ziel: &str,
        dateien: &[(&str, &[u8])],
        passwort: Option<&str>,
    ) -> PathBuf {
        let quelle = ordner.ordner(&format!("{ziel}-quelle"));
        for (name, inhalt) in dateien {
            std::fs::write(quelle.join(name), inhalt).expect("Probendatei");
        }
        let archiv = ordner.pfad().join(ziel);
        let mut befehl = std::process::Command::new("/usr/bin/zip");
        befehl.current_dir(&quelle).arg("-q");
        if let Some(passwort) = passwort {
            befehl.args(["-P", passwort]);
        }
        befehl.arg(&archiv);
        for (name, _) in dateien {
            befehl.arg(name);
        }
        assert!(befehl.status().expect("zip laeuft").success(), "zip packt");
        archiv
    }

    /// Die Beschreibung einer Datei `name` an der Wurzel des Archivs `datei`.
    fn archivdatei(
        datei: &Path,
        format: krk_core::archiv::Archivformat,
        name: &str,
    ) -> Archivangaben {
        let zugang = Arc::new(krk_core::archiv::Archivzugang::neu(
            datei.to_path_buf(),
            format,
        ));
        let ort = Archivort::wurzel(zugang)
            .kind(name)
            .expect("ein einzelner Name");
        Archivangaben {
            angaben: Fernangaben {
                name: name.to_owned(),
                ort: ort.to_string(),
                groesse: None,
                geaendert: None,
                typ: Typ::Datei,
            },
            ort,
        }
    }

    /// Zeigt `eintrag` in einem neuen Modell und wartet auf die Lieferung.
    fn archiv_geladen(eintrag: &Archivangaben) -> Vorschaumodell {
        let mut modell = Vorschaumodell::neu();
        modell.archiv_anzeigen(eintrag, "ANGABEN".to_owned(), Tafel::Hell);
        assert!(modell.laedt_noch(), "gelesen wird auf dem Arbeitsfaden");
        bis_geliefert(&mut modell);
        modell
    }

    /// Teil 2: eine `.jsonl` in einem Zip erscheint wie dieselbe Datei auf
    /// der Platte, ueber und unter der Lesegrenze; der Tab haelt keinen Pfad
    /// auf der Platte, aber den Namen fuer Einfaerbung und Nummernspalte.
    #[test]
    fn eine_jsonl_datei_im_zip_erscheint_wie_auf_der_platte() {
        let ordner = Pruefordner::neu("archiv-jsonl-zip");
        let gross = grosse_jsonzeilen();
        let klein = "{\"a\":[1,{}]}\nkein json\n";
        let archiv = zip_packen(
            &ordner,
            "daten.zip",
            &[
                ("gross.jsonl", gross.as_bytes()),
                ("klein.jsonl", klein.as_bytes()),
            ],
            None,
        );
        for (name, inhalt) in [("gross.jsonl", gross.as_str()), ("klein.jsonl", klein)] {
            let lokal = ordner.pfad().join(name);
            std::fs::write(&lokal, inhalt).expect("Vergleichsdatei");
            let modell = archiv_geladen(&archivdatei(
                &archiv,
                krk_core::archiv::Archivformat::Zip,
                name,
            ));
            assert_eq!(
                *modell.aktiver_inhalt(),
                laden(&lokal, Tafel::Hell, &Profile::default()),
                "{name} im Zip erscheint wie auf der Platte"
            );
            assert_eq!(modell.aktiver_pfad(), None, "kein Pfad auf der Platte");
            assert_eq!(modell.darstellungspfad(), Some(PathBuf::from(name)));
            assert!(modell.zeigt_dateitext(), "die Nummernspalte steht");
        }
    }

    /// Teil 2: eine `.jsonl.gz` ist ein Archiv mit einem Eintrag, und der
    /// erscheint aufbereitet; ueber der Grenze hoert das Entpacken auf.
    #[test]
    fn eine_jsonl_datei_in_einem_gz_erscheint_aufbereitet() {
        let ordner = Pruefordner::neu("archiv-jsonl-gz");
        let lokal = ordner.pfad().join("entries.jsonl");
        std::fs::write(&lokal, grosse_jsonzeilen()).expect("Probendatei");
        let stand = std::process::Command::new("/usr/bin/gzip")
            .arg("-k")
            .arg(&lokal)
            .status()
            .expect("gzip laeuft");
        assert!(stand.success(), "gzip packt");
        let archiv = ordner.pfad().join("entries.jsonl.gz");
        let zugang = Arc::new(krk_core::archiv::Archivzugang::neu(
            archiv.clone(),
            krk_core::archiv::Archivformat::Gz,
        ));
        let verzeichnis = krk_core::fern::faden("krk-probe".to_owned(), {
            let zugang = Arc::clone(&zugang);
            move |pfand| {
                zugang.verzeichnis(pfand, &AtomicBool::new(false)).map(|v| {
                    v.kinder(&krk_core::archiv::Innenpfad::wurzel()).map(|k| {
                        k.map(|e| e.innen.name().unwrap_or_default().to_owned())
                            .collect::<Vec<_>>()
                    })
                })
            }
        })
        .expect("Faden")
        .join()
        .expect("Faden endet")
        .expect("Verzeichnis");
        assert_eq!(verzeichnis, Some(vec!["entries.jsonl".to_owned()]));
        let modell = archiv_geladen(&archivdatei(
            &archiv,
            krk_core::archiv::Archivformat::Gz,
            "entries.jsonl",
        ));
        assert_eq!(
            *modell.aktiver_inhalt(),
            laden(&lokal, Tafel::Hell, &Profile::default())
        );
    }

    /// Was die Vorschau fuer eine kleine CSV mit Semikolon und Umlauten zeigt:
    /// den ausgerichteten Text aus [`trenntextvorschau::aufbereiten`], fuer
    /// `.csv`, `.TSV` und `.tab`, und ohne Nummernspalte daneben.
    #[test]
    fn eine_csv_erscheint_auf_der_platte_als_ausgerichteter_text() {
        let ordner = Pruefordner::neu("trenntext");
        for (name, inhalt, art) in [
            (
                "preise.csv",
                "Name;Preis\nÄpfel;1,50\n",
                trenntext::Art::Csv,
            ),
            (
                "PREISE.TSV",
                "Name\tPreis\nÄpfel\t1,50\n",
                trenntext::Art::Tsv,
            ),
            ("liste.tab", "a\tb\n", trenntext::Art::Tsv),
        ] {
            let pfad = ordner.pfad().join(name);
            std::fs::write(&pfad, inhalt).expect("Probendatei");
            let erwartet =
                trenntextvorschau::aufbereiten(inhalt, &dialekt_erkennen(art, inhalt), None)
                    .expect("eine Tabelle");
            assert_eq!(
                laden(&pfad, Tafel::Hell, &Profile::default()),
                Inhalt::Trenntext(erwartet),
                "{name}"
            );
        }
    }

    /// Eine CSV mit `\r` als einzigem Zeilenende zeigt die Vorschau mit zwei
    /// Zeilen, wie der Editor sie zeigt: beide geben dem Leser dieselbe
    /// Eingabe ueber `trenntext::lesbar`
    /// (`261019-0037-vorschau-und-editor-zerlegen-eine-csv-mit-einzelnem-cr-verschieden.md`).
    /// Ein einzelnes `\r` in einer Datei mit `\n` bleibt in beiden ein
    /// Zeichen des Feldes.
    #[test]
    fn eine_csv_mit_cr_als_zeilenende_zeigt_die_vorschau_wie_der_editor() {
        let ordner = Pruefordner::neu("trenntext-cr");
        let pfad = ordner.pfad().join("mac.csv");
        std::fs::write(&pfad, b"a;b\r1;2\r").expect("Probendatei");
        let stand = krk_core::text::datei::trenntext_oeffnen(&pfad)
            .expect("der Editor oeffnet sie")
            .stand;
        assert_eq!(stand, "a;b\n1;2\n", "der Editor haelt zwei Saetze");
        let erwartet = trenntextvorschau::aufbereiten(
            &stand,
            &dialekt_erkennen(trenntext::Art::Csv, &stand),
            None,
        )
        .expect("eine Tabelle");
        let Inhalt::Trenntext(gezeigt) = laden(&pfad, Tafel::Hell, &Profile::default()) else {
            panic!("die Vorschau zeigt eine Tabelle");
        };
        assert_eq!(gezeigt, erwartet);
        assert!(
            !gezeigt.contains('⏎'),
            "kein Satz traegt die Zeilenenden als Zeichen"
        );

        let gemischt = ordner.pfad().join("gemischt.csv");
        std::fs::write(&gemischt, b"a;b\nx\ry;2\n").expect("Probendatei");
        let stand = krk_core::text::datei::trenntext_oeffnen(&gemischt)
            .expect("der Editor oeffnet sie")
            .stand;
        let index = trenntext::indexieren(&stand, &dialekt_erkennen(trenntext::Art::Csv, &stand));
        assert_eq!(index.zeilenzahl(), 2, "das \\r teilt im Editor keinen Satz");
    }

    /// Eine CSV ueber [`TEXTGRENZE`] mit `\r` als Satzende entscheidet die
    /// Regel `trenntext::cr_als_satzende` in der Vorschau an derselben Datei
    /// wie im Editor
    /// (`261019-1122-die-vorschau-entscheidet-cr-als-satzende-am-ersten-megabyte-der-editor-an-der-ganzen-datei.md`).
    ///
    /// Mit einem `\n` hinter der Grenze ist der erste Satz des Editors laenger
    /// als die Grenze, und die Vorschau zeigt keinen Satz; bis zum 261019
    /// zeigte sie das erste MB als Zehntausende Saetze. Ohne `\n` zeigen beide
    /// Tabellen, und die Vorschau eine mit den Saetzen des Editors.
    #[test]
    fn eine_cr_csv_ueber_der_lesegrenze_entscheidet_die_regel_wie_der_editor() {
        let ordner = Pruefordner::neu("trenntext-cr-gross");
        let mut inhalt = Vec::new();
        let mut zeile = 0usize;
        while (inhalt.len() as u64) <= TEXTGRENZE + 4096 {
            inhalt.extend_from_slice(format!("zeile{zeile}\r").as_bytes());
            zeile += 1;
        }

        let nur_cr = ordner.pfad().join("nur-cr.csv");
        std::fs::write(&nur_cr, &inhalt).expect("Probendatei");
        let stand = krk_core::text::datei::trenntext_oeffnen(&nur_cr)
            .expect("der Editor oeffnet sie")
            .stand;
        let dialekt = dialekt_erkennen(trenntext::Art::Csv, &stand);
        assert_eq!(trenntext::indexieren(&stand, &dialekt).zeilenzahl(), zeile);
        let Inhalt::Trenntext(gezeigt) = laden(&nur_cr, Tafel::Hell, &Profile::default()) else {
            panic!("die Vorschau zeigt eine Tabelle");
        };
        assert!(gezeigt.contains("zeile0") && !gezeigt.contains('⏎'));

        let spaet = ordner.pfad().join("spaetes-lf.csv");
        let mut mit_lf = inhalt.clone();
        mit_lf.extend_from_slice(b"\nletzte\n");
        std::fs::write(&spaet, &mit_lf).expect("Probendatei");
        let stand = krk_core::text::datei::trenntext_oeffnen(&spaet)
            .expect("der Editor oeffnet sie")
            .stand;
        let dialekt = dialekt_erkennen(trenntext::Art::Csv, &stand);
        let index = trenntext::indexieren(&stand, &dialekt);
        assert_eq!(index.zeilenzahl(), 2, "der Editor haelt zwei Saetze");
        assert!(index.saetze()[0].len() as u64 > TEXTGRENZE);
        assert!(
            !matches!(
                laden(&spaet, Tafel::Hell, &Profile::default()),
                Inhalt::Trenntext(_)
            ),
            "kein Satz des Editors schliesst im ersten MB, also zeigt die Vorschau keinen"
        );
    }

    /// Ein offenes Anfuehrungszeichen, eine leere Datei und eine mit mehr
    /// Spalten als [`trenntext::HOECHSTENS_SPALTEN`] erscheinen als Text wie
    /// vor diesem Paket; eine CSV, die kein UTF-8 ist, beschreiben die
    /// Metadaten.
    #[test]
    fn eine_unterminierte_eine_leere_und_eine_zu_breite_csv_erscheinen_als_text() {
        let ordner = Pruefordner::neu("trenntext-text");
        let breit = format!("{}\n", ",".repeat(trenntext::HOECHSTENS_SPALTEN));
        for (name, inhalt) in [
            ("offen.csv", "a,\"offen\nb,c\n".to_owned()),
            ("leer.csv", String::new()),
            ("breit.csv", breit),
        ] {
            let pfad = ordner.pfad().join(name);
            std::fs::write(&pfad, &inhalt).expect("Probendatei");
            assert_eq!(
                laden(&pfad, Tafel::Hell, &Profile::default()),
                Inhalt::Text(inhalt.clone()),
                "{name} erscheint als Text"
            );
        }
        let latin = ordner.pfad().join("latin.csv");
        std::fs::write(&latin, b"Name;Preis\n\xc4pfel;1,50\n").expect("Probendatei");
        assert!(
            matches!(
                laden(&latin, Tafel::Hell, &Profile::default()),
                Inhalt::Metadaten { .. }
            ),
            "Windows-1252 ist kein UTF-8 (E4)"
        );
    }

    /// Eine grosse CSV: jeder Satz traegt ein Feld mit einem Umbruch in
    /// Anfuehrungszeichen und Umlaute, damit die Grenze mitten in einem
    /// gequoteten Umbruch oder mitten in einem Zeichen liegen kann.
    fn grosse_csv() -> String {
        let satz = "Äpfel;\"zwei\nzeilen\";1,50\n";
        satz.repeat(TEXTGRENZE as usize / satz.len() + 10)
    }

    /// Ueber der Lesegrenze zeigt eine CSV ihre vollstaendigen Saetze und sagt
    /// in der Kopfzeile, dass gekuerzt ist; kein Satz erscheint angeschnitten.
    #[test]
    fn eine_csv_ueber_der_grenze_zeigt_ihre_vollstaendigen_saetze_und_sagt_es() {
        let ordner = Pruefordner::neu("trenntext-gross");
        let pfad = ordner.pfad().join("gross.csv");
        let inhalt = grosse_csv();
        std::fs::write(&pfad, &inhalt).expect("Probendatei");
        let Inhalt::Trenntext(text) = laden(&pfad, Tafel::Hell, &Profile::default()) else {
            panic!("eine grosse CSV erscheint gekuerzt als Tabelle");
        };
        let satzlaenge = "Äpfel;\"zwei\nzeilen\";1,50\n".len();
        let ganze = TEXTGRENZE as usize / satzlaenge;
        let kopf = satz(
            Text::TrenntextKopfzeileGekuerzt,
            &[
                (
                    "trennzeichen",
                    &krk_core::sprache::text(Text::TrennzeichenSemikolon),
                ),
                (
                    "zeilen",
                    &anzahl(Zahlwort::TrenntextZeilen, ganze as u64, &[]),
                ),
                ("spalten", &anzahl(Zahlwort::TrenntextSpalten, 3, &[])),
                ("grenze", &1),
            ],
        );
        assert_eq!(text.lines().next(), Some(kopf.as_str()));
        let letzte = text.lines().last().expect("eine letzte Zeile");
        assert_eq!(letzte, format!("{ganze}│ Äpfel │ zwei⏎zeilen │ 1,50"));
        assert_eq!(text.lines().count(), ganze + 3);

        // Dieselbe Kuerzung, wenn die Grenze ein Zeichen zerteilt: der Rest
        // vor der Grenze ist dann kein UTF-8 bis zum Ende, und trotzdem
        // erscheint die Tabelle.
        let versetzt = ordner.pfad().join("versetzt.csv");
        let mut bytes = b"x\n".to_vec();
        while bytes.len() < TEXTGRENZE as usize - 1 {
            bytes.extend_from_slice(b"y\n");
        }
        bytes.truncate(TEXTGRENZE as usize - 1);
        bytes.extend_from_slice("Ä\n".as_bytes());
        std::fs::write(&versetzt, &bytes).expect("Probendatei");
        assert!(matches!(
            laden(&versetzt, Tafel::Hell, &Profile::default()),
            Inhalt::Trenntext(_)
        ));
    }

    /// Der Weg, den die Auswahl einer CSV in der Oberflaeche nimmt, ueber und
    /// unter der Grenze: der Arbeitsfaden liefert, und danach traegt der Tab
    /// den ausgerichteten Text ohne Nummernspalte.
    #[test]
    fn die_auswahl_einer_csv_zeigt_sie_ueber_den_arbeitsfaden() {
        let ordner = Pruefordner::neu("trenntext-weg");
        let gross = ordner.pfad().join("gross.csv");
        std::fs::write(&gross, grosse_csv()).expect("Probendatei");
        let klein = ordner.pfad().join("klein.tsv");
        std::fs::write(&klein, "a\tb\n1\t2\n").expect("Probendatei");
        for pfad in [&gross, &klein] {
            let mut modell = Vorschaumodell::neu();
            modell.datei_anzeigen(pfad, Tafel::Hell, Arc::default());
            assert!(modell.laedt_noch(), "gelesen wird auf dem Arbeitsfaden");
            bis_geliefert(&mut modell);
            assert!(matches!(modell.aktiver_inhalt(), Inhalt::Trenntext(_)));
            assert_eq!(
                *modell.aktiver_inhalt(),
                laden(pfad, Tafel::Hell, &Profile::default())
            );
            assert_eq!(modell.aktiver_pfad().as_deref(), Some(pfad.as_path()));
            assert!(!modell.zeigt_dateitext(), "keine Nummernspalte daneben");
        }
    }

    /// Eine CSV in einem Zip erscheint wie dieselbe Datei auf der Platte, ueber
    /// und unter der Lesegrenze (E18).
    #[test]
    fn eine_csv_im_zip_erscheint_wie_auf_der_platte() {
        let ordner = Pruefordner::neu("archiv-trenntext-zip");
        let gross = grosse_csv();
        let klein = "a;b\nÄ;ö\n";
        let offen = "a,\"offen\n";
        let archiv = zip_packen(
            &ordner,
            "tabellen.zip",
            &[
                ("gross.csv", gross.as_bytes()),
                ("klein.csv", klein.as_bytes()),
                ("offen.csv", offen.as_bytes()),
            ],
            None,
        );
        for (name, inhalt) in [
            ("gross.csv", gross.as_str()),
            ("klein.csv", klein),
            ("offen.csv", offen),
        ] {
            let lokal = ordner.pfad().join(name);
            std::fs::write(&lokal, inhalt).expect("Vergleichsdatei");
            let modell = archiv_geladen(&archivdatei(
                &archiv,
                krk_core::archiv::Archivformat::Zip,
                name,
            ));
            assert_eq!(
                *modell.aktiver_inhalt(),
                laden(&lokal, Tafel::Hell, &Profile::default()),
                "{name} im Zip erscheint wie auf der Platte"
            );
            assert_eq!(modell.darstellungspfad(), Some(PathBuf::from(name)));
        }
    }

    /// Legt mit `/usr/bin/sqlite3` die Datenbank `name` im Pruefordner an und
    /// fuehrt `sql` darin aus; das Programm ist allein der Schreiber der
    /// Pruefdaten, gelesen wird ueber KRKs eigene Bindung.
    fn datenbank_anlegen(ordner: &Pruefordner, name: &str, sql: &str) -> PathBuf {
        let pfad = ordner.unter(name);
        let ausgabe = std::process::Command::new("/usr/bin/sqlite3")
            .arg(&pfad)
            .arg(sql)
            .output()
            .expect("/usr/bin/sqlite3 laesst sich starten");
        assert!(
            ausgabe.status.success(),
            "sqlite3 scheitert an {}: {}",
            pfad.display(),
            String::from_utf8_lossy(&ausgabe.stderr)
        );
        pfad
    }

    /// Schritt 7 des Plans der SQLite-Datenbanken: eine kleine Tabelle mit
    /// Umlauten und einem `NULL` erscheint als ausgerichteter Text, dessen
    /// erste Zeile „Tabelle“, ihre Zeilen ohne die Spaltennamen und ihre
    /// Spalten sagt; darunter die Zeile der Spaltennamen als erster Satz.
    #[test]
    fn eine_tabelle_erscheint_mit_kopfzeile_tabelle_und_ihren_zeilen() {
        let ordner = Pruefordner::neu("sqlite-tabelle-klein");
        let datenbank = datenbank_anlegen(
            &ordner,
            "laden.db",
            "CREATE TABLE obst (name TEXT, preis REAL, menge INTEGER);\
             INSERT INTO obst VALUES ('Äpfel', 1.5, 3), ('Möhren', NULL, 12);",
        );
        let modell = archiv_geladen(&archivdatei(&datenbank, Archivformat::Sqlite, "obst"));
        let erwartet = "Tabelle · 2 Zeilen · 3 Spalten\n \
             │ A      │ B     │ C\n\
             ─┼────────┼───────┼──────\n\
             1│ name   │ preis │ menge\n\
             2│ Äpfel  │ 1.5   │ 3\n\
             3│ Möhren │ NULL  │ 12\n";
        assert_eq!(
            *modell.aktiver_inhalt(),
            Inhalt::Trenntext(erwartet.to_owned())
        );
        assert_eq!(modell.darstellungspfad(), Some(PathBuf::from("obst")));
        assert!(!modell.zeigt_dateitext(), "die Nummern stehen im Text");
    }

    /// Eine Tabelle, deren TSV ueber der Lesegrenze liegt, zeigt ihre ersten
    /// vollstaendigen Zeilen, und die Kopfzeile nennt die gezeigten und die
    /// gesamten Zeilen aus dem Verzeichnis.
    #[test]
    fn eine_grosse_tabelle_zeigt_die_gezeigten_und_die_gesamten_zeilen() {
        let ordner = Pruefordner::neu("sqlite-tabelle-gross");
        let datenbank = datenbank_anlegen(
            &ordner,
            "gross.db",
            "CREATE TABLE zahlen (n INTEGER, text TEXT);\
             WITH RECURSIVE z(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM z WHERE n < 40000)\
               INSERT INTO zahlen SELECT n, printf('%030d', n) FROM z;",
        );
        let modell = archiv_geladen(&archivdatei(&datenbank, Archivformat::Sqlite, "zahlen"));
        let Inhalt::Trenntext(text) = modell.aktiver_inhalt() else {
            panic!("eine grosse Tabelle erscheint gekuerzt als Tabelle");
        };
        let zeilen: Vec<&str> = text.lines().collect();
        // Kopfzeile, Buchstaben, Trennlinie und die Zeile der Spaltennamen.
        let gezeigt = zeilen.len() - 4;
        assert!(gezeigt > 0 && gezeigt < 40_000, "gekuerzt: {gezeigt}");
        let von = anzahl(
            Zahlwort::SqliteZeilenVon,
            40_000,
            &[("gezeigt", &krk_core::sprache::zahl(gezeigt))],
        );
        assert!(von.ends_with(" von 40.000 Zeilen"), "{von}");
        let kopf = satz(
            Text::SqliteTabelleKopfzeileGekuerzt,
            &[
                ("zeilen", &von),
                ("spalten", &anzahl(Zahlwort::TrenntextSpalten, 2, &[])),
                ("grenze", &(TEXTGRENZE / (1024 * 1024))),
            ],
        );
        assert_eq!(zeilen[0], kopf);
        assert!(kopf.starts_with("Tabelle · "), "{kopf}");
        assert!(kopf.contains("gekürzt"), "{kopf}");
        let letzte = zeilen.last().expect("eine Zeile");
        assert!(
            letzte.ends_with(&format!("│ {gezeigt:>5} │ {gezeigt:030}")),
            "die letzte gezeigte Zeile ist vollstaendig: {letzte}"
        );
    }

    /// Eine Sicht wird nicht ausgefuehrt: die Vorschau zeigt ihren SQL-Text,
    /// und der Tab stellt sie als `<name>.sql` dar, damit die Einfaerbung SQL
    /// erkennt (Entscheid
    /// `261023-1340-zeigt-krk-sichten-einer-sqlite-datenbank-oder-nur-ihren-sql-text.md`).
    #[test]
    fn eine_sicht_erscheint_als_ihr_sql_text() {
        let ordner = Pruefordner::neu("sqlite-sicht");
        let sql = "CREATE VIEW grün AS SELECT a FROM t WHERE a > 1";
        let datenbank = datenbank_anlegen(
            &ordner,
            "sicht.db",
            &format!("CREATE TABLE t (a INTEGER); INSERT INTO t VALUES (1), (2); {sql};"),
        );
        let modell = archiv_geladen(&archivdatei(&datenbank, Archivformat::Sqlite, "grün"));
        assert_eq!(*modell.aktiver_inhalt(), Inhalt::Text(sql.to_owned()));
        assert_eq!(modell.darstellungspfad(), Some(PathBuf::from("grün.sql")));
        assert_eq!(
            Dateityp::von_pfad(Path::new("grün.sql")),
            Dateityp::von_pfad(Path::new("abfrage.sql")),
            "eingefaerbt wird wie jede .sql-Datei"
        );
    }

    /// Der lokale Weg ist unveraendert: eine `.db` im lokalen Ordner liest
    /// [`laden`] wie vor dem Paket, und ihre Bytes sind kein Text der
    /// Vorschau; sie zeigt ihre Metadaten.
    #[test]
    fn eine_lokale_db_datei_zeigt_weiter_ihre_metadaten() {
        let ordner = Pruefordner::neu("sqlite-lokal");
        let datenbank = datenbank_anlegen(
            &ordner,
            "lokal.db",
            "CREATE TABLE obst (name TEXT); INSERT INTO obst VALUES ('Äpfel');",
        );
        let Inhalt::Metadaten { metadaten, .. } =
            laden(&datenbank, Tafel::Hell, &Profile::default())
        else {
            panic!("eine lokale Datenbank zeigt ihre Metadaten");
        };
        assert_eq!(metadaten.pfad, datenbank);
        assert_eq!(metadaten.typ, Typ::Datei);
    }

    /// Misst Zerlegung und Aufbereitung einer CSV von 1 MiB kopflos, den
    /// Lesegrenzen der Vorschau entsprechend (E21). Kein Teil von
    /// `make check`:
    /// `cargo test --release -p krk-ui -- --ignored --nocapture messung_trenntextvorschau`.
    #[test]
    #[ignore = "Messung, gefahren von Hand"]
    fn messung_trenntextvorschau_an_einem_mib() {
        let ordner = Pruefordner::neu("trenntext-messung");
        let pfad = ordner.pfad().join("mess.csv");
        std::fs::write(&pfad, grosse_csv()).expect("Probendatei");
        let mut zeiten = Vec::new();
        for _ in 0..5 {
            let beginn = std::time::Instant::now();
            let inhalt = laden(&pfad, Tafel::Hell, &Profile::default());
            zeiten.push(beginn.elapsed());
            assert!(matches!(inhalt, Inhalt::Trenntext(_)));
        }
        zeiten.sort();
        println!("trenntextvorschau 1 MiB, laden je Lauf: {zeiten:?}");
    }

    /// Teil 2: ein verschluesselter Eintrag zeigt die Angaben, ebenso eine
    /// Textdatei ueber der Grenze und ein PDF; Markdown wird gerendert wie
    /// auf der Platte.
    #[test]
    fn was_im_archiv_nicht_herauskommt_zeigt_die_angaben() {
        let ordner = Pruefordner::neu("archiv-rueckfall");
        let geheim = zip_packen(&ordner, "geheim.zip", &[("a.jsonl", b"{}\n")], Some("pw"));
        let gross = "x".repeat(TEXTGRENZE as usize + 1);
        let offen = zip_packen(
            &ordner,
            "offen.zip",
            &[
                ("gross.txt", gross.as_bytes()),
                ("doku.pdf", b"%PDF-1.4\n"),
                ("liesmich.md", b"# Titel\n\nText\n"),
            ],
            None,
        );
        let zip = krk_core::archiv::Archivformat::Zip;
        for (archiv, name) in [
            (&geheim, "a.jsonl"),
            (&offen, "gross.txt"),
            (&offen, "doku.pdf"),
        ] {
            let modell = archiv_geladen(&archivdatei(archiv, zip, name));
            assert_eq!(
                *modell.aktiver_inhalt(),
                Inhalt::Hinweis("ANGABEN".to_owned()),
                "{name} zeigt die Angaben"
            );
            assert!(!modell.zeigt_dateitext());
        }
        let lokal = ordner.pfad().join("liesmich.md");
        std::fs::write(&lokal, "# Titel\n\nText\n").expect("Vergleichsdatei");
        let modell = archiv_geladen(&archivdatei(&offen, zip, "liesmich.md"));
        assert_eq!(
            *modell.aktiver_inhalt(),
            laden(&lokal, Tafel::Hell, &Profile::default())
        );
    }

    /// Ein Tab, der eine Datei im Archiv laedt oder zeigt, wird beim Neuladen
    /// nach einem Profilwechsel nicht angefasst: sein Name ist kein Pfad, den
    /// `laden` lesen koennte.
    #[test]
    fn ein_archivtab_wird_nicht_neu_geladen() {
        let ordner = Pruefordner::neu("archiv-neuladen");
        let archiv = zip_packen(&ordner, "a.zip", &[("t.txt", b"hallo\n")], None);
        let eintrag = archivdatei(&archiv, krk_core::archiv::Archivformat::Zip, "t.txt");
        let mut modell = Vorschaumodell::neu();
        modell.archiv_anzeigen(&eintrag, "ANGABEN".to_owned(), Tafel::Hell);
        let alle = |_: &Tabstand<'_>| true;
        assert_eq!(modell.neu_laden_wo(alle, Tafel::Hell, &Arc::default()), 0);
        bis_geliefert(&mut modell);
        assert_eq!(*modell.aktiver_inhalt(), Inhalt::Text("hallo\n".to_owned()));
        assert_eq!(modell.neu_laden_wo(alle, Tafel::Hell, &Arc::default()), 0);
    }

    /// Liest das Verzeichnis hinter `zugang` auf einem Faden mit Pfand, wie
    /// es der Lesevorgang eines Archivtabs bei jeder Auffrischung tut.
    fn archivverzeichnis_lesen(
        zugang: &Arc<krk_core::archiv::Archivzugang>,
    ) -> Arc<krk_core::archiv::Inhaltsverzeichnis> {
        let zugang = Arc::clone(zugang);
        krk_core::fern::faden("krk-vorschauprobe".to_owned(), move |pfand| {
            zugang.verzeichnis(pfand, &AtomicBool::new(false))
        })
        .expect("ein Faden laesst sich starten")
        .join()
        .expect("der Lesefaden geraet nicht in Panik")
        .expect("das Verzeichnis entsteht")
    }

    /// Eine WAL-Datenbank mit stehender `-shm` und einer Tabelle `t`, deren
    /// Verzeichnis der Zugang des zurueckgegebenen Eintrags schon gelesen hat,
    /// wie nach dem Einstieg in den Archivtab; dazu das Modell, das den
    /// Eintrag geladen hat.
    fn wal_tabelle_geladen(
        ordner: &Pruefordner,
    ) -> (
        PathBuf,
        Archivangaben,
        Arc<krk_core::archiv::Inhaltsverzeichnis>,
        Vorschaumodell,
    ) {
        let datenbank = datenbank_anlegen(
            ordner,
            "wal.db",
            "PRAGMA journal_mode = WAL; CREATE TABLE t (a TEXT); INSERT INTO t VALUES ('zeile-alt');",
        );
        let mut shm = datenbank.clone().into_os_string();
        shm.push("-shm");
        assert!(
            Path::new(&shm).exists(),
            "das /usr/bin/sqlite3 von macOS laesst -shm stehen"
        );
        let eintrag = archivdatei(&datenbank, Archivformat::Sqlite, "t");
        let verzeichnis = archivverzeichnis_lesen(&eintrag.ort.zugang);
        let modell = archiv_geladen(&eintrag);
        (datenbank, eintrag, verzeichnis, modell)
    }

    /// Die Abnahme des Issues
    /// `261024-2113-die-vorschau-einer-wal-tabelle-loest-ueber-die-shm-ihre-eigene-auffrischung-aus.md`:
    /// nach dem Laden einer Tabelle aus einer WAL-Datenbank mit `-shm` faehrt
    /// eine Auffrischung des Tabs (das Verzeichnis wird neu gefragt, die
    /// Auswahl ein zweites Mal gemeldet), und fuer denselben Eintrag startet
    /// kein zweiter Ladevorgang. Das Laden hat die `-shm` beruehrt; die
    /// Kennung des Archivs sieht das nicht, also ist es dasselbe Verzeichnis.
    #[test]
    fn eine_auffrischung_laedt_einen_unveraenderten_archiveintrag_nicht_neu() {
        let ordner = Pruefordner::neu("archiv-auffrischung-unveraendert");
        let (_datenbank, eintrag, verzeichnis, mut modell) = wal_tabelle_geladen(&ordner);
        let gezeigt = modell.aktiver_inhalt().clone();
        assert!(
            format!("{gezeigt:?}").contains("zeile-alt"),
            "die Tabelle steht: {gezeigt:?}"
        );

        let aufgefrischt = archivverzeichnis_lesen(&eintrag.ort.zugang);
        assert!(
            Arc::ptr_eq(&verzeichnis, &aufgefrischt),
            "das Lesen der Tabelle aendert die Kennung des Archivs nicht"
        );
        modell.archiv_anzeigen(&eintrag.clone(), "ANGABEN".to_owned(), Tafel::Hell);
        assert!(
            !modell.laedt_noch(),
            "derselbe Eintrag im unveraenderten Archiv startet keinen zweiten Ladevorgang"
        );
        assert_eq!(*modell.aktiver_inhalt(), gezeigt);
    }

    /// Die Gegenprobe: schreibt ein anderes Programm in die Datenbank, liest
    /// die Auffrischung ein neues Verzeichnis, und die erneute Meldung
    /// derselben Auswahl laedt neu und zeigt die neue Zeile. Ein anderer
    /// Eintrag desselben Archivs laedt ohnehin.
    #[test]
    fn nach_einer_echten_aenderung_wird_derselbe_archiveintrag_neu_geladen() {
        let ordner = Pruefordner::neu("archiv-auffrischung-geaendert");
        let (datenbank, eintrag, verzeichnis, mut modell) = wal_tabelle_geladen(&ordner);

        let _ = datenbank_anlegen(&ordner, "wal.db", "INSERT INTO t VALUES ('zeile-neu');");
        let aufgefrischt = archivverzeichnis_lesen(&eintrag.ort.zugang);
        assert!(
            !Arc::ptr_eq(&verzeichnis, &aufgefrischt),
            "das Schreiben aendert die Kennung, {}",
            datenbank.display()
        );
        modell.archiv_anzeigen(&eintrag, "ANGABEN".to_owned(), Tafel::Hell);
        assert!(modell.laedt_noch(), "nach der Aenderung wird neu geladen");
        bis_geliefert(&mut modell);
        let gezeigt = format!("{:?}", modell.aktiver_inhalt());
        assert!(
            gezeigt.contains("zeile-neu"),
            "die neue Zeile steht: {gezeigt}"
        );

        // Ein Wechsel auf einen anderen Inhalt und zurueck laedt ebenso neu:
        // die Quelle wechselt mit dem, was der Tab zeigt.
        modell.fern_anzeigen("x".to_owned(), "ANGABEN".to_owned());
        modell.archiv_anzeigen(&eintrag, "ANGABEN".to_owned(), Tafel::Hell);
        assert!(
            modell.laedt_noch(),
            "nach einem anderen Inhalt wird geladen"
        );
        bis_geliefert(&mut modell);
    }

    /// Ein `/usr/bin/sqlite3`, das die Datenbank mit `BEGIN EXCLUSIVE` sperrt,
    /// ohne zu schreiben, und offen bleibt, bis die Probe es fallen laesst;
    /// der `Drop` beendet es auch nach einer Panik.
    struct Sperrhalter(std::process::Child);

    impl Sperrhalter {
        fn starten(datenbank: &Path) -> Self {
            use std::io::{BufRead, Write};
            let mut kind = std::process::Command::new("/usr/bin/sqlite3")
                .arg(datenbank)
                .stdin(std::process::Stdio::piped())
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::null())
                .spawn()
                .expect("/usr/bin/sqlite3 laesst sich starten");
            let ausgabe = kind.stdout.take().expect("Standardausgabe");
            let mut halter = Sperrhalter(kind);
            let eingabe = halter.0.stdin.as_mut().expect("Standardeingabe");
            eingabe
                .write_all(b".bail on\nBEGIN EXCLUSIVE;\n.print BEREIT\n")
                .expect("schreiben");
            eingabe.flush().expect("leeren");
            let mut zeilen = std::io::BufReader::new(ausgabe);
            loop {
                let mut zeile = String::new();
                let gelesen = zeilen.read_line(&mut zeile).expect("lesen");
                assert!(gelesen > 0, "der Halter endet, bevor er sperrt");
                if zeile.trim_end() == "BEREIT" {
                    break;
                }
            }
            halter
        }
    }

    impl Drop for Sperrhalter {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    /// Die Abnahme des Issues
    /// `261025-0031-nach-einem-lesefehler-laedt-die-vorschau-denselben-archiveintrag-bei-gleicher-kennung-nie-wieder.md`:
    /// haelt ein anderes Programm die Sperre einer Datenbank ueber die
    /// Wartezeit hinaus, zeigt der Tab die Angaben und merkt sich die Quelle
    /// nicht. Gibt das Programm die Sperre frei, ohne etwas zu aendern, bleibt
    /// die Kennung des Archivs gleich, und dieselbe Meldung der Auswahl
    /// startet trotzdem einen zweiten Ladevorgang, der die Tabelle zeigt.
    #[test]
    fn nach_einem_voruebergehenden_lesefehler_laedt_derselbe_archiveintrag_erneut() {
        let ordner = Pruefordner::neu("archiv-voruebergehend");
        let datenbank = datenbank_anlegen(
            &ordner,
            "rollback.db",
            "CREATE TABLE t (a TEXT); INSERT INTO t VALUES ('zeile-eins');",
        );
        let eintrag = archivdatei(&datenbank, Archivformat::Sqlite, "t");
        let verzeichnis = archivverzeichnis_lesen(&eintrag.ort.zugang);

        let halter = Sperrhalter::starten(&datenbank);
        let mut modell = archiv_geladen(&eintrag);
        assert_eq!(
            *modell.aktiver_inhalt(),
            Inhalt::Hinweis("ANGABEN".to_owned()),
            "neben der Sperre zeigt der Tab die Angaben"
        );
        drop(halter);

        let aufgefrischt = archivverzeichnis_lesen(&eintrag.ort.zugang);
        assert!(
            Arc::ptr_eq(&verzeichnis, &aufgefrischt),
            "die freigegebene Sperre aendert die Kennung des Archivs nicht"
        );
        modell.archiv_anzeigen(&eintrag, "ANGABEN".to_owned(), Tafel::Hell);
        assert!(
            modell.laedt_noch(),
            "nach einem voruebergehenden Fehler laedt dieselbe Auswahl neu"
        );
        bis_geliefert(&mut modell);
        let gezeigt = format!("{:?}", modell.aktiver_inhalt());
        assert!(
            gezeigt.contains("zeile-eins"),
            "die Tabelle steht: {gezeigt}"
        );
    }

    /// Die Gegenprobe: die Angaben nach einem bleibenden Grund (ein PDF, eine
    /// Textdatei ueber der Grenze) werden gemerkt, und dieselbe Meldung der
    /// Auswahl im unveraenderten Archiv startet keinen zweiten Ladevorgang;
    /// sonst kaeme die Schleife aus Issue `261024-2113` fuer jeden bleibenden
    /// Grund zurueck.
    #[test]
    fn nach_bleibenden_angaben_laedt_derselbe_archiveintrag_nicht_neu() {
        let ordner = Pruefordner::neu("archiv-bleibend");
        let gross = "x".repeat(TEXTGRENZE as usize + 1);
        let archiv = zip_packen(
            &ordner,
            "a.zip",
            &[("doku.pdf", b"%PDF-1.4\n"), ("gross.txt", gross.as_bytes())],
            None,
        );
        for name in ["doku.pdf", "gross.txt"] {
            let eintrag = archivdatei(&archiv, Archivformat::Zip, name);
            let _ = archivverzeichnis_lesen(&eintrag.ort.zugang);
            let mut modell = archiv_geladen(&eintrag);
            assert_eq!(
                *modell.aktiver_inhalt(),
                Inhalt::Hinweis("ANGABEN".to_owned()),
                "{name} zeigt die Angaben"
            );
            modell.archiv_anzeigen(&eintrag, "ANGABEN".to_owned(), Tafel::Hell);
            assert!(
                !modell.laedt_noch(),
                "{name}: bleibende Angaben laden nicht neu"
            );
        }
    }

    #[test]
    fn ein_ordner_erscheint_als_metadaten() {
        let ordner = Pruefordner::neu("ordner");
        let Inhalt::Metadaten { metadaten, .. } =
            laden(ordner.pfad(), Tafel::Hell, &Profile::default())
        else {
            panic!("ein Ordner gehoert in die Metadatenanzeige");
        };
        assert_eq!(metadaten.typ, Typ::Ordner);
        assert_eq!(metadaten.pfad, ordner.pfad());
    }

    /// Die Abnahmelage des Schritts: eine grosse Textdatei blockiert nichts
    /// und faellt auf die Metadaten.
    #[test]
    fn eine_textdatei_ueber_der_grenze_faellt_auf_die_metadaten() {
        let ordner = Pruefordner::neu("gross");
        let pfad = ordner.pfad().join("gross.txt");
        std::fs::write(&pfad, "a".repeat((TEXTGRENZE + 1) as usize)).expect("Probendatei");
        let Inhalt::Metadaten { metadaten, .. } = laden(&pfad, Tafel::Hell, &Profile::default())
        else {
            panic!("ueber der Grenze zeigen die Metadaten");
        };
        assert_eq!(metadaten.groesse, TEXTGRENZE + 1);
        assert_eq!(metadaten.typ, Typ::Datei);
    }

    /// Ein Bild unter der Grenze erscheint mit seinen Bytes. Die Datei ist
    /// kein gueltiges PNG; `laden` entscheidet nach der Endung, und die
    /// Dekodierung ist Sache der Ansicht.
    #[test]
    fn ein_bild_unter_der_grenze_kommt_mit_seinen_bytes() {
        let ordner = Pruefordner::neu("bild-klein");
        let pfad = ordner.pfad().join("bild.png");
        std::fs::write(&pfad, [0x89, b'P', b'N', b'G']).expect("Probendatei");
        let Inhalt::Bild { daten, metadaten } = laden(&pfad, Tafel::Hell, &Profile::default())
        else {
            panic!("unter der Grenze zeigt das Bild");
        };
        assert_eq!(*daten, vec![0x89, b'P', b'N', b'G']);
        assert!(
            metadaten.is_some(),
            "die Metadaten fahren als Rueckfall mit"
        );
    }

    /// Die Abnahmelage der Bildgrenze: eine Bilddatei darueber wird gar nicht
    /// erst gelesen und faellt auf die Metadaten.
    ///
    /// Die Probendatei entsteht ueber `set_len` und belegt deshalb keine
    /// 64 MB auf der Platte; `laden` fragt vor der Grenze allein `stat(2)`,
    /// und der liefert die gesetzte Laenge.
    #[test]
    fn ein_bild_ueber_der_grenze_faellt_auf_die_metadaten() {
        let ordner = Pruefordner::neu("bild-gross");
        let pfad = ordner.pfad().join("gross.tiff");
        let datei = std::fs::File::create(&pfad).expect("Probendatei");
        datei.set_len(BILDGRENZE + 1).expect("Laenge setzen");
        drop(datei);
        let Inhalt::Metadaten { metadaten, .. } = laden(&pfad, Tafel::Hell, &Profile::default())
        else {
            panic!("ueber der Grenze zeigen die Metadaten");
        };
        assert_eq!(metadaten.groesse, BILDGRENZE + 1);
        assert_eq!(metadaten.typ, Typ::Datei);
    }

    /// Z1, C2.1, C2.2 der Runde 20: ein PDF ueber der Grenze wird nicht
    /// gelesen und faellt auf die Metadaten, mit derselben Konstanten wie das
    /// Bild.
    ///
    /// Die Datei entsteht ueber `set_len` und belegt keine 64 MB; dass die
    /// Huelle ueber der Grenze kein Byte liest, sondern allein `stat(2)` am
    /// Deskriptor fragt, misst die Kernprobe
    /// `eine_datei_ueber_der_grenze_wird_abgewiesen_ohne_gelesen_zu_werden`
    /// (`crates/krk-core/tests/text.rs`); hier steht die Haelfte, dass der
    /// PDF-Weg genau diese Huelle mit genau dieser Grenze nimmt.
    #[test]
    fn ein_pdf_ueber_der_grenze_faellt_auf_die_metadaten() {
        let ordner = Pruefordner::neu("pdf-gross");
        let pfad = ordner.pfad().join("gross.pdf");
        let datei = std::fs::File::create(&pfad).expect("Probendatei");
        datei.set_len(BILDGRENZE + 1).expect("Laenge setzen");
        drop(datei);
        let Inhalt::Metadaten { metadaten, .. } = laden(&pfad, Tafel::Hell, &Profile::default())
        else {
            panic!("ueber der Grenze zeigen die Metadaten");
        };
        assert_eq!(metadaten.groesse, BILDGRENZE + 1);
        assert_eq!(metadaten.typ, Typ::Datei);
    }

    /// C1.5 der Runde 20: die Endung entscheidet ohne Ruecksicht auf Gross-
    /// und Kleinschreibung.
    #[test]
    fn die_pdf_endung_gilt_gross_wie_klein() {
        let ordner = Pruefordner::neu("pdf-endung");
        for name in ["Bericht.PDF", "bericht.pdf"] {
            let pfad = ordner.pfad().join(name);
            std::fs::write(&pfad, b"%PDF-1.4\n").expect("Probendatei");
            let Inhalt::Pdf { daten, metadaten } = laden(&pfad, Tafel::Hell, &Profile::default())
            else {
                panic!("{name} erreicht den Betrachter");
            };
            assert_eq!(*daten, b"%PDF-1.4\n".to_vec());
            assert_eq!(
                metadaten.name, name,
                "die Metadaten fahren als Rueckfall mit"
            );
        }
    }

    /// C2.3 der Runde 20, Modellhaelfte: eine umbenannte Textdatei mit der
    /// Endung `.pdf` reist als [`Inhalt::Pdf`] mit ihren Bytes in die Ansicht.
    /// Ob sie ein PDF ist, entscheidet dort PDFKit; das Modell liest keine
    /// Magic Bytes (A10), und der Rueckfall auf die Metadaten geschieht in der
    /// Ansicht ohne zweites Lesen (C2.6).
    #[test]
    fn eine_umbenannte_textdatei_mit_pdf_endung_reist_als_pdf() {
        let ordner = Pruefordner::neu("pdf-umbenannt");
        let pfad = ordner.pfad().join("notiz.pdf");
        std::fs::write(&pfad, "Erste Zeile\nZweite").expect("Probendatei");
        let Inhalt::Pdf { daten, metadaten } = laden(&pfad, Tafel::Hell, &Profile::default())
        else {
            panic!("die Endung entscheidet, nicht der Inhalt");
        };
        assert_eq!(*daten, b"Erste Zeile\nZweite".to_vec());
        assert_eq!(metadaten.groesse, 18);
        assert_eq!(metadaten.typ, Typ::Datei);
    }

    #[test]
    fn keine_utf8_datei_faellt_auf_die_metadaten() {
        let ordner = Pruefordner::neu("binaer");
        let pfad = ordner.pfad().join("roh.bin");
        std::fs::write(&pfad, [0xFF, 0xFE, 0x00, 0x42]).expect("Probendatei");
        assert!(matches!(
            laden(&pfad, Tafel::Hell, &Profile::default()),
            Inhalt::Metadaten { .. }
        ));
    }

    #[test]
    fn ein_fehlender_pfad_liefert_einen_hinweis() {
        let pfad = Path::new("/gibt/es/nicht/krk-probe");
        assert!(matches!(
            laden(pfad, Tafel::Hell, &Profile::default()),
            Inhalt::Hinweis(_)
        ));
    }

    /// Ruft [`laden`] auf einem eigenen Faden und gibt die Antwort nur heraus,
    /// wenn sie innerhalb der Schranke kommt.
    ///
    /// **Der Grund ist die Art des Defekts, der hier geprueft wird:** ein
    /// blockierendes `open` liefert kein falsches Ergebnis, sondern gar keines.
    /// Ohne Schranke waere das ein stehender Probelauf, und `cargo test` haette
    /// nichts zu melden als Stillstand. Mit ihr gibt es einen Befund mit Namen.
    /// Dieselbe Bauform wie `oeffnen_mit_zeitschranke` in
    /// `krk-core/tests/text.rs`, wo das Gegenstueck am Editor geprueft wird.
    ///
    /// Der Faden bleibt im Fehlerfall stehen, wo er steht. Er stirbt mit dem
    /// Probelauf, und ein Deskriptor, der nie aufgeht, haelt nichts fest.
    fn laden_mit_zeitschranke(pfad: &Path, schranke: Duration) -> Inhalt {
        let (sender, empfaenger) = std::sync::mpsc::channel();
        let pfad = pfad.to_path_buf();
        thread::spawn(move || {
            let _ = sender.send(laden(&pfad, Tafel::Hell, &Profile::default()));
        });
        empfaenger.recv_timeout(schranke).unwrap_or_else(|_| {
            panic!("laden ist nach {schranke:?} nicht zurueckgekommen; das Oeffnen haengt")
        })
    }

    /// Eine benannte Roehre haelt den Arbeitsfaden der Vorschau nicht an.
    ///
    /// Die Roehre hat keinen Schreiber, und ein `File::open` darauf wartet, bis
    /// jemand hineinschreibt — hier also fuer immer. Genau das tat die Vorschau
    /// bis zum 260810 mit ihrem `std::fs::read(pfad)`, und der Faden
    /// `krk-vorschau` blieb fuer die Lebensdauer des Programms stehen, einer je
    /// beruehrter Roehre. Der Defekt dazu ist `260810-1247`.
    ///
    /// Die groessere der beiden Aussagen ist, dass ueberhaupt eine Antwort
    /// kommt; sie haengt am `O_NONBLOCK` in
    /// `krk_core::verzeichnis::sys::ohne_warten_oeffnen`. Die kleinere ist, dass
    /// die Antwort die Metadaten sind: eine Roehre traegt keinen Inhalt, den die
    /// Vorschau zeigen koennte.
    ///
    /// **Das Zeichengeraet aus demselben Defekt faellt an derselben Zeile
    /// heraus** (`!angaben.is_file()`), und dafuer steht hier absichtlich keine
    /// zweite Probe: `/dev/zero` liefert ohne Ende, ein `read_to_end` darauf
    /// waere vor der Behebung kein Befund, sondern ein volllaufender
    /// Arbeitsspeicher auf dem Geraet dessen, der die Behebung zuruecknimmt.
    #[test]
    fn eine_benannte_roehre_haelt_die_vorschau_nicht_an() {
        let ordner = Pruefordner::neu("roehre");
        let roehre = ordner.roehre("ohne-schreiber");

        let inhalt = laden_mit_zeitschranke(&roehre, Duration::from_secs(5));

        let Inhalt::Metadaten { metadaten, .. } = &inhalt else {
            panic!("die Roehre gehoert in die Metadatenanzeige: {inhalt:?}");
        };
        assert_eq!(metadaten.pfad, roehre);
    }

    #[test]
    fn die_bildendungen_greifen_ohne_ruecksicht_auf_schreibung() {
        assert!(ist_bildpfad(Path::new("/a/bild.PNG")));
        assert!(ist_bildpfad(Path::new("/a/bild.jpeg")));
        assert!(!ist_bildpfad(Path::new("/a/notiz.md")));
        assert!(!ist_bildpfad(Path::new("/a/ohne-endung")));
    }

    #[test]
    fn die_rechte_erscheinen_in_der_schreibweise_von_ls() {
        assert_eq!(rechte_text(0o755), "rwxr-xr-x");
        assert_eq!(rechte_text(0o644), "rw-r--r--");
        assert_eq!(rechte_text(0o000), "---------");
        assert_eq!(rechte_text(0o4755), "rwsr-xr-x");
        assert_eq!(rechte_text(0o4644), "rwSr--r--");
        assert_eq!(rechte_text(0o1777), "rwxrwxrwt");
        assert_eq!(rechte_text(0o1776), "rwxrwxrwT");
    }

    /// Der Weg ueber den Arbeitsfaden: die Meldung kommt an, und sie kommt im
    /// richtigen Tab an, auch wenn der Nutzer inzwischen gewechselt hat.
    #[test]
    fn das_laden_erreicht_den_tab_der_es_bestellt_hat() {
        let ordner = Pruefordner::neu("faden");
        let pfad = ordner.pfad().join("inhalt.txt");
        std::fs::write(&pfad, "aus dem Faden").expect("Probendatei");

        let mut modell = Vorschaumodell::neu();
        modell.datei_anzeigen(&pfad, Tafel::Hell, Arc::default());
        modell.oeffnen();
        // Der bestellende Tab ist jetzt inaktiv; die Meldung gehoert trotzdem
        // ihm.
        while modell.laedt_noch() {
            let aktiver_geaendert = modell.einziehen();
            assert!(
                !aktiver_geaendert,
                "die Meldung gehoert dem inaktiven Tab, nicht dem aktiven"
            );
            std::thread::yield_now();
        }
        assert!(modell.waehlen(0));
        assert_eq!(
            *modell.aktiver_inhalt(),
            Inhalt::Text("aus dem Faden".to_owned())
        );
        assert_eq!(modell.titel()[0], "inhalt.txt");
    }

    /// H3.11, Schritt 3.4: nach einem Wechsel des Orts bekommt ein Tab mit
    /// `tasks.txt` des alten Orts einen neuen Ladeauftrag mit dem neuen Wert;
    /// ein Tab mit einer fremden Datei bekommt keinen. **Seit dem 261202
    /// erscheint `tasks.txt` danach weiter gerendert**, weil ihre Darstellung
    /// am Namen und nicht am Ort haengt; das Neuladen beim Ortswechsel fragt
    /// weiter `Heimordner::sonderdatei` und laedt dann hoechstens unnoetig neu.
    #[test]
    fn ein_ortswechsel_laedt_allein_die_tabs_mit_einer_eintragsdatei_neu() {
        let ordner = Pruefordner::neu("vorschau-wechsel");
        let alt_ort = ordner.ordner("alt");
        let neu_ort = ordner.ordner("neu");
        std::fs::write(alt_ort.join("tasks.txt"), "- [ ] Brot\n").expect("tasks.txt");
        let fremd = ordner.datei("fremd.txt", "fremd\n");
        let alt = Heimordner::am_ort(alt_ort.clone(), None);
        let neu = Heimordner::am_ort(neu_ort, None);
        let profile: Arc<Profile> = Arc::default();

        let mut modell = Vorschaumodell::neu();
        modell.datei_anzeigen(
            &alt_ort.join("tasks.txt"),
            Tafel::Hell,
            Arc::clone(&profile),
        );
        modell.oeffnen();
        modell.datei_anzeigen(&fremd, Tafel::Hell, Arc::clone(&profile));
        while modell.laedt_noch() {
            let _ = modell.einziehen();
            std::thread::yield_now();
        }
        assert!(modell.waehlen(0));
        assert_eq!(gerenderter_text(modell.aktiver_inhalt().clone()), "☐ Brot");

        let treffer = |tab: &Tabstand<'_>| {
            neu.sonderdatei(tab.pfad).is_some() || alt.sonderdatei(tab.pfad).is_some()
        };
        let auftraege = modell.neu_laden_wo(treffer, Tafel::Hell, &profile);
        assert_eq!(auftraege, 1, "allein der Tab mit tasks.txt laedt neu");
        assert!(modell.tabs[0].ladevorgang.is_some());
        assert!(modell.tabs[1].ladevorgang.is_none());
        while modell.laedt_noch() {
            let _ = modell.einziehen();
            std::thread::yield_now();
        }
        assert_eq!(
            gerenderter_text(modell.aktiver_inhalt().clone()),
            "☐ Brot",
            "am alten Ort erscheint tasks.txt nach dem Wechsel weiter gerendert"
        );
    }

    /// Ein Tab mit festem Inhalt und Pfad, ohne Auftrag.
    fn fester_tab(inhalt: Inhalt, pfad: &Path) -> Vorschautab {
        Vorschautab {
            titel: titel_von(pfad),
            inhalt,
            pfad: Some(pfad.to_path_buf()),
            archivname: None,
            archivquelle: None,
            ladevorgang: None,
            folge: None,
        }
    }

    /// Metadaten der Probe mit dem genannten Typ.
    fn metadaten_vom_typ(typ: Typ) -> Inhalt {
        Inhalt::Metadaten {
            metadaten: Metadaten {
                typ,
                ..probenmetadaten()
            },
            zaehlzeilen: Vec::new(),
            cloud: None,
        }
    }

    /// Entscheidung 1 des Plans
    /// `260929-1025_*_plan-werkseinstellungen-zuruecksetzen-und-neu-einlesen.md`:
    /// die Trefferfrage an einem Modell mit je einem Tab jeder
    /// `Inhalt`-Variante und einem ladenden Tab nimmt genau die
    /// Zusammenfassung, die Metadaten eines Ordners und einer Verknuepfung und
    /// den ladenden Tab; die Metadaten einer Datei nicht.
    #[test]
    fn die_profilfrage_nimmt_genau_die_profilabhaengigen_tabs() {
        let ordner = Pruefordner::neu("vorschau-profilfrage");
        let pfad = |name: &str| ordner.unter(name);
        let mut ladend = fester_tab(Inhalt::Text("alt".to_owned()), &pfad("laedt.txt"));
        ladend.ladevorgang = Some(Ladevorgang::starten(
            pfad("laedt-neu.txt"),
            Tafel::Hell,
            Arc::default(),
            krk_core::bild::aufnahmedatum,
            Cloudregel::betrieb(),
        ));
        let mut modell = Vorschaumodell::neu();
        modell.tabs = vec![
            fester_tab(Inhalt::Leer, &pfad("leer")),
            fester_tab(Inhalt::Text("t".to_owned()), &pfad("text.txt")),
            fester_tab(
                Inhalt::Markdown(Box::new(crate::markdown::rendern(
                    "# T\n",
                    Tafel::Hell,
                    crate::markdown::Lesart::Markdown,
                ))),
                &pfad("text.md"),
            ),
            fester_tab(
                Inhalt::Bild {
                    daten: Arc::new(vec![0]),
                    metadaten: None,
                },
                &pfad("bild.png"),
            ),
            fester_tab(
                Inhalt::Pdf {
                    daten: Arc::new(vec![0]),
                    metadaten: probenmetadaten(),
                },
                &pfad("seite.pdf"),
            ),
            fester_tab(Inhalt::Hinweis("h".to_owned()), &pfad("hinweis")),
            fester_tab(metadaten_vom_typ(Typ::Datei), &pfad("roh.bin")),
            fester_tab(metadaten_vom_typ(Typ::Ordner), &pfad("ordner")),
            fester_tab(metadaten_vom_typ(Typ::Verknuepfung), &pfad("verweis")),
            fester_tab(
                Inhalt::Zusammenfassung(krk_core::leseprofil::Zusammenfassung::neu(
                    "werkbank".to_owned(),
                    pfad("werkbank"),
                    Vec::new(),
                )),
                &pfad("werkbank"),
            ),
            fester_tab(probenfolge(&pfad("Fotos")), &pfad("Fotos")),
            ladend,
        ];

        let auftraege = modell.neu_laden_wo(
            |tab: &Tabstand<'_>| tab.haengt_an_den_profilen(),
            Tafel::Hell,
            &Arc::default(),
        );
        let neu_geladen: Vec<bool> = modell
            .tabs
            .iter()
            .map(|tab| tab.ladevorgang.is_some())
            .collect();
        assert_eq!(
            neu_geladen,
            [
                false, false, false, false, false, false, false, true, true, true, true, true
            ]
        );
        assert_eq!(auftraege, 5);
        assert_eq!(
            modell.tabs[11]
                .ladevorgang
                .as_ref()
                .map(|vorgang| &vorgang.pfad),
            Some(&pfad("laedt-neu.txt")),
            "ein ladender Tab laedt die Datei seines Auftrags neu, nicht die angezeigte"
        );
    }

    /// Entscheidung 1: ein verdeckter Tab wird wie der aktive neu geladen, der
    /// aktive bleibt der aktive, und nach der Lieferung zeigt ein Ordner, den
    /// erst der neue Satz erkennt, seine Zusammenfassung.
    #[test]
    fn ein_neuer_profilsatz_erreicht_auch_den_verdeckten_tab() {
        let ordner = Pruefordner::neu("vorschau-neuer-satz");
        let werkbank = ordner.ordner("fusion-workbench");
        let mut modell = Vorschaumodell::neu();
        modell.datei_anzeigen(&werkbank, Tafel::Hell, Arc::default());
        modell.oeffnen();
        let text = ordner.datei("notiz.txt", "notiz\n");
        modell.datei_anzeigen(&text, Tafel::Hell, Arc::default());
        while modell.laedt_noch() {
            let _ = modell.einziehen();
            std::thread::yield_now();
        }
        assert!(matches!(modell.tabs[0].inhalt, Inhalt::Metadaten { .. }));
        assert_eq!(modell.aktive_stelle(), 1);

        let profile = Arc::new(profile_aus(
            r#"
[[profil]]
name = "Eine Werkbank"
pfad = 'fusion-workbench$'

  [[profil.zeile]]
  beschriftung = "Datensaetze"
  zaehlung = { muster = '\.md$' }
"#,
        ));
        let auftraege = modell.neu_laden_wo(
            |tab: &Tabstand<'_>| tab.haengt_an_den_profilen(),
            Tafel::Hell,
            &profile,
        );
        assert_eq!(auftraege, 1, "allein der verdeckte Ordnertab laedt neu");
        assert_eq!(
            modell.aktive_stelle(),
            1,
            "der aktive Tab bleibt der aktive"
        );
        while modell.laedt_noch() {
            let _ = modell.einziehen();
            std::thread::yield_now();
        }
        assert_eq!(modell.aktive_stelle(), 1);
        assert!(
            matches!(modell.tabs[0].inhalt, Inhalt::Zusammenfassung(_)),
            "{:?}",
            modell.tabs[0].inhalt
        );
    }

    /// Setzt Inhalt und Pfad des aktiven Tabs unmittelbar.
    ///
    /// Die beiden gewoehnlichen Wege dorthin, [`Vorschaumodell::datei_anzeigen`]
    /// und [`Vorschaumodell::zwischenablage_anzeigen`], erreichen zusammen nicht
    /// jeden Wert von [`Inhalt`]: die Metadaten entstehen nur aus einer
    /// Datei, die keine Textdatei ist, das Bild nur aus einer lesbaren
    /// Bilddatei. Die Probe unten deckt die Fallunterscheidung vollstaendig ab
    /// und setzt deshalb hier an.
    fn tab_setzen(inhalt: Inhalt, pfad: Option<&str>) -> Vorschaumodell {
        let mut modell = Vorschaumodell::neu();
        modell.tabs[0].inhalt = inhalt;
        modell.tabs[0].pfad = pfad.map(PathBuf::from);
        modell
    }

    fn probenmetadaten() -> Metadaten {
        Metadaten {
            name: "probe.txt".to_owned(),
            pfad: PathBuf::from("/tmp/probe.txt"),
            groesse: 12,
            geaendert: SystemTime::UNIX_EPOCH,
            rechte: 0o644,
            typ: Typ::Datei,
        }
    }

    /// Die Art des angezeigten Eintrags kommt aus dem Inhalt des Tabs: ein
    /// Ordner ist einer, eine Datei und eine Verknuepfung sind keiner, und ohne
    /// Pfad gibt es keine Adresse (261102, Punkt 3c von `261030-1259`).
    #[test]
    fn die_aktive_adresse_traegt_die_art_aus_dem_inhalt() {
        let mit_typ = |typ| Inhalt::Metadaten {
            metadaten: Metadaten {
                typ,
                ..probenmetadaten()
            },
            zaehlzeilen: Vec::new(),
            cloud: None,
        };
        assert_eq!(
            tab_setzen(mit_typ(Typ::Ordner), Some("/tmp/unten")).aktive_adresse(),
            Some((PathBuf::from("/tmp/unten"), true)),
            "ein Ordner in den Metadaten ist ein Ordner"
        );
        assert_eq!(
            tab_setzen(mit_typ(Typ::Verknuepfung), Some("/tmp/zeiger")).aktive_adresse(),
            Some((PathBuf::from("/tmp/zeiger"), false)),
            "eine Verknuepfung ist, wie im Ordnermodell, kein Ordner"
        );
        assert_eq!(
            tab_setzen(mit_typ(Typ::Datei), Some("/tmp/probe.txt")).aktive_adresse(),
            Some((PathBuf::from("/tmp/probe.txt"), false)),
        );
        assert_eq!(
            tab_setzen(Inhalt::Text("eins".to_owned()), Some("/tmp/probe.txt")).aktive_adresse(),
            Some((PathBuf::from("/tmp/probe.txt"), false)),
        );
        assert_eq!(
            tab_setzen(Inhalt::Text("aus der Ablage".to_owned()), None).aktive_adresse(),
            None,
            "ohne Pfad keine Adresse"
        );
    }

    /// Das zweite und das dritte Abnahmekriterium von C10: die Nummern stehen
    /// beim rohen Inhalt einer Textdatei und sonst nirgends in der Vorschau.
    #[test]
    fn allein_der_text_einer_datei_traegt_zeilennummern() {
        assert!(
            tab_setzen(
                Inhalt::Text("eins\nzwei".to_owned()),
                Some("/tmp/probe.txt")
            )
            .zeigt_dateitext(),
            "der rohe Inhalt einer Textdatei"
        );
        assert!(
            !tab_setzen(Inhalt::Text("aus der Zwischenablage".to_owned()), None).zeigt_dateitext(),
            "Text ohne Datei: die Zwischenablage aus C10 der Runde 1"
        );
        assert!(!tab_setzen(Inhalt::Leer, None).zeigt_dateitext());
        assert!(
            !tab_setzen(
                Inhalt::Markdown(Box::new(crate::markdown::rendern(
                    "# Titel\n",
                    Tafel::Hell,
                    crate::markdown::Lesart::Markdown,
                ))),
                Some("/tmp/probe.md"),
            )
            .zeigt_dateitext(),
            "C4 der Runde 6: neben gerendertem Markdown steht keine Zahl"
        );
        assert!(
            !tab_setzen(Inhalt::Hinweis("leer".to_owned()), None).zeigt_dateitext(),
            "ein Hinweis hat keine Dateizeilen"
        );
        assert!(
            !tab_setzen(
                Inhalt::Metadaten {
                    metadaten: probenmetadaten(),
                    zaehlzeilen: Vec::new(),
                    cloud: None,
                },
                Some("/tmp/probe.bin")
            )
            .zeigt_dateitext(),
            "Metadaten stehen fuer eine Datei, sind aber nicht ihr Inhalt"
        );
        assert!(
            !tab_setzen(
                Inhalt::Bild {
                    daten: Arc::new(vec![0, 1, 2]),
                    metadaten: Some(probenmetadaten()),
                },
                Some("/tmp/probe.png"),
            )
            .zeigt_dateitext(),
            "ein Bild hat keine Zeilen"
        );
        assert!(
            !tab_setzen(
                Inhalt::Pdf {
                    daten: Arc::new(vec![b'%', b'P', b'D', b'F']),
                    metadaten: probenmetadaten(),
                },
                Some("/tmp/probe.pdf"),
            )
            .zeigt_dateitext(),
            "der Betrachter zeichnet Seiten und keine Zeilen (Runde 20)"
        );
        assert!(
            !tab_setzen(
                Inhalt::Zusammenfassung(krk_core::leseprofil::Zusammenfassung::neu(
                    "werkbank".to_owned(),
                    PathBuf::from("/tmp/probe/werkbank"),
                    Vec::new(),
                )),
                Some("/tmp/probe/werkbank"),
            )
            .zeigt_dateitext(),
            "die Zahlen zaehlten die Zeilen der Zusammenfassung, und daneben \
             steht keine Datei mit diesen Zeilen"
        );
        assert!(
            !tab_setzen(
                probenfolge(Path::new("/tmp/probe/Fotos")),
                Some("/tmp/probe/Fotos")
            )
            .zeigt_dateitext(),
            "eine Bildfolge zeigt ein Foto und keine Dateizeilen"
        );
    }

    // -----------------------------------------------------------------------
    // Die Zusammenfassung eines erkannten Ordners (Runde 16)
    // -----------------------------------------------------------------------

    /// Ein geprueftes Profilbuendel aus einem TOML-Text, wie die Ablage es
    /// beim Start liefert.
    ///
    /// Die Proben hier bauen ihre Profile aus Text und nicht aus
    /// [`krk_core::leseprofil::Profil::neu`], damit sie denselben Weg nehmen
    /// wie der Nutzer mit seiner `readers.toml`; der Fall der beschaedigten
    /// Datei gehoert der Ablage und wird dort abgenommen.
    fn profile_aus(text: &str) -> Profile {
        let datei: krk_core::leseprofil::datei::Profildatei = toml::from_str(text)
            .unwrap_or_else(|fehler| panic!("der Probentext ist kein lesbares TOML: {fehler}"));
        let (profile, meldungen) = krk_core::leseprofil::datei::pruefen(datei);
        assert!(meldungen.is_empty(), "unerwartete Meldungen: {meldungen:?}");
        profile
    }

    /// C2.5: ein Ordner ohne Treffer zeigt seine Metadaten mit allen sechs
    /// Angaben, unveraendert gegenueber dem Stand vor der Runde 16.
    ///
    /// Geprueft wird gegen ein Profilbuendel, das **nicht leer** ist: ein
    /// leeres liefe an der Erkennung ohnehin vorbei und sagte nichts darueber,
    /// was ein Profil tut, das seinen Ort nicht findet.
    #[test]
    fn ein_ordner_ohne_treffer_zeigt_weiter_alle_sechs_metadatenangaben() {
        let ordner = Pruefordner::neu("ohne-treffer");
        let profile = profile_aus(
            r#"
[[profil]]
name = "Eine Werkbank"
pfad = 'fusion-workbench$'
kennzeichen = '^\.fusion-setup$'

  [[profil.zeile]]
  beschriftung = "Datensaetze"
  zaehlung = { muster = '\.md$' }
"#,
        );

        let Inhalt::Metadaten { metadaten, .. } = laden(ordner.pfad(), Tafel::Hell, &profile)
        else {
            panic!("ohne Treffer bleibt es beim Zweig von vor der Runde");
        };
        assert_eq!(metadaten.name, titel_von(ordner.pfad()));
        assert_eq!(metadaten.pfad, ordner.pfad());
        assert_eq!(metadaten.typ, Typ::Ordner);
        assert_ne!(
            metadaten.geaendert,
            SystemTime::UNIX_EPOCH,
            "das Aenderungsdatum ist erhoben und nicht der Rueckfallwert"
        );
        assert_ne!(metadaten.rechte, 0, "die Rechte sind erhoben");
        // Die Groesse eines Ordners hat nach dem Doc-Kommentar von `Metadaten`
        // keine Aussage; abgelesen wird sie trotzdem und steht damit da.
        let _ = metadaten.groesse;
    }

    /// C1.1, C2.1 und C2.2 der Runde 19: ein Ordner mit leerem Profilsatz
    /// zeigt seine sechs Angaben und darunter die drei Zaehlzeilen.
    ///
    /// Geprueft wird die Uebersetzung der [`Auskunft`] in einen [`Inhalt`]:
    /// die Zeilen reisen strukturiert mit und tragen ihre Beschriftungen in
    /// der Reihenfolge aus Festlegung A1; was sie zaehlen, halten die Proben
    /// im Kern. Die Metadaten daneben bleiben die eines Ordners.
    #[test]
    fn ein_ordner_mit_leerem_profilsatz_traegt_drei_zaehlzeilen_unter_seinen_metadaten() {
        let ordner = Pruefordner::neu("zaehlzeilen");
        ordner.datei("eins.md", "a");
        ordner.datei(".zwei", "b");
        ordner.ordner("drei");

        let Inhalt::Metadaten {
            metadaten,
            zaehlzeilen,
            ..
        } = laden(ordner.pfad(), Tafel::Hell, &Profile::default())
        else {
            panic!("ein Ordner ohne Profiltreffer bleibt bei den Metadaten");
        };
        assert_eq!(metadaten.typ, Typ::Ordner);
        assert_eq!(metadaten.pfad, ordner.pfad());
        assert_eq!(
            zaehlzeilen
                .iter()
                .map(|zeile| (zeile.beschriftung(), zeile.wert().clone()))
                .collect::<Vec<_>>(),
            [
                (
                    "Dateien",
                    krk_core::leseprofil::Wert::ZahlMitVersteckten {
                        zahl: 2,
                        versteckt: 1
                    }
                ),
                (
                    "Ordner",
                    krk_core::leseprofil::Wert::ZahlMitVersteckten {
                        zahl: 1,
                        versteckt: 0
                    }
                ),
                (
                    "Verknüpfungen",
                    krk_core::leseprofil::Wert::ZahlMitVersteckten {
                        zahl: 0,
                        versteckt: 0
                    }
                ),
            ],
            "die drei Zaehlzeilen kommen nicht in der Gestalt an, die der Kern liefert"
        );
    }

    /// C1.6 und C1.7 der Runde 19: eine Verknuepfung bekommt keine Zaehlzeile,
    /// auch wenn sie auf einen Ordner zeigt, und eine Datei erst recht nicht.
    ///
    /// Die Verknuepfung zeigt auf denselben Ordner, der in der Probe darueber
    /// drei Zeilen bekommt; dass hier keine dasteht, liegt damit am
    /// ausgewaehlten Eintrag und nicht an seinem Ziel (Festlegung A4).
    #[test]
    fn eine_verknuepfung_und_eine_datei_tragen_keine_zaehlzeile() {
        let ordner = Pruefordner::neu("keine-zaehlzeilen");
        let ziel = ordner.ordner("ziel");
        std::fs::write(ziel.join("eins.md"), "a").expect("Probendatei");
        let verknuepfung = ordner.unter("auf-ziel");
        std::os::unix::fs::symlink(&ziel, &verknuepfung)
            .expect("die Verknuepfung laesst sich nicht anlegen");
        let binaer = ordner.datei("roh.bin", [0xFF, 0xFE, 0x00, 0x42]);

        for (pfad, typ) in [(&verknuepfung, Typ::Verknuepfung), (&binaer, Typ::Datei)] {
            let Inhalt::Metadaten {
                metadaten,
                zaehlzeilen,
                ..
            } = laden(pfad, Tafel::Hell, &Profile::default())
            else {
                panic!("{} gehoert in die Metadatenanzeige", pfad.display());
            };
            assert_eq!(metadaten.typ, typ);
            assert!(
                zaehlzeilen.is_empty(),
                "{} traegt Zaehlzeilen: {zaehlzeilen:?}",
                pfad.display()
            );
        }

        // Die Gegenprobe am Ziel: der Ordner selbst bekommt seine drei Zeilen.
        let Inhalt::Metadaten { zaehlzeilen, .. } = laden(&ziel, Tafel::Hell, &Profile::default())
        else {
            panic!("das Ziel der Verknuepfung gehoert in die Metadatenanzeige");
        };
        assert_eq!(zaehlzeilen.len(), 3, "das Ziel bekommt keine drei Zeilen");
    }

    /// Ein Ordner, den ein Profil erkennt, zeigt dessen Zeilen statt der
    /// Metadaten, samt der Kopfzeile aus Festlegung A6.
    #[test]
    fn ein_erkannter_ordner_zeigt_die_zeilen_seines_profils() {
        let ordner = Pruefordner::neu("mit-treffer");
        let werkbank = ordner.ordner("werkbank");
        std::fs::write(werkbank.join("eins.md"), "a").expect("Probendatei");
        std::fs::write(werkbank.join("zwei.md"), "b").expect("Probendatei");
        std::fs::write(werkbank.join("drei.txt"), "c").expect("Probendatei");

        let profile = profile_aus(
            r#"
[[profil]]
name = "Eine Werkbank"
pfad = 'werkbank$'

  [[profil.zeile]]
  beschriftung = "Datensaetze"
  zaehlung = { muster = '\.md$' }
"#,
        );

        let Inhalt::Zusammenfassung(zusammenfassung) = laden(&werkbank, Tafel::Hell, &profile)
        else {
            panic!("ein erkannter Ordner zeigt die Zeilen seines Profils");
        };
        // Die Kopfzeile aus A6: die eine Auskunft der Metadaten, die die
        // Ersetzung ueberlebt.
        assert_eq!(zusammenfassung.name(), "werkbank");
        assert_eq!(zusammenfassung.pfad(), &werkbank);
        assert_eq!(zusammenfassung.zeilen().len(), 1);
        assert_eq!(zusammenfassung.zeilen()[0].beschriftung(), "Datensaetze");
        assert_eq!(
            zusammenfassung.zeilen()[0].wert(),
            &krk_core::leseprofil::Wert::Zahl(2),
            "gezaehlt werden die zwei .md-Dateien und nicht die dritte daneben"
        );
    }

    /// C2.6: kein Profil greift auf eine Datei, auch dann nicht, wenn ihr Pfad
    /// ein Pfadmuster erfuellt.
    ///
    /// Das Muster `'werkbank'` trifft hier auf **jeden** der drei Pfade, denn
    /// alle drei liegen in einem Ordner dieses Namens. Waere die Frage nach dem
    /// Profil vor die Typunterscheidung gerutscht, saehe der Nutzer statt der
    /// Textdatei die Zeilen eines Profils.
    #[test]
    fn eine_datei_unter_einem_treffenden_pfadmuster_zeigt_weiter_ihren_inhalt() {
        let ordner = Pruefordner::neu("datei-unter-muster");
        let werkbank = ordner.ordner("werkbank");
        let text = werkbank.join("notiz.txt");
        std::fs::write(&text, "Erste Zeile\nZweite").expect("Probendatei");
        let bild = werkbank.join("bild.png");
        std::fs::write(&bild, [0x89, b'P', b'N', b'G']).expect("Probendatei");
        let binaer = werkbank.join("roh.bin");
        std::fs::write(&binaer, [0xFF, 0xFE, 0x00, 0x42]).expect("Probendatei");

        let profile = profile_aus(
            r#"
[[profil]]
name = "Eine Werkbank"
pfad = 'werkbank'

  [[profil.zeile]]
  beschriftung = "Datensaetze"
  zaehlung = { }
"#,
        );

        assert_eq!(
            laden(&text, Tafel::Hell, &profile),
            Inhalt::Text("Erste Zeile\nZweite".to_owned()),
            "eine Textdatei bis 1 MB zeigt weiter ihren Inhalt"
        );
        assert!(
            matches!(
                laden(&bild, Tafel::Hell, &profile),
                Inhalt::Bild {
                    metadaten: Some(_),
                    ..
                }
            ),
            "eine Bilddatei bis 64 MB zeigt weiter ihre Bytes"
        );
        assert!(
            matches!(
                laden(&binaer, Tafel::Hell, &profile),
                Inhalt::Metadaten { .. }
            ),
            "alles Uebrige zeigt weiter seine Metadaten"
        );
        // Die Gegenprobe am selben Buendel: der Ordner darum wird erkannt. Ohne
        // sie sagte die Probe darueber nur, dass das Muster nirgends trifft.
        assert!(
            matches!(
                laden(&werkbank, Tafel::Hell, &profile),
                Inhalt::Zusammenfassung(_)
            ),
            "dasselbe Muster trifft den Ordner sehr wohl"
        );
    }

    /// C4.7: die Zusammenfassung entsteht beim Auswaehlen und nicht im Voraus.
    ///
    /// Die Zusage ist eine Aussage ueber den **Baum** und an keinem
    /// Rueckgabewert abzulesen; geprueft wird sie deshalb an zwei Zaehlungen,
    /// die zusammen die Kette schliessen:
    ///
    /// 1. In `crates/krk-ui` wird [`krk_core::leseprofil::zusammenfassen`] an
    ///    genau einer Stelle gerufen, und die steht in dieser Datei. Gezaehlt
    ///    wird allein diese Kiste: `krk-core` erklaert die Funktion und prueft
    ///    sie in eigenen Proben ab, und beides sind keine Rufer der
    ///    Oberflaeche.
    /// 2. In dieser Datei ruft ausserhalb des Pruefmoduls genau eine Stelle
    ///    [`laden`], naemlich der Rumpf des Arbeitsfadens in
    ///    [`Ladevorgang::starten`]. Der Faden entsteht allein in
    ///    [`Vorschaumodell::datei_anzeigen`], also fuer einen ausgewaehlten
    ///    Eintrag.
    ///
    /// Zusammen: ein Ordner, den der Nutzer nie auswaehlt, erreicht
    /// `zusammenfassen` nicht und kostet damit keinen Verzeichnisleselauf und
    /// keine Dateioeffnung.
    ///
    /// **Die verbleibende Blindheit**, wie im Kopf von [`crate::quellbaum`]
    /// ausgeschrieben: ein Aufruf unter anderem Namen, also ein
    /// `use … as anders;`, entginge beiden Zaehlungen.
    #[test]
    fn zusammenfassen_hat_einen_rufer_und_der_haengt_am_arbeitsfaden() {
        let name = concat!("zusammen", "fassen");
        let rufer: Vec<(String, usize)> = crate::quellbaum::quelldateien()
            .into_iter()
            .filter(|(datei, _)| datei.starts_with("krk-ui/"))
            .map(|(datei, inhalt)| (datei, crate::quellbaum::aufrufstellen(&inhalt, name)))
            .filter(|(_, zahl)| *zahl > 0)
            .collect();
        assert_eq!(
            rufer,
            vec![("krk-ui/src/vorschaumodell.rs".to_owned(), 1)],
            "in krk-ui ruft genau eine Stelle {name}, und sie steht in dieser Datei"
        );

        let (_, diese_datei) = crate::quellbaum::quelldateien()
            .into_iter()
            .find(|(datei, _)| datei == "krk-ui/src/vorschaumodell.rs")
            .expect("diese Datei steht im Quellbaum");
        let (ohne_proben, _) = diese_datei
            .split_once("#[cfg(test)]")
            .expect("das Pruefmodul dieser Datei ist mit #[cfg(test)] angemeldet");
        assert_eq!(
            crate::quellbaum::aufrufstellen(ohne_proben, concat!("la", "den")),
            1,
            "ausserhalb des Pruefmoduls ruft genau der Arbeitsfaden laden"
        );
    }

    // -----------------------------------------------------------------------
    // Die Bildfolge (Schritt 6 des Plans der Bildfolge)
    // -----------------------------------------------------------------------

    use std::sync::atomic::AtomicUsize;
    use std::time::Instant;

    /// Ein Profil fuer den Ordner `Fotos` mit Bildfolge und ohne Zeilen.
    fn fotoprofil() -> Arc<Profile> {
        Arc::new(profile_aus(
            "[[profil]]\nname = \"Fotos\"\npfad = '/Fotos$'\nbildfolge = { }\n",
        ))
    }

    /// Zieht ein, bis `fertig` ja sagt; nach fuenf Sekunden ist das ein
    /// Befund und kein Warten mehr.
    fn bis(modell: &mut Vorschaumodell, fertig: impl Fn(&Vorschaumodell) -> bool) {
        let beginn = Instant::now();
        while !fertig(modell) {
            let _ = modell.einziehen();
            assert!(
                beginn.elapsed() < Duration::from_secs(5),
                "die Vorschau ist nicht fertig geworden"
            );
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    fn folge_des_aktiven(modell: &Vorschaumodell) -> &Folgeanzeige {
        match modell.aktiver_inhalt() {
            Inhalt::Bildfolge(folge) => folge,
            anderes => panic!("keine Bildfolge, sondern {anderes:?}"),
        }
    }

    static FREI_VORBEREITET: AtomicBool = AtomicBool::new(false);

    fn wartender_leser(_: &Path) -> Option<Aufnahmezeit> {
        while !FREI_VORBEREITET.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(1));
        }
        None
    }

    /// Entscheidung 10: die erste Meldung ist die Folge mit ihrem Hinweis,
    /// und `laedt_noch` ist danach falsch, obwohl die Gruppe aussteht;
    /// `wartet_noch` haelt den Takt. Nach der Nachlieferung steht das Foto.
    #[test]
    fn die_folge_steht_mit_hinweis_bevor_die_gruppen_geordnet_sind() {
        let ordner = Pruefordner::neu("bildfolge-hinweis");
        let fotos = ordner.ordner("Fotos");
        ordner.datei("Fotos/a.jpg", b"");
        ordner.datei("Fotos/b.jpg", b"");
        let mut modell = Vorschaumodell::neu();
        modell.datumsleser = wartender_leser;
        modell.datei_anzeigen(&fotos, Tafel::Hell, fotoprofil());
        bis(&mut modell, |modell| !modell.laedt_noch());

        let folge = folge_des_aktiven(&modell);
        assert_eq!(
            *folge.bild(),
            Inhalt::Hinweis("Die Bildfolge wird vorbereitet: 2 Fotos.".to_owned())
        );
        assert_eq!(modell.bildstand(), Some((1, 2, Kuerzung::default())));
        assert!(modell.wartet_noch(), "die Gruppe steht noch aus");

        FREI_VORBEREITET.store(true, Ordering::SeqCst);
        bis(&mut modell, |modell| !modell.wartet_noch());
        assert!(
            matches!(folge_des_aktiven(&modell).bild(), Inhalt::Bild { .. }),
            "nach der Nachlieferung steht das Foto"
        );
    }

    static GERUFEN_ABBRUCH: AtomicUsize = AtomicUsize::new(0);
    static FREI_ABBRUCH: AtomicBool = AtomicBool::new(false);

    fn haltender_leser(_: &Path) -> Option<Aufnahmezeit> {
        GERUFEN_ABBRUCH.fetch_add(1, Ordering::SeqCst);
        while !FREI_ABBRUCH.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(1));
        }
        None
    }

    /// C5.4: ein zweiter Auftrag mit anderem Pfad setzt die Abbruchmarke, und
    /// der Leser wird danach nicht mehr gerufen.
    #[test]
    fn ein_auswahlwechsel_haelt_das_lesen_der_aufnahmedaten_an() {
        let ordner = Pruefordner::neu("bildfolge-abbruch");
        let fotos = ordner.ordner("Fotos");
        for name in ["a.jpg", "b.jpg", "c.jpg", "d.jpg"] {
            ordner.datei(&format!("Fotos/{name}"), b"");
        }
        let anderes = ordner.datei("notiz.txt", "notiz\n");
        let mut modell = Vorschaumodell::neu();
        modell.datumsleser = haltender_leser;
        modell.datei_anzeigen(&fotos, Tafel::Hell, fotoprofil());
        let beginn = Instant::now();
        while GERUFEN_ABBRUCH.load(Ordering::SeqCst) == 0 {
            let _ = modell.einziehen();
            assert!(beginn.elapsed() < Duration::from_secs(5));
            std::thread::sleep(Duration::from_millis(1));
        }
        modell.datei_anzeigen(&anderes, Tafel::Hell, fotoprofil());
        FREI_ABBRUCH.store(true, Ordering::SeqCst);
        bis(&mut modell, |modell| !modell.wartet_noch());
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(
            GERUFEN_ABBRUCH.load(Ordering::SeqCst),
            1,
            "nach dem Auswahlwechsel wurde weiter gelesen"
        );
        assert_eq!(*modell.aktiver_inhalt(), Inhalt::Text("notiz\n".to_owned()));
    }

    static GERUFEN_GLEICH: AtomicUsize = AtomicUsize::new(0);

    fn zaehlender_leser(_: &Path) -> Option<Aufnahmezeit> {
        GERUFEN_GLEICH.fetch_add(1, Ordering::SeqCst);
        None
    }

    /// Entscheidung 8: derselbe Pfad erneut gemeldet laesst die stehende
    /// Folge stehen und liest nichts neu.
    #[test]
    fn derselbe_pfad_laesst_die_stehende_folge_stehen() {
        let ordner = Pruefordner::neu("bildfolge-gleich");
        let fotos = ordner.ordner("Fotos");
        ordner.datei("Fotos/a.jpg", b"");
        ordner.datei("Fotos/b.jpg", b"");
        let mut modell = Vorschaumodell::neu();
        modell.datumsleser = zaehlender_leser;
        modell.datei_anzeigen(&fotos, Tafel::Hell, fotoprofil());
        bis(&mut modell, |modell| {
            !modell.laedt_noch() && !modell.wartet_noch()
        });
        let vorher = modell.aktiver_inhalt().clone();
        let gerufen = GERUFEN_GLEICH.load(Ordering::SeqCst);
        assert_eq!(gerufen, 2);

        modell.datei_anzeigen(&fotos, Tafel::Hell, fotoprofil());
        assert!(
            !modell.laedt_noch(),
            "es wurde kein neuer Auftrag gestartet"
        );
        assert_eq!(*modell.aktiver_inhalt(), vorher);
        assert_eq!(GERUFEN_GLEICH.load(Ordering::SeqCst), gerufen);
    }

    /// C2.7: ein Foto ueber der Bildgrenze bleibt in der Folge und zeigt an
    /// seiner Stelle seine Metadaten.
    #[test]
    fn ein_foto_ueber_der_bildgrenze_zeigt_an_seiner_stelle_die_metadaten() {
        let ordner = Pruefordner::neu("bildfolge-gross");
        let fotos = ordner.ordner("Fotos");
        let gross = ordner.datei("Fotos/gross.jpg", b"");
        std::fs::File::options()
            .write(true)
            .open(&gross)
            .and_then(|datei| datei.set_len(BILDGRENZE + 1))
            .expect("die Datei laesst sich luecken");
        let mut modell = Vorschaumodell::neu();
        modell.datumsleser = |_: &Path| None;
        modell.datei_anzeigen(&fotos, Tafel::Hell, fotoprofil());
        bis(&mut modell, |modell| {
            !modell.laedt_noch() && !modell.wartet_noch()
        });
        assert!(
            matches!(folge_des_aktiven(&modell).bild(), Inhalt::Metadaten { .. }),
            "{:?}",
            folge_des_aktiven(&modell).bild()
        );
    }

    /// `gruppe_ordnen` hat im Betriebscode genau einen Rufer, und er steht in
    /// `nachliefern`, das allein der Faden aus `Ladevorgang::starten` ruft;
    /// nach dem Muster von
    /// `zusammenfassen_hat_einen_rufer_und_der_haengt_am_arbeitsfaden`.
    #[test]
    fn gruppe_ordnen_hat_einen_rufer_und_der_haengt_am_arbeitsfaden() {
        let name = concat!("gruppe_", "ordnen");
        let rufer: Vec<(String, usize)> = crate::quellbaum::quelldateien()
            .into_iter()
            .filter(|(datei, _)| datei.starts_with("krk-ui/"))
            .map(|(datei, inhalt)| (datei, crate::quellbaum::aufrufstellen(&inhalt, name)))
            .filter(|(_, zahl)| *zahl > 0)
            .collect();
        assert_eq!(
            rufer,
            vec![("krk-ui/src/vorschaumodell.rs".to_owned(), 1)],
            "in krk-ui ruft genau eine Stelle {name}"
        );
        let (_, diese_datei) = crate::quellbaum::quelldateien()
            .into_iter()
            .find(|(datei, _)| datei == "krk-ui/src/vorschaumodell.rs")
            .expect("diese Datei steht im Quellbaum");
        let (ohne_proben, _) = diese_datei
            .split_once("#[cfg(test)]")
            .expect("das Pruefmodul dieser Datei ist mit #[cfg(test)] angemeldet");
        let rumpf = ohne_proben
            .split_once(concat!("fn nach", "liefern("))
            .map(|(_, rest)| rest)
            .and_then(|rest| rest.split_once("\n}\n"))
            .map(|(rumpf, _)| rumpf)
            .expect("nachliefern steht in dieser Datei");
        assert_eq!(crate::quellbaum::aufrufstellen(rumpf, name), 1);
        assert_eq!(
            crate::quellbaum::aufrufstellen(ohne_proben, concat!("nach", "liefern")),
            1,
            "ausserhalb des Pruefmoduls ruft genau der Arbeitsfaden nachliefern"
        );
    }

    // -----------------------------------------------------------------------
    // Blaettern (Schritt 8 des Plans der Bildfolge)
    // -----------------------------------------------------------------------

    /// Ein Jahr mit drei Monaten: `01` mit zwei Fotos, `02` ohne, `03` mit
    /// einem. Liefert den Ordner des Jahres.
    fn jahr_mit_drei_monaten(ordner: &Pruefordner) -> PathBuf {
        let jahr = ordner.ordner("Fotos/2008");
        for monat in ["01", "02", "03"] {
            ordner.ordner(&format!("Fotos/2008/{monat}"));
        }
        ordner.datei("Fotos/2008/01/a.jpg", b"");
        ordner.datei("Fotos/2008/01/b.jpg", b"");
        ordner.datei("Fotos/2008/02/notiz.txt", b"");
        ordner.datei("Fotos/2008/03/c.jpg", b"");
        jahr
    }

    fn jahresprofil() -> Arc<Profile> {
        Arc::new(profile_aus(
            "[[profil]]\nname = \"Jahr\"\npfad = '/Fotos/[0-9]{4}$'\nbildfolge = { ordner = \"*\" }\n",
        ))
    }

    fn name_des_fotos(modell: &Vorschaumodell) -> Option<String> {
        folge_des_aktiven(modell)
            .foto()
            .and_then(|foto| foto.pfad().file_name())
            .map(|name| name.to_string_lossy().into_owned())
    }

    /// C2.5, C3.3 und C3.5: vorwaerts ueber das Ende eines Monats auf das
    /// erste Foto des naechsten mit Fotos, am Anfang und am Ende nichts, und
    /// der Zaehler folgt der Stelle.
    #[test]
    fn das_blaettern_laeuft_ueber_die_monate_und_haelt_an_den_enden() {
        let ordner = Pruefordner::neu("bildfolge-blaettern");
        let jahr = jahr_mit_drei_monaten(&ordner);
        let mut modell = Vorschaumodell::neu();
        modell.datumsleser = |_: &Path| None;
        modell.datei_anzeigen(&jahr, Tafel::Hell, jahresprofil());
        bis(&mut modell, |modell| {
            !modell.laedt_noch() && !modell.wartet_noch()
        });
        assert_eq!(modell.bildstand(), Some((1, 3, Kuerzung::default())));

        assert!(
            !modell.blaettern(Blaetterrichtung::Zurueck),
            "auf dem ersten Foto tut Zurueck nichts"
        );
        assert!(modell.blaettern(Blaetterrichtung::Vor));
        assert!(modell.blaettern(Blaetterrichtung::Vor));
        assert_eq!(modell.bildstand(), Some((3, 3, Kuerzung::default())));
        assert_eq!(name_des_fotos(&modell).as_deref(), Some("c.jpg"));
        assert!(
            !modell.blaettern(Blaetterrichtung::Vor),
            "auf dem letzten Foto tut Vor nichts und beginnt nicht von vorn"
        );
        bis(&mut modell, |modell| !modell.wartet_noch());
        assert!(matches!(
            folge_des_aktiven(&modell).bild(),
            Inhalt::Bild { .. }
        ));
        assert!(modell.blaettern(Blaetterrichtung::Zurueck));
        assert_eq!(modell.bildstand(), Some((2, 3, Kuerzung::default())));
    }

    /// Die Frage der Zulaessigkeit nach der Bildfolge antwortet allein fuer
    /// den Pfad der Folge und nie, solange ein neuerer Auftrag wartet
    /// (`issues/260929-1646_*_lage-bildfolge-fragt-allein-den-vorschauinhalt-*.md`).
    ///
    /// **Zwei Lagen.** Ein anderer Pfad steht fuer den Fensterwechsel: das
    /// andere Dateifenster beschreibt etwas anderes, und die Folge des ersten
    /// steht noch da. Der Auftrag vor dem Einziehen steht fuer den
    /// Auswahlwechsel: der Tab zeigt die alte Folge weiter, und weder ihr Pfad
    /// noch der neue bekommt ein Ja. **Ihre Blindheit:** dass
    /// `Anwendungsdelegierter::lage` mit dem Pfad des aktiven Dateifensters
    /// fragt, haelt die Quelltextprobe in `blaetterproben` und nicht diese.
    #[test]
    fn die_bildfolge_gilt_allein_fuer_ihren_pfad_und_nicht_vor_einer_neuen_lieferung() {
        let ordner = Pruefordner::neu("bildfolge-zugehoerig");
        let jahr = jahr_mit_drei_monaten(&ordner);
        let mut modell = Vorschaumodell::neu();
        modell.datumsleser = |_: &Path| None;
        modell.datei_anzeigen(&jahr, Tafel::Hell, jahresprofil());
        assert!(
            !modell.zeigt_bildfolge_von(&jahr),
            "vor der ersten Lieferung steht keine Folge"
        );
        bis(&mut modell, |modell| !modell.laedt_noch());
        assert!(modell.zeigt_bildfolge_von(&jahr));

        let anderswo = ordner.ordner("anderswo");
        assert!(
            !modell.zeigt_bildfolge_von(&anderswo),
            "die Folge gilt fuer den Pfad eines anderen Dateifensters"
        );

        let datei = jahr.join("01").join("a.jpg");
        modell.datei_anzeigen(&datei, Tafel::Hell, jahresprofil());
        assert!(
            matches!(modell.aktiver_inhalt(), Inhalt::Bildfolge(_)),
            "die Probe setzt voraus, dass die alte Folge bis zur Lieferung steht"
        );
        assert!(
            !modell.zeigt_bildfolge_von(&jahr),
            "die alte Folge gilt noch, obwohl ein neuer Auftrag wartet"
        );
        assert!(
            !modell.zeigt_bildfolge_von(&datei),
            "die alte Folge gilt fuer den neuen Pfad"
        );
    }

    static FREI_MAERZ: AtomicBool = AtomicBool::new(false);

    fn maerz_wartet(pfad: &Path) -> Option<Aufnahmezeit> {
        if pfad.to_string_lossy().contains("/03/") {
            while !FREI_MAERZ.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(1));
            }
        }
        None
    }

    /// Entscheidung 15: eine Stelle in einer noch nicht geordneten Gruppe zeigt
    /// den Hinweis und nach der Nachlieferung das Foto.
    #[test]
    fn eine_stelle_in_einer_ungeordneten_gruppe_zeigt_den_hinweis_bis_sie_eintrifft() {
        let ordner = Pruefordner::neu("bildfolge-ungeordnet");
        let jahr = jahr_mit_drei_monaten(&ordner);
        let mut modell = Vorschaumodell::neu();
        modell.datumsleser = maerz_wartet;
        modell.datei_anzeigen(&jahr, Tafel::Hell, jahresprofil());
        bis(&mut modell, |modell| {
            matches!(
                folge_des_aktiven_oder_nichts(modell),
                Some(Inhalt::Bild { .. })
            )
        });
        assert!(modell.blaettern(Blaetterrichtung::Vor));
        assert!(modell.blaettern(Blaetterrichtung::Vor));
        assert_eq!(modell.bildstand(), Some((3, 3, Kuerzung::default())));
        assert!(matches!(
            folge_des_aktiven(&modell).bild(),
            Inhalt::Hinweis(_)
        ));
        assert_eq!(name_des_fotos(&modell), None, "die Gruppe steht noch aus");

        FREI_MAERZ.store(true, Ordering::SeqCst);
        bis(&mut modell, |modell| !modell.wartet_noch());
        assert_eq!(name_des_fotos(&modell).as_deref(), Some("c.jpg"));
        assert!(matches!(
            folge_des_aktiven(&modell).bild(),
            Inhalt::Bild { .. }
        ));
    }

    fn folge_des_aktiven_oder_nichts(modell: &Vorschaumodell) -> Option<&Inhalt> {
        match modell.aktiver_inhalt() {
            Inhalt::Bildfolge(folge) => Some(folge.bild()),
            _ => None,
        }
    }

    /// Eine Bildfolge mit einem Foto, fuer die Proben, die einen Wert jeder
    /// Variante von [`Inhalt`] brauchen. Der Pfad benennt nur den
    /// Pruefordner; die Folge entsteht ueber denselben Weg wie im Betrieb.
    fn probenfolge(zweck: &Path) -> Inhalt {
        use krk_core::leseprofil::bildfolge::verzeichnis_erheben;
        use krk_core::leseprofil::{Bildfolgeangabe, Ortsangabe};
        let ordner =
            crate::pruefordner::Pruefordner::neu(&format!("probenfolge-{}", titel_von(zweck)));
        ordner.datei("a.jpg", b"");
        let wurzel = std::fs::canonicalize(ordner.pfad()).expect("der Pruefordner loest sich auf");
        let verzeichnis = verzeichnis_erheben(
            &Bildfolgeangabe::neu(Ortsangabe::wurzel()),
            ordner.pfad(),
            &wurzel,
        )
        .expect("die Folge laesst sich erheben");
        Inhalt::Bildfolge(Box::new(Folgeanzeige::neu(verzeichnis)))
    }

    // --- Eine Datei, die nur in der Cloud liegt -------------------------------
    //
    // Ein echter Platzhalter steht in keiner Probe: `SF_DATALESS` setzt allein
    // der Kern fuer ein Dateisystem mit File-Provider-Domaene. Die Proben
    // reichen deshalb eine Platzhalterfrage herein, die am Namensteil `wolke`
    // entscheidet, eine kurze Wartezeit und einen eigenen Ladeplatz, den sie
    // zaehlen. Die Zeitabstaende rechnen mit Spielraum (50 ms Wartezeit gegen
    // 5 ms Abstand), weil eng gezogene Zeitproben hier ausfallen.

    /// Die Platzhalterfrage der Proben: ja fuer jeden Namen mit `wolke`.
    fn ist_wolke(pfad: &Path, _angaben: &std::fs::Metadata) -> bool {
        pfad.file_name()
            .is_some_and(|name| name.to_string_lossy().contains("wolke"))
    }

    /// Ein Modell mit der Platzhalterfrage der Proben, der genannten
    /// Wartezeit und einem eigenen Ladeplatz, den die Probe mitbekommt.
    fn wolkenmodell(wartezeit: Duration) -> (Vorschaumodell, Arc<Ladeplatz>) {
        let platz = Arc::new(Ladeplatz::neu());
        let mut modell = Vorschaumodell::neu();
        modell.cloud = Cloudregel {
            ladeplatz: Arc::clone(&platz),
            wartezeit,
            ist_platzhalter: ist_wolke,
        };
        (modell, platz)
    }

    /// Ob der aktive Tab die Metadaten mit genau diesem Cloudhinweis zeigt.
    fn zeigt_cloudhinweis(modell: &Vorschaumodell, erwartet: Cloudhinweis) -> bool {
        matches!(
            modell.aktiver_inhalt(),
            Inhalt::Metadaten { cloud: Some(hinweis), .. } if *hinweis == erwartet
        )
    }

    /// Zieht ein, bis der aktive Tab die vorlaeufige Meldung zeigt.
    fn bis_cloudhinweis_laedt(modell: &mut Vorschaumodell) {
        let beginn = std::time::Instant::now();
        while !zeigt_cloudhinweis(modell, Cloudhinweis::Laedt) {
            let _ = modell.einziehen();
            assert!(
                beginn.elapsed() < Duration::from_secs(10),
                "die vorlaeufige Meldung kommt nicht"
            );
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// Zehn Auswahlwechsel im Abstand von 5 ms ueber Dateien, die nur in der
    /// Cloud liegen: die ersten neun belegen den Ladeplatz nie, die zehnte
    /// genau einmal, und sie wird gezeigt.
    #[test]
    fn schnelles_weiterbewegen_laedt_allein_die_letzte_cloud_datei() {
        let ordner = Pruefordner::neu("wolke-zehn");
        let pfade: Vec<PathBuf> = (0..10)
            .map(|stelle| ordner.datei(&format!("wolke-{stelle}.txt"), format!("inhalt {stelle}")))
            .collect();
        let (mut modell, platz) = wolkenmodell(Duration::from_millis(50));

        for pfad in &pfade {
            modell.datei_anzeigen(pfad, Tafel::Hell, Arc::default());
            std::thread::sleep(Duration::from_millis(5));
        }
        bis_geliefert(&mut modell);

        assert_eq!(
            *modell.aktiver_inhalt(),
            Inhalt::Text("inhalt 9".to_owned()),
            "die zehnte Datei wird gezeigt"
        );
        assert_eq!(modell.aktiver_pfad().as_deref(), Some(pfade[9].as_path()));
        assert_eq!(
            platz.belegungen(),
            1,
            "allein die zehnte Datei hat den Ladeplatz belegt"
        );
    }

    /// Haelt die Probe den Platz selbst, waehrend die Auswahl zweimal
    /// wechselt, bestehen nie zwei Belegungen zugleich, und die ueberholten
    /// Vorgaenge belegen nach der Freigabe nicht mehr.
    #[test]
    fn hoechstens_ein_cloud_download_besteht_zugleich() {
        let ordner = Pruefordner::neu("wolke-platz");
        let erste = ordner.datei("wolke-a.txt", "a");
        let zweite = ordner.datei("wolke-b.txt", "b");
        let dritte = ordner.datei("wolke-c.txt", "c");
        let (mut modell, platz) = wolkenmodell(Duration::from_millis(50));
        let gehalten = platz
            .belegen(&|| true)
            .expect("der freie Platz wird belegt");

        // Jede Auswahl ruht laenger als die Wartezeit, ihr Faden steht also
        // vor dem belegten Platz, wenn die naechste kommt.
        modell.datei_anzeigen(&erste, Tafel::Hell, Arc::default());
        std::thread::sleep(Duration::from_millis(120));
        modell.datei_anzeigen(&zweite, Tafel::Hell, Arc::default());
        std::thread::sleep(Duration::from_millis(120));
        modell.datei_anzeigen(&dritte, Tafel::Hell, Arc::default());
        std::thread::sleep(Duration::from_millis(120));
        assert!(modell.laedt_noch(), "die dritte wartet auf den Platz");
        drop(gehalten);
        bis_geliefert(&mut modell);

        assert_eq!(*modell.aktiver_inhalt(), Inhalt::Text("c".to_owned()));
        assert_eq!(platz.hoechstens_zugleich(), 1);
        assert_eq!(
            platz.belegungen(),
            2,
            "belegt haben die Probe und die dritte Datei, keine der ueberholten"
        );
    }

    /// Eine Datei, die nur in der Cloud liegt und groesser ist als die Grenze
    /// ihrer Leseart, ergibt den Hinweis `ZuGross`, ohne zu warten und ohne
    /// den Platz zu belegen.
    #[test]
    fn eine_cloud_datei_ueber_der_grenze_wird_nicht_geladen() {
        let ordner = Pruefordner::neu("wolke-gross");
        let gross = usize::try_from(TEXTGRENZE).expect("die Grenze passt") + 1;
        let pfad = ordner.datei("wolke-gross.txt", vec![b'a'; gross]);
        let (mut modell, platz) = wolkenmodell(Duration::from_secs(5));

        let beginn = std::time::Instant::now();
        modell.datei_anzeigen(&pfad, Tafel::Hell, Arc::default());
        bis_geliefert(&mut modell);

        assert!(
            beginn.elapsed() < Duration::from_secs(2),
            "ueber der Grenze wird nicht gewartet: {:?}",
            beginn.elapsed()
        );
        assert!(zeigt_cloudhinweis(
            &modell,
            Cloudhinweis::ZuGross { grenze: TEXTGRENZE }
        ));
        assert_eq!(platz.belegungen(), 0);
    }

    /// Vor der endgueltigen Meldung steht der Hinweis `Laedt` im aktiven Tab,
    /// und `laedt_noch` bleibt wahr, bis der Inhalt kommt.
    #[test]
    fn vor_dem_download_steht_der_hinweis_und_das_laden_laeuft_noch() {
        let ordner = Pruefordner::neu("wolke-hinweis");
        let pfad = ordner.datei("wolke.txt", "geladen");
        let (mut modell, platz) = wolkenmodell(Duration::from_millis(50));
        let gehalten = platz
            .belegen(&|| true)
            .expect("der freie Platz wird belegt");

        modell.datei_anzeigen(&pfad, Tafel::Hell, Arc::default());
        bis_cloudhinweis_laedt(&mut modell);
        assert!(
            modell.laedt_noch(),
            "die vorlaeufige Meldung beendet das Laden nicht"
        );
        assert_eq!(modell.aktiver_pfad().as_deref(), Some(pfad.as_path()));

        std::thread::sleep(Duration::from_millis(100));
        let _ = modell.einziehen();
        assert!(zeigt_cloudhinweis(&modell, Cloudhinweis::Laedt));
        assert!(modell.laedt_noch());

        drop(gehalten);
        bis_geliefert(&mut modell);
        assert_eq!(*modell.aktiver_inhalt(), Inhalt::Text("geladen".to_owned()));
    }

    /// Eine lokale Datei belegt den Platz nie und erscheint ohne die
    /// Wartezeit (L7).
    #[test]
    fn eine_lokale_datei_wartet_nicht_und_belegt_den_platz_nie() {
        let ordner = Pruefordner::neu("wolke-lokal");
        let pfad = ordner.datei("lokal.txt", "sofort");
        let (mut modell, platz) = wolkenmodell(Duration::from_secs(5));

        let beginn = std::time::Instant::now();
        modell.datei_anzeigen(&pfad, Tafel::Hell, Arc::default());
        bis_geliefert(&mut modell);

        assert!(
            beginn.elapsed() < Duration::from_secs(2),
            "die lokale Datei hat gewartet: {:?}",
            beginn.elapsed()
        );
        assert_eq!(*modell.aktiver_inhalt(), Inhalt::Text("sofort".to_owned()));
        assert_eq!(platz.belegungen(), 0);
    }

    /// Laesst sich eine Datei, die nur in der Cloud liegt, nicht lesen, sagen
    /// ihre Metadaten `NichtGeladen`; eine lokale behaelt dieselben Metadaten
    /// ohne Hinweis.
    #[test]
    fn eine_unlesbare_cloud_datei_sagt_nicht_geladen() {
        use std::os::unix::fs::PermissionsExt as _;
        let ordner = Pruefordner::neu("wolke-unlesbar");
        let wolke = ordner.datei("wolke.txt", "geheim");
        let lokal = ordner.datei("lokal.txt", "geheim");
        for pfad in [&wolke, &lokal] {
            std::fs::set_permissions(pfad, std::fs::Permissions::from_mode(0o000))
                .expect("die Rechte lassen sich nehmen");
        }
        let regel = Cloudregel {
            ladeplatz: Arc::new(Ladeplatz::neu()),
            wartezeit: Duration::ZERO,
            ist_platzhalter: ist_wolke,
        };
        let umstand = Ladeumstand {
            regel: &regel,
            weiter: &|| true,
            vorlaeufig: &|_| {},
        };
        let wie = |pfad: &Path| match super::laden(pfad, Tafel::Hell, &Profile::default(), &umstand)
        {
            Some(Inhalt::Metadaten { cloud, .. }) => cloud,
            anderes => panic!("eine unlesbare Datei zeigt ihre Metadaten: {anderes:?}"),
        };
        assert_eq!(wie(&wolke), Some(Cloudhinweis::NichtGeladen));
        assert_eq!(wie(&lokal), None);
        assert_eq!(regel.ladeplatz.belegungen(), 1);
    }

    /// Der Ladeplatz wird frei, sobald das Lesen zurueckgekehrt ist, und nicht
    /// erst nach dem Aufbereiten. Am laufenden Faden laesst sich das nicht
    /// beobachten, weil das Aufbereiten nichts zurueckruft; gehalten wird
    /// deshalb die Reihenfolge im Rumpf von `laden` (lesen, freigeben,
    /// aufbereiten) und dass `aufbereiten` keinen Leseweg ruft.
    #[test]
    fn der_ladeplatz_wird_vor_dem_aufbereiten_frei() {
        let quelle = include_str!("vorschaumodell.rs");
        let code = quelle
            .split_once(concat!("#[cfg(test)]\nmod ", "tests {"))
            .map_or(quelle, |(vorne, _)| vorne);
        let rumpf = |kopf: &str| -> &str {
            let beginn = code
                .find(kopf)
                .unwrap_or_else(|| panic!("{kopf} steht nicht im Code"));
            let rest = &code[beginn..];
            let ende = rest
                .find("\n}\n")
                .unwrap_or_else(|| panic!("der Rumpf von {kopf} endet nicht"));
            &rest[..ende]
        };
        let laden = rumpf("\nfn laden(\n");
        let stelle = |nadel: &str| {
            laden
                .find(nadel)
                .unwrap_or_else(|| panic!("{nadel} steht nicht in laden"))
        };
        let lesen = stelle(concat!("roh_", "lesen("));
        let frei = stelle(concat!("drop(", "belegung)"));
        let aufbereiten = stelle(concat!("aufbe", "reiten("));
        assert!(lesen < frei, "der Platz wird erst nach dem Lesen frei");
        assert!(
            frei < aufbereiten,
            "der Platz wird vor dem Aufbereiten frei"
        );
        let aufbereiten = rumpf("\nfn aufbereiten(");
        for leseweg in [
            concat!("anle", "sen("),
            concat!("bis_zur_grenze_", "lesen("),
            concat!("endzeichen_der_", "datei("),
        ] {
            assert!(
                !aufbereiten.contains(leseweg),
                "aufbereiten ruft {leseweg} und liest damit nach der Freigabe"
            );
        }
    }

    /// Ein Abbruch waehrend der Wartezeit endet ohne Inhalt, ohne den Platz
    /// zu belegen, und die vorlaeufige Meldung ist das Einzige, was der Faden
    /// geschickt hat.
    #[test]
    fn ein_abbruch_in_der_wartezeit_endet_ohne_inhalt_und_ohne_belegung() {
        let ordner = Pruefordner::neu("wolke-abbruch");
        let pfad = ordner.datei("wolke.txt", "nie gelesen");
        let regel = Cloudregel {
            ladeplatz: Arc::new(Ladeplatz::neu()),
            wartezeit: Duration::from_secs(5),
            ist_platzhalter: ist_wolke,
        };
        let gemeldet = std::cell::RefCell::new(Vec::new());
        let umstand = Ladeumstand {
            regel: &regel,
            weiter: &|| gemeldet.borrow().is_empty(),
            vorlaeufig: &|inhalt| gemeldet.borrow_mut().push(inhalt),
        };
        let beginn = std::time::Instant::now();
        assert_eq!(
            super::laden(&pfad, Tafel::Hell, &Profile::default(), &umstand),
            None
        );
        assert!(beginn.elapsed() < Duration::from_secs(2));
        assert_eq!(regel.ladeplatz.belegungen(), 0);
        let gemeldet = gemeldet.into_inner();
        assert_eq!(gemeldet.len(), 1);
        assert!(matches!(
            gemeldet[0],
            Inhalt::Metadaten {
                cloud: Some(Cloudhinweis::Laedt),
                ..
            }
        ));
    }
}
