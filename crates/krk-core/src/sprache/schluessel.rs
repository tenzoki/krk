//! Die Schluessel der Sprachtabelle: [`Text`] fuer feste Texte und Saetze mit
//! Platzhaltern, [`Zahlwort`] fuer Mengenangaben mit Einzahl und Mehrzahl.
//!
//! **Ein Schluessel heisst nach der Flaeche und der Sache**, ASCII und ohne
//! Umschrift-Zweideutigkeit: `WirkungsbereichDateifenster`,
//! `AbweisungUmbruchImAufgabentext`, `EinheitKilobyte`. Ein Text, der heute an zwei
//! Stellen gleich steht, bekommt einen Schluessel und nicht zwei; so traegt
//! `NameLeer` den Grund fuer einen leeren Dateinamen und fuer einen leeren
//! Lesezeichennamen.
//!
//! Jede Aufzaehlung fuehrt daneben `ALLE`, und die Probe
//! `jede_alle_liste_fuehrt_genau_die_varianten_ihrer_aufzaehlung` in
//! `crates/krk-core/tests/baum.rs` haelt die Liste gegen die Aufzaehlung; die
//! Proben in `crates/krk-core/tests/sprache.rs` laufen ueber `ALLE` und
//! halten je Sprache und Schluessel, was der Uebersetzer nicht haelt.
//!
//! Die Eintraege stehen in `tabelle/de.rs`, `tabelle/fr.rs` und
//! `tabelle/en.rs`; der Modulkopf von [`super`] traegt die Regel.

