//! Die Textrechnung des Editors: Zeilenindex, Suche und Ersetzen (C5, C6,
//! Schritt 8), das Einlesen und die Sicherungsform (C2, C4, Schritt 9) und die
//! eine Groessen- und Typpruefung vor dem Oeffnen (C2, Schritt 10).
//!
//! Die fuenf Faelle, die das Abnahmekriterium von S8 namentlich nennt:
//!
//! ```text
//! 1  Zeilenindex ueber 10.000 Zeilen gegen einen Durchlauf von Hand
//! 2  Zeilennummer 0 und eine ueber der Zeilenzahl, je mit Kennzeichen
//! 3  Suche in einem Text mit Umlauten und Emojis, Treffer auf Zeichengrenzen
//! 4  Ersetzen aller Treffer, wobei der Ersatztext den Suchtext enthaelt
//! 5  Ersetzen mit leerem Suchtext
//! ```
//!
//! Die beiden Faelle, die das Abnahmekriterium von S9 nennt:
//!
//! ```text
//! 6  Eine Pruefdatei mit CRLF, ohne abschliessenden Umbruch und mit
//!    Bytefolgenmarke: gewandelt beim Lesen, in der Zielform geschrieben
//! 7  Eine Datei, die die Zielform schon hat: Rundreise byteweise unveraendert
//! ```
//!
//! Die fuenf Faelle, die das Abnahmekriterium von S10 nennt:
//!
//! ```text
//!  8  Ein Ordner wird abgewiesen
//!  9  Eine Verknuepfung gilt nach ihrem Ziel
//! 10  Eine Datei von EDITORGRENZE + 1 Bytes wird abgewiesen, nachweislich
//!     ohne gelesen zu werden
//! 11  Eine ungueltige UTF-8-Folge wird abgewiesen, nicht ersetzt
//! 12  Die drei Abweisungsgruende liefern drei verschiedene Meldetexte
//! ```
//!
//! **Die Faelle 1 bis 5 legen keine einzige Datei an**, weil die Textrechnung
//! auf Zeichenketten steht; die Faelle ab 6 pruefen die beiden Enden, an denen
//! Bytes hereinkommen und hinausgehen, und brauchen dafuer einen Pruefordner.
//! Er kommt aus `tests/gemeinsam/`, traegt Prozesskennung und Laufnummer und
//! raeumt sich in `Drop` selbst ab.
//!
//! **Vier Proben stehen seit der Runde 11 daneben**, und sie gehoeren zu keinem
//! der zwoelf Faelle: `datei::bis_zur_grenze_lesen` ist die zweite Huelle um
//! dieselbe Tuer, die eine uebergebene Grenze haelt statt der Editorgrenze. Sie
//! pruefen die Grenze in ihren drei Lagen und drei der vier Werte von
//! `Lesehindernis`. **Der Deskriptormangel steht seit dem 260908 auch hier**,
//! naemlich als Kindprobe unter `ulimit -n 64` fuer `datei::lesen`; die Grenze
//! muss abgesenkt sein, weil `cargo test` sonst die angehobene Grenze der
//! Sitzung erbt. Fuer `bis_zur_grenze_lesen` steht sie weiterhin bei der Probe
//! des Durchlaufs.
//!
//! **Drei weitere stehen seit der Runde 16 daneben**, und auch sie gehoeren zu
//! keinem der zwoelf Faelle: `datei::anlesen` ist die dritte Huelle um dieselbe
//! Tuer und die einzige, die eine zu grosse Datei nicht abweist, sondern
//! anliest. Sie pruefen den Unterschied zur zweiten Huelle an derselben Datei
//! und derselben Zahl sowie die zwei Wege, auf denen `KeineDatei` entsteht.
//!
//! **Fall 10 ist am 260810 auf drei Proben verteilt worden**, weil `oeffnen`
//! seither zuerst oeffnet und danach am Deskriptor prueft (Defekt
//! `260809-1652`). Der eine Byte Unterschied bleibt bei Fall 10 selbst, die
//! benannte Roehre und der Wechsel des Pfades unter der Pruefung kommen daneben,
//! und den Satz "ohne gelesen zu werden" traegt jetzt die Zeitmessung an zwei
//! Gigabyte. Jede der Proben sagt in ihrem Kopf, welchen Teil sie haelt.

use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, mpsc};
use std::time::Duration;

use krk_core::text::datei::{
    Dateiform, LESESTUECK, Lesehindernis, Platzhalterregel, Textstand, Unlesbarkeit, Zeilenenden,
};
use krk_core::text::{Abweisung, Zeilenindex, Zeilenlage, Zeilensprung, datei, suche};

mod gemeinsam;
use gemeinsam::{
    Pruefordner, kind_mit_deskriptorgrenze, kindauftrag, mit_zeitschranke,
    rechtesperre_haelt_oder_abbruch,
};

/// Der Durchlauf von Hand: Byte fuer Byte, ohne die Rechnung des Index.
///
/// Er ist absichtlich anders gebaut als [`Zeilenindex::neu`], das ueber
/// `match_indices` geht. Eine Probe, die dieselbe Rechnung zweimal aufschriebe,
/// pruefte nichts.
fn anfaenge_von_hand(text: &str) -> Vec<usize> {
    let mut anfaenge = vec![0];
    for (stelle, byte) in text.bytes().enumerate() {
        if byte == b'\n' {
            anfaenge.push(stelle + 1);
        }
    }
    anfaenge
}

/// Fall 1: der Zeilenindex einer Datei mit 10.000 Zeilen.
///
/// Die Zeilen tragen Mehrbytezeichen, damit ein Index, der Zeichen statt Bytes
/// zaehlte, hier auffiele und nicht erst in der `NSTextView`.
#[test]
fn zehntausend_zeilen_liefern_dieselben_versaetze_wie_ein_durchlauf_von_hand() {
    let text: String = (1..=10_000)
        .map(|nummer| format!("Zeile {nummer}: Äpfel, Birnen und 🍎\n"))
        .collect();
    let index = Zeilenindex::neu(&text);
    let von_hand = anfaenge_von_hand(&text);

    // 10.000 Umbrueche oeffnen eine leere letzte Zeile: 10.001 Zeilen.
    assert_eq!(index.zeilenzahl(), 10_001);
    assert_eq!(index.zeilenzahl(), von_hand.len());

    for (stelle, erwartet) in von_hand.iter().enumerate() {
        let nummer = stelle + 1;
        assert_eq!(
            index.anfang_der_zeile(nummer),
            Zeilensprung {
                versatz: *erwartet,
                lage: Zeilenlage::Getroffen,
            },
            "Zeile {nummer}"
        );
        assert_eq!(
            index.zeile_am_versatz(*erwartet),
            nummer,
            "der Rueckweg aus Versatz {erwartet}"
        );
        assert!(
            text.is_char_boundary(*erwartet),
            "Versatz {erwartet} liegt nicht auf einer Zeichengrenze"
        );
    }
}

/// Fall 2: die Zeilennummer 0 und eine ueber der Zeilenzahl.
///
/// Beide liefern ein Ergebnis samt Kennzeichen. Das zweite Abnahmekriterium
/// von C5 verlangt fuer die zu grosse Nummer den Sprung an das Dateiende und
/// eine Meldung; die Meldung braucht das Kennzeichen, und deshalb steht es hier
/// und nicht nur der Versatz.
#[test]
fn die_null_und_eine_zu_grosse_nummer_liefern_je_ein_kennzeichen() {
    let text = "eins\nzwei\ndrei";
    let index = Zeilenindex::neu(text);
    assert_eq!(index.zeilenzahl(), 3);

    assert_eq!(
        index.anfang_der_zeile(0),
        Zeilensprung {
            versatz: 0,
            lage: Zeilenlage::VorDerErsten,
        }
    );
    assert_eq!(
        index.anfang_der_zeile(4),
        Zeilensprung {
            versatz: text.len(),
            lage: Zeilenlage::HinterDerLetzten,
        }
    );
    assert_eq!(
        index.anfang_der_zeile(3),
        Zeilensprung {
            versatz: 10,
            lage: Zeilenlage::Getroffen,
        },
        "die letzte Zeile selbst ist getroffen"
    );

    // Dieselbe Regel, mit abschliessendem Umbruch: das Dateiende ist dann der
    // Anfang der leeren letzten Zeile.
    let mit_umbruch = Zeilenindex::neu("eins\nzwei\n");
    assert_eq!(
        mit_umbruch.anfang_der_zeile(99),
        Zeilensprung {
            versatz: 10,
            lage: Zeilenlage::HinterDerLetzten,
        }
    );
}

/// Fall 3: eine Suche in einem Text mit Umlauten und Emojis.
///
/// Gepruefte Zusage ist nicht nur, dass gefunden wird, sondern **wo**: jede
/// Grenze liegt auf einer Zeichengrenze, und der ausgeschnittene Bereich ist
/// buchstaeblich der Suchtext.
#[test]
fn treffer_in_umlauten_und_emojis_liegen_auf_zeichengrenzen() {
    let text = "Äpfel 🍎 und Birnen\nnoch mehr Äpfel 🍎 im Korb\n";

    for gesucht in ["Äpfel", "🍎", "Birnen"] {
        let treffer = suche::alle(text, gesucht);
        assert!(!treffer.is_empty(), "{gesucht} nicht gefunden");
        // Kein Treffer liegt mitten in einem Mehrbytezeichen: gesucht wird
        // ueber Zeichen und nicht ueber Bytes. Das haelt diese Schleife und
        // nicht eine Zusicherung ueber eine gueltige Teilzeichenfolge — ein
        // `&str` traegt keine halben Zeichen, an denen sich das messen liesse.
        for fund in &treffer {
            assert!(
                text.is_char_boundary(fund.anfang) && text.is_char_boundary(fund.ende),
                "{gesucht}: {fund:?} liegt nicht auf Zeichengrenzen"
            );
            assert_eq!(&text[fund.anfang..fund.ende], gesucht);
        }
    }

    assert_eq!(suche::alle(text, "Äpfel").len(), 2);
    assert_eq!(suche::alle(text, "🍎").len(), 2);

    // Der Zeilenindex und die Suche meinen dieselben Versaetze: der zweite
    // Treffer steht in der zweiten Zeile.
    let index = Zeilenindex::neu(text);
    let zweiter = suche::alle(text, "Äpfel")[1];
    assert_eq!(index.zeile_am_versatz(zweiter.anfang), 2);

    // Eine Teilzeichenfolge ueber ein Mehrbytezeichen hinweg kommt genau
    // einmal vor.
    assert_eq!(suche::alle(text, "pfel 🍎 und").len(), 1);
}

/// Fall 4: ein Ersetzen ueber alle Treffer, bei dem der Ersatztext den
/// Suchtext enthaelt.
///
/// Der Lauf muss enden. Er tut es, weil er auf der Trefferliste des alten
/// Standes steht; ein Lauf, der nach jedem Ersatz erneut suchte, liefe hier
/// bis zum Speicherende.
#[test]
fn ein_ersatz_der_den_suchtext_enthaelt_endet_und_zaehlt_richtig() {
    let ergebnis = suche::alle_ersetzen("foo bar foo baz foo", "foo", "foofoo");
    assert_eq!(ergebnis.zahl, 3);
    assert_eq!(ergebnis.stand, "foofoo bar foofoo baz foofoo");

    // Derselbe Fall beim einzelnen Ersetzen: der naechste Treffer liegt hinter
    // dem eingesetzten Text und nicht darin.
    let text = "foo foo";
    let erster = suche::alle(text, "foo")[0];
    let einzeln = suche::einen_ersetzen(text, "foo", "xfoox", erster);
    assert_eq!(einzeln.stand, "xfoox foo");
    assert_eq!(einzeln.naechster.map(|fund| fund.anfang), Some(6));

    // Ein Ersatztext, der kuerzer ist als der Suchtext, laesst den Stand
    // schrumpfen; die Zahl bleibt die Zahl der alten Treffer.
    let kuerzer = suche::alle_ersetzen("aaaa", "aa", "a");
    assert_eq!(kuerzer.zahl, 2);
    assert_eq!(kuerzer.stand, "aa");
}

