//! Abnahme der Ablage unter Application Support (Schritt 10 des Plans).
//!
//! Alle Pruefungen laufen ohne Fenster und ohne AppKit, und keine fasst das
//! echte Benutzerverzeichnis an: jede legt ihren eigenen Ablageordner unter
//! dem Temporaerverzeichnis an. Die einzige Ausnahme ist
//! [`der_ablageordner_liegt_unter_application_support`], und die liest nur
//! einen Pfad, ohne etwas anzulegen.
//!
//! Die Pruefungen des Fenster- und Tabmodells sind mit Schritt 12 in diese
//! Datei hineingewachsen; deshalb waehlt das Abnahmekommando das Testprogramm
//! mit `--test ablage` und filtert nicht ueber Pruefungsnamen.
//!
//! # Eine Pruefung laeuft in einem eigenen Prozess
//!
//! Der Abbruch zwischen Schreiben und Umbenennen ist im laufenden Testprozess
//! nicht feststellbar: er verlangt einen Prozess, der wirklich stirbt. Er
//! startet deshalb dieselbe Testdatei ein zweites Mal, mit einer
//! Umgebungsvariablen als Auftrag. Die Kindprobe traegt `#[ignore]`, damit ein
//! gewoehnlicher Lauf sie nicht anfasst, und kehrt ohne ihre Umgebungsvariable
//! sofort zurueck.
//!
//! Die zweite Kindprobe ist mit Schritt 12 entfallen. Sie las die
//! Standardfehlerausgabe mit, weil `ablage::melden` dorthin schrieb; seit der
//! Kern nichts mehr ausgibt, ist die Zusage ohne zweiten Prozess pruefbar.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use krk_core::ablage::einstellungen::{Ortswert, Schreibausgang, Schreibhindernis};
use krk_core::ablage::geschuetzt::{self, Geschuetzt, Registerhindernis};
use krk_core::ablage::merker::{self, LAUFENDE_FASSUNG, Merker};
use krk_core::ablage::neuerungen::{Befund, Bestand, Leserurteile, Vergleichsform};
use krk_core::ablage::sitzung::{SITZUNGSTAKT, Sitzungsschreiber};
use krk_core::ablage::sperre::{SCHREIBSPERRE, SITZUNGSRECHT};
use krk_core::ablage::{
    Ablage, Ablageort, Aenderung, Ausgang, Beiseite, Breiten, Datei, Dateifenster, Einstellungen,
    Ersatz, Ersetzung, Fensterseite, Geladen, Grund, Leerbefund, Lesezeichen, Lesezeichenliste,
    Sichtbarkeit, Sitzung, Sitzungsrecht, Spaltensichtbarkeit, Tab, Verschiebung, Ziel, atomar,
    einstellungen, leseprofile, melden, neuerungen, pfade,
};
use krk_core::heimordner::ORDNERNAME;
use krk_core::heimordner::gemeinsam::Pruefstueck;
use krk_core::heimordner::tresor::{self, Parameter, Pin, SALZLAENGE};
use krk_core::leseprofil::{Profil, Profile};
use krk_core::tasten::belegung;
use krk_core::text::datei::{self, Dateiform, EDITORGRENZE, Zeilenenden};
use krk_core::verzeichnis::sys::{self, Sperrversuch};
use krk_core::verzeichnis::{Richtung, Schluessel, Sortierung};

mod gemeinsam;
use gemeinsam::{Pruefordner, profilbloecke, rechtesperre_haelt_oder_abbruch};

// ---------------------------------------------------------------------------
// Stellvertreter
// ---------------------------------------------------------------------------

/// Laedt eine der Ablagedateien so, wie der Betrieb es tut: unter der
/// Schreibsperre.
///
/// Seit der Runde 7 fuehrt jeder Weg auf die Platte durch einen `Zugang`, und
/// den gibt es nur aus einem Durchgang. Die Proben nehmen denselben Weg wie das
/// Programm, statt eine Hintertuer zu bekommen; der Grund steht im Kopf von
/// `krk_core::ablage::sperre`. Der Durchgang selbst scheitert hier nie: er
/// nimmt eine Sperre, die in einem frischen Pruefordner niemand haelt.
fn geladen<T>(ablage: &Ablage, welche: Datei) -> Geladen<T>
where
    T: serde::de::DeserializeOwned + Default,
{
    ablage
        .durchgang(|zugang| zugang.laden(welche))
        .expect("die Schreibsperre laesst sich nicht nehmen")
}

/// Schreibt eine der Ablagedateien unter der Schreibsperre.
///
/// Der Rueckgabewert ist der des Schreibens und nicht der des Durchgangs: die
/// Proben pruefen ihn, und ein Fehlschlag beim Nehmen der Sperre waere ein
/// anderer Befund als ein Fehlschlag beim Schreiben.
fn gesichert<T>(ablage: &Ablage, welche: Datei, wert: &T) -> std::io::Result<()>
where
    T: Serialize,
{
    ablage
        .durchgang(|zugang| zugang.sichern(welche, wert))
        .expect("die Schreibsperre laesst sich nicht nehmen")
}

/// Laedt `settings.toml` unter der Schreibsperre.
///
/// Eigene Stelle und kein Aufruf von [`geladen`], weil `einstellungen::laden`
/// mehr tut als lesen: es legt die Datei beim ersten Start an, und genau das
/// gehoert mit unter die Sperre.
fn geladene_einstellungen(ablage: &Ablage) -> Geladen<Einstellungen> {
    ablage
        .durchgang(einstellungen::laden)
        .expect("die Schreibsperre laesst sich nicht nehmen")
}

/// Laedt `readers.toml` unter der Schreibsperre.
///
/// Aus demselben Grund eine eigene Stelle wie [`geladene_einstellungen`]:
/// `leseprofile::laden` legt die Datei beim ersten Start an, und das gehoert
/// mit unter die Sperre. Die zweite Haelfte des Rueckgabepaares sind die
/// Meldungen ueber abgewiesene Profile; die Proben, die sie nicht brauchen,
/// nehmen [`geladene_leseprofile`].
fn geladene_leseprofile_mit_meldungen(ablage: &Ablage) -> (Geladen<Profile>, Vec<String>) {
    ablage
        .durchgang(leseprofile::laden)
        .expect("die Schreibsperre laesst sich nicht nehmen")
}

/// Laedt `readers.toml` und laesst die Meldungen ueber abgewiesene Profile
/// fallen.
fn geladene_leseprofile(ablage: &Ablage) -> Geladen<Profile> {
    geladene_leseprofile_mit_meldungen(ablage).0
}

/// Die Ablagedateien, die TOML tragen, in der Reihenfolge von [`Datei::ALLE`].
///
/// **Seit der krkhome-Arbeit sind das alle.** Bis dahin fuehrte
/// [`Datei::ALLE`] daneben die zwei Notizzettel im Textformat, und dieser
/// Filter trennte sie ueber die abgeleitete Frage `Datei::format` ab; mit den
/// Zetteln sind Frage und Filter gefallen. Der Name bleibt, weil die Proben,
/// die ihn rufen, von TOML-Dateien handeln und nicht von einer Zahl.
///
/// **Nicht jede geht durch `Zugang::sichern`.** `settings.toml` und
/// `readers.toml` pflegt der Nutzer von Hand, und ihr Schreibweg ist die
/// woertliche Anlage der Auslieferungsfassung. Ueber `Zugang::laden` gehen
/// seit Schritt 8 der Runde 16 alle uebrigen, seit der Runde 24 auch
/// `reported.toml`.
fn toml_dateien() -> impl Iterator<Item = Datei> {
    Datei::ALLE.into_iter()
}

/// Eine Ablage in einem frischen Pruefordner.
fn ablage(zweck: &str) -> (Pruefordner, Ablage) {
    let ordner = Pruefordner::neu(zweck);
    let ablage =
        Ablage::oeffnen(Ablageort::an(ordner.pfad())).expect("Ablage laesst sich nicht oeffnen");
    (ordner, ablage)
}

/// Stellvertreter fuer den Inhalt von `keymap.toml`.
///
/// Die Belegung selbst entsteht mit Schritt 11 und liegt nicht in diesem
/// Modul; die Ablage kennt von dieser Datei nur ihren Namen und ihren Weg.
/// Damit die Zusage ueber **alle** TOML-Dateien trotzdem an jeder von ihnen
/// geprueft wird und nicht an einer weniger, laeuft dieser Weg hier mit dem
/// Stellvertreter, ueber dieselbe Ablage und denselben Pfad.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct BelegungStellvertreter {
    zurueckgesetzt: bool,
    zeilen: Vec<BelegungZeile>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct BelegungZeile {
    id: String,
    tasten: Vec<String>,
}

/// Eine Sitzung, die sich in jedem Feld vom Auslieferungszustand unterscheidet.
///
/// Nur so traegt der Rundlauf: eine Sitzung im Auslieferungszustand liefe auch
/// dann unveraendert zurueck, wenn das Wiedereinlesen gar nichts laese.
fn beispielsitzung() -> Sitzung {
    Sitzung {
        aktiv: Fensterseite::Rechts,
        editor: Some(PathBuf::from("/Users/pruefung/Projekte/notiz.md")),
        gitanteil: Some(0.375),
        notizordner: Some(PathBuf::from("/Users/pruefung/Notizen")),
        terminrichtung: Some(Richtung::Absteigend),
        breiten: Breiten {
            lesezeichen: Some(180.0),
            links: Some(520.5),
            rechts: Some(520.5),
            vorschau: None,
            editor: Some(480.0),
            git: Some(360.0),
        },
        sichtbar: Sichtbarkeit {
            lesezeichen: false,
            erstes_dateifenster: false,
            zweites_dateifenster: true,
            vorschau: false,
            editor: true,
            git: true,
        },
        spalten: Spaltensichtbarkeit {
            groesse: false,
            geaendert: true,
            typ: false,
            marke: false,
        },
        fenster: [
            Dateifenster {
                aktiver_tab: 1,
                tabs: vec![
                    Tab::auf("/Users/pruefung/Projekte"),
                    Tab {
                        ordner: PathBuf::from("/Users/pruefung/Bilder"),
                        auswahl: Some("urlaub.jpg".to_string()),
                        verstecke_ausgeblendet: false,
                        sortierung: Sortierung::neu(Schluessel::Geaendert, Richtung::Absteigend),
                        bildlauf: 640.0,
                    },
                ],
            },
            Dateifenster {
                aktiver_tab: 0,
                tabs: vec![Tab {
                    ordner: PathBuf::from("/Volumes/Sicherung"),
                    auswahl: Some("2026-08".to_string()),
                    verstecke_ausgeblendet: true,
                    sortierung: Sortierung::neu(Schluessel::Groesse, Richtung::Aufsteigend),
                    bildlauf: 0.0,
                }],
            },
        ],
    }
}

fn beispielbelegung() -> BelegungStellvertreter {
    BelegungStellvertreter {
        zurueckgesetzt: true,
        zeilen: vec![
            BelegungZeile {
                id: "vorschau-anzeigen".to_string(),
                tasten: vec!["f3".to_string(), "cmd+y".to_string()],
            },
            BelegungZeile {
                id: "in-papierkorb".to_string(),
                tasten: vec!["delete".to_string(), "cmd+delete".to_string()],
            },
        ],
    }
}

/// Ein Merker, der sich vom Auslieferungszustand unterscheidet.
///
/// Eine Fassungsnummer, die es nie gab: der Rundlauf soll den geschriebenen
/// Wert zurueckbekommen und nicht zufaellig die laufende Fassung.
fn beispielmerker() -> Merker {
    Merker {
        gemeldete_fassung: "0.0.1-pruefung".to_owned(),
        zettel_uebernommen: true,
    }
}

/// Ein Register mit Pruefstueck und zwei Orten.
fn beispielregister() -> Geschuetzt {
    let mut register = Geschuetzt::default();
    register.pruefstueck_setzen(&pruefstueck("0417"));
    for ort in ["/Users/pruefung/krkhome/secrets.txt", STICK] {
        register.ort_aufnehmen(Path::new(ort)).expect("UTF-8");
    }
    register
}

fn beispiellesezeichen() -> Lesezeichenliste {
    Lesezeichenliste::aus(vec![
        Lesezeichen::neu("Projekte", "/Users/pruefung/Projekte"),
        Lesezeichen::neu("Sicherung", "/Volumes/Sicherung"),
        Lesezeichen::neu("Wurzel", "/"),
    ])
}

// ---------------------------------------------------------------------------
// Ort und erster Start
// ---------------------------------------------------------------------------

#[test]
fn der_ablageordner_liegt_unter_application_support() {
    let zuhause = pfade::benutzerverzeichnis().expect("kein Benutzerverzeichnis");
    let ort = Ablageort::im_benutzerverzeichnis().expect("der Ort laesst sich nicht aufloesen");

    assert_eq!(
        ort.wurzel(),
        zuhause
            .join("Library")
            .join("Application Support")
            .join("KRK")
    );

    let namen: Vec<String> = Datei::ALLE
        .iter()
        .map(|welche| {
            let pfad = ort.datei(*welche);
            assert_eq!(
                pfad.parent(),
                Some(ort.wurzel()),
                "{} liegt nicht im Ablageordner",
                welche.dateiname()
            );
            welche.dateiname().to_string()
        })
        .collect();
    assert_eq!(
        namen,
        [
            "keymap.toml",
            "bookmarks.toml",
            "session.toml",
            "settings.toml",
            "readers.toml",
            "reported.toml",
            "protected.toml",
        ]
    );
}

/// Die Kuerzung fuer Meldungen, ueber ihre vier Faelle und den einen, den ein
/// Vergleich auf Zeichenketten falsch beantwortet.
///
/// Kein Fall fasst das echte Benutzerverzeichnis an: die Funktion nimmt es als
/// Argument, und genau dafuer nimmt sie es.
#[test]
fn die_kuerzung_fuer_meldungen_zieht_nur_ganze_pfadbestandteile_ab() {
    let zuhause = Path::new("/Users/kai");

    // Unter dem Benutzerverzeichnis: `~/` und der Rest.
    assert_eq!(
        pfade::gekuerzt_fuer_anzeige(
            Path::new("/Users/kai/Downloads/KRK-Tastenbelegung.md"),
            Some(zuhause)
        ),
        "~/Downloads/KRK-Tastenbelegung.md"
    );

    // Das Benutzerverzeichnis selbst wird zu `~`, ohne angehaengten Schraegstrich.
    assert_eq!(pfade::gekuerzt_fuer_anzeige(zuhause, Some(zuhause)), "~");

    // Ausserhalb: ausgeschrieben, Zeichen fuer Zeichen der Eingabe.
    assert_eq!(
        pfade::gekuerzt_fuer_anzeige(Path::new("/Volumes/Sicherung/Belegung.md"), Some(zuhause)),
        "/Volumes/Sicherung/Belegung.md"
    );

    // Ohne uebergebenes Benutzerverzeichnis: ausgeschrieben. Kein Fehler.
    assert_eq!(
        pfade::gekuerzt_fuer_anzeige(Path::new("/Users/kai/Downloads"), None),
        "/Users/kai/Downloads"
    );

    // Der Fall, den ein Vergleich auf Zeichenketten falsch beantwortet:
    // `/Users/kai` ist ein Praefix der Bytes von `/Users/kai-alt`, aber kein
    // Praefix seiner Pfadbestandteile. `~-alt/Downloads` waere die falsche
    // Antwort, und sie waere ein Pfad, den es nicht gibt.
    assert_eq!(
        pfade::gekuerzt_fuer_anzeige(Path::new("/Users/kai-alt/Downloads"), Some(zuhause)),
        "/Users/kai-alt/Downloads"
    );
}

#[test]
fn der_erste_start_legt_den_ordner_an_und_liefert_den_auslieferungszustand() {
    let ordner = Pruefordner::neu("erststart");
    let wurzel = ordner.pfad().join("Application Support").join("KRK");
    assert!(!wurzel.exists(), "der Ablageordner steht schon vorher");

    let ablage = Ablage::oeffnen(Ablageort::an(&wurzel)).expect("erster Start scheitert");
    assert!(wurzel.is_dir(), "der erste Start hat nichts angelegt");

    let belegung: Geladen<BelegungStellvertreter> = geladen(&ablage, Datei::Belegung);
    let lesezeichen: Geladen<Lesezeichenliste> = geladen(&ablage, Datei::Lesezeichen);
    let sitzung: Geladen<Sitzung> = geladen(&ablage, Datei::Sitzung);

    assert_eq!(belegung.wert, BelegungStellvertreter::default());
    assert_eq!(lesezeichen.wert, Lesezeichenliste::default());
    assert_eq!(sitzung.wert, Sitzung::default());

    // Eine fehlende Datei ist der erste Start und keine Meldung wert.
    assert!(!belegung.ist_ersetzt());
    assert!(!lesezeichen.ist_ersetzt());
    assert!(!sitzung.ist_ersetzt());

    // Und das Laden legt nichts an: geschrieben wird nur beim Schreiben.
    for welche in Datei::ALLE {
        assert!(
            !ablage.pfad(welche).exists(),
            "{} ist beim Laden entstanden",
            welche.dateiname()
        );
    }

    // Der zweite Start findet den Ordner vor und stolpert nicht darueber.
    Ablage::oeffnen(Ablageort::an(&wurzel)).expect("zweiter Start scheitert");
}

#[test]
fn der_auslieferungszustand_der_sitzung_erfuellt_c1() {
    let sitzung = Sitzung::default();
    for seite in Fensterseite::ALLE {
        let fenster = sitzung.fenster(seite);
        assert!(
            !fenster.tabs.is_empty(),
            "{seite:?} hat keinen Tab; C1 verlangt mindestens einen"
        );
        assert!(
            fenster.aktiver_tab().is_some(),
            "{seite:?} hat keinen sichtbaren Tab"
        );
    }
    assert!(sitzung.sichtbar.lesezeichen);
    assert!(
        sitzung.sichtbar.erstes_dateifenster,
        "ab Werk stehen beide Dateifenster; C1 verlangt zwei"
    );
    assert!(sitzung.sichtbar.zweites_dateifenster);
    assert!(sitzung.sichtbar.vorschau);
    assert!(
        !sitzung.sichtbar.editor,
        "der Editor haelt beim allerersten Start keine Datei und ist ausgeblendet"
    );
    assert!(
        !sitzung.sichtbar.git,
        "der Git-Bereich ist ab Werk ausgeblendet (A13, C1.8 der Git-Runde)"
    );
    assert!(
        sitzung.spalten.marke,
        "die Markenspalte steht ab Werk wie die drei aelteren (A13, C5.10 der Git-Runde)"
    );
}

// ---------------------------------------------------------------------------
// Rundlauf: schreiben und wiedereinlesen
// ---------------------------------------------------------------------------

/// Eine `readers.toml`, wie der Nutzer sie von Hand hinterliesse.
///
/// **Sie traegt seit dem 260824 ein Profil und nicht nur eine Kommentarzeile.**
/// Fuer den Rundlauf ist der Inhalt blosse Nutzlast: geprueft wird dort, dass
/// der Ablageort den Text unveraendert zurueckgibt, und nicht, was er bedeutet.
/// Die Probe
/// [`eine_fehlende_readers_toml_entsteht_byteweise_und_bleibt_beim_zweiten_start_liegen`]
/// braucht daneben eine **gueltige** Nutzerdatei, an der der veraenderte Fall
/// aus C1.2 sich vom leergeraeumten unterscheidet; eine blosse Kommentarzeile
/// ergibt dieselben null Profile wie die leergeraeumte Datei und traegt den
/// Unterschied nicht.
const LESEPROFILTEXT: &str = r#"# von Hand gepflegt
[[profil]]
name = "eigener Ordner"
pfad = 'eigenes/verzeichnis$'

  [[profil.zeile]]
  beschriftung = "Dateien"
  zaehlung = { muster = '\.md$' }
"#;

/// Der Rundlauf jeder Ablagedatei, die von Hand gepflegten eingeschlossen.
///
/// **Der Name traegt keine Zahl mehr.** Er sprach bis zum 260824 von vier
/// Dateien und meinte seit Schritt 2 der Runde 16 fuenf
/// (`issues/260824-1014_*_vierzehn-prosastellen-der-ablage-…`); eine Zahl im
/// Bezeichner geht mit jeder neuen Ablagedatei schief, und der Rundlauf laeuft
/// ohnehin ueber [`toml_dateien`] und nicht ueber eine Zahl.
///
/// **Zwei gehen nicht ueber [`Ablage::sichern`]**: `settings.toml`
/// und, seit der Runde 16, `readers.toml`. Beide pflegt der Nutzer von Hand,
/// und ihr Schreibweg ist das atomare Schreiben eines Textes. Geprueft wird
/// derselbe Rundlauf, allein die Nutzlast ist eine andere.
///
/// **Auch `readers.toml` geht ueber den Ladeweg.** Bis zum 260908 endete ihr
/// Rundlauf bei einem rohen `read_to_string` der Probe, mit der Begruendung,
/// die Ablage kenne von dieser Datei nur Namen und Pfad; der "spaetere
/// Schritt" ist mit Schritt 8 der Runde 16 gefahren, und [`toml_dateien`] sagt
/// dreihundert Zeilen weiter oben selbst, dass ueber `Zugang::laden` alle fuenf
/// gehen. Der Wortlautvergleich steht daneben stehen geblieben, denn er haelt
/// die zweite Zusage: der Ladeweg schreibt die von Hand gepflegte Datei nicht
/// um.
#[test]
fn alle_toml_dateien_ueberstehen_schreiben_und_wiedereinlesen() {
    let (_ordner, ablage) = ablage("rundlauf");

    let belegung = beispielbelegung();
    let lesezeichen = beispiellesezeichen();
    let sitzung = beispielsitzung();
    let register = beispielregister();

    gesichert(&ablage, Datei::Belegung, &belegung)
        .expect("keymap.toml laesst sich nicht schreiben");
    gesichert(&ablage, Datei::Lesezeichen, &lesezeichen)
        .expect("bookmarks.toml laesst sich nicht schreiben");
    gesichert(&ablage, Datei::Sitzung, &sitzung).expect("session.toml laesst sich nicht schreiben");
    gesichert(&ablage, Datei::Merker, &beispielmerker())
        .expect("reported.toml laesst sich nicht schreiben");
    gesichert(&ablage, Datei::Geschuetzt, &register)
        .expect("protected.toml laesst sich nicht schreiben");
    // **Unter einem Durchgang und nicht daneben.** `settings.toml` geht als
    // einzige nicht ueber `Zugang::sichern` — sie wird von Hand gepflegt, und
    // die Anlage schreibt einen Text und keine Serialisierung. Der Weg dorthin
    // ist trotzdem derselbe wie in `einstellungen::anlegen_falls_fehlt`: der
    // Pfad kommt aus dem `Zugang`, und geschrieben wird unter der Schreibsperre.
    ablage
        .durchgang(|zugang| {
            atomar::schreiben(
                &zugang.pfad(Datei::Einstellungen),
                &mut "terminal = \"com.mitchellh.ghostty\"\n".as_bytes(),
            )
        })
        .expect("die Schreibsperre laesst sich nicht nehmen")
        .expect("settings.toml laesst sich nicht schreiben");
    // Dieselbe Ueberlegung fuer `readers.toml`, aus demselben Grund: sie wird
    // von Hand gepflegt und geht deshalb nicht ueber `Zugang::sichern`.
    ablage
        .durchgang(|zugang| {
            atomar::schreiben(&zugang.pfad(Datei::Leser), &mut LESEPROFILTEXT.as_bytes())
        })
        .expect("die Schreibsperre laesst sich nicht nehmen")
        .expect("readers.toml laesst sich nicht schreiben");

    for welche in toml_dateien() {
        assert!(
            ablage.pfad(welche).is_file(),
            "{} liegt nicht im Ablageordner",
            welche.dateiname()
        );
    }

    let zurueck_belegung: Geladen<BelegungStellvertreter> = geladen(&ablage, Datei::Belegung);
    let zurueck_lesezeichen: Geladen<Lesezeichenliste> = geladen(&ablage, Datei::Lesezeichen);
    let zurueck_sitzung: Geladen<Sitzung> = geladen(&ablage, Datei::Sitzung);
    let zurueck_merker: Geladen<Merker> = geladen(&ablage, Datei::Merker);
    let zurueck_register: Geladen<Geschuetzt> = geladen(&ablage, Datei::Geschuetzt);

    assert!(!zurueck_belegung.ist_ersetzt());
    assert!(!zurueck_lesezeichen.ist_ersetzt());
    assert!(!zurueck_sitzung.ist_ersetzt());
    assert!(!zurueck_merker.ist_ersetzt());
    assert!(!zurueck_register.ist_ersetzt());

    assert_eq!(zurueck_belegung.wert, belegung);
    assert_eq!(zurueck_lesezeichen.wert, lesezeichen);
    assert_eq!(zurueck_sitzung.wert, sitzung);
    assert_eq!(zurueck_merker.wert, beispielmerker());
    assert_eq!(zurueck_register.wert, register);

    let zurueck_leseprofile = geladene_leseprofile(&ablage);
    assert!(
        !zurueck_leseprofile.ist_ersetzt(),
        "readers.toml kam nicht durch den Ladeweg zurueck: {:?}",
        zurueck_leseprofile.ersetzung
    );
    assert_eq!(
        zurueck_leseprofile
            .wert
            .iter()
            .map(Profil::name)
            .collect::<Vec<_>>(),
        ["eigener Ordner"],
        "der Ladeweg liefert nicht das geschriebene Profil"
    );
    assert_eq!(
        fs::read_to_string(ablage.pfad(Datei::Leser))
            .expect("readers.toml laesst sich nicht lesen"),
        LESEPROFILTEXT,
        "der Ladeweg hat die von Hand gepflegte readers.toml umgeschrieben"
    );

    let zurueck_einstellungen = geladene_einstellungen(&ablage);
    assert!(!zurueck_einstellungen.ist_ersetzt());
    assert_eq!(
        zurueck_einstellungen.wert.terminal, "com.mitchellh.ghostty",
        "der Rundlauf hat den eingestellten Terminal-Eintrag veraendert"
    );
}

#[test]
fn die_geschriebene_sitzung_ist_lesbares_toml() {
    let (_ordner, ablage) = ablage("lesbar");
    gesichert(&ablage, Datei::Sitzung, &beispielsitzung()).expect("schreiben gescheitert");

    let text = fs::read_to_string(ablage.pfad(Datei::Sitzung)).expect("lesen gescheitert");

    // Der Nutzer soll die Datei aufmachen und verstehen koennen; das ist der
    // Grund, aus dem `### Frage 4` TOML waehlt und keine Property-Liste.
    assert!(text.contains("aktiv = \"rechts\""), "{text}");
    assert!(text.contains("[[fenster]]"), "{text}");
    assert!(text.contains("schluessel = \"geaendert\""), "{text}");
    // Die Breite der Vorschau ist nicht gesetzt und steht deshalb gar nicht
    // da; die eine verbleibende Zeile ist ihre Sichtbarkeit.
    let vorschauzeilen: Vec<&str> = text
        .lines()
        .filter(|zeile| zeile.starts_with("vorschau ="))
        .collect();
    assert_eq!(vorschauzeilen, ["vorschau = false"], "{text}");
}

// ---------------------------------------------------------------------------
// Das Fenster- und Tabmodell (Schritt 12)
// ---------------------------------------------------------------------------

/// Jedes Feld des Fenster- und Tabmodells kommt so zurueck, wie es hineinging.
///
/// Die Pruefung nennt die Felder einzeln, statt sich auf den Vergleich der
/// ganzen Sitzung zu verlassen: ein Feld, das beim Schreiben oder beim Lesen
/// verloren geht, faellt hier mit seinem Namen auf.
#[test]
fn das_fenster_und_tabmodell_ueberlebt_schreiben_und_wiedereinlesen() {
    let (_ordner, ablage) = ablage("tabmodell");
    let vorher = beispielsitzung();
    gesichert(&ablage, Datei::Sitzung, &vorher).expect("schreiben gescheitert");

    let nachher = gelesene_sitzung(&ablage);

    assert_eq!(nachher.aktiv, vorher.aktiv, "das aktive Dateifenster");
    assert_eq!(nachher.sichtbar, vorher.sichtbar, "die Sichtbarkeit");
    assert_eq!(nachher.breiten, vorher.breiten, "die Breiten");
    assert_eq!(nachher.spalten, vorher.spalten, "die Spaltensichtbarkeit");
    assert_eq!(nachher.editor, vorher.editor, "die Datei des Editors");
    for seite in Fensterseite::ALLE {
        let da = nachher.fenster(seite);
        let war = vorher.fenster(seite);
        assert_eq!(da.aktiver_tab, war.aktiver_tab, "{seite:?}: sichtbarer Tab");
        assert_eq!(da.tabs.len(), war.tabs.len(), "{seite:?}: Zahl der Tabs");
        for (stelle, (jetzt, damals)) in da.tabs.iter().zip(&war.tabs).enumerate() {
            assert_eq!(
                jetzt.ordner, damals.ordner,
                "{seite:?}, Tab {stelle}: Ordner"
            );
            assert_eq!(
                jetzt.auswahl, damals.auswahl,
                "{seite:?}, Tab {stelle}: Auswahl"
            );
            assert_eq!(
                jetzt.verstecke_ausgeblendet, damals.verstecke_ausgeblendet,
                "{seite:?}, Tab {stelle}: versteckte Eintraege"
            );
            assert_eq!(
                jetzt.sortierung, damals.sortierung,
                "{seite:?}, Tab {stelle}: Sortierung"
            );
            assert_eq!(
                jetzt.bildlauf, damals.bildlauf,
                "{seite:?}, Tab {stelle}: Bildlaufposition"
            );
        }
    }
}

/// Eine `session.toml` aus der Zeit vor der Bildlaufposition bleibt lesbar.
///
/// Jede Struktur des Sitzungszustands traegt `#[serde(default)]`, damit ein
/// neues Feld eine aeltere Datei nicht ungueltig macht. Schritt 12 ist der
/// erste, der ein Feld hinzufuegt; ohne diese Pruefung stuende die Zusage nur
/// im Modulkopf.
#[test]
fn eine_sitzung_ohne_bildlaufposition_bleibt_lesbar() {
    let (_ordner, ablage) = ablage("altbestand");
    let alt = "\
aktiv = \"rechts\"

[[fenster]]
aktiver_tab = 0

[[fenster.tabs]]
ordner = \"/Users/pruefung/Projekte\"
verstecke_ausgeblendet = true

[[fenster]]
aktiver_tab = 0
";
    fs::write(ablage.pfad(Datei::Sitzung), alt).expect("schreiben gescheitert");

    let geladen: Geladen<Sitzung> = geladen(&ablage, Datei::Sitzung);

    assert!(
        !geladen.ist_ersetzt(),
        "die alte Datei gilt als beschaedigt: {:?}",
        geladen.ersetzung
    );
    let tab = &geladen.wert.fenster(Fensterseite::Links).tabs[0];
    assert_eq!(tab.ordner, PathBuf::from("/Users/pruefung/Projekte"));
    assert_eq!(
        tab.bildlauf, 0.0,
        "das neue Feld nimmt seinen Vorgabewert an"
    );
    assert_eq!(geladen.wert.aktiv, Fensterseite::Rechts);
}

/// Eine `session.toml` aus der Zeit vor dem Editor bleibt lesbar.
///
/// Die Datei tritt so auf, wie die Runde 1 sie geschrieben hat: mit
/// `[breiten]` und `[sichtbar]`, aber ohne die beiden Editorfelder. Sie gilt
/// nicht als beschaedigt, und der Nutzer verliert weder Breiten noch
/// Sichtbarkeit.
#[test]
fn eine_sitzung_ohne_die_editorfelder_bleibt_lesbar() {
    let (_ordner, ablage) = ablage("vor-dem-editor");
    let alt = "\
aktiv = \"links\"

[breiten]
lesezeichen = 180.0
links = 420.0
rechts = 420.0
vorschau = 260.0

[sichtbar]
lesezeichen = true
zweites_dateifenster = true
vorschau = true

[[fenster]]
aktiver_tab = 0

[[fenster]]
aktiver_tab = 0
";
    fs::write(ablage.pfad(Datei::Sitzung), alt).expect("schreiben gescheitert");

    let geladen: Geladen<Sitzung> = geladen(&ablage, Datei::Sitzung);

    assert!(
        !geladen.ist_ersetzt(),
        "die Datei der Runde 1 gilt als beschaedigt: {:?}",
        geladen.ersetzung
    );
    assert!(
        !geladen.wert.sichtbar.editor,
        "der Editor ist ohne eigenes Feld ausgeblendet und nicht sichtbar"
    );
    assert_eq!(
        geladen.wert.breiten.editor, None,
        "eine nie gesetzte Editorbreite bleibt ungesetzt"
    );
    assert_eq!(
        geladen.wert.editor, None,
        "ohne das Feld haelt der Editor keine Datei"
    );
    assert_eq!(geladen.wert.breiten.vorschau, Some(260.0));
    assert!(geladen.wert.sichtbar.vorschau);
    assert!(geladen.wert.sichtbar.lesezeichen);
    assert!(
        geladen.wert.sichtbar.erstes_dateifenster,
        "ohne eigenes Feld steht das linke Dateifenster"
    );
}

/// Eine `session.toml` aus der Zeit vor der Git-Runde bleibt lesbar, und der
/// Git-Bereich bleibt ausgeblendet (C1.7 der Git-Runde).
///
/// Die Datei tritt so auf, wie die Runde 22 sie geschrieben hat: mit den
/// Editorfeldern, aber ohne `git` in `[breiten]` und `[sichtbar]`. Sie gilt
/// nicht als beschaedigt, der Nutzer verliert nichts, und das fehlende Feld
/// heisst hier "ausgeblendet" und nicht "sichtbar" — anders als beim ersten
/// Dateifenster, dessen Vorgabewert `true` ist. Der Grund steht an
/// `Sichtbarkeit::default`: der Git-Bereich bewirbt sich um den rechten Rand,
/// und dort steht ab Werk die Vorschau.
#[test]
fn eine_sitzung_ohne_die_gitfelder_bleibt_lesbar() {
    let (_ordner, ablage) = ablage("vor-dem-git-bereich");
    let alt = "\
aktiv = \"links\"

[breiten]
lesezeichen = 180.0
links = 420.0
rechts = 420.0
vorschau = 260.0
editor = 460.0

[sichtbar]
lesezeichen = true
erstes_dateifenster = true
zweites_dateifenster = true
vorschau = true
editor = false

[[fenster]]
aktiver_tab = 0

[[fenster]]
aktiver_tab = 0
";
    fs::write(ablage.pfad(Datei::Sitzung), alt).expect("schreiben gescheitert");

    let geladen: Geladen<Sitzung> = geladen(&ablage, Datei::Sitzung);

    assert!(
        !geladen.ist_ersetzt(),
        "die Datei vor der Git-Runde gilt als beschaedigt: {:?}",
        geladen.ersetzung
    );
    assert!(
        !geladen.wert.sichtbar.git,
        "der Git-Bereich ist ohne eigenes Feld ausgeblendet und nicht sichtbar"
    );
    assert_eq!(
        geladen.wert.breiten.git, None,
        "eine nie gesetzte Breite des Git-Bereichs bleibt ungesetzt"
    );
    assert_eq!(geladen.wert.breiten.editor, Some(460.0));
    assert_eq!(geladen.wert.breiten.vorschau, Some(260.0));
    assert!(geladen.wert.sichtbar.vorschau);
    assert!(geladen.wert.sichtbar.lesezeichen);
}

/// Eine `session.toml` aus der Zeit vor der verschiebbaren Grenze im
/// Git-Bereich bleibt lesbar, und die Teilung bleibt ungesetzt.
///
/// Die Datei tritt so auf, wie die Runde 23 sie geschrieben hat: mit den
/// Gitfeldern in `[breiten]` und `[sichtbar]`, aber ohne `gitanteil`. Genau
/// diese Datei schreibt jeder Nutzer, der KRK vor dem Befund vom 260831 einmal
/// beendet hat; das fehlende Feld heisst "noch nie verschoben" und fuehrt beim
/// naechsten Start zur haelftigen Teilung.
#[test]
fn eine_sitzung_ohne_den_gitanteil_bleibt_lesbar() {
    let (_ordner, ablage) = ablage("vor-der-gitgrenze");
    let alt = "\
aktiv = \"links\"
zettel = \"erster\"

[breiten]
lesezeichen = 180.0
links = 420.0
rechts = 420.0
vorschau = 260.0
editor = 460.0
git = 420.0

[sichtbar]
lesezeichen = true
erstes_dateifenster = true
zweites_dateifenster = true
vorschau = false
editor = false
git = true

[[fenster]]
aktiver_tab = 0

[[fenster]]
aktiver_tab = 0
";
    fs::write(ablage.pfad(Datei::Sitzung), alt).expect("schreiben gescheitert");

    let geladen: Geladen<Sitzung> = geladen(&ablage, Datei::Sitzung);

    assert!(
        !geladen.ist_ersetzt(),
        "die Datei vor der verschiebbaren Grenze gilt als beschaedigt: {:?}",
        geladen.ersetzung
    );
    assert_eq!(
        geladen.wert.gitanteil, None,
        "eine nie verschobene Grenze bleibt ungesetzt"
    );
    assert!(geladen.wert.sichtbar.git);
    assert_eq!(geladen.wert.breiten.git, Some(420.0));
}

/// Eine gesetzte Teilung steht in der Datei, eine nicht gesetzte nicht (C7).
///
/// Dieselbe Zusage wie fuer die Breiten und den Editorpfad: `None` heisst "noch
/// nie gesetzt", und eine erfundene Zahl waere in einer Datei, die der Nutzer
/// nach C7 von Hand liest, eine Falschaussage.
#[test]
fn der_gitanteil_steht_nur_dann_in_der_datei_wenn_eine_teilung_gesetzt_ist() {
    let (_ordner, ablage) = ablage("gitanteil-zeile");

    gesichert(&ablage, Datei::Sitzung, &Sitzung::default()).expect("schreiben gescheitert");
    let ohne = fs::read_to_string(ablage.pfad(Datei::Sitzung)).expect("lesen gescheitert");
    assert!(
        !ohne.lines().any(|zeile| zeile.starts_with("gitanteil")),
        "ohne gesetzte Teilung steht eine in session.toml: {ohne}"
    );

    let sitzung = Sitzung {
        gitanteil: Some(0.375),
        ..Sitzung::default()
    };
    gesichert(&ablage, Datei::Sitzung, &sitzung).expect("zweites Schreiben gescheitert");
    let mit = fs::read_to_string(ablage.pfad(Datei::Sitzung)).expect("lesen gescheitert");
    let zeilen: Vec<&str> = mit
        .lines()
        .filter(|zeile| zeile.starts_with("gitanteil"))
        .collect();
    assert_eq!(zeilen, ["gitanteil = 0.375"], "{mit}");
}