/// Ein fester Text oder ein Satz mit benannten Platzhaltern.
///
/// Die Doc-Zeile je Wert nennt die Stelle, die ihn zeigt, und nicht den
/// Wortlaut: der steht in der Tabelle, einmal je Sprache.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Text {
    /// `Wirkungsbereich::Dateifenster` in der Markdown-Ausgabe der Belegung.
    WirkungsbereichDateifenster,
    /// `Wirkungsbereich::Leiste`.
    WirkungsbereichLeiste,
    /// `Wirkungsbereich::Dateibereiche`.
    WirkungsbereichDateibereiche,
    /// `Wirkungsbereich::Editor`.
    WirkungsbereichEditor,
    /// `Wirkungsbereich::Editortext`.
    WirkungsbereichEditortext,
    /// `Wirkungsbereich::Eintraege`.
    WirkungsbereichEintraege,
    /// `Wirkungsbereich::Eintragsdatei`.
    WirkungsbereichEintragsdatei,
    /// `Wirkungsbereich::Aufgaben`.
    WirkungsbereichAufgaben,
    /// `Wirkungsbereich::Geheimnisse`.
    WirkungsbereichGeheimnisse,
    /// `Wirkungsbereich::Geheimnistabelle`.
    WirkungsbereichGeheimnistabelle,
    /// `Wirkungsbereich::Quicknote`.
    WirkungsbereichQuicknote,
    /// `Wirkungsbereich::Notiztext`.
    WirkungsbereichNotiztext,
    /// `Wirkungsbereich::Tabbereich`.
    WirkungsbereichTabbereich,
    /// `Wirkungsbereich::Navigator`.
    WirkungsbereichNavigator,
    /// `Wirkungsbereich::Vorschau`.
    WirkungsbereichVorschau,
    /// `Wirkungsbereich::Bildfolge`.
    WirkungsbereichBildfolge,
    /// `Wirkungsbereich::Trenntext`.
    WirkungsbereichTrenntext,
    /// `Wirkungsbereich::Csv`.
    WirkungsbereichCsv,
    /// `Wirkungsbereich::Ueberall`.
    WirkungsbereichUeberall,
    /// `Ortsmangel::Absolut`: der Satzteil in der Statuszeile zu einer
    /// Ortsangabe in `readers.toml`.
    OrtsmangelAbsolut,
    /// `Ortsmangel::LeeresStueck`.
    OrtsmangelLeeresStueck,
    /// `Ortsmangel::Punktstueck`.
    OrtsmangelPunktstueck,
    /// `Ortsmangel::MehrerePlatzhalter`.
    OrtsmangelMehrerePlatzhalter,
    /// `Namensfehler::Leer` und `Namenshinweis::Leer`: der Grund, aus dem ein
    /// Name nicht vergeben wird.
    NameLeer,
    /// `Namensfehler::Schraegstrich`.
    NameMitSchraegstrich,
    /// `Namensfehler::Nullbyte`.
    NameMitNullbyte,
    /// `Namensfehler::Punktname`.
    NamePunktname,
    /// `Kollision::Bestehender` in der Spalte der Vorschau beim
    /// Stapelumbenennen.
    KollisionBestehender,
    /// `Kollision::Doppelt`.
    KollisionDoppelt,
    /// `ablage::Grund::NichtLesbar`: der Satzteil in der Meldung zu einer
    /// ersetzten Ablagedatei.
    AblagegrundNichtLesbar,
    /// `ablage::Grund::Beschaedigt`.
    AblagegrundBeschaedigt,
    /// `ablage::Grund::NichtAnlegbar`.
    AblagegrundNichtAnlegbar,
    /// `Ersatz::Auslieferungszustand`: was an die Stelle der ersetzten
    /// Ablagedatei tritt.
    ErsatzAuslieferungszustand,
    /// `Ersatz::Nichts`.
    ErsatzNichts,
    /// `Pinfehler::KeineVierZiffern` im Blatt der PIN-Abfrage.
    PinKeineVierZiffern,
    /// `Abweisung::UmbruchImAufgabentext` in der Statuszeile des Editors.
    AbweisungUmbruchImAufgabentext,
    /// `Abweisung::UmbruchImGeheimnisfeld`.
    AbweisungUmbruchImGeheimnisfeld,
    /// `Abweisung::KopfzeileInGeheimnisnotizen`.
    AbweisungKopfzeileInGeheimnisnotizen,
    /// `Zielfehler::UnbekanntesProtokoll` in der Statuszeile und im Blatt
    /// „Verbinden“; Platzhalter `{protokoll}` und `{bekannte}`.
    VerbindungProtokollUnbekannt,
    /// `Zielfehler::LeereAdresse`.
    VerbindungAdresseLeer,
    /// `Zielfehler::SchemaInDerAdresse`.
    VerbindungAdresseMitSchema,
    /// `Adressfehler::RechnerLeer`: vor Port oder Pfad einer sftp-Adresse
    /// steht kein Rechner.
    FernRechnerLeer,
    /// `Adressfehler::RechnerUngueltig`; Platzhalter `{rechner}`.
    FernRechnerUngueltig,
    /// `Adressfehler::PortUngueltig`; Platzhalter `{port}`.
    FernPortUngueltig,
    /// Die erste Zaehlzeile des Default-Profils in der Vorschau.
    ZaehlzeileDateien,
    /// Die zweite Zaehlzeile des Default-Profils.
    ZaehlzeileOrdner,
    /// Die dritte Zaehlzeile des Default-Profils.
    ZaehlzeileVerknuepfungen,
    /// Die Einheit hinter einer Datenmenge ab 1.000 Bytes.
    EinheitKilobyte,
    /// Die Einheit ab 1.000.000 Bytes.
    EinheitMegabyte,
    /// Die Einheit ab 1.000.000.000 Bytes.
    EinheitGigabyte,
    /// Die Einheit ab 1.000.000.000.000 Bytes.
    EinheitTerabyte,
    /// `operation::grund` bei `PermissionDenied`: der Grund in der
    /// Abschlussliste eines Vorgangs.
    VorgangKeineRechte,
    /// `operation::grund` bei `NotFound`.
    VorgangGibtEsNichtMehr,
    /// `operation::grund` bei `AlreadyExists`, und die Antwort
    /// „ueberspringen“ auf eine Konfliktfrage in jedem der drei Zielklaerer.
    VorgangAmZielStehtEintrag,
    /// `operation::grund` bei `StorageFull`.
    VorgangKeinPlatzAufDemDatentraeger,
    /// `operation::starten`, wenn kein Arbeitsfaden zu bekommen ist; `{grund}`
    /// ist der Systemtext.
    VorgangKeinArbeitsfaden,
    /// `einen_abarbeiten`: ein Eintrag des Stapel-Umbenennens oder des
    /// Duplizierens ohne neuen Namen.
    VorgangNeuerNameFehlt,
    /// `einen_abarbeiten`: ein Archiv ohne Zielordner.
    VorgangZielordnerFehlt,
    /// `einen_abarbeiten`: der Zweig fuer das Packen, den die Schleife nicht
    /// erreicht.
    VorgangPackenNichtQuelleFuerQuelle,
    /// `zielpfad` und `quellen_packen`: ein Pfad ohne letzten Namensteil.
    VorgangPfadBenenntKeinenEintrag,
    /// `zielpfad`: die erste der zwei Naemlichkeitsfragen.
    VorgangQuelleUndZielDerselbeEintrag,
    /// `zielpfad`: die zweite der zwei Naemlichkeitsfragen.
    VorgangZielLiegtInDerQuelle,
    /// `ziel_klaeren`: das Wegraeumen vor dem Ueberschreiben ist gescheitert;
    /// `{grund}`.
    VorgangZielNichtErsetzt,
    /// Die halbe Datei oder das halbe Archiv nach einem Abbruch; `{grund}`.
    VorgangNachAbbruchNichtWeggeraeumt,
    /// `kopieren::ordner`: Rechte und Datum des Ordners; `{grund}`.
    VorgangOrdnerangabenNichtKopiert,
    /// `verschieben::verschmelzen`: der leere Quellordner blieb; `{grund}`.
    VorgangOrdnerSelbstBlieb,
    /// `verschieben::ueber_datentraeger`: ein Kind ist nicht angekommen.
    VorgangNichtVollstaendigKopiert,
    /// `verschieben::ueber_datentraeger`: die Quelle liess sich nach der Kopie
    /// nicht entfernen; `{grund}`.
    VorgangKopiertAberInQuelleGeblieben,
    /// `operation::fern`, Verschieben in ein Archiv: eine lokale Quelle hat
    /// sich seit dem Zusammenstellen geaendert und bleibt stehen.
    VorgangQuelleSeitDemLesenVeraendert,
    /// `operation::fern`, Ueberschreiben: der Ersatz ist nicht vollstaendig
    /// angekommen, und das Ziel bleibt, wie es war.
    VorgangErsatzUnvollstaendig,
    /// `operation::fern`, Ueberschreiben: das Ziel liegt beiseite, der Ersatz
    /// liess sich nicht auf seinen Namen umbenennen und das Ziel nicht
    /// zurueckholen; `{alt}` (das Ziel), `{name}` (der Ersatz), `{grund}`.
    VorgangErsatzUnterZwischennamen,
    /// `operation::fern`, Ueberschreiben beim Verschieben: das Ziel blieb, und
    /// die Quelle liess sich nicht von ihrem Zwischennamen zurueckholen;
    /// `{name}`, `{grund}`.
    VorgangQuelleUnterZwischennamen,
    /// `operation::fern`, Ueberschreiben: der Ersatz steht am Ziel, und vom
    /// beiseitegelegten alten Ziel liess sich nicht alles entfernen; `{name}`
    /// (der Zwischenname des alten Ziels), `{grund}`.
    VorgangAltesZielBlieb,
    /// `operation::fern`, Ueberschreiben: ein Ersatz, der nicht an die Stelle
    /// des Ziels kommt, liess sich nicht wegraeumen; `{grund}`.
    VorgangErsatzNichtWeggeraeumt,
    /// `operation::fern`: die halbe Datei eines gescheiterten oder
    /// abgebrochenen Kopierens liess sich nicht wegraeumen; `{grund}`.
    VorgangHalbeDateiNichtWeggeraeumt,
    /// `operation::fern`, Ueberschreiben: mit dem Ziel lag auch die Quelle
    /// beiseite, sie ist also das Ziel selbst, ueber einen zweiten Weg, oder
    /// liegt in ihm; das Ziel bleibt.
    VorgangQuelleIstTeilDesZiels,
    /// `operation::fern`, Ueberschreiben beim Verschieben ueber eine Grenze: die
    /// lokale Seite liegt auf einem Netzlaufwerk, und ersetzt wird nicht.
    VorgangNetzlaufwerkNichtErsetzt,
    /// `operation::fern`, Ueberschreiben: das `RENAME`, das das Ziel beiseitelegen
    /// sollte, blieb ohne Antwort; `{alt}` (der Zwischenname), `{grund}`.
    VorgangZielVielleichtBeiseite,
    /// `operation::fern`, Ueberschreiben beim Verschieben auf demselben Server: ein
    /// `RENAME` der Quelle blieb ohne Antwort; `{name}` (der Zwischenname),
    /// `{grund}`.
    VorgangQuelleVielleichtUnterZwischennamen,
    /// `OhnePapierkorb`: der Papierkorb, den es nicht gibt.
    VorgangKeinPapierkorb,
    /// Duplizieren und Packen: die Quelle ist Ordner, Verknuepfung, Roehre,
    /// Socket oder Geraetedatei.
    VorgangKeineGewoehnlicheDatei,
    /// `operation::fern`: der Inhalt einer Datei ist angekommen, Rechte und
    /// Datum nicht; `{grund}`.
    VorgangDateiangabenNichtKopiert,
    /// `operation::fern`: das Gespraech mit dem Server ist getrennt.
    VorgangFernGetrennt,
    /// `operation::fern`: der Server legt keine Verknuepfung an.
    VorgangFernKeineVerknuepfung,
    /// `operation::fern`: ein ferner Ordner liefert mehr Namen, als ein
    /// Vorgang annimmt; `{zahl}` ist die Grenze.
    VorgangFernOrdnerZuVieleNamen,
    /// `operation::fern`: ein Name oder Verweis ist kein UTF-8 und laesst sich
    /// auf dem Server nicht anlegen.
    VorgangFernNameOhneUtf8,
    /// Packen und Entpacken: das Ziel liess sich vor dem Ueberschreiben nicht
    /// in den Papierkorb raeumen; `{grund}`.
    VorgangZielNichtInPapierkorb,
    /// `entpacken`: ein Archiveintrag `{name}`, dessen Name ueber `..`
    /// hinausfuehrt.
    EntpackenEintragFuehrtHeraus,
    /// `entpacken`: ein Archiveintrag `{name}` mit dem Grund `{grund}` aus
    /// `kette_anlegen`.
    EntpackenEintragMitGrund,
    /// `entpacken`: am Ziel von `{name}` steht eine Verknuepfung.
    EntpackenAmZielStehtVerknuepfung,
    /// `entpacken::kette_anlegen`: eine Komponente, die kein blosser Name ist.
    EntpackenWegMitUnzulaessigemBestandteil,
    /// `entpacken::kette_anlegen`: eine Verknuepfung auf dem Weg.
    EntpackenWegDurchVerknuepfung,
    /// `entpacken::kette_anlegen`: eine Datei, wo ein Ordner stehen muesste.
    EntpackenDateiStattOrdnerAufDemWeg,
    /// `entpacken::verknuepfung_ablegen`: der Inhalt ist kein UTF-8.
    EntpackenVerweiszielKeinText,
    /// `zippen::lauf`: `finish` ist gescheitert; `{fehler}` ist der Text der
    /// Kiste.
    PackenArchivUnfertig,
    /// `zippen`: `start_file`, `add_directory` oder `add_symlink` ist
    /// gescheitert; `{fehler}`.
    PackenKeinPlatzImArchiv,
    /// `zippen::datei_packen`: `abort_file` ist gescheitert; `{fehler}`.
    PackenHalberEintragImArchiv,
    /// `zippen::datei_packen`: `write_all` ist gescheitert; `{fehler}`.
    PackenNichtInsArchivGeschrieben,
    /// `archiv::umbau`: die Zeile fuer das Archiv nach einem gescheiterten
    /// Umbau; `{grund}`.
    ArchivUnveraendert,
    /// `archiv::umbau`: die Zeile fuer das Archiv nach einem Abbruch.
    ArchivUnveraendertNachAbbruch,
    /// `archiv::umbau`: das Archiv hat sich waehrend des Umbaus geaendert.
    ArchivVonAussenVeraendert,
    /// `archiv::umbau`: ein Archiv mit verschluesseltem Eintrag.
    ArchivVerschluesseltNurLesbar,
    /// `archiv::umbau`: ein Archiv mit einem Eintrag, den ein anderer
    /// verdeckt, etwa zwei gleichen Namens.
    ArchivVerdecktNurLesbar,
    /// `archiv::umbau`: ein Format, das allein lesbar ist (gz).
    ArchivNurLesbar,
    /// Wie `ArchivNurLesbar`, fuer eine SQLite-Datenbank
    /// (`Archivformat::nur_lesbar_text`).
    DatenbankNurLesbar,
    /// `archiv::sqlite`: eine Datei mit der Endung einer Datenbank, die keine
    /// SQLite-Datenbank ist; der Grund in `DatenbankUngueltig`.
    SqliteKeineDatenbank,
    /// `archiv::sqlite`: ein anderes Programm haelt die Sperre der Datenbank
    /// ueber die Wartezeit hinaus (`Verzeichnisfehler::Belegt`).
    DatenbankWirdGeschrieben,
    /// `archiv::sqlite`: eine Zelle mit `NULL` in der TSV einer Tabelle, die
    /// Vorschau und Ausfuhr teilen (Entscheid
    /// `261023-1507-wie-stehen-null-und-blob-in-der-tsv-einer-sqlite-tabelle.md`).
    /// Der Wortlaut ist das Schluesselwort von SQL und steht in jeder Sprache
    /// gleich; er steht in der Tabelle, weil ein Mensch ihn in der Vorschau
    /// liest.
    SqliteNull,
    /// `archiv::umbau`: die Archivdatei ist schreibgeschuetzt.
    ArchivSchreibgeschuetzt,
    /// `archiv::umbau::abschluss_nach_ersetzen`: ein Abbruch kam erst, nachdem
    /// das Archiv ersetzt war.
    ArchivAbbruchNachDemErsetzen,
    /// `archiv::umbau`: ein Zip mit Daten vor dem ersten Eintrag oder ueber
    /// mehrere Teile.
    ArchivZipUngewoehnlicheForm,
    /// `archiv::umbau`: ein tar mit einer GNU-Datei mit Luecken.
    ArchivTarMitLuecken,
    /// `archiv::umbau`: ein tar, dessen PAX-Kopf eine andere Groesse nennt.
    ArchivTarGroesseAusPax,
    /// `archiv::umbau`: ein tar mit einem harten Verweis.
    ArchivTarHarteVerweise,
    /// `archiv::umbau`: die Quelle eines neuen Eintrags hat beim Lesen ihre
    /// Groesse geaendert.
    ArchivQuelleVeraendert,
    /// `archiv::umbau`: das Archiv fuehrt zu viele Eintraege; `{grenze}`.
    ArchivUmbauZuGross,
    /// `archiv::lesen`: ein verschluesselter Eintrag kommt beim
    /// Herauskopieren nicht heraus.
    ArchivEintragVerschluesselt,
    /// `archiv::lesen`: ein Eintrag, dessen Verfahren KRK nicht entpackt;
    /// `{verfahren}`.
    ArchivVerfahrenUnbekannt,
    /// `archiv::lesen`: ein harter Verweis im tar kommt nicht heraus.
    ArchivHarterVerweis,
    /// `archiv::lesen`: die Archivdatei ist nicht mehr die, aus der ihr
    /// Inhaltsverzeichnis gelesen ist.
    ArchivBeimLesenVeraendert,
    /// `archiv::lesen`: der Eintrag steht nicht an der Fundstelle, die das
    /// Inhaltsverzeichnis nennt.
    ArchivEintragFehlt,
    /// `Archivformat::beim_lesen_veraendert_text` fuer eine Datenbank: die
    /// Kennung aus Hauptdatei und `-wal` hat sich seit dem Lesen der
    /// Tabellenliste geaendert.
    DatenbankBeimLesenVeraendert,
    /// `Archivformat::eintrag_fehlt_text` fuer eine Datenbank: die Tabelle
    /// oder Sicht steht nicht mehr in der Datenbank.
    DatenbankEintragFehlt,
    /// `Regelfehler::Startwert` in der Hinweiszeile des Stapelumbenennens;
    /// `{text}` ist die Eingabe.
    StapelKeinStartwert,
    /// `Regelfehler::Stellenzahl`; `{text}` ist die Eingabe, `{hoechste}` die
    /// Obergrenze.
    StapelKeineStellenzahl,
    /// `Abweisung::KeinGueltigesZiel` mit Deskriptormangel in der Statuszeile
    /// des Editors; `{pfad}`, `{grund}`.
    EditorKeinFreierDateizugriff,
    /// `Abweisung::KeinGueltigesZiel` ohne Mangel; `{pfad}`, `{grund}`.
    EditorNichtZuOeffnen,
    /// `Abweisung::ZuGross`; `{pfad}`, `{groesse}` und `{grenze}` in Bytes.
    EditorZuGross,
    /// `Abweisung::NichtAlsTextLesbar`; `{pfad}`.
    EditorKeineTextdatei,
    /// `text::datei::lesen`: der Satzteil `{grund}` fuer einen Ordner.
    EditorOrdnerHatKeinenText,
    /// `text::datei::lesen`: der Satzteil `{grund}` fuer alles, was weder
    /// Ordner noch gewoehnliche Datei ist.
    EditorKeineGewoehnlicheDatei,
    /// `verzeichnis::datenschutzsperre` in der Statuszeile; `{name}` ist der
    /// Ordnername.
    LesenDatenschutzsperre,
    /// `Schwungleser::oeffnen`: der Pfad `{pfad}` benennt kein Verzeichnis.
    LesenKeinVerzeichnis,
    /// `sys::als_c_pfad`: der Pfad `{pfad}` traegt ein Nullbyte.
    LesenPfadMitNullbyte,
    /// `Zugang::laden` und `einstellungen::als_text`: der Befund zu einer
    /// Ablagedatei, die kein UTF-8 ist.
    AblageKeinGueltigesUtf8,
    /// `Zugang::laden`: der Befund zu einer Ablagedatei ohne obersten
    /// Schluessel.
    AblageOhneOberstenSchluessel,
    /// `Zugang::laden`: der Befund zu einer `protected.toml`, an der der
    /// TOML-Leser gescheitert ist. Ohne dessen Meldung, weil sie den Inhalt
    /// zeigte.
    GeschuetztUnlesbar,
    /// `ablage::geschuetzt::laden`: die Datei `{datei}` steht, und ihr
    /// Pruefstueck laesst sich nicht lesen.
    GeschuetztPruefstueckBeschaedigt,
    /// `ablage::geschuetzt::OrtKeinUtf8`; `{pfad}`.
    GeschuetztOrtKeinUtf8,
    /// `Ablageort::im_benutzerverzeichnis`: der Fehlertext, wenn das System
    /// kein Benutzerverzeichnis nennt.
    AblageKeinBenutzerverzeichnis,
    /// `atomar::mit_endung`: der Pfad `{pfad}` traegt keinen Dateinamen.
    AtomarOhneDateinamen,
    /// `atomar::rechte_uebernehmen`: die Rechte `{soll}` von `{pfad}` sind
    /// nicht uebertragen, die Nachbardatei steht auf `{gesetzt}`.
    AtomarRechteNichtUebertragen,
    /// `Ersetzung` ohne Sicherung in der Statuszeile beim Start: `{datei}`,
    /// `{beschreibung}` (ein `Ablagegrund…`), `{ersatz}` (ein `Ersatz…`),
    /// `{einzelheit}`.
    ErsetzungOhneSicherung,
    /// `Ersetzung` mit Sicherung unter `{sicherung}`.
    ErsetzungGesichert,
    /// `Ersetzung` mit gekuerzter Sicherung; `{grenze}` in Bytes.
    ErsetzungGekuerzt,
    /// `Ersetzung` mit einer Sicherung aus einem frueheren Start.
    ErsetzungSchonVorhanden,
    /// `Ersetzung`, deren Sicherung gescheitert ist; `{fehler}`.
    ErsetzungSicherungGescheitert,
    /// `Schreibhindernis::Verweis` in der Statuszeile; `{zeile}` ist die
    /// Zeile zum Eintragen von Hand.
    EinstellungenVerweis,
    /// `Schreibhindernis::Beschaedigt`; `{befund}`.
    EinstellungenBeschaedigt,
    /// `Schreibhindernis::NichtLesbar`; `{befund}`.
    EinstellungenNichtLesbar,
    /// `Schreibhindernis::Intern`; `{befund}`.
    EinstellungenIntern,
    /// `Schreibhindernis::NichtGeschrieben`; `{befund}`.
    EinstellungenNichtGeschrieben,
    /// `notizordner_schreiben`: der Befund, wenn an der Stelle der Datei
    /// etwas anderes als eine gewoehnliche Datei steht.
    EinstellungenKeineGewoehnlicheDatei,
    /// `einstellungen::ortsstelle`: der Befund, wenn `notizordner` nicht als
    /// einzelner Wert dasteht.
    EinstellungenNotizordnerKeinEinzelwert,
    /// `einstellungen::pruefen`: der neue Wert steht nach der zweiten Lesung
    /// nicht da.
    EinstellungenNeuerWertFehlt,
    /// `einstellungen::pruefen`: ein anderer Wert haette sich geaendert.
    EinstellungenAndererWertGeaendert,
    /// `Werkshindernis::Verweis` in der Statuszeile; `{datei}` ist der
    /// Dateiname.
    WerksVerweis,
    /// `Werkshindernis::KeineDatei`; `{datei}`.
    WerksKeineDatei,
    /// `Werkshindernis::NichtLesbar`; `{datei}`, `{befund}`.
    WerksNichtLesbar,
    /// `Werkshindernis::KeineOrtszeit`.
    WerksKeineOrtszeit,
    /// `Werkshindernis::KeinFreierName`; `{datei}`.
    WerksKeinFreierName,
    /// `Werkshindernis::NichtBeiseitegelegt`; `{datei}`, `{befund}`.
    WerksNichtBeiseitegelegt,
    /// `Werkshindernis::NichtVorbereitet`; `{datei}`, `{befund}`.
    WerksNichtVorbereitet,
    /// `Werkshindernis::Einstellungen`; `{befund}` ist die Meldung des
    /// `Schreibhindernis`.
    WerksEinstellungen,
    /// `Werkshindernis::NichtZurueckgebaut`; `{hindernis}` ist die Meldung
    /// des ausloesenden Hindernisses, `{pfade}` die Liste der Sicherungen.
    WerksNichtZurueckgebaut,
    /// `Zurueckgesetzt::meldung`: der erste Satz, wenn jede Datei
    /// zurueckgesetzt ist.
    WerksZurueckgesetzt,
    /// `Zurueckgesetzt::meldung`: der erste Satz, wenn nicht jede Datei
    /// zurueckgesetzt ist.
    WerksTeilweiseZurueckgesetzt,
    /// `Zurueckgesetzt::meldung`: die Sicherungen `{pfade}`.
    WerksBeiseitegelegt,
    /// `Zurueckgesetzt::meldung`: `{datei}` stand vorher nicht da.
    WerksStandNichtDa,
    /// `Zurueckgesetzt::meldung`: `{datei}` ist nicht zurueckgesetzt;
    /// `{fehler}`.
    WerksDateiNichtZurueckgesetzt,
    /// `neuerungen::startzeile`: die eine Zeile beim ersten Start einer
    /// neuen Fassung; `{teile}` sind die Zahlen je Datei, `{ordner}` der
    /// Ablageordner.
    NeuerungenStartzeile,
    /// `neuerungen::blatttext`: der Absatz zu einer Datei, die nicht dasteht.
    NeuerungenDateiFehlt,
    /// `neuerungen::blatttext`: der Absatz zu einer beschaedigten Datei.
    NeuerungenDateiBeschaedigt,
    /// `neuerungen::blatttext`: die Ueberschrift der Hinrichtung.
    NeuerungenNeuInDieserFassung,
    /// `neuerungen::blatttext`: die Ueberschrift der Gegenrichtung.
    NeuerungenNurInIhrerDatei,
    /// `neuerungen::namenszeile`: eine Zeile ohne Namen; `{ueberschrift}`.
    NeuerungenZeileLeer,
    /// `neuerungen::namenszeile`: eine Zeile mit Namen; `{ueberschrift}`,
    /// `{namen}`.
    NeuerungenZeile,
    /// `neuerungen::gegenrichtung`: der Halbsatz hinter der leeren Zeile
    /// `{zeile}` einer Datei, die keine eigenen Eintraege fuehren kann.
    NeuerungenKeineEigenenEintraege,
    /// `neuerungen::preis` fuer `readers.toml`.
    NeuerungenPreisLeser,
    /// `neuerungen::preis` fuer `settings.toml`.
    NeuerungenPreisEinstellungen,
    /// `neuerungen::preis` fuer `keymap.toml`.
    NeuerungenPreisBelegung,
    /// `neuerungen::blatttext`: der Schlusssatz des Blattes.
    NeuerungenSchlusssatz,
    /// `Ortsfehler::KeinBenutzerverzeichnis` in der Statuszeile.
    OrtKeinBenutzerverzeichnis,
    /// `Ortsfehler::Leer`; `{ordnername}` ist der Name des Heimordners ab
    /// Werk.
    OrtLeer,
    /// `Ortsfehler::NichtAbsolut`; `{wert}`.
    OrtNichtAbsolut,
    /// `Ortsfehler::FremdesBenutzerverzeichnis`; `{wert}`.
    OrtFremdesBenutzerverzeichnis,
    /// `Ortsfehler::KeinText`; `{wert}` ist die TOML-Schreibweise des
    /// Werts, `{beispiel}` die eines gueltigen Orts.
    OrtKeinText,
    /// `Ortsfehler::ImAblageordner`; `{wert}`.
    OrtImAblageordner,
    /// `Ortsfehler::EinstellungenBeschaedigt`; `{satzteil}` ist ein
    /// `Ablagegrund…`.
    OrtEinstellungenBeschaedigt,
    /// `Ortsfehler::EinstellungenUngelesen`; `{ursache}`.
    OrtEinstellungenUngelesen,
    /// `ort::wechselsatz`: der Satz ueber einen Ortswechsel; `{neu}`,
    /// `{alt}`.
    OrtWechsel,
    /// `ort::abweisungssatz`: „Ort waehlen…“ verweigert sich, solange der
    /// Editor `{datei}` haelt.
    OrtAbweisung,
    /// `ort::wahlsatz` ohne alten Ort; `{neu}`.
    OrtGewaehlt,
    /// `ort::schon_der_ort`; `{neu}`.
    OrtSchonDerOrt,
    /// `Hindernis::KeinOrdner` in der Statuszeile nach F2; `{ordner}`.
    HeimKeinOrdner,
    /// `Hindernis::Unerreichbar`; `{ordner}`, `{grund}`.
    HeimNichtErreichbar,
    /// `Hindernis::NichtAnlegbar` und eine Eintragsdatei, die sich nicht
    /// anlegen liess; `{name}`, `{grund}`.
    HeimNichtAnlegbar,
    /// `Hindernis::ObererOrdnerFehlt`; `{ordner}`.
    HeimObererOrdnerFehlt,
    /// `Umbenennung::Umbenannt`; `{alt}`, `{neu}`. Die vier Saetze der
    /// Umbenennung nennen keine Datei selbst und gelten fuer `.secrets.txt`
    /// wie fuer die fruehere Quicknote-Datei; bis zum 261111 hiessen ihre
    /// Schluessel `HeimGeheimnisse…`.
    HeimUmbenannt,
    /// `Umbenennung::BeideStehen`; `{neu}`, `{alt}`, `{ort}`.
    HeimUmbenennungBeideStehen,
    /// `Umbenennung::AlterNameBleibt`; `{alt}`, `{neu}`, `{grund}`.
    HeimUmbenennungAlterNameBleibt,
    /// `Umbenennung::Gescheitert`; `{alt}`, `{neu}`, `{grund}`.
    HeimNichtUmbenannt,
    /// Das Bindewort zwischen zwei Gliedern einer Aufzaehlung („a und b“).
    Und,
    /// `Tresorfehler::KeinZufall` in der Statuszeile; `{grund}`.
    TresorKeinZufall,
    /// `Tresorfehler::Ableitung`; `{grund}`.
    TresorAbleitung,
    /// `Tresorfehler::Verschluesselung`.
    TresorVerschluesselung,
    /// `Oeffnungsfehler::PinFalschOderVeraendert`.
    TresorPinFalschOderVeraendert,
    /// `Oeffnungsfehler::KopfBeschaedigt`; `{grund}` ist einer der
    /// `TresorKopf…`-Eintraege.
    TresorKopfBeschaedigt,
    /// `Kopfschaden::FalscheKennung`.
    TresorKopfKennungFehlt,
    /// `Kopfschaden::Abgeschnitten`.
    TresorKopfAbgeschnitten,
    /// `Kopfschaden::UnbekannteVersion`; `{version}`.
    TresorKopfUnbekannteVersion,
    /// `Kopfschaden::UnbekannteAbleitung`; `{ableitung}`.
    TresorKopfUnbekannteAbleitung,
    /// `Kopfschaden::UngueltigeParameter`.
    TresorKopfUngueltigeParameter,
    /// `Zusammenfassung::als_text`: die zwei Kopfzeilen; `{name}`, `{pfad}`.
    ZusammenfassungKopf,
    /// `leseprofil::zeilen_als_text`: die Beschriftung einer Zeile, deren
    /// Wert darunter rutscht; `{beschriftung}`.
    ZusammenfassungBlockzeile,
    /// `leseprofil::zeilen_als_text`: eine Zeile aus Beschriftung und Wert;
    /// `{beschriftung}`, `{wert}`.
    ZusammenfassungZeile,
    /// `Wert::Nicht`: was an der Stelle eines Werts steht, ueber den nichts
    /// zu sagen ist (C3.12 der Runde 16).
    ZusammenfassungPlatzhalter,
    /// `Wert::UeberGrenze`; `{gezaehlt}` sind die Treffer, `{grenze}` die
    /// Lesegrenze.
    WertUeberGrenze,
    /// `Wert::Vorhanden(true)`.
    Ja,
    /// `Wert::Vorhanden(false)`.
    Nein,
    /// `leseprofil::datei::profilmeldung`: eine Meldung ueber ein Profil
    /// beim Start; `{profil}`, `{grund}`.
    ProfilMeldung,
    /// `leseprofil::datei::zeilenmeldung`; `{profil}`, `{beschriftung}`,
    /// `{grund}`.
    ProfilZeilenmeldung,
    /// `Zeilendatei::zerlegen`: eine Zeile mit mehr als einem Baustein;
    /// `{anzahl}`, `{namen}`.
    ProfilMehrereBausteine,
    /// `Zeilendatei::zerlegen`: eine Zeile ohne Baustein; `{namen}` sind die
    /// vier Tischnamen.
    ProfilKeinBaustein,
    /// `leseprofil::datei::pruefen`: ein Profil ohne Pfadmuster und ohne
    /// Kennzeichendatei.
    ProfilOhneErkennung,
    /// `leseprofil::datei::pruefen`: der Grund einer abgewiesenen Bildfolge;
    /// `{grund}`.
    ProfilBildfolge,
    /// `erkennungsmuster`: das erste der zwei Erkennungsmuster, als `{was}`
    /// in `ProfilErkennungsmusterNichtUebersetzt`.
    ProfilPfadmuster,
    /// `erkennungsmuster`: das zweite der zwei Erkennungsmuster.
    ProfilKennzeichendatei,
    /// `erkennungsmuster`: `{was}` `{muster}` uebersetzt nicht; `{grund}`.
    ProfilErkennungsmusterNichtUebersetzt,
    /// `leseprofil::datei::muster`: ein Bausteinmuster uebersetzt nicht;
    /// `{muster}`, `{grund}`.
    ProfilMusterNichtUebersetzt,
    /// `leseprofil::datei::feldmuster`; `{muster}`, `{gruppen}`.
    ProfilFeldmusterFanggruppen,
    /// `leseprofil::datei::ortsangabe`; `{angabe}`, `{mangel}` (ein
    /// `Ortsmangel…`).
    ProfilOrtsangabe,
    /// `ortsangabe_ohne_platzhalter`; `{angabe}`, `{baustein}`.
    ProfilOrtsangabeMitPlatzhalter,
    /// `gekappte_anzahl`: `juengste` mit `anzahl = 0`.
    ProfilJuengsteNull,
    /// `git::texte::kein_repository`: die Kopfzeile des Git-Bereichs in
    /// einem Ordner ohne Repository (A14 der Runde 23).
    GitKeinRepository,
    /// Der Git-Bereich vor einem fernen Ort: dort laeuft kein Gitlauf.
    GitAmFernenOrt,
    /// Der Git-Bereich vor einem Ordner in einem Archiv: dort laeuft kein
    /// Gitlauf.
    GitImArchiv,
    /// `git::texte::ohne_commit`: die Zusammenfassung, solange kein Commit
    /// da ist.
    GitOhneCommit,
    /// `git::texte::unveraendert`: die Zusammenfassung ohne Marke.
    GitUnveraendert,
    /// `git::texte::zusammenfassung`: die Zahlen `{marken}` mit dem Zusatz,
    /// dass der Satz den Ordner meint.
    GitImOrdner,
    /// `git::texte::kopfzeile` bei abgeloestem HEAD; `{kurzhash}`.
    GitKopfAbgeloest,
    /// `Schreibfehler::LeereTaste` in der Meldung zu einer Belegung.
    TasteNameFehlt,
    /// `Schreibfehler::UnbekannteZusatztaste`; `{text}`, `{erlaubt}`.
    TasteKeineZusatztaste,
    /// `Schreibfehler::FnAlsZusatztaste`.
    TasteFnKeineZusatztaste,
    /// `Schreibfehler::ZusatztasteDoppelt`; `{text}`.
    TasteZusatztasteDoppelt,
    /// `Schreibfehler::ReihenfolgeVerletzt`; `{zusatztaste}`, `{hinter}`,
    /// `{reihenfolge}`.
    TasteReihenfolgeVerletzt,
    /// `Schreibfehler::UnbekannterTastenname`; `{text}`.
    TasteUnbekannterName,
    /// `Funktionsname` in jeder Konfliktmeldung: der Name der Funktion mit
    /// ihrer Kennung; `{name}`, `{kennung}`.
    FunktionsnameMitKennung,
    /// `Konflikt`: eine Kombination, die zwei Funktionen beanspruchen;
    /// `{kombination}`, `{andere}`, `{bewerber}`.
    BelegungKonflikt,
    /// `Belegungsfehler::Schreibweise`; `{kennung}`, `{text}`, `{fehler}`.
    BelegungSchreibweise,
    /// `Belegungsfehler::UnbekannteFunktion` und
    /// `Zuweisungsfehler::UnbekannteFunktion`; `{kennung}`.
    BelegungUnbekannteFunktion,
    /// `Belegungsfehler::FunktionDoppelt`; `{kennung}`.
    BelegungFunktionDoppelt,
    /// Der Ueber-Sonderposten ganz oben im Anwendungsmenue.
    MenueUeberKrk,
    /// Der Markdown-Sonderposten ueber dem Beenden im Anwendungsmenue.
    MenueTastenbelegungAlsMarkdown,
    /// `Funktionsbereich::Anwendung`: der Titel des Obermenues, der
    /// Gruppenueberschrift in der F1-Ansicht und des Abschnitts der
    /// Markdown-Ausgabe.
    FunktionsbereichAnwendung,
    /// `Funktionsbereich::Home`.
    FunktionsbereichHome,
    /// `Funktionsbereich::Dateilisting`: der Titel lautet seit dem 261111
    /// „Dateiliste", der Schluessel bleibt.
    FunktionsbereichDateilisting,
    /// `Funktionsbereich::Navigation`.
    FunktionsbereichNavigation,
    /// `Funktionsbereich::Dateioperationen`: der Titel lautet seit dem
    /// 261111 „Dateioperation", der Schluessel bleibt.
    FunktionsbereichDateioperationen,
    /// `Funktionsbereich::Tabs`.
    FunktionsbereichTabs,
    /// `Funktionsbereich::Vorschau`.
    FunktionsbereichVorschau,
    /// `Funktionsbereich::LeisteUndFokus`: der Titel lautet seit dem 261111
    /// „Leiste", der Schluessel bleibt.
    FunktionsbereichLeisteUndFokus,
    /// `Funktionsbereich::Editor`.
    FunktionsbereichEditor,
    /// `Funktionsbereich::Git`.
    FunktionsbereichGit,
    /// `Funktionsbereich::Textbefehle`: das Menue heisst nach der
    /// Mac-Gewohnheit „Bearbeiten“ und nicht nach der Variante.
    FunktionsbereichTextbefehle,
    /// `Funktionsbereich::Fenster`.
    FunktionsbereichFenster,
    /// `Kontextbefehl::OeffnenMit` im Kontextmenue der Dateiliste.
    KontextOeffnenMit,
    /// `Kontextbefehl::Zippen`.
    KontextZippen,
    /// `Kontextbefehl::Entpacken`.
    KontextEntpacken,
    /// `Kontextbefehl::Duplizieren`.
    KontextDuplizieren,
    /// `Kontextbefehl::Auswerfen`.
    KontextAuswerfen,
    /// `Kontextbefehl::ImFinderOeffnen`.
    KontextImFinderOeffnen,
    /// `Kontextbefehl::ImFinderAnzeigen`.
    KontextImFinderAnzeigen,
    /// `Bereich::Lesezeichen`: die Aufschrift des Schalters in der
    /// Bereichsleiste.
    BereichLesezeichen,
    /// `Bereich::Links`.
    BereichLinks,
    /// `Bereich::Rechts`.
    BereichRechts,
    /// `Bereich::Vorschau`.
    BereichVorschau,
    /// `Bereich::Editor`.
    BereichEditor,
    /// `Bereich::Git`.
    BereichGit,
    /// `Bereich::Lesezeichen`: der ausgeschriebene Name im Hinweistext des
    /// Schalters, als `{bereich}` in `LeisteBereichUmschalten`; Franzoesisch
    /// und Englisch tragen den Artikel mit, weil der Satz ihn braucht.
    BereichLesezeichenLang,
    /// `Bereich::Links`, ausgeschrieben.
    BereichLinksLang,
    /// `Bereich::Rechts`, ausgeschrieben.
    BereichRechtsLang,
    /// `Bereich::Vorschau`, ausgeschrieben.
    BereichVorschauLang,
    /// `Bereich::Editor`, ausgeschrieben.
    BereichEditorLang,
    /// `Bereich::Git`, ausgeschrieben.
    BereichGitLang,
    /// `Spalte::Name`: die Ueberschrift der Spalte und die Aufschrift ihres
    /// Schalters.
    SpalteName,
    /// `Spalte::Groesse`.
    SpalteGroesse,
    /// `Spalte::Geaendert`: der kurze Name auf dem Schalter der Bereichsleiste.
    SpalteDatum,
    /// `Spalte::Typ`.
    SpalteTyp,
    /// `Spalte::Marke`.
    SpalteMarke,
    /// `Spalte::Geaendert`: die Ueberschrift ueber der Spalte, die anders
    /// heisst als der Schalter.
    SpalteAenderungsdatum,
    /// Der Hinweistext eines Bereichsschalters; `{bereich}` ist ein
    /// `Bereich…Lang`.
    LeisteBereichUmschalten,
    /// Der Hinweistext eines Spaltenschalters; `{spalte}` ist eine
    /// `Spalte…`-Aufschrift.
    LeisteSpalteUmschalten,
    /// Der Hinweistext des Schalters „Deep“.
    LeisteTiefeHinweis,
    /// Der Hinweistext des Schalters „Content“.
    LeisteInhaltHinweis,
    /// `filteranzeige::anzeigetext`: das Etikett neben „Deep“ und „Content“,
    /// das den stehenden Filtertext nennt; `{filtertext}` ist der Filtertext
    /// in seiner woertlichen Form.
    LeisteFilter,
    /// Der Hinweistext dieses Etiketts, solange ein Filtertext steht.
    LeisteFilterHinweis,
    /// `Teil::Lesezeichen`: die Ueberschrift des oberen Teils der Lesezeichen-
    /// und Geraeteleiste.
    LeisteUeberschriftLesezeichen,
    /// `Teil::Geraete`: die Ueberschrift des unteren Teils.
    LeisteUeberschriftGeraete,
    /// Ein Lesezeichen `{name}`, dessen Ziel fehlt, in der Leiste.
    LeisteLesezeichenFehlt,
    /// `Sinnbild::Textstelle`: die Beschreibung des Sinnbilds fuer VoiceOver;
    /// die des Ordners ist `TypOrdner`.
    LeisteSinnbildTextstelle,
    /// `Typ::Ordner` in der Metadatenanzeige der Vorschau und als
    /// Beschreibung des Ordner-Sinnbilds der Leiste.
    TypOrdner,
    /// `Typ::Datei`.
    TypDatei,
    /// `Typ::Verknuepfung`.
    TypVerknuepfung,
    /// Die Spalte der Aufgabentabelle im Editor.
    EintragsspalteAufgabe,
    /// Die erste Spalte der Geheimnistabelle, der Name des Eintrags.
    EintragsspalteName,
    /// Die zweite Spalte der Geheimnistabelle, `protocol:`.
    EintragsspalteProtokoll,
    /// Die dritte Spalte der Geheimnistabelle, `address:`.
    EintragsspalteAdresse,
    /// Die vierte Spalte der Geheimnistabelle, `account:`.
    EintragsspalteKonto,
    /// Die fuenfte Spalte der Geheimnistabelle, `password:`.
    EintragsspaltePasswort,
    /// Die sechste Spalte der Geheimnistabelle, die Notizen.
    EintragsspalteNotizen,
    /// `Belegungsmodell::funktionstext`: wofuer `reserviert_fuer = "editor"`
    /// steht, als `{wofuer}` in `BelegungZusatzReserviert`.
    BelegungReserviertEditor,
    /// `Belegungsmodell::funktionstext`: der Zusatz hinter einer reservierten
    /// Funktion; `{wofuer}`.
    BelegungZusatzReserviert,
    /// `Belegungsmodell::funktionstext`: wofuer `gehalten_von = "menue"`
    /// steht, als `{zusteller}` in `BelegungZusatzZusteller`.
    BelegungZustellerMenue,
    /// `Belegungsmodell::funktionstext`: der Zusatz hinter einer zugestellten
    /// Funktion; `{zusteller}`.
    BelegungZusatzZusteller,
    /// `Belegungsmodell::zuweisen`: der Grund, wenn die Zeile keine Funktion
    /// traegt.
    BelegungKeineFunktionGewaehlt,
    /// `Suchlage::meldung` ohne Suchtext.
    BelegungSucheLeer,
    /// `Suchlage::meldung` mit Treffer; `{text}`, `{stelle}`, `{anzahl}`.
    BelegungSucheTreffer,
    /// `Suchlage::meldung` ohne Treffer; `{text}`.
    BelegungSucheKeinTreffer,
    /// Der Titel des Blattes der F1-Ansicht.
    BelegungsansichtTitel,
    /// Die Schaltflaeche „Zuweisen“ der F1-Ansicht.
    BelegungsansichtZuweisen,
    /// Die Schaltflaeche „Auslieferungszustand“.
    BelegungsansichtAuslieferungszustand,
    /// Die Schaltflaeche „Fertig“.
    BelegungsansichtFertig,
    /// Der Name der Eingabetaste, wie die Erlaeuterungszeile ihn hinter
    /// `Cmd+` nennt.
    BelegungsansichtTasteEingabe,
    /// Der Satz unter der Ueberschrift des Blattes; `{zuweisen}`,
    /// `{zuweisen_taste}`, `{zuruecksetzen}`, `{zuruecksetzen_taste}`,
    /// `{fertig}`, `{fertig_taste}`.
    BelegungsansichtErlaeuterung,
    /// Die Meldung, wenn Zuweisen ohne gewaehlte Funktion gedrueckt wird.
    BelegungsansichtErstWaehlen,
    /// Die Meldung waehrend der Aufnahme; `{name}`.
    BelegungsansichtAufnahme,
    /// Die Meldung nach dem Zuruecksetzen.
    BelegungsansichtZurueckgesetzt,
    /// Die Meldung nach `esc` waehrend der Aufnahme.
    BelegungsansichtAufnahmeAbgebrochen,
    /// Die Meldung, wenn die Aufnahme ohne gewaehlte Funktion endet.
    BelegungsansichtKeineFunktion,
    /// Die Meldung nach einer Zuweisung; `{funktion}`, `{kombination}`.
    BelegungsansichtZugewiesen,
    /// Die Meldung zu einer Taste ohne Namen in der Kombinationsschreibweise.
    BelegungsansichtTasteOhneNamen,
    /// Die erste Spalte der F1-Ansicht.
    BelegungsansichtSpalteFunktion,
    /// Die zweite Spalte der F1-Ansicht.
    BelegungsansichtSpalteBelegung,
    /// Die Ueberschrift der Markdown-Ausgabe der Tastenbelegung.
    MarkdownUeberschrift,
    /// Die Kopfzeile jeder Tabelle der Markdown-Ausgabe.
    MarkdownTabellenkopf,
    /// Die dritte Zelle einer Funktion, die KRK nicht einordnen kann.
    MarkdownNichtEingeordnet,
    /// Die dritte Zelle der drei Zwischenablage-Befehle.
    MarkdownWirktTextfelderUndEditor,
    /// `Ausgang::Geschrieben`; `{pfad}`.
    MarkdownGeschrieben,
    /// `Ausgang::KeinBenutzerverzeichnis`.
    MarkdownKeinBenutzerverzeichnis,
    /// `Ausgang::OrdnerFehlt`; `{pfad}`.
    MarkdownOrdnerFehlt,
    /// `Ausgang::ZugriffAbgelehnt`; `{pfad}`.
    MarkdownZugriffAbgelehnt,
    /// `Ausgang::Fehlgeschlagen`; `{pfad}`, `{grund}`.
    MarkdownFehlgeschlagen,
    /// `Abwurfgrund::KeineDatei`: die eine Meldung des Abwurfs in der
    /// Statuszeile.
    TabelleKeineDateiAufDatentraeger,
    /// `in_zeile_einsteigen`: eine Verknuepfung mit unerreichbarem Ziel;
    /// `{pfad}`, `{grund}`.
    TabelleNichtZuOeffnen,
    /// `zwischenablage_springen` ohne Inhalt in der Zwischenablage.
    TabelleZwischenablageLeer,
    /// `zwischenablage_springen`: der Systembrowser nimmt `{adresse}` nicht.
    TabelleNichtAnBrowser,
    /// `zwischenablage_springen`: die Zwischenablage traegt kein Ziel.
    TabelleZwischenablageKeinZiel,
    /// `eintrag_anspringen`: `{name}` steht nicht in der gelesenen Liste.
    TabelleNichtInDerListe,
    /// Der Fenstertitel, solange der Editor die Quicknote zeigt, und der
    /// Kopf des Editorbereichs ueber ihr.
    FenstertitelQuicknote,
    /// `statuszeile::filterstand_text`: der Satz des Filterstands;
    /// `{filtertext}`, `{gezeigt}`, `{vorhanden}` und die vier Satzteile
    /// `{liest}`, `{zu_gross}`, `{nur_in_der_cloud}`, `{ausgeblendet}`, die
    /// leer bleiben duerfen.
    StatuszeileFilterstand,
    /// `filterstand_text`: der Satzteil `{liest}`, solange der Inhalt gelesen
    /// wird; er beginnt mit dem Komma, das ihn anhaengt.
    StatuszeileInhaltWirdGelesen,
    /// `statuszeile::seitenzaehler_text`; `{aktuell}`, `{gesamt}`.
    StatuszeileSeiteVon,
    /// `statuszeile::bildzaehler_text`; `{aktuell}`, `{gesamt}`.
    StatuszeileBildVon,
    /// `bildzaehler_text` bei gekuerzter Folge; `{grundsatz}` ist der
    /// `StatuszeileBildVon`, `{gruende}` die Grenzen, mit `Und` verbunden.
    StatuszeileFolgeGekuerzt,
    /// `statuszeile::seitenname` fuer `Fensterseite::Links`.
    StatuszeileLinkesDateifenster,
    /// `Fensterseite::Rechts`.
    StatuszeileRechtesDateifenster,
    /// `statuszeile::zeilentext`: die Meldung einer inaktiven Seite mit ihrem
    /// Namen davor; `{seite}`, `{text}`.
    StatuszeileMeldungMitSeite,
    /// `operationen::ueberschrift` fuer `Art::Kopieren`: womit die Statuszeile
    /// einen laufenden Vorgang benennt.
    VorgangsartKopieren,
    /// `Art::Verschieben`.
    VorgangsartVerschieben,
    /// `Art::InDenPapierkorb`.
    VorgangsartInDenPapierkorb,
    /// `Art::UmbenennenImStapel`.
    VorgangsartUmbenennen,
    /// `Art::Zippen`.
    VorgangsartPacken,
    /// `Art::Entpacken`.
    VorgangsartEntpacken,
    /// `Art::Duplizieren`.
    VorgangsartDuplizieren,
    /// `Art::EndgueltigLoeschen` und `Fernart::Loeschen`.
    VorgangsartEndgueltigLoeschen,
    /// `Fernart::Anlegen`.
    VorgangsartAnlegen,
    /// `operationen::vorgangszeile`: der Hinweis auf `esc` am Ende der
    /// Zeile, als `{abbruch}`; der Tastenname bleibt in jeder Sprache.
    VorgangAbbruchhinweis,
    /// `vorgangszeile` ohne Fortschritt; `{was}`, `{positionen}`,
    /// `{abbruch}`. Der Mittelpunkt trennt die Angaben, weil die Statuszeile
    /// einzeilig ist und ein Umbruch dort abgeschnitten wuerde.
    VorgangWirdVorbereitet,
    /// `vorgangszeile` mit Fortschritt; `{was}`, `{eintraege}`, `{menge}`,
    /// `{positionen}`, `{name}`, `{abbruch}`.
    VorgangZeile,
    /// `operationen::abbruchzeile`; `{was}`.
    VorgangWirdAbgebrochen,
    /// `operationen::schon_ein_vorgang`; `{was}`.
    VorgangSchonEiner,
    /// `operationen::abschlusstext`: die Angabe des Uebertragenen;
    /// `{eintraege}`, `{menge}`, `{positionen}`.
    VorgangUebertragen,
    /// `abschlusstext` nach `Abschluss::Abgebrochen`; `{was}`,
    /// `{uebertragen}`.
    VorgangAbgebrochen,
    /// `abschlusstext` nach `Abschluss::Fertig`; `{was}`, `{uebertragen}`.
    VorgangFertig,
    /// `operationen::uebersprungenliste`: eine Zeile der Liste; `{name}`,
    /// `{grund}`.
    UebersprungenZeile,
    /// `Anlegeart::frage` fuer `Ordner`: die Kopfzeile des Eingabeblattes.
    AnlegenFrageOrdner,
    /// `Anlegeart::frage` fuer `Datei`.
    AnlegenFrageDatei,
    /// `Anlegeart::bestaetigen`: die bestaetigende Schaltflaeche; ebenso im
    /// Namensblatt eines neuen Lesezeichens.
    AnlegenBestaetigen,
    /// `operationen::anlegehinweis`: die Zeile unter dem Feld des
    /// Namensblatts, wenn „Leere Datei anlegen“ in `minutes/` des
    /// Notizordners anlegt (C4.10 des Spec
    /// `261111-0809-spec-menue-navigation-und-notizordner-mit-minutes.md`).
    /// Sie nennt die Form des entstehenden Namens; die Buchstaben fuer
    /// Jahr, Monat und Tag folgen der Sprache.
    ProtokollnameHinweis,
    /// `operationen::Anlegehindernis::OhneOrtszeit`: die Ortszeit liess sich
    /// beim Bestaetigen nicht bestimmen, und in `minutes/` wird dann nichts
    /// angelegt. Bis zum 261111 hiess der Schluessel `EintragHeuteUnbestimmt`
    /// und war die Antwort der Termintabelle auf einen neuen Termin ohne Uhr;
    /// die drei Wortlaute sind dieselben.
    DatumUnbestimmt,
    /// `operationen::angelegt_text` fuer einen Ordner; `{name}`.
    AngelegtOrdner,
    /// `angelegt_text` fuer eine Datei; `{name}`.
    AngelegtDatei,
    /// `operationen::anlegefehler` bei `PermissionDenied` fuer einen Ordner;
    /// `{name}`.
    AnlegenKeineRechteOrdner,
    /// `anlegefehler` bei `PermissionDenied` fuer eine Datei; `{name}`.
    AnlegenKeineRechteDatei,
    /// `anlegefehler` fuer jeden anderen Fehler; `{name}`, `{fehler}`.
    AnlegenGescheitert,
    /// `operationen::schon_vergeben`: derselbe Satz beim Anlegen, Umbenennen
    /// und Duplizieren; `{name}`.
    NameSchonVergeben,
    /// `operationen::duplikatfrage`: die Kopfzeile des Namensblatts.
    DuplikatFrage,
    /// `operationen::duplikat_bestaetigen`: die bestaetigende Schaltflaeche.
    DuplikatBestaetigen,
    /// `operationen::mehrere_zu_duplizieren`.
    DuplikatMehrere,
    /// `operationen::nicht_zu_duplizieren`; `{name}`, `{typ}` (ein
    /// `DuplikatTyp…`).
    DuplikatNichtGewoehnlich,
    /// `ordner_nicht_zu_duplizieren`: der Typ als `{typ}`.
    DuplikatTypOrdner,
    /// `verknuepfung_nicht_zu_duplizieren`: der Typ als `{typ}`.
    DuplikatTypVerknuepfung,
    /// `operationen::umbenennungsfehler` bei `PermissionDenied`; `{name}`.
    UmbenennenKeineRechte,
    /// `umbenennungsfehler` fuer jeden anderen Fehler; `{name}`, `{fehler}`.
    UmbenennenGescheitert,
    /// `operationen::ordner_fehlt`: an der Stelle steht kein Ordner mehr;
    /// `{pfad}`.
    OrdnerKeinOrdnerMehr,
    /// `ordner_fehlt`: der Ordner ist unerreichbar; `{pfad}`, `{fehler}`.
    OrdnerNichtMehrErreichbar,
    /// `operationen::kein_terminal`; `{kennung}`.
    KeinTerminal,
    /// `terminalskript::Skriptfehler::Fehlt`: die Datei unter dem Cursor gibt
    /// es nicht (mehr).
    TerminalDateiFehlt,
    /// `Skriptfehler::IstOrdner`: unter dem Cursor steht ein Ordner.
    TerminalIstOrdner,
    /// `Skriptfehler::KeinUtf8`: der Pfad der Datei ist kein UTF-8.
    TerminalPfadOhneUtf8,
    /// `Skriptfehler::NichtAbsolut`: der Pfad ist nicht absolut oder hat
    /// keinen Elternordner.
    TerminalPfadNichtAbsolut,
    /// `Skriptfehler::Pruefen`: das Schreibrecht liess sich nicht feststellen;
    /// `{grund}`.
    TerminalSchreibrechtUnklar,
    /// `Skriptfehler::Schreiben`: das Skript liess sich nicht anlegen;
    /// `{grund}`.
    TerminalSkriptNichtAngelegt,
    /// `operationen::kopiermeldung` fuer einen Pfad; `{pfad}`.
    PfadKopiert,
    /// `kopiermeldung` fuer mehrere Pfade; `{n}`.
    PfadeKopiert,
    /// `operationen::nichts_betroffen`; `{nennform}` ist eine der
    /// `Nennform…`.
    NichtsBetroffen,
    /// `nichts_zu_kopieren`: die Nennform in `NichtsBetroffen`.
    NennformZuKopieren,
    /// `nichts_zu_oeffnen`.
    NennformZuOeffnen,
    /// `nichts_zu_packen`.
    NennformZuPacken,
    /// `nichts_anzuzeigen`.
    NennformAnzuzeigen,
    /// `nichts_zu_duplizieren`.
    NennformZuDuplizieren,
    /// `operationen::nichts_zu_teilen`.
    NichtsZuTeilen,
    /// `operationen::kein_archiv`.
    KeinArchiv,
    /// `operationen::mehrere_archive`.
    MehrereArchive,
    /// `operationen::kein_finder`.
    KeinFinder,
    /// `operationen::nichts_auszuwerfen`: unter den betroffenen Eintraegen
    /// steht kein bekannter Einhaengepunkt.
    NichtsAuszuwerfen,
    /// `operationen::auswurf_beginnt`; `{name}` ist der Name des
    /// Datentraegers.
    AuswurfBeginnt,
    /// `operationen::auswurf_laeuft_schon`: ein zweiter Klick, waehrend das
    /// System den Datentraeger noch aushaengt; `{name}` wie oben.
    AuswurfLaeuftSchon,
    /// `operationen::auswurf_erfolgt`; `{name}` wie oben.
    AuswurfErfolgt,
    /// `operationen::auswurf_gescheitert`; `{name}` wie oben, `{fehler}` ist
    /// der Wortlaut des Systems.
    AuswurfGescheitert,
    /// `operationen::ablage_weist_ab`.
    AblageWeistTextAb,
    /// `operationen::ablagemeldung` fuer einen Eintrag; `{name}`.
    AbgelegtEiner,
    /// `ablagemeldung` fuer mehrere Eintraege; `{n}`.
    AbgelegtMehrere,
    /// `ablagemeldung` nach `Dateiablage::Ausschneiden`; `{kopiert}` ist
    /// einer der zwei Saetze davor.
    AbgelegtAusgeschnitten,
    /// `operationen::verweise_abgewiesen`.
    AblageWeistVerweiseAb,
    /// `Einfuegehindernis::KeinText` in `operationen::einfuegen_abgewiesen`.
    EinfuegenKeinText,
    /// `Einfuegehindernis::Mehrzeilig`.
    EinfuegenMehrzeilig,
    /// `Einfuegehindernis::NichtsTragbar`.
    EinfuegenNichtsTragbar,
    /// `operationen::oeffnungsmeldung`: ein Eintrag uebergeben; `{name}`.
    UebergebenEiner,
    /// `oeffnungsmeldung`: mehrere uebergeben; `{n}`.
    UebergebenMehrere,
    /// `oeffnungsmeldung`: ein Eintrag abgewiesen; `{name}`.
    NichtAngenommenEiner,
    /// `oeffnungsmeldung`: mehrere abgewiesen; `{n}`, `{gesamt}`.
    NichtAngenommenMehrere,
    /// `oeffnungsmeldung`: beide Haelften; `{genommen}`, `{abgelehnt}`.
    UebergebenUndAbgelehnt,
    /// `operationen::keine_anwendung`.
    KeineAnwendung,
    /// `operationen::oeffnungsmeldung_an`: ein Eintrag; `{anwendung}`,
    /// `{name}`.
    UebergebenAnEiner,
    /// `oeffnungsmeldung_an`: mehrere; `{n}`, `{anwendung}`.
    UebergebenAnMehrere,
    /// `operationen::nicht_uebergeben`; `{anwendung}`.
    NichtUebergebenAn,
    /// `operationen::belegungsdatei_hat_zwei_schreiber`; `{datei}`.
    BelegungsdateiZweiSchreiber,
    /// `operationen::keine_belegungsdatei`; `{datei}`.
    BelegungsdateiFehltNoch,
    /// `operationen::belegungsdatei_ohne_ablageordner`; `{datei}`.
    BelegungsdateiOhneAblageordner,
    /// `auswahl::markierungsstand_text`; `{n}`, `{ordner}` (ein
    /// `Zahlwort::Ordner`), `{groesse}`.
    Markierungsstand,
    /// `loeschwarnung::endgueltig_frage_und_erlaeuterung`: der erste Absatz
    /// der Erlaeuterung, der sagt, dass der Ort keinen Papierkorb hat und das
    /// Loeschen nicht zurueckzunehmen ist; `{ordner}`.
    LoeschenEndgueltigAus,
    /// `loeschwarnung::endgueltig_frage_und_erlaeuterung` im unklaren Fall:
    /// der erste Absatz der Erlaeuterung, der sagt, dass KRK nicht feststellen
    /// konnte, ob der Ort einen Papierkorb hat, und dass endgueltig geloescht
    /// wird; `{ordner}`.
    LoeschenEndgueltigUngewissAus,
    /// `Warngrund::Unentscheidbar`: die Fuegung in der Loeschfrage und in der
    /// Erlaeuterung.
    WarngrundUnentscheidbar,
    /// `Warngrund::Netzlaufwerk`.
    WarngrundNetzlaufwerk,
    /// `Warngrund::Cloudort`.
    WarngrundCloudort,
    /// `Warngrund::AusserhalbBenutzerordner`.
    WarngrundAusserhalbBenutzerordner,
    /// `Warngrund::ImBenutzerordner`.
    WarngrundImBenutzerordner,
    /// `Warngrund::Arbeitsbaum`.
    WarngrundArbeitsbaum,
    /// `Warngrund::Umfang(GenauDieSchwelle)`; nennt die Zahl aus
    /// `loeschwarnung::SCHWELLE`, und eine Zusicherung beim Uebersetzen haelt
    /// beide in jeder Sprache aneinander.
    WarngrundGenauDieSchwelle,
    /// `Warngrund::Umfang(MehrAlsDieSchwelle)`; ebenso.
    WarngrundMehrAlsDieSchwelle,
    /// `loeschwarnung::frage_und_erlaeuterung`: der erste Satz der
    /// Erlaeuterung; `{ordner}`.
    LoeschenGeraeumtAus,
    /// `frage_und_erlaeuterung`: der Absatz mit den uebrigen Gruenden;
    /// `{gruende}`.
    LoeschenAusserdem,
    /// `frage_und_erlaeuterung`: der Absatz zu den Ordnern; `{ordner}` (ein
    /// `Zahlwort::Ordner`).
    LoeschenDarunterOrdner,
    /// Ein Anlass trifft auf ein stehendes Blatt und verfaellt: eine abgewiesene
    /// Taste, oder die Antwort eines Fadens, die ein weiteres Blatt oeffnen wuerde.
    BlattSteht,
    /// `pfadeingabe::pruefen`; `{pfad}`.
    PfadNichtAbsolut,
    /// `pfadeingabe::pruefen`; `{pfad}`, `{fehler}`.
    PfadGibtEsNicht,
    /// `pfadeingabe::pruefen`; `{pfad}`, `{fehler}`.
    PfadNichtLesbar,
    /// `pfadeingabe::pruefen`; `{pfad}`.
    PfadInKeinemOrdner,
    /// `werkseinstellungen::schaltflaeche`: die ausloesende Schaltflaeche.
    WerksSchaltflaeche,
    /// `werkseinstellungen::rueckfrage`: der Satz, dass der Notizordner
    /// bleibt, als `{notizordner}` in `WerksErlaeuterung`.
    WerksNotizordnerBleibt,
    /// `werkseinstellungen::rueckfrage`: die Frage.
    WerksFrage,
    /// `werkseinstellungen::rueckfrage`: die Erlaeuterung; `{notizordner}`.
    WerksErlaeuterung,
    /// `werkseinstellungen::rueckfrage`: der Absatz bei eigener
    /// `keymap.toml`.
    WerksEigeneZuweisungen,
    /// `tabs::wunschmeldung` fuer `Wunschausgang::Ausgefiltert`; `{name}`.
    TabAusgefiltert,
    /// `tabs::wunschmeldung` fuer `Wunschausgang::Fehlt`; `{name}`.
    TabNichtMehrDa,
    /// `tabs::lesemeldungen_einziehen`: ein Lesevorgang mit Fehler;
    /// `{ordner}`, `{fehler}`.
    TabNichtVollstaendigGelesen,
    /// `Systempapierkorb::in_den_papierkorb`; `{pfad}`.
    PapierkorbKeinUtf8Pfad,
    /// Die Schaltflaeche, die ein meldendes Blatt schliesst: die
    /// Startmeldungen, die Abschlussliste und die Neuerungen; dazu die
    /// Schaltflaeche in der Rolle der Quicknote.
    BlattSchliessen,
    /// Die abbrechende Schaltflaeche jedes Blattes: `standardschaltflaechen`
    /// in `appkit/blaetter/mod.rs`, das Konfliktblatt, die Loeschrueckfrage,
    /// das Suchblatt und die Nachfrage vor dem Verlust eines ungesicherten
    /// Standes.
    BlattAbbrechen,
    /// Die Schaltflaeche „Umbenennen“: im Konfliktblatt, als bestaetigende
    /// Schaltflaeche des Stapel-Umbenennens und im Namensblatt beim Umbenennen
    /// eines Lesezeichens.
    BlattUmbenennen,
    /// Die Beschriftung des Suchfeldes im Suchblatt und im Stapel-Umbenennen.
    BlattFeldSuchenNach,
    /// Die Beschriftung des Ersatzfeldes in denselben zwei Blaettern.
    BlattFeldErsetzenDurch,
    /// `konflikt::schaltflaechen`: die ueberspringende Schaltflaeche bei
    /// mehreren Zielen.
    KonfliktUeberspringen,
    /// `konflikt::ersetzungsbeschriftung` fuer `Ersetzungsweg::Papierkorb`.
    KonfliktInDenPapierkorbUndErsetzen,
    /// `ersetzungsbeschriftung` fuer `Ersetzungsweg::Endgueltig`.
    KonfliktEndgueltigLoeschenUndErsetzen,
    /// `konflikt::tastenhinweis` bei genau einem Ziel; die Tastennamen
    /// bleiben in jeder Sprache.
    KonfliktTastenhinweisEinZiel,
    /// `tastenhinweis` bei mehreren Zielen.
    KonfliktTastenhinweisMehrereZiele,
    /// `konflikt::zeigen`: die Kopfzeile des Blattes; `{name}`.
    KonfliktFrage,
    /// `konflikt::zeigen`: die Erlaeuterung; `{quelle}`, `{ziel}`,
    /// `{hinweis}` (ein `KonfliktTastenhinweis…`).
    KonfliktErlaeuterung,
    /// `konflikt::zeigen`: das Kaestchen „fuer alle weiteren uebernehmen“.
    KonfliktFuerAlleWeiteren,
    /// `loeschbestaetigung::zeigen`: die Erlaeuterung samt dem Satz zu den
    /// Tasten; `{erlaeuterung}` ist der Text aus `loeschwarnung`.
    LoeschblattErlaeuterung,
    /// `neuerungen::frage`: die Kopfzeile des Blattes auf Abruf.
    NeuerungenBlattFrage,
    /// `ortwahl::zeigen`: die bestaetigende Schaltflaeche des Ordnerdialogs.
    OrtwahlWaehlen,
    /// `ortwahl::zeigen`: die Zeile ueber der Ordnerliste.
    OrtwahlFrage,
    /// `pin::hinweis`: der Text unter der Frage des PIN-Blattes.
    PinHinweis,
    /// `Anwendungsdelegierter::geheimnisschritt`: die Frage vor dem Verschluesseln einer Datei im Klartext; `{name}`.
    GeheimnisFrageVerschluesseln,
    /// Dieselbe Frage: was geschieht.
    GeheimnisVerschluesselnErlaeuterung,
    /// Der Zusatz dazu, wenn weitere harte Verweise auf die Datei zeigen.
    GeheimnisVerschluesselnWeitereNamen,
    /// Dieselbe Frage: die bestaetigende Schaltflaeche.
    GeheimnisVerschluesselnKnopf,
    /// `geheimnisgang::Umstellweg::meldung` nach dem Verschluesseln einer Datei im Klartext; `{pfad}`.
    GeheimnisJetztVerschluesselt,
    /// Dieselbe Stelle fuer eine Datei, die eine eigene PIN hatte; `{pfad}`.
    GeheimnisJetztGemeinsam,
    /// `Geheimnisgang::weiter`: beim Umstellen eine PIN, die nicht die gemeinsame ist.
    GeheimnisGemeinsamePinFalsch,
    /// `Geheimnisgang::nach_dem_lesen`: die PIN stimmt, die Pruefung des Inhalts nicht.
    GeheimnisInhaltVeraendert,
    /// `Geheimnisgang::nicht_umgestellt`: die Datei ist nicht mehr da.
    GeheimnisInzwischenFort,
    /// `Geheimnisgang::nicht_umgestellt`: die Datei hat sich waehrenddessen geaendert.
    GeheimnisInzwischenGeaendert,
    /// `Geheimnisgang::nicht_umgestellt`: das Schreiben ist gescheitert; `{grund}`.
    GeheimnisNichtVerschluesselt,
    /// `Geheimnisgang::weiter`: der Arbeitsfaden entstand nicht oder brach ab; `{grund}`.
    GeheimnisVorgangAbgebrochen,
    /// `geheimnisgang::mit_eigener_pin`: die Datei des Notizordners ist offen, die gemeinsame PIN ungeprueft; `{grund}`.
    GeheimnisMitEigenerPin,
    /// `geheimnisgang::bezugsgrund`: die Datei im Notizordner ist nicht erreichbar.
    GeheimnisNotizdateiNichtErreichbar,
    /// `geheimnisgang::bezugsgrund`: die Datei im Notizordner ist nicht lesbar oder beschaedigt; `{grund}`.
    GeheimnisNotizdateiNichtLesbar,
    /// `Anwendungsdelegierter::registergrund`: es gibt keinen Ablageordner.
    GeheimnisOhneAblageordner,
    /// `Anwendungsdelegierter::registergrund`: die Sperre der Ablage ist nicht zu nehmen; `{fehler}`.
    GeheimnisAblageGesperrt,
    /// `Anwendungsdelegierter::registergrund`: `protected.toml` ist nicht zu lesen; `{fehler}`.
    GeheimnisAblageNichtLesbar,
    /// `Anwendungsdelegierter::registergrund`: `protected.toml` ist nicht zu schreiben; `{fehler}`.
    GeheimnisAblageNichtGeschrieben,
    /// `Anwendungsdelegierter::geheimnisort_eintragen`: der Ort einer geoeffneten Datei ging nicht in `protected.toml`; `{pfad}`, `{grund}`.
    GeheimnisOrtNichtGemerkt,
    /// `pin::hinweis` fuer `Pinform::Festlegen` und `Pinform::Eingeben`; `{hinweis}` ist `PinHinweis`.
    PinHinweisGemeinsam,
    /// `pin::hinweis` fuer `Pinform::Gemeinsame`.
    PinHinweisDateiMitEigener,
    /// `pin::hinweis` fuer `Pinform::Fruehere`.
    PinHinweisFruehere,
    /// `pin::hinweis` fuer `Pinform::Aendern`; `{hinweis}` ist `PinHinweis`.
    PinHinweisAendern,
    /// `pin::frage` fuer `Pinform::Gemeinsame`.
    PinFrageGemeinsame,
    /// `pin::frage` fuer `Pinform::Fruehere`.
    PinFrageFruehere,
    /// `Editorbereich::pinwechsel`: die neue PIN ging nicht in `protected.toml`; `{grund}`, `{bleibt}` ist `PinBleibt`.
    PinRegisterNichtGeschrieben,
    /// `Anwendungsdelegierter::pinwechsel_eintragen`: die gehaltene Datei
    /// haengt nicht an der PIN, die KRK als gemeinsame kennt.
    PinErstNeuOeffnen,
    /// `pin::abweichung`: die zweite Eingabe weicht von der ersten ab.
    PinAbweichung,
    /// `pin::frage` fuer `Pinform::Festlegen`.
    PinFrageFestlegen,
    /// `pin::frage` fuer `Pinform::Eingeben`.
    PinFrageEingeben,
    /// `pin::frage` fuer `Pinform::Aendern`.
    PinFrageAendern,
    /// `pin::bestaetigen` fuer `Pinform::Festlegen`.
    PinBestaetigenFestlegen,
    /// `pin::bestaetigen` fuer `Pinform::Eingeben`.
    PinBestaetigenEingeben,
    /// `pin::bestaetigen` fuer `Pinform::Aendern`.
    PinBestaetigenAendern,
    /// `pin::beschriftungen`: das Feld der neuen PIN.
    PinFeldNeuePin,
    /// `pin::beschriftungen`: das Feld der Wiederholung.
    PinFeldWiederholen,
    /// `pin::beschriftungen`: das eine Feld beim Eingeben.
    PinFeldPin,
    /// `pin::beschriftungen`: das Feld der alten PIN beim Aendern.
    PinFeldAltePin,
    /// `stapelumbenennen::Spalte::titel` fuer `Spalte::Alt`.
    StapelSpalteBisher,
    /// `Spalte::titel` fuer `Spalte::Neu`.
    StapelSpalteNeu,
    /// `Spalte::titel` fuer `Spalte::Grund`.
    StapelSpalteHinweis,
    /// `stapelumbenennen::zeigen`: die Erlaeuterung unter der Frage.
    StapelErlaeuterung,
    /// `stapelumbenennen::beigabe_bauen`: das Feld des Startwerts.
    StapelFeldNummerAb,
    /// `beigabe_bauen`: das Feld der Stellenzahl.
    StapelFeldStellen,
    /// `stapelumbenennen::zusammenfassung` ohne Kollision; `{eintraege}` (ein
    /// `Zahlwort::StapelEintraege`), `{umzubenennen}` (gruppierte Zahl).
    StapelZusammenfassungOhneKollisionen,
    /// `zusammenfassung` mit Kollisionen; `{eintraege}`, `{umbenannt}` (ein
    /// `Zahlwort::StapelWerdenUmbenannt`), `{stehend}` (ein
    /// `Zahlwort::StapelBleibenStehen`).
    StapelZusammenfassungMitKollisionen,
    /// `suche::schaltflaechen`: die Schaltflaeche auf der Eingabetaste.
    SucheWeitersuchen,
    /// `suche::schaltflaechen`: die ersetzende Schaltflaeche.
    SucheErsetzen,
    /// `suche::schaltflaechen`: die Schaltflaeche, die alle Treffer ersetzt.
    SucheAlleErsetzen,
    /// `suche::zeigen`: der Satz, der die Kombinationen mit Zusatztaste nennt.
    SucheErlaeuterung,
    /// `suche::zeigen`: die Kopfzeile des Blattes.
    SucheFrage,
    /// `ungesichert::schaltflaechen`: die sichernde Schaltflaeche.
    UngesichertSichern,
    /// `ungesichert::schaltflaechen`: die verwerfende Schaltflaeche.
    UngesichertVerwerfen,
    /// `ungesichert::zeigen`: die Kopfzeile; `{name}`.
    UngesichertFrage,
    /// `ungesichert::zeigen`: die Erlaeuterung; `{pfad}`.
    UngesichertErlaeuterung,
    /// `fremdaenderung::schaltflaechen`: die Schaltflaeche, die den Stand
    /// verwirft und die Fassung der Platte laedt.
    FremdaenderungNeuLaden,
    /// `fremdaenderung::schaltflaechen`: die Schaltflaeche, die die Fassung
    /// der Platte mit dem Stand ueberschreibt.
    FremdaenderungUeberschreiben,
    /// `fremdaenderung::zeigen`: die Kopfzeile; `{name}`.
    FremdaenderungFrage,
    /// `fremdaenderung::zeigen`: die Erlaeuterung; `{pfad}`.
    FremdaenderungErlaeuterung,
    /// `zeilennummer::zeigen`: die Kopfzeile des Blattes.
    ZeilennummerFrage,
    /// `zeilennummer::zeigen`: die bestaetigende Schaltflaeche.
    ZeilennummerSpringe,
    /// `pfadeingabe::zeigen` (das Blatt): die Kopfzeile.
    PfadeingabeFrage,
    /// `pfadeingabe::zeigen` (das Blatt): die bestaetigende Schaltflaeche.
    PfadeingabeGehe,
    /// `hinweis::zeigen`: die eine Schaltflaeche des modalen Hinweises.
    HinweisOk,
    /// `Suchlauf::meldung` im Editor: ein angesteuerter Treffer; `{nummer}`
    /// und `{anzahl}`.
    EditorTrefferVon,
    /// `Suchlauf::meldung`: kein Treffer fuer `{text}`.
    EditorKeinTrefferFuer,
    /// `Suchlauf::meldung`: die Treffer sind erschoepft.
    EditorKeinWeitererTrefferFuer,
    /// Der Satzschluss jeder Abweisung von „PIN aendern“ im Editormodell,
    /// als `{bleibt}` in jedem `Pin…`-Satz, der ihn traegt.
    PinBleibt,
    /// `Pinwechsel::starten`: kein Faden fuer die Ableitung; `{fehler}` ist
    /// der Systemtext, `{bleibt}` der Satzschluss.
    PinNichtAbleitbarGrund,
    /// `Editormodell::textmarke_verweigert`: `cmd+d` an `secrets.txt`.
    EditorKeineTextmarkeInGeheimnissen,
    /// `Editormodell::oeffnen`: `secrets.txt` ohne PIN, als Grund hinter
    /// „laesst sich nicht im Editor oeffnen“.
    EditorOhnePin,
    /// `geheimnisse_lesen` bei `Lesehindernis::ZuGross`.
    EditorGeheimnisseZuGross,
    /// `geheimnisse_lesen` bei `Lesehindernis::Deskriptormangel`.
    EditorGeheimnisseKeinDateizugriff,
    /// `geheimnisse_lesen` bei `Lesehindernis::Fehler`.
    EditorGeheimnisseNichtLesbar,
    /// `Editormodell::sichern`: die Datei hat sich von aussen geaendert;
    /// `{pfad}`.
    EditorFremdGeaendertNichtUeberschrieben,
    /// `Editormodell::sichern`: ein Klartextstand fuer `secrets.txt`.
    EditorVerschluesseltKeinKlartext,
    /// `Editormodell::sichern`: das Schreiben ist gescheitert; `{pfad}`,
    /// `{fehler}`.
    EditorNichtGesichert,
    /// `Editormodell::fremde_aenderung_melden`: die Datei hat sich von aussen
    /// geaendert; `{pfad}`.
    EditorFremdGeaendert,
    /// `Editormodell::pin_aenderung_pruefen`: keine Datei gehalten; `{bleibt}`.
    PinKeineDatei,
    /// `pin_aenderung_pruefen`: die Datei traegt noch keinen Kopf; `{pfad}`.
    PinNochNichtGesichert,
    /// `pin_aenderung_pruefen`: ein Wechsel laeuft schon.
    PinWirdSchonGeaendert,
    /// `pin_aenderung_pruefen` und `umschluesselung_bauen`: die Datei hat sich von
    /// aussen geaendert; `{pfad}`, `{bleibt}`.
    PinFremdGeaendert,
    /// `Editormodell::pin_aendern`: die Datei ist nicht verschluesselt;
    /// `{pfad}`, `{bleibt}`.
    PinNichtVerschluesselt,
    /// `pin_aendern`: die alte PIN stimmt nicht; `{bleibt}`.
    PinAlteStimmtNicht,
    /// `pinwechsel_einziehen`: der Faden ist ohne Antwort geendet; `{bleibt}`.
    PinNichtAbleitbar,
    /// `pinwechsel_einziehen`: ein Grund des Tresors mit dem Satzschluss;
    /// `{grund}`, `{bleibt}`.
    PinGrundBleibt,
    /// `umschluesselung_bauen`: ein Grund des Tresors zu einer Datei; `{pfad}`,
    /// `{grund}`, `{bleibt}`.
    PinDateiGrundBleibt,
    /// `umschluesselung_bauen`: der Editor haelt inzwischen eine andere Datei;
    /// `{pfad}`, `{bleibt}`.
    PinNichtMehrOffen,
    /// `umschluesselung_bauen`: der Schutz ist inzwischen Klartext; `{pfad}`,
    /// `{bleibt}`.
    PinNichtMehrEntsperrt,
    /// `umschluesselung_bauen`: die Datei laesst sich nicht lesen; `{pfad}`,
    /// `{bleibt}`.
    PinNichtLesbar,
    /// `umschluesselung_bauen`: der Klartext ist kein Text; `{pfad}`, `{bleibt}`.
    PinNichtAlsTextLesbar,
    /// `pinwechsel_einziehen`: das Schreiben ist gescheitert; `{pfad}`, `{fehler}`,
    /// `{bleibt}`.
    PinNichtGeschrieben,
    /// `Editormodell::pinwechsel_einziehen`: die gehaltene Datei liess sich
    /// nicht schreiben, und die fruehere gemeinsame PIN nicht wiederherstellen;
    /// `{pfad}`, `{fehler}`.
    PinNichtZurueckgenommen,
    /// „PIN ändern“, waehrend KRK auf einem Arbeitsfaden an einer
    /// `secrets.txt` arbeitet.
    PinWartetAufTresorgang,
    /// „PIN ändern“, waehrend die vorige Aenderung noch Dateien umstellt;
    /// `{pfad}` ist die, auf die gewartet wird.
    PinUmstellungLaeuft,
    /// `pinumstellung::Bericht`: ein Laufwerk antwortet noch nicht;
    /// `{umgestellt}` ist `Zahlwort::PinDateienUmgestellt`, `{pfade}`.
    PinUmstellungWartet,
    /// Das Blatt nach „PIN ändern“ ueber die Dateien, die nicht unter der
    /// neuen PIN liegen; `{liste}`.
    PinNichtUmgestelltErlaeuterung,
    /// Der naechste Satz desselben Absatzes, wenn eine verschluesselte
    /// darunter ist.
    PinNichtUmgestelltNaechstesOeffnen,
    /// Der Zusatz dazu, wenn die Datei des Notizordners darunter ist.
    PinNotizdateiNichtUmgestellt,
    /// Der Grund in jener Liste: der Ordner oder das Laufwerk fehlt.
    PinUmstellungOrdnerFehlt,
    /// Der Grund in jener Liste: die Datei liegt im Klartext da.
    PinUmstellungUnverschluesselt,
    /// Der Grund in jener Liste: von aussen geaendert.
    PinUmstellungVeraendert,
    /// Der Grund in jener Liste: weder die alte noch die neue PIN passt.
    PinUmstellungAnderePin,
    /// F4 auf eine `secrets.txt` oder eine Verbindung, waehrend „PIN ändern“
    /// ableitet; `{pfad}`.
    GeheimnisPinWechselt,
    /// Dasselbe, waehrend die Datei auf die neue PIN umgestellt wird;
    /// `{pfad}`.
    GeheimnisInUmstellung,
    /// `Editormeldung::MarkenstelleGeaendert` bei `Zeilenlage::Getroffen`:
    /// der Teilsatz `{wohin}`; `{zeile}`.
    EditorMarkeFuehrtAufZeile,
    /// `Editormeldung::MarkenstelleGeaendert` bei `Zeilenlage::VorDerErsten`
    /// und `Editormeldung::ZeileVorDerErsten`.
    EditorZeilenZaehlenAbEins,
    /// `Editormeldung::MarkenstelleGeaendert` bei
    /// `Zeilenlage::HinterDerLetzten`; `{zeile}`.
    EditorKeineZeileMehr,
    /// `Editormeldung::MarkenstelleGeaendert`: der Satz um `{wohin}`.
    EditorMarkenstelleGeaendert,
    /// `Editormeldung::Gesichert`; `{pfad}`.
    EditorGesichert,
    /// `Editormeldung::KeineZeilennummer`; `{eingabe}`.
    EditorKeineZeilennummer,
    /// `Editormeldung::KeineSuche`.
    EditorKeineSuche,
    /// `Editormeldung::Ersetzt` mit 0; die Formen ab 1 traegt
    /// `Zahlwort::EditorTrefferErsetzt`.
    EditorKeinTrefferErsetzt,
    /// `Editormeldung::PinGeaendert`; `{pfad}`.
    EditorPinGeaendert,
    /// `Editormeldung::QuicknoteLeer`.
    QuicknoteLeer,
    /// `Editormeldung::QuicknoteNichtKopiert`.
    QuicknoteNichtKopiert,
    /// `Editormeldung::QuicknoteZuGross`.
    QuicknoteZuGross,
    /// `Editormeldung::ProtokolltextLeer`: „Kopieren“ vor einer leeren
    /// Protokolldatei aus `minutes/`.
    ProtokolltextLeer,
    /// `Editormeldung::ProtokolltextNichtKopiert`.
    ProtokolltextNichtKopiert,
    /// `Editorbereich::textmarke_verweigert` bei offener Quicknote.
    QuicknoteKeineTextmarken,
    /// Die Schaltflaeche „Leeren“ in der Rolle der Quicknote.
    QuicknoteLeeren,
    /// Die Schaltflaeche „Kopieren“ in der Rolle der Quicknote; ein eigener
    /// Schluessel neben `VorgangsartKopieren`, weil die Ueberschrift eines
    /// laufenden Vorgangs in Englisch ein anderes Wort traegt.
    QuicknoteKopieren,
    /// Die Schaltflaeche „Singlestrip“ der Quicknote; ein Name, in jeder Sprache
    /// derselbe (Entscheidung 13 des Plans der Quicknote-Sicherung).
    QuicknoteSinglestrip,
    /// Die Schaltflaeche „Format“ der Quicknote; ein Name wie „Singlestrip“.
    QuicknoteFormat,
    /// Singlestrip hat am Text nichts geaendert.
    QuicknoteSinglestripUnveraendert,
    /// Format hat am Text nichts geaendert.
    QuicknoteFormatUnveraendert,
    /// Die Sicherung der Quicknote findet den Notizordner nicht; `{ort}`.
    QuicknoteOrdnerFehlt,
    /// Die Sicherung der Quicknote hat keinen Notizordner, weil das System
    /// kein Benutzerverzeichnis nennt.
    QuicknoteKeinNotizordner,
    /// `quicknote.txt` wurde von aussen geaendert; die Sicherung ist gesperrt.
    QuicknoteFremdGeaendert,
    /// `quicknote.txt` liess sich nicht lesen; `{grund}`, die Sicherung ist
    /// gesperrt.
    QuicknoteNichtGelesen,
    /// Das Sichern der Quicknote ist gescheitert; `{fehler}` vom System.
    QuicknoteNichtGesichert,
    /// Grund zu `QuicknoteNichtGelesen`: `Lesehindernis::ZuGross`.
    QuicknoteGrundZuGross,
    /// Grund zu `QuicknoteNichtGelesen`: kein gueltiges UTF-8.
    QuicknoteGrundKeinText,
    /// Grund zu `QuicknoteNichtGelesen`: `Lesehindernis::Fehler` und die
    /// zwei unter `Laden` unerreichbaren Gruende.
    QuicknoteGrundLesefehler,
    /// `Eintragsantwort::KeineTabelle` in der Aufgabentabelle.
    EintragKeineAufgabentabelle,
    /// `Eintragsantwort::KeineTabelle` in der Geheimnistabelle. Die Familie
    /// `EintragGeheimnis…` hiess bis zum 261111 `EintragNotiz…` und sprach von
    /// der Notiz; seit die Notiztabelle gefallen ist, spricht sie vom Eintrag.
    EintragKeineGeheimnistabelle,
    /// `Eintragsantwort::KeinEintragGewaehlt`, Aufgaben.
    EintragKeineAufgabeGewaehlt,
    /// `Eintragsantwort::KeinEintragGewaehlt`, Geheimnisse.
    EintragKeinGeheimnisGewaehlt,
    /// `Eintragsantwort::Hinzugefuegt`, Aufgaben.
    EintragAufgabeHinzugefuegt,
    /// `Eintragsantwort::Hinzugefuegt`, Geheimnisse.
    EintragGeheimnisHinzugefuegt,
    /// `Eintragsantwort::BearbeitungBegonnen`, Aufgaben.
    EintragAufgabeBearbeitung,
    /// `Eintragsantwort::BearbeitungBegonnen`, Geheimnisse.
    EintragGeheimnisBearbeitung,
    /// `Eintragsantwort::Uebernommen`, Aufgaben.
    EintragAufgabeUebernommen,
    /// `Eintragsantwort::Uebernommen`, Geheimnisse.
    EintragGeheimnisUebernommen,
    /// `Eintragsantwort::Abgehakt`, Aufgaben.
    EintragAufgabeAbgehakt,
    /// `Eintragsantwort::Abgehakt` und `WiederOffen` in der Geheimnistabelle.
    EintragGeheimnisOhneKaestchen,
    /// `Eintragsantwort::UeberschriftOhneKaestchen`: abgehakt werden sollte
    /// eine Ueberschrift der Aufgabentabelle.
    EintragUeberschriftOhneKaestchen,
    /// `Eintragsantwort::WiederOffen`, Aufgaben.
    EintragAufgabeWiederOffen,
    /// `Eintragsantwort::Verschoben`, Aufgaben.
    EintragAufgabeVerschoben,
    /// `Eintragsantwort::Verschoben`, Geheimnisse.
    EintragGeheimnisVerschoben,
    /// `Eintragsantwort::SchonOben`, Aufgaben.
    EintragAufgabeSchonOben,
    /// `Eintragsantwort::SchonOben`, Geheimnisse.
    EintragGeheimnisSchonOben,
    /// `Eintragsantwort::SchonUnten`, Aufgaben.
    EintragAufgabeSchonUnten,
    /// `Eintragsantwort::SchonUnten`, Geheimnisse.
    EintragGeheimnisSchonUnten,
    /// `Eintragsantwort::Geloescht`, Aufgaben.
    EintragAufgabeGeloescht,
    /// `Eintragsantwort::Geloescht`, Geheimnisse.
    EintragGeheimnisGeloescht,
    /// `Eintragsantwort::ZelleBleibt`, jede Tabelle.
    EintragZelleBleibt,
    /// `Eintragsantwort::MitEscUebernommen`, Aufgaben.
    EintragAufgabeMitEscUebernommen,
    /// `Eintragsantwort::MitEscUebernommen`, Geheimnisse.
    EintragGeheimnisMitEscUebernommen,
    /// `Eintragsantwort::KeineTabelle`, Tabelle einer CSV.
    EintragKeineTrenntexttabelle,
    /// `Eintragsantwort::KeinEintragGewaehlt`, Tabelle einer CSV.
    EintragKeineZeileGewaehlt,
    /// `Eintragsantwort::Hinzugefuegt`, Tabelle einer CSV.
    EintragZeileHinzugefuegt,
    /// `Eintragsantwort::BearbeitungBegonnen`, Tabelle einer CSV.
    EintragZelleBearbeitung,
    /// `Eintragsantwort::Uebernommen`, Tabelle einer CSV.
    EintragZelleUebernommen,
    /// `Eintragsantwort::Abgehakt` und `WiederOffen` in der Tabelle einer CSV.
    EintragZeileOhneKaestchen,
    /// `Eintragsantwort::Verschoben`, Tabelle einer CSV.
    EintragZeileVerschoben,
    /// `Eintragsantwort::SchonOben`, Tabelle einer CSV.
    EintragZeileSchonOben,
    /// `Eintragsantwort::SchonUnten`, Tabelle einer CSV.
    EintragZeileSchonUnten,
    /// `Eintragsantwort::Geloescht`, Tabelle einer CSV.
    EintragZeileGeloescht,
    /// `Eintragsantwort::MitEscUebernommen`, Tabelle einer CSV.
    EintragZelleMitEscUebernommen,
    /// `Editormeldung::Trennzeichen`: das Trennzeichen einer eben geoeffneten CSV oder TSV im Editor; `{trennzeichen}`, `{herkunft}`.
    TrenntextTrennzeichen,
    /// `trenntext::Herkunft::Endung` im Satz `TrenntextTrennzeichen`.
    TrennzeichenHerkunftEndung,
    /// `trenntext::Herkunft::SepZeile` im Satz `TrenntextTrennzeichen`.
    TrennzeichenHerkunftSepZeile,
    /// `trenntext::Herkunft::Gleichmass` im Satz `TrenntextTrennzeichen`.
    TrennzeichenHerkunftGleichmass,
    /// `trenntext::Herkunft::Vorgabe` im Satz `TrenntextTrennzeichen`.
    TrennzeichenHerkunftVorgabe,
    /// `trenntext::Herkunft::Gewechselt` im Satz `TrenntextTrennzeichen`.
    TrennzeichenHerkunftGewechselt,
    /// `Verweigerung::Unterminiert`: die CSV bleibt in der Rohansicht des Editors; `{zeile}`.
    TrenntextUnterminiert,
    /// `Verweigerung::ZuVieleSpalten`: die CSV bleibt in der Rohansicht des Editors; `{spalten}`, `{hoechstens}`.
    TrenntextZuVieleSpalten,
    /// Die Vorschau statt des Inhalts von `secrets.txt`.
    VorschauGeheimnishinweis,
    /// Die Vorschau statt des Inhalts einer `secrets.txt` in einem Archiv, wo F4
    /// nicht wirkt.
    VorschauGeheimnishinweisArchiv,
    /// Der Titel eines leeren Vorschautabs in der Tableiste.
    VorschautabLeer,
    /// Der Titel des Vorschautabs, der die Zwischenablage zeigt.
    VorschautabZwischenablage,
    /// `Vorschaumodell::zwischenablage_anzeigen`: die Zwischenablage traegt
    /// weder Text noch Bild.
    VorschauZwischenablageLeer,
    /// `zu_gross_text`: ein Bild der Zwischenablage ueber der Bildgrenze;
    /// `{groesse}` und `{grenze}` in MB.
    VorschauBildZuGross,
    /// `jsonzeilen::aufbereiten`: die Markierung hinter der Trennzeile eines
    /// Datensatzes, der kein gueltiges JSON ist.
    VorschauJsonzeileUngueltig,
    /// `jsonzeilen::aufbereiten`: die Datei aus JSON-Zeilen ist groesser als
    /// die Lesegrenze der Vorschau und erscheint gekuerzt; `{grenze}` in MB.
    VorschauJsonzeilenGekuerzt,
    /// `trenntextvorschau::aufbereiten`: die Kopfzeile ueber der Tabelle einer
    /// CSV- oder TSV-Datei; `{trennzeichen}` ist der Name des Trennzeichens,
    /// `{zeilen}` und `{spalten}` die Mengenangaben dazu.
    TrenntextKopfzeile,
    /// Dieselbe Kopfzeile, wenn die Datei groesser ist als die Lesegrenze und
    /// am letzten vollstaendigen Satz gekuerzt erscheint; dazu `{grenze}` in
    /// MB.
    TrenntextKopfzeileGekuerzt,
    /// `trenntextvorschau::aufbereiten_aus`: die Kopfzeile ueber einer Tabelle
    /// einer SQLite-Datenbank in der Vorschau; `{zeilen}` sind die gezeigten
    /// (und, weichen sie ab, die gesamten) Zeilen, `{spalten}` die Spalten.
    SqliteTabelleKopfzeile,
    /// Dieselbe Kopfzeile, wenn die TSV der Tabelle groesser ist als die
    /// Lesegrenze und am letzten vollstaendigen Satz gekuerzt erscheint; dazu
    /// `{grenze}` in MB.
    SqliteTabelleKopfzeileGekuerzt,
    /// Der Name des Trennzeichens Komma einer CSV-Datei.
    TrennzeichenKomma,
    /// Der Name des Trennzeichens Semikolon.
    TrennzeichenSemikolon,
    /// Der Name des Trennzeichens Tabulator.
    TrennzeichenTabulator,
    /// `Trenntextantwort::SpalteEingefuegt`: eine leere Spalte steht links
    /// der Auswahl der Tabelle einer CSV.
    TrenntextSpalteEingefuegt,
    /// `Trenntextantwort::SpalteAngehaengt`: eine leere Spalte steht hinter
    /// der letzten.
    TrenntextSpalteAngehaengt,
    /// `Trenntextantwort::LetzteSpalte`: die Auswahl umfasst jede Spalte, und
    /// geloescht ist nichts.
    TrenntextLetzteSpalte,
    /// `Trenntextantwort::BereichEingefuegt`: ein Block aus der
    /// Zwischenablage steht ab der Auswahl; `{zeilen}` und `{spalten}` sind
    /// die Mengenangaben dazu.
    TrenntextBereichEingefuegt,
    /// `Trenntextantwort::AblageOhneText`: die Zwischenablage traegt keinen
    /// Text fuer die Tabelle.
    TrenntextAblageOhneText,
    /// `Trenntextantwort::NichtsGeaendert`: die Handlung haette nichts
    /// geaendert.
    TrenntextNichtsGeaendert,
    /// `Trenntextantwort::TrennzeichenFest`: eine TSV-Datei trennt fest mit
    /// dem Tabulator.
    TrenntextTrennzeichenFest,
    /// `Trenntextantwort::ZuBreit`: die Handlung truege die Tabelle ueber die
    /// Spaltengrenze; `{spalten}`, `{hoechstens}`.
    TrenntextZuBreit,
    /// `vorschaumodell::laden`: der Eintrag liess sich nicht lesen; `{pfad}`,
    /// `{fehler}`.
    VorschauNichtLesbar,
    /// `Vorschaufenster::metadaten_text`: die Datei liegt nur in der Cloud,
    /// und die Vorschau laedt sie gerade (`Cloudhinweis::Laedt`).
    VorschauCloudLaedt,
    /// `Vorschaufenster::metadaten_text`: die Datei liegt nur in der Cloud und
    /// ist groesser als die Grenze ihrer Leseart (`Cloudhinweis::ZuGross`);
    /// `{groesse}` und `{grenze}` sind fertig formatierte Groessenangaben.
    VorschauCloudZuGross,
    /// `Vorschaufenster::metadaten_text`: die Datei liegt nur in der Cloud,
    /// und das Laden ist gescheitert (`Cloudhinweis::NichtGeladen`).
    VorschauCloudNichtGeladen,
    /// `Vorschaufenster`: was ein leerer Tab statt einer leeren Flaeche sagt.
    VorschauLeertext,
    /// `Vorschaufenster::bild_zeigen`: `NSImage` liest die Daten der
    /// Zwischenablage nicht.
    VorschauBildNichtDarstellbar,
    /// `Vorschaufenster::metadaten_text`: die erste der sechs
    /// Metadatenzeilen; `{name}`.
    MetadatenName,
    /// Die zweite Metadatenzeile; `{pfad}`.
    MetadatenPfad,
    /// Die dritte Metadatenzeile; `{groesse}`.
    MetadatenGroesse,
    /// Die vierte Metadatenzeile; `{datum}`.
    MetadatenGeaendert,
    /// Die fuenfte Metadatenzeile; `{rechte}`.
    MetadatenRechte,
    /// Die sechste Metadatenzeile; `{typ}`. Die Zaehlzeilen des
    /// Default-Profils treten unmittelbar hinter sie.
    MetadatenTyp,
    /// `Anwendungsdelegierter::sitzung_laden`: die Startmeldung, wenn der
    /// Ablageordner nicht aufgeht; `{fehler}`.
    StartAblageordnerNichtGeoeffnet,
    /// Dieselbe Lage als `{ursache}` in `Text::OrtEinstellungenUngelesen`;
    /// `{fehler}`.
    OrtUrsacheAblageordnerNichtGeoeffnet,
    /// `sitzung_laden`: die Startmeldung, wenn die Schreibsperre der Ablage
    /// nicht zu nehmen ist; `{fehler}`.
    StartSchreibsperreNichtGenommen,
    /// Dieselbe Lage als `{ursache}` in `Text::OrtEinstellungenUngelesen`;
    /// `{fehler}`.
    OrtUrsacheSchreibsperreNichtGenommen,
    /// `Notizlage::default` in `krk-ui/src/heimgriff.rs`: die `{ursache}`,
    /// solange der Start `settings.toml` noch nicht gelesen hat.
    OrtUrsacheStartNochNichtGelesen,
    /// `leistenauswahl_vollziehen`: das Ziel eines Lesezeichens gibt es nicht
    /// mehr; `{name}`, `{pfad}`.
    LesezeichenZielFehlt,
    /// `lesezeichen_aendern`: die Schreibsperre der Ablage ist nicht zu
    /// nehmen; `{fehler}`.
    LesezeichenGesperrt,
    /// `lesezeichen_aendern`: das Lesezeichen steht nicht mehr so in der
    /// Datei, eine andere Instanz war schneller.
    LesezeichenVonAndererInstanzGeaendert,
    /// `lesezeichen_aendern`: das Schreiben ist gescheitert; `{fehler}`.
    LesezeichenNichtGesichert,
    /// Die Kopfzeile des Namensblattes beim Anlegen und beim Umbenennen eines
    /// Lesezeichens.
    LesezeichenNameFrage,
    /// `lesezeichen_anlegen_ausfuehren`: die Antwort nach dem Anlegen;
    /// `{name}`.
    LesezeichenAngelegt,
    /// `anlegeziel`, `sichern_ausfuehren` und `editorblatt_moeglich`: der
    /// Befehl braucht eine Datei im Editor, und er haelt keine.
    EditorHaeltKeineDatei,
    /// `ohne_tastenabgriff_beenden`: der Titel des modalen Hinweises.
    HinweisTastenabgriffTitel,
    /// `ohne_tastenabgriff_beenden`: der Text des modalen Hinweises.
    HinweisTastenabgriffText,
    /// `dateisystemwache_einrichten`: FSEvents liefert keinen Strom.
    OrdnerNichtBeobachtet,
    /// `ordner_der_datei_zeigen`: weder Editor noch Vorschau zeigen eine
    /// Datei.
    KeineAngezeigteDatei,
    /// `zum_bild_springen`: die Bildfolge hat ihr Foto noch nicht geladen.
    BildfolgeNochInVorbereitung,
    /// `ordner_angleichen`: das andere Dateifenster liess sich nicht
    /// einblenden.
    AngleichenFensterZuSchmal,
    /// `ordner_angleichen`: das andere Dateifenster zeigt den Ordner schon.
    AngleichenZeigtSchon,
    /// `ordner_angleichen`: das andere Dateifenster wurde eingeblendet und
    /// zeigt den Ordner schon.
    AngleichenEingeblendetZeigtSchon,
    /// `neuerungen_zeigen`: ohne Ablageordner gibt es nichts zu vergleichen.
    NeuerungenOhneAblageordner,
    /// `neuerungen_zeigen`: die Schreibsperre der Ablage ist nicht zu nehmen;
    /// `{fehler}`.
    NeuerungenGesperrt,
    /// `werkseinstellungen` und `werkseinstellungen_vollziehen`: ohne
    /// Ablageordner gibt es nichts zurueckzusetzen.
    WerksOhneAblageordner,
    /// `werkseinstellungen_vollziehen`: die Schreibsperre der Ablage ist nicht
    /// zu nehmen; `{fehler}`.
    WerksGesperrt,
    /// `belegungsansicht_schliessen`: die Belegung gilt, das Schreiben ist
    /// gescheitert; `{fehler}`.
    BelegungNichtGesichert,
    /// `belegungsansicht_schliessen`: die Belegung gilt, ohne Ablageordner
    /// bleibt sie ungesichert.
    BelegungOhneAblageordner,
    /// `belegungsansicht_schliessen`: die Belegung gilt, die Schreibsperre der
    /// Ablage ist nicht zu nehmen; `{fehler}`.
    BelegungGesperrt,
    /// `ort_uebernehmen`: der gewaehlte Ort traegt kein gueltiges UTF-8.
    OrtKeinUtf8,
    /// `ort_uebernehmen`: ohne Ablageordner gibt es keine `settings.toml`.
    OrtOhneAblageordner,
    /// `ort_uebernehmen`: die Schreibsperre der Ablage ist nicht zu nehmen;
    /// `{fehler}`.
    OrtGesperrt,
    /// `in_den_papierkorb`: die bestaetigende Schaltflaeche der
    /// Loeschrueckfrage.
    LoeschblattSchaltflaeche,
    /// `loeschen_nach_rueckfrage`: die bestaetigende Schaltflaeche der
    /// endgueltigen Rueckfrage an einem Ort ohne Papierkorb.
    LoeschblattSchaltflaecheEndgueltig,
    /// Die Antwort auf einen Befehl im Dateifenster ohne Auswahl: der
    /// Loeschweg, das Stapel-Umbenennen, jeder Auftrag und F4.
    NichtsAusgewaehlt,
    /// Eine Frage an die Platte ist ohne Antwort abgebrochen: die Arbeit auf dem
    /// Faden geriet in Panik, oder der Faden liess sich nicht starten.
    FrageAbgebrochen,
    /// `statuszeile_nachziehen`: ein Befehl wartet ueber seine Frist hinaus auf
    /// die Antwort der Platte (`crate::plattenwarte` in `krk-ui`).
    WartetAufDiePlatte,
    /// `stapel_umbenennen_ausfuehren`: aus den Feldern liess sich keine Regel
    /// bauen.
    StapelKeineRegel,
    /// `stapel_umbenennen_ausfuehren`: die Regel steht, jede Zeile traegt
    /// einen Hinweis.
    StapelJedeZeileMitHinweis,
    /// `auftrag_stellen`: Kopieren oder Verschieben in den eigenen Ordner.
    QuelleUndZielDerselbeOrdner,
    /// `auftrag_starten`: der Vermittlerfaden liess sich nicht starten;
    /// `{fehler}`.
    VorgangNichtGestartet,
    /// `editor_aus_vorschau`: die Vorschau zeigt keine Datei.
    VorschauKeineDateiZumBearbeiten,
    /// `quicknote_oeffnen`: der Editorbereich liess sich nicht einblenden.
    QuicknoteFensterZuSchmal,
    /// `sitzung_sichern`: das Schreiben der Sitzung ist gescheitert;
    /// `{fehler}`.
    SitzungNichtGesichert,
    /// `weitereinstanz::ohne_buendel`: KRK laeuft nicht aus einem Buendel.
    WeitereInstanzOhneBuendel,
    /// `auffrischung::auswurfmeldung`: ein Datentraeger ist ausgeworfen, und
    /// allein das sichtbare Dateifenster ist umgezogen; `{name}`, `{ziel}`.
    AuswurfDateifensterZeigt,
    /// `Anwendungsdelegierter::ohne_sitzungsrecht`: die Startmeldung einer
    /// Instanz, die die Sitzung nicht schreibt (C3.10). Nennt die Folge und
    /// nicht den Mechanismus.
    StartOhneSitzungsrecht,
    /// `neuerungen_erheben`: die Merkdatei liess sich nicht schreiben;
    /// `{fehler}`.
    StartNeuerungenNichtVermerkt,
    /// `sitzung_laden`: das Sitzungsrecht liess sich nicht anfordern;
    /// `{fehler}`.
    StartSitzungsrechtNichtAngefordert,
    /// `lesezeichen_laden`: die Schreibsperre der Ablage ist nicht zu nehmen;
    /// `{fehler}`.
    StartLesezeichenNichtGeladen,
    /// `Teil::Verbindungen`: die Ueberschrift der Gruppe der Verbindungen in der
    /// Leiste.
    LeisteUeberschriftVerbindungen,
    /// `Sinnbild::Verbindung`: die Beschreibung des Sinnbilds fuer VoiceOver.
    LeisteSinnbildVerbindung,
    /// `Kontextbefehl::Verbinden`.
    KontextVerbinden,
    /// Der Klick auf eine Verbindung findet keinen Eintrag; `{name}`.
    VerbindungKeinEintrag,
    /// Die secrets.txt des Notizordners liegt im Klartext; der Weg geht ueber
    /// F4. Statuszeile und Blatt „Verbinden“.
    VerbindungGeheimnisseImKlartext,
    /// Die secrets.txt des Notizordners liegt nicht unter der gemeinsamen PIN;
    /// der Weg geht ueber F4. Statuszeile und Blatt „Verbinden“.
    VerbindungGeheimnisseUnterAndererPin,
    /// Der Klick findet mehrere Eintraege gleichen Namens; `{name}`, `{zahl}`.
    VerbindungMehrdeutig,
    /// Ein zweiter Klick, waehrend eine Verbindung hergestellt wird.
    VerbindungLaeuftSchon,
    /// Der Editor soll `secrets.txt` oeffnen, waehrend ein Gang von
    /// „Verbinden…“ oder einer Verbindung an ihr laeuft.
    EditorWartetAufTresorgang,
    /// Die Statuszeile, waehrend eine Verbindung hergestellt wird; `{name}`.
    VerbindungLaeuft,
    /// Eine Freigabe ist eingehaengt oder eine sftp-Verbindung steht;
    /// `{name}`, `{pfad}`.
    VerbindungEingehaengt,
    /// NetFS meldet `EEXIST`, und kein passender Einhaengepunkt ist zu finden; `{name}`.
    VerbindungSchonVerbunden,
    /// Eine Adresse ist an das System uebergeben; `{name}`.
    VerbindungUebergeben,
    /// Das System nimmt die Adresse nicht an; `{name}`.
    VerbindungUebergabeAbgewiesen,
    /// NetFS oder `ssh` weist die Anmeldung ab; `{name}`.
    VerbindungAnmeldungAbgewiesen,
    /// NetFS oder `ssh` erreicht den Rechner nicht; `{name}`.
    VerbindungNichtErreichbar,
    /// NetFS meldet einen anderen Fehler; `{name}`, `{code}`.
    VerbindungFehlercode,
    /// Aus Protokoll und Adresse entsteht keine URL; `{name}`.
    VerbindungUngueltigeUrl,
    /// „Verbindung herstellen“ ohne gewaehlte Verbindung in der Leiste.
    VerbindungKeineAuswahl,
    /// `ssh` scheitert aus einem anderen Grund als Anmeldung oder
    /// Erreichbarkeit; `{name}`, `{grund}` (die letzte Zeile von `ssh`).
    FernVerbindungAbgewiesen,
    /// `ssh` kennt den Schluessel des Rechners nicht; `{name}`, `{rechner}`.
    FernRechnerschluesselUnbekannt,
    /// `ssh` kennt den Schluessel des Rechners nicht, und `ssh-keyscan` holt
    /// keinen; `{name}`, `{rechner}`, `{grund}` (die Zeile von `ssh-keyscan`).
    FernRechnerschluesselNichtGeholt,
    /// Nach „Annehmen“ liessen sich die Schluessel nicht anhaengen; `{name}`,
    /// `{datei}`, `{grund}`.
    FernRechnerschluesselNichtEingetragen,
    /// Die Frage oben im Blatt fuer einen unbekannten Rechnerschluessel;
    /// `{rechner}`, `{port}`.
    RechnerschluesselFrage,
    /// Der Text darunter; `{name}`, `{abdruecke}` (je Schluessel eine Zeile
    /// aus [`Text::RechnerschluesselAbdruck`]), `{datei}`.
    RechnerschluesselErlaeuterung,
    /// Eine Zeile je Schluessel im Blatt; `{typ}`, `{abdruck}`.
    RechnerschluesselAbdruck,
    /// Die Schaltflaeche, die die Schluessel annimmt.
    RechnerschluesselAnnehmen,
    /// Der Startordner einer sftp-Verbindung fehlt, gezeigt wird das
    /// Anmeldeverzeichnis; `{name}`, `{pfad}` (verlangt), `{heim}`.
    FernStartordnerFehlt,
    /// Ein Befehl, der allein an einem lokalen Ordner wirkt, an einem fernen
    /// Ort.
    AmFernenOrtNichtVerfuegbar,
    /// Ein Befehl, der allein an einem lokalen Ordner wirkt, in einem Archiv
    /// (`ort::nicht_verfuegbar_text`).
    ImArchivNichtVerfuegbar,
    /// Wie `ImArchivNichtVerfuegbar`, in einer SQLite-Datenbank
    /// (`Archivformat::nicht_verfuegbar_text`).
    InDatenbankNichtVerfuegbar,
    /// Der Einstieg in ein Archiv, das auf einem Server liegt (E15 des Plans
    /// der Archive).
    ArchivAmFernenOrt,
    /// Der Einstieg in ein Archiv, das selbst in einem Archiv liegt (E7).
    ArchivImArchiv,
    /// Der Lesevorgang eines Archivtabs: die Datei ist kein Archiv des
    /// Formats ihrer Endung; `{datei}`, `{format}`, `{grund}` (der Wortlaut
    /// des Lesers).
    ArchivUngueltig,
    /// Wie `ArchivUngueltig`, fuer eine Datei mit der Endung einer
    /// SQLite-Datenbank (`Archivformat::ungueltig_text`); `{datei}`,
    /// `{grund}`.
    DatenbankUngueltig,
    /// Der Lesevorgang eines Archivtabs: unter dem Namen steht keine
    /// gewoehnliche Datei; `{datei}`.
    ArchivKeineDatei,
    /// Der Lesevorgang eines Archivtabs: das Archiv fuehrt zu viele
    /// Eintraege; `{datei}`, `{grenze}`.
    ArchivZuGross,
    /// Der Lesevorgang eines Archivtabs: den angezeigten Ordner gibt es im
    /// Archiv nicht mehr, und der Tab zeigt den naechsten vorhandenen;
    /// `{ort}` (der verlorene), `{ziel}` (der gezeigte).
    ArchivOrdnerFehlt,
    /// Der Lesevorgang eines Archivtabs: die Archivdatei gibt es nicht mehr,
    /// und der Tab zeigt ihren Ordner; `{datei}`, `{ordner}`.
    ArchivDateiFehlt,
    /// Die Statuszeile, wenn ein Befehl in ein Archiv schreiben soll, das KRK
    /// allein lesen darf (der ganze Satz; `ArchivNurLesbar` ist der Grund in
    /// der Abschlussliste).
    ArchivAlleinLesbar,
    /// Wie `ArchivAlleinLesbar`, in einer SQLite-Datenbank
    /// (`Archivformat::allein_lesbar_satz`).
    DatenbankAlleinLesbar,
    /// Der Lesevorgang eines fernen Tabs scheitert, weil die Verbindung
    /// getrennt ist; `{name}` (die Verbindung in `secrets.txt`).
    FernVerbindungGetrennt,
    /// „Verbinden…“, waehrend der Editor `secrets.txt` ungesichert haelt.
    VerbindenErstSichern,
    /// „Verbinden…“, waehrend der Editor `secrets.txt` mit einer eben
    /// festgelegten und nie gesicherten PIN haelt.
    VerbindenPinNochNichtGesichert,
    /// „Verbinden…“, waehrend der Editor `secrets.txt` noch liest oder
    /// gelesen fuer die Nachfrage zurueckhaelt.
    VerbindenEditorLaedt,
    /// „Verbinden…“ hat Eintrag und Lesezeichen angelegt; `{name}`.
    VerbindenAngelegt,
    /// Der Eintrag steht, das Lesezeichen fehlt; `{name}`.
    VerbindenOhneLesezeichen,
    /// `cmd+d` in der Tabelle von `secrets.txt` ohne gewaehlten Eintrag.
    VerbindungsmarkeKeineAuswahl,
    /// `cmd+d` an einem Eintrag ohne Namen.
    VerbindungsmarkeNameLeer,
    /// `cmd+d` an einem Eintrag ohne Protokoll; `{name}`.
    VerbindungsmarkeOhneProtokoll,
    /// `cmd+d` an einem Eintrag mit unbekanntem Protokoll; `{name}`,
    /// `{protokoll}`, `{bekannte}`.
    VerbindungsmarkeProtokollUnbekannt,
    /// `cmd+d` an einem Namen, den mehrere Eintraege tragen; `{name}`,
    /// `{zahl}`.
    VerbindungsmarkeMehrdeutig,
    /// `cmd+d`, waehrend schon ein Lesezeichen der Gruppe „Verbindungen“
    /// auf den Namen zeigt; `{name}`.
    VerbindungsmarkeSchonDa,
    /// `cmd+d`, waehrend der Editor `secrets.txt` ungesichert haelt oder
    /// mit einer nie gesicherten PIN.
    VerbindungsmarkeErstSichern,
    /// `cmd+d`, waehrend der Editor `secrets.txt` noch liest.
    VerbindungsmarkeEditorLaedt,
    /// `cmd+d` in der Tabelle einer `secrets.txt` ausserhalb des Notizordners.
    VerbindungsmarkeNurNotizordner,
    /// `cmd+d` hat das Lesezeichen der Gruppe „Verbindungen“ angelegt;
    /// `{name}`.
    VerbindungsmarkeAngelegt,
    /// „Verbindung aus secrets.txt herstellen“ ohne gewaehlten Eintrag.
    VerbindungAusEintragKeineAuswahl,
    /// Derselbe Befehl an einem Eintrag ohne Namen.
    VerbindungAusEintragNameLeer,
    /// Derselbe Befehl an einem Eintrag ohne Protokoll; `{name}`.
    VerbindungAusEintragOhneProtokoll,
    /// Derselbe Befehl an einem Eintrag mit unbekanntem Protokoll; `{name}`,
    /// `{protokoll}`, `{bekannte}`.
    VerbindungAusEintragProtokollUnbekannt,
    /// Der Grund im Blatt „Verbinden“, wenn der Name in `secrets.txt` schon steht; `{name}`.
    VerbindenNameVergeben,
    /// Der Schreibgang nach `secrets.txt` ist gescheitert; `{name}`, `{grund}`.
    VerbindenNichtEingetragen,
    /// Die Frage oben im Blatt „Verbinden“.
    VerbindenFrage,
    /// Der Text unter der Frage im Blatt „Verbinden“.
    VerbindenHinweis,
    /// Die Beschriftung des Namensfeldes im Blatt „Verbinden“.
    VerbindenFeldName,
    /// Die Beschriftung des Protokollfeldes.
    VerbindenFeldProtokoll,
    /// Die Beschriftung des Adressfeldes.
    VerbindenFeldAdresse,
    /// Die Beschriftung des Kontofeldes.
    VerbindenFeldKonto,
    /// Die Beschriftung des Passwortfeldes.
    VerbindenFeldPasswort,
    /// Die Beschriftung des Notizenfeldes.
    VerbindenFeldNotizen,
    /// Der Grund im Blatt „Verbinden“ bei leerem Namen.
    VerbindenNameLeer,
    /// Das Blatt „Verbinden“: aus Protokoll und Adresse entsteht auch
    /// kodiert keine URL.
    VerbindenKeineUrl,
}