/// Fall 5: ein Ersetzen mit leerem Suchtext.
///
/// Null Treffer, und der Stand kommt unveraendert zurueck. `str::replace`
/// setzte den Ersatz hier an jede Zeichengrenze; der Modulkopf von
/// `text::suche` haelt fest, warum diese Datei ihn deshalb nicht benutzt.
#[test]
fn ein_leerer_suchtext_liefert_null_treffer_und_aendert_nichts() {
    let text = "Äpfel 🍎 und Birnen";

    assert!(suche::alle(text, "").is_empty());

    let ergebnis = suche::alle_ersetzen(text, "", "-");
    assert_eq!(ergebnis.zahl, 0);
    assert_eq!(ergebnis.stand, text);

    // Auch der leere Text mit leerem Suchtext bleibt, was er ist.
    let leer = suche::alle_ersetzen("", "", "-");
    assert_eq!(leer.zahl, 0);
    assert_eq!(leer.stand, "");
}

// ---------------------------------------------------------------------------
// Schritt 9: das Einlesen und die Sicherungsform
// ---------------------------------------------------------------------------

fn bytes_von(pfad: &Path) -> Vec<u8> {
    fs::read(pfad).expect("Datei laesst sich nicht lesen")
}

/// Fall 6: die Pruefdatei, die alle drei Abweichungen zugleich traegt.
///
/// CRLF, kein abschliessender Umbruch, eine Bytefolgenmarke. Gesichert wird
/// **ohne jede Aenderung** am Stand, weil der Preis der Entscheidung vom
/// 260808-0043 genau dort anfaellt: das Sichern aendert Zeilen, die der Nutzer
/// nicht angefasst hat. Diese Probe haelt fest, dass es so gewollt ist.
#[test]
fn die_drei_abweichungen_verschwinden_beim_lesen_und_kommen_nicht_zurueck() {
    let ordner = Pruefordner::neu("sicherungsform");
    let mut roh = Vec::from("\u{feff}".as_bytes());
    roh.extend_from_slice(b"erste\r\nzweite\r\ndritte ohne Umbruch");
    let pfad = ordner.datei("windows.txt", &roh);

    // Was hereinkommt, traegt alle drei Abweichungen.
    assert_eq!(&roh[..3], b"\xef\xbb\xbf", "die Probe braucht die Marke");
    assert!(roh.contains(&0x0D), "die Probe braucht CRLF");
    assert_ne!(*roh.last().unwrap(), 0x0A, "die Probe braucht kein Ende");

    let stand = datei::einlesen(bytes_von(&pfad)).expect("die Datei ist Text");

    // Nach dem Einlesen: kein Wagenruecklauf, keine fuehrende Marke.
    assert!(!stand.contains('\r'), "der Stand traegt noch ein \\r");
    assert!(
        !stand.starts_with('\u{feff}'),
        "der Stand traegt noch die Marke"
    );
    assert_eq!(stand, "erste\nzweite\ndritte ohne Umbruch");

    // Der Zeilenindex sieht drei Zeilen und nicht sechs halbe.
    assert_eq!(Zeilenindex::neu(&stand).zeilenzahl(), 3);

    datei::sichern(&pfad, &stand, Dateiform::GEHALTEN).expect("das Sichern scheitert nicht");
    let geschrieben = bytes_von(&pfad);

    assert!(
        !geschrieben.contains(&0x0D),
        "auf der Platte steht ein 0x0D"
    );
    assert_eq!(
        geschrieben.last(),
        Some(&0x0A),
        "die Datei endet nicht auf einem Umbruch"
    );
    assert_ne!(
        &geschrieben[geschrieben.len() - 2..],
        b"\n\n",
        "es ist mehr als genau ein abschliessender Umbruch"
    );
    assert_ne!(
        &geschrieben[..3],
        b"\xef\xbb\xbf",
        "auf der Platte steht wieder eine Marke"
    );
    assert_eq!(
        geschrieben.as_slice(),
        b"erste\nzweite\ndritte ohne Umbruch\n"
    );

    // Und die Nachbardatei aus `ablage::atomar` liegt nicht herum.
    let namen: Vec<_> = fs::read_dir(ordner.pfad())
        .expect("der Pruefordner laesst sich nicht lesen")
        .map(|eintrag| eintrag.expect("Eintrag").file_name())
        .collect();
    assert_eq!(
        namen,
        ["windows.txt"],
        "die Nachbardatei ist liegengeblieben"
    );
}

/// Fall 7: eine Datei, die die Zielform schon hat, ueberlebt die Rundreise
/// byteweise.
///
/// Das ist die Gegenprobe zu Fall 6: die Wandlung greift **nur** dort, wo
/// etwas zu wandeln ist. Der leere Stand steht mit dabei, weil er der einzige
/// Fall ist, in dem kein abschliessender Umbruch angehaengt wird.
#[test]
fn die_zielform_ueberlebt_die_rundreise_byteweise() {
    let ordner = Pruefordner::neu("rundreise");

    for (name, inhalt) in [
        ("gewoehnlich.txt", "eins\nzwei\nÄpfel 🍎\n".as_bytes()),
        ("leerzeile-am-ende.txt", b"eins\n\n\n".as_slice()),
        ("leer.txt", b"".as_slice()),
        ("eine-zeile.txt", b"nur eine\n".as_slice()),
    ] {
        let pfad = ordner.datei(name, inhalt);
        let stand = datei::einlesen(bytes_von(&pfad)).expect("die Datei ist Text");
        datei::sichern(&pfad, &stand, Dateiform::GEHALTEN).expect("das Sichern scheitert nicht");
        assert_eq!(
            bytes_von(&pfad).as_slice(),
            inhalt,
            "{name} kam veraendert zurueck"
        );
    }
}

/// Der einzelne Wagenruecklauf, wie ihn alte Mac-Dateien tragen, wird
/// ebenfalls zu `\n` und nicht zu nichts.
///
/// Er ist der Fall, in dem eine Wandlung, die nur `\r\n` kennt, den ganzen
/// Text in eine einzige Zeile zoege.
#[test]
fn ein_einzelner_wagenruecklauf_wird_zu_einem_umbruch() {
    let stand = datei::einlesen(Vec::from(b"eins\rzwei\rdrei".as_slice())).expect("das ist Text");
    assert_eq!(stand, "eins\nzwei\ndrei");
    assert_eq!(Zeilenindex::neu(&stand).zeilenzahl(), 3);

    // Gemischt in einer Datei: jede der drei Formen liefert genau einen
    // Umbruch, und aus `\r\n` werden nicht zwei.
    let gemischt = datei::einlesen(Vec::from(b"a\r\nb\rc\nd".as_slice())).expect("das ist Text");
    assert_eq!(gemischt, "a\nb\nc\nd");
}

/// `in_gehaltene_form` ist die eine Stelle, und sie ist von aussen erreichbar.
///
/// Der Fall, der ansteht, ist der Ersatztext des Suchen-und-Ersetzens aus C5
/// (Schritt 37): er kommt aus einem Eingabefeld und kann ein `\r` tragen.
/// Wer ihn ungewandelt in den Stand setzt, bricht die Zusage; wer ihn hier
/// hindurchfuehrt, braucht keine eigene Wandlung zu schreiben.
#[test]
fn ein_ersatztext_geht_durch_dieselbe_stelle_wie_das_eingelesene() {
    let ersatz = datei::in_gehaltene_form(String::from("erste\r\nzweite"));
    assert_eq!(ersatz, "erste\nzweite");

    let stand = datei::einlesen(Vec::from(b"vorher X nachher\n".as_slice())).expect("das ist Text");
    let ergebnis = suche::alle_ersetzen(&stand, "X", &ersatz);
    assert_eq!(ergebnis.zahl, 1);
    assert!(
        !ergebnis.stand.contains('\r'),
        "der neue Stand traegt ein \\r"
    );
    assert_eq!(ergebnis.stand, "vorher erste\nzweite nachher\n");

    // Ein Text, der die Form schon hat, kommt woertlich zurueck.
    let unveraendert = datei::in_gehaltene_form(String::from("Äpfel 🍎\n"));
    assert_eq!(unveraendert, "Äpfel 🍎\n");
}

/// Die Frage, an der die Wandlung ihren kurzen Weg nimmt, ist von aussen
/// erreichbar und beantwortet dieselbe Sache wie die Wandlung selbst.
///
/// Der Editor fragt sie, um zu erfahren, ob seine Textflaeche nachzuziehen ist;
/// die Zusicherung unten haelt beide aneinander, damit die Pruefung nicht gegen
/// eine andere Bedingung laeuft als die Wandlung.
#[test]
fn die_frage_nach_der_gehaltenen_form_und_die_wandlung_sagen_dasselbe() {
    for text in [
        "",
        "eins\nzwei\n",
        "Äpfel 🍎\n",
        "eins\r\nzwei",
        "alter Mac\rmit einzelnem Ruecklauf",
        "\u{feff}mit fuehrender Marke\n",
        "ohne fuehrende\u{feff}Marke\n",
    ] {
        let gewandelt = datei::in_gehaltene_form(text.to_owned());
        assert_eq!(
            datei::ist_in_gehaltener_form(text),
            gewandelt == text,
            "die Frage und die Wandlung sind sich uneins ueber {text:?}"
        );
        assert!(
            datei::ist_in_gehaltener_form(&gewandelt),
            "das Ergebnis der Wandlung ist in gehaltener Form: {gewandelt:?}"
        );
    }
}

/// Der Defekt 260810-0215, an dem Stueck gemessen, das ihn behebt.
///
/// Die Textflaeche des Editors traegt ein eingefuegtes `\r\n` zeichengetreu,
/// der gehaltene Stand traegt danach ein `\n`. Wer die Schreibmarke der Flaeche
/// unbesehen in den Stand traegt, landet von der eingefuegten Stelle an je `\r`
/// ein Zeichen zu weit hinten; diese Rechnung setzt sie dorthin, wo sie stand.
#[test]
fn eine_stelle_wandert_mit_der_wandlung_in_die_gehaltene_form() {
    let flaeche = "erste\r\nzweite\r\ndritte";
    let stand = datei::in_gehaltene_form(flaeche.to_owned());
    assert_eq!(stand, "erste\nzweite\ndritte");

    // Die Schreibmarke steht hinter „zweite“. Unverrechnet zeigte dieselbe Zahl
    // im Stand schon in die dritte Zeile — das ist der Defekt.
    let hinter_zweite = 13;
    assert_eq!(&flaeche[..hinter_zweite], "erste\r\nzweite");
    assert_eq!(&stand[..hinter_zweite], "erste\nzweite\n");

    let gerechnet = datei::versatz_nach_der_wandlung(flaeche, hinter_zweite, &stand);
    assert_eq!(&stand[..gerechnet], "erste\nzweite");

    // Jede Zeichengrenze des ungewandelten Textes landet auf einer Grenze des
    // gewandelten, keine ueberholt eine davor, und was hinter der Stelle steht,
    // ist auf beiden Seiten dasselbe.
    let mut vorige = 0;
    for stelle in (0..=flaeche.len()).filter(|s| flaeche.is_char_boundary(*s)) {
        let ziel = datei::versatz_nach_der_wandlung(flaeche, stelle, &stand);
        assert!(
            stand.is_char_boundary(ziel),
            "die Stelle {stelle} landet neben einer Zeichengrenze"
        );
        assert!(ziel >= vorige, "die Stelle {stelle} ueberholt die davor");
        vorige = ziel;
        assert_eq!(
            &stand[ziel..],
            datei::in_gehaltene_form(flaeche[stelle..].to_owned()),
            "hinter der Stelle {stelle} stehen zwei verschiedene Texte"
        );
    }

    // Die fuehrende Bytefolgenmarke faellt weg und verschiebt alles dahinter.
    let mit_marke = "\u{feff}Äpfel\r\n🍎";
    let ohne_marke = datei::in_gehaltene_form(mit_marke.to_owned());
    assert_eq!(ohne_marke, "Äpfel\n🍎");
    assert_eq!(
        datei::versatz_nach_der_wandlung(mit_marke, 0, &ohne_marke),
        0
    );
    assert_eq!(
        datei::versatz_nach_der_wandlung(mit_marke, mit_marke.len(), &ohne_marke),
        ohne_marke.len()
    );
}