/// T5.7 der Termine: eine `session.toml` ohne `terminrichtung` laedt mit
/// `None` und behaelt jede andere Angabe; eine mit `terminrichtung =
/// "absteigend"` uebersteht Schreiben und Lesen, und die Zeile steht nur dann in
/// der Datei, wenn die Richtung gesetzt ist.
#[test]
fn die_richtung_der_termine_uebersteht_schreiben_und_lesen_und_fehlt_ohne_folgen() {
    let (_ordner, ablage) = ablage("terminrichtung");
    let ohne = Sitzung {
        terminrichtung: None,
        ..beispielsitzung()
    };
    gesichert(&ablage, Datei::Sitzung, &ohne).expect("schreiben gescheitert");
    let text = fs::read_to_string(ablage.pfad(Datei::Sitzung)).expect("lesen gescheitert");
    assert!(
        !text
            .lines()
            .any(|zeile| zeile.starts_with("terminrichtung")),
        "ohne gesetzte Richtung steht eine in session.toml: {text}"
    );
    assert_eq!(gelesene_sitzung(&ablage), ohne, "jede andere Angabe bleibt");

    let mit = beispielsitzung();
    assert_eq!(mit.terminrichtung, Some(Richtung::Absteigend));
    gesichert(&ablage, Datei::Sitzung, &mit).expect("zweites Schreiben gescheitert");
    let text = fs::read_to_string(ablage.pfad(Datei::Sitzung)).expect("lesen gescheitert");
    let zeilen: Vec<&str> = text
        .lines()
        .filter(|zeile| zeile.starts_with("terminrichtung"))
        .collect();
    assert_eq!(zeilen, ["terminrichtung = \"absteigend\""], "{text}");
    assert_eq!(gelesene_sitzung(&ablage), mit);
}

/// Eine `session.toml` aus der Zeit vor der Bereichsleisten-Runde bleibt
/// lesbar, und das fehlende Feld heisst "sichtbar".
///
/// Bis zu dieser Runde liess sich das linke Dateifenster nicht ausblenden, und
/// `[sichtbar]` trug gar keine Zeile dafuer. Eine Datei aus jener Zeit darf
/// weder als beschaedigt gelten noch mit einem ausgeblendeten linken
/// Dateifenster aufgehen; der Vorgabewert des neuen Feldes ist `true`.
#[test]
fn eine_sitzung_ohne_das_erste_dateifenster_bleibt_lesbar() {
    let (_ordner, ablage) = ablage("vor-der-bereichsleiste");
    let alt = "\
aktiv = \"rechts\"

[breiten]
lesezeichen = 180.0
links = 420.0
rechts = 420.0

[sichtbar]
lesezeichen = true
zweites_dateifenster = false
vorschau = true
editor = false

[[fenster]]
aktiver_tab = 0

[[fenster]]
aktiver_tab = 0
";
    fs::write(ablage.pfad(Datei::Sitzung), alt).expect("schreiben gescheitert");

    let geladen: Geladen<Sitzung> = geladen(&ablage, Datei::Sitzung);

    assert!(
        !geladen.ist_ersetzt(),
        "die Datei vor der Bereichsleisten-Runde gilt als beschaedigt: {:?}",
        geladen.ersetzung
    );
    assert!(
        geladen.wert.sichtbar.erstes_dateifenster,
        "das fehlende Feld heisst sichtbar und nicht ausgeblendet"
    );
    assert!(
        !geladen.wert.sichtbar.zweites_dateifenster,
        "das rechte war ausgeblendet und bleibt es"
    );
}

/// Das ausgeblendete linke Dateifenster uebersteht den Rundlauf byteweise.
///
/// Derselbe Weg wie bei den Editorfeldern: zwei Schreibvorgaenge statt eines
/// Strukturvergleichs. Verlore das Schreiben das neue Feld, kaeme es beim Lesen
/// als `true` zurueck, und die zweite Datei unterschiede sich von der ersten.
#[test]
fn das_ausgeblendete_erste_dateifenster_ueberlebt_den_rundlauf_byteweise() {
    let (_ordner, ablage) = ablage("erstes-dateifenster");
    let mut sitzung = Sitzung::default();
    sitzung.sichtbar.erstes_dateifenster = false;
    sitzung.aktiv = Fensterseite::Rechts;

    gesichert(&ablage, Datei::Sitzung, &sitzung).expect("schreiben gescheitert");
    let zuerst = fs::read_to_string(ablage.pfad(Datei::Sitzung)).expect("lesen gescheitert");
    assert!(
        zuerst.contains("erstes_dateifenster = false"),
        "das Feld steht nicht in der Datei, die der Nutzer nach C7 von Hand liest: {zuerst}"
    );

    let geladen: Geladen<Sitzung> = geladen(&ablage, Datei::Sitzung);
    assert!(!geladen.ist_ersetzt());
    assert!(!geladen.wert.sichtbar.erstes_dateifenster);
    assert!(geladen.wert.sichtbar.zweites_dateifenster);

    gesichert(&ablage, Datei::Sitzung, &geladen.wert).expect("zweites Schreiben gescheitert");
    let danach = fs::read_to_string(ablage.pfad(Datei::Sitzung)).expect("lesen gescheitert");
    assert_eq!(zuerst, danach, "der Rundlauf hat die Datei veraendert");
}

/// Eine `session.toml` ohne den Abschnitt `[spalten]` bleibt lesbar, und die
/// fehlenden Felder heissen "sichtbar".
///
/// Bis zur Bereichsleisten-Runde liessen sich die Spalten nicht schalten, und
/// die Datei trug den Abschnitt gar nicht. Eine Datei aus jener Zeit darf weder
/// als beschaedigt gelten noch mit einer weggeschalteten Spalte aufgehen; der
/// Vorgabewert jedes Feldes ist `true`, also der bisherige Zustand
/// (Kriterium C7.4).
#[test]
fn eine_sitzung_ohne_den_spaltenabschnitt_bleibt_lesbar() {
    let (_ordner, ablage) = ablage("vor-den-spaltenschaltern");
    let alt = "\
aktiv = \"links\"

[breiten]
lesezeichen = 180.0
links = 420.0
rechts = 420.0

[sichtbar]
lesezeichen = true
erstes_dateifenster = true
zweites_dateifenster = true
vorschau = true
editor = false

[[fenster]]
aktiver_tab = 0

[[fenster]]
aktiver_tab = 0
";
    fs::write(ablage.pfad(Datei::Sitzung), alt).expect("schreiben gescheitert");

    let geladen: Geladen<Sitzung> = geladen(&ablage, Datei::Sitzung);

    assert!(
        !geladen.ist_ersetzt(),
        "die Datei vor den Spaltenschaltern gilt als beschaedigt: {:?}",
        geladen.ersetzung
    );
    assert_eq!(
        geladen.wert.spalten,
        Spaltensichtbarkeit::default(),
        "der fehlende Abschnitt heisst: jede schaltbare Spalte steht"
    );
    assert!(geladen.wert.spalten.groesse);
    assert!(geladen.wert.spalten.geaendert);
    assert!(geladen.wert.spalten.typ);
    assert!(geladen.wert.spalten.marke);
}

/// Eine `session.toml` aus der Zeit vor der Git-Runde bleibt lesbar, und die
/// Markenspalte steht (C5.9, A13).
///
/// Der Unterschied zur Probe darueber ist der Abschnitt `[spalten]`: dort
/// fehlt er ganz, hier steht er da und fuehrt die drei Felder der
/// Bereichsleisten-Runde, aber kein `marke`. Genau diese Datei schreibt jeder
/// Nutzer, der KRK vor dieser Runde einmal beendet hat, und ein fehlendes Feld
/// darf ihm die neue Spalte weder wegnehmen noch die Datei als beschaedigt
/// gelten lassen.
#[test]
fn eine_sitzung_ohne_das_markenfeld_bleibt_lesbar() {
    let (_ordner, ablage) = ablage("vor-der-markenspalte");
    let alt = "\
aktiv = \"links\"

[spalten]
groesse = true
geaendert = false
typ = true

[[fenster]]
aktiver_tab = 0

[[fenster]]
aktiver_tab = 0
";
    fs::write(ablage.pfad(Datei::Sitzung), alt).expect("schreiben gescheitert");

    let geladen: Geladen<Sitzung> = geladen(&ablage, Datei::Sitzung);

    assert!(
        !geladen.ist_ersetzt(),
        "die Datei vor der Git-Runde gilt als beschaedigt: {:?}",
        geladen.ersetzung
    );
    assert!(
        geladen.wert.spalten.marke,
        "die Markenspalte ist ohne eigenes Feld eingeschaltet und nicht eingezogen"
    );
    assert!(geladen.wert.spalten.groesse);
    assert!(
        !geladen.wert.spalten.geaendert,
        "die Felder, die dastehen, gelten unveraendert weiter"
    );
    assert!(geladen.wert.spalten.typ);
}

/// Die Spaltensichtbarkeit uebersteht den Rundlauf byteweise (Kriterium C7.2).
///
/// Derselbe Weg wie beim ausgeblendeten linken Dateifenster: zwei
/// Schreibvorgaenge statt eines Strukturvergleichs. Verlore das Schreiben ein
/// Feld, kaeme es beim Lesen als `true` zurueck, und die zweite Datei
/// unterschiede sich von der ersten.
#[test]
fn die_spaltensichtbarkeit_ueberlebt_den_rundlauf_byteweise() {
    let (_ordner, ablage) = ablage("spaltensichtbarkeit");
    let mut sitzung = Sitzung::default();
    sitzung.spalten.groesse = false;
    sitzung.spalten.typ = false;

    gesichert(&ablage, Datei::Sitzung, &sitzung).expect("schreiben gescheitert");
    let zuerst = fs::read_to_string(ablage.pfad(Datei::Sitzung)).expect("lesen gescheitert");
    assert!(
        zuerst.contains("[spalten]"),
        "der Abschnitt steht nicht in der Datei, die der Nutzer nach C7 von Hand liest: {zuerst}"
    );
    assert!(zuerst.contains("groesse = false"), "{zuerst}");
    assert!(zuerst.contains("geaendert = true"), "{zuerst}");
    assert!(zuerst.contains("typ = false"), "{zuerst}");
    assert!(zuerst.contains("marke = true"), "{zuerst}");

    let geladen: Geladen<Sitzung> = geladen(&ablage, Datei::Sitzung);
    assert!(!geladen.ist_ersetzt());
    assert_eq!(geladen.wert.spalten, sitzung.spalten);

    gesichert(&ablage, Datei::Sitzung, &geladen.wert).expect("zweites Schreiben gescheitert");
    let danach = fs::read_to_string(ablage.pfad(Datei::Sitzung)).expect("lesen gescheitert");
    assert_eq!(zuerst, danach, "der Rundlauf hat die Datei veraendert");
}

/// Breite und Sichtbarkeit des Editors ueberstehen den Rundlauf byteweise.
///
/// Der Rundlauf geht ueber zwei Schreibvorgaenge und nicht nur ueber einen
/// Vergleich der Strukturen: verlore das Schreiben ein Feld, kaeme es beim
/// Lesen als Vorgabewert zurueck, und die zweite Datei unterschiede sich von
/// der ersten.
#[test]
fn die_editorbreite_ueberlebt_den_rundlauf_byteweise() {
    let (_ordner, ablage) = ablage("editorbreite");
    let mut sitzung = Sitzung::default();
    sitzung.breiten.editor = Some(512.5);
    sitzung.sichtbar.editor = true;
    sitzung.sichtbar.vorschau = false;

    gesichert(&ablage, Datei::Sitzung, &sitzung).expect("schreiben gescheitert");
    let zuerst = fs::read_to_string(ablage.pfad(Datei::Sitzung)).expect("lesen gescheitert");

    let geladen: Geladen<Sitzung> = geladen(&ablage, Datei::Sitzung);
    assert!(!geladen.ist_ersetzt());
    assert_eq!(geladen.wert.breiten.editor, Some(512.5));
    assert!(geladen.wert.sichtbar.editor);

    gesichert(&ablage, Datei::Sitzung, &geladen.wert).expect("zweites Schreiben gescheitert");
    let danach = fs::read_to_string(ablage.pfad(Datei::Sitzung)).expect("lesen gescheitert");
    assert_eq!(zuerst, danach, "der Rundlauf hat die Datei veraendert");
}

/// Eine nicht gesetzte Editorbreite steht gar nicht in der Datei.
///
/// Dieselbe Zusage wie fuer die uebrigen Breiten: `None` heisst "noch nie
/// gesetzt", und eine Zeile mit einer erfundenen Zahl waere in einer Datei, die
/// der Nutzer nach C7 von Hand liest, eine Falschaussage.
#[test]
fn eine_nicht_gesetzte_editorbreite_steht_nicht_in_der_datei() {
    let (_ordner, ablage) = ablage("editorbreite-ungesetzt");
    gesichert(&ablage, Datei::Sitzung, &Sitzung::default()).expect("schreiben gescheitert");

    let text = fs::read_to_string(ablage.pfad(Datei::Sitzung)).expect("lesen gescheitert");

    // Die einzige verbleibende Zeile mit diesem Namen ist die Sichtbarkeit.
    let editorzeilen: Vec<&str> = text
        .lines()
        .filter(|zeile| zeile.starts_with("editor ="))
        .collect();
    assert_eq!(editorzeilen, ["editor = false"], "{text}");
}

/// Die geoeffnete Datei des Editors uebersteht den Rundlauf byteweise (C7).
///
/// Der Rundlauf geht ueber zwei Schreibvorgaenge und nicht nur ueber einen
/// Vergleich der Strukturen, aus demselben Grund wie bei der Editorbreite
/// darueber: verlore das Schreiben das Feld, kaeme es beim Lesen als `None`
/// zurueck, und die zweite Datei unterschiede sich von der ersten.
#[test]
fn die_geoeffnete_editordatei_ueberlebt_den_rundlauf_byteweise() {
    let (_ordner, ablage) = ablage("editordatei");
    let sitzung = Sitzung {
        editor: Some(PathBuf::from("/Users/pruefung/Projekte/notiz.md")),
        ..Sitzung::default()
    };

    gesichert(&ablage, Datei::Sitzung, &sitzung).expect("schreiben gescheitert");
    let zuerst = fs::read_to_string(ablage.pfad(Datei::Sitzung)).expect("lesen gescheitert");

    let geladen: Geladen<Sitzung> = geladen(&ablage, Datei::Sitzung);
    assert!(!geladen.ist_ersetzt());
    assert_eq!(
        geladen.wert.editor,
        Some(PathBuf::from("/Users/pruefung/Projekte/notiz.md"))
    );

    gesichert(&ablage, Datei::Sitzung, &geladen.wert).expect("zweites Schreiben gescheitert");
    let danach = fs::read_to_string(ablage.pfad(Datei::Sitzung)).expect("lesen gescheitert");
    assert_eq!(zuerst, danach, "der Rundlauf hat die Datei veraendert");
}

/// Ein gesetzter Editorpfad steht in der Datei, ein nicht gesetzter nicht (C7).
///
/// Dieselbe Zusage wie fuer die Breiten: `None` heisst "der Editor haelt
/// keine Datei", und eine Zeile mit einem erfundenen Pfad waere in einer Datei,
/// die der Nutzer nach C7 von Hand liest, eine Falschaussage.
///
/// Geprueft wird die **Zeile** und nicht nur der eingelesene Wert: der Name
/// `editor` kommt in `session.toml` dreimal vor, als Breite, als Sichtbarkeit
/// und hier, und allein die Stelle im Text unterscheidet die drei.
#[test]
fn der_editorpfad_steht_nur_dann_in_der_datei_wenn_eine_datei_offen_ist() {
    let (_ordner, ablage) = ablage("editordatei-zeile");

    gesichert(&ablage, Datei::Sitzung, &Sitzung::default()).expect("schreiben gescheitert");
    let ohne = fs::read_to_string(ablage.pfad(Datei::Sitzung)).expect("lesen gescheitert");
    assert!(
        !ohne.lines().any(|zeile| zeile.starts_with("editor = \"")),
        "ohne geoeffnete Datei steht ein Pfad in session.toml: {ohne}"
    );

    let sitzung = Sitzung {
        editor: Some(PathBuf::from("/Users/pruefung/notiz.md")),
        ..Sitzung::default()
    };
    gesichert(&ablage, Datei::Sitzung, &sitzung).expect("zweites Schreiben gescheitert");
    let mit = fs::read_to_string(ablage.pfad(Datei::Sitzung)).expect("lesen gescheitert");
    let pfadzeilen: Vec<&str> = mit
        .lines()
        .filter(|zeile| zeile.starts_with("editor = \""))
        .collect();
    assert_eq!(
        pfadzeilen,
        ["editor = \"/Users/pruefung/notiz.md\""],
        "{mit}"
    );
}

/// Ein Tab mehr im Fenster, und die Datei traegt ihn.
///
/// C1 laesst beliebig viele Tabs je Dateifenster zu; die Serialisierung darf
/// nicht bei einem stehen bleiben.
#[test]
fn ein_dateifenster_traegt_beliebig_viele_tabs() {
    let (_ordner, ablage) = ablage("viele-tabs");
    let mut sitzung = Sitzung::default();
    sitzung.fenster_mut(Fensterseite::Links).tabs = vec![
        Tab::auf("/eins"),
        Tab::auf("/zwei"),
        Tab::auf("/drei"),
        Tab::auf("/vier"),
    ];
    sitzung.fenster_mut(Fensterseite::Links).aktiver_tab = 2;
    gesichert(&ablage, Datei::Sitzung, &sitzung).expect("schreiben gescheitert");

    let zurueck = gelesene_sitzung(&ablage);
    let fenster = zurueck.fenster(Fensterseite::Links);
    assert_eq!(fenster.tabs.len(), 4);
    assert_eq!(fenster.aktiver_tab, 2);
    assert_eq!(
        fenster.aktiver_tab().map(|tab| tab.ordner.clone()),
        Some(PathBuf::from("/drei"))
    );
}

// ---------------------------------------------------------------------------
// Beschaedigt und nicht lesbar
// ---------------------------------------------------------------------------

/// Weder gueltiges TOML noch etwas, das sich reparieren liesse.
const KAPUTT: &str = "dies = ist [kein gueltiges TOML\n";

#[test]
fn eine_kaputte_datei_fuehrt_zum_auslieferungszustand_und_zu_einer_meldung() {
    let (_ordner, ablage) = ablage("kaputt");
    for welche in toml_dateien() {
        fs::write(ablage.pfad(welche), KAPUTT).expect("schreiben gescheitert");
    }

    let belegung: Geladen<BelegungStellvertreter> = geladen(&ablage, Datei::Belegung);
    let lesezeichen: Geladen<Lesezeichenliste> = geladen(&ablage, Datei::Lesezeichen);
    let sitzung: Geladen<Sitzung> = geladen(&ablage, Datei::Sitzung);
    let eingestellt = geladene_einstellungen(&ablage);
    let profile = geladene_leseprofile(&ablage);
    let merker = ablage
        .durchgang(merker::laden)
        .expect("die Schreibsperre laesst sich nicht nehmen");
    let register: Geladen<Geschuetzt> = geladen(&ablage, Datei::Geschuetzt);

    assert_eq!(belegung.wert, BelegungStellvertreter::default());
    assert_eq!(lesezeichen.wert, Lesezeichenliste::default());
    assert_eq!(sitzung.wert, Sitzung::default());
    assert_eq!(eingestellt.wert, Einstellungen::auslieferung());
    // C1.6: eine kaputte `readers.toml` fuehrt zu **keinem** Profil und nicht
    // zur Auslieferungsfassung; der Kopf von `ablage::leseprofile` schreibt
    // aus, warum die zwei von Hand gepflegten Dateien hier auseinandergehen.
    assert_eq!(profile.wert.zahl(), 0);
    assert_eq!(merker.wert, Merker::default());
    assert_eq!(register.wert, Geschuetzt::default());

    for (welche, ersetzung) in [
        (Datei::Belegung, belegung.ersetzung),
        (Datei::Lesezeichen, lesezeichen.ersetzung),
        (Datei::Sitzung, sitzung.ersetzung),
        (Datei::Einstellungen, eingestellt.ersetzung),
        (Datei::Leser, profile.ersetzung),
        (Datei::Merker, merker.ersetzung),
        (Datei::Geschuetzt, register.ersetzung),
    ] {
        pruefe_meldung(&ablage, welche, ersetzung, true);

        // Die kaputte Datei bleibt liegen. `keymap.toml` aendert der Nutzer von
        // Hand; ein Tippfehler darf seine Arbeit nicht loeschen.
        assert_eq!(
            fs::read_to_string(ablage.pfad(welche)).expect("lesen gescheitert"),
            KAPUTT,
            "{} wurde ueberschrieben",
            welche.dateiname()
        );
    }
}

#[test]
fn gueltiges_toml_mit_falscher_gestalt_gilt_ebenfalls_als_beschaedigt() {
    let (_ordner, ablage) = ablage("gestalt");

    // Gueltiges TOML, aber nur ein Dateifenster. C1 kennt zwei.
    fs::write(
        ablage.pfad(Datei::Sitzung),
        "aktiv = \"links\"\n\n[[fenster]]\naktiver_tab = 0\n",
    )
    .expect("schreiben gescheitert");

    let sitzung: Geladen<Sitzung> = geladen(&ablage, Datei::Sitzung);
    assert_eq!(sitzung.wert, Sitzung::default());
    pruefe_meldung(&ablage, Datei::Sitzung, sitzung.ersetzung, true);
}

#[test]
fn eine_nicht_lesbare_datei_fuehrt_ebenso_zum_auslieferungszustand() {
    let (_ordner, ablage) = ablage("nichtlesbar");

    // Ein Ordner an der Stelle der Datei. Das Lesen scheitert damit mit einem
    // anderen Fehler als "nicht vorhanden", und zwar unabhaengig davon, unter
    // welchem Benutzer die Pruefung laeuft; ein entzogenes Leserecht taete
    // dasselbe, aber nicht fuer root.
    fs::create_dir(ablage.pfad(Datei::Lesezeichen)).expect("Ordner laesst sich nicht anlegen");

    let lesezeichen: Geladen<Lesezeichenliste> = geladen(&ablage, Datei::Lesezeichen);
    assert_eq!(lesezeichen.wert, Lesezeichenliste::default());
    pruefe_meldung(&ablage, Datei::Lesezeichen, lesezeichen.ersetzung, false);
}

/// Prueft, dass eine Ersetzung gemeldet wird und die Datei benennt.
///
/// **Der Satzteil ueber den Ersatz haengt an der Datei und nicht an dieser
/// Stelle.** `readers.toml` bekommt nichts, jede andere den
/// Auslieferungszustand; die erwarteten Woerter stehen hier ausgeschrieben und werden
/// nicht aus [`Ersatz`] geholt, damit die Probe den Wortlaut haelt und nicht
/// den Aufruf wiederholt, den sie pruefen soll.
fn pruefe_meldung(ablage: &Ablage, welche: Datei, ersetzung: Option<Ersetzung>, beschaedigt: bool) {
    let ersetzung =
        ersetzung.unwrap_or_else(|| panic!("{} wurde ohne Meldung ersetzt", welche.dateiname()));
    assert_eq!(ersetzung.datei, ablage.pfad(welche));
    if beschaedigt {
        assert!(
            matches!(ersetzung.grund, Grund::Beschaedigt(_)),
            "{ersetzung:?}"
        );
    } else {
        assert!(
            matches!(ersetzung.grund, Grund::NichtLesbar(_)),
            "{ersetzung:?}"
        );
    }
    assert!(
        !ersetzung.grund.einzelheit().is_empty(),
        "die Meldung nennt keinen Grund"
    );

    assert_eq!(ersetzung.welche, welche);

    let text = ersetzung.to_string();
    assert!(
        text.contains(welche.dateiname()),
        "die Meldung benennt die Datei nicht: {text}"
    );
    let erwartet = match welche.ersatz() {
        Ersatz::Auslieferungszustand => "und wird durch den Auslieferungszustand ersetzt",
        Ersatz::Nichts => "und nichts tritt an ihre Stelle",
    };
    assert!(
        text.contains(erwartet),
        "die Meldung traegt den Satzteil {erwartet} nicht: {text}"
    );
    assert!(!text.contains('\n'), "die Meldung ist mehrzeilig: {text}");
}

// ---------------------------------------------------------------------------
// Eine beschaedigte Datei wird zur Seite gelegt (C3 der Runde 6)
// ---------------------------------------------------------------------------

/// Ein zweiter kaputter Inhalt, der sich vom ersten unterscheiden laesst.
const KAPUTT_ZWEITER: &str = "auch = dies [ist kein gueltiges TOML\n";

/// Der Pfad, unter dem die Sicherung einer Ablagedatei zu erwarten ist.
fn beiseitepfad(ablage: &Ablage, welche: Datei) -> PathBuf {
    atomar::beiseitepfad(&ablage.pfad(welche)).expect("kein Beiseitepfad")
}

/// Laedt jede TOML-Datei und liefert ihre Ersetzungen in der Reihenfolge von
/// [`toml_dateien`].
///
/// Die Belegung geht ueber ihren Stellvertreter, die Einstellungen ueber
/// `einstellungen::laden`, die Leseprofile ueber `leseprofile::laden`; damit
/// laufen alle durch denselben `Zugang::laden` wie im Betrieb.
///
/// **Die Liste steht hier von Hand, und die Probe unten zaehlt sie gegen
/// [`toml_dateien`]**, statt beide Seiten im `zip` still zu kuerzen. Bis
/// Schritt 8 der Runde 16 stand daneben eine benannte Ausnahme `OHNE_LADEWEG`
/// fuer `readers.toml`, die damals keinen Ladeweg hatte; sie ist mit dem
/// Ladeweg weggefallen, weil eine leere Ausnahmeliste nichts mehr aussagt.
fn ersetzungen_der_toml_dateien(ablage: &Ablage) -> Vec<Option<Ersetzung>> {
    let belegung: Geladen<BelegungStellvertreter> = geladen(ablage, Datei::Belegung);
    let lesezeichen: Geladen<Lesezeichenliste> = geladen(ablage, Datei::Lesezeichen);
    let sitzung: Geladen<Sitzung> = geladen(ablage, Datei::Sitzung);
    let eingestellt = geladene_einstellungen(ablage);
    let profile = geladene_leseprofile(ablage);
    let merker = ablage
        .durchgang(merker::laden)
        .expect("die Schreibsperre laesst sich nicht nehmen");
    let register: Geladen<Geschuetzt> = geladen(ablage, Datei::Geschuetzt);
    vec![
        belegung.ersetzung,
        lesezeichen.ersetzung,
        sitzung.ersetzung,
        eingestellt.ersetzung,
        profile.ersetzung,
        merker.ersetzung,
        register.ersetzung,
    ]
}

/// Jede TOML-Datei wird gesichert, und das Original bleibt liegen (C3.1, C3.3,
/// C3.4 der Runde 6; C1.6 und C1.8 der Runde 16).
///
/// Die Regel hat in `Ablage::laden` keinen Zweig je Datei, und diese Probe
/// laeuft deshalb ueber [`toml_dateien`] statt ueber eine eigene Liste.
///
/// **Die Zusicherung ueber die zwei Laengen haelt die Probe an ihrer Zusage.**
/// Bis zum 260824 paarte ein `zip` fuenf Dateien mit vier Ersetzungen und
/// kuerzte still auf vier; die Probe blieb gruen und prueft eine Datei weniger,
/// als ihr Name verspricht
/// (`issues/260824-0940_*_readers-toml-faellt-beim-zip-…`). Jetzt haelt sie
/// beide Seiten gegeneinander: eine weitere TOML-Datei, die niemand in
/// [`ersetzungen_der_toml_dateien`] eintraegt, laesst sie rot werden.
#[test]
fn jede_toml_datei_wird_bei_beschaedigung_zur_seite_gelegt() {
    let (_ordner, ablage) = ablage("beiseite-alle-toml");
    for welche in toml_dateien() {
        fs::write(ablage.pfad(welche), KAPUTT).expect("schreiben gescheitert");
    }

    let ersetzungen = ersetzungen_der_toml_dateien(&ablage);
    assert_eq!(
        toml_dateien().count(),
        ersetzungen.len(),
        "die zwei Seiten der Paarung sind verschieden lang; \
         eine TOML-Datei fehlt in `ersetzungen_der_toml_dateien`"
    );

    for (welche, ersetzung) in toml_dateien().zip(ersetzungen) {
        let ersetzung = ersetzung
            .unwrap_or_else(|| panic!("{} wurde ohne Meldung ersetzt", welche.dateiname()));
        let erwartet = beiseitepfad(&ablage, welche);
        assert_eq!(
            ersetzung.beiseite,
            Beiseite::Gesichert(erwartet.clone()),
            "{} wurde nicht zur Seite gelegt",
            welche.dateiname()
        );
        assert_eq!(
            fs::read_to_string(&erwartet).expect("die Sicherung fehlt"),
            KAPUTT,
            "die Sicherung von {} traegt einen anderen Inhalt",
            welche.dateiname()
        );

        // Kopiert und nicht verschoben: `keymap.toml` und `settings.toml` sind
        // von Hand aenderbar, und ein Tippfehler darf dem Nutzer die Datei nicht
        // unter der Hand wegnehmen.
        assert_eq!(
            fs::read_to_string(ablage.pfad(welche)).expect("das Original fehlt"),
            KAPUTT,
            "{} wurde verschoben statt kopiert",
            welche.dateiname()
        );
    }
}

/// Der abgeleitete Name haengt die Endung an und ist selbst keine Ablagedatei
/// (C3.1).
///
/// Die zweite Haelfte ist die Zusage aus dem Datensatz vom 260812-1105: KRK
/// darf eine Sicherung nicht selbst wieder als Ablagedatei lesen.
#[test]
fn der_name_der_sicherung_haengt_die_endung_an_und_ist_keine_ablagedatei() {
    let (_ordner, ablage) = ablage("beiseite-name");
    let namen_der_ablage: Vec<&str> = Datei::ALLE.iter().map(|w| w.dateiname()).collect();

    for welche in Datei::ALLE {
        let pfad = beiseitepfad(&ablage, welche);
        assert_eq!(
            pfad,
            ablage.ort().wurzel().join(format!(
                "{}.{}",
                welche.dateiname(),
                atomar::BESCHAEDIGTENDUNG
            )),
            "der abgeleitete Name stimmt nicht"
        );

        let name = pfad
            .file_name()
            .and_then(|name| name.to_str())
            .expect("der abgeleitete Pfad traegt keinen Dateinamen");
        assert!(
            !namen_der_ablage.contains(&name),
            "{name} wuerde von KRK als Ablagedatei gelesen"
        );
    }
}