impl Text {
    /// Alle Schluessel, in der Reihenfolge der Aufzaehlung.
    pub const ALLE: [Text; 822] = [
        Text::WirkungsbereichDateifenster,
        Text::WirkungsbereichLeiste,
        Text::WirkungsbereichDateibereiche,
        Text::WirkungsbereichEditor,
        Text::WirkungsbereichEditortext,
        Text::WirkungsbereichEintraege,
        Text::WirkungsbereichEintragsdatei,
        Text::WirkungsbereichAufgaben,
        Text::WirkungsbereichGeheimnisse,
        Text::WirkungsbereichGeheimnistabelle,
        Text::WirkungsbereichQuicknote,
        Text::WirkungsbereichNotiztext,
        Text::WirkungsbereichTabbereich,
        Text::WirkungsbereichNavigator,
        Text::WirkungsbereichVorschau,
        Text::WirkungsbereichBildfolge,
        Text::WirkungsbereichTrenntext,
        Text::WirkungsbereichCsv,
        Text::WirkungsbereichUeberall,
        Text::OrtsmangelAbsolut,
        Text::OrtsmangelLeeresStueck,
        Text::OrtsmangelPunktstueck,
        Text::OrtsmangelMehrerePlatzhalter,
        Text::NameLeer,
        Text::NameMitSchraegstrich,
        Text::NameMitNullbyte,
        Text::NamePunktname,
        Text::KollisionBestehender,
        Text::KollisionDoppelt,
        Text::AblagegrundNichtLesbar,
        Text::AblagegrundBeschaedigt,
        Text::AblagegrundNichtAnlegbar,
        Text::ErsatzAuslieferungszustand,
        Text::ErsatzNichts,
        Text::PinKeineVierZiffern,
        Text::AbweisungUmbruchImAufgabentext,
        Text::AbweisungUmbruchImGeheimnisfeld,
        Text::AbweisungKopfzeileInGeheimnisnotizen,
        Text::VerbindungProtokollUnbekannt,
        Text::VerbindungAdresseLeer,
        Text::VerbindungAdresseMitSchema,
        Text::FernRechnerLeer,
        Text::FernRechnerUngueltig,
        Text::FernPortUngueltig,
        Text::ZaehlzeileDateien,
        Text::ZaehlzeileOrdner,
        Text::ZaehlzeileVerknuepfungen,
        Text::EinheitKilobyte,
        Text::EinheitMegabyte,
        Text::EinheitGigabyte,
        Text::EinheitTerabyte,
        Text::VorgangKeineRechte,
        Text::VorgangGibtEsNichtMehr,
        Text::VorgangAmZielStehtEintrag,
        Text::VorgangKeinPlatzAufDemDatentraeger,
        Text::VorgangKeinArbeitsfaden,
        Text::VorgangNeuerNameFehlt,
        Text::VorgangZielordnerFehlt,
        Text::VorgangPackenNichtQuelleFuerQuelle,
        Text::VorgangPfadBenenntKeinenEintrag,
        Text::VorgangQuelleUndZielDerselbeEintrag,
        Text::VorgangZielLiegtInDerQuelle,
        Text::VorgangZielNichtErsetzt,
        Text::VorgangNachAbbruchNichtWeggeraeumt,
        Text::VorgangOrdnerangabenNichtKopiert,
        Text::VorgangOrdnerSelbstBlieb,
        Text::VorgangNichtVollstaendigKopiert,
        Text::VorgangKopiertAberInQuelleGeblieben,
        Text::VorgangQuelleSeitDemLesenVeraendert,
        Text::VorgangErsatzUnvollstaendig,
        Text::VorgangErsatzUnterZwischennamen,
        Text::VorgangQuelleUnterZwischennamen,
        Text::VorgangAltesZielBlieb,
        Text::VorgangErsatzNichtWeggeraeumt,
        Text::VorgangHalbeDateiNichtWeggeraeumt,
        Text::VorgangQuelleIstTeilDesZiels,
        Text::VorgangNetzlaufwerkNichtErsetzt,
        Text::VorgangZielVielleichtBeiseite,
        Text::VorgangQuelleVielleichtUnterZwischennamen,
        Text::VorgangKeinPapierkorb,
        Text::VorgangKeineGewoehnlicheDatei,
        Text::VorgangDateiangabenNichtKopiert,
        Text::VorgangFernGetrennt,
        Text::VorgangFernKeineVerknuepfung,
        Text::VorgangFernOrdnerZuVieleNamen,
        Text::VorgangFernNameOhneUtf8,
        Text::VorgangZielNichtInPapierkorb,
        Text::EntpackenEintragFuehrtHeraus,
        Text::EntpackenEintragMitGrund,
        Text::EntpackenAmZielStehtVerknuepfung,
        Text::EntpackenWegMitUnzulaessigemBestandteil,
        Text::EntpackenWegDurchVerknuepfung,
        Text::EntpackenDateiStattOrdnerAufDemWeg,
        Text::EntpackenVerweiszielKeinText,
        Text::PackenArchivUnfertig,
        Text::PackenKeinPlatzImArchiv,
        Text::PackenHalberEintragImArchiv,
        Text::PackenNichtInsArchivGeschrieben,
        Text::ArchivUnveraendert,
        Text::ArchivUnveraendertNachAbbruch,
        Text::ArchivVonAussenVeraendert,
        Text::ArchivVerschluesseltNurLesbar,
        Text::ArchivVerdecktNurLesbar,
        Text::ArchivNurLesbar,
        Text::DatenbankNurLesbar,
        Text::SqliteKeineDatenbank,
        Text::DatenbankWirdGeschrieben,
        Text::SqliteNull,
        Text::ArchivSchreibgeschuetzt,
        Text::ArchivAbbruchNachDemErsetzen,
        Text::ArchivZipUngewoehnlicheForm,
        Text::ArchivTarMitLuecken,
        Text::ArchivTarGroesseAusPax,
        Text::ArchivTarHarteVerweise,
        Text::ArchivQuelleVeraendert,
        Text::ArchivUmbauZuGross,
        Text::ArchivEintragVerschluesselt,
        Text::ArchivVerfahrenUnbekannt,
        Text::ArchivHarterVerweis,
        Text::ArchivBeimLesenVeraendert,
        Text::ArchivEintragFehlt,
        Text::DatenbankBeimLesenVeraendert,
        Text::DatenbankEintragFehlt,
        Text::StapelKeinStartwert,
        Text::StapelKeineStellenzahl,
        Text::EditorKeinFreierDateizugriff,
        Text::EditorNichtZuOeffnen,
        Text::EditorZuGross,
        Text::EditorKeineTextdatei,
        Text::EditorOrdnerHatKeinenText,
        Text::EditorKeineGewoehnlicheDatei,
        Text::LesenDatenschutzsperre,
        Text::LesenKeinVerzeichnis,
        Text::LesenPfadMitNullbyte,
        Text::AblageKeinGueltigesUtf8,
        Text::AblageOhneOberstenSchluessel,
        Text::GeschuetztUnlesbar,
        Text::GeschuetztPruefstueckBeschaedigt,
        Text::GeschuetztOrtKeinUtf8,
        Text::AblageKeinBenutzerverzeichnis,
        Text::AtomarOhneDateinamen,
        Text::AtomarRechteNichtUebertragen,
        Text::ErsetzungOhneSicherung,
        Text::ErsetzungGesichert,
        Text::ErsetzungGekuerzt,
        Text::ErsetzungSchonVorhanden,
        Text::ErsetzungSicherungGescheitert,
        Text::EinstellungenVerweis,
        Text::EinstellungenBeschaedigt,
        Text::EinstellungenNichtLesbar,
        Text::EinstellungenIntern,
        Text::EinstellungenNichtGeschrieben,
        Text::EinstellungenKeineGewoehnlicheDatei,
        Text::EinstellungenNotizordnerKeinEinzelwert,
        Text::EinstellungenNeuerWertFehlt,
        Text::EinstellungenAndererWertGeaendert,
        Text::WerksVerweis,
        Text::WerksKeineDatei,
        Text::WerksNichtLesbar,
        Text::WerksKeineOrtszeit,
        Text::WerksKeinFreierName,
        Text::WerksNichtBeiseitegelegt,
        Text::WerksNichtVorbereitet,
        Text::WerksEinstellungen,
        Text::WerksNichtZurueckgebaut,
        Text::WerksZurueckgesetzt,
        Text::WerksTeilweiseZurueckgesetzt,
        Text::WerksBeiseitegelegt,
        Text::WerksStandNichtDa,
        Text::WerksDateiNichtZurueckgesetzt,
        Text::NeuerungenStartzeile,
        Text::NeuerungenDateiFehlt,
        Text::NeuerungenDateiBeschaedigt,
        Text::NeuerungenNeuInDieserFassung,
        Text::NeuerungenNurInIhrerDatei,
        Text::NeuerungenZeileLeer,
        Text::NeuerungenZeile,
        Text::NeuerungenKeineEigenenEintraege,
        Text::NeuerungenPreisLeser,
        Text::NeuerungenPreisEinstellungen,
        Text::NeuerungenPreisBelegung,
        Text::NeuerungenSchlusssatz,
        Text::OrtKeinBenutzerverzeichnis,
        Text::OrtLeer,
        Text::OrtNichtAbsolut,
        Text::OrtFremdesBenutzerverzeichnis,
        Text::OrtKeinText,
        Text::OrtImAblageordner,
        Text::OrtEinstellungenBeschaedigt,
        Text::OrtEinstellungenUngelesen,
        Text::OrtWechsel,
        Text::OrtAbweisung,
        Text::OrtGewaehlt,
        Text::OrtSchonDerOrt,
        Text::HeimKeinOrdner,
        Text::HeimNichtErreichbar,
        Text::HeimNichtAnlegbar,
        Text::HeimObererOrdnerFehlt,
        Text::HeimUmbenannt,
        Text::HeimUmbenennungBeideStehen,
        Text::HeimUmbenennungAlterNameBleibt,
        Text::HeimNichtUmbenannt,
        Text::Und,
        Text::TresorKeinZufall,
        Text::TresorAbleitung,
        Text::TresorVerschluesselung,
        Text::TresorPinFalschOderVeraendert,
        Text::TresorKopfBeschaedigt,
        Text::TresorKopfKennungFehlt,
        Text::TresorKopfAbgeschnitten,
        Text::TresorKopfUnbekannteVersion,
        Text::TresorKopfUnbekannteAbleitung,
        Text::TresorKopfUngueltigeParameter,
        Text::ZusammenfassungKopf,
        Text::ZusammenfassungBlockzeile,
        Text::ZusammenfassungZeile,
        Text::ZusammenfassungPlatzhalter,
        Text::WertUeberGrenze,
        Text::Ja,
        Text::Nein,
        Text::ProfilMeldung,
        Text::ProfilZeilenmeldung,
        Text::ProfilMehrereBausteine,
        Text::ProfilKeinBaustein,
        Text::ProfilOhneErkennung,
        Text::ProfilBildfolge,
        Text::ProfilPfadmuster,
        Text::ProfilKennzeichendatei,
        Text::ProfilErkennungsmusterNichtUebersetzt,
        Text::ProfilMusterNichtUebersetzt,
        Text::ProfilFeldmusterFanggruppen,
        Text::ProfilOrtsangabe,
        Text::ProfilOrtsangabeMitPlatzhalter,
        Text::ProfilJuengsteNull,
        Text::GitKeinRepository,
        Text::GitAmFernenOrt,
        Text::GitImArchiv,
        Text::GitOhneCommit,
        Text::GitUnveraendert,
        Text::GitImOrdner,
        Text::GitKopfAbgeloest,
        Text::TasteNameFehlt,
        Text::TasteKeineZusatztaste,
        Text::TasteFnKeineZusatztaste,
        Text::TasteZusatztasteDoppelt,
        Text::TasteReihenfolgeVerletzt,
        Text::TasteUnbekannterName,
        Text::FunktionsnameMitKennung,
        Text::BelegungKonflikt,
        Text::BelegungSchreibweise,
        Text::BelegungUnbekannteFunktion,
        Text::BelegungFunktionDoppelt,
        Text::MenueUeberKrk,
        Text::MenueTastenbelegungAlsMarkdown,
        Text::FunktionsbereichAnwendung,
        Text::FunktionsbereichHome,
        Text::FunktionsbereichDateilisting,
        Text::FunktionsbereichNavigation,
        Text::FunktionsbereichDateioperationen,
        Text::FunktionsbereichTabs,
        Text::FunktionsbereichVorschau,
        Text::FunktionsbereichLeisteUndFokus,
        Text::FunktionsbereichEditor,
        Text::FunktionsbereichGit,
        Text::FunktionsbereichTextbefehle,
        Text::FunktionsbereichFenster,
        Text::KontextOeffnenMit,
        Text::KontextZippen,
        Text::KontextEntpacken,
        Text::KontextDuplizieren,
        Text::KontextAuswerfen,
        Text::KontextImFinderOeffnen,
        Text::KontextImFinderAnzeigen,
        Text::BereichLesezeichen,
        Text::BereichLinks,
        Text::BereichRechts,
        Text::BereichVorschau,
        Text::BereichEditor,
        Text::BereichGit,
        Text::BereichLesezeichenLang,
        Text::BereichLinksLang,
        Text::BereichRechtsLang,
        Text::BereichVorschauLang,
        Text::BereichEditorLang,
        Text::BereichGitLang,
        Text::SpalteName,
        Text::SpalteGroesse,
        Text::SpalteDatum,
        Text::SpalteTyp,
        Text::SpalteMarke,
        Text::SpalteAenderungsdatum,
        Text::LeisteBereichUmschalten,
        Text::LeisteSpalteUmschalten,
        Text::LeisteTiefeHinweis,
        Text::LeisteInhaltHinweis,
        Text::LeisteFilter,
        Text::LeisteFilterHinweis,
        Text::LeisteUeberschriftLesezeichen,
        Text::LeisteUeberschriftGeraete,
        Text::LeisteLesezeichenFehlt,
        Text::LeisteSinnbildTextstelle,
        Text::TypOrdner,
        Text::TypDatei,
        Text::TypVerknuepfung,
        Text::EintragsspalteAufgabe,
        Text::EintragsspalteName,
        Text::EintragsspalteProtokoll,
        Text::EintragsspalteAdresse,
        Text::EintragsspalteKonto,
        Text::EintragsspaltePasswort,
        Text::EintragsspalteNotizen,
        Text::BelegungReserviertEditor,
        Text::BelegungZusatzReserviert,
        Text::BelegungZustellerMenue,
        Text::BelegungZusatzZusteller,
        Text::BelegungKeineFunktionGewaehlt,
        Text::BelegungSucheLeer,
        Text::BelegungSucheTreffer,
        Text::BelegungSucheKeinTreffer,
        Text::BelegungsansichtTitel,
        Text::BelegungsansichtZuweisen,
        Text::BelegungsansichtAuslieferungszustand,
        Text::BelegungsansichtFertig,
        Text::BelegungsansichtTasteEingabe,
        Text::BelegungsansichtErlaeuterung,
        Text::BelegungsansichtErstWaehlen,
        Text::BelegungsansichtAufnahme,
        Text::BelegungsansichtZurueckgesetzt,
        Text::BelegungsansichtAufnahmeAbgebrochen,
        Text::BelegungsansichtKeineFunktion,
        Text::BelegungsansichtZugewiesen,
        Text::BelegungsansichtTasteOhneNamen,
        Text::BelegungsansichtSpalteFunktion,
        Text::BelegungsansichtSpalteBelegung,
        Text::MarkdownUeberschrift,
        Text::MarkdownTabellenkopf,
        Text::MarkdownNichtEingeordnet,
        Text::MarkdownWirktTextfelderUndEditor,
        Text::MarkdownGeschrieben,
        Text::MarkdownKeinBenutzerverzeichnis,
        Text::MarkdownOrdnerFehlt,
        Text::MarkdownZugriffAbgelehnt,
        Text::MarkdownFehlgeschlagen,
        Text::TabelleKeineDateiAufDatentraeger,
        Text::TabelleNichtZuOeffnen,
        Text::TabelleZwischenablageLeer,
        Text::TabelleNichtAnBrowser,
        Text::TabelleZwischenablageKeinZiel,
        Text::TabelleNichtInDerListe,
        Text::FenstertitelQuicknote,
        Text::StatuszeileFilterstand,
        Text::StatuszeileInhaltWirdGelesen,
        Text::StatuszeileSeiteVon,
        Text::StatuszeileBildVon,
        Text::StatuszeileFolgeGekuerzt,
        Text::StatuszeileLinkesDateifenster,
        Text::StatuszeileRechtesDateifenster,
        Text::StatuszeileMeldungMitSeite,
        Text::VorgangsartKopieren,
        Text::VorgangsartVerschieben,
        Text::VorgangsartInDenPapierkorb,
        Text::VorgangsartUmbenennen,
        Text::VorgangsartPacken,
        Text::VorgangsartEntpacken,
        Text::VorgangsartDuplizieren,
        Text::VorgangsartEndgueltigLoeschen,
        Text::VorgangsartAnlegen,
        Text::VorgangAbbruchhinweis,
        Text::VorgangWirdVorbereitet,
        Text::VorgangZeile,
        Text::VorgangWirdAbgebrochen,
        Text::VorgangSchonEiner,
        Text::VorgangUebertragen,
        Text::VorgangAbgebrochen,
        Text::VorgangFertig,
        Text::UebersprungenZeile,
        Text::AnlegenFrageOrdner,
        Text::AnlegenFrageDatei,
        Text::AnlegenBestaetigen,
        Text::ProtokollnameHinweis,
        Text::DatumUnbestimmt,
        Text::AngelegtOrdner,
        Text::AngelegtDatei,
        Text::AnlegenKeineRechteOrdner,
        Text::AnlegenKeineRechteDatei,
        Text::AnlegenGescheitert,
        Text::NameSchonVergeben,
        Text::DuplikatFrage,
        Text::DuplikatBestaetigen,
        Text::DuplikatMehrere,
        Text::DuplikatNichtGewoehnlich,
        Text::DuplikatTypOrdner,
        Text::DuplikatTypVerknuepfung,
        Text::UmbenennenKeineRechte,
        Text::UmbenennenGescheitert,
        Text::OrdnerKeinOrdnerMehr,
        Text::OrdnerNichtMehrErreichbar,
        Text::KeinTerminal,
        Text::TerminalDateiFehlt,
        Text::TerminalIstOrdner,
        Text::TerminalPfadOhneUtf8,
        Text::TerminalPfadNichtAbsolut,
        Text::TerminalSchreibrechtUnklar,
        Text::TerminalSkriptNichtAngelegt,
        Text::PfadKopiert,
        Text::PfadeKopiert,
        Text::NichtsBetroffen,
        Text::NennformZuKopieren,
        Text::NennformZuOeffnen,
        Text::NennformZuPacken,
        Text::NennformAnzuzeigen,
        Text::NennformZuDuplizieren,
        Text::NichtsZuTeilen,
        Text::KeinArchiv,
        Text::MehrereArchive,
        Text::KeinFinder,
        Text::NichtsAuszuwerfen,
        Text::AuswurfBeginnt,
        Text::AuswurfLaeuftSchon,
        Text::AuswurfErfolgt,
        Text::AuswurfGescheitert,
        Text::AblageWeistTextAb,
        Text::AbgelegtEiner,
        Text::AbgelegtMehrere,
        Text::AbgelegtAusgeschnitten,
        Text::AblageWeistVerweiseAb,
        Text::EinfuegenKeinText,
        Text::EinfuegenMehrzeilig,
        Text::EinfuegenNichtsTragbar,
        Text::UebergebenEiner,
        Text::UebergebenMehrere,
        Text::NichtAngenommenEiner,
        Text::NichtAngenommenMehrere,
        Text::UebergebenUndAbgelehnt,
        Text::KeineAnwendung,
        Text::UebergebenAnEiner,
        Text::UebergebenAnMehrere,
        Text::NichtUebergebenAn,
        Text::BelegungsdateiZweiSchreiber,
        Text::BelegungsdateiFehltNoch,
        Text::BelegungsdateiOhneAblageordner,
        Text::Markierungsstand,
        Text::LoeschenEndgueltigAus,
        Text::LoeschenEndgueltigUngewissAus,
        Text::WarngrundUnentscheidbar,
        Text::WarngrundNetzlaufwerk,
        Text::WarngrundCloudort,
        Text::WarngrundAusserhalbBenutzerordner,
        Text::WarngrundImBenutzerordner,
        Text::WarngrundArbeitsbaum,
        Text::WarngrundGenauDieSchwelle,
        Text::WarngrundMehrAlsDieSchwelle,
        Text::LoeschenGeraeumtAus,
        Text::LoeschenAusserdem,
        Text::LoeschenDarunterOrdner,
        Text::BlattSteht,
        Text::PfadNichtAbsolut,
        Text::PfadGibtEsNicht,
        Text::PfadNichtLesbar,
        Text::PfadInKeinemOrdner,
        Text::WerksSchaltflaeche,
        Text::WerksNotizordnerBleibt,
        Text::WerksFrage,
        Text::WerksErlaeuterung,
        Text::WerksEigeneZuweisungen,
        Text::TabAusgefiltert,
        Text::TabNichtMehrDa,
        Text::TabNichtVollstaendigGelesen,
        Text::PapierkorbKeinUtf8Pfad,
        Text::BlattSchliessen,
        Text::BlattAbbrechen,
        Text::BlattUmbenennen,
        Text::BlattFeldSuchenNach,
        Text::BlattFeldErsetzenDurch,
        Text::KonfliktUeberspringen,
        Text::KonfliktInDenPapierkorbUndErsetzen,
        Text::KonfliktEndgueltigLoeschenUndErsetzen,
        Text::KonfliktTastenhinweisEinZiel,
        Text::KonfliktTastenhinweisMehrereZiele,
        Text::KonfliktFrage,
        Text::KonfliktErlaeuterung,
        Text::KonfliktFuerAlleWeiteren,
        Text::LoeschblattErlaeuterung,
        Text::NeuerungenBlattFrage,
        Text::OrtwahlWaehlen,
        Text::OrtwahlFrage,
        Text::PinHinweis,
        Text::GeheimnisFrageVerschluesseln,
        Text::GeheimnisVerschluesselnErlaeuterung,
        Text::GeheimnisVerschluesselnWeitereNamen,
        Text::GeheimnisVerschluesselnKnopf,
        Text::GeheimnisJetztVerschluesselt,
        Text::GeheimnisJetztGemeinsam,
        Text::GeheimnisGemeinsamePinFalsch,
        Text::GeheimnisInhaltVeraendert,
        Text::GeheimnisInzwischenFort,
        Text::GeheimnisInzwischenGeaendert,
        Text::GeheimnisNichtVerschluesselt,
        Text::GeheimnisVorgangAbgebrochen,
        Text::GeheimnisMitEigenerPin,
        Text::GeheimnisNotizdateiNichtErreichbar,
        Text::GeheimnisNotizdateiNichtLesbar,
        Text::GeheimnisOhneAblageordner,
        Text::GeheimnisAblageGesperrt,
        Text::GeheimnisAblageNichtLesbar,
        Text::GeheimnisAblageNichtGeschrieben,
        Text::GeheimnisOrtNichtGemerkt,
        Text::PinHinweisGemeinsam,
        Text::PinHinweisDateiMitEigener,
        Text::PinHinweisFruehere,
        Text::PinHinweisAendern,
        Text::PinFrageGemeinsame,
        Text::PinFrageFruehere,
        Text::PinRegisterNichtGeschrieben,
        Text::PinErstNeuOeffnen,
        Text::PinAbweichung,
        Text::PinFrageFestlegen,
        Text::PinFrageEingeben,
        Text::PinFrageAendern,
        Text::PinBestaetigenFestlegen,
        Text::PinBestaetigenEingeben,
        Text::PinBestaetigenAendern,
        Text::PinFeldNeuePin,
        Text::PinFeldWiederholen,
        Text::PinFeldPin,
        Text::PinFeldAltePin,
        Text::StapelSpalteBisher,
        Text::StapelSpalteNeu,
        Text::StapelSpalteHinweis,
        Text::StapelErlaeuterung,
        Text::StapelFeldNummerAb,
        Text::StapelFeldStellen,
        Text::StapelZusammenfassungOhneKollisionen,
        Text::StapelZusammenfassungMitKollisionen,
        Text::SucheWeitersuchen,
        Text::SucheErsetzen,
        Text::SucheAlleErsetzen,
        Text::SucheErlaeuterung,
        Text::SucheFrage,
        Text::UngesichertSichern,
        Text::UngesichertVerwerfen,
        Text::UngesichertFrage,
        Text::UngesichertErlaeuterung,
        Text::FremdaenderungNeuLaden,
        Text::FremdaenderungUeberschreiben,
        Text::FremdaenderungFrage,
        Text::FremdaenderungErlaeuterung,
        Text::ZeilennummerFrage,
        Text::ZeilennummerSpringe,
        Text::PfadeingabeFrage,
        Text::PfadeingabeGehe,
        Text::HinweisOk,
        Text::EditorTrefferVon,
        Text::EditorKeinTrefferFuer,
        Text::EditorKeinWeitererTrefferFuer,
        Text::PinBleibt,
        Text::PinNichtAbleitbarGrund,
        Text::EditorKeineTextmarkeInGeheimnissen,
        Text::EditorOhnePin,
        Text::EditorGeheimnisseZuGross,
        Text::EditorGeheimnisseKeinDateizugriff,
        Text::EditorGeheimnisseNichtLesbar,
        Text::EditorFremdGeaendertNichtUeberschrieben,
        Text::EditorVerschluesseltKeinKlartext,
        Text::EditorNichtGesichert,
        Text::EditorFremdGeaendert,
        Text::PinKeineDatei,
        Text::PinNochNichtGesichert,
        Text::PinWirdSchonGeaendert,
        Text::PinFremdGeaendert,
        Text::PinNichtVerschluesselt,
        Text::PinAlteStimmtNicht,
        Text::PinNichtAbleitbar,
        Text::PinGrundBleibt,
        Text::PinDateiGrundBleibt,
        Text::PinNichtMehrOffen,
        Text::PinNichtMehrEntsperrt,
        Text::PinNichtLesbar,
        Text::PinNichtAlsTextLesbar,
        Text::PinNichtGeschrieben,
        Text::PinNichtZurueckgenommen,
        Text::PinWartetAufTresorgang,
        Text::PinUmstellungLaeuft,
        Text::PinUmstellungWartet,
        Text::PinNichtUmgestelltErlaeuterung,
        Text::PinNichtUmgestelltNaechstesOeffnen,
        Text::PinNotizdateiNichtUmgestellt,
        Text::PinUmstellungOrdnerFehlt,
        Text::PinUmstellungUnverschluesselt,
        Text::PinUmstellungVeraendert,
        Text::PinUmstellungAnderePin,
        Text::GeheimnisPinWechselt,
        Text::GeheimnisInUmstellung,
        Text::EditorMarkeFuehrtAufZeile,
        Text::EditorZeilenZaehlenAbEins,
        Text::EditorKeineZeileMehr,
        Text::EditorMarkenstelleGeaendert,
        Text::EditorGesichert,
        Text::EditorKeineZeilennummer,
        Text::EditorKeineSuche,
        Text::EditorKeinTrefferErsetzt,
        Text::EditorPinGeaendert,
        Text::QuicknoteLeer,
        Text::QuicknoteNichtKopiert,
        Text::QuicknoteZuGross,
        Text::ProtokolltextLeer,
        Text::ProtokolltextNichtKopiert,
        Text::QuicknoteKeineTextmarken,
        Text::QuicknoteLeeren,
        Text::QuicknoteKopieren,
        Text::QuicknoteSinglestrip,
        Text::QuicknoteFormat,
        Text::QuicknoteSinglestripUnveraendert,
        Text::QuicknoteFormatUnveraendert,
        Text::QuicknoteOrdnerFehlt,
        Text::QuicknoteKeinNotizordner,
        Text::QuicknoteFremdGeaendert,
        Text::QuicknoteNichtGelesen,
        Text::QuicknoteNichtGesichert,
        Text::QuicknoteGrundZuGross,
        Text::QuicknoteGrundKeinText,
        Text::QuicknoteGrundLesefehler,
        Text::EintragKeineAufgabentabelle,
        Text::EintragKeineGeheimnistabelle,
        Text::EintragKeineAufgabeGewaehlt,
        Text::EintragKeinGeheimnisGewaehlt,
        Text::EintragAufgabeHinzugefuegt,
        Text::EintragGeheimnisHinzugefuegt,
        Text::EintragAufgabeBearbeitung,
        Text::EintragGeheimnisBearbeitung,
        Text::EintragAufgabeUebernommen,
        Text::EintragGeheimnisUebernommen,
        Text::EintragAufgabeAbgehakt,
        Text::EintragGeheimnisOhneKaestchen,
        Text::EintragUeberschriftOhneKaestchen,
        Text::EintragAufgabeWiederOffen,
        Text::EintragAufgabeVerschoben,
        Text::EintragGeheimnisVerschoben,
        Text::EintragAufgabeSchonOben,
        Text::EintragGeheimnisSchonOben,
        Text::EintragAufgabeSchonUnten,
        Text::EintragGeheimnisSchonUnten,
        Text::EintragAufgabeGeloescht,
        Text::EintragGeheimnisGeloescht,
        Text::EintragZelleBleibt,
        Text::EintragAufgabeMitEscUebernommen,
        Text::EintragGeheimnisMitEscUebernommen,
        Text::EintragKeineTrenntexttabelle,
        Text::EintragKeineZeileGewaehlt,
        Text::EintragZeileHinzugefuegt,
        Text::EintragZelleBearbeitung,
        Text::EintragZelleUebernommen,
        Text::EintragZeileOhneKaestchen,
        Text::EintragZeileVerschoben,
        Text::EintragZeileSchonOben,
        Text::EintragZeileSchonUnten,
        Text::EintragZeileGeloescht,
        Text::EintragZelleMitEscUebernommen,
        Text::TrenntextTrennzeichen,
        Text::TrennzeichenHerkunftEndung,
        Text::TrennzeichenHerkunftSepZeile,
        Text::TrennzeichenHerkunftGleichmass,
        Text::TrennzeichenHerkunftVorgabe,
        Text::TrennzeichenHerkunftGewechselt,
        Text::TrenntextUnterminiert,
        Text::TrenntextZuVieleSpalten,
        Text::VorschauGeheimnishinweis,
        Text::VorschauGeheimnishinweisArchiv,
        Text::VorschautabLeer,
        Text::VorschautabZwischenablage,
        Text::VorschauZwischenablageLeer,
        Text::VorschauBildZuGross,
        Text::VorschauJsonzeileUngueltig,
        Text::VorschauJsonzeilenGekuerzt,
        Text::TrenntextKopfzeile,
        Text::TrenntextKopfzeileGekuerzt,
        Text::SqliteTabelleKopfzeile,
        Text::SqliteTabelleKopfzeileGekuerzt,
        Text::TrennzeichenKomma,
        Text::TrennzeichenSemikolon,
        Text::TrennzeichenTabulator,
        Text::TrenntextSpalteEingefuegt,
        Text::TrenntextSpalteAngehaengt,
        Text::TrenntextLetzteSpalte,
        Text::TrenntextBereichEingefuegt,
        Text::TrenntextAblageOhneText,
        Text::TrenntextNichtsGeaendert,
        Text::TrenntextTrennzeichenFest,
        Text::TrenntextZuBreit,
        Text::VorschauNichtLesbar,
        Text::VorschauCloudLaedt,
        Text::VorschauCloudZuGross,
        Text::VorschauCloudNichtGeladen,
        Text::VorschauLeertext,
        Text::VorschauBildNichtDarstellbar,
        Text::MetadatenName,
        Text::MetadatenPfad,
        Text::MetadatenGroesse,
        Text::MetadatenGeaendert,
        Text::MetadatenRechte,
        Text::MetadatenTyp,
        Text::StartAblageordnerNichtGeoeffnet,
        Text::OrtUrsacheAblageordnerNichtGeoeffnet,
        Text::StartSchreibsperreNichtGenommen,
        Text::OrtUrsacheSchreibsperreNichtGenommen,
        Text::OrtUrsacheStartNochNichtGelesen,
        Text::LesezeichenZielFehlt,
        Text::LesezeichenGesperrt,
        Text::LesezeichenVonAndererInstanzGeaendert,
        Text::LesezeichenNichtGesichert,
        Text::LesezeichenNameFrage,
        Text::LesezeichenAngelegt,
        Text::EditorHaeltKeineDatei,
        Text::HinweisTastenabgriffTitel,
        Text::HinweisTastenabgriffText,
        Text::OrdnerNichtBeobachtet,
        Text::KeineAngezeigteDatei,
        Text::BildfolgeNochInVorbereitung,
        Text::AngleichenFensterZuSchmal,
        Text::AngleichenZeigtSchon,
        Text::AngleichenEingeblendetZeigtSchon,
        Text::NeuerungenOhneAblageordner,
        Text::NeuerungenGesperrt,
        Text::WerksOhneAblageordner,
        Text::WerksGesperrt,
        Text::BelegungNichtGesichert,
        Text::BelegungOhneAblageordner,
        Text::BelegungGesperrt,
        Text::OrtKeinUtf8,
        Text::OrtOhneAblageordner,
        Text::OrtGesperrt,
        Text::LoeschblattSchaltflaeche,
        Text::LoeschblattSchaltflaecheEndgueltig,
        Text::NichtsAusgewaehlt,
        Text::FrageAbgebrochen,
        Text::WartetAufDiePlatte,
        Text::StapelKeineRegel,
        Text::StapelJedeZeileMitHinweis,
        Text::QuelleUndZielDerselbeOrdner,
        Text::VorgangNichtGestartet,
        Text::VorschauKeineDateiZumBearbeiten,
        Text::QuicknoteFensterZuSchmal,
        Text::SitzungNichtGesichert,
        Text::WeitereInstanzOhneBuendel,
        Text::AuswurfDateifensterZeigt,
        Text::StartOhneSitzungsrecht,
        Text::StartNeuerungenNichtVermerkt,
        Text::StartSitzungsrechtNichtAngefordert,
        Text::StartLesezeichenNichtGeladen,
        Text::LeisteUeberschriftVerbindungen,
        Text::LeisteSinnbildVerbindung,
        Text::KontextVerbinden,
        Text::VerbindungKeinEintrag,
        Text::VerbindungGeheimnisseImKlartext,
        Text::VerbindungGeheimnisseUnterAndererPin,
        Text::VerbindungMehrdeutig,
        Text::VerbindungLaeuftSchon,
        Text::EditorWartetAufTresorgang,
        Text::VerbindungLaeuft,
        Text::VerbindungEingehaengt,
        Text::VerbindungSchonVerbunden,
        Text::VerbindungUebergeben,
        Text::VerbindungUebergabeAbgewiesen,
        Text::VerbindungAnmeldungAbgewiesen,
        Text::VerbindungNichtErreichbar,
        Text::VerbindungFehlercode,
        Text::VerbindungUngueltigeUrl,
        Text::VerbindungKeineAuswahl,
        Text::FernVerbindungAbgewiesen,
        Text::FernRechnerschluesselUnbekannt,
        Text::FernRechnerschluesselNichtGeholt,
        Text::FernRechnerschluesselNichtEingetragen,
        Text::RechnerschluesselFrage,
        Text::RechnerschluesselErlaeuterung,
        Text::RechnerschluesselAbdruck,
        Text::RechnerschluesselAnnehmen,
        Text::FernStartordnerFehlt,
        Text::AmFernenOrtNichtVerfuegbar,
        Text::ImArchivNichtVerfuegbar,
        Text::InDatenbankNichtVerfuegbar,
        Text::ArchivAmFernenOrt,
        Text::ArchivImArchiv,
        Text::ArchivUngueltig,
        Text::DatenbankUngueltig,
        Text::ArchivKeineDatei,
        Text::ArchivZuGross,
        Text::ArchivOrdnerFehlt,
        Text::ArchivDateiFehlt,
        Text::ArchivAlleinLesbar,
        Text::DatenbankAlleinLesbar,
        Text::FernVerbindungGetrennt,
        Text::VerbindenErstSichern,
        Text::VerbindenPinNochNichtGesichert,
        Text::VerbindenEditorLaedt,
        Text::VerbindenAngelegt,
        Text::VerbindenOhneLesezeichen,
        Text::VerbindungsmarkeKeineAuswahl,
        Text::VerbindungsmarkeNameLeer,
        Text::VerbindungsmarkeOhneProtokoll,
        Text::VerbindungsmarkeProtokollUnbekannt,
        Text::VerbindungsmarkeMehrdeutig,
        Text::VerbindungsmarkeSchonDa,
        Text::VerbindungsmarkeErstSichern,
        Text::VerbindungsmarkeEditorLaedt,
        Text::VerbindungsmarkeNurNotizordner,
        Text::VerbindungsmarkeAngelegt,
        Text::VerbindungAusEintragKeineAuswahl,
        Text::VerbindungAusEintragNameLeer,
        Text::VerbindungAusEintragOhneProtokoll,
        Text::VerbindungAusEintragProtokollUnbekannt,
        Text::VerbindenNameVergeben,
        Text::VerbindenNichtEingetragen,
        Text::VerbindenFrage,
        Text::VerbindenHinweis,
        Text::VerbindenFeldName,
        Text::VerbindenFeldProtokoll,
        Text::VerbindenFeldAdresse,
        Text::VerbindenFeldKonto,
        Text::VerbindenFeldPasswort,
        Text::VerbindenFeldNotizen,
        Text::VerbindenNameLeer,
        Text::VerbindenKeineUrl,
    ];
}