/// Abgeschnitten wird allein die **fuehrende** Marke.
///
/// Ein `U+FEFF` mitten im Text ist ein Zeichen des Nutzers und kein Rahmen.
#[test]
fn eine_marke_mitten_im_text_bleibt_stehen() {
    let mut roh = Vec::from("\u{feff}".as_bytes());
    roh.extend_from_slice("eins\u{feff}zwei\n".as_bytes());
    let stand = datei::einlesen(roh).expect("das ist Text");
    assert_eq!(stand, "eins\u{feff}zwei\n");
}

/// Ungueltiges UTF-8 liefert keinen Stand und keine Ersatzzeichen.
///
/// Welchen Satz der Nutzer dazu liest, entscheidet der Abweisungsgrund aus
/// Schritt 10; hier steht allein, dass nichts durchkommt.
#[test]
fn ungueltiges_utf8_liefert_keinen_stand() {
    assert!(datei::einlesen(Vec::from(b"gueltig \xff\xfe kaputt".as_slice())).is_none());
    assert!(datei::einlesen(Vec::from(b"\x80".as_slice())).is_none());
    assert!(datei::einlesen(Vec::new()).is_some(), "leer ist gueltig");
}

/// Die Sicherungsform in ihren drei Faellen, ohne eine einzige Datei.
///
/// Sie sind ueberschneidungsfrei und vollstaendig: leer, endet auf `\n`,
/// alles Uebrige.
#[test]
fn die_sicherungsform_haengt_genau_einen_umbruch_an_und_raeumt_hinten_nicht_auf() {
    assert_eq!(datei::sicherungsform(""), "");
    assert_eq!(datei::sicherungsform("ohne"), "ohne\n");
    assert_eq!(datei::sicherungsform("mit\n"), "mit\n");
    assert_eq!(
        datei::sicherungsform("zwei leere Zeilen\n\n\n"),
        "zwei leere Zeilen\n\n\n",
        "die leeren Zeilen am Ende sind Text des Nutzers"
    );
}

// ---------------------------------------------------------------------------
// Schritt 10: die eine Groessen- und Typpruefung vor dem Oeffnen
// ---------------------------------------------------------------------------

// Die fuenf Faelle, die das Abnahmekriterium von S10 namentlich nennt:
//
//  8  Ein Ordner wird abgewiesen
//  9  Eine Verknuepfung gilt nach ihrem Ziel: auf eine Textdatei angenommen,
//     auf einen Ordner abgewiesen
// 10  Eine Datei von EDITORGRENZE + 1 Bytes wird abgewiesen, und zwar
//     nachweislich, ohne gelesen zu werden — auf drei Proben verteilt, siehe
//     den Modulkopf
// 11  Eine Datei mit ungueltiger UTF-8-Folge wird abgewiesen und nicht mit
//     Ersatzzeichen geliefert
// 12  Die drei Abweisungsgruende liefern drei verschiedene Meldetexte

/// Ruft [`datei::oeffnen`] auf einem eigenen Faden und gibt die Antwort nur
/// heraus, wenn sie innerhalb der Schranke kommt.
///
/// **Der Grund ist die Art des Defekts, der hier geprueft wird:** ein
/// blockierendes `open` liefert kein falsches Ergebnis, sondern gar keines. Ohne
/// Schranke waere das ein stehender Probelauf, und `cargo test` haette nichts zu
/// melden als Stillstand. Mit ihr gibt es einen Befund mit Namen.
///
/// Der Faden bleibt im Fehlerfall stehen, wo er steht. Er stirbt mit dem
/// Probelauf, und ein Deskriptor, der nie aufgeht, haelt nichts fest.
fn oeffnen_mit_zeitschranke(pfad: &Path, schranke: Duration) -> Result<String, Abweisung> {
    let pfad = pfad.to_path_buf();
    mit_zeitschranke("oeffnen", schranke, move || {
        datei::oeffnen(&pfad).map(|geoeffnet| geoeffnet.stand)
    })
}

/// Fall 8: ein Ordner wird abgewiesen.
///
/// Er ist der eine Fall, den der Datensatz namentlich als sicher abgewiesen
/// nennt, und er braucht keine eigene Regel: er ist keine gewoehnliche Datei,
/// und daran scheitert er.
#[test]
fn ein_ordner_wird_abgewiesen() {
    let ordner = Pruefordner::neu("oeffnen-ordner");
    let unterordner = ordner.ordner("ein-ordner");

    let ergebnis = datei::oeffnen(&unterordner);
    assert!(
        matches!(ergebnis, Err(Abweisung::KeinGueltigesZiel { .. })),
        "der Ordner kam nicht als kein gueltiges Ziel zurueck: {ergebnis:?}"
    );
    assert!(
        ergebnis.unwrap_err().meldung().contains("Ordner"),
        "die Meldung nennt den Ordner nicht"
    );
}

/// Fall 9: eine Verknuepfung gilt nach dem, worauf sie zeigt.
///
/// Das ist die Wahl `metadata` statt `symlink_metadata`, und sie ist an drei
/// Zielen gepruefft: Textdatei, Ordner, ins Leere.
#[test]
fn eine_verknuepfung_gilt_nach_ihrem_ziel() {
    let ordner = Pruefordner::neu("oeffnen-verknuepfung");
    let textdatei = ordner.datei("ziel.txt", b"eins\nzwei\n");
    let unterordner = ordner.ordner("ziel-ordner");

    let auf_text = ordner.verknuepfung("auf-text", &textdatei);
    assert_eq!(
        datei::oeffnen(&auf_text).map(|geoeffnet| geoeffnet.stand),
        Ok(String::from("eins\nzwei\n")),
        "die Verknuepfung auf eine Textdatei wurde nicht angenommen"
    );

    let auf_ordner = ordner.verknuepfung("auf-ordner", &unterordner);
    assert!(
        matches!(
            datei::oeffnen(&auf_ordner),
            Err(Abweisung::KeinGueltigesZiel { .. })
        ),
        "die Verknuepfung auf einen Ordner wurde nicht abgewiesen"
    );

    let ins_leere = ordner.verknuepfung("ins-leere", ordner.unter("gibt-es-nicht"));
    assert!(
        matches!(
            datei::oeffnen(&ins_leere),
            Err(Abweisung::KeinGueltigesZiel { .. })
        ),
        "die Verknuepfung ins Leere wurde nicht abgewiesen"
    );
}

/// Fall 10: eine Datei ueber der Grenze wird abgewiesen, **ohne gelesen zu
/// werden**.
///
/// # Der Nachweis ist am 260810 neu geschnitten worden
///
/// Bis dahin hing er an den Rechten: zwei Loecher, gleich angelegt, beide mit
/// Rechten 000, um genau ein Byte verschieden. Das ueber der Grenze kam als
/// `ZuGross` zurueck, das auf der Grenze als Lesefehler, und der Unterschied
/// zeigte, dass die Groessenpruefung vor dem Oeffnen lag.
///
/// Genau davor liegt sie nicht mehr. Seit `oeffnen` **zuerst oeffnet** und danach
/// am Deskriptor prueft, scheitern beide gesperrten Dateien schon am Oeffnen, und
/// die Rechte trennen nichts mehr. Ein Recht, das ein Lesen ohne ein Oeffnen
/// verbietet, gibt es auch nicht: POSIX prueft das Leserecht beim `open`. Der
/// alte Schnitt war damit nicht ungenau, sondern gegenstandslos.
///
/// # Was diese Probe jetzt belegt, und was die Nachbarin belegt
///
/// Hier steht der deterministische Teil: **der eine Byte Unterschied
/// entscheidet, und unterhalb der Grenze wird wirklich gelesen.**
///
/// ```text
///   EDITORGRENZE + 1 Bytes  ──> ZuGross, und der Wert traegt die Groesse
///   EDITORGRENZE     Bytes  ──> angenommen, 16 MB Stand, also gelesen
/// ```
///
/// Die zweite Zeile ist die tragende: ohne sie koennte die erste auch von einer
/// Funktion kommen, die ueberhaupt nichts liest.
///
/// **Dass im Fall `ZuGross` keine Bytes flossen, belegt sie nicht**, und das ist
/// keine Nachlaessigkeit, sondern eine Eigenschaft der Bauart: die Schranke
/// `take(EDITORGRENZE + 1)` liefert auch dann `ZuGross`, wenn erst gelesen und
/// dann geprueft wuerde. Im **Ergebnis** sind die beiden Reihenfolgen nicht zu
/// unterscheiden, allein im **Aufwand**. Diesen Teil traegt
/// `zwei_gigabyte_werden_ohne_arbeitsspeicher_abgewiesen` weiter unten. Die
/// beiden Proben zusammen sind der Nachweis von S10, und keine von beiden ist es
/// allein.
#[test]
fn eine_datei_ueber_der_grenze_wird_abgewiesen_ohne_gelesen_zu_werden() {
    let ordner = Pruefordner::neu("oeffnen-grenze");

    let ueber_der_grenze = ordner.luecke("zu-gross.log", datei::EDITORGRENZE + 1);
    let auf_der_grenze = ordner.luecke("gerade-noch.log", datei::EDITORGRENZE);

    assert_eq!(
        datei::oeffnen(&ueber_der_grenze),
        Err(Abweisung::ZuGross {
            pfad: ueber_der_grenze.clone(),
            groesse: datei::EDITORGRENZE + 1,
        }),
        "die zu grosse Datei kam nicht als zu gross zurueck"
    );

    let stand = datei::oeffnen(&auf_der_grenze)
        .map(|geoeffnet| geoeffnet.stand)
        .expect("die Datei auf der Grenze gehoert gelesen, sonst belegt die Probe nichts");
    assert_eq!(
        stand.len() as u64,
        datei::EDITORGRENZE,
        "die Datei auf der Grenze wurde nicht vollstaendig gelesen"
    );
}