/// Eine zweite Beschaedigung laesst die erste Sicherung unangetastet (C3.2).
///
/// Was zaehlt, ist die **erste** zur Seite gelegte Fassung: sie traegt die
/// Arbeit des Nutzers, waehrend die zweite aus dem Auslieferungszustand
/// entstanden ist, den KRK selbst geschrieben hat.
#[test]
fn eine_zweite_beschaedigung_laesst_die_erste_sicherung_unangetastet() {
    let (_ordner, ablage) = ablage("beiseite-zweimal");
    let pfad = ablage.pfad(Datei::Lesezeichen);
    let sicherung = beiseitepfad(&ablage, Datei::Lesezeichen);

    fs::write(&pfad, KAPUTT).expect("schreiben gescheitert");
    let erst: Geladen<Lesezeichenliste> = geladen(&ablage, Datei::Lesezeichen);
    assert_eq!(
        erst.ersetzung.expect("keine Meldung").beiseite,
        Beiseite::Gesichert(sicherung.clone())
    );

    fs::write(&pfad, KAPUTT_ZWEITER).expect("schreiben gescheitert");
    let wieder: Geladen<Lesezeichenliste> = geladen(&ablage, Datei::Lesezeichen);
    assert_eq!(
        wieder.ersetzung.expect("keine Meldung").beiseite,
        Beiseite::SchonVorhanden(sicherung.clone()),
        "die zweite Beschaedigung hat die Sicherung angefasst"
    );
    assert_eq!(
        fs::read_to_string(&sicherung).expect("die Sicherung fehlt"),
        KAPUTT,
        "die erste Sicherung wurde ueberschrieben"
    );

    // Keine durchnummerierte Reihe: neben der einen Sicherung entsteht keine
    // zweite.
    let sicherungen: Vec<String> = fs::read_dir(ablage.ort().wurzel())
        .expect("der Ablageordner laesst sich nicht lesen")
        .map(|eintrag| {
            eintrag
                .expect("Eintrag")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter(|name| name.contains(atomar::BESCHAEDIGTENDUNG))
        .collect();
    assert_eq!(
        sicherungen.len(),
        1,
        "es steht mehr als eine Sicherung da: {sicherungen:?}"
    );
}

/// Eine fehlende und eine nicht lesbare Datei werden nicht zur Seite gelegt
/// (C3.5).
///
/// Eine fehlende Datei ist der erste Start, und von einer, die sich nicht lesen
/// liess, gibt es keinen Inhalt zu sichern.
#[test]
fn eine_fehlende_und_eine_nicht_lesbare_datei_werden_nicht_zur_seite_gelegt() {
    let (_ordner, ablage) = ablage("beiseite-nichts-zu-sichern");

    let fehlt: Geladen<Lesezeichenliste> = geladen(&ablage, Datei::Lesezeichen);
    assert!(fehlt.ersetzung.is_none(), "eine fehlende Datei meldet sich");
    assert!(
        !beiseitepfad(&ablage, Datei::Lesezeichen)
            .try_exists()
            .expect("try_exists gescheitert"),
        "eine fehlende Datei wurde zur Seite gelegt"
    );

    // Ein Ordner an der Stelle der Datei: das Lesen scheitert mit einem anderen
    // Fehler als "nicht vorhanden", und zwar unter jedem Benutzer.
    fs::create_dir(ablage.pfad(Datei::Sitzung)).expect("Ordner laesst sich nicht anlegen");
    let nicht_lesbar: Geladen<Sitzung> = geladen(&ablage, Datei::Sitzung);
    let ersetzung = nicht_lesbar.ersetzung.expect("keine Meldung");
    assert!(
        matches!(ersetzung.grund, Grund::NichtLesbar(_)),
        "{ersetzung:?}"
    );
    assert_eq!(ersetzung.beiseite, Beiseite::Nicht);
    assert!(
        !beiseitepfad(&ablage, Datei::Sitzung)
            .try_exists()
            .expect("try_exists gescheitert"),
        "eine nicht lesbare Datei wurde zur Seite gelegt"
    );
}

/// Eine TOML-Ablagedatei mit ungueltigem UTF-8 geht zur Seite.
///
/// **Sie steht da, sie ist vollstaendig, und sie traegt die Arbeit des
/// Nutzers.** Bis zum 260906 las [`Zugang::laden`] mit `fs::read_to_string`,
/// und das scheitert bei ungueltigen Bytes mit `InvalidData`; die Datei fiel
/// damit in denselben Zweig wie eine, die sich gar nicht oeffnen laesst, ging
/// nicht zur Seite, und der naechste gewoehnliche Schreibvorgang schrieb sie
/// ueber — bei `bookmarks.toml` und `session.toml` also jedes Beenden
/// (`circles/260812-1000-teilen-ordnersprung-ablage-sichern-vorschau-rendern/issues/260812-1529_*_eine-ablagedatei-mit-ungueltigem-utf-8-wird-nicht-zur-seite-gelegt.md`).
///
/// **Der Weg dorthin ist nicht ausgedacht.** `keymap.toml` und `settings.toml`
/// pflegt der Nutzer von Hand; ein Editor, der beim Sichern auf Latin-1 faellt,
/// macht aus dem Umlaut in einem Lesezeichennamen genau diese Bytefolge. Die
/// Probe nimmt deshalb ein sonst gueltiges TOML und setzt ein einzelnes
/// `0xE4` an die Stelle des Umlauts.
///
/// Die Probe des Nachbarn oben prueft den Zweig mit einem **Ordner** an der
/// Stelle der Datei, also den Fall, fuer den die Begruendung „es gibt keinen
/// Inhalt zu sichern" stimmt; deshalb hat sie diesen hier nicht gefunden.
#[test]
fn eine_ablagedatei_mit_ungueltigem_utf_8_geht_zur_seite() {
    let (_ordner, ablage) = ablage("beiseite-kein-utf8");

    let roh: Vec<u8> = b"eintraege = [{ name = \"Caf\xe9\", pfad = \"/tmp\" }]\n".to_vec();
    fs::write(ablage.pfad(Datei::Lesezeichen), &roh).expect("schreiben gescheitert");

    let geladen: Geladen<Lesezeichenliste> = geladen(&ablage, Datei::Lesezeichen);
    let ersetzung = geladen.ersetzung.expect("keine Meldung");
    assert!(
        matches!(&ersetzung.grund, Grund::Beschaedigt(satz) if satz == "keine gültige UTF-8-Folge"),
        "{ersetzung:?}"
    );

    let sicherung = beiseitepfad(&ablage, Datei::Lesezeichen);
    assert_eq!(ersetzung.beiseite, Beiseite::Gesichert(sicherung.clone()));
    assert_eq!(
        fs::read(&sicherung).expect("die Sicherung laesst sich nicht lesen"),
        roh,
        "die Sicherung traegt nicht die Bytes der Datei"
    );
}

/// Scheitert das Zur-Seite-Legen, sagt die Meldung es und verspricht keine
/// Datei (C3.6, C3.8).
///
/// Der Weg wird an der Nachbardatei des atomaren Schreibens versperrt, und das
/// ist zugleich der Nachweis, dass er ueber `atomar::schreiben` fuehrt: laege
/// ein zweiter Schreibweg daneben, kaeme die Sicherung trotzdem zustande.
#[test]
fn ein_gescheitertes_zur_seite_legen_wird_gemeldet_und_verspricht_keine_datei() {
    let (_ordner, ablage) = ablage("beiseite-gescheitert");
    fs::write(ablage.pfad(Datei::Lesezeichen), KAPUTT).expect("schreiben gescheitert");

    let sicherung = beiseitepfad(&ablage, Datei::Lesezeichen);
    let nachbar = atomar::nachbarpfad(&sicherung).expect("kein Nachbarpfad");
    fs::create_dir(&nachbar).expect("der Sperrordner laesst sich nicht anlegen");

    let geladen: Geladen<Lesezeichenliste> = geladen(&ablage, Datei::Lesezeichen);
    let ersetzung = geladen.ersetzung.expect("keine Meldung");
    let Beiseite::Gescheitert(ref grund) = ersetzung.beiseite else {
        panic!("das Zur-Seite-Legen ist nicht gescheitert: {ersetzung:?}");
    };
    assert!(!grund.is_empty(), "die Meldung nennt keinen Grund");

    assert!(
        !sicherung.try_exists().expect("try_exists gescheitert"),
        "es steht doch eine Sicherung da"
    );
    let text = ersetzung.to_string();
    assert!(
        !text.contains(&sicherung.display().to_string()),
        "die Meldung verspricht eine Datei, die es nicht gibt: {text}"
    );
    assert!(!text.contains('\n'), "die Meldung ist mehrzeilig: {text}");
}

/// Jede der fuenf Lagen traegt ihren eigenen Satz, und keiner ist mehrzeilig
/// (C3.7, C3.8).
///
/// Die Saetze werden an gebauten Werten geprueft und nicht an einem Ablauf:
/// die Fallunterscheidung ist ueber `Beiseite` vollstaendig, und eine Probe
/// ueber die fuenf Werte prueft sie ebenso vollstaendig.
#[test]
fn die_meldung_unterscheidet_die_fuenf_lagen_und_bleibt_einzeilig() {
    let datei = PathBuf::from("/Users/pruefung/Library/Application Support/KRK/bookmarks.toml");
    let sicherung = atomar::beiseitepfad(&datei).expect("kein Beiseitepfad");
    let bau = |beiseite: Beiseite| Ersetzung {
        datei: datei.clone(),
        welche: Datei::Lesezeichen,
        grund: Grund::Beschaedigt("Zeile 3, Spalte 7".to_owned()),
        beiseite,
    };

    // Ohne Sicherung bleibt der Satz Wort fuer Wort der von vor der Runde 6.
    assert_eq!(
        bau(Beiseite::Nicht).to_string(),
        format!(
            "{} ist beschädigt und wird durch den Auslieferungszustand ersetzt: \
             Zeile 3, Spalte 7",
            datei.display()
        )
    );

    for (lage, beiseite) in [
        ("gesichert", Beiseite::Gesichert(sicherung.clone())),
        ("gekuerzt", Beiseite::Gekuerzt(sicherung.clone())),
        (
            "schon vorhanden",
            Beiseite::SchonVorhanden(sicherung.clone()),
        ),
    ] {
        let text = bau(beiseite).to_string();
        assert!(
            text.starts_with("Die bisherige Fassung liegt"),
            "der Satz sagt nicht zuerst, was der Nutzer tun kann ({lage}): {text}"
        );
        assert!(
            text.contains(&sicherung.display().to_string()),
            "der Satz nennt die Sicherung nicht ({lage}): {text}"
        );
        assert!(
            text.contains(&datei.display().to_string()),
            "der Satz nennt die beschaedigte Datei nicht ({lage}): {text}"
        );
    }

    // Die drei Saetze sind paarweise verschieden: der zweite sagt, dass die
    // Sicherung gekuerzt ist, der dritte, dass sie von einem frueheren Start
    // stammt und dort bleibt.
    let gesichert = bau(Beiseite::Gesichert(sicherung.clone())).to_string();
    let gekuerzt = bau(Beiseite::Gekuerzt(sicherung.clone())).to_string();
    let schon = bau(Beiseite::SchonVorhanden(sicherung.clone())).to_string();
    assert_ne!(gesichert, schon);
    assert_ne!(gesichert, gekuerzt);
    assert_ne!(gekuerzt, schon);

    // Eine gekuerzte Sicherung sieht auf der Platte aus wie eine
    // vollstaendige; die Meldung ist die einzige Stelle, an der der Nutzer den
    // Unterschied erfaehrt, und sie nennt deshalb die Grenze.
    assert!(
        gekuerzt.contains(&EDITORGRENZE.to_string()),
        "der Satz nennt die Grenze nicht: {gekuerzt}"
    );

    let gescheitert = bau(Beiseite::Gescheitert("kein Platz mehr".to_owned())).to_string();
    assert!(
        gescheitert.contains("kein Platz mehr"),
        "der Satz nennt den Grund nicht: {gescheitert}"
    );
    assert!(
        !gescheitert.contains(&sicherung.display().to_string()),
        "der Satz verspricht eine Datei, die es nicht gibt: {gescheitert}"
    );

    for beiseite in [
        Beiseite::Nicht,
        Beiseite::Gesichert(sicherung.clone()),
        Beiseite::Gekuerzt(sicherung.clone()),
        Beiseite::SchonVorhanden(sicherung.clone()),
        Beiseite::Gescheitert("kein Platz mehr".to_owned()),
    ] {
        let text = bau(beiseite).to_string();
        assert!(!text.contains('\n'), "die Meldung ist mehrzeilig: {text}");
        assert!(
            text.contains("Auslieferungszustand"),
            "die Meldung nennt die Ersetzung nicht: {text}"
        );
    }
}

/// `readers.toml` bekommt in jeder der fuenf Lagen den anderen Satzteil, weil
/// bei ihr nichts an die Stelle der Datei tritt (C1.6).
///
/// Die Gegenprobe zu
/// [`die_meldung_unterscheidet_die_fuenf_lagen_und_bleibt_einzeilig`]: dieselben
/// fuenf Lagen, dieselbe Bauform, und der Unterschied haengt allein an
/// [`Datei::ersatz`]. Bis zum 260824 schrieb der Formatierer den Satzteil ueber
/// den Auslieferungszustand in jedem Zweig fest, und die Meldung versprach dem
/// Nutzer die mitgelieferten Profile, die er in dieser Lage gerade nicht
/// bekommt.
#[test]
fn die_meldung_zu_readers_toml_verspricht_keinen_auslieferungszustand() {
    let datei = PathBuf::from("/Users/pruefung/Library/Application Support/KRK/readers.toml");
    let sicherung = atomar::beiseitepfad(&datei).expect("kein Beiseitepfad");
    let bau = |welche: Datei, beiseite: Beiseite| Ersetzung {
        datei: datei.clone(),
        welche,
        grund: Grund::Beschaedigt("Zeile 3, Spalte 7".to_owned()),
        beiseite,
    };

    for beiseite in [
        Beiseite::Nicht,
        Beiseite::Gesichert(sicherung.clone()),
        Beiseite::Gekuerzt(sicherung.clone()),
        Beiseite::SchonVorhanden(sicherung.clone()),
        Beiseite::Gescheitert("kein Platz mehr".to_owned()),
    ] {
        let text = bau(Datei::Leser, beiseite.clone()).to_string();
        assert!(
            !text.contains("Auslieferungszustand"),
            "die Meldung verspricht einen Zustand, den readers.toml nicht bekommt: {text}"
        );
        assert!(
            text.contains("nichts tritt an ihre Stelle"),
            "die Meldung sagt nicht, dass nichts einspringt: {text}"
        );
        assert!(!text.contains('\n'), "die Meldung ist mehrzeilig: {text}");

        // Derselbe Bau mit einer anderen Datei traegt den anderen Satzteil: der
        // Unterschied haengt an `Datei::ersatz` und an nichts sonst.
        let daneben = bau(Datei::Einstellungen, beiseite).to_string();
        assert!(
            daneben.contains("und wird durch den Auslieferungszustand ersetzt"),
            "die uebrigen Dateien verlieren ihren Satzteil: {daneben}"
        );
        assert_ne!(text, daneben);
    }
}

/// Genau eine Ablagedatei traegt [`Ersatz::Nichts`].
///
/// Die Zaehlprobe zu der Aussage, die der Doc-Kommentar von [`Datei::ersatz`]
/// macht. Sie laeuft ueber [`Datei::ALLE`] und kann keine vergessen; eine
/// weitere Datei mit `Ersatz::Nichts` laesst sie rot werden und verlangt, dass
/// die Prosa nachgezogen wird.
#[test]
fn genau_readers_toml_bekommt_keinen_ersatz() {
    let ohne: Vec<&str> = Datei::ALLE
        .iter()
        .filter(|welche| welche.ersatz() == Ersatz::Nichts)
        .map(|welche| welche.dateiname())
        .collect();
    assert_eq!(ohne, ["readers.toml"]);
}

// ---------------------------------------------------------------------------
// Die Grenze der Sicherung
// ---------------------------------------------------------------------------

/// Eine beschaedigte Ablagedatei ueber `EDITORGRENZE` geht gekuerzt beiseite.
///
/// **Die Grenze der Kopie ist die des Editors und keine zweite Zahl**, so
/// entschieden am 260814-1010. Bis zur krkhome-Arbeit stand die Probe am
/// Zettelweg, der eine zu grosse Datei gar nicht erst las
/// (`issues/260814-0910_*_eine-zetteldatei-ueber-editorgrenze-wird-unbegrenzt-auf-dem-hauptfaden-kopiert.md`);
/// mit ihm ist der einzige Weg gefallen, auf dem die Kuerzung ueberhaupt
/// eintrat. Der Ladeweg der Ablagedateien kennt keine Groessengrenze, legt
/// aber jede beschaedigte Datei ueber dieselbe Kopie beiseite, und die haelt
/// bei der Grenze an. Die Probe steht deshalb jetzt dort.
///
/// Die Datei ist ein Loch, also lauter Nullbytes: gueltiges UTF-8 und kein
/// gueltiges TOML. `keymap.toml` traegt [`Leerbefund::Vorgabe`], der Befund
/// kommt also vom Leser und nicht von der Frage nach dem obersten Schluessel.
#[test]
fn eine_beschaedigte_ablagedatei_ueber_der_grenze_geht_gekuerzt_beiseite() {
    let (ordner, ablage) = ablage("sicherung-zu-gross");
    let groesse = EDITORGRENZE + 1;
    let pfad = ablage.pfad(Datei::Belegung);
    // Der Ablageordner ist die Wurzel des Pruefordners; das Loch entsteht
    // deshalb unter dem Namen der Ablagedatei selbst.
    assert_eq!(pfad.parent(), Some(ordner.pfad()));
    ordner.luecke(Datei::Belegung.dateiname(), groesse);

    let geladen: Geladen<toml::Table> = geladen(&ablage, Datei::Belegung);
    let ersetzung = geladen
        .ersetzung
        .expect("die beschaedigte Datei wurde nicht gemeldet");
    assert!(
        matches!(ersetzung.grund, Grund::Beschaedigt(_)),
        "{ersetzung:?}"
    );

    let sicherung = beiseitepfad(&ablage, Datei::Belegung);
    assert_eq!(ersetzung.beiseite, Beiseite::Gekuerzt(sicherung.clone()));
    assert_eq!(
        fs::metadata(&sicherung).expect("die Sicherung fehlt").len(),
        EDITORGRENZE,
        "die Sicherung haelt nicht bei der Grenze an"
    );

    // Kopiert und nicht verschoben: das Original steht unangetastet da, in
    // voller Laenge.
    assert_eq!(
        fs::metadata(&pfad).expect("das Original fehlt").len(),
        groesse,
        "die zu grosse Datei wurde verschoben oder gekuerzt"
    );

    let text = melden(&ersetzung);
    assert!(
        text.contains("gekürzt") && text.contains(&EDITORGRENZE.to_string()),
        "die Meldung verschweigt, dass die Sicherung nicht vollstaendig ist: {text}"
    );
}

/// Eine beschaedigte Ablagedatei von genau `EDITORGRENZE` Bytes geht **ganz**
/// beiseite.
///
/// Der Grenzfall zur Probe darueber, und er misst die Stelle, an der die
/// Kuerzung sonst zu frueh gemeldet wuerde: das Budget ist hier restlos
/// ausgeschoepft, und trotzdem fehlt kein Byte. Unterschieden werden die
/// beiden Faelle an einem einzelnen Byte hinter dem Budget und nicht am
/// ausgeschoepften Budget selbst; steht dort keines, ist die Sicherung
/// vollstaendig.
///
/// Das erste Byte ist `0xff`, das in keiner gueltigen UTF-8-Folge vorkommt; der
/// Rest ist ein Loch.
#[test]
fn eine_beschaedigte_ablagedatei_genau_auf_der_grenze_geht_ganz_beiseite() {
    let (ordner, ablage) = ablage("sicherung-auf-der-grenze");
    let pfad = ablage.pfad(Datei::Belegung);
    assert_eq!(pfad.parent(), Some(ordner.pfad()));
    ordner.luecke(Datei::Belegung.dateiname(), EDITORGRENZE);
    let mut datei = fs::OpenOptions::new()
        .write(true)
        .open(&pfad)
        .expect("die Ablagedatei laesst sich nicht oeffnen");
    datei
        .write_all(b"\xff")
        .expect("das ungueltige Byte laesst sich nicht schreiben");
    drop(datei);

    let geladen: Geladen<toml::Table> = geladen(&ablage, Datei::Belegung);
    let ersetzung = geladen
        .ersetzung
        .expect("die ungueltige Datei wurde nicht gemeldet");
    assert!(
        matches!(ersetzung.grund, Grund::Beschaedigt(_)),
        "{ersetzung:?}"
    );

    let sicherung = beiseitepfad(&ablage, Datei::Belegung);
    assert_eq!(
        ersetzung.beiseite,
        Beiseite::Gesichert(sicherung.clone()),
        "eine vollstaendige Sicherung wurde als gekuerzt gemeldet"
    );
    assert_eq!(
        fs::metadata(&sicherung).expect("die Sicherung fehlt").len(),
        EDITORGRENZE,
        "die Sicherung traegt nicht den ganzen Inhalt"
    );
}

// ---------------------------------------------------------------------------
// Die von Hand gepflegten Einstellungen (C11, Schritt 18c)
// ---------------------------------------------------------------------------

/// Der erste Start legt die Datei an, und zwar **mit** ihren Kommentaren.
///
/// Die Kommentare sind der Zweck dieser Datei: sie nennen das `mdls`-Kommando,
/// mit dem der Nutzer die Buendelkennung seiner eigenen Anwendung ausliest.
/// Ginge die Anlage ueber `Ablage::sichern`, stuende dort eine einzige Zeile,
/// denn `serde` kennt keine Kommentare.
#[test]
fn eine_fehlende_settings_toml_liefert_die_vorbelegung_und_entsteht_mit_kommentaren() {
    let (_ordner, ablage) = ablage("einstellungen-erststart");
    let pfad = ablage.pfad(Datei::Einstellungen);
    assert!(!pfad.exists(), "settings.toml steht schon vorher");

    let geladen = geladene_einstellungen(&ablage);

    assert_eq!(geladen.wert.terminal, "com.apple.Terminal");
    assert!(
        !geladen.ist_ersetzt(),
        "eine fehlende Datei ist der erste Start und keine Meldung wert"
    );

    let geschrieben = fs::read_to_string(&pfad).expect("settings.toml ist nicht entstanden");
    assert!(
        geschrieben.contains("mdls -name kMDItemCFBundleIdentifier"),
        "die angelegte Datei traegt die Kommentare nicht: {geschrieben}"
    );
    let kommentarzeilen = geschrieben
        .lines()
        .filter(|zeile| zeile.starts_with('#'))
        .count();
    assert!(
        kommentarzeilen > 20,
        "die angelegte Datei traegt nur {kommentarzeilen} Kommentarzeilen"
    );

    // Der zweite Start findet sie vor und schreibt sie nicht noch einmal.
    fs::write(&pfad, "terminal = \"com.mitchellh.ghostty\"\n").expect("schreiben gescheitert");
    let wieder = geladene_einstellungen(&ablage);
    assert_eq!(wieder.wert.terminal, "com.mitchellh.ghostty");
    assert!(!wieder.ist_ersetzt());
    assert_eq!(
        fs::read_to_string(&pfad).expect("lesen gescheitert"),
        "terminal = \"com.mitchellh.ghostty\"\n",
        "die vorhandene Datei wurde ueberschrieben"
    );
}

/// Eine kaputte Datei kostet den Inhalt und nicht die Datei.
#[test]
fn eine_kaputte_settings_toml_liefert_die_vorbelegung_und_bleibt_liegen() {
    let (_ordner, ablage) = ablage("einstellungen-kaputt");
    let pfad = ablage.pfad(Datei::Einstellungen);
    fs::write(&pfad, KAPUTT).expect("schreiben gescheitert");

    let geladen = geladene_einstellungen(&ablage);

    assert_eq!(geladen.wert, Einstellungen::auslieferung());
    let ersetzung = geladen
        .ersetzung
        .clone()
        .expect("die kaputte Datei wurde ohne Meldung ersetzt");
    assert!(
        matches!(ersetzung.grund, Grund::Beschaedigt(_)),
        "{ersetzung:?}"
    );
    pruefe_meldung(&ablage, Datei::Einstellungen, geladen.ersetzung, true);
    assert_eq!(
        fs::read_to_string(&pfad).expect("lesen gescheitert"),
        KAPUTT,
        "die kaputte Datei wurde ueberschrieben"
    );
}

/// Ein Feld, das die Nutzerdatei nicht nennt, kommt aus der
/// Auslieferungsfassung. Das ist die eine Abweichung von `keymap.toml`.
#[test]
fn eine_settings_toml_ohne_terminal_liefert_die_vorbelegung() {
    let (_ordner, ablage) = ablage("einstellungen-leer");
    let pfad = ablage.pfad(Datei::Einstellungen);
    let inhalt = "# der Nutzer hat den Eintrag herausgenommen\n";
    fs::write(&pfad, inhalt).expect("schreiben gescheitert");

    let geladen = geladene_einstellungen(&ablage);

    assert_eq!(geladen.wert.terminal, "com.apple.Terminal");
    assert!(
        !geladen.ist_ersetzt(),
        "ein fehlendes Feld ist keine beschaedigte Datei"
    );
    assert_eq!(
        fs::read_to_string(&pfad).expect("lesen gescheitert"),
        inhalt,
        "die Datei wurde ueberschrieben"
    );
}

/// Ein Feld, das KRK nicht kennt, ist in einer von Hand gepflegten Datei fast
/// immer ein Tippfehler und bekommt deshalb eine Meldung.
#[test]
fn ein_unbekanntes_feld_in_settings_toml_gilt_als_beschaedigt() {
    let (_ordner, ablage) = ablage("einstellungen-tippfehler");
    fs::write(
        ablage.pfad(Datei::Einstellungen),
        "termnal = \"com.apple.Terminal\"\n",
    )
    .expect("schreiben gescheitert");

    let geladen = geladene_einstellungen(&ablage);

    assert_eq!(geladen.wert, Einstellungen::auslieferung());
    pruefe_meldung(&ablage, Datei::Einstellungen, geladen.ersetzung, true);
}

/// H2.2: eine Nutzerdatei mit `notizordner` ergibt dessen Wert, als Text und
/// noch ungeprueft, ohne Ersetzung (Schritt 2.2 des Plans
/// `260926-1506_*_plan-home-menue-und-einstellbarer-ort.md`).
#[test]
fn eine_settings_toml_mit_notizordner_liefert_dessen_wert() {
    let (_ordner, ablage) = ablage("einstellungen-notizordner");
    let pfad = ablage.pfad(Datei::Einstellungen);
    let inhalt = "terminal = \"com.mitchellh.ghostty\"\nnotizordner = \"~/x\" # eigener Ort\n";
    fs::write(&pfad, inhalt).expect("schreiben gescheitert");

    let geladen = geladene_einstellungen(&ablage);

    assert!(!geladen.ist_ersetzt(), "{:?}", geladen.ersetzung);
    assert_eq!(geladen.wert.notizordner, Ortswert::Text("~/x".to_owned()));
    assert_eq!(geladen.wert.terminal, "com.mitchellh.ghostty");
    assert_eq!(
        fs::read_to_string(&pfad).expect("lesen gescheitert"),
        inhalt,
        "die Datei wurde ueberschrieben"
    );
}

/// H2.3 im Teil „kein Text ist kein Dateischaden“: `notizordner = 5` ergibt
/// `KeinText` mit der TOML-Schreibweise, keine Ersetzung, und `terminal` bleibt
/// der Wert der Datei. Bei `terminal` selbst bleibt ein falscher Typ ein
/// Schaden; das haelt `eine_settings_mit_falschem_typ_an_terminal_gilt_als_beschaedigt`.
#[test]
fn ein_notizordner_ohne_text_beschaedigt_settings_toml_nicht() {
    let (_ordner, ablage) = ablage("einstellungen-notizordner-zahl");
    let pfad = ablage.pfad(Datei::Einstellungen);
    let inhalt = "terminal = \"com.mitchellh.ghostty\"\nnotizordner = 5\n";
    fs::write(&pfad, inhalt).expect("schreiben gescheitert");

    let geladen = geladene_einstellungen(&ablage);

    assert!(
        !geladen.ist_ersetzt(),
        "ein Wert ohne Text ist kein Dateischaden: {:?}",
        geladen.ersetzung
    );
    assert_eq!(geladen.wert.notizordner, Ortswert::KeinText("5".to_owned()));
    assert_eq!(geladen.wert.terminal, "com.mitchellh.ghostty");
    assert_eq!(
        fs::read_to_string(&pfad).expect("lesen gescheitert"),
        inhalt,
        "die Datei wurde ueberschrieben oder beiseitegelegt"
    );
}

/// H2.1 und H2.2: die Auslieferungsfassung fuehrt den Notizordner am
/// Vorgabeort, und eine Nutzerdatei ohne den Schluessel bekommt diesen Wert.
#[test]
fn die_auslieferungsfassung_fuehrt_den_notizordner_am_vorgabeort() {
    let vorgabe = Ortswert::Text(format!("~/{ORDNERNAME}"));
    assert_eq!(Einstellungen::auslieferung().notizordner, vorgabe);

    let (_ordner, ablage) = ablage("einstellungen-notizordner-vorgabe");
    fs::write(
        ablage.pfad(Datei::Einstellungen),
        "terminal = \"com.mitchellh.ghostty\"\n",
    )
    .expect("schreiben gescheitert");
    let geladen = geladene_einstellungen(&ablage);
    assert!(!geladen.ist_ersetzt());
    assert_eq!(geladen.wert.notizordner, vorgabe);
}

// ---------------------------------------------------------------------------
// Der eine Schreibweg in settings.toml (Schritt 3.1 des Plans
// `260926-1506_*_plan-home-menue-und-einstellbarer-ort.md`)
// ---------------------------------------------------------------------------

/// Schreibt `notizordner` unter der Schreibsperre, mit einer Regel fuer
/// „derselbe Ort?“, die nie ja sagt.
fn notizordner_neu(ablage: &Ablage, wert: &str) -> Result<Schreibausgang, Schreibhindernis> {
    notizordner_mit_regel(ablage, wert, |_| false)
}

/// Schreibt `notizordner` unter der Schreibsperre, mit der mitgegebenen Regel.
fn notizordner_mit_regel(
    ablage: &Ablage,
    wert: &str,
    derselbe: impl Fn(&str) -> bool,
) -> Result<Schreibausgang, Schreibhindernis> {
    ablage
        .durchgang(|zugang| einstellungen::notizordner_schreiben(zugang, wert, derselbe))
        .expect("die Schreibsperre laesst sich nicht nehmen")
}

/// Die Bytes der Datei.
fn bytes_von(pfad: &Path) -> Vec<u8> {
    fs::read(pfad).expect("lesen gescheitert")
}

/// Der Text, den eine Probe nach dem Ersetzen erwartet: alles vor und hinter
/// dem Wertbereich Byte fuer Byte, dazwischen der neue Wert.
fn mit_ersetztem_wert(vor: &str, nach: &str, wert: &str) -> String {
    format!("{vor}{}{nach}", toml::Value::String(wert.to_owned()))
}

/// Laedt `settings.toml` ueber den gewoehnlichen Ladeweg und verlangt, dass
/// sie ohne Ersetzung laedt und den geschriebenen Wert traegt.
fn laedt_mit(ablage: &Ablage, wert: &str) -> Einstellungen {
    let geladen = geladene_einstellungen(ablage);
    assert!(!geladen.ist_ersetzt(), "{:?}", geladen.ersetzung);
    assert_eq!(geladen.wert.notizordner, Ortswert::Text(wert.to_owned()));
    geladen.wert
}

/// H3.3: die Auslieferungsfassung bekommt einen neuen Wert, und jedes Byte vor
/// und hinter dem Wertbereich bleibt; die Kommentare sind der Zweck der Datei.
#[test]
fn der_schreibweg_ersetzt_in_der_auslieferungsfassung_allein_den_wert() {
    let (_ordner, ablage) = ablage("schreiben-auslieferung");
    let _ = geladene_einstellungen(&ablage);
    let pfad = ablage.pfad(Datei::Einstellungen);
    assert_eq!(
        bytes_von(&pfad),
        einstellungen::AUSLIEFERUNGSTEXT.as_bytes()
    );

    let ausgang = notizordner_neu(&ablage, "~/Notizen");

    assert_eq!(ausgang, Ok(Schreibausgang::Geschrieben));
    let alt = format!("notizordner = \"~/{ORDNERNAME}\"");
    let (vor, nach) = einstellungen::AUSLIEFERUNGSTEXT
        .rsplit_once(&alt)
        .expect("die Auslieferungsfassung traegt den Vorgabeort");
    let erwartet = mit_ersetztem_wert(&format!("{vor}notizordner = "), nach, "~/Notizen");
    assert_eq!(String::from_utf8(bytes_von(&pfad)).unwrap(), erwartet);
    assert_eq!(
        laedt_mit(&ablage, "~/Notizen").terminal,
        Einstellungen::auslieferung().terminal
    );
}

/// H3.3 in jeder Schreibweise, die der Leser kennt: Kommentar hinter dem Wert,
/// `'…'`, `"""…"""`, der Schluessel in Anfuehrungszeichen, ein vorangestelltes
/// BOM und CRLF. Gemessen am Byte: vor und hinter dem Wertbereich ist alles,
/// wie es war, auch das Zeilenende.
#[test]
fn der_schreibweg_ersetzt_allein_den_wertbereich_in_jeder_schreibweise() {
    let faelle: [(&str, &str, &str, &str); 6] = [
        (
            "kommentar",
            "terminal = \"com.mitchellh.ghostty\"\nnotizordner = ",
            "\"~/alt\"",
            " # eigener Ort\n# Ende\n",
        ),
        (
            "einfach",
            "terminal = \"x\"\nnotizordner = ",
            "'~/alt'",
            "\n",
        ),
        (
            "dreifach",
            "terminal = \"x\"\nnotizordner = ",
            "\"\"\"~/alt\"\"\"",
            "   # drei\n",
        ),
        (
            "schluessel",
            "terminal = \"x\"\n\"notizordner\" = ",
            "\"~/alt\"",
            "\n",
        ),
        (
            "bom",
            "\u{feff}# Kopf\nterminal = \"x\"\nnotizordner = ",
            "\"~/alt\"",
            "\n",
        ),
        (
            "crlf",
            "# Kopf\r\nterminal = \"x\"\r\nnotizordner = ",
            "\"~/alt\"",
            " # hier\r\n# Ende\r\n",
        ),
    ];
    for (zweck, vor, alt, nach) in faelle {
        let (_ordner, ablage) = ablage(&format!("schreiben-{zweck}"));
        let pfad = ablage.pfad(Datei::Einstellungen);
        fs::write(&pfad, format!("{vor}{alt}{nach}")).expect("schreiben gescheitert");

        let ausgang = notizordner_neu(&ablage, "/Volumes/X/notizen");

        assert_eq!(ausgang, Ok(Schreibausgang::Geschrieben), "{zweck}");
        assert_eq!(
            String::from_utf8(bytes_von(&pfad)).unwrap(),
            mit_ersetztem_wert(vor, nach, "/Volumes/X/notizen"),
            "{zweck}"
        );
        let _ = laedt_mit(&ablage, "/Volumes/X/notizen");
    }
}

/// Ein Wert, der kein Text ist, wird ebenso ersetzt: „Ort waehlen…“ ist der
/// Weg aus `notizordner = 5`.
#[test]
fn der_schreibweg_ersetzt_einen_wert_ohne_text() {
    let (_ordner, ablage) = ablage("schreiben-keintext");
    let pfad = ablage.pfad(Datei::Einstellungen);
    fs::write(&pfad, "terminal = \"x\"\nnotizordner = 5 # falsch\n")
        .expect("schreiben gescheitert");

    assert_eq!(
        notizordner_neu(&ablage, "~/n"),
        Ok(Schreibausgang::Geschrieben)
    );
    assert_eq!(
        String::from_utf8(bytes_von(&pfad)).unwrap(),
        "terminal = \"x\"\nnotizordner = \"~/n\" # falsch\n"
    );
}

/// Fehlt der Schluessel, wird er angehaengt: die bisherigen Bytes stehen
/// unveraendert am Anfang, ein fehlender Schlussumbruch kommt zuerst.
#[test]
fn der_schreibweg_haengt_einen_fehlenden_schluessel_hinten_an() {
    let (_ordner, ablage) = ablage("schreiben-anhaengen");
    let pfad = ablage.pfad(Datei::Einstellungen);
    let bisher = "# eigener Kopf\nterminal = \"x\"";
    fs::write(&pfad, bisher).expect("schreiben gescheitert");

    assert_eq!(
        notizordner_neu(&ablage, "~/n"),
        Ok(Schreibausgang::Geschrieben)
    );
    let text = String::from_utf8(bytes_von(&pfad)).unwrap();
    let angehaengt = text
        .strip_prefix(bisher)
        .expect("die bisherigen Bytes stehen nicht mehr am Anfang");
    assert!(angehaengt.starts_with("\n\n#"), "{angehaengt:?}");
    assert!(
        angehaengt.ends_with("notizordner = \"~/n\"\n"),
        "{angehaengt:?}"
    );
    assert!(!angehaengt.contains('\r'));
    assert_eq!(laedt_mit(&ablage, "~/n").terminal, "x");
}

/// O2 der Zweitlesung: in einer Datei mit CRLF endet jede angehaengte Zeile
/// auf `\r\n`.
#[test]
fn angehaengte_zeilen_uebernehmen_das_zeilenende_der_datei() {
    let (_ordner, ablage) = ablage("schreiben-anhaengen-crlf");
    let pfad = ablage.pfad(Datei::Einstellungen);
    let bisher = "terminal = \"x\"\r\n# ohne Schlussumbruch";
    fs::write(&pfad, bisher).expect("schreiben gescheitert");

    assert_eq!(
        notizordner_neu(&ablage, "~/n"),
        Ok(Schreibausgang::Geschrieben)
    );
    let text = String::from_utf8(bytes_von(&pfad)).unwrap();
    let angehaengt = text
        .strip_prefix(bisher)
        .expect("die bisherigen Bytes stehen nicht mehr am Anfang");
    assert!(
        angehaengt.ends_with("notizordner = \"~/n\"\r\n"),
        "{angehaengt:?}"
    );
    let zeilenenden = angehaengt.matches('\n').count();
    assert!(zeilenenden >= 3, "{angehaengt:?}");
    assert_eq!(
        angehaengt.matches("\r\n").count(),
        zeilenenden,
        "ein angehaengtes Zeilenende ist kein CRLF: {angehaengt:?}"
    );
    let _ = laedt_mit(&ablage, "~/n");
}

/// Eine fehlende Datei entsteht als Auslieferungsfassung mit dem gewaehlten
/// Wert.
#[test]
fn eine_fehlende_settings_toml_entsteht_als_auslieferungsfassung_mit_dem_wert() {
    let (_ordner, ablage) = ablage("schreiben-fehlend");
    let pfad = ablage.pfad(Datei::Einstellungen);
    assert!(!pfad.exists());

    assert_eq!(
        notizordner_neu(&ablage, "~/n"),
        Ok(Schreibausgang::Geschrieben)
    );
    let alt = format!("notizordner = \"~/{ORDNERNAME}\"");
    assert_eq!(
        String::from_utf8(bytes_von(&pfad)).unwrap(),
        einstellungen::AUSLIEFERUNGSTEXT.replace(&alt, "notizordner = \"~/n\"")
    );
    let _ = laedt_mit(&ablage, "~/n");
}

/// S4 der Zweitlesung: „derselbe Ort?“ fragt den Wert, der jetzt in der Datei
/// steht; bejaht die Regel, bleibt die Datei Byte fuer Byte.
#[test]
fn ein_wert_den_die_regel_als_denselben_ort_nennt_bleibt_unveraendert() {
    let (_ordner, ablage) = ablage("schreiben-derselbe");
    let pfad = ablage.pfad(Datei::Einstellungen);
    let inhalt = "terminal = \"x\"\nnotizordner = '~/a/../n' # von Hand\n";
    fs::write(&pfad, inhalt).expect("schreiben gescheitert");
    let gefragt = std::cell::RefCell::new(Vec::new());

    let ausgang = notizordner_mit_regel(&ablage, "~/n", |alt| {
        gefragt.borrow_mut().push(alt.to_owned());
        true
    });

    assert_eq!(ausgang, Ok(Schreibausgang::Unveraendert));
    assert_eq!(gefragt.into_inner(), vec![String::from("~/a/../n")]);
    assert_eq!(bytes_von(&pfad), inhalt.as_bytes());
}

/// Eine beschaedigte Datei wird nicht geschrieben und nicht zur Seite gelegt:
/// ungueltiges TOML, ein unbekannter Schluessel, ein doppelter Schluessel,
/// `notizordner` als Punktschluessel und als Tabelle, und Bytes, die kein
/// UTF-8 sind.
#[test]
fn eine_beschaedigte_settings_toml_wird_nicht_geschrieben() {
    let faelle: [(&str, &[u8]); 6] = [
        ("toml", b"terminal = \"x\nnotizordner = \"~/a\"\n"),
        (
            "unbekannt",
            b"terminal = \"x\"\nterminl = \"y\"\nnotizordner = \"~/a\"\n",
        ),
        ("doppelt", b"notizordner = \"~/a\"\nnotizordner = \"~/b\"\n"),
        ("punkt", b"terminal = \"x\"\nnotizordner.ort = \"~/a\"\n"),
        (
            "tabelle",
            b"terminal = \"x\"\n[notizordner]\nort = \"~/a\"\n",
        ),
        ("utf8", b"terminal = \"\xff\"\n"),
    ];
    for (zweck, inhalt) in faelle {
        let (_ordner, ablage) = ablage(&format!("schreiben-kaputt-{zweck}"));
        let pfad = ablage.pfad(Datei::Einstellungen);
        fs::write(&pfad, inhalt).expect("schreiben gescheitert");

        let ausgang = notizordner_neu(&ablage, "~/n");

        assert!(
            matches!(ausgang, Err(Schreibhindernis::Beschaedigt(_))),
            "{zweck}: {ausgang:?}"
        );
        assert_eq!(bytes_von(&pfad), inhalt, "{zweck}");
        assert!(
            !beiseitepfad(&ablage, Datei::Einstellungen).exists(),
            "{zweck}: der Schreibweg hat etwas zur Seite gelegt"
        );
        let meldung = ausgang.unwrap_err().meldung();
        assert!(meldung.contains("berichtigen"), "{zweck}: {meldung}");
    }
}

/// S3 der Zweitlesung: eine `settings.toml`, die ein Verweis auf eine Datei
/// ist, wird nicht ersetzt; sie bleibt ein Verweis, ihr Ziel bleibt Byte fuer
/// Byte, und die Meldung gibt die Zeile zum Eintragen von Hand mit.
#[test]
fn eine_verknuepfte_settings_toml_wird_nicht_ersetzt() {
    let (ordner, ablage) = ablage("schreiben-verweis");
    let inhalt = "terminal = \"x\"\nnotizordner = \"~/a\"\n";
    let ziel = ordner.datei("gepflegt.toml", inhalt);
    let pfad = ablage.pfad(Datei::Einstellungen);
    std::os::unix::fs::symlink(&ziel, &pfad).expect("Verweis laesst sich nicht anlegen");

    let ausgang = notizordner_neu(&ablage, "~/Notizen mit \"Zeichen\"");

    let Err(Schreibhindernis::Verweis(zeile)) = &ausgang else {
        panic!("kein Verweis: {ausgang:?}");
    };
    let gelesen: toml::Table = toml::from_str(zeile).expect("die Zeile ist kein gueltiges TOML");
    assert_eq!(
        gelesen.get("notizordner"),
        Some(&toml::Value::String("~/Notizen mit \"Zeichen\"".to_owned())),
        "die Zeile zum Eintragen nennt einen anderen Wert: {zeile}"
    );
    assert!(
        ausgang
            .clone()
            .unwrap_err()
            .meldung()
            .contains(zeile.as_str())
    );
    assert!(
        fs::symlink_metadata(&pfad)
            .expect("der Verweis ist fort")
            .file_type()
            .is_symlink(),
        "der Verweis ist eine gewoehnliche Datei geworden"
    );
    assert_eq!(bytes_von(&ziel), inhalt.as_bytes());
}

/// Ein verwaister Verweis ergibt ebenso `Verweis`, und nichts wird angelegt,
/// weder an der Stelle noch am Ziel.
#[test]
fn ein_verwaister_verweis_ergibt_ebenso_verweis_und_legt_nichts_an() {
    let (ordner, ablage) = ablage("schreiben-verwaist");
    let ziel = ordner.unter("fehlt.toml");
    let pfad = ablage.pfad(Datei::Einstellungen);
    std::os::unix::fs::symlink(&ziel, &pfad).expect("Verweis laesst sich nicht anlegen");

    let ausgang = notizordner_neu(&ablage, "~/n");

    assert!(
        matches!(ausgang, Err(Schreibhindernis::Verweis(_))),
        "{ausgang:?}"
    );
    assert!(!ziel.exists(), "das Ziel ist angelegt worden");
    assert!(
        fs::symlink_metadata(&pfad)
            .expect("der Verweis ist fort")
            .file_type()
            .is_symlink()
    );
}

/// Ein Ordner an der Stelle ist nicht lesbar und wird nicht angefasst.
#[test]
fn ein_ordner_an_der_stelle_von_settings_toml_ist_nicht_lesbar() {
    let (_ordner, ablage) = ablage("schreiben-ordner");
    let pfad = ablage.pfad(Datei::Einstellungen);
    fs::create_dir(&pfad).expect("Ordner laesst sich nicht anlegen");

    let ausgang = notizordner_neu(&ablage, "~/n");

    assert!(
        matches!(ausgang, Err(Schreibhindernis::NichtLesbar(_))),
        "{ausgang:?}"
    );
    assert!(pfad.is_dir());
}

/// Ein Wert mit `"` und `\` kommt ueber den gewoehnlichen Ladeweg unveraendert
/// zurueck.
#[test]
fn ein_wert_mit_anfuehrungszeichen_und_rueckstrich_kommt_unveraendert_zurueck() {
    let (_ordner, ablage) = ablage("schreiben-zeichen");
    let _ = geladene_einstellungen(&ablage);
    let wert = "/Volumes/A \"B\"/C\\D";

    assert_eq!(
        notizordner_neu(&ablage, wert),
        Ok(Schreibausgang::Geschrieben)
    );
    let _ = laedt_mit(&ablage, wert);
}

/// Laesst sich die Datei nicht anlegen, sagt KRK das, statt still weiterzulaufen.
///
/// Der Ablageordner verschwindet zwischen Oeffnen und Laden. Das ist der eine
/// Weg, der ohne entzogene Rechte auskommt und deshalb unabhaengig davon
/// laeuft, unter welchem Benutzer die Pruefung startet.
#[test]
fn eine_nicht_anlegbare_settings_toml_meldet_sich() {
    let ordner = Pruefordner::neu("einstellungen-nicht-anlegbar");
    let wurzel = ordner.pfad().join("KRK");
    let ablage = Ablage::oeffnen(Ablageort::an(&wurzel)).expect("Ablage laesst sich nicht oeffnen");
    fs::remove_dir_all(&wurzel).expect("der Ablageordner laesst sich nicht entfernen");

    let geladen = geladene_einstellungen(&ablage);

    assert_eq!(geladen.wert, Einstellungen::auslieferung());
    let ersetzung = geladen
        .ersetzung
        .expect("die gescheiterte Anlage wurde nicht gemeldet");
    assert!(
        matches!(ersetzung.grund, Grund::NichtAnlegbar(_)),
        "{ersetzung:?}"
    );
    let text = ersetzung.to_string();
    assert!(
        text.contains("settings.toml"),
        "die Meldung benennt die Datei nicht: {text}"
    );
}

// ---------------------------------------------------------------------------
// Die von Hand gepflegten Leseprofile (C1 der Runde 16)
// ---------------------------------------------------------------------------

/// Der erste Start legt `readers.toml` Byte fuer Byte an (C1.1), der zweite
/// laesst eine vom Nutzer geschriebene Datei liegen (C1.2).
///
/// **Verglichen wird gegen [`leseprofile::AUSLIEFERUNGSTEXT`] und nicht ueber
/// eine Zaehlung von Kommentarzeilen.** C1.1 sagt „Byte fuer Byte", und eine
/// Zaehlung liesse eine Anlage durchgehen, die die Datei umschreibt und dabei
/// genug Kommentarzeilen stehen laesst. Die Vorlage
/// [`eine_fehlende_settings_toml_liefert_die_vorbelegung_und_entsteht_mit_kommentaren`]
/// zaehlt nur deshalb, weil sie aelter ist als diese Zusage.
///
/// **Gelesen wird, was angelegt wurde**, und das ist die erste Abweichung aus
/// dem Kopf von `krk_core::ablage::leseprofile`: die Anlage steht vor dem
/// Lesen, also arbeitet schon die Sitzung, die die Datei anlegt, mit deren
/// Profilen. Ohne diese Zusicherung bliebe der erste Start ohne Profil,
/// und niemand bemerkte es.
///
/// Der zweite Teil ist der **veraenderte** Fall aus C1.2. Den leergeraeumten
/// prueft [`eine_leere_datei_meldet_bei_den_drei_von_hand_gepflegten_nichts`]
/// und er steht hier nicht ein zweites Mal.
#[test]
fn eine_fehlende_readers_toml_entsteht_byteweise_und_bleibt_beim_zweiten_start_liegen() {
    let (_ordner, ablage) = ablage("leseprofile-erststart");
    let pfad = ablage.pfad(Datei::Leser);
    assert!(!pfad.exists(), "readers.toml steht schon vorher");

    let (geladen, meldungen) = geladene_leseprofile_mit_meldungen(&ablage);

    assert!(
        !geladen.ist_ersetzt(),
        "eine fehlende Datei ist der erste Start und keine Meldung wert"
    );
    assert!(
        meldungen.is_empty(),
        "die angelegte Datei wird beanstandet: {meldungen:?}"
    );
    assert_eq!(
        geladen.wert.zahl(),
        profilbloecke(leseprofile::AUSLIEFERUNGSTEXT),
        "der erste Start arbeitet nicht mit allen mitgelieferten Profilen"
    );
    assert_eq!(
        fs::read_to_string(&pfad).expect("readers.toml ist nicht entstanden"),
        leseprofile::AUSLIEFERUNGSTEXT,
        "die angelegte Datei ist nicht Byte fuer Byte die Auslieferungsfassung"
    );

    // Der zweite Start findet eine gueltige, vom Nutzer geschriebene Datei vor,
    // liest deren Profil und schreibt sie nicht noch einmal.
    fs::write(&pfad, LESEPROFILTEXT).expect("schreiben gescheitert");
    let (wieder, meldungen) = geladene_leseprofile_mit_meldungen(&ablage);

    assert!(
        !wieder.ist_ersetzt(),
        "eine gueltige Nutzerdatei gilt als ersetzt: {:?}",
        wieder.ersetzung
    );
    assert!(
        meldungen.is_empty(),
        "die Nutzerdatei wird beanstandet: {meldungen:?}"
    );
    let namen: Vec<&str> = wieder.wert.iter().map(Profil::name).collect();
    assert_eq!(
        namen,
        ["eigener Ordner"],
        "der zweite Start liest nicht das Profil der Nutzerdatei"
    );
    assert_eq!(
        fs::read_to_string(&pfad).expect("lesen gescheitert"),
        LESEPROFILTEXT,
        "die vorhandene Datei wurde ueberschrieben"
    );
}

/// Laesst sich `readers.toml` nicht anlegen, sagt KRK das, statt still ohne
/// Profile weiterzulaufen (C1.7).
///
/// Derselbe Weg wie bei [`eine_nicht_anlegbare_settings_toml_meldet_sich`]:
/// der Ablageordner verschwindet zwischen Oeffnen und Laden, und damit kommt
/// die Probe ohne entzogene Rechte aus und laeuft unter jedem Benutzer.
///
/// **Der Ausgang ist ein anderer als dort, und das ist die zweite Abweichung
/// aus dem Kopf von `krk_core::ablage::leseprofile`:** bei den Einstellungen
/// springt die Auslieferungsfassung ein, hier bleibt es bei **keinem** Profil.
/// Ohne diese Zusicherung stuende die Abweichung nur in der Prosa, und ein
/// spaeterer Griff zur Auslieferungsfassung an dieser Stelle bliebe unbemerkt.
#[test]
fn eine_nicht_anlegbare_readers_toml_meldet_sich() {
    let ordner = Pruefordner::neu("leseprofile-nicht-anlegbar");
    let wurzel = ordner.pfad().join("KRK");
    let ablage = Ablage::oeffnen(Ablageort::an(&wurzel)).expect("Ablage laesst sich nicht oeffnen");
    fs::remove_dir_all(&wurzel).expect("der Ablageordner laesst sich nicht entfernen");

    let (geladen, meldungen) = geladene_leseprofile_mit_meldungen(&ablage);

    assert_eq!(
        geladen.wert.zahl(),
        0,
        "die Auslieferungsfassung ist an die Stelle der nicht angelegten Datei getreten"
    );
    assert!(
        meldungen.is_empty(),
        "eine nicht anlegbare Datei traegt kein abgewiesenes Profil: {meldungen:?}"
    );
    let ersetzung = geladen
        .ersetzung
        .expect("die gescheiterte Anlage wurde nicht gemeldet");
    assert!(
        matches!(ersetzung.grund, Grund::NichtAnlegbar(_)),
        "{ersetzung:?}"
    );
    let text = ersetzung.to_string();
    assert!(
        text.contains("readers.toml"),
        "die Meldung benennt die Datei nicht: {text}"
    );
}

/// Eine `readers.toml`, die dasteht und sich nicht lesen laesst, ergibt
/// `Grund::NichtLesbar` und kein Profil (C1.6, erste Haelfte).
///
/// Die beschaedigte Haelfte von C1.6 nimmt
/// [`jede_toml_datei_wird_bei_beschaedigung_zur_seite_gelegt`] ueber
/// [`toml_dateien`] mit; die nicht lesbare kann keine Probe ueber alle fuenf
/// mitnehmen, denn der Ordner an der Stelle der Datei laesst sich nur je
/// Datei setzen. Die zwei vorhandenen Proben zu [`Grund::NichtLesbar`] nehmen
/// `bookmarks.toml` und `session.toml`; ohne diese hier stuende die erste
/// Haelfte von C1.6 fuer `readers.toml` nirgends.
#[test]
fn eine_nicht_lesbare_readers_toml_ergibt_kein_profil_und_eine_meldung() {
    let (_ordner, ablage) = ablage("leseprofile-nichtlesbar");

    // Ein Ordner an der Stelle der Datei. Das Lesen scheitert damit mit einem
    // anderen Fehler als "nicht vorhanden", und zwar unabhaengig davon, unter
    // welchem Benutzer die Pruefung laeuft; ein entzogenes Leserecht taete
    // dasselbe, aber nicht fuer root.
    fs::create_dir(ablage.pfad(Datei::Leser)).expect("Ordner laesst sich nicht anlegen");

    let (geladen, meldungen) = geladene_leseprofile_mit_meldungen(&ablage);

    assert_eq!(
        geladen.wert.zahl(),
        0,
        "eine nicht lesbare readers.toml ergibt ein Profil"
    );
    assert!(
        meldungen.is_empty(),
        "eine nicht lesbare Datei traegt kein abgewiesenes Profil: {meldungen:?}"
    );
    pruefe_meldung(&ablage, Datei::Leser, geladen.ersetzung, false);
}

// ---------------------------------------------------------------------------
// Gebuendeltes Schreiben des Sitzungszustands
// ---------------------------------------------------------------------------

/// Merkt einen Stand vor, unter der Schreibsperre.
///
/// Die drei Schreibwege des [`Sitzungsschreiber`]s nehmen seit der Runde 7
/// einen `Zugang` entgegen; diese drei Helfer halten die Proben lesbar, ohne
/// eine Hintertuer an der Sperre vorbei zu bauen. Sie liefern, ob geschrieben
/// wurde, so wie die Methoden es tun.
fn vorgemerkt(
    schreiber: &mut Sitzungsschreiber,
    ablage: &Ablage,
    sitzung: Sitzung,
    jetzt: Instant,
) -> bool {
    ablage
        .durchgang(|zugang| schreiber.vormerken(sitzung, jetzt, zugang))
        .expect("die Schreibsperre laesst sich nicht nehmen")
        .expect("schreiben gescheitert")
}

/// Traegt einen liegengebliebenen Stand nach, unter der Schreibsperre.
fn abgeglichen(schreiber: &mut Sitzungsschreiber, ablage: &Ablage, jetzt: Instant) -> bool {
    ablage
        .durchgang(|zugang| schreiber.abgleichen(jetzt, zugang))
        .expect("die Schreibsperre laesst sich nicht nehmen")
        .expect("schreiben gescheitert")
}

/// Schreibt den letzten Stand beim Beenden, unter der Schreibsperre.
fn beendet(schreiber: &mut Sitzungsschreiber, ablage: &Ablage, jetzt: Instant) -> bool {
    ablage
        .durchgang(|zugang| schreiber.beenden(jetzt, zugang))
        .expect("die Schreibsperre laesst sich nicht nehmen")
        .expect("schreiben gescheitert")
}

/// Ein Sitzungsschreiber samt dem Recht, das ihn entstehen laesst.
///
/// Seit der Runde 7 verlangt [`Sitzungsschreiber::neu`] ein gehaltenes
/// [`Sitzungsrecht`] (C3.9). Das Recht kommt deshalb mit zurueck und bleibt in
/// der Probe so lange gebunden wie der Schreiber — genau wie im Betrieb, wo es
/// der Anwendungsdelegierte bis zum Prozessende haelt. Ein frischer
/// Pruefordner ist immer frei, der Versuch scheitert hier also nie.
fn schreiber_mit_recht(ablage: &Ablage) -> (Sitzungsrecht, Sitzungsschreiber) {
    let recht =
        Sitzungsrecht::nehmen(ablage.ort()).expect("das Sitzungsrecht laesst sich nicht nehmen");
    let schreiber =
        Sitzungsschreiber::neu(&recht).expect("im frischen Pruefordner haelt niemand das Recht");
    (recht, schreiber)
}

fn gelesene_sitzung(ablage: &Ablage) -> Sitzung {
    let geladen: Geladen<Sitzung> = geladen(ablage, Datei::Sitzung);
    assert!(!geladen.ist_ersetzt(), "session.toml ist beschaedigt");
    geladen.wert
}

#[test]
fn der_takt_ist_zwei_sekunden() {
    assert_eq!(SITZUNGSTAKT, Duration::from_secs(2));
}

#[test]
fn der_sitzungsschreiber_buendelt_auf_hoechstens_zwei_sekunden() {
    let (_ordner, ablage) = ablage("takt");
    let (_recht, mut schreiber) = schreiber_mit_recht(&ablage);
    let start = Instant::now();

    let erste = beispielsitzung();
    assert!(
        vorgemerkt(&mut schreiber, &ablage, erste.clone(), start),
        "der erste Stand soll sofort auf die Platte"
    );
    assert_eq!(gelesene_sitzung(&ablage), erste);
    assert!(!schreiber.steht_aus());

    let mut zweite = erste.clone();
    zweite.aktiv = Fensterseite::Links;
    let mut dritte = zweite.clone();
    dritte.breiten.vorschau = Some(240.0);

    for (stand, versatz) in [(&zweite, 500u64), (&dritte, 1_999)] {
        assert!(
            !vorgemerkt(
                &mut schreiber,
                &ablage,
                stand.clone(),
                start + Duration::from_millis(versatz)
            ),
            "nach {versatz} ms darf noch nicht geschrieben werden"
        );
    }
    assert!(schreiber.steht_aus(), "der Stand ist nicht vorgemerkt");
    assert_eq!(
        gelesene_sitzung(&ablage),
        erste,
        "auf der Platte steht nicht mehr der erste Stand"
    );

    // Nach dem Takt geht der letzte vorgemerkte Stand raus, und nur er: die
    // beiden Zwischenstaende sind gebuendelt und nicht einzeln geschrieben.
    assert!(vorgemerkt(
        &mut schreiber,
        &ablage,
        dritte.clone(),
        start + Duration::from_millis(2_000)
    ));
    assert_eq!(gelesene_sitzung(&ablage), dritte);
    assert!(!schreiber.steht_aus());
}

#[test]
fn ein_liegengebliebener_stand_geht_ueber_den_takt_hinaus() {
    let (_ordner, ablage) = ablage("abgleich");
    let (_recht, mut schreiber) = schreiber_mit_recht(&ablage);
    let start = Instant::now();

    let erste = beispielsitzung();
    vorgemerkt(&mut schreiber, &ablage, erste.clone(), start);

    let mut zweite = erste.clone();
    zweite.aktiv = Fensterseite::Links;
    vorgemerkt(
        &mut schreiber,
        &ablage,
        zweite.clone(),
        start + Duration::from_millis(10),
    );

    // Ohne weitere Aenderung: der Takt allein traegt den Stand nach.
    assert!(!abgeglichen(
        &mut schreiber,
        &ablage,
        start + Duration::from_millis(1_000)
    ));
    assert!(abgeglichen(
        &mut schreiber,
        &ablage,
        start + Duration::from_secs(3)
    ));
    assert_eq!(gelesene_sitzung(&ablage), zweite);

    // Und ohne vorgemerkten Stand tut der Takt nichts.
    assert!(!abgeglichen(
        &mut schreiber,
        &ablage,
        start + Duration::from_secs(9)
    ));
}

#[test]
fn beim_beenden_wird_der_letzte_stand_genau_einmal_geschrieben() {
    let (_ordner, ablage) = ablage("beenden");
    let (_recht, mut schreiber) = schreiber_mit_recht(&ablage);
    let start = Instant::now();

    let erste = beispielsitzung();
    vorgemerkt(&mut schreiber, &ablage, erste.clone(), start);

    let mut letzte = erste.clone();
    letzte.fenster_mut(Fensterseite::Links).aktiver_tab = 0;
    assert!(
        !vorgemerkt(
            &mut schreiber,
            &ablage,
            letzte.clone(),
            start + Duration::from_millis(100)
        ),
        "der Takt ist noch nicht abgelaufen"
    );

    // Das Beenden schreibt ohne Ruecksicht auf den Takt.
    assert!(beendet(
        &mut schreiber,
        &ablage,
        start + Duration::from_millis(101)
    ));
    assert_eq!(gelesene_sitzung(&ablage), letzte);

    // Und ein zweites Mal beenden schreibt nicht noch einmal.
    assert!(!beendet(
        &mut schreiber,
        &ablage,
        start + Duration::from_millis(102)
    ));
}

// ---------------------------------------------------------------------------
// Atomares Schreiben
// ---------------------------------------------------------------------------

#[test]
fn die_nachbardatei_liegt_neben_dem_ziel_und_verschwindet_nach_dem_umbenennen() {
    let ordner = Pruefordner::neu("nachbar");
    let ziel = ordner.pfad().join("session.toml");
    fs::write(&ziel, "alt = true\n").expect("schreiben gescheitert");

    let nachbar = atomar::nachbarpfad(&ziel).expect("kein Nachbarpfad");
    assert_eq!(nachbar.parent(), ziel.parent());
    assert_eq!(
        nachbar.file_name().and_then(|name| name.to_str()),
        Some("session.toml.neu")
    );

    let vorbereitet = atomar::vorbereiten(&ziel, &mut "neu = true\n".as_bytes())
        .expect("vorbereiten gescheitert");
    assert!(vorbereitet.nachbarpfad().is_file());
    assert_eq!(
        fs::read_to_string(&ziel).expect("lesen gescheitert"),
        "alt = true\n",
        "das Ziel ist vor dem Umbenennen schon veraendert"
    );

    vorbereitet.umbenennen().expect("umbenennen gescheitert");
    assert_eq!(
        fs::read_to_string(&ziel).expect("lesen gescheitert"),
        "neu = true\n"
    );
    assert!(!nachbar.exists(), "die Nachbardatei liegt noch da");
}

#[test]
fn eine_fallengelassene_nachbardatei_raeumt_sich_ab() {
    let ordner = Pruefordner::neu("fallen");
    let ziel = ordner.pfad().join("session.toml");
    fs::write(&ziel, "alt = true\n").expect("schreiben gescheitert");
    let nachbar = atomar::nachbarpfad(&ziel).expect("kein Nachbarpfad");

    drop(
        atomar::vorbereiten(&ziel, &mut "neu = true\n".as_bytes())
            .expect("vorbereiten gescheitert"),
    );

    assert!(!nachbar.exists(), "die Nachbardatei liegt noch da");
    assert_eq!(
        fs::read_to_string(&ziel).expect("lesen gescheitert"),
        "alt = true\n"
    );
}

// ---------------------------------------------------------------------------
// Die Rechte der Zieldatei
// ---------------------------------------------------------------------------

/// Die Rechtebits eines Pfades, ohne den Dateityp und ohne die Sonderbits.
///
/// Dieselbe Maske, die `atomar::vorbereiten` anlegt; steht sie hier ein zweites
/// Mal als Zahl, laufen Probe und Code auseinander, sobald eine der beiden
/// Seiten sie aendert. Die Probe greift deshalb auf die Konstante des Kerns zu.
fn rechte(pfad: &Path) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    fs::metadata(pfad)
        .expect("kein Zugriff auf die Rechte")
        .permissions()
        .mode()
        & atomar::RECHTEMASKE
}

/// Setzt die Rechte eines Pfades.
fn rechte_setzen(pfad: &Path, modus: u32) {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(pfad, fs::Permissions::from_mode(modus)).expect("chmod gescheitert");
}

/// Ein ausfuehrbares Script bleibt nach dem Sichern ausfuehrbar.
///
/// **Der schwerere der beiden gemeldeten Faelle.** Vor dem 260905 legte
/// `vorbereiten` die Nachbardatei mit `fs::File::create` an, also mit
/// `0666 & ~umask`, und das `rename` setzte diesen Modus an die Stelle des
/// Ziels: ein `755`-Script stand danach auf `644` und lief nicht mehr.
#[test]
fn das_atomare_schreiben_erhaelt_das_ausfuehrungsrecht() {
    let ordner = Pruefordner::neu("rechte-755");
    let ziel = ordner.pfad().join("start.sh");
    fs::write(&ziel, "#!/bin/sh\necho alt\n").expect("schreiben gescheitert");
    rechte_setzen(&ziel, 0o755);

    atomar::schreiben(&ziel, &mut "#!/bin/sh\necho neu\n".as_bytes())
        .expect("schreiben gescheitert");

    assert_eq!(
        fs::read_to_string(&ziel).expect("lesen gescheitert"),
        "#!/bin/sh\necho neu\n"
    );
    assert_eq!(
        rechte(&ziel),
        0o755,
        "das Ausfuehrungsrecht ist beim Sichern verlorengegangen"
    );
}

/// Eine eng gestellte Datei bleibt eng gestellt.
///
/// Der gefilte Fall: `600` stand nach dem Sichern auf `644` und war damit fuer
/// jeden Nutzer des Geraetes lesbar.
#[test]
fn das_atomare_schreiben_weitet_enge_rechte_nicht_auf() {
    let ordner = Pruefordner::neu("rechte-600");
    let ziel = ordner.pfad().join("geheim.txt");
    fs::write(&ziel, "alt\n").expect("schreiben gescheitert");
    rechte_setzen(&ziel, 0o600);

    atomar::schreiben(&ziel, &mut "neu\n".as_bytes()).expect("schreiben gescheitert");

    assert_eq!(
        fs::read_to_string(&ziel).expect("lesen gescheitert"),
        "neu\n"
    );
    assert_eq!(
        rechte(&ziel),
        0o600,
        "die engen Rechte sind beim Sichern aufgeweitet worden"
    );
}

/// Ein Ziel, das es noch nicht gibt, bekommt die Vorgaberechte des Prozesses.
///
/// Eine neu angelegte Datei hat keine Rechte zu erben; dann gilt, was vorher
/// galt. Verglichen wird gegen eine im selben Ordner frisch geschriebene Datei
/// statt gegen eine Zahl: die Vorgabe haengt an der `umask` der Sitzung, und
/// eine Zahl hier machte die Probe von der Umgebung des Laufs abhaengig.
#[test]
fn ein_noch_nicht_bestehendes_ziel_bekommt_die_vorgaberechte() {
    let ordner = Pruefordner::neu("rechte-neu");
    let vergleich = ordner.pfad().join("vergleich.txt");
    fs::write(&vergleich, "x\n").expect("schreiben gescheitert");

    let ziel = ordner.pfad().join("frisch.txt");
    atomar::schreiben(&ziel, &mut "neu\n".as_bytes()).expect("schreiben gescheitert");

    assert_eq!(rechte(&ziel), rechte(&vergleich));
}

/// Die Nachbardatei traegt die Rechte des Ziels, bevor der Inhalt in sie
/// flieszt.
///
/// **Die Reihenfolge ist der Gegenstand dieser Probe und keine Feinheit.**
/// Stuende die Uebernahme erst vor dem `rename`, so laege der Inhalt einer
/// `600`-Datei fuer die Dauer des Schreibens unter `644` neben ihr — bei einer
/// grossen Datei sind das keine Mikrosekunden. Die Zusage prueft sich in der
/// Luecke, die [`atomar::vorbereiten`] genau dafuer offenlaesst.
#[test]
fn die_nachbardatei_traegt_die_rechte_des_ziels_schon_vor_dem_umbenennen() {
    let ordner = Pruefordner::neu("rechte-luecke");
    let ziel = ordner.pfad().join("geheim.txt");
    fs::write(&ziel, "alt\n").expect("schreiben gescheitert");
    rechte_setzen(&ziel, 0o600);

    let vorbereitet =
        atomar::vorbereiten(&ziel, &mut "neu\n".as_bytes()).expect("vorbereiten gescheitert");
    assert_eq!(
        rechte(vorbereitet.nachbarpfad()),
        0o600,
        "die Nachbardatei liegt offener da als das Ziel"
    );
    vorbereitet.umbenennen().expect("umbenennen gescheitert");
}

/// Eine liegengebliebene Nachbardatei ohne Schreibrecht haelt den naechsten
/// Lauf nicht auf.
///
/// **Diese Probe gehoert zur Rechteuebernahme und nicht zum Aufraeumen.** Seit
/// die Nachbardatei die Rechte des Ziels traegt, kann ein Absturz eine
/// Nachbardatei ohne Schreibrecht hinterlassen — bei einem `444`-Ziel etwa —,
/// und `fs::File::create` scheitert an einer solchen Datei mit `EACCES`. Ohne
/// das Abraeumen vor dem Anlegen waere jedes weitere Sichern dieser Datei
/// blockiert, bis der Nutzer den Nachbarn von Hand entfernt.
#[test]
fn eine_liegengebliebene_nachbardatei_ohne_schreibrecht_blockiert_nicht() {
    let ordner = Pruefordner::neu("rechte-rest");
    let ziel = ordner.pfad().join("nurlesen.txt");
    fs::write(&ziel, "alt\n").expect("schreiben gescheitert");
    rechte_setzen(&ziel, 0o444);

    let nachbar = atomar::nachbarpfad(&ziel).expect("kein Nachbarpfad");
    fs::write(&nachbar, "rest\n").expect("schreiben gescheitert");
    rechte_setzen(&nachbar, 0o444);

    atomar::schreiben(&ziel, &mut "neu\n".as_bytes()).expect("schreiben gescheitert");

    assert_eq!(
        fs::read_to_string(&ziel).expect("lesen gescheitert"),
        "neu\n"
    );
    assert_eq!(rechte(&ziel), 0o444);
    assert!(!nachbar.exists(), "die Nachbardatei liegt noch da");
}

// ---------------------------------------------------------------------------
// Die Pruefung mit eigenem Prozess
// ---------------------------------------------------------------------------

/// Die Umgebungsvariable, die die Abbruch-Kindprobe beauftragt. Ihr Wert ist
/// die Zieldatei.
const AUFTRAG_ABBRUCH: &str = "KRK_PROBE_ABBRUCH";

/// Der Inhalt, den das sterbende Kind schreibt.
const KINDINHALT: &str = "# vom Kind geschrieben, nie umbenannt\naktiv = \"rechts\"\n";

/// Das Signal, mit dem `std::process::abort` den Prozess beendet.
const SIGABRT: i32 = 6;

/// Startet dieselbe Testdatei noch einmal und laesst genau eine Kindprobe
/// laufen.
fn kindprobe(name: &str, auftrag: &str, wert: &Path) -> Output {
    let selbst = std::env::current_exe().expect("die Testdatei kennt ihren Pfad nicht");
    Command::new(selbst)
        .args(["--exact", "--ignored", "--nocapture", "--test-threads", "1"])
        .arg(name)
        .env(auftrag, wert)
        .output()
        .expect("die Kindprobe laesst sich nicht starten")
}

#[test]
fn ein_abbruch_zwischen_schreiben_und_umbenennen_laesst_die_alte_datei_unveraendert() {
    let (_ordner, ablage) = ablage("abbruch");
    let ziel = ablage.pfad(Datei::Sitzung);
    let alt = beispielsitzung();
    gesichert(&ablage, Datei::Sitzung, &alt).expect("schreiben gescheitert");
    let alter_text = fs::read_to_string(&ziel).expect("lesen gescheitert");

    let ergebnis = kindprobe(
        "kind_stirbt_zwischen_schreiben_und_umbenennen",
        AUFTRAG_ABBRUCH,
        &ziel,
    );

    // Das Kind ist wirklich gestorben, und zwar mitten im Lauf.
    use std::os::unix::process::ExitStatusExt;
    assert_eq!(
        ergebnis.status.signal(),
        Some(SIGABRT),
        "das Kind ist nicht abgestuerzt, sondern zurueckgekehrt: {:?}\n{}",
        ergebnis.status,
        String::from_utf8_lossy(&ergebnis.stderr)
    );

    // Es war ueber das Schreiben hinaus: die Nachbardatei traegt seinen Inhalt,
    // und `Drop` hat sie nicht abgeraeumt, weil ein Absturz kein `Drop` kennt.
    // Ohne diese Zusicherung traege die Pruefung nur den Namen des Falls: sie
    // koennte auch bestehen, wenn das Kind vor dem Schreiben gestorben waere.
    let nachbar = atomar::nachbarpfad(&ziel).expect("kein Nachbarpfad");
    assert!(
        nachbar.is_file(),
        "das Kind ist gestorben, bevor es geschrieben hat"
    );
    assert_eq!(
        fs::read_to_string(&nachbar).expect("lesen gescheitert"),
        KINDINHALT
    );

    // Und das Ziel ist Byte fuer Byte das alte.
    assert_eq!(
        fs::read_to_string(&ziel).expect("lesen gescheitert"),
        alter_text
    );
    assert_eq!(gelesene_sitzung(&ablage), alt);

    // Die liegengebliebene Nachbardatei stoert den naechsten Lauf nicht.
    let mut neu = alt.clone();
    neu.aktiv = Fensterseite::Links;
    gesichert(&ablage, Datei::Sitzung, &neu).expect("schreiben gescheitert");
    assert_eq!(gelesene_sitzung(&ablage), neu);
    assert!(
        !nachbar.exists(),
        "der naechste Schreibvorgang hat die Nachbardatei nicht mitgenommen"
    );
}

#[test]
#[ignore = "Kindprobe, vom Elternteil ueber KRK_PROBE_ABBRUCH gestartet"]
fn kind_stirbt_zwischen_schreiben_und_umbenennen() {
    let Some(ziel) = std::env::var_os(AUFTRAG_ABBRUCH) else {
        return;
    };
    let vorbereitet = atomar::vorbereiten(Path::new(&ziel), &mut KINDINHALT.as_bytes())
        .expect("vorbereiten gescheitert");
    assert!(vorbereitet.nachbarpfad().is_file());

    // Genau hier liegt die Luecke: geschrieben ist, umbenannt ist nicht.
    // `abort` fuehrt kein `Drop` aus und laesst dem Prozess keine Gelegenheit
    // aufzuraeumen; das ist der Absturz, den die Zusage meint.
    std::process::abort();
}

// ---------------------------------------------------------------------------
// Zwei Schreiber an einem Ziel ohne Sperre (`schreiben_je_vorgang`)
// ---------------------------------------------------------------------------

/// Ein Leser, der vor jedem Stueck etwas tut: so steht die Probe genau zwischen
/// zwei Stuecken einer halb geschriebenen Nachbardatei.
struct Haltestellen<'a, F: FnMut(usize) -> std::io::Result<()>> {
    rest: &'a [u8],
    stueck: usize,
    davor: F,
}