/// Eine Mengenangabe mit Einzahl und Mehrzahl.
///
/// Welche Form welche Zahl bekommt, sagt `Sprache::mehrzahl`; `{n}` steht
/// in der Form fuer die gruppierte Zahl, und die Einzahl darf es auslassen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Zahlwort {
    /// Eine Datenmenge unter 1.000 Bytes, hinter `Sprache::menge`.
    Byte,
    /// `neuerungen::startzeile`: die Zahl der neuen Eintraege je Datei;
    /// `{datei}` ist der Dateiname.
    NeuerungenEintraegeIn,
    /// `Marke::Geaendert` in der Zusammenfassung des Git-Bereichs, hinter
    /// seiner Zahl.
    MarkeGeaendert,
    /// `Marke::Vorgemerkt`.
    MarkeVorgemerkt,
    /// `Marke::Neu`.
    MarkeNeu,
    /// `Marke::Konflikt`.
    MarkeKonflikt,
    /// `Marke::Umbenannt`.
    MarkeUmbenannt,
    /// `Marke::Unbekannt`.
    MarkeUnbekannt,
    /// `statuszeile::filterstand_text`: der Satzteil `{zu_gross}` zu den
    /// Dateien ueber der Lesegrenze; beide Formen beginnen mit dem Komma, das
    /// sie anhaengt, und die Einzahl laesst `{n}` aus.
    StatuszeileDateienZuGross,
    /// `filterstand_text`: der Satzteil `{nur_in_der_cloud}` zu den Dateien,
    /// die der Inhaltsfilter nicht geoeffnet hat, weil sie nur in der Cloud
    /// liegen; gebaut wie `StatuszeileDateienZuGross`.
    StatuszeileDateienNurInDerCloud,
    /// `filterstand_text`: der Satzteil `{ausgeblendet}` zu den Markierungen,
    /// die der Filter ausblendet; ebenso gebaut.
    StatuszeileMarkierungenAusgeblendet,
    /// `statuszeile::bildzaehler_text`: die Fotogrenze einer gekuerzten
    /// Folge, als Glied von `{gruende}`.
    BildfolgeGrenzeFotos,
    /// `bildzaehler_text`: die Ordnergrenze.
    BildfolgeGrenzeOrdner,
    /// `bildzaehler_text`: die Grenze je Ordner.
    BildfolgeGrenzeEintraege,
    /// `operationen::eintraege_text`: die Zahl der Eintraege eines Vorgangs,
    /// als `{eintraege}` in den Vorgangszeilen; die Einzahl laesst `{n}` aus.
    Eintraege,
    /// `operationen::positionen_text`: die ausgewaehlten Positionen eines
    /// Vorgangs, als `{positionen}`; ebenso gebaut.
    AusgewaehltePositionen,
    /// `operationen::ordner_text`: die Ordner im Markierungsstand und in
    /// der Loeschfrage, als `{ordner}`; ebenso gebaut.
    Ordner,
    /// `operationen::abschlusstext`: der Zusatz zu den uebersprungenen
    /// Eintraegen; beide Formen beginnen mit dem Komma, das sie anhaengt.
    VorgangUebersprungen,
    /// `abschlusstext`: der Zusatz zu den Eintraegen, die derselbe Lauf als
    /// Ziel ausgelassen hat; ebenso gebaut.
    VorgangAusgelassen,
    /// `operationen::uebersprungenliste`: die Kopfzeile des Blattes.
    UebersprungenFrage,
    /// `Einfuegehindernis::MehrereVerweise` in
    /// `operationen::einfuegen_abgewiesen`: die Zahl der Dateiverweise.
    EinfuegenDateiverweise,
    /// `loeschwarnung::frage_und_erlaeuterung`: die Loeschfrage; `{grund}`
    /// ist der genannte Warngrund mit seinem Abstand oder leer, und die
    /// Einzahl laesst `{n}` aus.
    LoeschfrageEintraege,
    /// `loeschwarnung::endgueltig_frage_und_erlaeuterung`: die endgueltige
    /// Loeschfrage an einem Ort ohne Papierkorb; `{grund}` wie bei
    /// `LoeschfrageEintraege`, und die Einzahl laesst `{n}` aus.
    LoeschfrageEndgueltig,
    /// `startmeldungen::auskunft`: die Kopfzeile des Blattes; gerufen wird
    /// sie erst ab zwei Meldungen, die Einzahl steht der Vollstaendigkeit
    /// halber.
    StartMeldungen,
    /// `stapelumbenennen::frage`: die Kopfzeile des Blattes; die Einzahl
    /// laesst `{n}` aus.
    StapelFrage,
    /// `stapelumbenennen::zusammenfassung`: die Zahl der Eintraege in der
    /// Zeile ueber der Vorschau, als `{eintraege}`; beide Formen tragen
    /// `{n}`, damit ein Eintrag „1 Eintrag“ ergibt und nicht „ein Eintrag“.
    StapelEintraege,
    /// `zusammenfassung` mit Kollisionen: die Zahl der Eintraege, die
    /// umbenannt werden, als `{umbenannt}`.
    StapelWerdenUmbenannt,
    /// `zusammenfassung` mit Kollisionen: die Zahl der Eintraege, die stehen
    /// bleiben, als `{stehend}`.
    StapelBleibenStehen,
    /// `Editormeldung::Ersetzt` ab einem Treffer; die Null traegt
    /// `Text::EditorKeinTrefferErsetzt`, und die Einzahl laesst `{n}` aus.
    EditorTrefferErsetzt,
    /// `Editormeldung::ZeileHinterDerLetzten`: die Zeilenzahl der Datei.
    EditorZeilenHinterDerLetzten,
    /// `Editormeldung::QuicknoteKopiert`: die Zahl der kopierten Zeichen.
    QuicknoteKopiert,
    /// `Editormeldung::ProtokolltextKopiert`: die Zahl der kopierten Zeichen
    /// einer Protokolldatei aus `minutes/`.
    ProtokolltextKopiert,
    /// `vorschaumodell::vorbereitungshinweis`: der Satz, solange das Foto an
    /// der Stelle nicht geladen ist, mit der Zahl der Fotos der Folge.
    BildfolgeVorbereitet,
    /// `auffrischung::auswurfmeldung`: das sichtbare Dateifenster und die
    /// verdeckten Tabs sind umgezogen; `{name}`, `{ziel}`, die Einzahl laesst
    /// `{n}` aus.
    AuswurfDateifensterUndVerdeckteTabs,
    /// `auffrischung::auswurfmeldung`: allein verdeckte Tabs sind umgezogen;
    /// `{name}`, `{ziel}`, die Einzahl laesst `{n}` aus.
    AuswurfVerdeckteTabs,
    /// `neuerungen::gekuerzt`: das letzte Glied einer gekuerzten Namensliste,
    /// das den Rest beziffert; der eine Wortlaut fuer jede Liste, die KRK
    /// kuerzt.
    GekuerztWeitere,
    /// Ein ferner Lesevorgang hat Namen uebersprungen, die kein UTF-8 sind.
    FernNamenUebersprungen,
    /// Das Inhaltsverzeichnis eines Archivs hat unsichere oder doppelte
    /// Namen ausgelassen (E3, E4 des Plans der Archive).
    ArchivNamenAusgelassen,
    /// `trenntextvorschau::aufbereiten`: die Zeilen einer CSV- oder
    /// TSV-Datei, als `{zeilen}` in der Kopfzeile.
    TrenntextZeilen,
    /// Ebenso die Spalten, als `{spalten}`.
    TrenntextSpalten,
    /// `Trenntextantwort::ZeilenEingefuegt`: so viele leere Zeilen stehen
    /// ueber der Auswahl der Tabelle einer CSV.
    TrenntextZeilenEingefuegt,
    /// `Trenntextantwort::SpaltenGeloescht`: so viele Spalten sind fort.
    TrenntextSpaltenGeloescht,
    /// `archiv::sqlite`: eine Zelle mit einem BLOB in der TSV einer Tabelle,
    /// als Platzhalter mit seiner Laenge in Bytes; Vorschau und Ausfuhr teilen
    /// ihn (Entscheid
    /// `261023-1507-wie-stehen-null-und-blob-in-der-tsv-einer-sqlite-tabelle.md`).
    SqliteBlob,
    /// `appkit::tabelle`: die Zeilenzahl einer Tabelle in der Spalte
    /// „Groesse“ eines Tabs in einer SQLite-Datenbank und die Summe im
    /// Markierungsstand (Entscheid
    /// `261023-1340-was-zeigt-die-spalte-groesse-einer-tabelle.md`). Nicht
    /// `TrenntextZeilen`, weil dessen Einzahl das Zahlwort ausschreibt und
    /// eine Spalte mit Zahlen eine Ziffer braucht.
    SqliteZeilen,
    /// `trenntextvorschau::aufbereiten_aus`: die gezeigten von den gesamten
    /// Zeilen einer gekuerzten Tabelle in der Kopfzeile; `{n}` ist die
    /// gesamte Zahl aus dem Inhaltsverzeichnis, `{gezeigt}` die gezeigte.
    SqliteZeilenVon,
    /// `pinumstellung::Bericht::satz`: so viele Dateien liegen unter der neuen
    /// PIN, die gehaltene mitgezaehlt; die Einzahl laesst `{n}` aus.
    PinDateienUmgestellt,
    /// Die Kopfzeile des Blattes ueber die Dateien, die es nicht tun; ebenso
    /// gebaut.
    PinDateienNichtUmgestellt,
}