/// Fall 10, zweiter Teil: eine benannte Roehre haelt das Oeffnen nicht an.
///
/// Die Roehre hat keinen Schreiber, und ein `File::open` darauf wartet, bis
/// jemand hineinschreibt — hier also fuer immer. Dass die Probe mit einem Befund
/// endet und nicht mit Stillstand, besorgt [`oeffnen_mit_zeitschranke`].
///
/// **Zwei Aussagen, und die zweite ist die kleinere.** Abgewiesen wird die Roehre
/// mit dem Satz "das ist keine gewoehnliche Datei", und dass dieser Satz auf eine
/// Roehre wirklich greift, war bis zum 260810 ungeprueft: `tests/text.rs` deckte
/// den Ordner ab und die Verknuepfung, aber kein Ding, das sich oeffnen laesst
/// und doch keine Datei ist. Dass die Antwort ueberhaupt kommt, ist die groessere
/// Aussage, und sie haengt am `O_NONBLOCK` in
/// `verzeichnis::sys::ohne_warten_oeffnen`. Wer es dort herausnimmt, sieht diese
/// Probe stehen bleiben, statt einen Zweig weniger zu treffen.
#[test]
fn eine_benannte_roehre_wird_abgewiesen_und_haelt_das_oeffnen_nicht_an() {
    let ordner = Pruefordner::neu("oeffnen-roehre");
    let roehre = ordner.roehre("ohne-schreiber");

    let ergebnis = oeffnen_mit_zeitschranke(&roehre, Duration::from_secs(5));

    assert!(
        matches!(&ergebnis, Err(Abweisung::KeinGueltigesZiel { .. })),
        "die Roehre kam nicht als kein gueltiges Ziel zurueck: {ergebnis:?}"
    );
    let meldung = ergebnis.unwrap_err().meldung();
    assert!(
        meldung.contains("keine gewöhnliche Datei"),
        "die Meldung nennt den Grund nicht: {meldung}"
    );
}

/// Eine gesperrte Datei scheitert am Oeffnen, und der Systemfehler kommt mit.
///
/// Diese Probe steht hier, weil der alte Schnitt von Fall 10 sie beilaeufig
/// mitbelegt hat: dort waren beide Dateien mit Rechten 000 angelegt. Nach dem
/// Umbau auf den Deskriptor liegt das fehlende Leserecht **vor** jeder Pruefung,
/// und dass es dann als `KeinGueltigesZiel` mit dem Grund des Systems ankommt und
/// nicht verschluckt wird, gehoert weiter geprueft.
#[test]
fn eine_gesperrte_datei_kommt_mit_dem_systemfehler_zurueck() {
    use std::os::unix::fs::PermissionsExt;

    let ordner = Pruefordner::neu("oeffnen-gesperrt");
    let gesperrt = ordner.datei("verschlossen.txt", b"eins\n");
    fs::set_permissions(&gesperrt, fs::Permissions::from_mode(0o000))
        .expect("Rechte lassen sich nicht setzen");

    rechtesperre_haelt_oder_abbruch(
        "eine gesperrte Datei kommt mit dem Systemfehler zurueck",
        fs::read(&gesperrt).is_err(),
    );

    let ergebnis = datei::oeffnen(&gesperrt);
    let Err(Abweisung::KeinGueltigesZiel { grund, .. }) = &ergebnis else {
        panic!("die gesperrte Datei kam nicht als kein gueltiges Ziel zurueck: {ergebnis:?}");
    };
    assert!(
        !grund.is_empty(),
        "der Grund ist leer, der Systemfehler ist unterwegs verlorengegangen"
    );
}

/// Fall 10, dritter Teil: der Pfad wechselt seine Art, waehrend geoeffnet wird.
///
/// Das ist der Defekt `260809-1652` in seiner eigentlichen Gestalt. Die alte
/// Fassung fragte `stat(2)` auf den Pfad und oeffnete danach denselben Pfad ein
/// zweites Mal; wurde er in dieser Spanne gegen eine benannte Roehre getauscht,
/// hing das Oeffnen. Ein Faden tauscht hier genau das, waehrend ein zweiter
/// [`datei::oeffnen`] ruft, und zwar tausendfach.
///
/// # Der Tausch ist nachgemessen und nicht nur gemeint
///
/// Die alte Fassung von `oeffnen` faellt an dieser Probe wirklich aus: mit der
/// alten Reihenfolge eingesetzt bleibt der Lesefaden in `File::open` an der
/// Roehre stehen und die Zeitschranke unten schlaegt zu (am 260810 gemessen, ein
/// Lauf). Das ist der Grund, aus dem der Tauscher so aussieht, wie er aussieht,
/// und nicht einfacher:
///
/// - **Der umkaempfte Pfad ist zu jedem Zeitpunkt vorhanden**, einmal als Datei
///   und einmal als Roehre. Ein Tauscher, der wegbenennt und zuruecklegt, laesst
///   den Pfad die meiste Zeit **fehlen**; der Lesefaden sieht dann grosse Teile
///   der Zeit gar nichts, und das Fenster zwischen Pruefung und Oeffnen wird nie
///   getroffen. So gebaut lief die Probe auch unter der alten Fassung durch und
///   belegte nichts.
/// - Gelegt wird ueber eine **harte Verknuepfung auf eine Vorlage** und ein
///   `rename` darueber. `rename` ersetzt in einem Zug, und die Vorlage bleibt
///   liegen, statt mitzuwandern.
/// - **`rename` auf denselben Inode tut nichts und meldet Erfolg** (so schreibt
///   POSIX es vor). Deshalb wechseln Datei und Roehre streng ab, und deshalb
///   raeumt die Schleife ihre Zwischenverknuepfung vorher weg: bliebe sie
///   liegen, scheiterte die naechste Verknuepfung, und der Tauscher hoerte nach
///   einem Tausch auf.
///
/// Genau das faengt die Zaehlung unten ab. **Ein Tauscher, der still aufhoert,
/// laesst die Probe nicht durchlaufen, sondern ausfallen** — sonst waere das die
/// Sorte Probe, die gruen ist, weil sie nichts mehr tut.
///
/// # Der Lesefaden wartet auf den Tauscher und nicht auf eine Zahl
///
/// Die Schleife unten laeuft, bis **beides** erreicht ist: die Zahl der
/// Durchlaeufe und die Zahl der Tausche. Eine feste Zahl von Durchlaeufen allein
/// genuegt nicht, und das ist gemessen und nicht befuerchtet: im Profil `release`
/// ist der Lesefaden so viel schneller, dass er seine 20.000 Durchlaeufe hinter
/// sich hat, bevor der Tauscher tausend Tausche geschafft hat (am 260810
/// beobachtet: 994). Die Probe waere dann im einen Profil aussagekraeftig und im
/// anderen nicht. Mit der Kopplung an den Zaehler richtet sie sich nach dem
/// langsameren der beiden, was auch immer das auf dem Geraet ist.
///
/// Die Obergrenze daneben ist die Notbremse: haelt der Tauscher an, laeuft der
/// Lesefaden nicht ewig, sondern kommt zurueck und laesst die Zaehlung ausfallen.
///
/// # Der Elternteil wartet auf Stillstand und nicht auf eine Gesamtdauer
///
/// Bis zum 260908 stand hier ein `recv_timeout(15 s)` ueber den ganzen Lauf.
/// Der hat nicht die Zusage der Probe gemessen, sondern die Belegung der
/// Maschine: allein gefahren brauchte der Lauf 8,3 bis 9,2 Sekunden, unter
/// einem parallelen Bau riss er die Frist regelmaessig, und die Meldung
/// entschied sich dann fuer „das Oeffnen haengt an der benannten Roehre",
/// obwohl sie den Zeitmangel davon nicht trennen konnte. Drei Datensaetze
/// halten das fest: `shared/issues/260815-1019_*_die-wettrennprobe-des-oeffnens-
/// ist-lastabhaengig-*`, `260816-0055_*_die-wettrennprobe-*-faellt-gelegentlich-
/// aus.md` und `260823-1436_*_die-wettrennprobe-des-oeffnens-braucht-allein-
/// neun-sekunden-*`.
///
/// **Gemessen wird jetzt die Frage, die die Probe wirklich stellt: haengt ein
/// einzelner Aufruf.** Der Lesefaden schreibt vor jedem Aufruf die Nummer
/// seines Durchlaufs in einen Zaehler; der Elternteil wacht alle
/// [`STILLSTANDSFRIST`] auf und urteilt allein dann, wenn sich der Zaehler in
/// der ganzen Frist nicht bewegt hat. Eine langsame Maschine verlaengert den
/// Lauf und macht ihn nicht rot, denn der Lesefaden kommt weiter voran; ein
/// haengendes `open` bewegt den Zaehler gar nicht mehr.
///
/// Damit ist die Frage nach der richtigen Marge weg, statt beantwortet zu
/// werden: es gibt keine Gesamtfrist mehr, an der sich eine Marge bemessen
/// liesse. Ein Lauf ohne Defekt endet immer, denn `HOECHSTENS_DURCHLAEUFE`
/// begrenzt den Lesefaden; die einzige Lage, in der er nicht endet, ist genau
/// die gesuchte.
///
/// Was auch der Stillstandszaehler nicht trennt: eine Maschine, die ueber eine
/// ganze Frist gar nichts rechnet, saehe aus wie ein Haenger. Die Meldung sagt
/// das, statt sich fuer eine der beiden Ursachen zu entscheiden.
///
/// # Was die Probe zusagt und was nicht
///
/// - **Unter der heutigen Bauart kann sie nicht ausfallen.** Es gibt nur noch
///   einen Aufruf, der den Namen aufloest, also kein Fenster, in dem er sich
///   aendern koennte. Jede Antwort ist entweder der Inhalt der Datei oder eine
///   Abweisung mit Grund, und beides kommt sofort.
/// - **Unter der alten Bauart faellt sie mit hoher Wahrscheinlichkeit aus, nicht
///   mit Sicherheit.** Ob ein Tausch in das schmale Fenster faellt, entscheidet
///   der Ablaufplaner; erzwingen laesst sich ein Wettrennen von aussen nicht.
///   Deshalb stehen beide Zahlen hoch.
///
/// `NichtAlsTextLesbar` und `ZuGross` kommen nicht vor: die Vorlage traegt fuenf
/// Bytes gueltiges UTF-8, und die Roehre faellt am Typ heraus, bevor irgendetwas
/// gelesen wird.
#[test]
fn ein_wechsel_der_art_unter_dem_oeffnen_haelt_nichts_an() {
    // Wie oft mindestens geoeffnet und wie oft mindestens getauscht wird; die
    // Schleife laeuft, bis beides erreicht ist. Die dritte Zahl ist die
    // Notbremse fuer den Fall, dass der Tauscher stehen bleibt.
    const DURCHLAEUFE: usize = 20_000;
    const MINDESTENS_GETAUSCHT: u64 = 2_000;
    const HOECHSTENS_DURCHLAEUFE: usize = 10 * DURCHLAEUFE;
    /// So lange darf der Lesefaden **keinen einzigen** Durchlauf schaffen,
    /// bevor die Probe urteilt.
    ///
    /// Sie ist keine Frist fuer den ganzen Lauf, sondern fuer einen einzigen
    /// Schritt, und deshalb ist sie unabhaengig von der Belegung der Maschine:
    /// ein belasteter Lauf braucht laenger, macht aber weiter Schritte. Zehn
    /// Sekunden fuer einen Durchlauf, der ohne Last unter einer Millisekunde
    /// bleibt, sind vier Zehnerpotenzen Luft.
    const STILLSTANDSFRIST: Duration = Duration::from_secs(10);

    let ordner = Pruefordner::neu("oeffnen-wechsel");
    let vorlage_datei = ordner.datei("vorlage.txt", b"eins\n");
    let vorlage_roehre = ordner.roehre("vorlage.roehre");
    let zwischen = ordner.unter("zwischen");
    let umkaempft = ordner.unter("umkaempft");
    fs::hard_link(&vorlage_roehre, &umkaempft).expect("der Anfangsstand laesst sich nicht legen");

    let schluss = Arc::new(AtomicBool::new(false));
    let getauscht = Arc::new(AtomicU64::new(0));
    let tauscher = {
        let schluss = Arc::clone(&schluss);
        let getauscht = Arc::clone(&getauscht);
        let umkaempft = umkaempft.clone();
        std::thread::spawn(move || {
            while !schluss.load(Ordering::Relaxed) {
                for vorlage in [&vorlage_datei, &vorlage_roehre] {
                    let _ = fs::remove_file(&zwischen);
                    if fs::hard_link(vorlage, &zwischen).is_err()
                        || fs::rename(&zwischen, &umkaempft).is_err()
                    {
                        // Der Ordner ist abgeraeumt oder der Lesefaden fertig.
                        // Wie weit es gekommen ist, steht im Zaehler.
                        return;
                    }
                    getauscht.fetch_add(1, Ordering::Relaxed);
                }
            }
        })
    };

    let (sender, empfaenger) = mpsc::channel();
    let leserpfad = umkaempft.clone();
    let mitgezaehlt = Arc::clone(&getauscht);
    let fortschritt = Arc::new(AtomicU64::new(0));
    let mitgeschrieben = Arc::clone(&fortschritt);
    std::thread::spawn(move || {
        let mut unerwartet: Vec<String> = Vec::new();
        let mut gelaufen = 0usize;
        while gelaufen < DURCHLAEUFE
            || (mitgezaehlt.load(Ordering::Relaxed) < MINDESTENS_GETAUSCHT
                && gelaufen < HOECHSTENS_DURCHLAEUFE)
        {
            gelaufen += 1;
            // Vor dem Aufruf und nicht danach: haengt er, ist der Zaehler die
            // Nummer des Durchlaufs, in dem er haengt.
            mitgeschrieben.store(gelaufen as u64, Ordering::Relaxed);
            match datei::oeffnen(&leserpfad) {
                Ok(_) | Err(Abweisung::KeinGueltigesZiel { .. }) => {}
                andere => unerwartet.push(format!("{andere:?}")),
            }
        }
        let _ = sender.send((gelaufen, unerwartet));
    });

    // Gewartet wird auf **Stillstand** und nicht auf eine Gesamtdauer. Solange
    // der Lesefaden vorankommt, wartet die Probe weiter, gleich wie belastet
    // die Maschine ist; erst wenn er in einer ganzen Frist keinen einzigen
    // Durchlauf schafft, ist das die Lage, die die Probe sucht.
    let mut vorheriger_stand = fortschritt.load(Ordering::Relaxed);
    let ergebnis = loop {
        match empfaenger.recv_timeout(STILLSTANDSFRIST) {
            Ok(fertig) => break Ok(fertig),
            Err(mpsc::RecvTimeoutError::Disconnected) => break Err(None),
            Err(mpsc::RecvTimeoutError::Timeout) => {
                let stand = fortschritt.load(Ordering::Relaxed);
                if stand == vorheriger_stand {
                    break Err(Some(stand));
                }
                vorheriger_stand = stand;
            }
        }
    };
    schluss.store(true, Ordering::Relaxed);
    let _ = tauscher.join();
    let gelaufene_tausche = getauscht.load(Ordering::Relaxed);

    match ergebnis {
        Ok((gelaufen, unerwartet)) => assert!(
            unerwartet.is_empty(),
            "{} von {gelaufen} Durchlaeufen kamen mit einer unerwarteten Antwort zurueck: {unerwartet:?}",
            unerwartet.len()
        ),
        Err(Some(stand)) => panic!(
            "der Lesefaden steht seit {STILLSTANDSFRIST:?} bei Durchlauf {stand} von \
             mindestens {DURCHLAEUFE}, bei {gelaufene_tausche} Tauschen. Ein Durchlauf, \
             der ueber eine ganze Frist keinen einzigen Schritt macht, ist das haengende \
             Oeffnen an der benannten Roehre; eine Maschine, die in dieser Zeit gar nichts \
             rechnet, saehe genauso aus"
        ),
        Err(None) => panic!(
            "der Lesefaden ist bei Durchlauf {} abgestuerzt, bei {gelaufene_tausche} Tauschen",
            fortschritt.load(Ordering::Relaxed)
        ),
    }
    assert!(
        gelaufene_tausche >= MINDESTENS_GETAUSCHT,
        "der Tauscher ist nach {gelaufene_tausche} Tauschen stehen geblieben; \
         unter {MINDESTENS_GETAUSCHT} belegt die Probe kein Wettrennen mehr"
    );
}