impl<F: FnMut(usize) -> std::io::Result<()>> std::io::Read for Haltestellen<'_, F> {
    fn read(&mut self, puffer: &mut [u8]) -> std::io::Result<usize> {
        (self.davor)(self.stueck)?;
        self.stueck += 1;
        let menge = self.rest.len().min(puffer.len()).min(1000);
        let (jetzt, rest) = self.rest.split_at(menge);
        puffer[..menge].copy_from_slice(jetzt);
        self.rest = rest;
        Ok(menge)
    }
}

/// Benennt der eine Schreiber um, waehrend der andere mitten in seiner
/// Nachbardatei steht, traegt das Ziel die ganze Datei des ersten: an jeder
/// Stelle, an der der zweite danach sterben oder an einem vollen Datentraeger
/// scheitern kann. Mit einem gemeinsamen Nachbarnamen stuende dort die halbe des
/// zweiten.
#[test]
fn ein_zweiter_schreiber_bringt_nie_eine_halbe_datei_an_das_ziel() {
    let alt = vec![b'x'; 5000];
    let erste = vec![b'a'; 5000];
    let zweite = vec![b'b'; 5000];
    for umbenennen_bei in 0..6 {
        for bricht_ab in [false, true] {
            let ordner = Pruefordner::neu("zwei-schreiber");
            let ziel = ordner.pfad().join("secrets.txt");
            fs::write(&ziel, &alt).expect("schreiben gescheitert");
            let mut fertig = Some(
                atomar::vorbereiten_je_vorgang(&ziel, &mut erste.as_slice())
                    .expect("vorbereiten gescheitert"),
            );
            let mut quelle = Haltestellen {
                rest: &zweite,
                stueck: 0,
                davor: |stueck| {
                    if stueck == umbenennen_bei {
                        fertig
                            .take()
                            .expect("einmal")
                            .umbenennen()
                            .expect("der erste benennt seine eigene Datei um");
                    }
                    let soll = if stueck < umbenennen_bei {
                        &alt
                    } else {
                        &erste
                    };
                    assert!(
                        fs::read(&ziel).expect("lesen gescheitert") == *soll,
                        "vor Stueck {stueck} steht am Ziel keine ganze Datei"
                    );
                    if bricht_ab && stueck == 5 {
                        return Err(std::io::Error::other("Datentraeger voll"));
                    }
                    Ok(())
                },
            };
            let ausgang = atomar::schreiben_je_vorgang(&ziel, &mut quelle);
            assert_eq!(ausgang.is_err(), bricht_ab);
            let soll = if bricht_ab { &erste } else { &zweite };
            assert!(fs::read(&ziel).expect("lesen gescheitert") == *soll);
            assert_eq!(dateinamen(ordner.pfad()), ["secrets.txt"]);
        }
    }
}

/// Die Namen in einem Ordner, sortiert.
fn dateinamen(ordner: &Path) -> Vec<String> {
    let mut namen: Vec<String> = fs::read_dir(ordner)
        .expect("lesen gescheitert")
        .map(|eintrag| {
            let eintrag = eintrag.expect("Eintrag");
            eintrag.file_name().to_string_lossy().into_owned()
        })
        .collect();
    namen.sort();
    namen
}

/// Abgeraeumt wird, was ein Absturz vor laengerer Zeit neben dem Ziel gelassen
/// hat, unter dem eigenen und unter dem frueheren festen Namen. Eine junge
/// Nachbardatei gehoert womoeglich einem, der noch schreibt, und ein aehnlicher
/// Name gehoert KRK nicht.
#[test]
fn eine_alte_nachbardatei_wird_abgeraeumt_und_eine_junge_nicht() {
    let ordner = Pruefordner::neu("nachbar-alt");
    let ziel = ordner.pfad().join("secrets.txt");
    let vergangen = std::time::SystemTime::now() - atomar::LIEGEZEIT - Duration::from_secs(60);
    let anlegen = |name: &str, alt: bool| {
        let datei = fs::File::create(ordner.pfad().join(name)).expect("anlegen gescheitert");
        if alt {
            datei.set_modified(vergangen).expect("Zeit");
        }
    };
    anlegen("secrets.txt.0123456789abcdef.neu", true);
    anlegen("secrets.txt.neu", true);
    let bleibt = [
        ("secrets.txt.00000000000000ff.neu", false),
        ("secrets.txt.0123456789abcde.neu", true),
        ("secrets.txt.0123456789abcdeX.neu", true),
        ("secrets.txt.alt.neu", true),
        ("secrets.txt.neuer", true),
        ("andere.txt.0123456789abcdef.neu", true),
    ];
    for (name, alt) in bleibt {
        anlegen(name, alt);
    }

    atomar::schreiben_je_vorgang(&ziel, &mut "neu\n".as_bytes()).expect("schreiben gescheitert");

    let mut soll: Vec<&str> = bleibt.iter().map(|(name, _)| *name).collect();
    soll.push("secrets.txt");
    soll.sort_unstable();
    assert_eq!(dateinamen(ordner.pfad()), soll);
}

/// Die Umgebungsvariable, die die Schreiber-Kindprobe beauftragt. Ihr Wert ist
/// die Zieldatei.
const AUFTRAG_SCHREIBER: &str = "KRK_PROBE_SCHREIBER";

/// Wie viele Bytes ein Schreiber hinlegt, alle gleich.
const SCHREIBMENGE: usize = 300_000;

/// Zwei Prozesse, also zwei KRK-Instanzen, sichern dieselbe `secrets.txt` um die
/// Wette: jeder Vorgang gelingt, und wer dazwischen liest, sieht eine ganze.
#[test]
fn zwei_prozesse_hinterlassen_nie_eine_halbe_datei() {
    zwei_kinder_um_die_wette("secrets.txt", "kind_schreibt_je_vorgang");
}

/// Dasselbe fuer eine gewoehnliche Textdatei auf dem Weg, den der Editor und die
/// Quicknote nehmen, also ueber `datei::sichern`.
#[test]
fn zwei_prozesse_sichern_eine_textdatei_und_hinterlassen_nie_eine_halbe() {
    zwei_kinder_um_die_wette("notiz.txt", "kind_sichert_eine_textdatei");
}

fn zwei_kinder_um_die_wette(dateiname: &str, kindname: &str) {
    let ordner = Pruefordner::neu("zwei-prozesse");
    let ziel = ordner.pfad().join(dateiname);
    fs::write(&ziel, vec![b'x'; SCHREIBMENGE]).expect("schreiben gescheitert");
    let mut kinder = [(); 2].map(|()| kind_starten(kindname, AUFTRAG_SCHREIBER, &ziel));
    let mut gesehen = std::collections::BTreeSet::new();
    let ganze = |gesehen: &mut std::collections::BTreeSet<u8>| {
        let bytes = fs::read(&ziel).expect("lesen gescheitert");
        assert_eq!(bytes.len(), SCHREIBMENGE, "eine unvollstaendige Datei");
        assert!(
            bytes.iter().all(|byte| *byte == bytes[0]),
            "zwei Staende in einer Datei"
        );
        gesehen.insert(bytes[0]);
    };
    while kinder
        .iter_mut()
        .any(|kind| kind.try_wait().expect("warten").is_none())
    {
        ganze(&mut gesehen);
    }
    ganze(&mut gesehen);
    for mut kind in kinder {
        assert!(
            kind.wait().expect("warten").success(),
            "ein Schreiben ist gescheitert"
        );
    }
    assert!(gesehen.len() > 1, "die Probe hat keinen Schreiber gesehen");
    assert_eq!(dateinamen(ordner.pfad()), [dateiname]);
}

#[test]
#[ignore = "Kindprobe, vom Elternteil ueber KRK_PROBE_SCHREIBER gestartet"]
fn kind_schreibt_je_vorgang() {
    let Some(ziel) = std::env::var_os(AUFTRAG_SCHREIBER) else {
        return;
    };
    let zeichen = b'a' + u8::try_from(std::process::id() % 26).expect("passt");
    let inhalt = vec![zeichen; SCHREIBMENGE];
    for _ in 0..60 {
        atomar::schreiben_je_vorgang(Path::new(&ziel), &mut inhalt.as_slice())
            .expect("schreiben gescheitert");
    }
}

/// Die Form, in der `datei::sichern` den Stand Byte fuer Byte schreibt.
const WIE_GELESEN: Dateiform = Dateiform {
    marke: false,
    zeilenenden: Zeilenenden::WieGelesen,
};

#[test]
#[ignore = "Kindprobe, vom Elternteil ueber KRK_PROBE_SCHREIBER gestartet"]
fn kind_sichert_eine_textdatei() {
    let Some(ziel) = std::env::var_os(AUFTRAG_SCHREIBER) else {
        return;
    };
    let zeichen = char::from(b'a' + u8::try_from(std::process::id() % 26).expect("passt"));
    let stand = zeichen.to_string().repeat(SCHREIBMENGE);
    for _ in 0..60 {
        datei::sichern(Path::new(&ziel), &stand, WIE_GELESEN).expect("sichern gescheitert");
    }
}

/// Wie viele Bytes der angehaltene Schreiber hinlegt: so viele, dass er sich
/// zwischen Schreiben und Umbenennen antreffen laesst, und unter der Grenze des
/// Editors.
const GROSSE_MENGE: u64 = 15_000_000;

