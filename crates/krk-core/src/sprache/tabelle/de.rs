//! Die deutsche Tabelle: die Quelle.
//!
//! Jeder Eintrag ist der Wortlaut, den die Oberflaeche vor dieser Arbeit an
//! der genannten Stelle trug, Zeichen fuer Zeichen; die Wortlautproben des
//! Baums halten ihn weiter gegen ihr eigenes Literal, und ein Vergleich mit
//! diesem Eintrag waere dort eine Tautologie. Mit Umlauten, wie es die
//! Umlautregel vom 260907 fuer nutzersichtbaren Text verlangt.

use super::super::{Text, Zahlwort};
use crate::tasten::belegung::{Kommando, Zugestellt};

/// Der deutsche Eintrag zu einem Schluessel.
pub(in super::super) const fn text(schluessel: Text) -> &'static str {
    match schluessel {
        Text::WirkungsbereichDateifenster => "Dateifenster",
        Text::WirkungsbereichLeiste => "Lesezeichen- und Geräteleiste",
        Text::WirkungsbereichDateibereiche => "Dateifenster, Vorschau und Editor",
        Text::WirkungsbereichEditor => "Editor",
        Text::WirkungsbereichEditortext => "Text im Editor",
        Text::WirkungsbereichEintraege => "Einträge im Editor",
        Text::WirkungsbereichEintragsdatei => "Eintragsdateien im Editor",
        Text::WirkungsbereichAufgaben => "Aufgaben im Editor",
        Text::WirkungsbereichGeheimnisse => "Geheimnisse im Editor",
        Text::WirkungsbereichGeheimnistabelle => "Tabelle der Geheimnisse im Editor",
        Text::WirkungsbereichQuicknote => "Quicknote im Editor",
        Text::WirkungsbereichNotiztext => "Quicknote und Protokolle im Editor",
        Text::WirkungsbereichTabbereich => "Dateifenster und Vorschau",
        Text::WirkungsbereichNavigator => "Dateifenster, Leiste, Vorschau und Git-Bereich",
        Text::WirkungsbereichVorschau => "Vorschau",
        Text::WirkungsbereichBildfolge => "Dateifenster, solange die Vorschau eine Bildfolge zeigt",
        Text::WirkungsbereichTrenntext => "Tabellen einer CSV- oder TSV-Datei im Editor",
        Text::WirkungsbereichCsv => "Tabellen einer CSV-Datei im Editor",
        Text::WirkungsbereichUeberall => "überall",
        Text::OrtsmangelAbsolut => "ist ein absoluter Pfad",
        Text::OrtsmangelLeeresStueck => "trägt ein leeres Stück",
        Text::OrtsmangelPunktstueck => "trägt ein Stück . oder ..",
        Text::OrtsmangelMehrerePlatzhalter => {
            "trägt mehr als einen Platzhalter * und damit Kosten, die erst am Bestand feststünden"
        }
        Text::NameLeer => "der Name ist leer",
        Text::NameMitSchraegstrich => "ein Name darf keinen Schrägstrich enthalten",
        Text::NameMitNullbyte => "ein Name darf kein Nullbyte enthalten",
        Text::NamePunktname => "'.' und '..' sind keine Namen",
        Text::KollisionBestehender => "der Name ist schon vergeben",
        Text::KollisionDoppelt => "zweimal derselbe neue Name",
        Text::AblagegrundNichtLesbar => "ist nicht lesbar",
        Text::AblagegrundBeschaedigt => "ist beschädigt",
        Text::AblagegrundNichtAnlegbar => "ließ sich nicht anlegen",
        Text::ErsatzAuslieferungszustand => "und wird durch den Auslieferungszustand ersetzt",
        Text::ErsatzNichts => "und nichts tritt an ihre Stelle",
        Text::PinKeineVierZiffern => "Die PIN besteht aus genau vier Ziffern.",
        Text::AbweisungUmbruchImAufgabentext => {
            "Eine Aufgabe ist eine Zeile und trägt keinen Zeilenumbruch."
        }
        Text::AbweisungUmbruchImGeheimnisfeld => {
            "Name, Protokoll, Adresse, Konto und Passwort sind je eine Zeile und tragen keinen Zeilenumbruch."
        }
        Text::AbweisungKopfzeileInGeheimnisnotizen => {
            "Eine Zeile in den Notizen darf nicht mit „## “ beginnen, denn so beginnt der nächste Eintrag."
        }
        Text::VerbindungProtokollUnbekannt => {
            "Das Protokoll „{protokoll}“ kennt KRK nicht. Bekannt sind: {bekannte}."
        }
        Text::VerbindungAdresseLeer => "Die Adresse ist leer.",
        Text::VerbindungAdresseMitSchema => {
            "Die Adresse darf kein „://“ enthalten; das Schema kommt aus dem Protokoll."
        }
        Text::FernRechnerLeer => "Vor Port oder Pfad der Adresse steht kein Rechner.",
        Text::FernRechnerUngueltig => {
            "„{rechner}“ ist kein Rechnername: erlaubt sind Buchstaben ohne Umlaut, Ziffern, „.“, „-“ und „_“, kein „-“ am Anfang, oder eine IP-Adresse; das Konto steht in seinem eigenen Feld."
        }
        Text::FernPortUngueltig => "„{port}“ ist kein Port; erlaubt sind 1 bis 65535.",
        Text::ZaehlzeileDateien => "Dateien",
        Text::ZaehlzeileOrdner => "Ordner",
        Text::ZaehlzeileVerknuepfungen => "Verknüpfungen",
        Text::EinheitKilobyte => "kB",
        Text::EinheitMegabyte => "MB",
        Text::EinheitGigabyte => "GB",
        Text::EinheitTerabyte => "TB",
        Text::VorgangKeineRechte => "keine Rechte",
        Text::VorgangGibtEsNichtMehr => "gibt es nicht mehr",
        Text::VorgangAmZielStehtEintrag => "am Ziel steht schon ein Eintrag",
        Text::VorgangKeinPlatzAufDemDatentraeger => "kein Platz mehr auf dem Datenträger",
        Text::VorgangKeinArbeitsfaden => "kein Arbeitsfaden frei: {grund}",
        Text::VorgangNeuerNameFehlt => "es fehlt der neue Name",
        Text::VorgangZielordnerFehlt => "es fehlt der Zielordner",
        Text::VorgangPackenNichtQuelleFuerQuelle => "das Packen läuft nicht Quelle für Quelle",
        Text::VorgangPfadBenenntKeinenEintrag => "der Pfad benennt keinen Eintrag",
        Text::VorgangQuelleUndZielDerselbeEintrag => "Quelle und Ziel sind derselbe Eintrag",
        Text::VorgangZielLiegtInDerQuelle => "das Ziel liegt in der Quelle",
        Text::VorgangZielNichtErsetzt => "das Ziel ließ sich nicht ersetzen: {grund}",
        Text::VorgangNachAbbruchNichtWeggeraeumt => "nach dem Abbruch nicht weggeräumt: {grund}",
        Text::VorgangOrdnerangabenNichtKopiert => {
            "Inhalt kopiert, Rechte und Datum des Ordners nicht: {grund}"
        }
        Text::VorgangOrdnerSelbstBlieb => "Inhalt verschoben, der Ordner selbst blieb: {grund}",
        Text::VorgangNichtVollstaendigKopiert => {
            "nicht vollständig kopiert, in der Quelle geblieben"
        }
        Text::VorgangQuelleSeitDemLesenVeraendert => "die Quelle hat sich seit dem Lesen geändert",
        Text::VorgangKopiertAberInQuelleGeblieben => {
            "kopiert, aber in der Quelle geblieben: {grund}"
        }
        Text::VorgangErsatzUnvollstaendig => {
            "nicht vollständig kopiert, das Ziel bleibt unverändert"
        }
        Text::VorgangErsatzUnterZwischennamen => {
            "das Ziel liegt unter „{alt}“, der Ersatz unter „{name}“: {grund}"
        }
        Text::VorgangQuelleUnterZwischennamen => {
            "das Ziel ließ sich nicht ersetzen, und der Eintrag liegt jetzt unter „{name}“: {grund}"
        }
        Text::VorgangAltesZielBlieb => {
            "ersetzt; was vom alten Ziel blieb, liegt unter „{name}“: {grund}"
        }
        Text::VorgangErsatzNichtWeggeraeumt => "der Ersatz ließ sich nicht wegräumen: {grund}",
        Text::VorgangHalbeDateiNichtWeggeraeumt => {
            "die halbe Datei ließ sich nicht wegräumen: {grund}"
        }
        Text::VorgangQuelleIstTeilDesZiels => {
            "die Quelle ist das Ziel selbst oder liegt darin; das Ziel bleibt unverändert"
        }
        Text::VorgangNetzlaufwerkNichtErsetzt => {
            "nicht ersetzt, weil die Seite auf diesem Mac auf einem Netzlaufwerk liegt; erst kopieren, dann die Quelle löschen"
        }
        Text::VorgangZielVielleichtBeiseite => {
            "nicht ersetzt; das Ziel liegt unter seinem Namen oder unter „{alt}“: {grund}"
        }
        Text::VorgangQuelleVielleichtUnterZwischennamen => {
            "das Ziel ließ sich nicht ersetzen, und der Eintrag liegt unter seinem Namen oder unter „{name}“: {grund}"
        }
        Text::VorgangKeinPapierkorb => "kein Papierkorb eingehängt; es wurde nichts gelöscht",
        Text::VorgangKeineGewoehnlicheDatei => "keine gewöhnliche Datei",
        Text::VorgangDateiangabenNichtKopiert => {
            "Inhalt kopiert, Rechte und Datum der Datei nicht: {grund}"
        }
        Text::VorgangFernGetrennt => "die Verbindung zum Server ist getrennt",
        Text::VorgangFernKeineVerknuepfung => "der Server legt keine Verknüpfung an",
        Text::VorgangFernOrdnerZuVieleNamen => {
            "der Ordner auf dem Server liefert mehr als {zahl} Namen und wird ausgelassen"
        }
        Text::VorgangFernNameOhneUtf8 => {
            "der Name ist kein UTF-8 und lässt sich auf dem Server nicht anlegen"
        }
        Text::VorgangZielNichtInPapierkorb => {
            "das Ziel ließ sich nicht in den Papierkorb räumen: {grund}"
        }
        Text::EntpackenEintragFuehrtHeraus => {
            "„{name}“ führt aus dem Zielordner heraus und ist ausgelassen"
        }
        Text::EntpackenEintragMitGrund => "„{name}“: {grund}",
        Text::EntpackenAmZielStehtVerknuepfung => "„{name}“: am Ziel steht schon eine Verknüpfung",
        Text::EntpackenWegMitUnzulaessigemBestandteil => {
            "der Weg zum Eintrag trägt einen unzulässigen Bestandteil"
        }
        Text::EntpackenWegDurchVerknuepfung => {
            "der Weg zum Eintrag führt durch eine Verknüpfung aus dem Zielordner heraus"
        }
        Text::EntpackenDateiStattOrdnerAufDemWeg => {
            "auf dem Weg zum Eintrag steht eine Datei, wo ein Ordner stehen müsste"
        }
        Text::EntpackenVerweiszielKeinText => "das Verweisziel ist kein gültiger Text",
        Text::PackenArchivUnfertig => "das Archiv blieb unfertig: {fehler}",
        Text::PackenKeinPlatzImArchiv => "kein Platz im Archiv: {fehler}",
        Text::PackenHalberEintragImArchiv => "der halbe Eintrag blieb im Archiv: {fehler}",
        Text::PackenNichtInsArchivGeschrieben => "nicht ins Archiv geschrieben: {fehler}",
        Text::ArchivUnveraendert => "das Archiv ist unverändert geblieben: {grund}",
        Text::ArchivUnveraendertNachAbbruch => "abgebrochen; das Archiv ist unverändert geblieben",
        Text::ArchivVonAussenVeraendert => {
            "das Archiv hat sich während der Änderung von außen geändert"
        }
        Text::ArchivVerschluesseltNurLesbar => {
            "das Archiv trägt verschlüsselte Einträge und wird nicht geändert"
        }
        Text::ArchivVerdecktNurLesbar => {
            "das Archiv trägt Einträge, die die Liste verdeckt, etwa zwei gleichen Namens, und wird nicht geändert"
        }
        Text::ArchivNurLesbar => "dieses Archiv ist allein lesbar",
        Text::DatenbankNurLesbar => "diese Datenbank ist allein lesbar",
        Text::SqliteKeineDatenbank => "die Datei hat nicht das Format von SQLite",
        Text::DatenbankWirdGeschrieben => "die Datenbank wird gerade geschrieben",
        Text::SqliteNull => "NULL",
        Text::ArchivSchreibgeschuetzt => "die Archivdatei ist schreibgeschützt",
        Text::ArchivAbbruchNachDemErsetzen => {
            "der Abbruch kam erst nach dem Ersetzen; das Archiv ist geändert"
        }
        Text::ArchivZipUngewoehnlicheForm => {
            "das Zip hat Daten vor seinem ersten Eintrag oder ist auf mehrere Teile verteilt"
        }
        Text::ArchivTarMitLuecken => {
            "das tar trägt eine Datei mit Lücken (GNU sparse) und lässt sich nicht umschreiben"
        }
        Text::ArchivTarGroesseAusPax => {
            "das tar nennt für einen Eintrag zwei verschiedene Größen und lässt sich nicht umschreiben"
        }
        Text::ArchivTarHarteVerweise => "das tar trägt harte Verweise und wird nicht geändert",
        Text::ArchivQuelleVeraendert => "die Quelle hat beim Lesen ihre Größe geändert",
        Text::ArchivUmbauZuGross => "das Archiv führt mehr als {grenze} Einträge",
        Text::ArchivEintragVerschluesselt => "der Eintrag ist verschlüsselt und kommt nicht heraus",
        Text::ArchivVerfahrenUnbekannt => {
            "der Eintrag ist mit {verfahren} gepackt, das KRK nicht entpackt"
        }
        Text::ArchivHarterVerweis => "ein harter Verweis im Archiv kommt nicht heraus",
        Text::ArchivBeimLesenVeraendert => {
            "das Archiv hat sich seit dem Lesen seines Inhaltsverzeichnisses geändert"
        }
        Text::ArchivEintragFehlt => "der Eintrag steht nicht mehr an seiner Stelle im Archiv",
        Text::DatenbankBeimLesenVeraendert => {
            "die Datenbank hat sich seit dem Lesen ihrer Tabellen geändert"
        }
        Text::DatenbankEintragFehlt => "die Tabelle oder Sicht steht nicht mehr in der Datenbank",
        Text::StapelKeinStartwert => "„{text}“ ist kein Startwert für die Nummerierung",
        Text::StapelKeineStellenzahl => "„{text}“ ist keine Stellenzahl zwischen 1 und {hoechste}",
        Text::EditorKeinFreierDateizugriff => {
            "{pfad} lässt sich gerade nicht öffnen: KRK hat keinen freien Dateizugriff mehr ({grund}); nach dem Ende der laufenden Suche noch einmal versuchen"
        }
        Text::EditorNichtZuOeffnen => "{pfad} lässt sich nicht im Editor öffnen: {grund}",
        Text::EditorZuGross => {
            "{pfad} ist mit {groesse} Bytes zu groß für den Editor; die Grenze liegt bei {grenze} Bytes"
        }
        Text::EditorKeineTextdatei => "{pfad} ist keine Textdatei und wird nicht geöffnet",
        Text::EditorOrdnerHatKeinenText => {
            "ein Ordner hat keinen Text, den der Editor zeigen könnte"
        }
        Text::EditorKeineGewoehnlicheDatei => "das ist keine gewöhnliche Datei",
        Text::LesenDatenschutzsperre => {
            "macOS sperrt den Zugriff auf „{name}“. Freigabe: Systemeinstellungen › Datenschutz & Sicherheit › Festplattenvollzugriff › KRK, danach KRK neu starten."
        }
        Text::LesenKeinVerzeichnis => "{pfad} ist kein Verzeichnis",
        Text::LesenPfadMitNullbyte => "{pfad} enthält ein Nullbyte",
        Text::AblageKeinGueltigesUtf8 => "keine gültige UTF-8-Folge",
        Text::AblageOhneOberstenSchluessel => {
            "die Datei trägt keinen einzigen obersten Schlüssel, und KRK schreibt sie nie so"
        }
        Text::GeschuetztUnlesbar => "der Inhalt hat nicht die Form, in der KRK die Datei schreibt",
        Text::GeschuetztPruefstueckBeschaedigt => {
            "In {datei} ist das Prüfstück beschädigt, an dem KRK die gemeinsame PIN erkennt; KRK behandelt es, als gäbe es keines."
        }
        Text::GeschuetztOrtKeinUtf8 => {
            "{pfad} ist keine gültige UTF-8-Folge, und KRK merkt sich diesen Ort nicht. Nach „PIN ändern“ öffnet die Datei weiter mit der früheren PIN."
        }
        Text::AblageKeinBenutzerverzeichnis => "das System nennt kein Benutzerverzeichnis",
        Text::AtomarOhneDateinamen => "{pfad} trägt keinen Dateinamen",
        Text::AtomarRechteNichtUebertragen => {
            "die Rechte {soll} von {pfad} lassen sich nicht übertragen; die Nachbardatei steht auf {gesetzt}"
        }
        Text::ErsetzungOhneSicherung => "{datei} {beschreibung} {ersatz}: {einzelheit}",
        Text::ErsetzungGesichert => {
            "Die bisherige Fassung liegt unter {sicherung}; {datei} {beschreibung} {ersatz}: {einzelheit}"
        }
        Text::ErsetzungGekuerzt => {
            "Die bisherige Fassung liegt gekürzt unter {sicherung}, gesichert sind allein ihre ersten {grenze} Bytes; {datei} {beschreibung} {ersatz}: {einzelheit}"
        }
        Text::ErsetzungSchonVorhanden => {
            "Die bisherige Fassung liegt seit einem früheren Start unter {sicherung} und bleibt dort; {datei} {beschreibung} {ersatz}: {einzelheit}"
        }
        Text::ErsetzungSicherungGescheitert => {
            "Der Inhalt ließ sich nicht zur Seite legen ({fehler}); {datei} {beschreibung} {ersatz}: {einzelheit}"
        }
        Text::EinstellungenVerweis => {
            "settings.toml ist ein symbolischer Verweis, und KRK ersetzt ihn nicht durch eine Datei; der Ort bleibt, wie er ist. Von Hand in die Zieldatei eintragen: {zeile}"
        }
        Text::EinstellungenBeschaedigt => {
            "settings.toml ist zuerst von Hand zu berichtigen, KRK schreibt sie so nicht: {befund}"
        }
        Text::EinstellungenNichtLesbar => {
            "settings.toml ist nicht lesbar, KRK schreibt sie nicht: {befund}"
        }
        Text::EinstellungenIntern => {
            "settings.toml bleibt, wie sie ist: das Ergebnis hätte mehr geändert als den Notizordner ({befund})"
        }
        Text::EinstellungenNichtGeschrieben => {
            "settings.toml ließ sich nicht schreiben und bleibt, wie sie war: {befund}"
        }
        Text::EinstellungenKeineGewoehnlicheDatei => {
            "an ihrer Stelle steht keine gewöhnliche Datei"
        }
        Text::EinstellungenNotizordnerKeinEinzelwert => {
            "notizordner steht nicht als einzelner Wert in einer Zeile „notizordner = …“ da"
        }
        Text::EinstellungenNeuerWertFehlt => "der neue Wert steht nicht als notizordner da",
        Text::EinstellungenAndererWertGeaendert => "ein anderer Wert der Datei hätte sich geändert",
        Text::WerksVerweis => {
            "{datei} ist ein symbolischer Verweis, und KRK ersetzt ihn nicht durch eine Datei; nichts ist zurückgesetzt."
        }
        Text::WerksKeineDatei => {
            "An der Stelle von {datei} steht keine gewöhnliche Datei; nichts ist zurückgesetzt."
        }
        Text::WerksNichtLesbar => {
            "{datei} lässt sich nicht befragen ({befund}); nichts ist zurückgesetzt."
        }
        Text::WerksKeineOrtszeit => {
            "Die Uhr dieses Geräts ergibt keinen Zeitstempel für die Sicherungen; nichts ist zurückgesetzt."
        }
        Text::WerksKeinFreierName => {
            "Für {datei} ist in dieser Minute kein freier Sicherungsname mehr übrig; nichts ist zurückgesetzt."
        }
        Text::WerksNichtBeiseitegelegt => {
            "{datei} ließ sich nicht beiseitelegen ({befund}); nichts ist zurückgesetzt."
        }
        Text::WerksNichtVorbereitet => {
            "Die neue Fassung von {datei} ließ sich nicht schreiben ({befund}); nichts ist zurückgesetzt."
        }
        Text::WerksEinstellungen => "{befund}. Nichts ist zurückgesetzt.",
        Text::WerksNichtZurueckgebaut => {
            "{hindernis} Liegen geblieben ist eine zweite Kopie des unveränderten Inhalts unter {pfade}."
        }
        Text::WerksZurueckgesetzt => "Auf Werkseinstellungen zurückgesetzt.",
        Text::WerksTeilweiseZurueckgesetzt => "Nur teilweise auf Werkseinstellungen zurückgesetzt.",
        Text::WerksBeiseitegelegt => "Beiseitegelegt: {pfade}.",
        Text::WerksStandNichtDa => "{datei} stand nicht da, für sie ist nichts beiseitegelegt.",
        Text::WerksDateiNichtZurueckgesetzt => "{datei} ist nicht zurückgesetzt: {fehler}.",
        Text::NeuerungenStartzeile => {
            "Neu in dieser Fassung: {teile}. Ihre Dateien liegen unter {ordner}."
        }
        Text::NeuerungenDateiFehlt => {
            "Diese Datei liegt nicht in Ihrer Ablage; verglichen wird nur, was dasteht."
        }
        Text::NeuerungenDateiBeschaedigt => {
            "Diese Datei ist beschädigt und wird deshalb nicht verglichen."
        }
        Text::NeuerungenNeuInDieserFassung => "Neu in dieser Fassung",
        Text::NeuerungenNurInIhrerDatei => "Nur in Ihrer Datei",
        Text::NeuerungenZeileLeer => "{ueberschrift}: —",
        Text::NeuerungenZeile => "{ueberschrift}: {namen}",
        Text::NeuerungenKeineEigenenEintraege => {
            "{zeile} (diese Datei kann keine eigenen Einträge führen; einen unbekannten Eintrag weist KRK als beschädigt ab)"
        }
        Text::NeuerungenPreisLeser => {
            "Ein Profil, das Ihre Datei nicht führt, kostet die Zusammenfassung für diesen Ort: die Vorschau zeigt dort die Metadaten."
        }
        Text::NeuerungenPreisEinstellungen => {
            "Ein Schlüssel, den Ihre Datei nicht führt, kostet allein den erklärenden Kommentarblock; den Wert selbst nimmt KRK aus der Auslieferungsfassung."
        }
        Text::NeuerungenPreisBelegung => {
            "Eine Funktion, die Ihre Datei nicht führt, kostet ihre ausgelieferten Tastenkombinationen; über das Hauptmenü bleibt sie erreichbar."
        }
        Text::NeuerungenSchlusssatz => {
            "Gezeigt ist der Stand, den KRK zuletzt gelesen hat. Womit KRK arbeitet, steht seit dem Start fest: eine geänderte Datei wirkt erst beim nächsten Start."
        }
        Text::OrtKeinBenutzerverzeichnis => {
            "Das System nennt kein Benutzerverzeichnis, also gibt es keinen Notizordner"
        }
        Text::OrtLeer => {
            "Der Notizordner in settings.toml ist leer; gültig ist ein Ort, der mit „~/“ oder „/“ beginnt, ab Werk „~/{ordnername}“"
        }
        Text::OrtNichtAbsolut => {
            "Der Notizordner „{wert}“ in settings.toml beginnt weder mit „~/“ noch mit „/“"
        }
        Text::OrtFremdesBenutzerverzeichnis => {
            "Der Notizordner „{wert}“ in settings.toml nennt ein fremdes Benutzerverzeichnis; gültig ist „~/“ für das eigene oder ein Pfad ab „/“"
        }
        Text::OrtKeinText => {
            "Der Notizordner in settings.toml ist kein Text, sondern {wert}; gültig ist ein Ort in Anführungszeichen, etwa {beispiel}"
        }
        Text::OrtImAblageordner => {
            "Der Notizordner „{wert}“ liegt im Ablageordner von KRK; ein Werkzeug, das KRK entfernt, nähme ihn mit, also gilt er nicht"
        }
        Text::OrtEinstellungenBeschaedigt => {
            "settings.toml {satzteil}, also gilt kein Notizordner, und F2 legt nichts an: settings.toml berichtigen und KRK neu starten, oder nach dem Berichtigen den Ort über „Home“ → „Ort wählen…“ setzen"
        }
        Text::OrtEinstellungenUngelesen => {
            "KRK konnte settings.toml beim Start nicht lesen ({ursache}), also gilt kein Notizordner, und F2 legt nichts an: KRK neu starten"
        }
        Text::OrtWechsel => {
            "Der Notizordner ist jetzt „{neu}“; am alten Ort „{alt}“ bleibt alles liegen, und F2 führt zum neuen"
        }
        Text::OrtAbweisung => {
            "Zuerst {datei} im Editor schließen; solange der Editor eine Datei des Notizordners hält, wählt KRK keinen anderen Ort"
        }
        Text::OrtGewaehlt => "Der Notizordner ist jetzt „{neu}“, und F2 führt dorthin",
        Text::OrtSchonDerOrt => {
            "„{neu}“ ist schon der Notizordner; settings.toml bleibt, wie sie ist"
        }
        Text::HeimKeinOrdner => {
            "{ordner} ist kein Ordner; KRK legt dort nichts an und öffnet dort keinen Tab"
        }
        Text::HeimNichtErreichbar => "{ordner} ist nicht erreichbar: {grund}",
        Text::HeimNichtAnlegbar => "{name} lässt sich nicht anlegen: {grund}",
        Text::HeimObererOrdnerFehlt => {
            "{ordner} lässt sich nicht anlegen, weil der Ordner darüber fehlt, etwa ein nicht eingehängtes Laufwerk; KRK legt nichts an"
        }
        Text::HeimUmbenannt => "{alt} heißt jetzt {neu}",
        Text::HeimUmbenennungBeideStehen => {
            "{neu} und {alt} stehen beide in {ort}; KRK benennt keine um, und es gilt {neu}"
        }
        Text::HeimUmbenennungAlterNameBleibt => {
            "{alt} heißt jetzt auch {neu}, der alte Name lässt sich nicht entfernen: {grund}"
        }
        Text::HeimNichtUmbenannt => {
            "{alt} lässt sich nicht in {neu} umbenennen ({grund}); sie bleibt unverändert, und {neu} ist nicht angelegt"
        }
        Text::Und => "und",
        Text::TresorKeinZufall => "Das System liefert keinen Zufallswert: {grund}",
        Text::TresorAbleitung => "Der Schlüssel lässt sich nicht ableiten: {grund}",
        Text::TresorVerschluesselung => "Der Inhalt lässt sich nicht verschlüsseln",
        Text::TresorPinFalschOderVeraendert => "PIN falsch oder Datei verändert",
        Text::TresorKopfBeschaedigt => "Der Kopf der Datei ist beschädigt: {grund}",
        Text::TresorKopfKennungFehlt => "die Kennung am Anfang fehlt",
        Text::TresorKopfAbgeschnitten => "die Datei ist abgeschnitten",
        Text::TresorKopfUnbekannteVersion => "unbekannte Formatversion {version}",
        Text::TresorKopfUnbekannteAbleitung => "unbekannte Ableitung {ableitung}",
        Text::TresorKopfUngueltigeParameter => "die Parameter der Ableitung sind ungültig",
        Text::ZusammenfassungKopf => "Name: {name}\nPfad: {pfad}",
        Text::ZusammenfassungBlockzeile => "{beschriftung}:",
        Text::ZusammenfassungZeile => "{beschriftung}: {wert}",
        Text::ZusammenfassungPlatzhalter => "--",
        Text::WertUeberGrenze => {
            "mindestens {gezaehlt} (Lesung bei {grenze} Einträgen abgebrochen)"
        }
        Text::Ja => "ja",
        Text::Nein => "nein",
        Text::ProfilMeldung => "Profil „{profil}“: {grund}",
        Text::ProfilZeilenmeldung => "Profil „{profil}“, Zeile „{beschriftung}“: {grund}",
        Text::ProfilMehrereBausteine => {
            "sie nennt {anzahl} Bausteine ({namen}) und nicht genau einen"
        }
        Text::ProfilKeinBaustein => "sie nennt keinen der vier Bausteine ({namen})",
        Text::ProfilOhneErkennung => {
            "es nennt weder ein Pfadmuster noch eine Kennzeichendatei und könnte damit nie treffen"
        }
        Text::ProfilBildfolge => "die Bildfolge: {grund}",
        Text::ProfilPfadmuster => "das Pfadmuster",
        Text::ProfilKennzeichendatei => "die Kennzeichendatei",
        Text::ProfilErkennungsmusterNichtUebersetzt => {
            "{was} {muster} lässt sich nicht übersetzen: {grund}"
        }
        Text::ProfilMusterNichtUebersetzt => {
            "das Muster {muster} lässt sich nicht übersetzen: {grund}"
        }
        Text::ProfilFeldmusterFanggruppen => {
            "das Feldmuster {muster} trägt {gruppen} Fanggruppen und nicht genau eine"
        }
        Text::ProfilOrtsangabe => "die Ortsangabe {angabe} {mangel}",
        Text::ProfilOrtsangabeMitPlatzhalter => {
            "die Ortsangabe {angabe} trägt einen Platzhalter, und der Baustein „{baustein}“ nimmt keinen an: er liest Dateien und braucht dafür ihren Pfad, den ein zusammengelegter Lesestand nicht trägt"
        }
        Text::ProfilJuengsteNull => "juengste mit anzahl = 0 kann nie einen Eintrag zeigen",
        Text::GitKeinRepository => "Dieser Ordner liegt in keinem Git-Repository.",
        Text::GitAmFernenOrt => "Ein Ordner auf einem Server wird nicht nach Git gefragt.",
        Text::GitImArchiv => "Ein Ordner in einem Archiv wird nicht nach Git gefragt.",
        Text::GitOhneCommit => "noch kein Commit",
        Text::GitUnveraendert => "unverändert",
        Text::GitImOrdner => "{marken} in diesem Ordner",
        Text::GitKopfAbgeloest => "{kurzhash} (abgelöst)",
        Text::TasteNameFehlt => "es fehlt der Tastenname",
        Text::TasteKeineZusatztaste => "„{text}“ ist keine Zusatztaste; erlaubt sind {erlaubt}",
        Text::TasteFnKeineZusatztaste => {
            "fn ist keine Zusatztaste einer Belegung; Funktionstasten schlägt KRK über den Tastencode nach, und F3 mit gehaltener fn erzeugt denselben Tastencode wie ein nacktes F3"
        }
        Text::TasteZusatztasteDoppelt => "die Zusatztaste „{text}“ steht zweimal",
        Text::TasteReihenfolgeVerletzt => {
            "„{zusatztaste}“ steht hinter „{hinter}“; die Reihenfolge ist {reihenfolge}"
        }
        Text::TasteUnbekannterName => "„{text}“ ist kein Tastenname dieser Schreibweise",
        Text::FunktionsnameMitKennung => "„{name}“ ({kennung})",
        Text::BelegungKonflikt => {
            "die Kombination {kombination} gehört schon der Funktion {andere} und lässt sich nicht zusätzlich der Funktion {bewerber} zuweisen"
        }
        Text::BelegungSchreibweise => {
            "die Funktion {kennung} trägt die Kombination „{text}“: {fehler}"
        }
        Text::BelegungUnbekannteFunktion => "KRK kennt keine Funktion namens {kennung}",
        Text::BelegungFunktionDoppelt => "die Funktion {kennung} steht zweimal",
        Text::MenueUeberKrk => "Über KRK",
        Text::MenueTastenbelegungAlsMarkdown => "Tastenbelegung als Markdown sichern",
        Text::FunktionsbereichAnwendung => "Anwendung",
        Text::FunktionsbereichHome => "Home",
        Text::FunktionsbereichDateilisting => "Dateiliste",
        Text::FunktionsbereichNavigation => "Navigation",
        Text::FunktionsbereichDateioperationen => "Dateioperation",
        Text::FunktionsbereichTabs => "Tabs",
        Text::FunktionsbereichVorschau => "Vorschau",
        Text::FunktionsbereichLeisteUndFokus => "Leiste",
        Text::FunktionsbereichEditor => "Editor",
        Text::FunktionsbereichGit => "Git",
        Text::FunktionsbereichTextbefehle => "Bearbeiten",
        Text::FunktionsbereichFenster => "Fenster",
        Text::KontextOeffnenMit => "Öffnen mit",
        Text::KontextZippen => "Zip",
        Text::KontextEntpacken => "Unzip",
        Text::KontextDuplizieren => "Duplizieren…",
        Text::KontextAuswerfen => "Auswerfen",
        Text::KontextImFinderOeffnen => "Im Finder öffnen",
        Text::KontextImFinderAnzeigen => "Im Finder anzeigen",
        Text::BereichLesezeichen => "Lesezeichen",
        Text::BereichLinks => "Links",
        Text::BereichRechts => "Rechts",
        Text::BereichVorschau => "Vorschau",
        Text::BereichEditor => "Editor",
        Text::BereichGit => "Git",
        Text::BereichLesezeichenLang => "Lesezeichen- und Geräteleiste",
        Text::BereichLinksLang => "Linkes Dateifenster",
        Text::BereichRechtsLang => "Rechtes Dateifenster",
        Text::BereichVorschauLang => "Vorschaufenster",
        Text::BereichEditorLang => "Eingebauter Editor",
        Text::BereichGitLang => "Git-Bereich",
        Text::SpalteName => "Name",
        Text::SpalteGroesse => "Größe",
        Text::SpalteDatum => "Datum",
        Text::SpalteTyp => "Typ",
        Text::SpalteMarke => "Marke",
        Text::SpalteAenderungsdatum => "Änderungsdatum",
        Text::LeisteBereichUmschalten => "{bereich} ein- und ausblenden",
        Text::LeisteSpalteUmschalten => {
            "Spalte „{spalte}“ in beiden Dateilisten ein- und ausblenden"
        }
        Text::LeisteTiefeHinweis => "Den stehenden Filter auf den Unterbaum ausdehnen",
        Text::LeisteInhaltHinweis => {
            "Den stehenden Filter auch auf den Inhalt der Dateien anwenden"
        }
        Text::LeisteFilter => "Filter „{filtertext}“",
        Text::LeisteFilterHinweis => {
            "Der Filtertext des aktiven Dateifensters; er bleibt bei jedem Ordnerwechsel stehen"
        }
        Text::LeisteUeberschriftLesezeichen => "Lesezeichen",
        Text::LeisteUeberschriftGeraete => "Geräte und Orte",
        Text::LeisteLesezeichenFehlt => "{name} (fehlt)",
        Text::LeisteSinnbildTextstelle => "Textstelle",
        Text::TypOrdner => "Ordner",
        Text::TypDatei => "Datei",
        Text::TypVerknuepfung => "Verknüpfung",
        Text::EintragsspalteAufgabe => "Aufgabe",
        Text::EintragsspalteName => "Name",
        Text::EintragsspalteProtokoll => "Protokoll",
        Text::EintragsspalteAdresse => "Adresse",
        Text::EintragsspalteKonto => "Konto",
        Text::EintragsspaltePasswort => "Passwort",
        Text::EintragsspalteNotizen => "Notizen",
        Text::BelegungReserviertEditor => "den Editor",
        Text::BelegungZusatzReserviert => "(reserviert für {wofuer})",
        Text::BelegungZustellerMenue => "Kürzel des Menüs",
        Text::BelegungZusatzZusteller => "({zusteller})",
        Text::BelegungKeineFunktionGewaehlt => "es ist keine Funktion ausgewählt",
        Text::BelegungSucheLeer => "Der Suchtext ist leer; jedes getippte Zeichen sucht.",
        Text::BelegungSucheTreffer => "Suche „{text}“: Treffer {stelle} von {anzahl}.",
        Text::BelegungSucheKeinTreffer => "Suche „{text}“: kein Treffer.",
        Text::BelegungsansichtTitel => "Tastaturbelegung",
        Text::BelegungsansichtZuweisen => "Zuweisen",
        Text::BelegungsansichtAuslieferungszustand => "Auslieferungszustand",
        Text::BelegungsansichtFertig => "Fertig",
        Text::BelegungsansichtTasteEingabe => "Eingabe",
        Text::BelegungsansichtErlaeuterung => {
            "Jedes getippte Zeichen sucht in beiden Spalten und springt auf den ersten Treffer; die Eingabetaste geht zum nächsten, die Rücktaste kürzt den Suchtext. Pfeiltasten wählen die Funktion. {zuweisen} ({zuweisen_taste}) nimmt die nächste gedrückte Kombination auf; esc bricht die Aufnahme ab. {zuruecksetzen} ({zuruecksetzen_taste}) setzt alles zurück. {fertig} ({fertig_taste}) oder esc verlässt die Ansicht und sichert die Änderungen."
        }
        Text::BelegungsansichtErstWaehlen => "Erst eine Funktion auswählen, dann Zuweisen drücken.",
        Text::BelegungsansichtAufnahme => {
            "Jetzt die gewünschte Kombination für „{name}“ drücken; esc bricht ab."
        }
        Text::BelegungsansichtZurueckgesetzt => {
            "Die Belegung ist auf den Auslieferungszustand zurückgesetzt."
        }
        Text::BelegungsansichtAufnahmeAbgebrochen => {
            "Die Aufnahme ist abgebrochen; die Belegung ist unverändert."
        }
        Text::BelegungsansichtKeineFunktion => {
            "Es ist keine Funktion ausgewählt; die Belegung ist unverändert."
        }
        Text::BelegungsansichtZugewiesen => "„{funktion}“ liegt jetzt auf {kombination}.",
        Text::BelegungsansichtTasteOhneNamen => {
            "Diese Taste hat in der Kombinationsschreibweise keinen Namen und lässt sich nicht ablegen; die Belegung ist unverändert."
        }
        Text::BelegungsansichtSpalteFunktion => "Funktion",
        Text::BelegungsansichtSpalteBelegung => "Belegung",
        Text::MarkdownUeberschrift => "# Tastenbelegung von KRK",
        Text::MarkdownTabellenkopf => "| Funktion | Kombinationen | Wirkt in |",
        Text::MarkdownNichtEingeordnet => "(von KRK nicht eingeordnet)",
        Text::MarkdownWirktTextfelderUndEditor => "Textfelder und Editor",
        Text::MarkdownGeschrieben => "Tastenbelegung geschrieben: {pfad}",
        Text::MarkdownKeinBenutzerverzeichnis => {
            "die Tastenbelegung ließ sich nicht schreiben: das System nennt kein Benutzerverzeichnis"
        }
        Text::MarkdownOrdnerFehlt => {
            "die Tastenbelegung ließ sich nicht schreiben: der Ordner zu {pfad} fehlt"
        }
        Text::MarkdownZugriffAbgelehnt => {
            "die Tastenbelegung ließ sich nicht schreiben: der Zugriff auf {pfad} ist abgelehnt"
        }
        Text::MarkdownFehlgeschlagen => {
            "die Tastenbelegung ließ sich nicht nach {pfad} schreiben: {grund}"
        }
        Text::TabelleKeineDateiAufDatentraeger => {
            "die Quelle liefert keine Datei auf dem Datenträger"
        }
        Text::TabelleNichtZuOeffnen => "{pfad} lässt sich nicht öffnen: {grund}",
        Text::TabelleZwischenablageLeer => "die Zwischenablage ist leer",
        Text::TabelleNichtAnBrowser => "{adresse} ließ sich nicht an den Systembrowser übergeben",
        Text::TabelleZwischenablageKeinZiel => {
            "die Zwischenablage trägt weder einen absoluten Pfad noch eine Web-Adresse"
        }
        Text::TabelleNichtInDerListe => "{name} steht nicht in der Liste",
        Text::FenstertitelQuicknote => "Quicknote",
        Text::StatuszeileFilterstand => {
            "Filter „{filtertext}“: {gezeigt} von {vorhanden} angezeigt{liest}{zu_gross}{nur_in_der_cloud}{ausgeblendet}"
        }
        Text::StatuszeileInhaltWirdGelesen => ", Inhalt wird gelesen",
        Text::StatuszeileSeiteVon => "Seite {aktuell} von {gesamt}",
        Text::StatuszeileBildVon => "Bild {aktuell} von {gesamt}",
        Text::StatuszeileFolgeGekuerzt => "{grundsatz} (Folge {gruende} gekürzt)",
        Text::StatuszeileLinkesDateifenster => "linkes Dateifenster",
        Text::StatuszeileRechtesDateifenster => "rechtes Dateifenster",
        Text::StatuszeileMeldungMitSeite => "{seite}: {text}",
        Text::VorgangsartKopieren => "Kopieren",
        Text::VorgangsartVerschieben => "Verschieben",
        Text::VorgangsartInDenPapierkorb => "In den Papierkorb räumen",
        Text::VorgangsartUmbenennen => "Umbenennen",
        Text::VorgangsartPacken => "Packen",
        Text::VorgangsartEntpacken => "Entpacken",
        Text::VorgangsartDuplizieren => "Duplizieren",
        Text::VorgangsartEndgueltigLoeschen => "Endgültig löschen",
        Text::VorgangsartAnlegen => "Anlegen",
        Text::VorgangAbbruchhinweis => "Esc bricht ab",
        Text::VorgangWirdVorbereitet => "{was} wird vorbereitet: {positionen} · {abbruch}",
        Text::VorgangZeile => "{was}: {eintraege}, {menge}, {positionen} · {name} · {abbruch}",
        Text::VorgangWirdAbgebrochen => "{was} wird abgebrochen, der Vorgang endet gleich …",
        Text::VorgangSchonEiner => "es läuft bereits eine Operation: {was}",
        Text::VorgangUebertragen => "{eintraege}, {menge} ({positionen})",
        Text::VorgangAbgebrochen => "{was} abgebrochen: {uebertragen} übertragen",
        Text::VorgangFertig => "{was} fertig: {uebertragen}",
        Text::UebersprungenZeile => "{name}: {grund}",
        Text::AnlegenFrageOrdner => "Wie soll der neue Ordner heißen?",
        Text::AnlegenFrageDatei => "Wie soll die neue Datei heißen?",
        Text::AnlegenBestaetigen => "Anlegen",
        Text::ProtokollnameHinweis => {
            "Datum, Uhrzeit und .md werden ergänzt: JJMMTT-HHMM-<Name>.md"
        }
        Text::DatumUnbestimmt => "Das heutige Datum ließ sich nicht bestimmen.",
        Text::AngelegtOrdner => "Ordner „{name}“ angelegt",
        Text::AngelegtDatei => "Datei „{name}“ angelegt",
        Text::AnlegenKeineRechteOrdner => "keine Rechte, hier den Ordner „{name}“ anzulegen",
        Text::AnlegenKeineRechteDatei => "keine Rechte, hier die Datei „{name}“ anzulegen",
        Text::AnlegenGescheitert => "„{name}“ ließ sich nicht anlegen: {fehler}",
        Text::NameSchonVergeben => "es gibt schon einen Eintrag namens „{name}“",
        Text::DuplikatFrage => "Wie soll das Duplikat heißen?",
        Text::DuplikatBestaetigen => "Duplizieren",
        Text::DuplikatMehrere => {
            "nichts zu duplizieren: es sind mehrere Einträge markiert, und dupliziert wird genau eine Datei"
        }
        Text::DuplikatNichtGewoehnlich => {
            "nichts zu duplizieren: „{name}“ ist {typ}, und dupliziert wird allein eine gewöhnliche Datei"
        }
        Text::DuplikatTypOrdner => "ein Ordner",
        Text::DuplikatTypVerknuepfung => "eine Verknüpfung",
        Text::UmbenennenKeineRechte => "keine Rechte, hier in „{name}“ umzubenennen",
        Text::UmbenennenGescheitert => "„{name}“ ließ sich nicht vergeben: {fehler}",
        Text::OrdnerKeinOrdnerMehr => "{pfad} ist kein Ordner mehr",
        Text::OrdnerNichtMehrErreichbar => "{pfad} ist nicht mehr erreichbar: {fehler}",
        Text::KeinTerminal => {
            "keine Anwendung mit der Bündelkennung „{kennung}“ installiert; settings.toml nennt sie unter terminal, eine Änderung wirkt erst nach einem Neustart"
        }
        Text::TerminalDateiFehlt => {
            "nichts im Terminal zu bearbeiten: die Datei unter dem Cursor gibt es nicht mehr"
        }
        Text::TerminalIstOrdner => {
            "nichts im Terminal zu bearbeiten: unter dem Cursor steht ein Ordner, und bearbeitet wird allein eine Datei"
        }
        Text::TerminalPfadOhneUtf8 => {
            "nichts im Terminal zu bearbeiten: der Pfad der Datei ist kein gültiges UTF-8"
        }
        Text::TerminalPfadNichtAbsolut => {
            "nichts im Terminal zu bearbeiten: der Pfad der Datei ist nicht absolut"
        }
        Text::TerminalSchreibrechtUnklar => {
            "ob die Datei beschreibbar ist, ließ sich nicht feststellen: {grund}; gestartet wird nichts"
        }
        Text::TerminalSkriptNichtAngelegt => {
            "das Skript für das Terminal ließ sich nicht anlegen: {grund}"
        }
        Text::PfadKopiert => "Pfad kopiert: {pfad}",
        Text::PfadeKopiert => "{n} Pfade kopiert",
        Text::NichtsBetroffen => "nichts {nennform}: nichts markiert und nichts ausgewählt",
        Text::NennformZuKopieren => "zu kopieren",
        Text::NennformZuOeffnen => "zu öffnen",
        Text::NennformZuPacken => "zu packen",
        Text::NennformAnzuzeigen => "anzuzeigen",
        Text::NennformZuDuplizieren => "zu duplizieren",
        Text::NichtsZuTeilen => {
            "nichts zu teilen: hier steht nichts, was an die Freigabedienste ginge"
        }
        Text::KeinArchiv => "nichts zu entpacken: hier steht keine Datei mit der Endung .zip",
        Text::MehrereArchive => {
            "nichts zu entpacken: hier stehen mehrere Archive, und die Auswahl zeigt auf keines"
        }
        Text::KeinFinder => {
            "der Finder ist nicht erreichbar: das System hat keine Anwendung dafür genannt"
        }
        Text::NichtsAuszuwerfen => {
            "nichts auszuwerfen: unter den gewählten Einträgen steht kein eingehängter Datenträger"
        }
        Text::AuswurfBeginnt => "{name} wird ausgeworfen …",
        Text::AuswurfLaeuftSchon => "{name} wird schon ausgeworfen …",
        Text::AuswurfErfolgt => "{name} wurde ausgeworfen",
        Text::AuswurfGescheitert => "{name} ließ sich nicht auswerfen: {fehler}",
        Text::AblageWeistTextAb => "die Zwischenablage hat den Text nicht angenommen",
        Text::AbgelegtEiner => "kopiert: {name}",
        Text::AbgelegtMehrere => "{n} Einträge kopiert",
        Text::AbgelegtAusgeschnitten => "{kopiert} – verschieben tut das Ziel (Finder: opt+cmd+v)",
        Text::AblageWeistVerweiseAb => "die Zwischenablage hat die Einträge nicht angenommen",
        Text::EinfuegenKeinText => "nichts einzufügen: die Zwischenablage trägt keinen Text",
        Text::EinfuegenMehrzeilig => "nicht eingefügt: der Text hat mehrere Zeilen",
        Text::EinfuegenNichtsTragbar => {
            "nichts einzufügen: der Text trägt kein Zeichen, das ein Name tragen kann"
        }
        Text::UebergebenEiner => "an das System übergeben: {name}",
        Text::UebergebenMehrere => "{n} Einträge an das System übergeben",
        Text::NichtAngenommenEiner => "das System hat {name} nicht angenommen",
        Text::NichtAngenommenMehrere => {
            "das System hat {n} von {gesamt} Einträgen nicht angenommen"
        }
        Text::UebergebenUndAbgelehnt => "{genommen}; {abgelehnt}",
        Text::KeineAnwendung => {
            "nichts zu öffnen: das System nennt für diesen Eintrag keine Anwendung"
        }
        Text::UebergebenAnEiner => "an {anwendung} übergeben: {name}",
        Text::UebergebenAnMehrere => "{n} Einträge an {anwendung} übergeben",
        Text::NichtUebergebenAn => {
            "an {anwendung} nicht übergeben: ein Pfad trägt kein gültiges UTF-8"
        }
        Text::BelegungsdateiZweiSchreiber => {
            "{datei} hat zwei Schreiber: eine Änderung von Hand wirkt erst beim nächsten Start, und die Belegungsansicht (F1) überschreibt sie beim Verlassen"
        }
        Text::BelegungsdateiFehltNoch => {
            "{datei} gibt es noch nicht: sie entsteht, sobald die Belegungsansicht (F1) mit einer Änderung verlassen wird"
        }
        Text::BelegungsdateiOhneAblageordner => {
            "{datei} ist nicht zu zeigen: KRK läuft ohne Ablageordner"
        }
        Text::Markierungsstand => "{n} markiert, davon {ordner}, {groesse}",
        Text::LoeschenEndgueltigAus => {
            "Dieser Ort hat keinen Papierkorb: gelöschte Einträge lassen sich nicht zurückholen. Gelöscht wird aus {ordner}."
        }
        Text::LoeschenEndgueltigUngewissAus => {
            "KRK konnte nicht feststellen, ob dieser Ort einen Papierkorb hat. Die Einträge werden deshalb endgültig gelöscht und lassen sich nicht zurückholen. Gelöscht wird aus {ordner}."
        }
        Text::WarngrundUnentscheidbar => "von einem Ziel unbekannter Einordnung",
        Text::WarngrundNetzlaufwerk => "von einem Netzlaufwerk",
        Text::WarngrundCloudort => "aus einem Cloud-Ordner",
        Text::WarngrundAusserhalbBenutzerordner => "außerhalb des Benutzerordners",
        Text::WarngrundImBenutzerordner => "unmittelbar im Benutzerordner",
        Text::WarngrundArbeitsbaum => "aus einem Git-Arbeitsbaum",
        Text::WarngrundGenauDieSchwelle => "mit 25 Einträgen insgesamt",
        Text::WarngrundMehrAlsDieSchwelle => "mit mehr als 25 Einträgen insgesamt",
        Text::LoeschenGeraeumtAus => "Geräumt wird aus {ordner}.",
        Text::LoeschenAusserdem => "Außerdem: {gruende}.",
        Text::LoeschenDarunterOrdner => "Darunter {ordner}, jeweils mit ihrem gesamten Inhalt.",
        Text::BlattSteht => "nicht ausgeführt: über dem Fenster steht ein Blatt",
        Text::PfadNichtAbsolut => "{pfad} ist kein absoluter Pfad",
        Text::PfadGibtEsNicht => "{pfad} gibt es nicht: {fehler}",
        Text::PfadNichtLesbar => "{pfad} lässt sich nicht lesen: {fehler}",
        Text::PfadInKeinemOrdner => "{pfad} liegt in keinem Ordner",
        Text::WerksSchaltflaeche => "Zurücksetzen",
        Text::WerksNotizordnerBleibt => "Der Notizordner und alle Dateien darin bleiben unberührt.",
        Text::WerksFrage => {
            "readers.toml, settings.toml und keymap.toml auf Werkseinstellungen zurücksetzen?"
        }
        Text::WerksErlaeuterung => {
            "Jede der drei Dateien, die im Ablageordner steht, legt KRK unter ihrem Namen mit angehängtem Zeitstempel beiseite, etwa readers.toml.JJMMTT-HHMM, und löscht keine davon. Danach stehen readers.toml und settings.toml so da, wie diese Fassung von KRK sie mitbringt, nur behält settings.toml den eingestellten Notizordner; keymap.toml fehlt, und es gilt die mitgelieferte Tastenbelegung. {notizordner} KRK liest den neuen Stand sofort ein."
        }
        Text::WerksEigeneZuweisungen => {
            "Alle eigenen Tastenzuweisungen aus keymap.toml gehen damit aus dem Betrieb; sie liegen danach allein in der Sicherung."
        }
        Text::TabAusgefiltert => "{name} ist ausgefiltert.",
        Text::TabNichtMehrDa => "{name} ist nicht mehr da.",
        Text::TabNichtVollstaendigGelesen => "{ordner} ließ sich nicht vollständig lesen: {fehler}",
        Text::PapierkorbKeinUtf8Pfad => "{pfad} ist kein gültiger UTF-8-Pfad",
        Text::BlattSchliessen => "Schließen",
        Text::BlattAbbrechen => "Abbrechen",
        Text::BlattUmbenennen => "Umbenennen",
        Text::BlattFeldSuchenNach => "Suchen nach:",
        Text::BlattFeldErsetzenDurch => "Ersetzen durch:",
        Text::KonfliktUeberspringen => "Überspringen",
        Text::KonfliktInDenPapierkorbUndErsetzen => "In den Papierkorb und ersetzen",
        Text::KonfliktEndgueltigLoeschenUndErsetzen => "Endgültig löschen und ersetzen",
        Text::KonfliktTastenhinweisEinZiel => {
            "Return und Esc brechen ab, Cmd+Return ersetzt, Opt+Return benennt um."
        }
        Text::KonfliktTastenhinweisMehrereZiele => {
            "Return überspringt, Cmd+Return ersetzt, Opt+Return benennt um, Esc bricht ab."
        }
        Text::KonfliktFrage => "„{name}“ gibt es am Ziel schon",
        Text::KonfliktErlaeuterung => "Quelle: {quelle}\nZiel: {ziel}\n\n{hinweis}",
        Text::KonfliktFuerAlleWeiteren => "Für alle weiteren übernehmen",
        Text::LoeschblattErlaeuterung => {
            "{erlaeuterung}\n\nReturn und Esc brechen ab. Zum Bestätigen Cmd+Return."
        }
        Text::NeuerungenBlattFrage => "Ihre Ablagedateien und was diese Fassung mitbringt",
        Text::OrtwahlWaehlen => "Wählen",
        Text::OrtwahlFrage => "Wo soll der Notizordner liegen?",
        Text::PinHinweis => {
            "Die PIN hält Programme und Agenten vom Mitlesen ab. Gegen jemanden, der die Datei kopiert und gezielt angreift, schützt sie nicht. Eine vergessene PIN verschließt den Inhalt endgültig."
        }
        Text::GeheimnisFrageVerschluesseln => "„{name}“ verschlüsseln und öffnen?",
        Text::GeheimnisVerschluesselnErlaeuterung => {
            "Die Datei liegt im Klartext vor. KRK öffnet eine secrets.txt nur verschlüsselt, hinter der einen PIN, die für jede secrets.txt gilt. Danach können andere Programme den Inhalt nicht mehr lesen. Frühere Kopien bleiben lesbar, etwa in Time Machine oder einem Git-Verlauf. Beim Abbrechen bleibt die Datei zu und unverändert."
        }
        Text::GeheimnisVerschluesselnWeitereNamen => {
            "Dieselbe Datei steht noch unter mindestens einem weiteren Namen (harter Verweis); dort bleibt der bisherige Inhalt lesbar."
        }
        Text::GeheimnisVerschluesselnKnopf => "Verschlüsseln",
        Text::GeheimnisJetztVerschluesselt => "{pfad} ist jetzt verschlüsselt",
        Text::GeheimnisJetztGemeinsam => "{pfad} öffnet jetzt mit der gemeinsamen PIN",
        Text::GeheimnisGemeinsamePinFalsch => {
            "das ist nicht die gemeinsame PIN; die Datei ist unverändert"
        }
        Text::GeheimnisInhaltVeraendert => {
            "die PIN stimmt, aber der Inhalt der Datei ist verändert oder beschädigt"
        }
        Text::GeheimnisInzwischenFort => "sie ist nicht mehr da",
        Text::GeheimnisInzwischenGeaendert => {
            "sie wurde gerade von außen geändert, und KRK hat sie nicht überschrieben; bitte noch einmal öffnen"
        }
        Text::GeheimnisNichtVerschluesselt => {
            "sie ließ sich nicht verschlüsselt schreiben und ist unverändert ({grund})"
        }
        Text::GeheimnisVorgangAbgebrochen => "der Vorgang ist abgebrochen ({grund})",
        Text::GeheimnisMitEigenerPin => {
            "secrets.txt ist mit ihrer eigenen PIN geöffnet; andere Geheimnisdateien bleiben zu: {grund}"
        }
        Text::GeheimnisNotizdateiNichtErreichbar => {
            "KRK kann die gemeinsame PIN nicht prüfen, weil secrets.txt im Notizordner gerade nicht erreichbar ist"
        }
        Text::GeheimnisNotizdateiNichtLesbar => {
            "KRK kann die gemeinsame PIN nicht prüfen, weil sich secrets.txt im Notizordner nicht lesen lässt ({grund})"
        }
        Text::GeheimnisOhneAblageordner => {
            "KRK hat keinen Ordner für seine eigenen Dateien und kennt deshalb die gemeinsame PIN nicht"
        }
        Text::GeheimnisAblageGesperrt => {
            "KRK kommt gerade nicht an seine eigenen Dateien und kann die gemeinsame PIN nicht prüfen ({fehler})"
        }
        Text::GeheimnisAblageNichtLesbar => {
            "KRK kann die gemeinsame PIN nicht prüfen, weil sich protected.toml nicht lesen lässt ({fehler})"
        }
        Text::GeheimnisAblageNichtGeschrieben => {
            "KRK konnte sich die gemeinsame PIN nicht in protected.toml merken und hat deshalb nichts geändert ({fehler})"
        }
        Text::GeheimnisOrtNichtGemerkt => {
            "KRK konnte sich den Ort von {pfad} nicht merken: {grund}"
        }
        Text::PinHinweisGemeinsam => "Diese eine PIN gilt für jede secrets.txt. {hinweis}",
        Text::PinHinweisDateiMitEigener => {
            "Für jede secrets.txt gilt eine gemeinsame PIN. Gib sie ein, dann verschlüsselt KRK diese Datei damit und öffnet sie. Eine Datei, die bisher eine eigene PIN hatte, öffnet danach nur noch mit der gemeinsamen."
        }
        Text::PinHinweisFruehere => {
            "Diese Datei ist noch mit einer anderen PIN verschlüsselt. Gib die PIN ein, mit der sie zuletzt geöffnet wurde. Danach öffnet sie mit der gemeinsamen PIN, die für jede secrets.txt gilt."
        }
        Text::PinHinweisAendern => {
            "Die neue PIN gilt für jede secrets.txt, und KRK stellt alle um, die es kennt. Eine Datei, die gerade nicht erreichbar oder KRK noch nicht bekannt ist, fragt beim nächsten Öffnen noch einmal nach der alten. {hinweis}"
        }
        Text::PinFrageGemeinsame => "Gemeinsame PIN eingeben",
        Text::PinFrageFruehere => "Frühere PIN dieser Datei eingeben",
        Text::PinRegisterNichtGeschrieben => "{grund}; {bleibt}",
        Text::PinErstNeuOeffnen => {
            "die gemeinsame PIN hat sich seit dem Öffnen geändert oder ist KRK noch nicht bekannt; schließe die Datei und öffne sie neu"
        }
        Text::PinAbweichung => "Die beiden Eingaben stimmen nicht überein.",
        Text::PinFrageFestlegen => "Neue PIN für die Geheimnisse festlegen",
        Text::PinFrageEingeben => "PIN für die Geheimnisse eingeben",
        Text::PinFrageAendern => "PIN für die Geheimnisse ändern",
        Text::PinBestaetigenFestlegen => "Festlegen",
        Text::PinBestaetigenEingeben => "Öffnen",
        Text::PinBestaetigenAendern => "Ändern",
        Text::PinFeldNeuePin => "Neue PIN:",
        Text::PinFeldWiederholen => "Wiederholen:",
        Text::PinFeldPin => "PIN:",
        Text::PinFeldAltePin => "Alte PIN:",
        Text::StapelSpalteBisher => "Bisher",
        Text::StapelSpalteNeu => "Neu",
        Text::StapelSpalteHinweis => "Hinweis",
        Text::StapelErlaeuterung => {
            "Die Vorschau zeigt, was der Befehl täte. Umbenannt wird erst mit Return; Esc bricht ab. Einträge mit einem Hinweis bleiben stehen."
        }
        Text::StapelFeldNummerAb => "Nummer ab:",
        Text::StapelFeldStellen => "Stellen:",
        Text::StapelZusammenfassungOhneKollisionen => {
            "{eintraege}, davon {umzubenennen} mit neuem Namen"
        }
        Text::StapelZusammenfassungMitKollisionen => "{eintraege}: {umbenannt}, {stehend}",
        Text::SucheWeitersuchen => "Weitersuchen",
        Text::SucheErsetzen => "Ersetzen",
        Text::SucheAlleErsetzen => "Alle ersetzen",
        Text::SucheErlaeuterung => {
            "Return sucht weiter, Cmd+Return ersetzt den Treffer, Opt+Return ersetzt alle, Esc bricht ab."
        }
        Text::SucheFrage => "Wonach suchen?",
        Text::UngesichertSichern => "Sichern",
        Text::UngesichertVerwerfen => "Verwerfen",
        Text::UngesichertFrage => "„{name}“ hat ungesicherte Änderungen",
        Text::UngesichertErlaeuterung => {
            "{pfad}\n\nReturn sichert, Cmd+Return verwirft die Änderungen, Esc bricht ab."
        }
        Text::FremdaenderungNeuLaden => "Neu laden",
        Text::FremdaenderungUeberschreiben => "Trotzdem überschreiben",
        Text::FremdaenderungFrage => "„{name}“ hat sich außerhalb von KRK geändert",
        Text::FremdaenderungErlaeuterung => {
            "{pfad}\n\nNeu laden verwirft die Änderungen im Editor, Überschreiben ersetzt die Fassung auf der Platte. Return und Esc brechen ab, Opt+Return lädt neu, Cmd+Return überschreibt."
        }
        Text::ZeilennummerFrage => "Zu welcher Zeile?",
        Text::ZeilennummerSpringe => "Springe",
        Text::PfadeingabeFrage => "Zu welchem Ordner?",
        Text::PfadeingabeGehe => "Gehe",
        Text::HinweisOk => "OK",
        Text::EditorTrefferVon => "Treffer {nummer} von {anzahl}",
        Text::EditorKeinTrefferFuer => "Kein Treffer für „{text}“",
        Text::EditorKeinWeitererTrefferFuer => "Kein weiterer Treffer für „{text}“",
        Text::PinBleibt => "die PIN bleibt, wie sie war",
        Text::PinNichtAbleitbarGrund => {
            "die neue PIN lässt sich nicht ableiten: {fehler}; {bleibt}"
        }
        Text::EditorKeineTextmarkeInGeheimnissen => {
            "für secrets.txt legt KRK keine Textmarke an: sie schriebe eine Zeile der Geheimnisse im Klartext in die Lesezeichen"
        }
        Text::EditorOhnePin => "sie ist verschlüsselt und öffnet sich allein mit der PIN",
        Text::EditorGeheimnisseZuGross => "sie ist zu groß für den Editor",
        Text::EditorGeheimnisseKeinDateizugriff => "KRK hat keinen freien Dateizugriff mehr",
        Text::EditorGeheimnisseNichtLesbar => "sie lässt sich nicht lesen",
        Text::EditorFremdGeaendertNichtUeberschrieben => {
            "{pfad} hat sich außerhalb von KRK geändert und wird nicht überschrieben"
        }
        Text::EditorVerschluesseltKeinKlartext => {
            "{pfad} ist verschlüsselt und wird nicht im Klartext geschrieben"
        }
        Text::EditorNichtGesichert => "{pfad} ließ sich nicht sichern: {fehler}",
        Text::EditorFremdGeaendert => "{pfad} hat sich außerhalb von KRK geändert",
        Text::PinKeineDatei => "der Editor hält keine Datei; {bleibt}",
        Text::PinNochNichtGesichert => {
            "{pfad} trägt noch keine gesicherte PIN; erst sichern, dann ändern"
        }
        Text::PinWirdSchonGeaendert => "die PIN wird schon geändert",
        Text::PinFremdGeaendert => "{pfad} hat sich außerhalb von KRK geändert; {bleibt}",
        Text::PinNichtVerschluesselt => "{pfad} ist nicht verschlüsselt; {bleibt}",
        Text::PinAlteStimmtNicht => "die alte PIN stimmt nicht; {bleibt}",
        Text::PinNichtAbleitbar => "die neue PIN ließ sich nicht ableiten; {bleibt}",
        Text::PinGrundBleibt => "{grund}; {bleibt}",
        Text::PinDateiGrundBleibt => "{pfad}: {grund}; {bleibt}",
        Text::PinNichtMehrOffen => "{pfad} ist nicht mehr offen; {bleibt}",
        Text::PinNichtMehrEntsperrt => "{pfad} ist nicht mehr entsperrt; {bleibt}",
        Text::PinNichtLesbar => "{pfad} lässt sich nicht lesen; {bleibt}",
        Text::PinNichtAlsTextLesbar => "{pfad} ist nicht als Text lesbar; {bleibt}",
        Text::PinNichtGeschrieben => "{pfad} ließ sich nicht schreiben: {fehler}; {bleibt}",
        Text::PinNichtZurueckgenommen => {
            "{pfad} ließ sich nicht schreiben ({fehler}) und öffnet weiter mit der alten PIN, die als gemeinsame PIN aber nicht mehr gilt; schließe die Datei und öffne sie neu, dann bringt KRK beides zusammen"
        }
        Text::PinWartetAufTresorgang => {
            "KRK arbeitet gerade an einer secrets.txt; ändere die PIN, sobald das fertig ist"
        }
        Text::PinUmstellungLaeuft => {
            "KRK stellt noch Dateien auf die neue PIN um und wartet auf {pfad}; bis dahin lässt sich die PIN nicht noch einmal ändern"
        }
        Text::PinUmstellungWartet => "{umgestellt}; KRK wartet noch auf {pfade}",
        Text::PinNichtUmgestelltErlaeuterung => {
            "{liste}\n\nKRK hat an diesen Dateien nichts geändert."
        }
        Text::PinNichtUmgestelltNaechstesOeffnen => {
            "Bei jeder verschlüsselten Datei fragt KRK beim nächsten Öffnen nach der PIN, mit der sie zuletzt geöffnet wurde, und stellt sie dann um."
        }
        Text::PinNotizdateiNichtUmgestellt => {
            "Darunter ist die Datei des Notizordners. Fragt KRK bei ihr nach der gemeinsamen PIN, gib die neue ein; mit der früheren gälte wieder diese für jede secrets.txt."
        }
        Text::PinUmstellungOrdnerFehlt => {
            "der Ordner oder das Laufwerk ist gerade nicht erreichbar"
        }
        Text::PinUmstellungUnverschluesselt => {
            "die Datei ist nicht verschlüsselt; öffne sie mit F4, damit KRK sie verschlüsselt"
        }
        Text::PinUmstellungVeraendert => "ein anderes Programm hat die Datei gerade geändert",
        Text::PinUmstellungAnderePin => {
            "die Datei liegt unter einer anderen PIN oder ist beschädigt"
        }
        Text::GeheimnisPinWechselt => {
            "KRK ändert gerade die PIN; versuche es gleich noch einmal mit {pfad}"
        }
        Text::GeheimnisInUmstellung => {
            "KRK stellt {pfad} gerade auf die neue PIN um; versuche es gleich noch einmal"
        }
        Text::EditorMarkeFuehrtAufZeile => "die Marke führt auf Zeile {zeile}",
        Text::EditorZeilenZaehlenAbEins => {
            "Zeilen zählen ab 1; die Schreibmarke steht am Dateianfang"
        }
        Text::EditorKeineZeileMehr => {
            "die Datei hat keine Zeile {zeile} mehr; die Schreibmarke steht am Dateiende"
        }
        Text::EditorMarkenstelleGeaendert => "die gemerkte Stelle hat sich geändert; {wohin}",
        Text::EditorGesichert => "{pfad} gesichert",
        Text::EditorKeineZeilennummer => "„{eingabe}“ ist keine Zeilennummer",
        Text::EditorKeineSuche => "es läuft keine Suche",
        Text::EditorKeinTrefferErsetzt => "kein Treffer ersetzt",
        Text::EditorPinGeaendert => "die PIN von {pfad} ist geändert",
        Text::QuicknoteLeer => "Die Quicknote ist leer; die Zwischenablage bleibt, wie sie war.",
        Text::QuicknoteNichtKopiert => {
            "Die Quicknote ließ sich nicht in die Zwischenablage kopieren; ihr Text bleibt stehen."
        }
        Text::QuicknoteZuGross => "Der Text ist zu groß für die Quicknote; eingefügt wurde nichts.",
        Text::ProtokolltextLeer => {
            "Das Protokoll ist leer; die Zwischenablage bleibt, wie sie war."
        }
        Text::ProtokolltextNichtKopiert => {
            "Das Protokoll ließ sich nicht in die Zwischenablage kopieren."
        }
        Text::QuicknoteKeineTextmarken => "In der Quicknote gibt es keine Textmarken.",
        Text::QuicknoteLeeren => "Leeren",
        Text::QuicknoteKopieren => "Kopieren",
        Text::QuicknoteSinglestrip => "Singlestrip",
        Text::QuicknoteFormat => "Format",
        Text::QuicknoteSinglestripUnveraendert => "Singlestrip: nichts zu ändern.",
        Text::QuicknoteFormatUnveraendert => "Format: nichts zu ändern.",
        Text::QuicknoteOrdnerFehlt => {
            "Die Quicknote wird nicht gesichert: der Notizordner {ort} fehlt. F2 legt ihn an."
        }
        Text::QuicknoteKeinNotizordner => {
            "Die Quicknote wird nicht gesichert: es gibt keinen Notizordner."
        }
        Text::QuicknoteFremdGeaendert => {
            "quicknote.txt wurde außerhalb der Quicknote geändert; die Quicknote sichert bis zum nächsten Start nicht mehr."
        }
        Text::QuicknoteNichtGelesen => {
            "quicknote.txt ließ sich nicht lesen ({grund}); die Quicknote sichert bis zum nächsten Start nicht."
        }
        Text::QuicknoteNichtGesichert => "Die Quicknote ließ sich nicht sichern: {fehler}.",
        Text::QuicknoteGrundZuGross => "sie ist zu groß für die Quicknote",
        Text::QuicknoteGrundKeinText => "sie ist nicht als Text lesbar",
        Text::QuicknoteGrundLesefehler => "das System meldet einen Lesefehler",
        Text::EintragKeineAufgabentabelle => "der Editor zeigt keine Aufgabentabelle",
        Text::EintragKeineGeheimnistabelle => "der Editor zeigt keine Tabelle der Geheimnisse",
        Text::EintragKeineAufgabeGewaehlt => "es ist keine Aufgabe gewählt",
        Text::EintragKeinGeheimnisGewaehlt => "es ist kein Eintrag gewählt",
        Text::EintragAufgabeHinzugefuegt => "neue Aufgabe am Ende; return übernimmt den Text",
        Text::EintragGeheimnisHinzugefuegt => {
            "neuer Eintrag am Ende; tab wechselt die Zelle, cmd+return übernimmt"
        }
        Text::EintragAufgabeBearbeitung => "return übernimmt, esc verwirft",
        Text::EintragGeheimnisBearbeitung => {
            "cmd+return übernimmt, tab wechselt die Zelle, return schreibt im Text einen Zeilenumbruch"
        }
        Text::EintragAufgabeUebernommen => "Aufgabe übernommen",
        Text::EintragGeheimnisUebernommen => "Eintrag übernommen",
        Text::EintragAufgabeAbgehakt => "Aufgabe abgehakt",
        Text::EintragGeheimnisOhneKaestchen => "ein Eintrag hat kein Kästchen",
        Text::EintragUeberschriftOhneKaestchen => "eine Überschrift hat kein Kästchen",
        Text::EintragAufgabeWiederOffen => "Aufgabe wieder offen",
        Text::EintragAufgabeVerschoben => "Aufgabe verschoben",
        Text::EintragGeheimnisVerschoben => "Eintrag verschoben",
        Text::EintragAufgabeSchonOben => "die Aufgabe steht schon oben",
        Text::EintragGeheimnisSchonOben => "der Eintrag steht schon oben",
        Text::EintragAufgabeSchonUnten => "die Aufgabe steht schon unten",
        Text::EintragGeheimnisSchonUnten => "der Eintrag steht schon unten",
        Text::EintragAufgabeGeloescht => "Aufgabe gelöscht; cmd+z holt sie zurück",
        Text::EintragGeheimnisGeloescht => "Eintrag gelöscht; cmd+z holt ihn zurück",
        Text::EintragZelleBleibt => "die Zelle bleibt in Bearbeitung",
        Text::EintragAufgabeMitEscUebernommen => "Aufgabe übernommen; cmd+z nimmt es zurück",
        Text::EintragGeheimnisMitEscUebernommen => "Eintrag übernommen; cmd+z nimmt es zurück",
        Text::EintragKeineTrenntexttabelle => "der Editor zeigt keine Tabelle einer CSV-Datei",
        Text::EintragKeineZeileGewaehlt => "es ist keine Zeile gewählt",
        Text::EintragZeileHinzugefuegt => {
            "neue Zeile am Ende; tab wechselt die Zelle, return übernimmt"
        }
        Text::EintragZelleBearbeitung => {
            "return übernimmt, tab wechselt die Zelle, opt+return schreibt einen Zeilenumbruch, esc verwirft"
        }
        Text::EintragZelleUebernommen => "Zelle übernommen",
        Text::EintragZeileOhneKaestchen => "eine Zeile einer CSV-Datei hat kein Kästchen",
        Text::EintragZeileVerschoben => "Zeile verschoben",
        Text::EintragZeileSchonOben => "die Zeile steht schon oben",
        Text::EintragZeileSchonUnten => "die Zeile steht schon unten",
        Text::EintragZeileGeloescht => "Zeile gelöscht; cmd+z holt sie zurück",
        Text::EintragZelleMitEscUebernommen => "Zelle übernommen; cmd+z nimmt es zurück",
        Text::TrenntextTrennzeichen => "Trennzeichen: {trennzeichen} ({herkunft})",
        Text::TrennzeichenHerkunftEndung => "nach der Endung",
        Text::TrennzeichenHerkunftSepZeile => "nach der Zeile sep=",
        Text::TrennzeichenHerkunftGleichmass => "nach den Feldzahlen am Dateianfang",
        Text::TrennzeichenHerkunftVorgabe => "Vorgabe, keine Regel greift",
        Text::TrennzeichenHerkunftGewechselt => "gewechselt",
        Text::TrenntextUnterminiert => {
            "In Zeile {zeile} schließt ein Anführungszeichen bis zum Dateiende nicht; die Datei bleibt in der Rohansicht."
        }
        Text::TrenntextZuVieleSpalten => {
            "Die Datei trägt {spalten} Spalten, die Tabelle zeigt höchstens {hoechstens}; die Datei bleibt in der Rohansicht."
        }
        Text::VorschauGeheimnishinweisArchiv => {
            "KRK zeigt den Inhalt von secrets.txt hier nicht. Kopiere die Datei aus dem \
             Archiv heraus und öffne sie dann mit F4."
        }
        Text::VorschauGeheimnishinweis => {
            "KRK zeigt den Inhalt von secrets.txt hier nicht. F4 öffnet die Datei im Editor mit der PIN."
        }
        Text::VorschautabLeer => "Leer",
        Text::VorschautabZwischenablage => "Zwischenablage",
        Text::VorschauZwischenablageLeer => "Die Zwischenablage ist leer.",
        Text::VorschauBildZuGross => {
            "Das Bild in der Zwischenablage ist {groesse} MB groß. Die Vorschau zeigt Bilder bis {grenze} MB."
        }
        Text::VorschauJsonzeileUngueltig => "kein gültiges JSON, unverändert",
        Text::VorschauJsonzeilenGekuerzt => {
            "Gekürzt: Die Datei ist größer als {grenze} MB. Gezeigt sind die vollständigen Zeilen ihres Anfangs."
        }
        Text::TrenntextKopfzeile => "{trennzeichen} · {zeilen} · {spalten}",
        Text::TrenntextKopfzeileGekuerzt => {
            "{trennzeichen} · {zeilen} · {spalten} · gekürzt: Die Datei ist größer als {grenze} MB, gezeigt sind die vollständigen Zeilen ihres Anfangs."
        }
        Text::SqliteTabelleKopfzeile => "Tabelle · {zeilen} · {spalten}",
        Text::SqliteTabelleKopfzeileGekuerzt => {
            "Tabelle · {zeilen} · {spalten} · gekürzt: Die Tabelle ergibt mehr als {grenze} MB Text, gezeigt sind ihre ersten vollständigen Zeilen."
        }
        Text::TrennzeichenKomma => "Komma",
        Text::TrennzeichenSemikolon => "Semikolon",
        Text::TrennzeichenTabulator => "Tabulator",
        Text::TrenntextSpalteEingefuegt => "Spalte eingefügt; cmd+z nimmt sie zurück",
        Text::TrenntextSpalteAngehaengt => "Spalte angehängt; cmd+z nimmt sie zurück",
        Text::TrenntextLetzteSpalte => {
            "die Auswahl umfasst jede Spalte, und eine Tabelle behält mindestens eine; nichts gelöscht"
        }
        Text::TrenntextBereichEingefuegt => {
            "eingefügt: {zeilen} × {spalten}; cmd+z nimmt es zurück"
        }
        Text::TrenntextAblageOhneText => "die Zwischenablage trägt keinen Text für die Tabelle",
        Text::TrenntextNichtsGeaendert => "die Tabelle bleibt, wie sie ist",
        Text::TrenntextTrennzeichenFest => "eine TSV-Datei trennt fest mit dem Tabulator",
        Text::TrenntextZuBreit => {
            "danach trüge die Tabelle {spalten} Spalten, sie zeigt höchstens {hoechstens}; nichts geändert"
        }
        Text::VorschauNichtLesbar => "{pfad} ließ sich nicht lesen: {fehler}",
        Text::VorschauCloudLaedt => "Liegt nur in der Cloud und wird für die Vorschau geladen.",
        Text::VorschauCloudZuGross => {
            "Liegt nur in der Cloud und ist mit {groesse} größer als die {grenze}, die die Vorschau lädt."
        }
        Text::VorschauCloudNichtGeladen => "Liegt nur in der Cloud und ließ sich nicht laden.",
        Text::VorschauLeertext => "Kein Inhalt. Die Auswahl im Dateifenster füllt diesen Tab.",
        Text::VorschauBildNichtDarstellbar => {
            "Das Bild aus der Zwischenablage ließ sich nicht darstellen."
        }
        Text::MetadatenName => "Name: {name}",
        Text::MetadatenPfad => "Pfad: {pfad}",
        Text::MetadatenGroesse => "Größe: {groesse}",
        Text::MetadatenGeaendert => "Geändert: {datum}",
        Text::MetadatenRechte => "Rechte: {rechte}",
        Text::MetadatenTyp => "Typ: {typ}",
        Text::StartAblageordnerNichtGeoeffnet => {
            "der Ablageordner ließ sich nicht öffnen, die Sitzung wird nicht gesichert: {fehler}"
        }
        Text::OrtUrsacheAblageordnerNichtGeoeffnet => {
            "der Ablageordner ließ sich nicht öffnen: {fehler}"
        }
        Text::StartSchreibsperreNichtGenommen => {
            "die Schreibsperre der Ablage lässt sich nicht nehmen, es wird nichts geladen und nichts gesichert: {fehler}"
        }
        Text::OrtUrsacheSchreibsperreNichtGenommen => {
            "die Schreibsperre der Ablage ließ sich nicht nehmen: {fehler}"
        }
        Text::OrtUrsacheStartNochNichtGelesen => "der Start hat sie noch nicht gelesen",
        Text::LesezeichenZielFehlt => "„{name}“ fehlt: {pfad} gibt es nicht mehr",
        Text::LesezeichenGesperrt => {
            "die Lesezeichen ließen sich nicht ändern, die Schreibsperre der Ablage ist nicht zu nehmen: {fehler}"
        }
        Text::LesezeichenVonAndererInstanzGeaendert => {
            "dieses Lesezeichen steht nicht mehr so in der Liste; eine andere Instanz von KRK hat es geändert oder gelöscht"
        }
        Text::LesezeichenNichtGesichert => "die Lesezeichen ließen sich nicht sichern: {fehler}",
        Text::LesezeichenNameFrage => "Wie soll das Lesezeichen heißen?",
        Text::LesezeichenAngelegt => "Lesezeichen „{name}“ angelegt",
        Text::EditorHaeltKeineDatei => "der Editor hält keine Datei",
        Text::HinweisTastenabgriffTitel => "KRK kann keine Tastendrücke lesen",
        Text::HinweisTastenabgriffText => {
            "Der Tastenabgriff ließ sich nicht einrichten. Ohne ihn bewegt keine Taste die Auswahl, und kein Tastenkürzel wirkt. KRK wird beendet, statt mit einem Fenster ohne Tastatursteuerung weiterzulaufen."
        }
        Text::OrdnerNichtBeobachtet => {
            "die Ordner lassen sich nicht beobachten; fremde Änderungen erscheinen erst nach einem Ordnerwechsel"
        }
        Text::KeineAngezeigteDatei => "keine angezeigte Datei, zu der gesprungen werden könnte",
        Text::BildfolgeNochInVorbereitung => "Die Bildfolge wird noch vorbereitet.",
        Text::AngleichenFensterZuSchmal => {
            "das Fenster ist zu schmal; es wurde nichts eingeblendet und nichts gestellt"
        }
        Text::AngleichenZeigtSchon => "das andere Dateifenster zeigt diesen Ordner bereits",
        Text::AngleichenEingeblendetZeigtSchon => {
            "das andere Dateifenster wurde eingeblendet und zeigt diesen Ordner bereits"
        }
        Text::NeuerungenOhneAblageordner => {
            "es gibt keinen Ablageordner, und damit keine Dateien, die hinter dieser Fassung zurückliegen könnten"
        }
        Text::NeuerungenGesperrt => {
            "die Neuerungen lassen sich nicht nachsehen: die Schreibsperre der Ablage lässt sich nicht nehmen ({fehler})"
        }
        Text::WerksOhneAblageordner => {
            "Es gibt keinen Ablageordner, und damit nichts zurückzusetzen."
        }
        Text::WerksGesperrt => {
            "Nichts ist zurückgesetzt: die Schreibsperre der Ablage lässt sich nicht nehmen ({fehler})."
        }
        Text::BelegungNichtGesichert => "die Belegung gilt, ließ sich aber nicht sichern: {fehler}",
        Text::BelegungOhneAblageordner => {
            "die Belegung gilt, ist aber ohne Ablageordner nicht gesichert und geht mit dem Beenden verloren"
        }
        Text::BelegungGesperrt => {
            "die Belegung gilt, ist aber nicht gesichert: die Schreibsperre der Ablage lässt sich nicht nehmen ({fehler})"
        }
        Text::OrtKeinUtf8 => {
            "Der gewählte Ort lässt sich nicht in settings.toml schreiben: sein Pfad ist kein gültiges UTF-8"
        }
        Text::OrtOhneAblageordner => {
            "Es gibt keinen Ablageordner und damit keine settings.toml, in die KRK den Ort schreiben könnte; der Notizordner bleibt, wo er ist"
        }
        Text::OrtGesperrt => {
            "Der Ort lässt sich nicht in settings.toml schreiben: die Schreibsperre der Ablage lässt sich nicht nehmen ({fehler}); der Notizordner bleibt, wo er ist"
        }
        Text::LoeschblattSchaltflaeche => "In den Papierkorb räumen",
        Text::LoeschblattSchaltflaecheEndgueltig => "Endgültig löschen",
        Text::NichtsAusgewaehlt => "es ist nichts ausgewählt",
        Text::FrageAbgebrochen => "interner Fehler: die Frage an die Platte ist abgebrochen",
        Text::WartetAufDiePlatte => "wartet auf die Platte …",
        Text::StapelKeineRegel => {
            "nichts umzubenennen: aus den Feldern ließ sich keine Regel bauen"
        }
        Text::StapelJedeZeileMitHinweis => "nichts umzubenennen: jede Zeile trägt einen Hinweis",
        Text::QuelleUndZielDerselbeOrdner => "Quelle und Ziel sind derselbe Ordner",
        Text::VorgangNichtGestartet => "die Operation ließ sich nicht starten: {fehler}",
        Text::VorschauKeineDateiZumBearbeiten => "die Vorschau zeigt keine Datei zum Bearbeiten",
        Text::QuicknoteFensterZuSchmal => "Für die Quicknote ist das Fenster zu schmal.",
        Text::SitzungNichtGesichert => "die Sitzung ließ sich nicht sichern: {fehler}",
        Text::WeitereInstanzOhneBuendel => {
            "KRK läuft nicht aus einem Bündel; eine weitere Instanz startet nur das gebaute KRK.app"
        }
        Text::AuswurfDateifensterZeigt => {
            "{name} wurde ausgeworfen; das Dateifenster zeigt jetzt {ziel}"
        }
        Text::StartOhneSitzungsrecht => {
            "eine weitere Instanz von KRK läuft schon; Tabs und Aufteilung dieses Fensters werden nicht gesichert"
        }
        Text::StartNeuerungenNichtVermerkt => {
            "es ließ sich nicht vermerken, dass die Neuerungen dieser Fassung gemeldet sind; die Meldung kommt beim nächsten Start wieder: {fehler}"
        }
        Text::StartSitzungsrechtNichtAngefordert => {
            "das Sitzungsrecht lässt sich nicht anfordern, die Sitzung wird nicht gesichert: {fehler}"
        }
        Text::StartLesezeichenNichtGeladen => {
            "die Lesezeichen ließen sich nicht laden, die Schreibsperre der Ablage ist nicht zu nehmen: {fehler}"
        }
        Text::LeisteUeberschriftVerbindungen => "Verbindungen",
        Text::LeisteSinnbildVerbindung => "Verbindung",
        Text::KontextVerbinden => "Verbinden…",
        Text::VerbindungGeheimnisseImKlartext => {
            "secrets.txt im Notizordner ist nicht verschlüsselt. Öffne sie einmal mit F4, damit \
             KRK sie verschlüsselt, und verbinde danach noch einmal."
        }
        Text::VerbindungGeheimnisseUnterAndererPin => {
            "secrets.txt im Notizordner liegt noch nicht unter der gemeinsamen PIN. Öffne sie \
             einmal mit F4 und verbinde danach noch einmal."
        }
        Text::VerbindungKeinEintrag => "In secrets.txt steht kein Eintrag „{name}“.",
        Text::VerbindungMehrdeutig => {
            "In secrets.txt heißen {zahl} Einträge „{name}“; verbunden wird erst, wenn der Name eindeutig ist."
        }
        Text::VerbindungLaeuftSchon => "Eine Verbindung wird schon hergestellt.",
        Text::EditorWartetAufTresorgang => {
            "An secrets.txt läuft gerade „Verbinden…“ oder eine Verbindung; erst warten, dann öffnen."
        }
        Text::VerbindungLaeuft => "Verbinde mit „{name}“ …",
        Text::VerbindungEingehaengt => "„{name}“ ist verbunden: {pfad}",
        Text::VerbindungSchonVerbunden => "„{name}“ ist schon verbunden.",
        Text::VerbindungUebergeben => "„{name}“ ist an das System übergeben.",
        Text::VerbindungUebergabeAbgewiesen => "Das System hat „{name}“ nicht angenommen.",
        Text::VerbindungAnmeldungAbgewiesen => "Die Anmeldung an „{name}“ wurde abgewiesen.",
        Text::VerbindungNichtErreichbar => "„{name}“ ist nicht erreichbar.",
        Text::VerbindungFehlercode => "„{name}“ ließ sich nicht verbinden (Fehler {code}).",
        Text::VerbindungUngueltigeUrl => "Aus der Adresse von „{name}“ entsteht keine gültige URL.",
        Text::VerbindungKeineAuswahl => "In der Leiste ist keine Verbindung gewählt.",
        Text::FernVerbindungAbgewiesen => "„{name}“ ließ sich nicht verbinden: {grund}",
        Text::FernRechnerschluesselUnbekannt => {
            "Der Schlüssel des Rechners {rechner} ist unbekannt; „{name}“ verbindet erst, wenn er in known_hosts steht."
        }
        Text::FernRechnerschluesselNichtGeholt => {
            "Der Schlüssel des Rechners {rechner} ist unbekannt und ließ sich nicht abrufen; „{name}“ verbindet nicht: {grund}"
        }
        Text::FernRechnerschluesselNichtEingetragen => {
            "Die Schlüssel für „{name}“ ließen sich nicht in {datei} eintragen: {grund}"
        }
        Text::RechnerschluesselFrage => "Unbekannter Rechner {rechner}, Port {port}",
        Text::RechnerschluesselErlaeuterung => {
            "„{name}“ verbindet mit einem Rechner, dessen Schlüssel ssh noch nicht kennt. Die Fingerabdrücke mit denen vergleichen, die der Betreiber des Rechners nennt:\n\n{abdruecke}\n\n„Annehmen“ trägt die Schlüssel in {datei} ein und verbindet. Return und Esc brechen ab, Cmd+Return nimmt an."
        }
        Text::RechnerschluesselAbdruck => "{typ}  {abdruck}",
        Text::RechnerschluesselAnnehmen => "Annehmen",
        Text::FernStartordnerFehlt => {
            "„{name}“ ist verbunden, aber {pfad} ist kein Ordner; gezeigt wird {heim}."
        }
        Text::AmFernenOrtNichtVerfuegbar => "Das geht an einem Ort auf einem Server nicht.",
        Text::ImArchivNichtVerfuegbar => "Das geht in einem Archiv nicht.",
        Text::InDatenbankNichtVerfuegbar => "Das geht in einer Datenbank nicht.",
        Text::ArchivAmFernenOrt => {
            "Ein Archiv auf einem Server lässt sich nicht betreten; erst herunterkopieren."
        }
        Text::ArchivImArchiv => {
            "Ein Archiv in einem Archiv lässt sich nicht betreten; erst herauskopieren."
        }
        Text::ArchivUngueltig => "{datei} ist kein lesbares Archiv im Format {format}: {grund}",
        Text::DatenbankUngueltig => "{datei} ist keine lesbare SQLite-Datenbank: {grund}",
        Text::ArchivKeineDatei => "Unter {datei} steht keine gewöhnliche Datei.",
        Text::ArchivZuGross => "{datei} führt mehr als {grenze} Einträge und wird nicht gezeigt.",
        Text::ArchivOrdnerFehlt => {
            "Den Ordner {ort} gibt es im Archiv nicht mehr; gezeigt wird {ziel}."
        }
        Text::ArchivDateiFehlt => "Das Archiv {datei} gibt es nicht mehr; gezeigt wird {ordner}.",
        Text::ArchivAlleinLesbar => "Dieses Archiv ist allein lesbar.",
        Text::DatenbankAlleinLesbar => "Diese Datenbank ist allein lesbar.",
        Text::FernVerbindungGetrennt => {
            "Die Verbindung „{name}“ ist getrennt; ein Klick auf die Verbindung verbindet neu."
        }
        Text::VerbindenErstSichern => {
            "secrets.txt hat im Editor ungesicherte Änderungen; erst sichern, dann verbinden."
        }
        Text::VerbindenPinNochNichtGesichert => {
            "secrets.txt ist im Editor mit einer neuen PIN offen und noch nie gesichert; erst sichern, dann verbinden."
        }
        Text::VerbindenEditorLaedt => {
            "secrets.txt wird im Editor noch geöffnet; erst warten, bis sie offen ist, dann verbinden."
        }
        Text::VerbindenAngelegt => "„{name}“ steht in secrets.txt und unter den Verbindungen.",
        Text::VerbindenOhneLesezeichen => "„{name}“ steht in secrets.txt; das Lesezeichen fehlt.",
        Text::VerbindungsmarkeKeineAuswahl => {
            "In der Tabelle ist kein Eintrag gewählt; das Lesezeichen entsteht für den gewählten."
        }
        Text::VerbindungsmarkeNameLeer => {
            "Der gewählte Eintrag hat keinen Namen; ein Lesezeichen findet seinen Eintrag allein über den Namen."
        }
        Text::VerbindungsmarkeOhneProtokoll => {
            "„{name}“ nennt kein Protokoll; ohne eines verbindet KRK nicht, und es entsteht kein Lesezeichen."
        }
        Text::VerbindungsmarkeProtokollUnbekannt => {
            "„{name}“ nennt das Protokoll „{protokoll}“, das KRK nicht kennt; es entsteht kein Lesezeichen. Bekannt sind: {bekannte}."
        }
        Text::VerbindungsmarkeMehrdeutig => {
            "In secrets.txt heißen {zahl} Einträge „{name}“; ein Klick fände keinen davon, und es entsteht kein Lesezeichen."
        }
        Text::VerbindungsmarkeSchonDa => {
            "Unter den Verbindungen steht schon ein Lesezeichen auf „{name}“."
        }
        Text::VerbindungsmarkeErstSichern => {
            "secrets.txt ist im Editor nicht gesichert; erst sichern, dann das Lesezeichen anlegen."
        }
        Text::VerbindungsmarkeEditorLaedt => {
            "secrets.txt wird im Editor noch geöffnet; erst warten, bis sie offen ist, dann das Lesezeichen anlegen."
        }
        Text::VerbindungsmarkeNurNotizordner => {
            "Verbindungen entstehen allein aus der secrets.txt im Notizordner; die Datei im Editor liegt in einem anderen Ordner."
        }
        Text::VerbindungsmarkeAngelegt => "Lesezeichen „{name}“ unter den Verbindungen angelegt.",
        Text::VerbindungAusEintragKeineAuswahl => {
            "In der Tabelle ist kein Eintrag gewählt; verbunden wird der gewählte."
        }
        Text::VerbindungAusEintragNameLeer => {
            "Der gewählte Eintrag hat keinen Namen; KRK findet ihn zum Verbinden allein über den Namen."
        }
        Text::VerbindungAusEintragOhneProtokoll => {
            "„{name}“ nennt kein Protokoll; ohne eines verbindet KRK nicht."
        }
        Text::VerbindungAusEintragProtokollUnbekannt => {
            "„{name}“ nennt das Protokoll „{protokoll}“, das KRK nicht kennt. Bekannt sind: {bekannte}."
        }
        Text::VerbindenNameVergeben => "In secrets.txt steht schon ein Eintrag „{name}“.",
        Text::VerbindenNichtEingetragen => {
            "„{name}“ ließ sich nicht in secrets.txt eintragen: {grund}"
        }
        Text::VerbindenFrage => "Neue Verbindung",
        Text::VerbindenHinweis => {
            "Die Felder gehen verschlüsselt in secrets.txt. In die Leiste kommt allein der Name."
        }
        Text::VerbindenFeldName => "Name:",
        Text::VerbindenFeldProtokoll => "Protokoll:",
        Text::VerbindenFeldAdresse => "Adresse:",
        Text::VerbindenFeldKonto => "Konto:",
        Text::VerbindenFeldPasswort => "Passwort:",
        Text::VerbindenFeldNotizen => "Notizen:",
        Text::VerbindenNameLeer => "Der Name ist leer.",
        Text::VerbindenKeineUrl => {
            "Aus Protokoll und Adresse entsteht keine gültige URL, etwa wegen eines Leerzeichens im Rechnernamen."
        }
    }
}