/// Der Grenzfall selbst: genau [`datei::EDITORGRENZE`] Bytes werden angenommen.
///
/// Die Grenze ist ein `>` und kein `>=`, und das ist keine Kleinigkeit: eine
/// Datei von genau 16 MB ist die, an der ein Nutzer den Unterschied merkt.
/// Gelesen wird aus einem Loch, also aus Nullbytes; die sind gueltiges UTF-8.
#[test]
fn genau_auf_der_grenze_wird_angenommen() {
    let ordner = Pruefordner::neu("oeffnen-grenzfall");
    let auf_der_grenze = ordner.luecke("genau.log", datei::EDITORGRENZE);

    let stand = datei::oeffnen(&auf_der_grenze)
        .expect("genau auf der Grenze gehoert angenommen")
        .stand;
    assert_eq!(stand.len() as u64, datei::EDITORGRENZE);
}

/// Eine Datei weit ueber der Grenze kostet weder Zeit noch Speicher.
///
/// Zwei Gigabyte als Loch: das ist die Protokolldatei aus dem Datensatz.
///
/// **Diese Probe traegt seit dem 260810 den Nachweis "ohne gelesen zu werden".**
/// Fall 10 hat ihn abgegeben, weil er dort an den Rechten hing und der Umbau auf
/// den Deskriptor sie gegenstandslos gemacht hat; im **Ergebnis** liefern "vor
/// dem Lesen geprueft" und "nach dem Lesen geprueft" beide `ZuGross`, denn die
/// Schranke `take(EDITORGRENZE + 1)` faengt auch den zweiten Fall. Beobachtbar
/// ist allein der **Aufwand**, und deshalb ist die Zeit hier kein Beiwerk,
/// sondern der Beleg.
///
/// # Gemessen wird gegen die Maschine und nicht gegen eine Zahl
///
/// ```text
///   16 MB Loch, vollstaendig gelesen  ──> die Messlatte
///    2 GB Loch, abgewiesen            ──> muss darunter bleiben, mit Luft
/// ```
///
/// Zwei Gigabyte sind das 128-fache von 16 MB. Wer sie liest, braucht mindestens
/// das 128-fache der Messlatte, dazu zwei Gigabyte Arbeitsspeicher. Die Schranke
/// unten laesst das Achtfache zu; ein gelesenes Gigabytepaar waere damit um den
/// Faktor 16 ausgeschlossen, und die Rechnung lebt nicht von der Geschwindigkeit
/// des Geraets. Die Fassung bis zum 260810 stand bei einer halben Sekunde
/// absolut, also bei einer Zahl, die auf einem langsamen Geraet zu knapp und auf
/// einem schnellen zu weit ist.
#[test]
fn zwei_gigabyte_werden_ohne_arbeitsspeicher_abgewiesen() {
    use std::time::Instant;

    let ordner = Pruefordner::neu("oeffnen-riesig");
    let messlatte = ordner.luecke("messlatte.log", datei::EDITORGRENZE);
    let riesig = ordner.luecke("protokoll.log", 2 * 1024 * 1024 * 1024);

    let begonnen = Instant::now();
    let stand = datei::oeffnen(&messlatte)
        .expect("das Loch auf der Grenze gehoert gelesen")
        .stand;
    let gelesen = begonnen.elapsed();
    assert_eq!(stand.len() as u64, datei::EDITORGRENZE);
    drop(stand);

    let begonnen = Instant::now();
    let ergebnis = datei::oeffnen(&riesig);
    let abgewiesen = begonnen.elapsed();

    assert_eq!(
        ergebnis,
        Err(Abweisung::ZuGross {
            pfad: riesig.clone(),
            groesse: 2 * 1024 * 1024 * 1024,
        })
    );
    assert!(
        abgewiesen < gelesen * 8,
        "die Abweisung der zwei Gigabyte hat {abgewiesen:?} gebraucht, \
         das vollstaendige Lesen von 16 MB nur {gelesen:?}; das riecht nach gelesenen Bytes"
    );
}

/// Fall 11: eine ungueltige UTF-8-Folge wird abgewiesen und nicht ersetzt.
///
/// Hier haengt die bindende Zusage des Datensatzes: kein Weg darf eine Datei
/// beim Sichern veraendern, die der Editor nicht vollstaendig und verlustfrei
/// als Text gelesen hat. Die Probe haelt beides fest — dass abgewiesen wird,
/// und dass kein Ersatzzeichen durchkommt.
#[test]
fn ungueltiges_utf8_wird_abgewiesen_und_nicht_ersetzt() {
    let ordner = Pruefordner::neu("oeffnen-binaer");
    let binaer = ordner.datei("bild.png", b"\x89PNG\r\n\x1a\n\x00\x00\xff\xfe kaputt");

    let ergebnis = datei::oeffnen(&binaer);
    assert_eq!(
        ergebnis,
        Err(Abweisung::NichtAlsTextLesbar {
            pfad: binaer.clone()
        })
    );
    assert!(
        !ergebnis.unwrap_err().meldung().contains('\u{fffd}'),
        "die Meldung traegt ein Ersatzzeichen"
    );
}

/// Fall 12: die drei Gruende liefern drei verschiedene Meldetexte.
///
/// Das neunte Abnahmekriterium von C2 verlangt, "zu gross" von "nicht als Text
/// lesbar" zu unterscheiden. Die Probe prueft die Unterschiedlichkeit und nicht
/// den Wortlaut: der Wortlaut darf sich aendern, die Unterscheidbarkeit nicht.
#[test]
fn die_drei_gruende_liefern_drei_verschiedene_meldetexte() {
    let ordner = Pruefordner::neu("oeffnen-meldungen");
    let unterordner = ordner.ordner("ein-ordner");
    let zu_gross = ordner.luecke("zu-gross.log", datei::EDITORGRENZE + 1);
    let binaer = ordner.datei("binaer.bin", b"\xff\xfe");

    let meldungen: Vec<String> = [&unterordner, &zu_gross, &binaer]
        .into_iter()
        .map(|pfad| {
            datei::oeffnen(pfad)
                .expect_err("alle drei gehoeren abgewiesen")
                .meldung()
        })
        .collect();

    assert_eq!(meldungen.len(), 3);
    for (stelle, meldung) in meldungen.iter().enumerate() {
        assert!(!meldung.is_empty(), "die {stelle}. Meldung ist leer");
        assert!(
            meldungen.iter().filter(|andere| *andere == meldung).count() == 1,
            "die {stelle}. Meldung ist nicht von den anderen zu unterscheiden: {meldung}"
        );
    }
}

/// Der eine Weg traegt die Wandlung aus Schritt 9 mit.
///
/// `oeffnen` ist kein zweiter Leseweg neben `einlesen`, sondern die Pruefung
/// davor. Die Probe haelt fest, dass eine Datei mit Bytefolgenmarke und CRLF
/// ueber `oeffnen` denselben Stand liefert wie ueber `einlesen`; liefen die
/// beiden auseinander, gaebe es zwei Meinungen darueber, was eine Zeile endet.
#[test]
fn oeffnen_liefert_denselben_stand_wie_einlesen() {
    let ordner = Pruefordner::neu("oeffnen-wandlung");
    let mut roh = Vec::from("\u{feff}".as_bytes());
    roh.extend_from_slice(b"erste\r\nzweite\r\ndritte ohne Umbruch");
    let pfad = ordner.datei("windows.txt", &roh);

    let ueber_oeffnen = datei::oeffnen(&pfad).expect("die Datei ist Text").stand;
    let ueber_einlesen = datei::einlesen(bytes_von(&pfad)).expect("die Datei ist Text");

    assert_eq!(ueber_oeffnen, ueber_einlesen);
    assert_eq!(ueber_oeffnen, "erste\nzweite\ndritte ohne Umbruch");
}