#[test]
#[ignore = "Kindprobe, vom Elternteil ueber KRK_PROBE_SCHREIBER gestartet"]
fn kind_sichert_einmal_viel() {
    let Some(ziel) = std::env::var_os(AUFTRAG_SCHREIBER) else {
        return;
    };
    let stand = "a".repeat(usize::try_from(GROSSE_MENGE).expect("passt"));
    datei::sichern(Path::new(&ziel), &stand, WIE_GELESEN).expect("sichern gescheitert");
}

/// Schickt einem Kind ein Signal.
fn signal_schicken(signal: &str, kind: &std::process::Child) {
    let _ = Command::new("/bin/kill")
        .args([signal, &kind.id().to_string()])
        .status()
        .expect("kill startet");
}

/// Der Schaden selbst: der eine Schreiber ist mit seiner Nachbardatei fertig und
/// noch vor dem Umbenennen, der andere stirbt mitten in seiner, und der erste
/// benennt um. Am Ziel steht dann die ganze Datei des ersten; mit einem
/// gemeinsamen Nachbarnamen stuende dort auf Dauer die halbe des zweiten.
///
/// Beide sind eigene Prozesse, weil `datei::sichern` keine Naht zwischen
/// Schreiben und Umbenennen hat. Den ersten haelt `SIGSTOP` an, sobald seine
/// Nachbardatei die volle Laenge hat. Den zweiten toetet `SIGXFSZ` an seiner
/// Grenze fuer die Dateigroesse. Beides kann danebengehen, weil der erste
/// schneller ist oder der schreibende Faden des zweiten seine halbe Datei noch
/// wegraeumt, bevor das Signal wirkt; dann gilt ein neuer Versuch.
#[test]
fn ein_mitten_im_sichern_gestorbener_bringt_keine_halbe_textdatei_an_das_ziel() {
    for _ in 0..50 {
        let ordner = Pruefordner::neu("gestorbener-schreiber");
        let ziel = ordner.pfad().join("notiz.txt");
        fs::write(&ziel, "alt").expect("schreiben gescheitert");
        let daneben_liegt = |trifft: &dyn Fn(u64) -> bool| {
            fs::read_dir(ordner.pfad())
                .expect("lesen gescheitert")
                .flatten()
                .filter(|eintrag| eintrag.path() != ziel)
                .any(|eintrag| {
                    eintrag
                        .metadata()
                        .is_ok_and(|angaben| trifft(angaben.len()))
                })
        };
        let ganz = |laenge: u64| laenge == GROSSE_MENGE;
        let halb = |laenge: u64| laenge > 0 && laenge < GROSSE_MENGE;

        let mut erster = kind_starten("kind_sichert_einmal_viel", AUFTRAG_SCHREIBER, &ziel);
        while !daneben_liegt(&ganz) && erster.try_wait().expect("warten").is_none() {}
        signal_schicken("-STOP", &erster);
        // Ein Systemaufruf laeuft noch zu Ende, bevor der Prozess steht.
        std::thread::sleep(Duration::from_millis(50));
        let steht = daneben_liegt(&ganz)
            && (0..200).any(|_| {
                let zweiter = Command::new("/bin/sh")
                    .args(["-c", "ulimit -f 2000; exec \"$0\" \"$@\""])
                    .arg(std::env::current_exe().expect("die Testdatei kennt ihren Pfad"))
                    .args(["--exact", "--ignored", "kind_sichert_einmal_viel"])
                    .env(AUFTRAG_SCHREIBER, &ziel)
                    .output()
                    .expect("der zweite startet");
                assert!(!zweiter.status.success(), "der zweite ist nicht gestorben");
                daneben_liegt(&halb)
            });
        signal_schicken("-CONT", &erster);
        let erster = erster.wait().expect("warten");
        if !steht {
            continue;
        }
        assert_eq!(
            fs::metadata(&ziel).expect("lesen gescheitert").len(),
            GROSSE_MENGE,
            "am Ziel steht nicht die ganze Datei des ersten"
        );
        assert!(erster.success(), "das Sichern des ersten ist gescheitert");
        return;
    }
    panic!("das Anhalten hat nie getroffen, die Probe hat nichts geprueft");
}

/// Neben einer beliebigen Textdatei faellt allein der Rest mit eigenem Namen,
/// und `<name>.neu` bleibt, gleich wie alt: das kann eine Datei des Nutzers sein.
///
/// Nachgesehen wird nebenher und je Datei hoechstens einmal in der Liegezeit.
/// Der zweite Rest bleibt deshalb nach dem zweiten Sichern stehen; laese jedes
/// Sichern den Ordner vor der Rueckkehr, waere er fort.
#[test]
fn neben_einer_textdatei_faellt_allein_der_eigene_rest() {
    let ordner = Pruefordner::neu("nachbar-text");
    let ziel = ordner.pfad().join("notiz.txt");
    let vergangen = std::time::SystemTime::now() - atomar::LIEGEZEIT - Duration::from_secs(60);
    let anlegen = |name: &str, alt: bool| {
        let datei = fs::File::create(ordner.pfad().join(name)).expect("anlegen gescheitert");
        if alt {
            datei.set_modified(vergangen).expect("Zeit");
        }
    };
    anlegen("notiz.txt.0123456789abcdef.neu", true);
    anlegen("notiz.txt.00000000000000ff.neu", false);
    anlegen("notiz.txt.neu", true);
    anlegen("andere.txt.0123456789abcdef.neu", true);

    datei::sichern(&ziel, "eins", WIE_GELESEN).expect("sichern gescheitert");

    let rest = ordner.pfad().join("notiz.txt.0123456789abcdef.neu");
    let frist = std::time::Instant::now() + Duration::from_secs(20);
    while rest.exists() {
        assert!(std::time::Instant::now() < frist, "der Rest bleibt liegen");
        std::thread::sleep(Duration::from_millis(5));
    }
    anlegen("notiz.txt.fedcba9876543210.neu", true);
    datei::sichern(&ziel, "zwei", WIE_GELESEN).expect("sichern gescheitert");
    assert_eq!(
        dateinamen(ordner.pfad()),
        [
            "andere.txt.0123456789abcdef.neu",
            "notiz.txt",
            "notiz.txt.00000000000000ff.neu",
            "notiz.txt.fedcba9876543210.neu",
            "notiz.txt.neu",
        ]
    );
}

/// Das Sichern einer Textdatei erhaelt ihre Rechte, und ein `444`-Ziel laesst
/// sich sichern, weil allein der Ordner beschreibbar sein muss.
#[test]
fn das_sichern_einer_textdatei_erhaelt_ihre_rechte() {
    let ordner = Pruefordner::neu("rechte-sichern");
    for modus in [0o600, 0o755, 0o444] {
        let ziel = ordner.pfad().join(format!("{modus:o}.txt"));
        fs::write(&ziel, "alt").expect("schreiben gescheitert");
        rechte_setzen(&ziel, modus);
        datei::sichern(&ziel, "neu", WIE_GELESEN).expect("sichern gescheitert");
        assert_eq!(fs::read(&ziel).expect("lesen gescheitert"), b"neu");
        assert_eq!(rechte(&ziel), modus, "{modus:o} ist verlorengegangen");
    }
}