/// Einzahl und Mehrzahl zu einem deutschen Zahlwort.
pub(in super::super) const fn zahlwort(schluessel: Zahlwort) -> (&'static str, &'static str) {
    match schluessel {
        Zahlwort::Byte => ("{n} Byte", "{n} Bytes"),
        Zahlwort::NeuerungenEintraegeIn => ("{n} Eintrag in {datei}", "{n} Einträge in {datei}"),
        Zahlwort::MarkeGeaendert => ("{n} geändert", "{n} geändert"),
        Zahlwort::MarkeVorgemerkt => ("{n} vorgemerkt", "{n} vorgemerkt"),
        Zahlwort::MarkeNeu => ("{n} neu", "{n} neu"),
        Zahlwort::MarkeKonflikt => ("{n} in Konflikt", "{n} in Konflikt"),
        Zahlwort::MarkeUmbenannt => ("{n} umbenannt", "{n} umbenannt"),
        Zahlwort::MarkeUnbekannt => ("{n} unbekannt", "{n} unbekannt"),
        Zahlwort::StatuszeileDateienZuGross => (", eine Datei zu groß", ", {n} Dateien zu groß"),
        Zahlwort::StatuszeileDateienNurInDerCloud => (
            ", eine Datei nur in der Cloud",
            ", {n} Dateien nur in der Cloud",
        ),
        Zahlwort::StatuszeileMarkierungenAusgeblendet => (
            ", eine Markierung ausgeblendet",
            ", {n} Markierungen ausgeblendet",
        ),
        Zahlwort::BildfolgeGrenzeFotos => ("nach {n} Foto", "nach {n} Fotos"),
        Zahlwort::BildfolgeGrenzeOrdner => ("nach {n} Ordner", "nach {n} Ordnern"),
        Zahlwort::BildfolgeGrenzeEintraege => (
            "an {n} Eintrag eines Ordners",
            "an {n} Einträgen eines Ordners",
        ),
        Zahlwort::Eintraege => ("ein Eintrag", "{n} Einträge"),
        Zahlwort::AusgewaehltePositionen => {
            ("eine ausgewählte Position", "{n} ausgewählte Positionen")
        }
        Zahlwort::Ordner => ("ein Ordner", "{n} Ordner"),
        Zahlwort::VorgangUebersprungen => {
            (", ein Eintrag übersprungen", ", {n} Einträge übersprungen")
        }
        Zahlwort::VorgangAusgelassen => (
            ", ein Eintrag als Ziel dieses Laufs ausgelassen",
            ", {n} Einträge als Ziel dieses Laufs ausgelassen",
        ),
        Zahlwort::UebersprungenFrage => (
            "Ein Eintrag wurde übersprungen",
            "{n} Einträge wurden übersprungen",
        ),
        Zahlwort::EinfuegenDateiverweise => (
            "nicht eingefügt: die Zwischenablage trägt {n} Dateiverweis",
            "nicht eingefügt: die Zwischenablage trägt {n} Dateiverweise",
        ),
        Zahlwort::LoeschfrageEintraege => (
            "Diesen Eintrag {grund}in den Papierkorb räumen?",
            "Diese {n} Einträge {grund}in den Papierkorb räumen?",
        ),
        Zahlwort::LoeschfrageEndgueltig => (
            "Diesen Eintrag {grund}endgültig löschen?",
            "Diese {n} Einträge {grund}endgültig löschen?",
        ),
        Zahlwort::StartMeldungen => (
            "Beim Start gab es eine Meldung",
            "Beim Start gab es {n} Meldungen",
        ),
        Zahlwort::StapelFrage => (
            "Einen Eintrag umbenennen",
            "{n} Einträge im Stapel umbenennen",
        ),
        Zahlwort::StapelEintraege => ("{n} Eintrag", "{n} Einträge"),
        Zahlwort::StapelWerdenUmbenannt => ("{n} wird umbenannt", "{n} werden umbenannt"),
        Zahlwort::StapelBleibenStehen => ("{n} bleibt stehen", "{n} bleiben stehen"),
        Zahlwort::EditorTrefferErsetzt => ("ein Treffer ersetzt", "{n} Treffer ersetzt"),
        Zahlwort::EditorZeilenHinterDerLetzten => (
            "die Datei hat {n} Zeile; die Schreibmarke steht am Dateiende",
            "die Datei hat {n} Zeilen; die Schreibmarke steht am Dateiende",
        ),
        Zahlwort::QuicknoteKopiert => (
            "Die Quicknote ist in der Zwischenablage: {n} Zeichen.",
            "Die Quicknote ist in der Zwischenablage: {n} Zeichen.",
        ),
        Zahlwort::ProtokolltextKopiert => (
            "Das Protokoll ist in der Zwischenablage: {n} Zeichen.",
            "Das Protokoll ist in der Zwischenablage: {n} Zeichen.",
        ),
        Zahlwort::BildfolgeVorbereitet => (
            "Die Bildfolge wird vorbereitet: {n} Foto.",
            "Die Bildfolge wird vorbereitet: {n} Fotos.",
        ),
        Zahlwort::AuswurfDateifensterUndVerdeckteTabs => (
            "{name} wurde ausgeworfen; das Dateifenster und ein verdeckter Tab zeigen jetzt {ziel}",
            "{name} wurde ausgeworfen; das Dateifenster und {n} verdeckte Tabs zeigen jetzt {ziel}",
        ),
        Zahlwort::AuswurfVerdeckteTabs => (
            "{name} wurde ausgeworfen; ein verdeckter Tab zeigt jetzt {ziel}",
            "{name} wurde ausgeworfen; {n} verdeckte Tabs zeigen jetzt {ziel}",
        ),
        Zahlwort::GekuerztWeitere => ("… und {n} weitere", "… und {n} weitere"),
        Zahlwort::FernNamenUebersprungen => (
            "Ein Name ist übersprungen: er ist kein UTF-8 oder kein gültiger Dateiname.",
            "{n} Namen sind übersprungen: sie sind kein UTF-8 oder keine gültigen Dateinamen.",
        ),
        Zahlwort::ArchivNamenAusgelassen => (
            "Ein Name im Archiv ist ausgelassen: er ist unsicher oder doppelt.",
            "{n} Namen im Archiv sind ausgelassen: sie sind unsicher oder doppelt.",
        ),
        Zahlwort::TrenntextZeilen => ("eine Zeile", "{n} Zeilen"),
        Zahlwort::TrenntextSpalten => ("eine Spalte", "{n} Spalten"),
        Zahlwort::TrenntextZeilenEingefuegt => (
            "eine Zeile eingefügt; cmd+z nimmt sie zurück",
            "{n} Zeilen eingefügt; cmd+z nimmt sie zurück",
        ),
        Zahlwort::TrenntextSpaltenGeloescht => (
            "eine Spalte gelöscht; cmd+z holt sie zurück",
            "{n} Spalten gelöscht; cmd+z holt sie zurück",
        ),
        Zahlwort::SqliteBlob => ("[BLOB, {n} Byte]", "[BLOB, {n} Bytes]"),
        Zahlwort::SqliteZeilen => ("{n} Zeile", "{n} Zeilen"),
        Zahlwort::SqliteZeilenVon => ("{gezeigt} von einer Zeile", "{gezeigt} von {n} Zeilen"),
        Zahlwort::PinDateienUmgestellt => (
            "die neue PIN gilt, und eine secrets.txt liegt darunter",
            "die neue PIN gilt, und {n} Geheimnisdateien liegen darunter",
        ),
        Zahlwort::PinDateienNichtUmgestellt => (
            "Eine Geheimnisdatei liegt nicht unter der neuen PIN",
            "{n} Geheimnisdateien liegen nicht unter der neuen PIN",
        ),
    }
}