/// Der eine Befund geht ueber alle vier Ausgaenge, und der unlesbare traegt
/// seinen Deskriptor zurueckgespult.
///
/// **Der Befund ist die Stelle, an der der Editor seine Datei annimmt oder
/// abweist.** `oeffnen` uebersetzt ihn in eine [`Abweisung`] und wirft die
/// Bytes weg. Den offenen Deskriptor, den die `Abweisung` nicht traegt, hat
/// von der Runde 9 bis zur krkhome-Arbeit der Notizzettel gebraucht, der eine
/// unlesbare Datei beiseitelegte; der Befund traegt ihn weiter, und diese
/// Probe haelt, dass er am Anfang steht.
///
/// **Zurueckgespult wird auch dort, wo es nicht noetig scheint.** Der Fall "zu
/// gross" kehrt in `lesen` zurueck, bevor gelesen wird, und stuende ohnehin am
/// Anfang; der Fall "kein Text" steht hinter einem `read_to_end` und stuende es
/// nicht. Die Probe fragt beide, weil eine Regel, die nur an einer Stelle gilt,
/// beim naechsten Umbau an der anderen vergessen wird.
///
/// Der fuenfte Ausgang, den es nicht gibt: eine fehlende Datei ist kein eigener
/// Wert, sondern das Feld `fehlt` an `KeinGueltigesZiel`. Die Probe haelt beide
/// Haelften fest. Bis zum 261111 hing daran die Zusage, dass ein fehlender
/// alter Zettel bei der einmaligen Uebernahme in `~/krkhome/notes.txt` keine
/// Meldung nach sich zog; die Uebernahme ist gefallen, das Feld steht weiter,
/// und der Editor weist beide Faelle gleich ab. Dasselbe gilt seit dem
/// 260908 fuer das zweite Feld `mangel`: es steht hier auf `false`, weil weder ein Ordner noch
/// eine fehlende Datei ein Deskriptormangel ist. Gemessen wird der Mangel
/// selbst in der Kindprobe unter `ulimit -n`, wie bei den zwei
/// Nachbarlesewegen auch.
#[test]
fn der_befund_deckt_alle_vier_ausgaenge_und_spult_zurueck() {
    let ordner = Pruefordner::neu("befund");

    // 1. Gueltiges UTF-8 unter der Grenze.
    let text = ordner.datei("zettel.txt", b"erste\nzweite");
    match datei::lesen(&text) {
        Textstand::Text(stand) => assert_eq!(stand, "erste\nzweite"),
        anderes => panic!("die Textdatei kam als {anderes:?} zurueck"),
    }

    // 2. Kein gueltiges UTF-8. Der Deskriptor steht am Anfang, obwohl vorher
    //    gelesen wurde, und liefert die Bytes vollstaendig ein zweites Mal.
    let roh: &[u8] = b"noch lesbar\n\xff\xfe und ab hier nicht mehr";
    let binaer = ordner.datei("bild.png", roh);
    match datei::lesen(&binaer) {
        Textstand::Unlesbar {
            mut datei,
            grund: Unlesbarkeit::KeinText,
        } => {
            assert_eq!(
                datei.stream_position().expect("keine Stelle"),
                0,
                "der Deskriptor steht nicht am Anfang"
            );
            let mut bytes = Vec::new();
            datei.read_to_end(&mut bytes).expect("lesen gescheitert");
            assert_eq!(bytes, roh, "aus dem Deskriptor kam ein Rumpf");
        }
        anderes => panic!("die Binaerdatei kam als {anderes:?} zurueck"),
    }

    // 3. Ueber der Grenze. Gelesen wird sie nicht, zurueckgespult trotzdem.
    let gross = ordner.luecke("zu-gross.log", datei::EDITORGRENZE + 1);
    match datei::lesen(&gross) {
        Textstand::Unlesbar {
            mut datei,
            grund: Unlesbarkeit::ZuGross(groesse),
        } => {
            assert_eq!(groesse, datei::EDITORGRENZE + 1);
            assert_eq!(
                datei.stream_position().expect("keine Stelle"),
                0,
                "der Deskriptor steht nicht am Anfang"
            );
            assert_eq!(
                datei.seek(SeekFrom::End(0)).expect("kein Ende"),
                datei::EDITORGRENZE + 1,
                "der Deskriptor zeigt nicht auf die ganze Datei"
            );
        }
        anderes => panic!("die zu grosse Datei kam als {anderes:?} zurueck"),
    }

    // 4. Kein gueltiges Ziel, in beiden Haelften: ein Ordner steht da, eine
    //    fehlende Datei steht nicht da.
    let unterordner = ordner.ordner("ein-ordner");
    match datei::lesen(&unterordner) {
        Textstand::KeinGueltigesZiel {
            grund,
            fehlt,
            mangel,
        } => {
            assert!(!fehlt, "ein Ordner gilt als fehlend");
            assert!(!mangel, "ein Ordner gilt als Deskriptormangel");
            assert!(!grund.is_empty(), "der Grund ist leer");
        }
        anderes => panic!("der Ordner kam als {anderes:?} zurueck"),
    }
    match datei::lesen(&ordner.unter("gibt-es-nicht.txt")) {
        Textstand::KeinGueltigesZiel { fehlt, mangel, .. } => {
            assert!(fehlt, "die fehlende Datei gilt nicht als fehlend");
            assert!(!mangel, "die fehlende Datei gilt als Deskriptormangel");
        }
        anderes => panic!("die fehlende Datei kam als {anderes:?} zurueck"),
    }
}

/// Ruft [`datei::bis_zur_grenze_lesen`] hinter [`mit_zeitschranke`].
fn bis_zur_grenze_mit_zeitschranke(
    pfad: &Path,
    grenze: u64,
    schranke: Duration,
) -> Result<Vec<u8>, Lesehindernis> {
    let pfad = pfad.to_path_buf();
    mit_zeitschranke("bis_zur_grenze_lesen", schranke, move || {
        datei::bis_zur_grenze_lesen(&pfad, grenze, Platzhalterregel::Laden, &|| true)
    })
}

/// Die Huelle liefert die Bytes und haelt ihre Grenze in beide Richtungen.
///
/// Die Grenze reist als Argument, also braucht diese Probe keine grosse Datei:
/// acht Bytes und eine Grenze von acht sagen ueber die Regel dasselbe wie 1 MB
/// und 1 MB, und sie sagen es ohne Wartezeit. Geprueft werden die drei Lagen,
/// die an der Zahl haengen — darunter, genau darauf, darueber.
#[test]
fn die_huelle_liefert_die_bytes_und_haelt_ihre_grenze() {
    let ordner = Pruefordner::neu("huelle-grenze");

    let klein = ordner.datei("klein.txt", b"drei");
    assert_eq!(
        datei::bis_zur_grenze_lesen(&klein, 8, Platzhalterregel::Laden, &|| true),
        Ok(b"drei".to_vec())
    );

    let genau = ordner.datei("genau.txt", b"achtbyte");
    assert_eq!(
        datei::bis_zur_grenze_lesen(&genau, 8, Platzhalterregel::Laden, &|| true),
        Ok(b"achtbyte".to_vec()),
        "genau auf der Grenze wird angenommen"
    );

    let darueber = ordner.datei("darueber.txt", b"achtbytes");
    assert_eq!(
        datei::bis_zur_grenze_lesen(&darueber, 8, Platzhalterregel::Laden, &|| true),
        Err(Lesehindernis::ZuGross),
        "ein Byte ueber der Grenze wird abgewiesen"
    );
}

/// Die Huelle liest nicht, was keine gewoehnliche Datei ist.
///
/// Der Ordner ist der Fall, den man erwartet; er faellt am `fstat` des
/// Deskriptors heraus und nicht an einer Endung.
#[test]
fn ein_ordner_ist_fuer_die_huelle_keine_datei() {
    let ordner = Pruefordner::neu("huelle-ordner");
    let unterordner = ordner.ordner("ein-ordner");

    assert_eq!(
        datei::bis_zur_grenze_lesen(&unterordner, 1024, Platzhalterregel::Laden, &|| true),
        Err(Lesehindernis::KeineDatei)
    );
}

/// Eine benannte Roehre ohne Schreiber kommt als `KeineDatei` zurueck, und sie
/// kommt ueberhaupt zurueck.
///
/// **Zwei Aussagen, und die groessere ist die zweite.** Ein `File::open` auf eine
/// Roehre ohne Schreiber wartet fuer immer; dass hier eine Antwort faellt, haengt
/// am `O_NONBLOCK` in `verzeichnis::sys::ohne_warten_oeffnen`, durch das auch
/// diese Huelle geht. Wer es dort herausnimmt, sieht diese Probe an ihrer
/// Zeitschranke scheitern und nicht an einem falschen Wert.
#[test]
fn eine_benannte_roehre_ist_keine_datei_und_haelt_die_huelle_nicht_an() {
    let ordner = Pruefordner::neu("huelle-roehre");
    let roehre = ordner.roehre("ohne-schreiber");

    assert_eq!(
        bis_zur_grenze_mit_zeitschranke(&roehre, 1024, Duration::from_secs(5)),
        Err(Lesehindernis::KeineDatei)
    );
}

/// Das fehlende Leserecht und der fehlende Pfad sind derselbe Wert.
///
/// Beide scheitern am Oeffnen, beide sagen etwas ueber **diese** Datei, und
/// keiner von beiden ist ein Deskriptormangel: `EACCES` und `ENOENT` fallen
/// deshalb in [`Lesehindernis::Fehler`] und nicht in
/// [`Lesehindernis::Deskriptormangel`]. Die Trennung der beiden ist die eine
/// Aussage, die diese Probe ueber die Aufzaehlung macht.
#[test]
fn ein_fehler_beim_oeffnen_ist_kein_deskriptormangel() {
    use std::os::unix::fs::PermissionsExt;

    let ordner = Pruefordner::neu("huelle-fehler");

    assert_eq!(
        datei::bis_zur_grenze_lesen(
            &ordner.unter("gibt-es-nicht.txt"),
            1024,
            Platzhalterregel::Laden,
            &|| true
        ),
        Err(Lesehindernis::Fehler),
        "der fehlende Pfad gilt nicht als Fehler"
    );

    let gesperrt = ordner.datei("verschlossen.txt", b"eins\n");
    fs::set_permissions(&gesperrt, fs::Permissions::from_mode(0o000))
        .expect("Rechte lassen sich nicht setzen");
    rechtesperre_haelt_oder_abbruch(
        "das fehlende Leserecht ist ein Fehler und kein Deskriptormangel",
        fs::read(&gesperrt).is_err(),
    );

    assert_eq!(
        datei::bis_zur_grenze_lesen(&gesperrt, 1024, Platzhalterregel::Laden, &|| true),
        Err(Lesehindernis::Fehler),
        "das fehlende Leserecht gilt nicht als Fehler"
    );
}