impl Zahlwort {
    /// Alle Zahlwoerter, in der Reihenfolge der Aufzaehlung.
    pub const ALLE: [Zahlwort; 47] = [
        Zahlwort::Byte,
        Zahlwort::NeuerungenEintraegeIn,
        Zahlwort::MarkeGeaendert,
        Zahlwort::MarkeVorgemerkt,
        Zahlwort::MarkeNeu,
        Zahlwort::MarkeKonflikt,
        Zahlwort::MarkeUmbenannt,
        Zahlwort::MarkeUnbekannt,
        Zahlwort::StatuszeileDateienZuGross,
        Zahlwort::StatuszeileDateienNurInDerCloud,
        Zahlwort::StatuszeileMarkierungenAusgeblendet,
        Zahlwort::BildfolgeGrenzeFotos,
        Zahlwort::BildfolgeGrenzeOrdner,
        Zahlwort::BildfolgeGrenzeEintraege,
        Zahlwort::Eintraege,
        Zahlwort::AusgewaehltePositionen,
        Zahlwort::Ordner,
        Zahlwort::VorgangUebersprungen,
        Zahlwort::VorgangAusgelassen,
        Zahlwort::UebersprungenFrage,
        Zahlwort::EinfuegenDateiverweise,
        Zahlwort::LoeschfrageEintraege,
        Zahlwort::LoeschfrageEndgueltig,
        Zahlwort::StartMeldungen,
        Zahlwort::StapelFrage,
        Zahlwort::StapelEintraege,
        Zahlwort::StapelWerdenUmbenannt,
        Zahlwort::StapelBleibenStehen,
        Zahlwort::EditorTrefferErsetzt,
        Zahlwort::EditorZeilenHinterDerLetzten,
        Zahlwort::QuicknoteKopiert,
        Zahlwort::ProtokolltextKopiert,
        Zahlwort::BildfolgeVorbereitet,
        Zahlwort::AuswurfDateifensterUndVerdeckteTabs,
        Zahlwort::AuswurfVerdeckteTabs,
        Zahlwort::GekuerztWeitere,
        Zahlwort::FernNamenUebersprungen,
        Zahlwort::ArchivNamenAusgelassen,
        Zahlwort::TrenntextZeilen,
        Zahlwort::TrenntextSpalten,
        Zahlwort::TrenntextZeilenEingefuegt,
        Zahlwort::TrenntextSpaltenGeloescht,
        Zahlwort::SqliteBlob,
        Zahlwort::SqliteZeilen,
        Zahlwort::SqliteZeilenVon,
        Zahlwort::PinDateienUmgestellt,
        Zahlwort::PinDateienNichtUmgestellt,
    ];
}