/// Der eigene Nachbarname ist nie laenger als der feste: ein Name, der fuer
/// `<name>.neu` noch Platz laesst, laesst sich sichern, und sein Rest wird am
/// gekuerzten Anfang erkannt.
#[test]
fn auch_ein_langer_dateiname_laesst_sich_sichern() {
    let ordner = Pruefordner::neu("langer-name");
    for zeichen in ["a", "\u{e4}"] {
        // Mit `.neu` genau 255 Zeichen, die Grenze von APFS.
        let name = zeichen.repeat(251);
        let ziel = ordner.pfad().join(&name);
        fs::write(&ziel, "alt").expect("der Name passt");
        let rest = format!("{}.0123456789abcdef.neu", zeichen.repeat(251 - 17));
        let rest = ordner.pfad().join(rest);
        fs::File::create(&rest)
            .expect("der Nachbarname passt")
            .set_modified(std::time::SystemTime::now() - 2 * atomar::LIEGEZEIT)
            .expect("Zeit");
        datei::sichern(&ziel, "neu", WIE_GELESEN).expect("sichern gescheitert");
        assert_eq!(fs::read(&ziel).expect("lesen gescheitert"), b"neu");
        let frist = std::time::Instant::now() + Duration::from_secs(20);
        while rest.exists() {
            assert!(std::time::Instant::now() < frist, "der Rest bleibt liegen");
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

// ---------------------------------------------------------------------------
// Die beiden Sperren, mit zwei Prozessen
// ---------------------------------------------------------------------------

/// Die Umgebungsvariable, die eine Sperr-Kindprobe beauftragt. Ihr Wert ist der
/// Ablageordner.
const AUFTRAG_SPERRE: &str = "KRK_PROBE_SPERRE";

/// Wie oft ein Kind der Lesezeichenprobe anlegt.
///
/// Zwei Kinder mit je so vielen Durchgaengen ueberschneiden sich mit grosser
/// Wahrscheinlichkeit; ein einzelner Durchgang je Kind koennte einander
/// verfehlen und die Probe zu einer Zusicherung ueber nichts machen.
const ANLEGEZAHL: usize = 20;

/// Startet dieselbe Testdatei noch einmal, ohne auf sie zu warten.
///
/// Das Gegenstueck zu [`kindprobe`] fuer die Faelle, in denen **zwei** Kinder
/// zugleich laufen muessen: eine verlorene Aenderung zeigt sich nur, wenn zwei
/// Schreiber einander begegnen.
fn kind_starten(name: &str, auftrag: &str, wert: &Path) -> std::process::Child {
    let selbst = std::env::current_exe().expect("die Testdatei kennt ihren Pfad nicht");
    Command::new(selbst)
        .args(["--exact", "--ignored", "--nocapture", "--test-threads", "1"])
        .arg(name)
        .env(auftrag, wert)
        .spawn()
        .expect("die Kindprobe laesst sich nicht starten")
}

/// Oeffnet die Datei, an der die Schreibsperre haengt, von aussen.
///
/// `sperre::sperrdatei_oeffnen` ist kistenintern und bleibt es: eine Probe ist
/// kein Grund, die Sichtbarkeit einer Hilfsfunktion zu heben. Die drei Zeilen
/// hier stehen einmal, nicht zweimal.
fn sperrdatei(ordner: &Path) -> std::fs::File {
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(ordner.join(SCHREIBSPERRE))
        .expect("die Sperrdatei laesst sich nicht oeffnen")
}

/// Der Ablageordner, den eine Kindprobe von ihrem Elternteil bekommen hat.
///
/// `None` heisst: diese Probe ist ohne Auftrag gelaufen, also im gewoehnlichen
/// Testlauf. Sie kehrt dann sofort zurueck, wie die Abbruch-Kindprobe darueber.
fn auftragsordner() -> Option<Ablageort> {
    std::env::var_os(AUFTRAG_SPERRE).map(Ablageort::an)
}

/// Genau eine von zwei Instanzen bekommt das Sitzungsrecht (C3.9).
///
/// Der Elternteil ist die erste Instanz. Solange er das Recht haelt, bekommt
/// das Kind keines; danach bekommt das naechste Kind es wie jede erste Instanz,
/// und das ist die zweite Haelfte von C3.11 — keine Wanderung, sondern die
/// gewoehnliche Vergabe beim Start.
#[test]
fn von_zwei_prozessen_bekommt_genau_einer_das_sitzungsrecht() {
    let ordner = Pruefordner::neu("sitzungsrecht");
    let ort = Ablageort::an(ordner.pfad());
    ort.anlegen()
        .expect("der Ablageordner laesst sich nicht anlegen");

    let recht = Sitzungsrecht::nehmen(&ort).expect("der erste Versuch ist gescheitert");
    assert!(recht.gehalten(), "der Elternteil bekommt das Recht");

    let ergebnis = kindprobe(
        "kind_meldet_sein_sitzungsrecht",
        AUFTRAG_SPERRE,
        ordner.pfad(),
    );
    assert!(
        ergebnis.status.success(),
        "das Kind ist nicht sauber zurueckgekehrt: {}",
        String::from_utf8_lossy(&ergebnis.stderr)
    );
    assert_eq!(
        fs::read_to_string(ordner.pfad().join("recht.txt")).expect("das Kind hat nichts gemeldet"),
        "ohne",
        "das Kind hat das Sitzungsrecht bekommen, obwohl der Elternteil es haelt"
    );

    // Der Elternteil endet; das naechste Kind bekommt das Recht.
    drop(recht);
    let ergebnis = kindprobe(
        "kind_meldet_sein_sitzungsrecht",
        AUFTRAG_SPERRE,
        ordner.pfad(),
    );
    assert!(ergebnis.status.success());
    assert_eq!(
        fs::read_to_string(ordner.pfad().join("recht.txt")).expect("das Kind hat nichts gemeldet"),
        "gehalten",
        "nach dem Ende des Halters bekommt die naechste Instanz das Recht nicht"
    );
}

#[test]
#[ignore = "Kindprobe, vom Elternteil ueber KRK_PROBE_SPERRE gestartet"]
fn kind_meldet_sein_sitzungsrecht() {
    let Some(ort) = auftragsordner() else {
        return;
    };
    let recht = Sitzungsrecht::nehmen(&ort).expect("der Versuch ist gescheitert");
    let wort = if recht.gehalten() { "gehalten" } else { "ohne" };
    fs::write(ort.wurzel().join("recht.txt"), wort).expect("die Meldung laesst sich nicht ablegen");
}

/// Das Sitzungsrecht bekommt genau einer, und der erste.
///
/// **Steht seit der Runde 7 hier und nicht mehr neben dem Code.** Die vier
/// Proben der beiden Sperren lagen in `#[cfg(test)] mod tests` von
/// `krk-core/src/ablage/sperre.rs` und brachten dort eine vierte
/// Pruefordner-Fassung mit, die C4.6 verbietet
/// (`issues/260813-0540_*_eine-vierte-pruefordner-fassung-steht-im-baum-und-die-probe-sieht-sie-nicht.md`).
/// Die Begruendung von damals traegt nicht: keine der vier braucht das
/// kistenintern sichtbare `Schreibgriff::nehmen`. `Sitzungsrecht`,
/// `Ablageort::an` und `Ablage::durchgang` sind `pub`, und die eine Probe, die
/// eine Sperrdatei selbst oeffnen muss, tut es hier wie
/// [`kind_meldet_die_schreibsperre`] es tut.
#[test]
fn das_sitzungsrecht_bekommt_nur_der_erste_halter() {
    let ordner = Pruefordner::neu("recht");
    let ort = Ablageort::an(ordner.pfad());
    ort.anlegen()
        .expect("der Ablageordner laesst sich nicht anlegen");

    let erstes = Sitzungsrecht::nehmen(&ort).expect("der erste Versuch ist gescheitert");
    assert!(erstes.gehalten(), "der erste Halter bekommt das Recht");

    let zweites = Sitzungsrecht::nehmen(&ort).expect("der zweite Versuch ist gescheitert");
    assert!(
        !zweites.gehalten(),
        "der zweite Halter hat das Recht bekommen, obwohl der erste es haelt"
    );
}

/// Faellt der Halter weg, ist das Recht wieder zu haben.
///
/// Der gewoehnliche Fall des geordneten Endes. Dass auch ein **Absturz** es
/// freigibt, prueft
/// [`nach_einem_absturz_bekommt_die_naechste_instanz_das_sitzungsrecht`] mit
/// einem Prozess, der wirklich stirbt; hier ist es nicht zu sehen.
#[test]
fn ein_abgegebenes_sitzungsrecht_ist_wieder_zu_haben() {
    let ordner = Pruefordner::neu("wiedervergabe");
    let ort = Ablageort::an(ordner.pfad());
    ort.anlegen()
        .expect("der Ablageordner laesst sich nicht anlegen");

    let erstes = Sitzungsrecht::nehmen(&ort).expect("der erste Versuch ist gescheitert");
    assert!(erstes.gehalten());
    drop(erstes);

    let zweites = Sitzungsrecht::nehmen(&ort).expect("der zweite Versuch ist gescheitert");
    assert!(
        zweites.gehalten(),
        "nach dem Ende des ersten Halters ist das Recht nicht frei geworden"
    );
}

/// Ein Recht ohne Ablageordner verneint sich selbst.
#[test]
fn ein_recht_ohne_ablageordner_wird_nicht_gehalten() {
    assert!(!Sitzungsrecht::ohne().gehalten());
}

/// Zwei Ablagen desselben Prozesses schliessen einander am Durchgang aus.
///
/// Die Regel aus dem Kopf von `krk_core::ablage::sperre`, an einem Wert und
/// nicht an einem Kommentar: geprueft wird mit [`sys::sperre_versuchen`], weil
/// ein zweiter **wartender** Durchgang die Probe hier haengen liesse — und genau
/// das ist die Aussage.
#[test]
fn zwei_ablagen_eines_prozesses_teilen_die_schreibsperre_nicht() {
    let ordner = Pruefordner::neu("zweiablagen");
    let eine = Ablage::oeffnen(Ablageort::an(ordner.pfad())).expect("Ablage eins");
    let andere = Ablage::oeffnen(Ablageort::an(ordner.pfad())).expect("Ablage zwei");

    let fremde = sperrdatei(ordner.pfad());
    let gesehen = eine
        .durchgang(|_zugang| sys::sperre_versuchen(&fremde).expect("der Versuch ist gescheitert"))
        .expect("der Durchgang ist gescheitert");
    assert_eq!(
        gesehen,
        Sperrversuch::Belegt,
        "waehrend eines Durchgangs war die Sperre frei"
    );

    // Und nach dem Durchgang ist sie es wieder, auch fuer die zweite Ablage.
    let gesehen = andere
        .durchgang(|_zugang| sys::sperre_versuchen(&fremde).expect("der Versuch ist gescheitert"))
        .expect("der zweite Durchgang ist gescheitert");
    assert_eq!(gesehen, Sperrversuch::Belegt);
    assert_eq!(
        sys::sperre_versuchen(&fremde).expect("der Versuch ist gescheitert"),
        Sperrversuch::Genommen,
        "nach dem Durchgang ist die Sperre nicht abgegeben worden"
    );
}

/// Ohne das Sitzungsrecht entsteht kein Sitzungsschreiber (C3.9).
///
/// **Die Zusage steht seit dieser Runde an den Typen und nicht an der
/// Aufmerksamkeit des Aufrufers.** Sie stand zuvor an einem fehlenden Wert —
/// wer das Recht nicht bekam, baute eben keinen Schreiber —, und der Messmodus
/// ist daran vorbeigelaufen und hat sich einen ohne jede Frage gebaut
/// (`issues/260813-0540_*_der-messmodus-schreibt-die-sitzung-ohne-sitzungsrecht.md`).
/// Geprueft wird beides in einem Durchgang: der erste Halter bekommt einen
/// Schreiber, der zweite keinen.
#[test]
fn ohne_sitzungsrecht_entsteht_kein_sitzungsschreiber() {
    let ordner = Pruefordner::neu("schreiberrecht");
    let ort = Ablageort::an(ordner.pfad());
    ort.anlegen()
        .expect("der Ablageordner laesst sich nicht anlegen");

    let erstes = Sitzungsrecht::nehmen(&ort).expect("der erste Versuch ist gescheitert");
    assert!(
        Sitzungsschreiber::neu(&erstes).is_some(),
        "der Halter des Sitzungsrechts bekommt keinen Schreiber"
    );

    let zweites = Sitzungsrecht::nehmen(&ort).expect("der zweite Versuch ist gescheitert");
    assert!(
        Sitzungsschreiber::neu(&zweites).is_none(),
        "eine zweite Instanz hat einen Sitzungsschreiber bekommen"
    );
    assert!(
        Sitzungsschreiber::neu(&Sitzungsrecht::ohne()).is_none(),
        "ein Recht, das niemand haelt, hat einen Sitzungsschreiber hergegeben"
    );
}

/// Nach einem Absturz ist das Sitzungsrecht wieder zu haben (C3.13).
///
/// Der Kern gibt eine `flock`-Sperre beim Prozessende von sich aus frei, und
/// `std::process::abort` laesst dem Prozess keine Gelegenheit aufzuraeumen. Eine
/// Marke im Dateisystem ueberlebte diesen Absturz und sperrte jede weitere
/// Instanz fuer immer aus; genau das prueft diese Zusicherung.
#[test]
fn nach_einem_absturz_bekommt_die_naechste_instanz_das_sitzungsrecht() {
    use std::os::unix::process::ExitStatusExt;

    let ordner = Pruefordner::neu("absturzrecht");
    let ort = Ablageort::an(ordner.pfad());
    ort.anlegen()
        .expect("der Ablageordner laesst sich nicht anlegen");

    let ergebnis = kindprobe(
        "kind_nimmt_das_sitzungsrecht_und_stirbt",
        AUFTRAG_SPERRE,
        ordner.pfad(),
    );
    assert_eq!(
        ergebnis.status.signal(),
        Some(SIGABRT),
        "das Kind ist nicht abgestuerzt, sondern zurueckgekehrt: {:?}\n{}",
        ergebnis.status,
        String::from_utf8_lossy(&ergebnis.stderr)
    );
    assert!(
        ort.wurzel().join(SITZUNGSRECHT).is_file(),
        "das Kind ist gestorben, bevor es das Recht genommen hat"
    );

    let recht = Sitzungsrecht::nehmen(&ort).expect("der Versuch ist gescheitert");
    assert!(
        recht.gehalten(),
        "das Sitzungsrecht des abgestuerzten Kindes ist nicht frei geworden"
    );
}

#[test]
#[ignore = "Kindprobe, vom Elternteil ueber KRK_PROBE_SPERRE gestartet"]
fn kind_nimmt_das_sitzungsrecht_und_stirbt() {
    let Some(ort) = auftragsordner() else {
        return;
    };
    let recht = Sitzungsrecht::nehmen(&ort).expect("der Versuch ist gescheitert");
    assert!(recht.gehalten(), "das Kind sollte das Recht bekommen");
    // Kein `Drop`, kein Aufraeumen: das ist der Absturz, den C3.13 meint.
    std::process::abort();
}

/// Zwei Prozesse sind waehrend eines Durchgangs nicht zugleich in der Ablage
/// (C3.7).
///
/// Geprueft wird mit einem Versuch ohne Warten und nicht mit einem zweiten
/// Durchgang: ein wartendes Kind haenge bis zum Ende des Elternteils, und die
/// Probe muesste eine Frist setzen. Die Frage lautet ohnehin nicht „wie lange
/// wartet das Kind", sondern „sieht es die Sperre".
#[test]
fn waehrend_eines_durchgangs_sieht_ein_zweiter_prozess_die_schreibsperre() {
    let ordner = Pruefordner::neu("schreibsperre");
    let ablage =
        Ablage::oeffnen(Ablageort::an(ordner.pfad())).expect("Ablage laesst sich nicht oeffnen");

    let waehrend = ablage
        .durchgang(|_zugang| {
            kindprobe(
                "kind_meldet_die_schreibsperre",
                AUFTRAG_SPERRE,
                ordner.pfad(),
            )
        })
        .expect("der Durchgang ist gescheitert");
    assert!(waehrend.status.success());
    assert_eq!(
        fs::read_to_string(ordner.pfad().join("sperre.txt")).expect("das Kind hat nichts gemeldet"),
        "belegt",
        "waehrend eines Durchgangs war die Schreibsperre fuer einen zweiten Prozess frei"
    );

    let danach = kindprobe(
        "kind_meldet_die_schreibsperre",
        AUFTRAG_SPERRE,
        ordner.pfad(),
    );
    assert!(danach.status.success());
    assert_eq!(
        fs::read_to_string(ordner.pfad().join("sperre.txt")).expect("das Kind hat nichts gemeldet"),
        "frei",
        "nach dem Durchgang ist die Schreibsperre nicht abgegeben worden"
    );
}

#[test]
#[ignore = "Kindprobe, vom Elternteil ueber KRK_PROBE_SPERRE gestartet"]
fn kind_meldet_die_schreibsperre() {
    let Some(ort) = auftragsordner() else {
        return;
    };
    let datei = sperrdatei(ort.wurzel());
    let wort = match sys::sperre_versuchen(&datei).expect("der Versuch ist gescheitert") {
        Sperrversuch::Genommen => "frei",
        Sperrversuch::Belegt => "belegt",
    };
    fs::write(ort.wurzel().join("sperre.txt"), wort)
        .expect("die Meldung laesst sich nicht ablegen");
}

/// Ein Lesezeichen der anderen Instanz ueberlebt (C3.8).
///
/// Zwei Prozesse legen zugleich je [`ANLEGEZAHL`] Lesezeichen an, jeder in
/// einem vollstaendigen Durchgang aus Lesen, Aendern und Schreiben. Am Ende
/// stehen alle da.
///
/// **Ohne die Sperre schluege die Probe zu, ohne das frische Lesen ebenfalls.**
/// Schriebe ein Kind die Liste, die es beim Start gelesen hat, verloere es
/// jedesmal die Eintraege des anderen; laege das Lesen ausserhalb der Sperre,
/// waere derselbe Verlust nur seltener. Die Zahl am Ende ist deshalb die
/// Zusicherung und nicht die Abwesenheit eines Absturzes.
#[test]
fn zwei_prozesse_verlieren_die_lesezeichen_des_anderen_nicht() {
    let ordner = Pruefordner::neu("lesezeichen");
    let ort = Ablageort::an(ordner.pfad());
    ort.anlegen()
        .expect("der Ablageordner laesst sich nicht anlegen");

    let mut kinder: Vec<std::process::Child> = (0..2)
        .map(|_| kind_starten("kind_legt_lesezeichen_an", AUFTRAG_SPERRE, ordner.pfad()))
        .collect();
    for kind in &mut kinder {
        let ergebnis = kind.wait().expect("das Kind laesst sich nicht abwarten");
        assert!(
            ergebnis.success(),
            "ein Kind ist nicht sauber zurueckgekehrt"
        );
    }

    let ablage = Ablage::oeffnen(ort).expect("Ablage laesst sich nicht oeffnen");
    let liste: Geladen<Lesezeichenliste> = geladen(&ablage, Datei::Lesezeichen);
    assert!(!liste.ist_ersetzt(), "bookmarks.toml ist beschaedigt");
    assert_eq!(
        liste.wert.zahl(),
        2 * ANLEGEZAHL,
        "ein Prozess hat die Lesezeichen des anderen ueberschrieben"
    );
}

#[test]
#[ignore = "Kindprobe, vom Elternteil ueber KRK_PROBE_SPERRE gestartet"]
fn kind_legt_lesezeichen_an() {
    let Some(ort) = auftragsordner() else {
        return;
    };
    let ablage = Ablage::oeffnen(ort).expect("Ablage laesst sich nicht oeffnen");
    let kennung = std::process::id();
    for lauf in 0..ANLEGEZAHL {
        ablage
            .durchgang(|zugang| {
                let mut liste: Lesezeichenliste = zugang.laden(Datei::Lesezeichen).wert;
                let ausgang = liste.anwenden(&Aenderung::Anlegen {
                    name: format!("{kennung}-{lauf}"),
                    ziel: Ziel::Ordner {
                        ordner: PathBuf::from("/"),
                        auswahl: None,
                    },
                });
                assert!(matches!(ausgang, Ausgang::Geaendert(_)));
                zugang
                    .sichern(Datei::Lesezeichen, &liste)
                    .expect("bookmarks.toml laesst sich nicht schreiben");
            })
            .expect("der Durchgang ist gescheitert");
    }
}

/// Der Kern gibt nichts aus; er liefert den Satz und laesst den Aufrufer
/// entscheiden.
///
/// Die Vorgaengerin dieser Pruefung startete einen Kindprozess und las seine
/// Standardfehlerausgabe mit, weil `melden` dorthin schrieb. Seit Schritt 12
/// tut es das nicht mehr: der Nutzer hat am 260804-0830 die Statuszeile
/// gewaehlt, und ein ueber den Finder gestartetes Buendel hat ohnehin keine
/// Standardfehlerausgabe. Die Zusage lautet jetzt umgekehrt, und sie ist ohne
/// Kindprozess pruefbar.
#[test]
fn die_ersetzung_kommt_als_text_zurueck_und_landet_auf_keinem_kanal() {
    let (_ordner, ablage) = ablage("meldung");
    fs::write(ablage.pfad(Datei::Sitzung), KAPUTT).expect("schreiben gescheitert");

    let (sitzung, meldung) = geladen::<Sitzung>(&ablage, Datei::Sitzung).mit_meldung();

    assert_eq!(sitzung, Sitzung::default());
    let meldung = meldung.expect("eine beschaedigte Datei muss eine Meldung tragen");
    assert!(meldung.contains("session.toml"), "{meldung}");
    assert!(meldung.contains("ist beschädigt"), "{meldung}");
    assert!(meldung.contains("Auslieferungszustand"), "{meldung}");
    assert!(
        !meldung.starts_with("krk: "),
        "der Programmname gehoert in ein Terminal und nicht in die Statuszeile: {meldung}"
    );

    // Eine heile Datei liefert keinen Satz, den jemand anzeigen muesste.
    gesichert(&ablage, Datei::Sitzung, &beispielsitzung()).expect("schreiben gescheitert");
    let (_, keine) = geladen::<Sitzung>(&ablage, Datei::Sitzung).mit_meldung();
    assert_eq!(keine, None);
}

// ---------------------------------------------------------------------------
// Die Lesezeichen aus C5 (Schritt 18)
// ---------------------------------------------------------------------------

/// Anlegen, Umbenennen, Loeschen und Reihenfolge ueberleben Schreiben und
/// Wiedereinlesen.
///
/// Das ist die Zusage "Die Lesezeichen ueberleben Beenden und Neustart" aus C5,
/// gemessen an derselben Datei, die das laufende Programm schreibt: die vier
/// Aenderungen laufen ueber [`Lesezeichenliste`], und was danach in
/// `bookmarks.toml` steht, wird zurueckgelesen und verglichen.
#[test]
fn die_vier_aenderungen_an_den_lesezeichen_ueberleben_einen_neustart() {
    let (_ordner, ablage) = ablage("lesezeichen");

    let mut liste = Lesezeichenliste::default();
    assert_eq!(
        liste.anlegen("Projekte", auf("/Users/pruefung/Projekte")),
        0
    );
    assert_eq!(liste.anlegen("Sicherung", auf("/Volumes/Sicherung")), 1);
    assert_eq!(liste.anlegen("Wurzel", auf("/")), 2);
    assert!(liste.umbenennen(1, "Sicherungsplatte"));
    assert!(liste.loeschen(0));
    assert_eq!(liste.verschieben(1, Verschiebung::Hoch), Some(0));

    gesichert(&ablage, Datei::Lesezeichen, &liste)
        .expect("bookmarks.toml laesst sich nicht schreiben");

    // Der Neustart: eine zweite Ablage auf demselben Ordner liest die Datei so,
    // wie das Programm sie beim naechsten Start liest.
    let wieder = Ablage::oeffnen(Ablageort::an(ablage.ort().wurzel()))
        .expect("die Ablage laesst sich nicht ein zweites Mal oeffnen");
    let gelesen: Geladen<Lesezeichenliste> = geladen(&wieder, Datei::Lesezeichen);

    assert!(!gelesen.ist_ersetzt());
    assert_eq!(gelesen.wert, liste);
    assert_eq!(
        gelesen
            .wert
            .eintraege
            .iter()
            .map(|eintrag| eintrag.name.as_str())
            .collect::<Vec<&str>>(),
        ["Wurzel", "Sicherungsplatte"],
        "die Reihenfolge der Leiste ist die Reihenfolge der Datei"
    );
}

/// Ein Lesezeichen auf einen verschwundenen Ordner ist ungueltig, eines auf
/// einen vorhandenen nicht (C5).
#[test]
fn ein_lesezeichen_kennt_den_zustand_seines_ordners() {
    let ordner = Pruefordner::neu("gueltigkeit");
    let datei = ordner.pfad().join("keine-ordner");
    fs::write(&datei, b"").expect("die Pruefdatei laesst sich nicht schreiben");

    assert!(Lesezeichen::neu("Da", ordner.pfad()).gueltig());
    assert!(!Lesezeichen::neu("Weg", ordner.pfad().join("fort")).gueltig());
    assert!(
        !Lesezeichen::neu("Datei", &datei).gueltig(),
        "eine Datei ist kein Ordner und kein Ziel fuer ein Lesezeichen"
    );
}

// ---------------------------------------------------------------------------
// Die zweite Sorte: Textmarken in derselben Liste und Datei (C6, Schritt 11)
// ---------------------------------------------------------------------------

/// Ein Ordnerziel aus einem Pfad, damit die Proben unten kurz bleiben.
fn auf(pfad: &str) -> Ziel {
    Ziel::Ordner {
        ordner: PathBuf::from(pfad),
        auswahl: None,
    }
}

/// Eine Beispielliste mit beiden Sorten, absichtlich abwechselnd.
///
/// Die Reihenfolge ist die der Leiste und wird nicht nach Sorte gruppiert; der
/// Modulkopf von `lesezeichen.rs` begruendet es damit, dass zwei Ordnungen zwei
/// Wahrheiten waeren.
fn gemischte_liste() -> Lesezeichenliste {
    Lesezeichenliste::aus(vec![
        Lesezeichen::neu("Projekte", "/Users/pruefung/Projekte"),
        Lesezeichen::textstelle(
            "Die Lesestelle",
            "/Users/pruefung/Projekte/krk/crates/krk-core/src/verzeichnis/leser.rs",
            118,
            "        let mut puffer = vec![0u8; PUFFERGROESSE];",
        ),
        Lesezeichen::neu("Sicherung", "/Volumes/Sicherung"),
        Lesezeichen::textstelle("Der Modulkopf", "/Users/pruefung/notiz.md", 1, "# Notiz"),
    ])
}

/// Eine `bookmarks.toml` aus der Zeit vor den Textmarken wird unveraendert
/// eingelesen (C6, dreizehntes Abnahmekriterium — und C3.9 der Runde 6).
///
/// Die Datei traegt allein `name` und `ordner` und kein weiteres Feld — genau
/// die Gestalt, die das laufende Programm bis zum 260807 geschrieben hat. Der
/// Nutzer verliert seine Lesezeichen nicht.
///
/// **Die Runde 6 haengt eine zweite Zusage an dieselbe Datei**, statt eine
/// zweite Probe daneben zu stellen: die alte Form gilt nicht als beschaedigt,
/// und deshalb wird auch nichts zur Seite gelegt. Beide Zusagen reden ueber
/// denselben Lesevorgang derselben Datei; zwei Proben davon waeren zweimal
/// dasselbe Ereignis. Der Nachweis, dass eine wirklich beschaedigte Datei
/// gesichert wird, steht weiter oben bei
/// [`jede_toml_datei_wird_bei_beschaedigung_zur_seite_gelegt`].
#[test]
fn eine_bookmarks_toml_aus_der_zeit_vor_den_textmarken_bleibt_lesbar() {
    let (_ordner, ablage) = ablage("lesezeichen-altbestand");
    let alt = "\
[[eintraege]]
name = \"Projekte\"
ordner = \"/Users/pruefung/Projekte\"

[[eintraege]]
name = \"Sicherung\"
ordner = \"/Volumes/Sicherung\"

[[eintraege]]
name = \"Wurzel\"
ordner = \"/\"
";
    fs::write(ablage.pfad(Datei::Lesezeichen), alt).expect("schreiben gescheitert");

    let geladen: Geladen<Lesezeichenliste> = geladen(&ablage, Datei::Lesezeichen);

    assert!(
        !geladen.ist_ersetzt(),
        "die alte Datei gilt als beschaedigt: {:?}",
        geladen.ersetzung
    );
    assert_eq!(geladen.wert.zahl(), 3);
    assert_eq!(
        geladen.wert,
        Lesezeichenliste::aus(vec![
            Lesezeichen::neu("Projekte", "/Users/pruefung/Projekte"),
            Lesezeichen::neu("Sicherung", "/Volumes/Sicherung"),
            Lesezeichen::neu("Wurzel", "/"),
        ]),
        "drei Ordnermarken, in der Reihenfolge der Datei"
    );

    // Die Zusage der Runde 6: eine Datei, die gelesen werden kann, wird nicht
    // zur Seite gelegt. Ein `bookmarks.toml.beschaedigt` neben einer heilen
    // Datei waere eine Warnung ueber einen Schaden, den es nicht gibt.
    assert!(
        !beiseitepfad(&ablage, Datei::Lesezeichen)
            .try_exists()
            .expect("try_exists gescheitert"),
        "die alte Form wurde zur Seite gelegt"
    );
}

// ---------------------------------------------------------------------------
// Eine dastehende Datei, die ihren Bestand nicht hergibt
// ---------------------------------------------------------------------------
//
// Der Ladeweg fragte bis zum 260821 „ist das gueltiges TOML" und nicht „hat die
// gelesene Datei den Bestand hergegeben, den sie traegt". Zwei Gestalten kamen
// an der Zusage der Runde 6 vorbei und fuehrten zu einer stummen leeren Liste,
// die der naechste Lesezeichenbefehl festschrieb
// (`shared/issues/260820-2235_*_eine-bookmarks-toml-die-serde-toleriert-aber-nicht-versteht-wird-still-als-leer-gelesen.md`).
// Die Proben darunter sind die Messtabelle jenes Datensatzes, Zeile fuer Zeile.

/// Was eine Probe unter dem Beiseitepfad erwartet.
///
/// **Zwei Werte und kein Wahrheitswert**, weil an der Rufstelle sonst ein
/// nacktes `true` staende und die Frage dazu nicht. Der Unterschied ist der
/// Gegenstand des Datensatzes
/// `shared/issues/260821-1023_*_der-neue-leerbefund-zweig-belegt-den-einen-sicherungsplatz-mit-einer-datei-ohne-bestand.md`:
/// eine Datei, die einen Bestand tragen kann, wird gesichert; eine, die keinen
/// tragen kann, laesst den einen Platz frei.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Sicherungslage {
    /// Der Wortlaut der Datei steht danach unter dem Beiseitepfad.
    Wortlaut,
    /// Der Platz bleibt frei: aus dieser Datei ist kein Bestand zu sichern.
    Frei,
}

/// Prueft, dass eine `bookmarks.toml` als beschaedigt gilt und was dabei unter
/// dem Beiseitepfad steht.
///
/// Drei Zusagen in einer Stelle, weil sie an demselben Lesevorgang haengen: die
/// Liste ist leer, die Meldung nennt einen Schaden, und der Beiseitepfad traegt
/// die Lage, die der Aufrufer nennt. Die Datei selbst bleibt in jedem Fall
/// liegen.
fn beschaedigte_lesezeichen(zweck: &str, inhalt: &str, lage: Sicherungslage) {
    let (_ordner, ablage) = ablage(zweck);
    fs::write(ablage.pfad(Datei::Lesezeichen), inhalt).expect("schreiben gescheitert");

    let geladen: Geladen<Lesezeichenliste> = geladen(&ablage, Datei::Lesezeichen);
    assert_eq!(geladen.wert, Lesezeichenliste::default());

    let ersetzung = geladen
        .ersetzung
        .expect("die Datei wurde ohne Meldung als leer gelesen");
    assert!(
        matches!(ersetzung.grund, Grund::Beschaedigt(_)),
        "{ersetzung:?}"
    );

    let sicherung = beiseitepfad(&ablage, Datei::Lesezeichen);
    match lage {
        Sicherungslage::Wortlaut => {
            assert_eq!(ersetzung.beiseite, Beiseite::Gesichert(sicherung.clone()));
            assert_eq!(
                fs::read_to_string(&sicherung).expect("die Sicherung laesst sich nicht lesen"),
                inhalt,
                "die Sicherung traegt nicht den Wortlaut der Datei"
            );
        }
        Sicherungslage::Frei => {
            assert_eq!(ersetzung.beiseite, Beiseite::Nicht);
            assert!(
                !sicherung.try_exists().expect("try_exists gescheitert"),
                "der eine Sicherungsplatz ist mit einer Datei ohne Bestand belegt"
            );
            let meldung = melden(&ersetzung);
            assert!(
                !meldung.contains(&sicherung.display().to_string()),
                "die Meldung verspricht eine Sicherung, die es nicht gibt: {meldung}"
            );
        }
    }
    assert_eq!(
        fs::read_to_string(ablage.pfad(Datei::Lesezeichen)).expect("lesen gescheitert"),
        inhalt,
        "die Datei wurde ueberschrieben"
    );
}

/// Zweite Zeile der Messtabelle: der oberste Schluessel heisst anders.
///
/// Bis zum 260821 gab `serde` darauf `Ok` mit null Eintraegen zurueck, ohne
/// Meldung und ohne Sicherung. `#[serde(deny_unknown_fields)]` an
/// [`Lesezeichenliste`] macht daraus den `Err`, den `Zugang::laden` schon immer
/// beiseitelegt; ein zweiter Mechanismus daneben entsteht nicht.
#[test]
fn ein_fremder_oberster_schluessel_in_bookmarks_toml_gilt_als_beschaedigt() {
    beschaedigte_lesezeichen(
        "lesezeichen-fremder-schluessel",
        "\
[[lesezeichen]]
name = \"Projekte\"
ordner = \"/Users/pruefung/Projekte\"
",
        Sicherungslage::Wortlaut,
    );
}

/// Dritte Zeile der Messtabelle: die Datei ist 0 Bytes lang.
///
/// KRK schreibt `bookmarks.toml` nie so. Eine leere Liste serialisiert zu
/// `eintraege = []`, also zu einem obersten Schluessel; das prueft
/// [`eine_leere_liste_steht_als_oberster_schluessel_in_der_datei`] daneben.
/// Eine Datei ohne einen einzigen kann deshalb nicht aus KRKs Feder stammen und
/// ist kein erster Start.
#[test]
fn eine_leere_bookmarks_toml_gilt_als_beschaedigt() {
    beschaedigte_lesezeichen("lesezeichen-null-bytes", "", Sicherungslage::Frei);
}

/// Dieselbe Regel, aber mit Zeichen in der Datei: nur Kommentare und Umbrueche.
///
/// Die Datei ist nicht leer, und die Frage „steht ueberhaupt ein oberster
/// Schluessel darin" ist trotzdem mit nein zu beantworten. Deshalb steht sie am
/// TOML-Dokument und nicht an der Dateilaenge.
#[test]
fn eine_bookmarks_toml_aus_lauter_kommentaren_gilt_als_beschaedigt() {
    beschaedigte_lesezeichen(
        "lesezeichen-nur-kommentare",
        "# hier standen einmal Lesezeichen\n\n# und jetzt nicht mehr\n",
        Sicherungslage::Frei,
    );
}

/// Auf einen Leerbefund folgt der echte Bestand, und der eine Platz ist noch
/// frei.
///
/// **Die eine Probe im Baum, die zweimal laedt**, und die Reihenfolge ist ihr
/// ganzer Gegenstand. Es gibt je Ablagedatei genau einen Sicherungsplatz, und
/// die zuerst dort abgelegte Fassung bleibt unangetastet
/// (`atomar::beiseitepfad`). Legte der Leerbefund-Zweig seine Datei dorthin,
/// staende der Platz beim zweiten Start belegt — mit null Bytes, denn eine
/// Datei ohne obersten Schluessel kann `eintraege` nicht tragen —, und der
/// Bestand aus Schritt 2 waere beim naechsten gewoehnlichen Schreibvorgang
/// unwiederbringlich fort
/// (`shared/issues/260821-1023_*_der-neue-leerbefund-zweig-belegt-den-einen-sicherungsplatz-mit-einer-datei-ohne-bestand.md`).
///
/// Die vier Schritte des Datensatzes stehen unten als vier Abschnitte, in der
/// gemessenen Reihenfolge.
#[test]
fn nach_einem_leerbefund_bleibt_der_sicherungsplatz_fuer_den_echten_bestand_frei() {
    let (_ordner, ablage) = ablage("lesezeichen-leerbefund-dann-bestand");
    let pfad = ablage.pfad(Datei::Lesezeichen);
    let sicherung = beiseitepfad(&ablage, Datei::Lesezeichen);

    // Schritt 1: erster Start, die Datei traegt keinen obersten Schluessel.
    fs::write(&pfad, "").expect("schreiben gescheitert");
    let erster: Geladen<Lesezeichenliste> = geladen(&ablage, Datei::Lesezeichen);
    assert!(
        erster.ist_ersetzt(),
        "der Leerbefund blieb stumm und gilt als erster Start"
    );
    assert!(
        !sicherung.try_exists().expect("try_exists gescheitert"),
        "der Leerbefund hat den einen Sicherungsplatz belegt"
    );

    // Schritt 2: der Nutzer spielt seinen Bestand zurueck, in einer Gestalt,
    // die dieser Bau nicht liest. Diese Datei traegt den Bestand woertlich.
    let bestand = "\
[[lesezeichen]]
name = \"Projekte\"
ordner = \"/Users/pruefung/Projekte\"
";
    fs::write(&pfad, bestand).expect("schreiben gescheitert");
    let zweiter: Geladen<Lesezeichenliste> = geladen(&ablage, Datei::Lesezeichen);
    let ersetzung = zweiter
        .ersetzung
        .expect("der echte Bestand wurde ohne Meldung als leer gelesen");
    assert_eq!(
        ersetzung.beiseite,
        Beiseite::Gesichert(sicherung.clone()),
        "der Bestand ist nicht gesichert worden"
    );

    // Schritt 3: unter dem Platz steht der Bestand und nicht der Leerbefund.
    assert_eq!(
        fs::read_to_string(&sicherung).expect("die Sicherung laesst sich nicht lesen"),
        bestand,
        "die Sicherung traegt nicht den Bestand aus Schritt 2"
    );

    // Schritt 4: der naechste gewoehnliche Schreibvorgang nimmt die Datei, und
    // der Bestand ist trotzdem zurueckzuholen.
    gesichert(&ablage, Datei::Lesezeichen, &Lesezeichenliste::default())
        .expect("bookmarks.toml laesst sich nicht schreiben");
    assert_eq!(
        fs::read_to_string(&pfad).expect("lesen gescheitert"),
        "eintraege = []\n",
        "der Schreibvorgang hat die Datei nicht ersetzt"
    );
    assert_eq!(
        fs::read_to_string(&sicherung).expect("die Sicherung laesst sich nicht lesen"),
        bestand,
        "der Schreibvorgang hat die Sicherung mitgenommen"
    );
}

/// Die leere Liste, die KRK selbst schreibt, ist kein Schaden.
///
/// **Die Gegenprobe zu den drei darueber**, und ohne sie waere die neue Regel
/// gefaehrlicher als der Defekt: wer sein letztes Lesezeichen loescht, bekaeme
/// beim naechsten Start eine Schadensmeldung und eine Sicherung ueber eine
/// Datei, die genau das enthaelt, was sie soll.
#[test]
fn eine_leere_liste_steht_als_oberster_schluessel_in_der_datei() {
    let (_ordner, ablage) = ablage("lesezeichen-leere-liste");
    gesichert(&ablage, Datei::Lesezeichen, &Lesezeichenliste::default())
        .expect("bookmarks.toml laesst sich nicht schreiben");

    let text = fs::read_to_string(ablage.pfad(Datei::Lesezeichen)).expect("lesen gescheitert");
    assert!(
        text.contains("eintraege"),
        "die leere Liste steht ohne obersten Schluessel in der Datei: {text:?}"
    );

    let geladen: Geladen<Lesezeichenliste> = geladen(&ablage, Datei::Lesezeichen);
    assert_eq!(geladen.wert, Lesezeichenliste::default());
    assert!(
        !geladen.ist_ersetzt(),
        "die selbst geschriebene leere Liste gilt als beschaedigt: {:?}",
        geladen.ersetzung
    );
    assert!(
        !beiseitepfad(&ablage, Datei::Lesezeichen)
            .try_exists()
            .expect("try_exists gescheitert"),
        "die selbst geschriebene leere Liste wurde zur Seite gelegt"
    );
}

/// Ein unbekanntes Feld **im** Eintrag bleibt getragen (vierte Zeile der
/// Messtabelle).
///
/// Die Vorsorge, die der Kopf von [`Lesezeichen`] beschreibt, bleibt
/// unangetastet: eine `bookmarks.toml` aus einer spaeteren Runde ist in einer
/// frueheren weiter lesbar. Die neue Strenge steht ueber den Eintraegen und
/// nicht in ihnen.
#[test]
fn ein_unbekanntes_feld_im_eintrag_bleibt_getragen() {
    let (_ordner, ablage) = ablage("lesezeichen-fremdes-feld");
    fs::write(
        ablage.pfad(Datei::Lesezeichen),
        "\
[[eintraege]]
name = \"Projekte\"
ordner = \"/Users/pruefung/Projekte\"
farbe = \"rot\"
",
    )
    .expect("schreiben gescheitert");

    let geladen: Geladen<Lesezeichenliste> = geladen(&ablage, Datei::Lesezeichen);
    assert!(
        !geladen.ist_ersetzt(),
        "ein unbekanntes Feld im Eintrag gilt als Schaden: {:?}",
        geladen.ersetzung
    );
    assert_eq!(
        geladen.wert,
        Lesezeichenliste::aus(vec![Lesezeichen::neu(
            "Projekte",
            "/Users/pruefung/Projekte"
        )])
    );
}

// ---------------------------------------------------------------------------
// Die strenge Bestandsregel an `session.toml` (Nutzerentscheid vom 260907)
// ---------------------------------------------------------------------------
//
// `session.toml` steht seit dem 260907 neben `bookmarks.toml`: eine Datei ohne
// einen einzigen obersten Schluessel ist ein Schaden und kein erster Start
// (`shared/decisions/260821-0142_*_gilt-die-strenge-bestandsregel-auch-fuer-session-toml-und-keymap-toml.md`,
// Moeglichkeit 2). Der Entscheid bindet die Strenge an zwei Bedingungen, und
// jede hat hier ihre Probe: die Messung, die ihm vorausgehen musste, und die
// Rueckwaertsrichtung, die er ausdruecklich nicht bezahlen wollte.

/// Die Messung, an die der Nutzerentscheid vom 260907 die Strenge gebunden hat:
/// KRK schreibt keine `session.toml` ohne obersten Schluessel.
///
/// **Die Gegenprobe zu den drei darunter**, und ohne sie waere die neue Regel
/// gefaehrlicher als die Luecke, die sie schliesst: schriebe KRK je eine solche
/// Datei, machte die Strenge KRKs eigene Ausgabe zum Schadensfall.
///
/// Gemessen wird an der **aermsten** ueberhaupt konstruierbaren Sitzung und
/// nicht am Auslieferungszustand: jedes `Option` auf `None`, jeder Wahrheitswert
/// auf `false`, beide Tabreihen leer. [`Sitzung::aktiv`] traegt kein
/// `skip_serializing_if` und steht deshalb unbedingt in der Datei; die drei
/// Tische und die Tischfolge `[[fenster]]` stehen daneben. Das sind fuenf
/// oberste Schluessel, und die Probe zaehlt sie: bis zur krkhome-Arbeit waren
/// es sechs, mit dem gefallenen Feld `zettel`. Die Strukturen sind
/// ausgeschrieben und nicht ueber `..` und `Default` gebaut, damit ein neues
/// Feld diese Probe anhaelt und die Messung erneut erzwingt.
#[test]
fn jede_geschriebene_session_toml_traegt_einen_obersten_schluessel() {
    let (_ordner, ablage) = ablage("sitzung-oberster-schluessel");
    let aermste = Sitzung {
        aktiv: Fensterseite::Links,
        editor: None,
        gitanteil: None,
        notizordner: None,
        terminrichtung: None,
        breiten: Breiten::default(),
        sichtbar: Sichtbarkeit {
            lesezeichen: false,
            erstes_dateifenster: false,
            zweites_dateifenster: false,
            vorschau: false,
            editor: false,
            git: false,
        },
        spalten: Spaltensichtbarkeit {
            groesse: false,
            geaendert: false,
            typ: false,
            marke: false,
        },
        fenster: [
            Dateifenster {
                aktiver_tab: 0,
                tabs: Vec::new(),
            },
            Dateifenster {
                aktiver_tab: 0,
                tabs: Vec::new(),
            },
        ],
    };

    for sitzung in [Sitzung::default(), aermste] {
        gesichert(&ablage, Datei::Sitzung, &sitzung).expect("schreiben gescheitert");
        let text = fs::read_to_string(ablage.pfad(Datei::Sitzung)).expect("lesen gescheitert");
        let dokument: toml::Table = toml::from_str(&text).expect("KRK schreibt gueltiges TOML");
        assert!(
            !dokument.is_empty(),
            "KRK hat eine session.toml ohne obersten Schluessel geschrieben: {text:?}"
        );
        let mut schluessel: Vec<&str> = dokument.keys().map(String::as_str).collect();
        schluessel.sort_unstable();
        assert_eq!(
            schluessel,
            ["aktiv", "breiten", "fenster", "sichtbar", "spalten"],
            "die aermste session.toml traegt andere oberste Schluessel: {text:?}"
        );
    }
}

/// Eine `session.toml` von 0 Bytes gilt als beschaedigt.
///
/// KRK schreibt sie nie so; das misst
/// [`jede_geschriebene_session_toml_traegt_einen_obersten_schluessel`] daneben.
/// Eine Datei ohne einen einzigen obersten Schluessel kann deshalb nicht aus
/// KRKs Feder stammen und ist kein erster Start.
#[test]
fn eine_leere_session_toml_gilt_als_beschaedigt() {
    beschaedigte_sitzung("sitzung-null-bytes", "");
}

/// Dieselbe Regel mit Zeichen in der Datei: nur Kommentare und Umbrueche.
///
/// Die Datei ist nicht leer, und die Frage „steht ueberhaupt ein oberster
/// Schluessel darin" ist trotzdem mit nein zu beantworten. Deshalb steht sie am
/// TOML-Dokument und nicht an der Dateilaenge.
#[test]
fn eine_session_toml_aus_lauter_kommentaren_gilt_als_beschaedigt() {
    beschaedigte_sitzung(
        "sitzung-nur-kommentare",
        "# hier stand einmal eine Sitzung\n\n# und jetzt nicht mehr\n",
    );
}

/// Die Rueckwaertsrichtung: eine `session.toml` aus einer **spaeteren** Fassung
/// kostet in einer frueheren die Sitzung nicht.
///
/// **Die Bedingung, unter der der Nutzer am 260907 die Strenge zugelassen
/// hat**, und ohne sie ist der Umbau nicht abgenommen. Der Entscheid nennt
/// diesen Preis als Contra seiner eigenen Moeglichkeit 2: `Sitzung` traegt
/// deshalb **kein** `#[serde(deny_unknown_fields)]`, und diese Probe ist die
/// Stelle, an der ein spaeteres Nachtragen der Marke rot wird.
///
/// Die zwei Haelften der Bestandsregel greifen `session.toml` damit verschieden
/// weit, und das ist der Zuschnitt und kein Versehen: einen **fehlenden**
/// obersten Schluessel schreibt KRK nie, einen **unbekannten** schreibt
/// vielleicht die naechste Fassung.
#[test]
fn eine_session_toml_aus_einer_spaeteren_fassung_behaelt_ihre_sitzung() {
    let (_ordner, ablage) = ablage("sitzung-spaetere-fassung");

    // Was eine spaetere Fassung schreiben koennte: ein neues oberstes Feld und
    // ein neuer Tisch, beide vor den Tischen dieser Fassung, wie TOML es
    // verlangt.
    let spaeter = "\
aktiv = \"rechts\"
zettel = \"zweiter\"
klangschema = \"gedaempft\"

[seitenleiste]
breite = 220.0

[[fenster]]
aktiver_tab = 0

[[fenster]]
aktiver_tab = 0
";
    fs::write(ablage.pfad(Datei::Sitzung), spaeter).expect("schreiben gescheitert");

    let geladen: Geladen<Sitzung> = geladen(&ablage, Datei::Sitzung);
    assert!(
        !geladen.ist_ersetzt(),
        "eine session.toml aus einer spaeteren Fassung gilt als beschaedigt: {:?}",
        geladen.ersetzung
    );
    assert!(
        !beiseitepfad(&ablage, Datei::Sitzung)
            .try_exists()
            .expect("try_exists gescheitert"),
        "eine session.toml aus einer spaeteren Fassung wurde zur Seite gelegt"
    );

    // Und die Felder, die diese Fassung kennt, sind angekommen: der Nutzer
    // behaelt seine Sitzung und bekommt nicht den Auslieferungszustand.
    assert_eq!(geladen.wert.aktiv, Fensterseite::Rechts);
}

/// H2.10: `session.toml` merkt den zuletzt geltenden Notizordner als Text,
/// vor den Tabellen, und liest ihn zurueck; die Datei ohne ihn haelt die Probe
/// darunter (`notizordner` ist dort `None`).
#[test]
fn eine_session_toml_merkt_den_notizordner() {
    let (_ordner, ablage) = ablage("sitzung-notizordner");
    let sitzung = Sitzung {
        notizordner: Some(PathBuf::from("/Volumes/X/notizen")),
        ..Sitzung::default()
    };
    let text = toml::to_string(&sitzung).expect("die Sitzung laesst sich schreiben");
    let zeile = "notizordner = \"/Volumes/X/notizen\"";
    let stelle = text
        .find(zeile)
        .unwrap_or_else(|| panic!("die Sitzung nennt den Ort nicht: {text}"));
    assert!(
        stelle < text.find("[breiten]").expect("die Tabelle breiten"),
        "der Ort steht hinter einer Tabelle: {text}"
    );
    fs::write(ablage.pfad(Datei::Sitzung), &text).expect("schreiben gescheitert");

    let geladen: Geladen<Sitzung> = geladen(&ablage, Datei::Sitzung);
    assert!(!geladen.ist_ersetzt(), "{:?}", geladen.ersetzung);
    assert_eq!(geladen.wert, sitzung);
}

/// Eine `session.toml` mit dem gefallenen Feld `zettel` laedt und behaelt jede
/// andere Angabe.
///
/// Von der Runde 9 bis zur krkhome-Arbeit schrieb KRK in jede Sitzung, welcher
/// der zwei Notizzettel zuletzt offen war. Mit dem Notizblatt ist das Feld
/// gefallen, und jede `session.toml` eines Nutzers, der KRK davor einmal
/// beendet hat, traegt es noch. Sie darf die Sitzung nicht kosten: dieselbe
/// Offenheit gegen unbekannte oberste Schluessel, die
/// [`eine_session_toml_aus_einer_spaeteren_fassung_behaelt_ihre_sitzung`] fuer
/// die Vorwaertsrichtung haelt, traegt hier die Rueckwaertsrichtung.
///
/// Die Datei ist so geschrieben, wie die Fassung davor sie schrieb, mit dem
/// Feld zwischen `editor` und `gitanteil`; jede andere Angabe weicht vom
/// Auslieferungszustand ab, damit ein stiller Rueckfall auf ihn auffiele.
#[test]
fn eine_session_toml_mit_dem_alten_zettelfeld_laedt_und_behaelt_alles_uebrige() {
    let (_ordner, ablage) = ablage("sitzung-altes-zettelfeld");
    let alt = "\
aktiv = \"rechts\"
editor = \"/Users/pruefung/Projekte/notiz.md\"
zettel = \"erster\"
gitanteil = 0.375

[breiten]
lesezeichen = 180.0
links = 520.5
editor = 480.0

[sichtbar]
lesezeichen = false
erstes_dateifenster = false
zweites_dateifenster = true
vorschau = false
editor = true
git = true

[spalten]
groesse = false
geaendert = true
typ = false
marke = false

[[fenster]]
aktiver_tab = 1

[[fenster.tabs]]
ordner = \"/Users/pruefung/Projekte\"

[[fenster.tabs]]
ordner = \"/Users/pruefung/Bilder\"
auswahl = \"urlaub.jpg\"

[[fenster]]
aktiver_tab = 0

[[fenster.tabs]]
ordner = \"/Volumes/Sicherung\"
";
    fs::write(ablage.pfad(Datei::Sitzung), alt).expect("schreiben gescheitert");

    let geladen: Geladen<Sitzung> = geladen(&ablage, Datei::Sitzung);
    assert!(
        !geladen.ist_ersetzt(),
        "eine session.toml mit dem alten Zettelfeld gilt als beschaedigt: {:?}",
        geladen.ersetzung
    );
    assert!(
        !beiseitepfad(&ablage, Datei::Sitzung)
            .try_exists()
            .expect("try_exists gescheitert"),
        "eine session.toml mit dem alten Zettelfeld wurde zur Seite gelegt"
    );

    let sitzung = geladen.wert;
    assert_eq!(sitzung.aktiv, Fensterseite::Rechts);
    assert_eq!(
        sitzung.editor,
        Some(PathBuf::from("/Users/pruefung/Projekte/notiz.md"))
    );
    assert_eq!(sitzung.gitanteil, Some(0.375));
    // Eine Sitzung aus der Zeit vor dem einstellbaren Ort merkt keinen.
    assert_eq!(sitzung.notizordner, None);
    assert_eq!(sitzung.breiten.lesezeichen, Some(180.0));
    assert_eq!(sitzung.breiten.links, Some(520.5));
    assert_eq!(sitzung.breiten.editor, Some(480.0));
    assert!(!sitzung.sichtbar.lesezeichen);
    assert!(!sitzung.sichtbar.erstes_dateifenster);
    assert!(sitzung.sichtbar.editor);
    assert!(sitzung.sichtbar.git);
    assert!(!sitzung.spalten.groesse);
    assert!(!sitzung.spalten.typ);
    assert!(!sitzung.spalten.marke);
    let links = sitzung.fenster(Fensterseite::Links);
    assert_eq!(links.aktiver_tab, 1);
    assert_eq!(links.tabs.len(), 2);
    assert_eq!(
        links.tabs[1].ordner,
        PathBuf::from("/Users/pruefung/Bilder")
    );
    assert_eq!(links.tabs[1].auswahl.as_deref(), Some("urlaub.jpg"));
    let rechts = sitzung.fenster(Fensterseite::Rechts);
    assert_eq!(rechts.tabs.len(), 1);
    assert_eq!(rechts.tabs[0].ordner, PathBuf::from("/Volumes/Sicherung"));

    // Beim naechsten Schreiben verschwindet das Feld: KRK schreibt, was es
    // kennt.
    gesichert(&ablage, Datei::Sitzung, &sitzung).expect("schreiben gescheitert");
    let neu = fs::read_to_string(ablage.pfad(Datei::Sitzung)).expect("lesen gescheitert");
    assert!(
        !neu.contains("zettel"),
        "KRK schreibt das gefallene Zettelfeld weiter: {neu}"
    );
}

/// Prueft, dass eine `session.toml` als beschaedigt gilt, und was dabei unter
/// dem Beiseitepfad steht.
///
/// Die Gegenstuecke sind [`beschaedigte_lesezeichen`] und dessen
/// [`Sicherungslage::Frei`]. Ein Wahlwert steht hier nicht daneben: die beiden
/// Rufer treffen beide die Haelfte „kein einziger oberster Schluessel", und die
/// traegt seit `d771ec6` immer [`Beiseite::Nicht`] — aus null obersten
/// Schluesseln ist kein Bestand zu sichern, und der eine Sicherungsplatz bliebe
/// gegen die Sicherung gesperrt, die ihn traegt.
fn beschaedigte_sitzung(zweck: &str, inhalt: &str) {
    let (_ordner, ablage) = ablage(zweck);
    fs::write(ablage.pfad(Datei::Sitzung), inhalt).expect("schreiben gescheitert");

    let geladen: Geladen<Sitzung> = geladen(&ablage, Datei::Sitzung);
    assert_eq!(geladen.wert, Sitzung::default());

    let ersetzung = geladen
        .ersetzung
        .expect("die Datei wurde ohne Meldung als Auslieferungszustand gelesen");
    assert!(
        matches!(ersetzung.grund, Grund::Beschaedigt(_)),
        "{ersetzung:?}"
    );

    let sicherung = beiseitepfad(&ablage, Datei::Sitzung);
    assert_eq!(ersetzung.beiseite, Beiseite::Nicht);
    assert!(
        !sicherung.try_exists().expect("try_exists gescheitert"),
        "der eine Sicherungsplatz ist mit einer Datei ohne Bestand belegt"
    );
    let meldung = melden(&ersetzung);
    assert!(
        !meldung.contains(&sicherung.display().to_string()),
        "die Meldung verspricht eine Sicherung, die es nicht gibt: {meldung}"
    );

    assert_eq!(
        fs::read_to_string(ablage.pfad(Datei::Sitzung)).expect("lesen gescheitert"),
        inhalt,
        "die Datei wurde ueberschrieben"
    );
}

/// Die drei von Hand gepflegten TOML-Dateien bleiben bei einer leeren Datei
/// still (C1.5 der Runde 16).
///
/// **Die sichtbar gesetzte Antwort und keine stillschweigende
/// Verallgemeinerung.** `Datei::leerbefund` beantwortet die Frage je Datei, und
/// diese Probe schreibt die heutige Antwort aus: `settings.toml`,
/// `readers.toml` und `keymap.toml` aendert der Nutzer von Hand und darf sie
/// leerraeumen. Die Trennung folgt seit dem 260907 einem Kriterium — schreibt
/// KRK die Datei selbst, oder pflegt der Nutzer sie von Hand?
///
/// **Welche Dateien die Probe meint, fragt sie an `Datei::leerbefund` und
/// zaehlt sie nicht auf.** Bis zur Runde 24 stand hier ein Filter, der
/// `bookmarks.toml` und `session.toml` namentlich ausnahm; `reported.toml` kam
/// daneben als dritte strenge Datei dazu und waere dem Filter durchgerutscht.
/// Die abgeleitete Frage kann das nicht.
///
/// **`session.toml` ist mit demselben Entscheid aus dieser Gruppe
/// ausgeschieden** und steht jetzt neben `bookmarks.toml`; die Probe dazu ist
/// [`eine_leere_session_toml_gilt_als_beschaedigt`]
/// (`shared/decisions/260821-0142_*_gilt-die-strenge-bestandsregel-auch-fuer-session-toml-und-keymap-toml.md`,
/// Moeglichkeit 2).
///
/// Fuer `readers.toml` sagt C1.5 mehr als „keine Meldung": eine leergeraeumte
/// Datei ergibt **kein Profil**, und jeder Ordner zeigt dann seine
/// Metadatenanzeige. Die zweite Haelfte steht deshalb unten als eigene
/// Zusicherung.
#[test]
fn eine_leere_datei_meldet_bei_den_drei_von_hand_gepflegten_nichts() {
    let (_ordner, ablage) = ablage("leerbefund-die-von-hand-gepflegten");
    for welche in toml_dateien().filter(|welche| welche.leerbefund() == Leerbefund::Vorgabe) {
        fs::write(ablage.pfad(welche), "").expect("schreiben gescheitert");
    }

    let belegung: Geladen<BelegungStellvertreter> = geladen(&ablage, Datei::Belegung);
    let eingestellt = geladene_einstellungen(&ablage);
    let (profile, meldungen) = geladene_leseprofile_mit_meldungen(&ablage);

    assert_eq!(
        profile.wert.zahl(),
        0,
        "eine leergeraeumte readers.toml ergibt ein Profil"
    );
    assert!(
        meldungen.is_empty(),
        "eine leergeraeumte readers.toml wird beanstandet: {meldungen:?}"
    );
    assert_eq!(
        fs::read_to_string(ablage.pfad(Datei::Leser)).expect("lesen gescheitert"),
        "",
        "die leergeraeumte readers.toml wurde neu angelegt"
    );

    for (welche, ersetzt, ersetzung) in [
        (Datei::Belegung, belegung.ist_ersetzt(), belegung.ersetzung),
        (
            Datei::Einstellungen,
            eingestellt.ist_ersetzt(),
            eingestellt.ersetzung,
        ),
        (Datei::Leser, profile.ist_ersetzt(), profile.ersetzung),
    ] {
        assert!(
            !ersetzt,
            "{} gilt leer als beschaedigt: {ersetzung:?}",
            welche.dateiname()
        );
        assert!(
            !beiseitepfad(&ablage, welche)
                .try_exists()
                .expect("try_exists gescheitert"),
            "{} wurde leer zur Seite gelegt",
            welche.dateiname()
        );
    }
}

/// Eine Rundreise ueber beide Sorten liefert byteweise dieselbe Datei.
///
/// **Das ist die Abnahme des Vorbehalts zu `#[serde(flatten)]`**, den der
/// Modulkopf von [`Ziel`] benennt: ob `toml` die Verbindung aus `flatten` und
/// `untagged` traegt, war am Papier nicht zu entscheiden. Geprueft wird
/// deshalb der ganze Weg, den das laufende Programm geht — schreiben, wieder
/// einlesen, ein zweites Mal schreiben — und beide Male muss derselbe Text
/// herauskommen.
#[test]
fn eine_rundreise_ueber_beide_sorten_liefert_dieselbe_datei() {
    let (_ordner, ablage) = ablage("lesezeichen-rundreise");
    let liste = gemischte_liste();

    gesichert(&ablage, Datei::Lesezeichen, &liste)
        .expect("bookmarks.toml laesst sich nicht schreiben");
    let erster = fs::read(ablage.pfad(Datei::Lesezeichen)).expect("lesen gescheitert");

    let geladen: Geladen<Lesezeichenliste> = geladen(&ablage, Datei::Lesezeichen);
    assert!(
        !geladen.ist_ersetzt(),
        "die geschriebene Datei liest sich nicht zurueck: {:?}",
        geladen.ersetzung
    );
    assert_eq!(geladen.wert, liste, "der Wert ueberlebt die Rundreise");

    gesichert(&ablage, Datei::Lesezeichen, &geladen.wert)
        .expect("bookmarks.toml laesst sich nicht ein zweites Mal schreiben");
    let zweiter = fs::read(ablage.pfad(Datei::Lesezeichen)).expect("lesen gescheitert");

    assert_eq!(erster, zweiter, "die Datei ist byteweise dieselbe");
}

/// Eine Rundreise ueber alle drei Sorten liefert dieselbe Datei (261016,
/// Akzeptanz (1) von Schritt 6 des Plans der sechs Felder): die Verbindung
/// tritt als dritte unmarkierte Sorte neben Ordner- und Textmarke, und die
/// zwei aelteren lesen sich unveraendert.
#[test]
fn eine_rundreise_ueber_alle_drei_sorten_liefert_dieselbe_datei() {
    let (_ordner, ablage) = ablage("lesezeichen-drei-sorten");
    let mut eintraege = gemischte_liste().eintraege;
    eintraege.insert(1, Lesezeichen::verbindung("NAS Buero"));
    let mut umbenannt = Lesezeichen::verbindung("Server");
    umbenannt.name = "Mein Server".to_owned();
    eintraege.push(umbenannt);
    let liste = Lesezeichenliste::aus(eintraege);

    gesichert(&ablage, Datei::Lesezeichen, &liste)
        .expect("bookmarks.toml laesst sich nicht schreiben");
    let erster = fs::read(ablage.pfad(Datei::Lesezeichen)).expect("lesen gescheitert");

    let geladen: Geladen<Lesezeichenliste> = geladen(&ablage, Datei::Lesezeichen);
    assert!(!geladen.ist_ersetzt(), "{:?}", geladen.ersetzung);
    assert_eq!(geladen.wert, liste, "der Wert ueberlebt die Rundreise");

    gesichert(&ablage, Datei::Lesezeichen, &geladen.wert)
        .expect("bookmarks.toml laesst sich nicht ein zweites Mal schreiben");
    let zweiter = fs::read(ablage.pfad(Datei::Lesezeichen)).expect("lesen gescheitert");
    assert_eq!(erster, zweiter, "die Datei ist byteweise dieselbe");
}

/// Ein Verbindungslesezeichen bringt in `bookmarks.toml` genau die zwei
/// Schluessel `name` und `verbindung` mit (261016, Akzeptanz (2) von Schritt 6,
/// Entscheidung 8).
///
/// **Was sie haelt, ist die Form der Datei**: die Probe baut das Lesezeichen
/// selbst aus dem Namen eines Entwurfs mit eindeutigen Feldwerten und sucht
/// jeden uebrigen Wert in der geschriebenen Datei. Faellt sie, hat
/// [`Ziel::Verbindung`] ein Feld bekommen, das geschrieben wird. **Was sie
/// nicht sieht:** aus welchem Feld der Betriebsweg Beschriftung und
/// `verbindung` baut; das haelt die Quelltextprobe
/// `anhaengen_einziehen_baut_das_lesezeichen_allein_aus_dem_namen` in
/// `crates/krk-ui/src/appkit/anwendung.rs`
/// (`issues/261016-0532_*_drei-proben-des-pakets-behaupten-mehr-als-sie-pruefen.md`).
#[test]
fn ein_verbindungslesezeichen_schreibt_allein_name_und_verbindung() {
    use krk_core::heimordner::eintraege::geheimnisse::{Geheimnisentwurf, Passwort};
    let entwurf = Geheimnisentwurf {
        name: "Freigabe-Name-7f3a".to_owned(),
        protokoll: "smb".to_owned(),
        adresse: "rechner-c41e.local/freigabe-9b20".to_owned(),
        konto: "konto-5d77".to_owned(),
        passwort: Passwort::neu("passwort-e18c".to_owned()),
        notizen: "notiz-2a96".to_owned(),
    };
    let (_ordner, ablage) = ablage("lesezeichen-verbindung-allein-name");
    let liste = Lesezeichenliste::aus(vec![Lesezeichen::verbindung(entwurf.name.clone())]);
    gesichert(&ablage, Datei::Lesezeichen, &liste)
        .expect("bookmarks.toml laesst sich nicht schreiben");
    let text = fs::read_to_string(ablage.pfad(Datei::Lesezeichen)).expect("lesen gescheitert");

    assert!(
        text.contains(&entwurf.name),
        "der Name steht darin:\n{text}"
    );
    for wert in [
        "rechner-c41e",
        "freigabe-9b20",
        "konto-5d77",
        "passwort-e18c",
        "notiz-2a96",
    ] {
        assert!(
            !text.contains(wert),
            "{wert} steht in bookmarks.toml:\n{text}"
        );
    }
    let schluessel: Vec<&str> = text
        .lines()
        .filter_map(|zeile| zeile.split_once(" = ").map(|(links, _)| links.trim()))
        .collect();
    assert_eq!(schluessel, ["name", "verbindung"], "{text}");
}

/// Eine Ordnermarke mit gemerktem Eintrag uebersteht die Rundreise, und eine
/// ohne schreibt kein Feld `auswahl` (260925).
///
/// Die zweite Haelfte ist die Zusage an bestehende Dateien: eine Marke aus der
/// Zeit vor dem Feld wird gelesen und wieder geschrieben, ohne dass eine Zeile
/// hinzukommt.
#[test]
fn eine_ordnermarke_mit_gemerktem_eintrag_uebersteht_die_rundreise() {
    let (_ordner, ablage) = ablage("lesezeichen-auswahl");
    let liste = Lesezeichenliste::aus(vec![
        Lesezeichen {
            name: "Bericht".to_owned(),
            ziel: Ziel::Ordner {
                ordner: PathBuf::from("/p/berichte"),
                auswahl: Some("quartal.pdf".to_owned()),
            },
        },
        Lesezeichen::neu("Projekte", "/p"),
    ]);

    gesichert(&ablage, Datei::Lesezeichen, &liste)
        .expect("bookmarks.toml laesst sich nicht schreiben");
    let text = fs::read_to_string(ablage.pfad(Datei::Lesezeichen)).expect("lesen gescheitert");
    assert_eq!(
        text.matches("auswahl = ").count(),
        1,
        "allein die Marke mit gemerktem Eintrag traegt das Feld:\n{text}"
    );

    let geladen: Geladen<Lesezeichenliste> = geladen(&ablage, Datei::Lesezeichen);
    assert!(!geladen.ist_ersetzt(), "{:?}", geladen.ersetzung);
    assert_eq!(
        geladen.wert, liste,
        "der gemerkte Eintrag ueberlebt die Rundreise"
    );
}

/// Die geschriebene Datei bleibt von Hand lesbar (C6, zwoelftes
/// Abnahmekriterium, und C7/C11 der Runde 1).
///
/// Festgemacht an dem, was **nicht** darin steht: keine geschachtelte Tabelle
/// unter einem Eintrag und keine Sortenkennung. Die unmarkierte Auswahl [`Ziel`]
/// legt die Felder der gewaehlten Sorte unmittelbar neben `name`.
#[test]
fn die_geschriebene_datei_traegt_weder_geschachtelte_tabelle_noch_sortenkennung() {
    let (_ordner, ablage) = ablage("lesezeichen-lesbar");
    gesichert(&ablage, Datei::Lesezeichen, &gemischte_liste())
        .expect("bookmarks.toml laesst sich nicht schreiben");
    let text = fs::read_to_string(ablage.pfad(Datei::Lesezeichen)).expect("lesen gescheitert");

    for kopf in text.lines().filter(|zeile| zeile.starts_with('[')) {
        assert_eq!(
            kopf.trim(),
            "[[eintraege]]",
            "die Datei traegt eine geschachtelte Tabelle:\n{text}"
        );
    }
    for kennung in ["typ", "sorte", "art", "ziel"] {
        assert!(
            !text.contains(&format!("{kennung} =")),
            "die Datei traegt eine Sortenkennung `{kennung}`:\n{text}"
        );
    }
    assert!(text.contains("ordner = "), "die Ordnermarke fehlt:\n{text}");
    assert!(
        text.contains("zeileninhalt = "),
        "die Textmarke fehlt:\n{text}"
    );
}

/// Gueltig heisst fuer eine Textmarke allein, dass die Datei da ist (C6).
///
/// Eine Frage an das Dateisystem und **kein Lesevorgang**: der gemerkte
/// Zeileninhalt kommt darin nicht vor. Die Probe haelt beides fest — die
/// vorhandene Datei ist gueltig, obwohl ihr Inhalt mit dem gemerkten nichts zu
/// tun hat, und ein Ordner an der Stelle der Datei ist es nicht.
#[test]
fn eine_textmarke_ist_gueltig_solange_ihre_datei_da_ist() {
    let ordner = Pruefordner::neu("textmarke-gueltigkeit");
    let datei = ordner.pfad().join("notiz.md");
    fs::write(&datei, b"ein ganz anderer Inhalt\n").expect("schreiben gescheitert");

    assert!(
        Lesezeichen::textstelle("Da", &datei, 7, "eine Zeile, die dort nicht steht").gueltig(),
        "ein abweichender Zeileninhalt macht die Marke nicht ungueltig"
    );
    assert!(!Lesezeichen::textstelle("Weg", ordner.pfad().join("fort.md"), 1, "x").gueltig());
    assert!(
        !Lesezeichen::textstelle("Ordner", ordner.pfad(), 1, "x").gueltig(),
        "ein Ordner ist kein Ziel fuer eine Textmarke"
    );
}

/// Die Gueltigkeitspruefung **oeffnet und liest die Datei nicht** (C6, Schritt
/// 12).
///
/// Die Zusage ist der tragende Grund der Antwort vom 260808-0017
/// (`decisions/260807-2147_*_wie-weit-reicht-die-suche-in-der-naehe-einer-textmarke.md`):
/// die Leiste stellt diese Frage bei jedem Neuaufbau ihrer Liste fuer jede
/// Marke, und ein Lesevorgang je Marke waere etwas anderes als eine Frage an
/// das Dateisystem.
///
/// Die Probe nimmt der Datei jedes Leserecht. Ihre Groesse und ihr Typ bleiben
/// erfragbar, ihr Inhalt nicht — wer sie oeffnen wollte, bekaeme
/// `PermissionDenied`. Bleibt die Marke dabei gueltig, hat die Pruefung nicht
/// gelesen.
///
/// **Unter root belegt die Probe nichts**, weil Zugriffsrechte dann nicht
/// greifen; dieselbe Einschraenkung steht bei
/// [`eine_nicht_lesbare_datei_fuehrt_ebenso_zum_auslieferungszustand`]. Sie
/// bricht deshalb erkennbar ab, statt still durchzugehen und eine Zusage
/// vorzutaeuschen. Die Regel dahinter und der Nutzerentscheid vom 260907-0823
/// stehen an `gemeinsam::rechtesperre_haelt_oder_abbruch`.
#[test]
fn die_gueltigkeitspruefung_kommt_ohne_lesen_der_datei_aus() {
    use std::os::unix::fs::PermissionsExt;

    let ordner = Pruefordner::neu("textmarke-ohne-lesen");
    let datei = ordner.pfad().join("verschlossen.md");
    fs::write(&datei, b"eine Zeile\n").expect("schreiben gescheitert");
    fs::set_permissions(&datei, fs::Permissions::from_mode(0o000))
        .expect("die Rechte lassen sich nicht entziehen");

    rechtesperre_haelt_oder_abbruch(
        "die Gueltigkeitspruefung einer Textmarke oeffnet die Datei nicht (C6)",
        fs::read(&datei).is_err(),
    );
    assert!(
        Lesezeichen::textstelle("Verschlossen", &datei, 1, "eine Zeile").gueltig(),
        "gueltig() hat die Datei zu oeffnen versucht, statt nur nach ihr zu fragen"
    );

    // Das Gegenstueck: verschwindet die Datei, ist die Marke ungueltig. Das ist
    // der einzige Grund, aus dem sie es wird.
    fs::set_permissions(&datei, fs::Permissions::from_mode(0o600))
        .expect("die Rechte lassen sich nicht zuruecksetzen");
    fs::remove_file(&datei).expect("die Pruefdatei laesst sich nicht loeschen");
    assert!(!Lesezeichen::textstelle("Verschlossen", &datei, 1, "eine Zeile").gueltig());
}

// ---------------------------------------------------------------------------
// Was eine neue Fassung an den von Hand gepflegten Dateien mitbringt
// ---------------------------------------------------------------------------
//
// `ablage::neuerungen` haelt die eingebettete Auslieferungsfassung gegen die
// Datei des Nutzers und liefert die Namen der Unterschiede in beide Richtungen.
// Geschrieben wird dabei nichts; die Proben pruefen das mit, indem sie ihre
// Dateien selbst hinlegen und den Bestand danach unveraendert vorfinden.

/// Erhebt die Neuerungen unter der Schreibsperre, so wie der Start es tut.
///
/// **Die drei eigentlichen Leser laufen mit, und deshalb sieht diese Stelle wie
/// ein Start aus und nicht wie ein Aufruf.** Ob eine Ablagedatei beschaedigt
/// ist, sagt allein ihr Leser, und `neuerungen::erheben` nimmt sein Urteil
/// entgegen, statt es daneben herzuleiten. Ein von Hand gesetztes Urteil
/// pruefte gerade die Kopplung nicht, um die es in diesen Proben geht.
///
/// **`einstellungen::laden` und `leseprofile::laden` legen ihre Datei dabei an,
/// wenn sie fehlt** — genau wie beim Start. Die eine Probe, die drei fehlende
/// Dateien braucht, faehrt ihren Durchgang deshalb selbst.
fn erhobene_neuerungen(ablage: &Ablage) -> Bestand {
    ablage
        .durchgang(|zugang| {
            let urteile = Leserurteile {
                belegung: belegung::laden(zugang).ist_ersetzt(),
                einstellungen: einstellungen::laden(zugang).ist_ersetzt(),
                leseprofile: leseprofile::laden(zugang).0.ist_ersetzt(),
            };
            neuerungen::erheben(zugang, urteile)
        })
        .expect("die Schreibsperre laesst sich nicht nehmen")
}

/// Die Ablagedateien, die ueberhaupt einen Unterschied tragen koennen.
///
/// **Eine abgeleitete Frage und keine zweite Liste**: eine weitere Ablagedatei
/// mit einer Vergleichsform steht hier von selbst, und eine von Hand gepflegte
/// Liste koennte es nicht.
fn verglichene_dateien() -> impl Iterator<Item = Datei> {
    Datei::ALLE
        .into_iter()
        .filter(|welche| Vergleichsform::fuer(*welche) != Vergleichsform::Nicht)
}

/// Die eingebettete Auslieferungsfassung einer verglichenen Ablagedatei.
///
/// Vollstaendig ueber [`Datei`]: eine weitere Ablagedatei haelt auch diese Probe
/// an, statt still an einer Datei weniger zu pruefen.
fn auslieferungstext(welche: Datei) -> &'static str {
    match welche {
        Datei::Belegung => belegung::AUSLIEFERUNGSTEXT,
        Datei::Einstellungen => einstellungen::AUSLIEFERUNGSTEXT,
        Datei::Leser => leseprofile::AUSLIEFERUNGSTEXT,
        Datei::Lesezeichen | Datei::Sitzung | Datei::Merker | Datei::Geschuetzt => panic!(
            "{} wird nicht verglichen und hat keine eingebettete Auslieferungsfassung",
            welche.dateiname()
        ),
    }
}

/// Legt jede verglichene Ablagedatei woertlich aus ihrer Auslieferungsfassung
/// an — der Zustand unmittelbar nach dem ersten Start.
fn auslieferungsfassungen_schreiben(ablage: &Ablage) {
    for welche in verglichene_dateien() {
        fs::write(ablage.pfad(welche), auslieferungstext(welche))
            .expect("die Auslieferungsfassung laesst sich nicht hinlegen");
    }
}

/// Schneidet den ersten Block einer Tabellenfolge aus einem Auslieferungstext
/// heraus und liefert den Rest samt dem Namen des herausgeschnittenen Blocks.
///
/// **Am Text und nicht an einer wieder ausgeschriebenen `toml::Table`.** Ein
/// Rundlauf durch `toml::to_string` sortierte die Schluessel jedes Tisches neu
/// und koennte dabei einen Wert hinter eine Untertabelle schieben, was TOML
/// nicht zulaesst. Der Schnitt am Text laesst jede uebrige Zeile so stehen, wie
/// die Auslieferungsfassung sie fuehrt.
fn ohne_den_ersten_block(text: &str, tisch: &str, schluessel: &str) -> (String, String) {
    // **Gesucht wird die Kopfzeile und nicht die Zeichenfolge.** Beide
    // Auslieferungsfassungen erklaeren ihren eigenen Aufbau im Kommentarkopf und
    // schreiben `[[profil]]` dort aus; wer ohne die Zeilenumbrueche sucht,
    // findet den Fliesstext und nicht den ersten Block.
    let kopf = format!("\n[[{tisch}]]\n");
    let anfang = text
        .find(&kopf)
        .map(|stelle| stelle + 1)
        .unwrap_or_else(|| panic!("die Auslieferungsfassung fuehrt keinen Block [[{tisch}]]"));
    let ende = text[anfang..]
        .find(&kopf)
        .map(|stelle| stelle + anfang + 1)
        .unwrap_or_else(|| panic!("die Auslieferungsfassung fuehrt nur einen Block [[{tisch}]]"));

    let block: toml::Table =
        toml::from_str(&text[anfang..ende]).expect("der Block ist kein gueltiges TOML");
    let name = block
        .get(tisch)
        .and_then(toml::Value::as_array)
        .and_then(|folge| folge.first())
        .and_then(|eintrag| eintrag.get(schluessel))
        .and_then(toml::Value::as_str)
        .unwrap_or_else(|| panic!("der erste Block [[{tisch}]] nennt kein {schluessel}"))
        .to_owned();

    (format!("{}{}", &text[..anfang], &text[ende..]), name)
}

/// Die Zeile einer Ablagedatei im Bestand.
fn zeile(bestand: &Bestand, welche: Datei) -> &krk_core::ablage::neuerungen::Neuerungen {
    bestand
        .fuer(welche)
        .unwrap_or_else(|| panic!("{} steht nicht im Bestand", welche.dateiname()))
}

/// Eine Nutzerdatei, die es nicht gibt, liefert keine Neuerung.
///
/// **`keymap.toml` ist der Fall, um den es geht**, und deshalb steht sie hier
/// namentlich neben dem Rundlauf ueber alle verglichenen Dateien: KRK legt sie
/// nie an, und auf einer frischen Installation gibt es sie gar nicht. Wer sie
/// als leere Datei liest, meldet dem Nutzer jede ausgelieferte Funktion als
/// Neuerung — eine Meldung, die formal stimmt und nichts sagt.
///
/// **Sie faehrt ihren Durchgang selbst und nimmt nicht [`erhobene_neuerungen`].**
/// Die drei Leser dort legen `settings.toml` und `readers.toml` an, wenn sie
/// fehlen; dann stuende hier nur noch eine der drei Dateien nicht da, und die
/// Probe pruefte ihren eigenen Gegenstand nicht mehr. Ohne einen Lauf der Leser
/// hat niemand etwas verworfen, und `Leserurteile::unversehrt` sagt genau das.
#[test]
fn eine_nutzerdatei_die_es_nicht_gibt_liefert_keine_neuerung() {
    let (_ordner, ablage) = ablage("neuerungen-fehlende-datei");
    let bestand = ablage
        .durchgang(|zugang| neuerungen::erheben(zugang, Leserurteile::unversehrt()))
        .expect("die Schreibsperre laesst sich nicht nehmen");

    assert_eq!(
        bestand.dateien().len(),
        verglichene_dateien().count(),
        "der Bestand fuehrt nicht je verglichener Ablagedatei eine Zeile"
    );
    for welche in verglichene_dateien() {
        let zeile = zeile(&bestand, welche);
        assert!(
            !ablage.pfad(welche).exists(),
            "{} steht auf der Platte; die Probe prueft den falschen Zustand",
            welche.dateiname()
        );
        assert_eq!(
            zeile.befund,
            Befund::Fehlt,
            "{} liegt nicht da und muesste als fehlend gelten",
            welche.dateiname()
        );
        assert!(
            !zeile.traegt_unterschied(),
            "{} liefert eine Neuerung, obwohl es die Datei nicht gibt: {:?} / {:?}",
            welche.dateiname(),
            zeile.nur_ausgeliefert,
            zeile.nur_beim_nutzer
        );
    }

    assert_eq!(
        zeile(&bestand, Datei::Belegung).befund,
        Befund::Fehlt,
        "keymap.toml entsteht auf einer frischen Installation nie und darf nichts melden"
    );
    assert_eq!(
        neuerungen::startzeile(&bestand, None),
        None,
        "ohne Unterschied gibt es keine Startzeile"
    );
}

/// Jede verglichene Ablagedatei hat eine eingebettete Auslieferungsfassung.
///
/// **Was der Uebersetzer hier nicht haelt.** `Vergleichsform::fuer` und die
/// private `auslieferung` in `ablage/neuerungen.rs` sind je fuer sich
/// vollstaendig ueber `Datei`; dass sie **dieselben** Dateien bejahen, sagt
/// keine der beiden. Eine weitere Ablagedatei mit einer Vergleichsform, aber ohne
/// eingebettete Fassung liesse sich nicht vergleichen und faellt aus dem
/// Bestand heraus, ohne dass jemand es merkt.
#[test]
fn jede_verglichene_ablagedatei_hat_eine_eingebettete_fassung() {
    let (_ordner, ablage) = ablage("neuerungen-paarung");
    auslieferungsfassungen_schreiben(&ablage);
    let bestand = erhobene_neuerungen(&ablage);

    let erwartet: Vec<Datei> = verglichene_dateien().collect();
    let gefunden: Vec<Datei> = bestand.dateien().iter().map(|zeile| zeile.welche).collect();
    assert_eq!(
        gefunden, erwartet,
        "der Bestand fuehrt nicht genau die verglichenen Ablagedateien, in der Reihenfolge \
         von Datei::ALLE"
    );
    for zeile in bestand.dateien() {
        assert_eq!(
            zeile.befund,
            Befund::Verglichen,
            "{} steht da und ist gueltig, wurde aber nicht verglichen",
            zeile.welche.dateiname()
        );
    }
}

/// Auf einer frischen Installation meldet der erste Start keine Neuerung.
///
/// **Die Probe daneben legt die Dateien selbst hin, diese laesst sie
/// entstehen.** Gefahren wird die Reihenfolge des Starts: `einstellungen::laden`
/// und `leseprofile::laden` legen `settings.toml` und `readers.toml` in
/// **diesem** Durchgang an, und erst danach erhebt der Vergleich. Beide tragen
/// dann keinen Unterschied, weil sie woertlich aus der Auslieferungsfassung
/// entstanden sind, und `keymap.toml` traegt keinen, weil KRK sie nie anlegt
/// und der Vergleich nur vergleicht, was dasteht.
///
/// Erhoebe der Start **vor** den zwei Ladern, faende er zwei Dateien vor, die
/// es in dieser Sekunde noch nicht gibt, und meldete dem Nutzer am ersten Tag
/// jeden Eintrag als Neuerung. Dass die Erhebung in `krk-ui` wirklich hinter
/// ihnen steht, haelt
/// `neuerungsproben::die_erhebung_steht_im_durchgang_hinter_den_zwei_ladern`
/// in `krk-ui/src/appkit/anwendung.rs`; hier steht, was diese Reihenfolge
/// bewirkt.
#[test]
fn auf_einer_frischen_installation_meldet_der_erste_start_keine_neuerung() {
    let (_ordner, ablage) = ablage("neuerungen-frische-installation");

    let bestand = ablage
        .durchgang(|zugang| {
            let urteile = Leserurteile {
                belegung: belegung::laden(zugang).ist_ersetzt(),
                einstellungen: einstellungen::laden(zugang).ist_ersetzt(),
                leseprofile: leseprofile::laden(zugang).0.ist_ersetzt(),
            };
            neuerungen::erheben(zugang, urteile)
        })
        .expect("die Schreibsperre laesst sich nicht nehmen");

    assert_eq!(
        zeile(&bestand, Datei::Belegung).befund,
        Befund::Fehlt,
        "keymap.toml entsteht beim ersten Start nicht und darf nicht verglichen werden"
    );
    for welche in [Datei::Einstellungen, Datei::Leser] {
        assert_eq!(
            zeile(&bestand, welche).befund,
            Befund::Verglichen,
            "{} ist beim ersten Start entstanden und muesste verglichen sein",
            welche.dateiname()
        );
    }
    assert!(
        !bestand.traegt_unterschied(),
        "der erste Start einer frischen Installation meldet einen Unterschied: {:?}",
        bestand.dateien()
    );
    assert_eq!(neuerungen::startzeile(&bestand, None), None);
}

/// Eine Nutzerdatei, die der Auslieferungsfassung gleicht, liefert keine
/// Neuerung.
///
/// Der Zustand unmittelbar nach dem ersten Start: KRK hat die Dateien woertlich
/// aus den eingebetteten Fassungen angelegt. Meldete der Vergleich hier etwas,
/// meldete er es bei jedem Nutzer.
#[test]
fn eine_nutzerdatei_wie_die_auslieferungsfassung_liefert_keine_neuerung() {
    let (_ordner, ablage) = ablage("neuerungen-gleichstand");
    auslieferungsfassungen_schreiben(&ablage);

    let bestand = erhobene_neuerungen(&ablage);
    for zeile in bestand.dateien() {
        assert!(
            !zeile.traegt_unterschied(),
            "{} meldet einen Unterschied zu ihrer eigenen Auslieferungsfassung: {:?} / {:?}",
            zeile.welche.dateiname(),
            zeile.nur_ausgeliefert,
            zeile.nur_beim_nutzer
        );
    }
    assert!(!bestand.traegt_unterschied());
    assert_eq!(neuerungen::startzeile(&bestand, None), None);
}

/// Ein aus `readers.toml` entferntes Profil steht in der Hinrichtung, ein
/// eigenes Profil des Nutzers in der Gegenrichtung.
///
/// `readers.toml` ist die eine Datei, an der die Zusage „in beide Richtungen"
/// wirklich beide fuellt: ein `[[profil]]` mit einem eigenen Namen ist dort der
/// gewoehnliche Fall und kein Schaden.
#[test]
fn ein_entferntes_profil_steht_in_der_hinrichtung_und_ein_eigenes_in_der_gegenrichtung() {
    let (_ordner, ablage) = ablage("neuerungen-leseprofile");
    auslieferungsfassungen_schreiben(&ablage);

    let (rest, entfernter_name) =
        ohne_den_ersten_block(leseprofile::AUSLIEFERUNGSTEXT, "profil", "name");
    let eigenes =
        "\n[[profil]]\nname = \"Mein eigener Ort\"\nkennzeichen = '^eigenes-kennzeichen$'\n";
    fs::write(ablage.pfad(Datei::Leser), format!("{rest}{eigenes}"))
        .expect("readers.toml laesst sich nicht hinlegen");

    let bestand = erhobene_neuerungen(&ablage);
    let zeile = zeile(&bestand, Datei::Leser);
    assert_eq!(zeile.befund, Befund::Verglichen);
    assert_eq!(
        zeile.nur_ausgeliefert,
        vec![entfernter_name],
        "die Hinrichtung nennt nicht genau das entfernte Profil"
    );
    assert_eq!(
        zeile.nur_beim_nutzer,
        vec![String::from("Mein eigener Ort")],
        "die Gegenrichtung nennt nicht genau das eigene Profil"
    );
}

/// C6.3 des Spec der Bildfolge: eine `readers.toml` von vor der Bildfolge
/// fuehrt die zwei Fotoprofile nicht, und der Vergleich nennt genau diese zwei
/// Namen in der Hinrichtung; die Startzeile zaehlt sie mit.
///
/// **Die Nutzerdatei ist die Auslieferungsfassung bis vor dem Jahresprofil**,
/// am Text geschnitten wie bei [`ohne_den_ersten_block`]. Dass die zwei
/// Fotoprofile die letzten Bloecke sind, setzt die Probe nicht voraus, sondern
/// prueft es mit: stuende ein anderes Profil dahinter, naennte die Hinrichtung
/// auch dessen Namen, und die Gleichheit unten waere rot.
#[test]
fn eine_readers_toml_ohne_die_fotoprofile_meldet_genau_ihre_zwei_namen() {
    let (_ordner, ablage) = ablage("neuerungen-fotoprofile");
    auslieferungsfassungen_schreiben(&ablage);

    let text = leseprofile::AUSLIEFERUNGSTEXT;
    let jahr = text
        .find("name = \"Fotos: ein Jahr\"")
        .expect("die Auslieferungsfassung fuehrt das Jahresprofil");
    let anfang = text[..jahr]
        .rfind("\n[[profil]]\n")
        .expect("das Jahresprofil steht in einem Block [[profil]]");
    fs::write(ablage.pfad(Datei::Leser), &text[..=anfang])
        .expect("readers.toml laesst sich nicht hinlegen");

    let bestand = erhobene_neuerungen(&ablage);
    let zeile = zeile(&bestand, Datei::Leser);
    assert_eq!(zeile.befund, Befund::Verglichen);
    assert_eq!(
        zeile.nur_ausgeliefert,
        vec![
            String::from("Fotos: ein Jahr"),
            String::from("Fotos: ein Monat")
        ],
        "die Hinrichtung nennt nicht genau die zwei Fotoprofile"
    );
    assert!(
        zeile.nur_beim_nutzer.is_empty(),
        "{:?}",
        zeile.nur_beim_nutzer
    );
    let startzeile = neuerungen::startzeile(&bestand, None).expect("es gibt eine Startzeile");
    assert!(
        startzeile.starts_with("Neu in dieser Fassung: 2 Einträge in readers.toml. "),
        "die Startzeile zaehlt die zwei Fotoprofile nicht: {startzeile}"
    );
    let blatt = neuerungen::blatttext(&bestand);
    for name in ["Fotos: ein Jahr", "Fotos: ein Monat"] {
        assert!(
            blatt.contains(name),
            "das Blatt nennt {name} nicht:\n{blatt}"
        );
    }
}

/// Eine `keymap.toml` ohne eine ausgelieferte `id` liefert genau diese `id`.
#[test]
fn eine_keymap_ohne_eine_ausgelieferte_id_liefert_genau_diese_id() {
    let (_ordner, ablage) = ablage("neuerungen-belegung");
    auslieferungsfassungen_schreiben(&ablage);

    let (rest, entfernte_id) = ohne_den_ersten_block(belegung::AUSLIEFERUNGSTEXT, "funktion", "id");
    fs::write(ablage.pfad(Datei::Belegung), rest).expect("keymap.toml laesst sich nicht hinlegen");

    let bestand = erhobene_neuerungen(&ablage);
    let zeile = zeile(&bestand, Datei::Belegung);
    assert_eq!(zeile.befund, Befund::Verglichen);
    assert_eq!(
        zeile.nur_ausgeliefert,
        vec![entfernte_id],
        "die Hinrichtung nennt nicht genau die entfernte Funktion"
    );
    assert!(
        zeile.nur_beim_nutzer.is_empty(),
        "die Gegenrichtung ist bei keymap.toml bauartbedingt leer, hier steht {:?}",
        zeile.nur_beim_nutzer
    );
}

/// Eine `settings.toml` ohne `terminal` und ohne `notizordner` liefert genau
/// diese beiden Schluessel, in der Reihenfolge, die `toml::Table` liefert.
///
/// Die Datei traegt hier nichts als einen Kommentar. Das ist kein Schaden,
/// sondern `Leerbefund::Vorgabe`: `settings.toml` pflegt der Nutzer von Hand
/// und darf sie bis auf ihre Kommentare leerraeumen. Den zweiten Schluessel
/// fuehrt die Auslieferungsfassung ab Schritt 2.3 des Plans
/// `260926-1506_*_plan-home-menue-und-einstellbarer-ort.md`; bis dahin ist
/// diese Probe rot.
#[test]
fn eine_settings_ohne_terminal_liefert_genau_diesen_schluessel() {
    let (_ordner, ablage) = ablage("neuerungen-einstellungen");
    auslieferungsfassungen_schreiben(&ablage);
    fs::write(
        ablage.pfad(Datei::Einstellungen),
        b"# leergeraeumt bis auf diese Zeile\n",
    )
    .expect("settings.toml laesst sich nicht hinlegen");

    let bestand = erhobene_neuerungen(&ablage);
    let zeile = zeile(&bestand, Datei::Einstellungen);
    assert_eq!(zeile.befund, Befund::Verglichen);
    assert_eq!(
        zeile.nur_ausgeliefert,
        vec![String::from("notizordner"), String::from("terminal")],
        "die Hinrichtung nennt nicht genau die fehlenden obersten Schluessel"
    );
    assert!(zeile.nur_beim_nutzer.is_empty());
}

/// Warum die Gegenrichtung bei `keymap.toml` und `settings.toml`
/// bauartbedingt leer bleibt: ein unbekannter Eintrag macht die Datei
/// beschaedigt, und sie kommt gar nicht bis zum Vergleich.
///
/// **Ohne diese Probe waere „ist bauartbedingt leer" eine Behauptung im
/// Modulkopf von `ablage/neuerungen.rs`.** Sie haelt zwei der Stellen, an denen
/// die Bauart haengt: `deny_unknown_fields` an `Einstellungsdatei` und die
/// Abweisung einer unbekannten Kennung in `Belegung::bauen`. Wer eine von
/// beiden aufhebt, laesst diese Probe rot werden, statt jene Begruendung still
/// falsch zu machen.
///
/// **Sie haelt sie nicht mehr allein, und der Satz „die zwei Stellen, an denen
/// die Bauart wirklich haengt" stand bis zum 260911 zu Unrecht hier.** Eine
/// Datei ist beschaedigt, sobald ihr eigener Leser sie verwirft, und dafuer gibt
/// es je Datei mehrere Wege: an `keymap.toml` allein vier Werte von
/// `Belegungsfehler`. Die drei Wege, die neben dem unbekannten Eintrag stehen,
/// halten die drei Proben darunter
/// (`eine_keymap_in_falscher_schreibweise_…`, `eine_settings_mit_falschem_typ_…`,
/// `eine_readers_mit_verschriebenem_bausteintisch_…`). Diese hier ist der Fall
/// des unbekannten Eintrags und damit zugleich die Probe, die die Begruendung
/// der leeren Gegenrichtung traegt.
#[test]
fn ein_unbekannter_eintrag_macht_settings_und_keymap_beschaedigt() {
    let (_ordner, ablage) = ablage("neuerungen-unbekannter-eintrag");
    auslieferungsfassungen_schreiben(&ablage);
    fs::write(
        ablage.pfad(Datei::Einstellungen),
        format!(
            "{}\nunbekannter_schluessel = \"irgendwas\"\n",
            einstellungen::AUSLIEFERUNGSTEXT
        ),
    )
    .expect("settings.toml laesst sich nicht hinlegen");
    fs::write(
        ablage.pfad(Datei::Belegung),
        format!(
            "{}\n[[funktion]]\nid = \"gibt_es_nicht\"\nname = \"Gibt es nicht\"\ntasten = []\n",
            belegung::AUSLIEFERUNGSTEXT
        ),
    )
    .expect("keymap.toml laesst sich nicht hinlegen");

    // Erst der Befund der eigentlichen Leser: fuer sie sind beide Dateien
    // beschaedigt, und KRK arbeitet auf dem Auslieferungszustand weiter.
    assert!(
        geladene_einstellungen(&ablage).ersetzung.is_some(),
        "ein unbekannter oberster Schluessel muss settings.toml beschaedigen \
         (deny_unknown_fields an Einstellungsdatei)"
    );
    assert!(
        ablage
            .durchgang(belegung::laden)
            .expect("die Schreibsperre laesst sich nicht nehmen")
            .ersetzung
            .is_some(),
        "eine unbekannte Kennung muss keymap.toml beschaedigen \
         (Belegungsfehler::UnbekannteFunktion in Belegung::bauen)"
    );

    // Und deshalb der Befund hier: nicht verglichen, in keiner Richtung.
    let bestand = erhobene_neuerungen(&ablage);
    for welche in [Datei::Einstellungen, Datei::Belegung] {
        let zeile = zeile(&bestand, welche);
        assert_eq!(
            zeile.befund,
            Befund::Ersetzt,
            "{} ist fuer ihren Leser beschaedigt und darf nicht verglichen werden",
            welche.dateiname()
        );
        assert!(
            !zeile.traegt_unterschied(),
            "{} traegt einen Unterschied, obwohl sie gar nicht verglichen wird: {:?} / {:?}",
            welche.dateiname(),
            zeile.nur_ausgeliefert,
            zeile.nur_beim_nutzer
        );
    }
    assert_eq!(
        zeile(&bestand, Datei::Leser).befund,
        Befund::Verglichen,
        "readers.toml ist unversehrt und muss verglichen werden"
    );

    // Und das Blatt sagt es dem Nutzer mit dem Wort, das `Grund::beschreibung`
    // ihm in der Statuszeile schon hingeschrieben hat.
    let text = neuerungen::blatttext(&bestand);
    assert!(
        text.contains("Diese Datei ist beschädigt und wird deshalb nicht verglichen."),
        "der Blatttext sagt nicht, warum die zwei Dateien nicht verglichen sind:\n{text}"
    );
}

// ---------------------------------------------------------------------------
// Beschaedigt sagt der eigene Leser, und nicht das rohe TOML
// ---------------------------------------------------------------------------
//
// Die drei Proben darunter sind die drei Faelle, die bis zum 260911 durch den
// Vergleich liefen: gueltiges TOML, das seinem eigentlichen Leser nicht genuegt
// (`circles/260910-0707-krk-meldet-neuerungen-in-readers-settings-keymap/issues/
// 260911-1838_*_der-neuerungsvergleich-entscheidet-beschaedigt-am-rohen-toml-und-nicht-am-leser-der-datei.md`).
// Jede von ihnen prueft dreierlei in dieser Reihenfolge: die Datei ist
// gueltiges TOML, ihr Leser verwirft sie trotzdem, und der Bestand traegt
// deshalb `Befund::Ersetzt` ohne einen Unterschied in irgendeiner Richtung.

/// Die Kennung der ersten Funktion der Auslieferungsbelegung.
///
/// Aus dem Text gelesen und nicht hier hingeschrieben: welche Funktion an
/// erster Stelle steht, entscheidet `resources/default-keymap.toml`, und eine
/// Kopie der Kennung hier veraltete mit der naechsten Umstellung. Allein die
/// Kennung, keine Beschriftung: die Auslieferung fuehrt kein `name` mehr, seit
/// der Name aus der Sprachtabelle kommt, und der Leser liest das Feld nie.
fn erste_ausgelieferte_kennung() -> String {
    let tabelle: toml::Table =
        toml::from_str(belegung::AUSLIEFERUNGSTEXT).expect("die Auslieferungsbelegung ist TOML");
    tabelle
        .get("funktion")
        .and_then(toml::Value::as_array)
        .and_then(|folge| folge.first())
        .expect("die Auslieferungsbelegung fuehrt keine Funktion")
        .get("id")
        .and_then(toml::Value::as_str)
        .expect("die erste Funktion nennt keine id")
        .to_owned()
}

/// Prueft, dass eine Datei gueltiges TOML ist.
///
/// Die halbe Aussage jeder der drei Proben darunter: ohne sie waere nicht
/// gezeigt, dass der alte Weg — `Zugang::laden::<toml::Table>` — diese Datei
/// annimmt und bis zum Vergleich durchlaesst.
fn ist_gueltiges_toml(text: &str) -> bool {
    toml::from_str::<toml::Table>(text).is_ok()
}

/// Eine `keymap.toml` mit einer Kombination in falscher Schreibweise gilt als
/// beschaedigt.
///
/// `Belegungsfehler::Schreibweise` ist einer der drei Werte, die bis zum 260911
/// durchliefen. Die Datei ist gueltiges TOML mit lauter bekannten `id`; allein
/// die Reihenfolge der Zusatztasten stimmt nicht, und
/// `resources/default-keymap.toml` schreibt sie im Kommentarkopf aus:
/// `[ctrl+][opt+][shift+][cmd+]<taste>`. KRK laeuft danach auf der vollen
/// Auslieferungsbelegung, und ein Preissatz ueber verlorene Kombinationen waere
/// in diesem Fall die Umkehrung der Wahrheit.
#[test]
fn eine_keymap_in_falscher_schreibweise_gilt_als_beschaedigt() {
    let (_ordner, ablage) = ablage("neuerungen-keymap-schreibweise");
    auslieferungsfassungen_schreiben(&ablage);
    let kennung = erste_ausgelieferte_kennung();
    // "cmd+shift+k" statt "shift+cmd+k": dieselbe Kombination, in der falschen
    // Reihenfolge, also `Schreibfehler::ReihenfolgeVerletzt`.
    let text = format!("[[funktion]]\nid = \"{kennung}\"\ntasten = [\"cmd+shift+k\"]\n");
    assert!(
        ist_gueltiges_toml(&text),
        "die Pruefdatei ist schon kein gueltiges TOML; dann prueft diese Probe den alten Weg mit"
    );
    fs::write(ablage.pfad(Datei::Belegung), &text).expect("keymap.toml laesst sich nicht hinlegen");

    assert!(
        ablage
            .durchgang(belegung::laden)
            .expect("die Schreibsperre laesst sich nicht nehmen")
            .ersetzung
            .is_some(),
        "eine Kombination in falscher Schreibweise muss keymap.toml beschaedigen \
         (Belegungsfehler::Schreibweise)"
    );

    let bestand = erhobene_neuerungen(&ablage);
    let zeile = zeile(&bestand, Datei::Belegung);
    assert_eq!(
        zeile.befund,
        Befund::Ersetzt,
        "keymap.toml ist fuer ihren Leser beschaedigt und darf nicht verglichen werden"
    );
    assert!(
        !zeile.traegt_unterschied(),
        "keymap.toml traegt einen Unterschied, obwohl KRK auf der Auslieferungsbelegung laeuft: \
         {:?} / {:?}",
        zeile.nur_ausgeliefert,
        zeile.nur_beim_nutzer
    );
}

/// Eine `settings.toml` mit einem falschen Typ an `terminal` gilt als
/// beschaedigt.
///
/// `deny_unknown_fields` an `Einstellungsdatei` faengt den unbekannten
/// Schluessel; einen bekannten Schluessel mit einem Wert der falschen Sorte
/// faengt es nicht, und ein `toml::Table` nimmt ihn an.
#[test]
fn eine_settings_mit_falschem_typ_an_terminal_gilt_als_beschaedigt() {
    let (_ordner, ablage) = ablage("neuerungen-settings-typ");
    auslieferungsfassungen_schreiben(&ablage);
    let text = "terminal = 42\n";
    assert!(
        ist_gueltiges_toml(text),
        "die Pruefdatei ist schon kein gueltiges TOML; dann prueft diese Probe den alten Weg mit"
    );
    fs::write(ablage.pfad(Datei::Einstellungen), text)
        .expect("settings.toml laesst sich nicht hinlegen");

    assert!(
        geladene_einstellungen(&ablage).ersetzung.is_some(),
        "ein Wert der falschen Sorte an terminal muss settings.toml beschaedigen"
    );

    let bestand = erhobene_neuerungen(&ablage);
    let zeile = zeile(&bestand, Datei::Einstellungen);
    assert_eq!(
        zeile.befund,
        Befund::Ersetzt,
        "settings.toml ist fuer ihren Leser beschaedigt und darf nicht verglichen werden"
    );
    assert!(
        !zeile.traegt_unterschied(),
        "settings.toml traegt einen Unterschied, obwohl KRK ihren Wert gar nicht nimmt: {:?} / {:?}",
        zeile.nur_ausgeliefert,
        zeile.nur_beim_nutzer
    );
}

/// Eine `readers.toml` mit einem verschriebenen Bausteintisch gilt als
/// beschaedigt.
///
/// Die weiteste der drei Reichweiten aus dem Kopf von `leseprofil::datei`: ein
/// Buchstabendreher in einem Bausteintisch verwirft die **ganze** Datei, und
/// KRK arbeitet ohne jedes Profil weiter. Fuer `toml::Table` ist es eine
/// gewoehnliche Tabelle mit einem gewoehnlichen Namen.
#[test]
fn eine_readers_mit_verschriebenem_bausteintisch_gilt_als_beschaedigt() {
    let (_ordner, ablage) = ablage("neuerungen-readers-bausteintisch");
    auslieferungsfassungen_schreiben(&ablage);
    // `zaehlungg` statt `zaehlung`: `deny_unknown_fields` an `Zeilendatei`.
    let text = "[[profil]]\nname = \"Ein Ort\"\nkennzeichen = '^eigenes-kennzeichen$'\n\n\
                [[profil.zeile]]\nbeschriftung = \"Datensaetze\"\nzaehlungg = { muster = '\\.md$' }\n";
    assert!(
        ist_gueltiges_toml(text),
        "die Pruefdatei ist schon kein gueltiges TOML; dann prueft diese Probe den alten Weg mit"
    );
    fs::write(ablage.pfad(Datei::Leser), text).expect("readers.toml laesst sich nicht hinlegen");

    assert!(
        geladene_leseprofile(&ablage).ersetzung.is_some(),
        "ein verschriebener Bausteintisch muss readers.toml beschaedigen \
         (deny_unknown_fields an Zeilendatei)"
    );

    let bestand = erhobene_neuerungen(&ablage);
    let zeile = zeile(&bestand, Datei::Leser);
    assert_eq!(
        zeile.befund,
        Befund::Ersetzt,
        "readers.toml ist fuer ihren Leser beschaedigt und darf nicht verglichen werden"
    );
    assert!(
        !zeile.traegt_unterschied(),
        "readers.toml traegt einen Unterschied, obwohl KRK ohne jedes Profil laeuft: {:?} / {:?}",
        zeile.nur_ausgeliefert,
        zeile.nur_beim_nutzer
    );
}

/// Der Wortlaut der Startzeile: je Datei mit Unterschied ihr Name und ihre
/// Zahl, dazu der Ordner in KRKs Meldungsform.
///
/// **Der Text traegt Umlaute** — er geht durch KRKs Oberflaeche an den Nutzer,
/// und die Naht vom 260907 trennt danach, wer liest. Die Bezeichner und
/// Kommentare daneben tragen die Umschrift.
///
/// Das Benutzerverzeichnis reicht die Probe herein und fasst das echte nicht
/// an; `gekuerzt_fuer_anzeige` nimmt es als Argument entgegen, und genau dafuer.
#[test]
fn die_startzeile_nennt_jede_datei_mit_unterschied_und_den_ordner() {
    let (ordner, ablage) = ablage("neuerungen-startzeile");
    auslieferungsfassungen_schreiben(&ablage);
    fs::write(
        ablage.pfad(Datei::Einstellungen),
        b"# leergeraeumt bis auf diese Zeile\n",
    )
    .expect("settings.toml laesst sich nicht hinlegen");
    let (rest, _) = ohne_den_ersten_block(leseprofile::AUSLIEFERUNGSTEXT, "profil", "name");
    let (rest, _) = ohne_den_ersten_block(&rest, "profil", "name");
    fs::write(ablage.pfad(Datei::Leser), rest).expect("readers.toml laesst sich nicht hinlegen");

    let bestand = erhobene_neuerungen(&ablage);
    let zuhause = ordner
        .pfad()
        .parent()
        .expect("der Pruefordner hat kein uebergeordnetes Verzeichnis");
    let name = ordner
        .pfad()
        .file_name()
        .expect("der Pruefordner hat keinen Namen")
        .to_string_lossy()
        .into_owned();

    assert_eq!(
        neuerungen::startzeile(&bestand, Some(zuhause)),
        Some(format!(
            "Neu in dieser Fassung: 2 Einträge in settings.toml, 2 Einträge in readers.toml. \
             Ihre Dateien liegen unter ~/{name}."
        )),
        "die Startzeile traegt nicht ihren Wortlaut"
    );
}

/// Die Startzeile schreibt einen Eintrag in der Einzahl: „1 Eintrag“, nicht
/// „1 Einträge“. Die Mehrzahl haelt die Probe darueber mit ihren zwei mal
/// zwei Eintraegen; beide Formen kommen aus demselben Zahlwort der
/// Sprachtabelle, und diese Probe haelt, dass die Einzahl gewaehlt wird.
#[test]
fn die_startzeile_schreibt_einen_eintrag_in_der_einzahl() {
    let (_ordner, ablage) = ablage("neuerungen-einzahl");
    auslieferungsfassungen_schreiben(&ablage);
    let (rest, _) = ohne_den_ersten_block(leseprofile::AUSLIEFERUNGSTEXT, "profil", "name");
    fs::write(ablage.pfad(Datei::Leser), rest).expect("readers.toml laesst sich nicht hinlegen");

    let bestand = erhobene_neuerungen(&ablage);
    let startzeile = neuerungen::startzeile(&bestand, None).expect("es gibt eine Startzeile");
    assert!(
        startzeile.starts_with("Neu in dieser Fassung: 1 Eintrag in readers.toml. "),
        "die Startzeile schreibt einen Eintrag nicht in der Einzahl: {startzeile}"
    );
}

/// Der Wortlaut des Blatttextes: je verglichener Datei ihr voller Pfad und der
/// Unterschied in beide Richtungen.
///
/// **Auch der Text traegt Umlaute**, aus demselben Grund wie die Startzeile.
/// Jede verglichene Datei bekommt ihren Absatz, auch die ohne Unterschied und
/// die, die es nicht gibt: der volle Pfad ist der Grund, aus dem der Nutzer das
/// Blatt aufmacht.
#[test]
fn der_blatttext_nennt_jede_datei_mit_vollem_pfad_und_beide_richtungen() {
    let (_ordner, ablage) = ablage("neuerungen-blatttext");
    fs::write(
        ablage.pfad(Datei::Einstellungen),
        b"# leergeraeumt bis auf diese Zeile\n",
    )
    .expect("settings.toml laesst sich nicht hinlegen");
    let (rest, entfernter_name) =
        ohne_den_ersten_block(leseprofile::AUSLIEFERUNGSTEXT, "profil", "name");
    let eigenes =
        "\n[[profil]]\nname = \"Mein eigener Ort\"\nkennzeichen = '^eigenes-kennzeichen$'\n";
    fs::write(ablage.pfad(Datei::Leser), format!("{rest}{eigenes}"))
        .expect("readers.toml laesst sich nicht hinlegen");

    let bestand = erhobene_neuerungen(&ablage);
    let text = neuerungen::blatttext(&bestand);

    for welche in verglichene_dateien() {
        let pfad = ablage.pfad(welche).display().to_string();
        assert!(
            text.contains(&pfad),
            "der Blatttext nennt den vollen Pfad von {} nicht:\n{text}",
            welche.dateiname()
        );
    }
    assert!(
        text.contains("Diese Datei liegt nicht in Ihrer Ablage; verglichen wird nur, was dasteht."),
        "der Blatttext sagt nicht, dass keymap.toml gar nicht dasteht:\n{text}"
    );
    assert!(
        text.contains("Neu in dieser Fassung: notizordner, terminal"),
        "der Blatttext nennt die Hinrichtung von settings.toml nicht:\n{text}"
    );
    assert!(
        text.contains(&format!("Neu in dieser Fassung: {entfernter_name}")),
        "der Blatttext nennt die Hinrichtung von readers.toml nicht:\n{text}"
    );
    assert!(
        text.contains("Nur in Ihrer Datei: Mein eigener Ort"),
        "der Blatttext nennt die Gegenrichtung von readers.toml nicht:\n{text}"
    );
    assert!(
        text.contains("Nur in Ihrer Datei: —"),
        "eine leere Richtung bekommt einen Gedankenstrich und faellt nicht weg:\n{text}"
    );
    assert!(
        text.ends_with(
            "Gezeigt ist der Stand, den KRK zuletzt gelesen hat. Womit KRK arbeitet, steht seit \
             dem Start fest: eine geänderte Datei wirkt erst beim nächsten Start."
        ),
        "der Blatttext sagt nicht, worauf er sich bezieht:\n{text}"
    );
}

/// Der Kuerzer laesst eine Liste bis zur Grenze in Ruhe und beziffert erst
/// jenseits davon.
///
/// Die Grenze selbst ist der Fall, an dem ein Kuerzer sich verzaehlt: eine
/// Liste von genau [`neuerungen::HOECHSTENS_EINZELN`] Gliedern darf keine
/// Zeile „… und 0 weitere" bekommen. Der Wortlaut jenseits der Grenze steht
/// zusaetzlich in `uebersprungenliste` unter Probe; hier steht die Bauform der
/// Funktion selbst.
#[test]
fn der_kuerzer_laesst_eine_liste_bis_zur_grenze_in_ruhe() {
    let grenze = neuerungen::HOECHSTENS_EINZELN;
    let liste = |wie_viele: usize| -> Vec<String> {
        (1..=wie_viele).map(|nummer| format!("N{nummer}")).collect()
    };

    assert!(neuerungen::gekuerzt(Vec::new()).is_empty());
    assert_eq!(neuerungen::gekuerzt(liste(grenze)), liste(grenze));

    let gekuerzt = neuerungen::gekuerzt(liste(grenze + 1));
    assert_eq!(gekuerzt.len(), grenze + 1, "{gekuerzt:?}");
    assert_eq!(gekuerzt.last().map(String::as_str), Some("… und 1 weitere"));

    let viele = neuerungen::gekuerzt(liste(grenze + 2000));
    assert_eq!(viele.len(), grenze + 1, "{viele:?}");
    assert_eq!(
        viele.last().map(String::as_str),
        Some("… und 2.000 weitere"),
        "der Rest traegt die Tausenderpunkte der Oberflaeche nicht"
    );
}

/// Ohne einen einzigen Unterschied steht das Blatt trotzdem und nennt die
/// vollen Pfade.
///
/// **Das ist der Unterschied zur Abschlussliste der uebersprungenen
/// Eintraege**, wo ohne Eintraege kein Blatt aufgeht: dort meldet KRK
/// ungefragt, hier hat der Nutzer gefragt. „An Ihren Dateien ist nichts" ist
/// auf diese Frage eine Antwort, und der volle Pfad ist der Grund, aus dem er
/// das Blatt aufgemacht hat.
#[test]
fn ohne_einen_einzigen_unterschied_nennt_das_blatt_die_drei_vollen_pfade() {
    let (_ordner, ablage) = ablage("neuerungen-blatt-ohne-unterschied");
    auslieferungsfassungen_schreiben(&ablage);

    let bestand = erhobene_neuerungen(&ablage);
    assert!(
        !bestand.traegt_unterschied(),
        "die woertlich hingelegte Auslieferungsfassung traegt einen Unterschied"
    );

    let text = neuerungen::blatttext(&bestand);
    for welche in verglichene_dateien() {
        let zeile = zeile(&bestand, welche);
        assert_eq!(
            zeile.befund,
            Befund::Verglichen,
            "{} ist nicht verglichen worden",
            welche.dateiname()
        );
        assert!(
            text.contains(&ablage.pfad(welche).display().to_string()),
            "der Blatttext nennt den vollen Pfad von {} nicht:\n{text}",
            welche.dateiname()
        );
    }
    assert_eq!(
        text.matches("Neu in dieser Fassung: —").count(),
        verglichene_dateien().count(),
        "nicht jede verglichene Datei meldet ihre leere Hinrichtung:\n{text}"
    );
}

/// Jede verglichene Ablagedatei nennt im Blatt, was ein Unterschied bei ihr
/// kostet, und zwar im Wortlaut.
///
/// **Die drei Saetze sind drei verschiedene**, und das ist der Zweck: bei
/// `settings.toml` kostet ein fehlender Schluessel allein den erklaerenden
/// Kommentarblock, bei `keymap.toml` die Tastenkombination und nicht die
/// Funktion, bei `readers.toml` die Zusammenfassung selbst. Ein
/// Sammelsatz ueber alle drei waere an zweien falsch.
///
/// Die Probe haelt daneben die Paarung, die der Uebersetzer nicht haelt: eine
/// verglichene Datei ohne Preissatz kaeme sonst still durch, wie eine ohne
/// eingebettete Auslieferungsfassung.
#[test]
fn jede_verglichene_ablagedatei_nennt_ihren_preis() {
    let (_ordner, ablage) = ablage("neuerungen-blatt-preis");
    auslieferungsfassungen_schreiben(&ablage);

    let text = neuerungen::blatttext(&erhobene_neuerungen(&ablage));
    let saetze = [
        (
            Datei::Leser,
            "Ein Profil, das Ihre Datei nicht führt, kostet die Zusammenfassung für diesen \
             Ort: die Vorschau zeigt dort die Metadaten.",
        ),
        (
            Datei::Einstellungen,
            "Ein Schlüssel, den Ihre Datei nicht führt, kostet allein den erklärenden \
             Kommentarblock; den Wert selbst nimmt KRK aus der Auslieferungsfassung.",
        ),
        (
            Datei::Belegung,
            "Eine Funktion, die Ihre Datei nicht führt, kostet ihre ausgelieferten \
             Tastenkombinationen; über das Hauptmenü bleibt sie erreichbar.",
        ),
    ];
    for welche in verglichene_dateien() {
        let (_, satz) = saetze
            .iter()
            .find(|(datei, _)| *datei == welche)
            .unwrap_or_else(|| {
                panic!(
                    "{} wird verglichen, aber diese Probe kennt ihren Preissatz nicht",
                    welche.dateiname()
                )
            });
        assert!(
            text.contains(satz),
            "der Blatttext nennt den Preis von {} nicht im Wortlaut:\n{text}",
            welche.dateiname()
        );
    }

    // Wo die Gegenrichtung bauartbedingt leer ist, sagt das Blatt es; ein
    // blosser Gedankenstrich liesse den Nutzer raten.
    assert!(
        text.contains(
            "Nur in Ihrer Datei: — (diese Datei kann keine eigenen Einträge führen; einen \
             unbekannten Eintrag weist KRK als beschädigt ab)"
        ),
        "der Blatttext sagt nicht, warum die Gegenrichtung dort gar nicht zu fuellen ist:\n{text}"
    );
    // Bei `readers.toml` heisst der Gedankenstrich wirklich „geprueft und
    // nichts gefunden" und bekommt deshalb keinen Halbsatz.
    assert!(
        text.contains("Nur in Ihrer Datei: —\n"),
        "die Gegenrichtung von readers.toml traegt einen Grund, wo keiner hingehoert:\n{text}"
    );
}

/// Eine Namensliste jenseits der Kuerzungsgrenze endet mit „… und N weitere".
///
/// **`keymap.toml` ist der Fall, um den es geht**: sie fuehrt jede
/// ausgelieferte Funktion, und wer eine alte Datei mit einer Handvoll
/// Eintraege hat, bekaeme sonst eine Liste, die den Schirm ueberragt. Der
/// Kuerzer ist derselbe, den die Abschlussliste der uebersprungenen Eintraege
/// benutzt (Schritt 5 des Plans); hier steht, dass das Blatt ihn wirklich
/// nimmt.
#[test]
fn eine_namensliste_jenseits_der_kuerzungsgrenze_endet_mit_und_n_weitere() {
    let (_ordner, ablage) = ablage("neuerungen-blatt-kuerzung");
    let ausgeliefert: toml::Table =
        toml::from_str(belegung::AUSLIEFERUNGSTEXT).expect("die Auslieferungsbelegung ist kaputt");
    let kennungen: Vec<String> = ausgeliefert["funktion"]
        .as_array()
        .expect("die Auslieferungsbelegung fuehrt keine Tabellenfolge [[funktion]]")
        .iter()
        .filter_map(|eintrag| Some(eintrag.get("id")?.as_str()?.to_owned()))
        .collect();
    let erste = erste_ausgelieferte_kennung();
    let fehlende = kennungen.len() - 1;
    assert!(
        fehlende > neuerungen::HOECHSTENS_EINZELN,
        "die Auslieferungsbelegung fuehrt zu wenige Funktionen fuer eine Kuerzung"
    );

    // Eine Nutzerbelegung mit genau einer ausgelieferten Kennung: jede andere
    // fehlt ihr, und keine ist unbekannt — sonst gaelte die Datei als
    // beschaedigt und kaeme gar nicht bis zum Vergleich.
    //
    // **Der Block traegt jedes Pflichtfeld von `Eintrag`**, seit dem 260911.
    // Bis dahin stand hier `id` allein; `serde` weist einen solchen Block ab,
    // also war die Pruefdatei fuer `belegung::laden` beschaedigt, und die Probe
    // lebte davon, dass der Vergleich das nicht bemerkte. Pflicht sind heute
    // `id` und `tasten`; `name` ist seit der Sprachtabelle optional und steht
    // deshalb nicht mehr hier. Die leere Tastenliste ist dabei zulaessig und
    // baut keinen Konflikt auf.
    fs::write(
        ablage.pfad(Datei::Belegung),
        format!("[[funktion]]\nid = \"{erste}\"\ntasten = []\n"),
    )
    .expect("keymap.toml laesst sich nicht hinlegen");

    let bestand = erhobene_neuerungen(&ablage);
    assert_eq!(zeile(&bestand, Datei::Belegung).befund, Befund::Verglichen);
    assert_eq!(
        zeile(&bestand, Datei::Belegung).nur_ausgeliefert.len(),
        fehlende
    );

    let text = neuerungen::blatttext(&bestand);
    let rest = fehlende - neuerungen::HOECHSTENS_EINZELN;
    let schluss = format!("… und {} weitere", krk_core::sprache::zahl(rest));
    let hinrichtung = text
        .lines()
        .find(|zeile| zeile.starts_with("Neu in dieser Fassung: ") && zeile.contains("… und "))
        .unwrap_or_else(|| panic!("keine gekuerzte Namenszeile im Blatttext:\n{text}"));
    assert!(
        hinrichtung.ends_with(&schluss),
        "die gekuerzte Namenszeile endet nicht auf {schluss:?}: {hinrichtung:?}"
    );
    assert_eq!(
        hinrichtung.split(", ").count(),
        neuerungen::HOECHSTENS_EINZELN + 1,
        "die Namenszeile fuehrt nicht {} Namen und ein Schlussglied: {hinrichtung:?}",
        neuerungen::HOECHSTENS_EINZELN
    );
}

// ---------------------------------------------------------------------------
// Der Merker der gemeldeten Fassung
// ---------------------------------------------------------------------------
//
// `reported.toml` traegt die Fassung, fuer die die Startzeile aus
// `ablage::neuerungen` zuletzt gelaufen ist. Der Merker ist die zweite
// Haelfte der Zusage „einmal je Fassung"; die Wahl gegen ein Feld auf `Sitzung` steht im Kopf von `ablage::merker`.

/// Der Merker geht unter der Schreibsperre auf die Platte und zurueck.
fn gelesener_merker(ablage: &Ablage) -> Geladen<Merker> {
    ablage
        .durchgang(merker::laden)
        .expect("die Schreibsperre laesst sich nicht nehmen")
}

fn merker_vermerken(ablage: &Ablage, fassung: &str) {
    ablage
        .durchgang(|zugang| merker::vermerken(zugang, fassung))
        .expect("die Schreibsperre laesst sich nicht nehmen")
        .expect("reported.toml laesst sich nicht schreiben");
}

/// Ein Merker, der nicht dasteht, heisst „noch nie gemeldet".
///
/// Der erste Start nach der Installation. Es gibt keine Datei, und die Zeile
/// muss trotzdem kommen; die Antwort faellt mit dem Auslieferungszustand von
/// [`Merker`] zusammen und braucht keinen eigenen Zweig.
#[test]
fn ein_fehlender_merker_heisst_noch_nie_gemeldet() {
    let (_ordner, ablage) = ablage("merker-fehlt");
    assert!(
        !ablage
            .pfad(Datei::Merker)
            .try_exists()
            .expect("try_exists gescheitert"),
        "reported.toml steht schon da, bevor etwas gemeldet wurde"
    );

    let geladen = gelesener_merker(&ablage);
    assert!(
        !geladen.ist_ersetzt(),
        "eine fehlende Datei ist der erste Start und keine Ersetzung: {:?}",
        geladen.ersetzung
    );
    assert_eq!(geladen.wert, Merker::default());
    assert!(
        geladen.wert.meldung_steht_aus(LAUFENDE_FASSUNG),
        "ohne Merker haelt KRK die Meldung fuer erledigt"
    );

    // **Das Lesen legt die Datei nicht an.** Der Merker entsteht erst, wenn
    // gemeldet worden ist; eine Datei, die schon beim Lesen entstuende, sagte
    // nichts anderes und kostete beim ersten Start einen Schreibvorgang.
    assert!(
        !ablage
            .pfad(Datei::Merker)
            .try_exists()
            .expect("try_exists gescheitert"),
        "das Lesen des Merkers hat reported.toml angelegt"
    );
}

/// Ein leerer Merker heisst dasselbe wie ein fehlender.
///
/// Die Datei steht da und nennt eine leere Fassung — etwa weil der Nutzer sie
/// von Hand ausgeraeumt hat. Die leere Zeichenkette ist ungleich jeder
/// Fassungsnummer, also steht die Meldung aus.
#[test]
fn ein_leerer_merker_heisst_ebenfalls_noch_nie_gemeldet() {
    let (_ordner, ablage) = ablage("merker-leer");
    ablage
        .durchgang(|zugang| {
            atomar::schreiben(
                &zugang.pfad(Datei::Merker),
                &mut "gemeldete_fassung = \"\"\n".as_bytes(),
            )
        })
        .expect("die Schreibsperre laesst sich nicht nehmen")
        .expect("reported.toml laesst sich nicht schreiben");

    let geladen = gelesener_merker(&ablage);
    assert!(!geladen.ist_ersetzt(), "{:?}", geladen.ersetzung);
    assert_eq!(geladen.wert.gemeldete_fassung, "");
    assert!(
        geladen.wert.meldung_steht_aus(LAUFENDE_FASSUNG),
        "ein leerer Merker gilt als gemeldet"
    );
}

/// Ein Merker mit einer anderen Zahl heisst „melden", einer mit derselben
/// „nicht melden".
///
/// **Die andere Zahl steht in beide Richtungen da.** Wer eine aeltere Fassung
/// ueber eine neuere installiert, bekommt ihre Meldung ebenso: verglichen wird
/// auf Ungleichheit und nicht auf „neuer als".
#[test]
fn ein_merker_mit_anderer_fassung_heisst_melden_und_mit_derselben_nicht() {
    let (_ordner, ablage) = ablage("merker-fassungen");

    merker_vermerken(&ablage, LAUFENDE_FASSUNG);
    let geladen = gelesener_merker(&ablage);
    assert!(!geladen.ist_ersetzt(), "{:?}", geladen.ersetzung);
    assert_eq!(geladen.wert.gemeldete_fassung, LAUFENDE_FASSUNG);
    assert!(
        !geladen.wert.meldung_steht_aus(LAUFENDE_FASSUNG),
        "derselbe Merker verlangt eine zweite Meldung"
    );

    for fremde in ["0.0.1", "999.0.0"] {
        merker_vermerken(&ablage, fremde);
        let geladen = gelesener_merker(&ablage);
        assert_eq!(geladen.wert.gemeldete_fassung, fremde);
        assert!(
            geladen.wert.meldung_steht_aus(LAUFENDE_FASSUNG),
            "der Merker {fremde} gilt neben der laufenden Fassung \
             {LAUFENDE_FASSUNG} als gemeldet"
        );
    }
}

/// Die Messung, an der `Leerbefund::Beschaedigt` fuer `reported.toml` haengt:
/// KRK schreibt sie nie ohne obersten Schluessel.
///
/// **Die Gegenprobe, dieselbe Bauform wie
/// [`jede_geschriebene_session_toml_traegt_einen_obersten_schluessel`]**, und
/// aus demselben Grund: schriebe KRK je eine solche Datei, machte die Strenge
/// KRKs eigene Ausgabe zum Schadensfall. Gemessen wird am aermsten Merker, der
/// sich konstruieren laesst — der leeren Fassung —, und die Struktur ist
/// ausgeschrieben und nicht ueber `..` und `Default` gebaut, damit ein neues
/// Feld die Messung erneut erzwingt.
#[test]
fn jede_geschriebene_reported_toml_traegt_einen_obersten_schluessel() {
    let (_ordner, ablage) = ablage("merker-oberster-schluessel");
    let aermster = Merker {
        gemeldete_fassung: String::new(),
        zettel_uebernommen: false,
    };

    for wert in [Merker::default(), aermster] {
        gesichert(&ablage, Datei::Merker, &wert).expect("schreiben gescheitert");
        let text = fs::read_to_string(ablage.pfad(Datei::Merker)).expect("lesen gescheitert");
        let dokument: toml::Table = toml::from_str(&text).expect("KRK schreibt gueltiges TOML");
        assert!(
            !dokument.is_empty(),
            "KRK hat eine reported.toml ohne obersten Schluessel geschrieben: {text:?}"
        );
    }
}

/// Der Merker wird nicht verglichen und gehoert nicht in die Meldung.
///
/// `reported.toml` traegt keinen Bestand des Nutzers, sondern eine Auskunft
/// ueber KRKs eigenes Verhalten; sie kann deshalb nicht hinter einer
/// Auslieferungsfassung zurueckliegen. Die vierte je Datei beantwortete Frage
/// sagt das, und der [`Bestand`] fuehrt sie infolgedessen nicht.
#[test]
fn der_merker_wird_nicht_verglichen() {
    assert_eq!(Vergleichsform::fuer(Datei::Merker), Vergleichsform::Nicht);

    let (_ordner, ablage) = ablage("merker-ohne-vergleich");
    merker_vermerken(&ablage, LAUFENDE_FASSUNG);

    let bestand = erhobene_neuerungen(&ablage);
    assert!(
        bestand.fuer(Datei::Merker).is_none(),
        "der Merker steht im Bestand der Neuerungen"
    );
}

/// E7 des Plans `261111-0852-plan-menue-navigation-und-notizordner-mit-minutes.md`:
/// der Merker `zettel_uebernommen` bleibt als Feld in `reported.toml` stehen,
/// obwohl ihn seit dem 261111 niemand mehr setzt oder fragt.
///
/// Eine `reported.toml` aus einer frueheren Fassung mit `zettel_uebernommen =
/// true` laedt ohne Ersetzung, und das Vermerken einer neuen Fassung schreibt
/// den Wert zurueck, im geladenen Merker wie im Text der Datei. Fiele das Feld
/// aus der Struktur, loeschte dieses Vermerken den Wert, und eine aeltere
/// Fassung von KRK uebernaehme die alten Zettel ein zweites Mal. Die
/// Gegenrichtung steht dabei: eine Datei ohne das Feld laedt ebenso ohne
/// Ersetzung und liest `false`.
#[test]
fn ein_gesetzter_zettelmerker_ueberlebt_das_vermerken_der_fassung() {
    let (_ordner, ablage) = ablage("merker-zettelfeld-bleibt");
    fs::write(
        ablage.pfad(Datei::Merker),
        "gemeldete_fassung = \"0.0.1-vor-dem-fall\"\nzettel_uebernommen = true\n",
    )
    .expect("reported.toml");

    let gelesen = gelesener_merker(&ablage);
    assert!(!gelesen.ist_ersetzt(), "{:?}", gelesen.ersetzung);
    assert_eq!(
        gelesen.wert,
        Merker {
            gemeldete_fassung: "0.0.1-vor-dem-fall".to_owned(),
            zettel_uebernommen: true,
        }
    );

    for fassung in ["9.9.9", LAUFENDE_FASSUNG] {
        merker_vermerken(&ablage, fassung);
        let danach = gelesener_merker(&ablage);
        assert!(!danach.ist_ersetzt(), "{:?}", danach.ersetzung);
        assert_eq!(
            danach.wert,
            Merker {
                gemeldete_fassung: fassung.to_owned(),
                zettel_uebernommen: true,
            },
            "das Vermerken von {fassung} hat den Zettelmerker nicht stehen lassen"
        );
        let text = fs::read_to_string(ablage.pfad(Datei::Merker)).expect("reported.toml");
        let dokument: toml::Table = toml::from_str(&text).expect("KRK schreibt gueltiges TOML");
        assert_eq!(
            dokument.get("zettel_uebernommen"),
            Some(&toml::Value::Boolean(true)),
            "{text}"
        );
    }

    // Eine Datei, die das Feld nicht kennt, liest `false` und bleibt dabei.
    let (_ordner, ohne) = ablage_ohne_feld();
    let gelesen = gelesener_merker(&ohne);
    assert!(!gelesen.ist_ersetzt(), "{:?}", gelesen.ersetzung);
    assert!(!gelesen.wert.zettel_uebernommen);
    merker_vermerken(&ohne, "9.9.9");
    assert!(!gelesener_merker(&ohne).wert.zettel_uebernommen);
}

/// Eine Ablage, deren `reported.toml` das Feld `zettel_uebernommen` nicht
/// kennt, wie die erste Fassung mit `~/krkhome` sie schrieb.
fn ablage_ohne_feld() -> (Pruefordner, Ablage) {
    let (ordner, ablage) = ablage("merker-ohne-zettelfeld");
    fs::write(
        ablage.pfad(Datei::Merker),
        "gemeldete_fassung = \"0.0.1-ohne-zettelfeld\"\n",
    )
    .expect("reported.toml ohne Zettelfeld");
    (ordner, ablage)
}

// ---------------------------------------------------------------------------
// protected.toml: das Pruefstueck der gemeinsamen PIN und die Orte
// ---------------------------------------------------------------------------

const STICK: &str = "/Volumes/Stick/secrets.txt";

/// Ein Pruefstueck zu dieser PIN, mit kleinen Parametern abgeleitet.
fn pruefstueck(ziffern: &str) -> Pruefstueck {
    let schluessel = tresor::schluessel_ableiten(
        &Pin::aus_eingabe(ziffern).expect("vier Ziffern"),
        &[3; SALZLAENGE],
        Parameter::neu(64, 1, 1).expect("die kleinen Parameter sind gueltig"),
    )
    .expect("Ableitung");
    Pruefstueck::aus_schluessel(&schluessel).expect("Pruefstueck")
}

/// Liest das Register unter der Schreibsperre.
fn register(ablage: &Ablage) -> (Geschuetzt, Option<String>) {
    ablage
        .durchgang(geschuetzt::laden)
        .expect("die Schreibsperre laesst sich nicht nehmen")
        .expect("protected.toml ist nicht lesbar")
}

/// Aendert das Register unter der Schreibsperre.
fn geaendert<T>(ablage: &Ablage, aenderung: impl FnOnce(&mut Geschuetzt) -> T) -> T {
    ablage
        .durchgang(|zugang| geschuetzt::aendern(zugang, aenderung))
        .expect("die Schreibsperre laesst sich nicht nehmen")
        .expect("protected.toml laesst sich nicht aendern")
        .0
}

fn aufgenommen(ablage: &Ablage, ort: &str) {
    geaendert(ablage, |register| register.ort_aufnehmen(Path::new(ort))).expect("UTF-8");
}

fn orte(register: &Geschuetzt) -> Vec<&str> {
    register.orte().filter_map(Path::to_str).collect()
}

/// Zwei Instanzen halten je ihre eigene `Ablage` und schreiben abwechselnd;
/// danach stehen die Orte beider da, jeder einmal, und das Pruefstueck auch.
#[test]
fn zwei_ablagen_verlieren_keinen_ort_und_kein_pruefstueck() {
    let (ordner, eine) = ablage("register-zwei-ablagen");
    let andere = Ablage::oeffnen(Ablageort::an(ordner.pfad())).expect("zweite Ablage");

    aufgenommen(&eine, "/a/secrets.txt");
    aufgenommen(&andere, "/b/secrets.txt");
    let gemeinsames = pruefstueck("0417");
    geaendert(&eine, |register| register.pruefstueck_setzen(&gemeinsames));
    aufgenommen(&andere, "/a/secrets.txt");
    aufgenommen(&eine, "/c/secrets.txt");
    geaendert(&andere, |register| {
        register.orte_austragen(&[PathBuf::from("/b/secrets.txt"), PathBuf::from("/nie")]);
    });

    for ablage in [&eine, &andere] {
        let (gelesen, meldung) = register(ablage);
        assert_eq!(orte(&gelesen), ["/a/secrets.txt", "/c/secrets.txt"]);
        assert_eq!(gelesen.pruefstueck(), Some(gemeinsames.clone()));
        assert_eq!(meldung, None);
    }
}

/// Dasselbe gleichzeitig: ohne das Lesen unter der Sperre gingen Orte verloren.
#[test]
fn zwei_gleichzeitige_schreiber_verlieren_keinen_ort() {
    let (ordner, ablage) = ablage("register-gleichzeitig");
    std::thread::scope(|faeden| {
        for faden in 0..2 {
            let ort = Ablageort::an(ordner.pfad());
            faeden.spawn(move || {
                let eigene = Ablage::oeffnen(ort).expect("eigene Ablage");
                for lauf in 0..20 {
                    aufgenommen(&eigene, &format!("/{faden}/{lauf}/secrets.txt"));
                }
            });
        }
    });
    assert_eq!(register(&ablage).0.orte().count(), 40);
}

/// Das Lesen legt die Datei nicht an, und eine Aenderung, die nichts aendert,
/// schreibt sie nicht.
#[test]
fn ohne_aenderung_entsteht_keine_protected_toml() {
    let (_ordner, ablage) = ablage("register-fehlt");
    assert_eq!(register(&ablage), (Geschuetzt::default(), None));
    geaendert(&ablage, |register| register.orte_austragen(&[]));
    assert!(!ablage.pfad(Datei::Geschuetzt).exists());
}

/// Das eigene Pruefstueck geht zurueck, ein fremdes bleibt stehen.
#[test]
fn zurueckgesetzt_wird_allein_das_eigene_pruefstueck() {
    let (_ordner, ablage) = ablage("register-zuruecksetzen");
    let [frueher, eigenes, fremdes] = ["0417", "1111", "2222"].map(pruefstueck);
    let stand = || register(&ablage).0.pruefstueck();
    let zurueck = |frueher: Option<&Pruefstueck>| {
        geaendert(&ablage, |register| {
            register.pruefstueck_zuruecksetzen(&eigenes, frueher)
        })
    };

    assert!(!zurueck(Some(&frueher)), "ohne Pruefstueck");
    assert_eq!(stand(), None);

    geaendert(&ablage, |register| register.pruefstueck_setzen(&eigenes));
    assert!(zurueck(Some(&frueher)));
    assert_eq!(stand(), Some(frueher.clone()));

    geaendert(&ablage, |register| register.pruefstueck_setzen(&fremdes));
    assert!(!zurueck(Some(&frueher)), "ein fremdes");
    assert_eq!(stand(), Some(fremdes));

    // Vor der Aenderung stand keines, und danach steht wieder keines.
    geaendert(&ablage, |register| register.pruefstueck_setzen(&eigenes));
    assert!(zurueck(None));
    assert_eq!(stand(), None);
}

/// Ein beschaedigtes Pruefstueck gilt als keines und wird gemeldet. Die Orte
/// bleiben, und wer einen aufnimmt, laesst auch den beschaedigten Text stehen.
/// Weder Meldung noch `Debug` zeigen ihn.
#[test]
fn ein_beschaedigtes_pruefstueck_ist_keines_und_wird_gemeldet() {
    let (_ordner, ablage) = ablage("register-pruefstueck-beschaedigt");
    let beschaedigt = pruefstueck("0417").als_hex().replacen("4b", "00", 1);
    let inhalt = format!("pruefstueck = \"{beschaedigt}\"\norte = [\"{STICK}\"]\n");
    fs::write(ablage.pfad(Datei::Geschuetzt), &inhalt).expect("schreiben gescheitert");

    let (gelesen, meldung) = register(&ablage);
    assert_eq!(gelesen.pruefstueck(), None);
    assert_eq!(orte(&gelesen), [STICK]);
    let meldung = meldung.expect("ohne Meldung");
    assert!(meldung.contains("protected.toml"), "{meldung}");
    for text in [meldung, format!("{gelesen:?}")] {
        assert!(!text.contains(&beschaedigt[..24]), "{text}");
    }

    aufgenommen(&ablage, "/a/secrets.txt");
    let danach = fs::read_to_string(ablage.pfad(Datei::Geschuetzt)).expect("lesen gescheitert");
    assert!(danach.contains(&beschaedigt), "{danach}");

    geaendert(&ablage, |register| {
        register.pruefstueck_setzen(&pruefstueck("1111"));
    });
    let (geheilt, meldung) = register(&ablage);
    assert!(geheilt.pruefstueck().is_some());
    assert_eq!(orte(&geheilt), [STICK, "/a/secrets.txt"]);
    assert_eq!(meldung, None);
}

/// Die Meldung zu einer Datei, die der TOML-Leser abweist, traegt weder die
/// Zeile noch den Wert, an dem er haengt: beides waere das Pruefstueck.
#[test]
fn keine_meldung_zu_protected_toml_zeigt_das_pruefstueck() {
    let hex = pruefstueck("0417").als_hex();
    for inhalt in [
        format!("pruefstueck = \"{hex}\norte = []\n"),
        format!("pruefstueck = {hex}\n"),
        format!("pruefstueck = [\"{hex}\"]\n"),
        format!("orte = \"{hex}\"\n"),
    ] {
        let (_ordner, ablage) = ablage("register-ohne-form");
        fs::write(ablage.pfad(Datei::Geschuetzt), &inhalt).expect("schreiben gescheitert");
        let (gelesen, meldung) = register(&ablage);
        assert_eq!(gelesen, Geschuetzt::default());
        let meldung = meldung.expect("ohne Meldung");
        assert!(!meldung.contains(&hex[..8]), "{meldung}");
        assert_eq!(
            fs::read_to_string(beiseitepfad(&ablage, Datei::Geschuetzt)).expect("beiseite"),
            inhalt
        );
    }
    let mut ganz = Geschuetzt::default();
    ganz.pruefstueck_setzen(&pruefstueck("0417"));
    assert!(!format!("{ganz:?}").contains(&hex[..8]), "{ganz:?}");
}

/// Eine Datei, die dasteht und sich nicht lesen laesst, ist ein Hindernis und
/// nicht der leere Bestand, und keine Aenderung laeuft gegen sie.
#[test]
fn eine_nicht_lesbare_protected_toml_ist_ein_hindernis() {
    let (_ordner, ablage) = ablage("register-nicht-lesbar");
    fs::create_dir(ablage.pfad(Datei::Geschuetzt)).expect("Ordner laesst sich nicht anlegen");

    let gelesen = ablage.durchgang(geschuetzt::laden).expect("Sperre");
    assert!(
        matches!(&gelesen, Err(Registerhindernis::NichtLesbar(grund)) if !grund.is_empty()),
        "{gelesen:?}"
    );
    let ergebnis = ablage
        .durchgang(|zugang| {
            geschuetzt::aendern(zugang, |_| panic!("die Aenderung laeuft trotzdem"))
        })
        .expect("Sperre");
    assert!(
        matches!(ergebnis, Err(Registerhindernis::NichtLesbar(_))),
        "{ergebnis:?}"
    );
}

/// Ein Pfad, der kein UTF-8 ist, wird nicht aufgenommen und gemeldet.
#[test]
fn ein_ort_ohne_utf_8_wird_gemeldet_und_nicht_aufgenommen() {
    use std::os::unix::ffi::OsStrExt;

    let mut register = Geschuetzt::default();
    let pfad = Path::new(std::ffi::OsStr::from_bytes(b"/a\xff/secrets.txt"));
    let abgewiesen = register.ort_aufnehmen(pfad).expect_err("aufgenommen");
    assert!(abgewiesen.meldung().contains("/secrets.txt"));
    assert_eq!(register.orte().count(), 0);
}

/// Ein Feld aus einer spaeteren Fassung von KRK kostet weder Pruefstueck noch
/// Orte.
#[test]
fn ein_unbekanntes_feld_in_protected_toml_beschaedigt_sie_nicht() {
    let (_ordner, ablage) = ablage("register-spaetere-fassung");
    let hex = pruefstueck("0417").als_hex();
    fs::write(
        ablage.pfad(Datei::Geschuetzt),
        format!("spaeter = 1\npruefstueck = \"{hex}\"\norte = [\"{STICK}\"]\n"),
    )
    .expect("schreiben gescheitert");
    let (gelesen, meldung) = register(&ablage);
    assert_eq!(gelesen.pruefstueck().map(|p| p.als_hex()), Some(hex));
    assert_eq!(orte(&gelesen), [STICK]);
    assert_eq!(meldung, None);
}

/// Die Messung, an der `Leerbefund::Beschaedigt` fuer `protected.toml` haengt:
/// auch der aermste Bestand traegt einen obersten Schluessel. Umgekehrt gilt
/// eine leere Datei als beschaedigt.
#[test]
fn jede_geschriebene_protected_toml_traegt_einen_obersten_schluessel() {
    let (_ordner, ablage) = ablage("register-oberster-schluessel");
    gesichert(&ablage, Datei::Geschuetzt, &Geschuetzt::default()).expect("schreiben gescheitert");
    let pfad = ablage.pfad(Datei::Geschuetzt);
    assert_eq!(
        fs::read_to_string(&pfad).expect("lesen gescheitert"),
        "orte = []\n"
    );
    assert_eq!(register(&ablage).1, None);

    fs::write(&pfad, "").expect("schreiben gescheitert");
    assert!(register(&ablage).1.is_some(), "leer und ohne Meldung");
}

/// Die Erhebung beim Start vergleicht die Datei nicht, liest sie also auch
/// nicht: eine beschaedigte liegt danach nicht beiseite.
#[test]
fn die_erhebung_beim_start_liest_protected_toml_nicht() {
    let (_ordner, ablage) = ablage("register-start");
    fs::write(ablage.pfad(Datei::Geschuetzt), KAPUTT).expect("schreiben gescheitert");
    let bestand = erhobene_neuerungen(&ablage);
    assert!(bestand.fuer(Datei::Geschuetzt).is_none());
    assert!(!beiseitepfad(&ablage, Datei::Geschuetzt).exists());
}