/// Eine Datei ueber der Grenze wird abgewiesen, ohne geoeffnet zu werden.
///
/// Die Abnahmeprobe des Defekts
/// `261025-1109-bis-zur-grenze-lesen-oeffnet-die-datei-vor-der-groessenpruefung-und-holt-auf-einem-cloudlaufwerk-jede-zu-grosse-datei-herunter.md`.
/// Ein Oeffnen ist von aussen nicht zu beobachten, ein gescheitertes Oeffnen
/// aber schon: ohne Leserecht scheitert `open(2)` mit `EACCES`, waehrend
/// `stat(2)` die Groesse weiter liefert. Kommt `ZuGross` und nicht `Fehler`,
/// stand die Groessenfrage vor dem Oeffnen. Auf einem Cloudlaufwerk ist das
/// der Unterschied zwischen einer abgewiesenen und einer heruntergeladenen
/// Datei.
#[test]
fn eine_zu_grosse_datei_wird_vor_dem_oeffnen_abgewiesen() {
    use std::os::unix::fs::PermissionsExt;

    let ordner = Pruefordner::neu("huelle-vor-dem-oeffnen");
    let gesperrt = ordner.datei("zu-gross-und-verschlossen.txt", b"neun bytes");
    fs::set_permissions(&gesperrt, fs::Permissions::from_mode(0o000))
        .expect("Rechte lassen sich nicht setzen");
    rechtesperre_haelt_oder_abbruch(
        "eine zu grosse Datei wird vor dem Oeffnen abgewiesen",
        fs::read(&gesperrt).is_err(),
    );

    assert_eq!(
        datei::bis_zur_grenze_lesen(&gesperrt, 8, Platzhalterregel::Laden, &|| true),
        Err(Lesehindernis::ZuGross),
        "die Groessenfrage steht nicht vor dem Oeffnen"
    );
    assert_eq!(
        datei::bis_zur_grenze_lesen(&gesperrt, 8, Platzhalterregel::Meiden, &|| true),
        Err(Lesehindernis::ZuGross),
        "unter `Meiden` steht die Groessenfrage nicht vor dem Oeffnen"
    );
    // Unter der Grenze geht es weiter zum Oeffnen, und das scheitert.
    assert_eq!(
        datei::bis_zur_grenze_lesen(&gesperrt, 1024, Platzhalterregel::Laden, &|| true),
        Err(Lesehindernis::Fehler)
    );
}

/// Eine Datei ueber einem [`LESESTUECK`] kommt aus beiden Schleusen ganz, und
/// eine Datei ohne `SF_DATALESS` liest auch `Meiden`.
///
/// Das stueckweise Lesen darf an der Naht zwischen zwei Stuecken kein Byte
/// verlieren und keines doppeln; die Bytes tragen deshalb ihre Stelle.
#[test]
fn eine_datei_ueber_einem_lesestueck_kommt_ganz() {
    let ordner = Pruefordner::neu("huelle-stuecke");
    let laenge = LESESTUECK as usize + 10;
    let inhalt: Vec<u8> = (0..laenge).map(|stelle| (stelle % 251) as u8).collect();
    let gross = ordner.datei("gross.bin", inhalt.clone());

    for regel in [Platzhalterregel::Laden, Platzhalterregel::Meiden] {
        assert_eq!(
            datei::bis_zur_grenze_lesen(&gross, 2 * LESESTUECK, regel, &|| true).as_deref(),
            Ok(inhalt.as_slice()),
            "bis_zur_grenze_lesen unter {regel:?}"
        );
        assert_eq!(
            datei::anlesen(&gross, 2 * LESESTUECK, regel, &|| true).as_deref(),
            Ok(inhalt.as_slice()),
            "anlesen unter {regel:?}"
        );
    }
    assert_eq!(
        datei::anlesen(&gross, LESESTUECK + 3, Platzhalterregel::Laden, &|| true).as_deref(),
        Ok(&inhalt[..LESESTUECK as usize + 3]),
        "der Deckel gilt auch ueber ein Stueck hinweg"
    );
}

/// Sagt `weiter` nach dem ersten Stueck nein, antworten beide Schleusen mit
/// [`Lesehindernis::Abgebrochen`].
///
/// Gezaehlt wird, wie oft `weiter` gefragt wurde: einmal vor dem ersten Stueck
/// (ja) und einmal vor dem zweiten (nein), und danach nicht mehr.
#[test]
fn ein_nein_nach_dem_ersten_stueck_bricht_beide_schleusen_ab() {
    let ordner = Pruefordner::neu("huelle-abbruch");
    let gross = ordner.datei("gross.bin", vec![b'x'; LESESTUECK as usize + 10]);

    let gefragt = AtomicU64::new(0);
    let nur_einmal = || gefragt.fetch_add(1, Ordering::SeqCst) == 0;
    assert_eq!(
        datei::bis_zur_grenze_lesen(&gross, 2 * LESESTUECK, Platzhalterregel::Laden, &nur_einmal),
        Err(Lesehindernis::Abgebrochen)
    );
    assert_eq!(gefragt.load(Ordering::SeqCst), 2);

    gefragt.store(0, Ordering::SeqCst);
    assert_eq!(
        datei::anlesen(&gross, 2 * LESESTUECK, Platzhalterregel::Laden, &nur_einmal),
        Err(Lesehindernis::Abgebrochen)
    );
    assert_eq!(gefragt.load(Ordering::SeqCst), 2);

    // Ein Nein vor dem ersten Stueck bricht ebenso ab, auch an einer kleinen
    // Datei.
    let klein = ordner.datei("klein.txt", b"drei");
    assert_eq!(
        datei::anlesen(&klein, 1024, Platzhalterregel::Laden, &|| false),
        Err(Lesehindernis::Abgebrochen)
    );
}

// ---------------------------------------------------------------------------
// Die dritte Huelle um dieselbe Tuer: anlesen
// ---------------------------------------------------------------------------

/// Ruft [`datei::anlesen`] hinter [`mit_zeitschranke`].
fn anlesen_mit_zeitschranke(
    pfad: &Path,
    hoechstens: u64,
    schranke: Duration,
) -> Result<Vec<u8>, Lesehindernis> {
    let pfad = pfad.to_path_buf();
    mit_zeitschranke("anlesen", schranke, move || {
        datei::anlesen(&pfad, hoechstens, Platzhalterregel::Laden, &|| true)
    })
}

/// Die dritte Huelle liest an, wo die zweite abweist.
///
/// Beide bekommen dieselbe Datei und dieselbe Zahl, und genau daran ist der
/// Unterschied abzulesen: `bis_zur_grenze_lesen` sagt "zu gross",
/// [`datei::anlesen`] liefert die ersten zehn Bytes. Das ist die Lage der
/// Profil-Zusammenfassung in klein: sie sucht ihre Ueberschrift am Anfang einer
/// Datei, die im Ganzen ueber der Grenze liegen darf.
///
/// Die dritte Zusicherung haelt die andere Haelfte: eine Datei **unter** dem
/// Deckel kommt ganz und wird nicht auf den Deckel gekuerzt.
#[test]
fn anlesen_liefert_den_anfang_wo_die_grenze_abweist() {
    let ordner = Pruefordner::neu("anlesen-anfang");
    let hundert = ordner.datei("hundert.txt", vec![b'x'; 100]);

    assert_eq!(
        datei::anlesen(&hundert, 10, Platzhalterregel::Laden, &|| true),
        Ok(vec![b'x'; 10]),
        "die dritte Huelle liest den Anfang nicht an"
    );
    assert_eq!(
        datei::bis_zur_grenze_lesen(&hundert, 10, Platzhalterregel::Laden, &|| true),
        Err(Lesehindernis::ZuGross),
        "die zweite Huelle weist dieselbe Datei nicht mehr ab"
    );
    assert_eq!(
        datei::anlesen(&hundert, 1_000, Platzhalterregel::Laden, &|| true),
        Ok(vec![b'x'; 100]),
        "unter dem Deckel kommt die Datei nicht ganz"
    );
}

/// Ein Ordner ist auch fuer die dritte Huelle keine Datei.
///
/// Dieselbe Aussage wie bei der zweiten Huelle und aus demselben Grund: die
/// Typpruefung steht am `fstat` des offenen Deskriptors und nicht an einer
/// Endung. Der Deckel spielt dabei keine Rolle; abgewiesen wird vor dem Lesen.
#[test]
fn ein_ordner_ist_fuer_das_anlesen_keine_datei() {
    let ordner = Pruefordner::neu("anlesen-ordner");
    let unterordner = ordner.ordner("ein-ordner");

    assert_eq!(
        datei::anlesen(&unterordner, 1024, Platzhalterregel::Laden, &|| true),
        Err(Lesehindernis::KeineDatei)
    );
}

/// Eine benannte Roehre ohne Schreiber kommt als `KeineDatei` zurueck, und sie
/// kommt ueberhaupt zurueck.
///
/// **Zwei Aussagen, und die groessere ist die zweite.** Dass hier eine Antwort
/// faellt, haengt am `O_NONBLOCK` in `verzeichnis::sys::ohne_warten_oeffnen`,
/// durch das auch die dritte Huelle geht. Wer sie an einer eigenen Tuer
/// vorbeifuehrte, saehe diese Probe an ihrer Zeitschranke scheitern und nicht an
/// einem falschen Wert.
#[test]
fn eine_benannte_roehre_ist_keine_datei_und_haelt_das_anlesen_nicht_an() {
    let ordner = Pruefordner::neu("anlesen-roehre");
    let roehre = ordner.roehre("ohne-schreiber");

    assert_eq!(
        anlesen_mit_zeitschranke(&roehre, 1024, Duration::from_secs(5)),
        Err(Lesehindernis::KeineDatei)
    );
}

/// Die Deskriptorgrenze, unter der das Kind laeuft.
///
/// Dieselbe Zahl wie in `tests/verzeichnis.rs`, und aus demselben Grund: sie
/// liegt unter dem, was ein aus dem Finder gestartetes Buendel ungefaehr
/// bekommt, und weit unter der angehobenen Grenze einer Anmeldesitzung.
const DESKRIPTORGRENZE: usize = 64;

/// `lesen` trennt den Deskriptormangel von den uebrigen Fehlern.
///
/// **Die Trennung ist tragend und nicht bloss genauer** (`Lesehindernis`,
/// Doc-Kommentar): `EMFILE` und `ENFILE` sagen etwas ueber den **Prozess** und
/// nichts ueber die Datei. Bis zum 260908 warf `lesen` sie mit allem anderen in
/// `KeinGueltigesZiel`, waehrend die zwei Nachbarlesewege sie trennten, und der
/// Editor sagte dem Nutzer dann etwas ueber seine Datei
/// (`shared/issues/260826-1223_*_lesen-trennt-den-deskriptormangel-nicht-*`).
///
/// **Unter `ulimit -n 64` und in einem Kindprozess**, aus demselben Grund wie
/// bei den Proben des Durchlaufs: `cargo test` erbt sonst die angehobene Grenze
/// der Anmeldesitzung, und die Probe behauptete den Mangel, statt ihn zu
/// messen. Das Kind misst seine Grenze zuerst selbst.
#[test]
fn ein_deskriptormangel_kommt_bei_lesen_als_mangel_an() {
    let ordner = Pruefordner::neu("lesen-mangel");
    ordner.datei("zettel.txt", b"erste\nzweite");

    kind_mit_deskriptorgrenze(
        "ein Deskriptormangel des Prozesses wird zu einer Aussage ueber die Datei",
        DESKRIPTORGRENZE,
        "kind_liest_bei_deskriptormangel_einen_mangel",
        ordner.pfad(),
    );
}