/// Der deutsche Name eines Kommandos: der Eintrag des Hauptmenues, der
/// Belegungsansicht und jeder Konfliktmeldung.
pub(in super::super) const fn kommandoname(schluessel: Kommando) -> &'static str {
    match schluessel {
        Kommando::AuswahlHoch => "Auswahl einen Eintrag nach oben",
        Kommando::AuswahlRunter => "Auswahl einen Eintrag nach unten",
        Kommando::SeiteHoch => "Auswahl eine Bildschirmseite nach oben",
        Kommando::SeiteRunter => "Auswahl eine Bildschirmseite nach unten",
        Kommando::Listenanfang => "An den Anfang der Liste",
        Kommando::Listenende => "An das Ende der Liste",
        Kommando::Oeffnen => "In den ausgewählten Ordner einsteigen",
        Kommando::OrdnerAufwaerts => "In den übergeordneten Ordner",
        Kommando::OrtZurueck => "Zum vorigen Ort des Tabs",
        Kommando::OrtVor => "Zum nächsten Ort des Tabs",
        Kommando::OrdnerDerDatei => "Ordner der angezeigten Datei zeigen",
        Kommando::OrdnerAngleichen => "Anderes Dateifenster auf diesen Ordner stellen",
        Kommando::Pfadeingabe => "Pfad eingeben und dorthin springen",
        Kommando::MarkierungUmschalten => "Eintrag markieren und zum nächsten rücken",
        Kommando::AlleMarkieren => "Alle Einträge markieren",
        Kommando::MarkierungAufheben => "Jede Markierung aufheben",
        Kommando::MarkierungUmkehren => "Markierung umkehren",
        Kommando::SortierungName => "Nach Name sortieren",
        Kommando::SortierungGroesse => "Nach Größe sortieren",
        Kommando::SortierungDatum => "Nach Änderungsdatum sortieren",
        Kommando::SortierungTyp => "Nach Typ sortieren",
        Kommando::SortierrichtungUmkehren => "Sortierrichtung umkehren",
        Kommando::VersteckteUmschalten => "Versteckte Dateien ein- und ausblenden",
        Kommando::SpalteGroesseUmschalten => "Spalte Größe ein- und ausblenden",
        Kommando::SpalteDatumUmschalten => "Spalte Änderungsdatum ein- und ausblenden",
        Kommando::SpalteTypUmschalten => "Spalte Typ ein- und ausblenden",
        Kommando::TiefeSucheUmschalten => "Tiefe Suche ein- und ausschalten",
        Kommando::InhaltssucheUmschalten => "Inhaltssuche ein- und ausschalten",
        Kommando::ZwischenablageSpringen => "Zum Inhalt der Zwischenablage springen",
        Kommando::ZwischenablageAnsehen => "Zwischenablage ansehen",
        Kommando::TabNeu => "Neuen Tab öffnen",
        Kommando::TabSchliessen => "Aktiven Tab schließen",
        Kommando::TabNaechster => "Zum nächsten Tab",
        Kommando::TabVoriger => "Zum vorigen Tab",
        Kommando::FensterWechseln => "Aktives Dateifenster wechseln",
        Kommando::LeisteUmschalten => "Lesezeichen- und Geräteleiste ein- und ausblenden",
        Kommando::ErstesFensterUmschalten => "Linkes Dateifenster ein- und ausblenden",
        Kommando::ZweitesFensterUmschalten => "Zweites Dateifenster ein- und ausblenden",
        Kommando::VorschauUmschalten => "Vorschau anzeigen und ausblenden",
        Kommando::FensterEinblenden => "Fenster einblenden",
        Kommando::FensterSchliessen => "Fenster schließen",
        Kommando::BereichVerbreitern => "Aktiven Bereich verbreitern",
        Kommando::BereichVerschmaelern => "Aktiven Bereich verschmälern",
        Kommando::Kopieren => "In das andere Fenster kopieren",
        Kommando::Verschieben => "In das andere Fenster verschieben",
        Kommando::InPapierkorb => "In den Papierkorb räumen",
        Kommando::Abbrechen => "Laufende Operation abbrechen",
        Kommando::OrdnerAnlegen => "Ordner anlegen",
        Kommando::DateiAnlegen => "Leere Datei anlegen",
        Kommando::UmbenennenStapel => "Im Stapel umbenennen",
        Kommando::Umbenennen => "Umbenennen",
        Kommando::TerminalOeffnen => "Ordner im Terminal öffnen",
        Kommando::ImTerminalBearbeiten => "Im Terminal bearbeiten",
        Kommando::OrdnerpfadKopieren => "Pfad des angezeigten Ordners kopieren",
        Kommando::EintragspfadKopieren => "Pfad des Eintrags kopieren",
        Kommando::MitStandardprogrammOeffnen => "Mit dem Standardprogramm öffnen",
        Kommando::Teilen => "Teilen",
        Kommando::LesezeichenAnlegen => "Lesezeichen anlegen",
        Kommando::LesezeichenUmbenennen => "Lesezeichen umbenennen",
        Kommando::LesezeichenLoeschen => "Lesezeichen löschen",
        Kommando::LesezeichenHoch => "Lesezeichen nach oben verschieben",
        Kommando::LesezeichenRunter => "Lesezeichen nach unten verschieben",
        Kommando::VerbindungHerstellen => "Verbindung herstellen",
        Kommando::VerbindungAusEintrag => "Verbindung aus secrets.txt herstellen",
        Kommando::FokusLeiste => "Fokus in die Lesezeichen- und Geräteleiste",
        Kommando::FokusDateifenster => "Fokus zurück in das Dateifenster",
        Kommando::FokusVorschau => "Fokus in das Vorschaufenster",
        Kommando::Bearbeiten => "Bearbeiten",
        Kommando::EditorRundweg => "In den Editor und zurück",
        Kommando::FokusEditor => "Fokus in den Editor",
        Kommando::EditorSchliessen => "Editor schließen",
        Kommando::EditorUmschalten => "Editor ein- und ausblenden",
        Kommando::EditorAnsichtUmschalten => "Zwischen Roh- und Formatansicht wechseln",
        Kommando::EditorSichern => "Sichern",
        Kommando::EditorZeileSpringen => "Zu Zeile springen",
        Kommando::EditorSuchen => "Im Text suchen",
        Kommando::EditorWeitersuchen => "Weitersuchen",
        Kommando::EditorRueckwaertsSuchen => "Rückwärts weitersuchen",
        Kommando::EditorErsetzen => "Ersetzen",
        Kommando::EditorAlleErsetzen => "Alle ersetzen",
        Kommando::QuicknoteUmschalten => "Quicknote öffnen und schließen",
        Kommando::QuicknoteKopieren => "Quicknote kopieren und schließen",
        Kommando::QuicknoteLeeren => "Quicknote leeren",
        Kommando::QuicknoteSinglestrip => "Quicknote: Befehl auf eine Zeile bringen (Singlestrip)",
        Kommando::QuicknoteFormat => "Quicknote: Fließtext formatieren (Format)",
        Kommando::EintragHinzufuegen => "Eintrag hinzufügen",
        Kommando::EintragBearbeiten => "Eintrag bearbeiten",
        Kommando::EintragHoch => "Eintrag nach oben",
        Kommando::EintragRunter => "Eintrag nach unten",
        Kommando::EintragLoeschen => "Eintrag löschen",
        Kommando::TrenntextZeileEinfuegen => "Zeile darüber einfügen",
        Kommando::TrenntextSpalteEinfuegen => "Spalte links einfügen",
        Kommando::TrenntextSpalteAnhaengen => "Spalte anhängen",
        Kommando::TrenntextSpalteLoeschen => "Spalten löschen",
        Kommando::TrenntextTrennzeichenWechseln => "Trennzeichen wechseln",
        Kommando::AufgabeAbhaken => "Aufgabe abhaken oder öffnen",
        Kommando::PinAendern => "PIN ändern",
        Kommando::BelegungAnsehen => "Tastaturbelegung anzeigen",
        Kommando::BelegungsdateiAnsehen => "Tastaturdefinition öffnen",
        Kommando::Beenden => "KRK beenden",
        Kommando::WeitereInstanz => "Weitere Instanz starten",
        Kommando::Notizordner => "Notizordner öffnen",
        Kommando::ProtokollAnlegen => "Protokoll anlegen",
        Kommando::OrtWaehlen => "Ort wählen…",
        Kommando::VorschauVergroessern => "Vorschau vergrößern",
        Kommando::VorschauVerkleinern => "Vorschau verkleinern",
        Kommando::VorschauAusgangsgroesse => "Vorschau in Ausgangsgröße",
        Kommando::GitBereichUmschalten => "Git-Bereich ein- und ausblenden",
        Kommando::FokusGit => "Fokus in den Git-Bereich",
        Kommando::SpalteMarkeUmschalten => "Spalte Marke ein- und ausblenden",
        Kommando::NeuerungenZeigen => "Neuerungen anzeigen",
        Kommando::Werkseinstellungen => "Auf Werkseinstellungen zurücksetzen…",
        Kommando::BildVor => "Nächstes Bild",
        Kommando::BildZurueck => "Voriges Bild",
        Kommando::ZumBild => "Zum angezeigten Bild springen",
    }
}

/// Der deutsche Name einer vom Hauptmenue zugestellten Funktion.
pub(in super::super) const fn zugestellt_name(schluessel: Zugestellt) -> &'static str {
    match schluessel {
        Zugestellt::FilterEinfuegen => "In den Filter einfügen",
        Zugestellt::TextAusschneiden => "Ausschneiden",
        Zugestellt::TextKopieren => "Kopieren",
        Zugestellt::TextEinfuegen => "Einfügen",
        Zugestellt::TextAllesAuswaehlen => "Alles auswählen",
        Zugestellt::TextRueckgaengig => "Rückgängig",
        Zugestellt::TextWiederholen => "Wiederholen",
    }
}