#[test]
#[ignore = "Kindprobe, vom Elternteil ueber KRK_KINDPROBE_AUFTRAG gestartet"]
fn kind_liest_bei_deskriptormangel_einen_mangel() {
    let Some(ordner) = kindauftrag() else {
        return;
    };
    let zettel = ordner.join("zettel.txt");

    // Ohne Mangel liest dieselbe Datei sauber; sonst pruefte die Probe unten
    // womoeglich einen ganz anderen Fehlschlag.
    match datei::lesen(&zettel) {
        Textstand::Text(stand) => assert_eq!(stand, "erste\nzweite"),
        anderes => panic!("die Textdatei kam als {anderes:?} zurueck"),
    }

    // Den Vorrat aufbrauchen und dabei messen, dass die abgesenkte Grenze
    // gegriffen hat: ohne diese Zusicherung bestuende die Probe auch dann,
    // wenn `ulimit` wirkungslos geblieben waere.
    let mut gehalten = Vec::new();
    while let Ok(offen) = fs::File::open(&zettel) {
        gehalten.push(offen);
        assert!(
            gehalten.len() <= DESKRIPTORGRENZE * 4,
            "die Grenze `ulimit -n {DESKRIPTORGRENZE}` hat nicht gegriffen"
        );
    }
    assert!(
        !gehalten.is_empty(),
        "schon der erste Deskriptor war nicht zu bekommen"
    );

    match datei::lesen(&zettel) {
        Textstand::KeinGueltigesZiel {
            fehlt,
            mangel,
            grund,
        } => {
            assert!(mangel, "der Deskriptormangel kommt nicht als Mangel an");
            assert!(!fehlt, "die vorhandene Datei gilt als fehlend");
            assert!(!grund.is_empty(), "der Grund ist leer");
        }
        anderes => panic!("bei erschoepftem Vorrat kam {anderes:?} zurueck"),
    }

    // Und der Satz des Editors sagt es dem Nutzer.
    let Err(abweisung) = datei::oeffnen(&zettel) else {
        panic!("der Editor nimmt die Datei bei erschoepftem Vorrat an");
    };
    assert!(
        abweisung.meldung().contains("keinen freien Dateizugriff"),
        "der Satz des Editors spricht ueber die Datei statt ueber KRK: {}",
        abweisung.meldung()
    );

    drop(gehalten);
}

// ---------------------------------------------------------------------------
// Die Dateiform einer CSV oder TSV (Schritt 6 des Plans
// `261018-0822_*_plan-csv-und-tsv-als-tabelle-in-vorschau-und-editor.md`)
// ---------------------------------------------------------------------------

/// Eine CSV, wie Excel sie als „CSV UTF-8“ schreibt: Bytefolgenmarke, Semikolon,
/// `\r\n` und ein gequotetes Feld mit Trennzeichen.
fn excel_csv() -> Vec<u8> {
    let mut roh = Vec::from("\u{feff}".as_bytes());
    roh.extend_from_slice(
        "Name;Preis;Notiz\r\nÄpfel;1,50;\"rot;süß\"\r\nBirnen;2,00;\r\n".as_bytes(),
    );
    roh
}

/// Oeffnen und unveraendert sichern: die Bytes sind dieselben, Marke und
/// `\r\n` eingeschlossen. Der Stand einer CSV traegt ihre Zeilenenden.
#[test]
fn eine_csv_mit_marke_und_crlf_kommt_unveraendert_byte_fuer_byte_zurueck() {
    let ordner = Pruefordner::neu("dateiform-rundreise");
    let roh = excel_csv();
    let pfad = ordner.datei("excel.csv", &roh);

    let geoeffnet = datei::trenntext_oeffnen(&pfad).expect("die Datei ist Text");
    assert_eq!(
        geoeffnet.form,
        Dateiform {
            marke: true,
            zeilenenden: Zeilenenden::WieGelesen
        }
    );
    assert!(!geoeffnet.stand.starts_with('\u{feff}'));
    assert!(geoeffnet.stand.contains("\r\n"));
    datei::sichern(&pfad, &geoeffnet.stand, geoeffnet.form).expect("das Sichern scheitert nicht");
    assert_eq!(bytes_von(&pfad), roh);

    // Ohne Marke, mit `\r\n`, und ohne abschliessenden Umbruch: das Sichern
    // schreibt den Stand, wie er ist, und haengt nichts an.
    let ohne_marke = ordner.datei("ohne.csv", b"a,b\r\nc,d");
    let geoeffnet = datei::trenntext_oeffnen(&ohne_marke).expect("die Datei ist Text");
    assert!(!geoeffnet.form.marke);
    datei::sichern(&ohne_marke, &geoeffnet.stand, geoeffnet.form).expect("gesichert");
    assert_eq!(bytes_von(&ohne_marke), b"a,b\r\nc,d");

    // Eine Datei, die nur aus der Marke besteht, behaelt sie.
    let nur_marke = ordner.datei("nur-marke.csv", "\u{feff}".as_bytes());
    let geoeffnet = datei::trenntext_oeffnen(&nur_marke).expect("die Datei ist Text");
    assert_eq!(geoeffnet.stand, "");
    datei::sichern(&nur_marke, &geoeffnet.stand, geoeffnet.form).expect("gesichert");
    assert_eq!(bytes_von(&nur_marke), "\u{feff}".as_bytes());

    // Gemischte Zeilenenden und ein `\n` in einem gequoteten Feld kommen
    // unveraendert zurueck.
    let gemischt_roh = b"a;\"x\ny\"\r\nb;c\nd;e\r\n";
    let gemischt = ordner.datei("gemischt.csv", gemischt_roh);
    let geoeffnet = datei::trenntext_oeffnen(&gemischt).expect("die Datei ist Text");
    datei::sichern(&gemischt, &geoeffnet.stand, geoeffnet.form).expect("gesichert");
    assert_eq!(bytes_von(&gemischt), gemischt_roh);
}

/// Eine Zellaenderung ueber die Handlung des Kerns, gesichert in der Form der
/// Datei: vor und hinter dem Feld steht jedes Byte, wie es stand.
#[test]
fn eine_geaenderte_zelle_aendert_in_der_gesicherten_datei_nur_ihre_bytes() {
    use krk_core::trenntext::{Art, dialekt_erkennen, indexieren, zelle_setzen};

    let ordner = Pruefordner::neu("dateiform-zelle");
    let roh = excel_csv();
    let pfad = ordner.datei("excel.csv", &roh);

    let geoeffnet = datei::trenntext_oeffnen(&pfad).expect("die Datei ist Text");
    let dialekt = dialekt_erkennen(Art::Csv, &geoeffnet.stand);
    let index = indexieren(&geoeffnet.stand, &dialekt);
    let neu = zelle_setzen(&geoeffnet.stand, &index, 2, 1, "2,25")
        .expect("die Zelle B3 steht in der Datei");
    datei::sichern(&pfad, &neu.text, geoeffnet.form).expect("das Sichern scheitert nicht");

    let mut erwartet = Vec::from("\u{feff}".as_bytes());
    erwartet.extend_from_slice(
        "Name;Preis;Notiz\r\nÄpfel;1,50;\"rot;süß\"\r\nBirnen;2,25;\r\n".as_bytes(),
    );
    assert_eq!(bytes_von(&pfad), erwartet);

    // Byte fuer Byte gegen das Original: allein die zwei Ziffern weichen ab.
    let gesichert = bytes_von(&pfad);
    let abweichend: Vec<usize> = (0..roh.len())
        .filter(|&stelle| roh[stelle] != gesichert[stelle])
        .collect();
    assert_eq!(gesichert.len(), roh.len());
    let feld = roh.len() - "25;\r\n".len();
    assert_eq!(abweichend, [feld, feld + 1]);
}

/// Jede andere Datei sichert wie vor dem Paket: wer [`Dateiform::GEHALTEN`]
/// reicht, bekommt keine Marke und `\n`, gleich wie die Datei kam.
#[test]
fn jede_andere_datei_sichert_wie_vorher() {
    let ordner = Pruefordner::neu("dateiform-gehalten");
    let mut roh = Vec::from("\u{feff}".as_bytes());
    roh.extend_from_slice(b"# Titel\r\n\r\nText\r\n");
    let pfad = ordner.datei("lies.md", &roh);

    let geoeffnet = datei::oeffnen(&pfad).expect("die Datei ist Text");
    // Die Marke wird an jeder Datei erhoben; ob sie gilt, entscheidet der Rufer.
    assert!(geoeffnet.form.marke);
    assert_eq!(geoeffnet.form.zeilenenden, Zeilenenden::Gewandelt);
    datei::sichern(&pfad, &geoeffnet.stand, Dateiform::GEHALTEN).expect("gesichert");
    assert_eq!(bytes_von(&pfad), b"# Titel\n\nText\n");

    // Die gehaltene Form ist die Sicherungsform selbst, geliehen.
    for stand in ["", "ohne", "mit\n", "zwei leere Zeilen\n\n\n"] {
        assert_eq!(
            datei::in_dateiform(stand, Dateiform::GEHALTEN),
            datei::sicherungsform(stand)
        );
    }
    assert!(matches!(
        datei::in_dateiform("mit\n", Dateiform::GEHALTEN),
        std::borrow::Cow::Borrowed(_)
    ));
    assert_eq!(Dateiform::default(), Dateiform::GEHALTEN);
}

/// Die Zusage des gehaltenen Standes gilt fuer jede Datei, die ueber
/// `oeffnen` kommt, auch fuer eine CSV mit Marke und `\r\n`: der Stand traegt
/// weder das eine noch das andere. `trenntext_oeffnen` haelt dagegen die
/// Zeilenenden, und allein eine Datei mit `\r` als einzigem Zeilenende bekommt
/// ihre `\r` als `\n` und schreibt sie als `\r` zurueck.
#[test]
fn der_gehaltene_stand_traegt_weiter_keine_marke_und_kein_cr() {
    let ordner = Pruefordner::neu("dateiform-stand");
    let pfad = ordner.datei("excel.csv", excel_csv());

    let geoeffnet = datei::oeffnen(&pfad).expect("die Datei ist Text");
    assert!(!geoeffnet.stand.starts_with('\u{feff}'));
    assert!(!geoeffnet.stand.contains('\r'));
    assert!(datei::ist_in_gehaltener_form(&geoeffnet.stand));
    assert_eq!(
        geoeffnet.stand,
        "Name;Preis;Notiz\nÄpfel;1,50;\"rot;süß\"\nBirnen;2,00;\n"
    );

    let mac = ordner.datei("mac.csv", b"a;b\r1;2\r");
    let geoeffnet = datei::trenntext_oeffnen(&mac).expect("die Datei ist Text");
    assert_eq!(geoeffnet.stand, "a;b\n1;2\n");
    assert_eq!(
        geoeffnet.form,
        Dateiform {
            marke: false,
            zeilenenden: Zeilenenden::NurCr
        }
    );
    datei::sichern(&mac, &geoeffnet.stand, geoeffnet.form).expect("gesichert");
    assert_eq!(bytes_von(&mac), b"a;b\r1;2\r");

    // Die Stand-Form: ein Stand mit den Zeilenenden der Datei wird nie
    // gewandelt, jeder andere wie vorher.
    let roh_form = Dateiform {
        marke: true,
        zeilenenden: Zeilenenden::WieGelesen,
    };
    assert!(datei::ist_in_stand_form("a\r\n", roh_form));
    assert_eq!(datei::in_stand_form("a\r\n".to_owned(), roh_form), "a\r\n");
    assert!(!datei::ist_in_stand_form("a\r\n", Dateiform::GEHALTEN));
    assert_eq!(
        datei::in_stand_form("a\r\n".to_owned(), Dateiform::GEHALTEN),
        "a\n"
    );
}
