//! Abnahme der Belegungsmaschine (Schritt 11 des Plans).
//!
//! Alle Pruefungen laufen ohne Fenster und ohne AppKit. Die, die eine
//! `keymap.toml` brauchen, legen ihren eigenen Ablageordner unter dem
//! Temporaerverzeichnis an und fassen das echte Benutzerverzeichnis nicht an.
//!
//! Schritt 20 laesst die Pruefungen der Belegungsansicht in diese Datei
//! hineinwachsen; deshalb waehlt das Abnahmekommando das Testprogramm mit
//! `--test belegung` und filtert nicht ueber Pruefungsnamen.

use std::fs;

use krk_core::ablage::{Ablage, Ablageort, Datei};
use krk_core::sprache::Sprache;
use krk_core::tasten::belegung::{self, Belegung, Belegungsfehler, Zuweisungsfehler};
use krk_core::tasten::normalisierung::roh;
use krk_core::tasten::parser::{self, Herkunft};
use krk_core::tasten::{
    Funktionsschluessel, Kombination, Kommando, ModMaske, Nachschlag, Seite, Tastendruck,
    Wirkungsbereich, Zugestellt,
};

mod gemeinsam;
use gemeinsam::{Pruefordner, varianten_der_aufzaehlung};

// ---------------------------------------------------------------------------
// Hilfsmittel
// ---------------------------------------------------------------------------

/// Eine Ablage im genannten Pruefordner, mit dem gegebenen Inhalt von
/// `keymap.toml`.
///
/// Eine freie Funktion und keine Methode am [`Pruefordner`]: der gemeinsame
/// Pruefordner unter `tests/gemeinsam/` haelt Ordner und Dateien, und eine
/// [`Ablage`] ist keines von beiden, sondern ein Gegenstand des Kerns. Nur diese
/// Datei braucht ihn, also steht er hier.
///
/// **Der Anfangsinhalt geht unter der Schreibsperre auf die Platte.** Bis zur
/// Runde 7 stand hier `fs::write(ablage.pfad(...))`, also der eine Schreibweg
/// an der Sperre vorbei, den `krk_core::ablage` ausschliessen will; die naechste
/// Probe haette ihn fuer erlaubt gehalten
/// (`issues/260813-0540_*_kein-schreibweg-an-der-sperre-vorbei-ist-nicht-typgesichert-und-ungeprueft.md`).
/// Geschrieben wird ein roher Text und keine Serialisierung, weil die Proben
/// auch fehlerhafte `keymap.toml` brauchen; der Pfad kommt deshalb aus dem
/// [`Zugang`], und geschrieben wird unter der Schreibsperre. Der Vorgang selbst
/// ist `fs::write` und nicht `atomar::schreiben`: die Probe legt die Datei
/// einmal an, und ein `atomar::schreiben` von hier aus machte diese Datei zur
/// naechsten, die `nur_benannte_dateien_erreichen_das_atomare_schreiben`
/// (`crates/krk-core/tests/baum.rs`) aufzunehmen haette.
fn ablage_mit(ordner: &Pruefordner, keymap: &str) -> Ablage {
    let ablage =
        Ablage::oeffnen(Ablageort::an(ordner.pfad())).expect("die Ablage laesst sich oeffnen");
    ablage
        .durchgang(|zugang| fs::write(zugang.pfad(Datei::Belegung), keymap))
        .expect("die Schreibsperre laesst sich nicht nehmen")
        .expect("keymap.toml laesst sich schreiben");
    ablage
}

/// Laedt die Belegung so, wie der Betrieb es tut: unter der Schreibsperre.
///
/// Seit der Runde 7 fuehrt jeder Weg auf die Platte durch einen `Zugang`, und
/// den gibt es nur aus einem Durchgang. Die Proben halten sich daran, statt eine
/// Hintertuer zu bekommen; der Grund steht im Kopf von
/// `krk_core::ablage::sperre`.
fn geladene_belegung(ablage: &Ablage) -> krk_core::ablage::Geladen<Belegung> {
    ablage
        .durchgang(belegung::laden)
        .expect("die Schreibsperre laesst sich nicht nehmen")
}

/// Sichert die Belegung unter der Schreibsperre.
fn belegung_sichern(ablage: &Ablage, belegung: &Belegung) {
    ablage
        .durchgang(|zugang| belegung.sichern(zugang))
        .expect("die Schreibsperre laesst sich nicht nehmen")
        .expect("die Belegung laesst sich sichern");
}

/// Die Kennungen einer Belegung, sortiert: ihr Wortschatz ohne die Reihenfolge.
///
/// Die Reihenfolge bleibt aussen vor, weil eine Nutzerdatei die Funktionen, die
/// sie nennt, nach vorne holt und die uebrigen dahinter antreten laesst.
fn kennungen(belegung: &Belegung) -> Vec<&str> {
    let mut gefunden: Vec<&str> = belegung
        .funktionen()
        .iter()
        .map(|funktion| funktion.kennung())
        .collect();
    gefunden.sort_unstable();
    gefunden
}

/// Die Funktionen, die ab Werk ohne Kombination ausgeliefert werden, ohne
/// `reserviert_fuer` zu tragen.
///
/// Die drei Spaltenschalter der Bereichsleisten-Runde. Die Wahl ist eine
/// Nutzerantwort und keine Auslassung
/// (`circles/260811-1304-statusleiste-mit-bereichsschaltern/decisions/
/// 260812-0306_*_bekommen-die-spaltenschalter-tastenbefehle.md`, Moeglichkeit 2:
/// in der Belegung gefuehrt, ohne ausgelieferte Kombination). Der Grund ist die
/// Knappheit der 39 frei gewaehlten Kombinationen; eine Spaltensichtbarkeit ist
/// eine Einstellung, die man einmal trifft, und kein Handgriff im Arbeitsfluss.
///
/// **Seit dem 260814 kommt eine vierte hinzu, und ihr Grund ist ein anderer.**
/// `tiefe_suche_umschalten` ist das Ankreuzfeld "Deep" der Filter-Runde. Es
/// geht nicht ohne Kombination, weil keine uebrig waere, sondern weil der
/// Nutzer am 260814-1610 keine der drei vorgeschlagenen Ebenen gewaehlt hat
/// (`circles/260814-1551-tippen-filtert-dateiliste-flach-und-tief/decisions/
/// 260814-1552_*_welche-tastenkombination-schaltet-die-tiefe-suche.md`):
/// ausgeliefert wird keine, und wer eine will, vergibt sie in der
/// Belegungsansicht oder in seiner eigenen `keymap.toml`. Eine offen gelassene
/// Wahl ist nicht dasselbe wie eine bewusst gesparte Kombination, und der Grund
/// steht deshalb daneben und nicht in derselben Klammer.
///
/// **Seit dem 260901 tritt eine siebte hinzu, und ihr Grund ist ein anderer als
/// der der sechs davor.** `belegungsdatei_ansehen` stellt die Belegungsdatei des
/// Nutzers in die Vorschau, und der Nutzer hat sie im Auftrag desselben Tages
/// ausdruecklich ohne Kombination bestellt: erreichbar ueber das Hauptmenue, wie
/// die vier Spaltenschalter. **Die sechs davor zerfallen dabei in zwei
/// Gruppen, und nur eine von beiden folgt einer offen gelassenen Wahl.** Die
/// vier Spaltenschalter folgen der getroffenen Antwort vom 260812-0306
/// (Moeglichkeit 2, begruendet mit der Knappheit der Kombinationen), also
/// derselben Sorte Herleitung wie dieser siebte Eintrag; allein
/// `tiefe_suche_umschalten` und `inhaltssuche_umschalten` folgen der am
/// 260814-1610 offen gelassenen Wahl. Die Form ist bei allen dieselbe; die
/// Herleitung trennt die zwei Sucheinstellungen von den uebrigen fuenf.
///
/// **Seit dem 260816 tritt eine fuenfte hinzu, und sie hat denselben Grund wie
/// die vierte.** `inhaltssuche_umschalten` ist das Ankreuzfeld "Content" der
/// Inhaltsfilter-Runde, der zweite Schalter derselben Art neben "Deep". Es
/// folgt der Nutzerantwort vom 260814-1610, die fuer den ersten Schalter dieser
/// Art keine Kombination gewaehlt hat; ein zweiter derselben Art belegt keine
/// der frei gehaltenen Kombinationen, sondern folgt derselben Form.
///
/// **Sie steht hier und nicht in `resources/default-keymap.toml`.** Das Feld
/// `reserviert_fuer` der Datei heisst "benannt, aber einer spaeteren Runde
/// vorbehalten", und diese Funktionen gibt es; es passt also nicht. Die
/// Ausnahme ist damit eine Aussage der Pruefungen ueber die Auslieferung, und
/// **drei Pruefungen brauchen sie**, weshalb sie einmal hier steht und nicht
/// dreimal in je einem Rumpf:
/// [`ab_werk_traegt_genau_diese_liste_keine_kombination`] haelt sie in beiden
/// Richtungen gegen die Auslieferungsbelegung,
/// `jede_funktion_traegt_genau_eine_zeile_und_eine_reservierte_keine_taste`
/// liest sie von der Seite der Belegungsdatei her,
/// `jedes_gebaute_kommando_haengt_an_seiner_ausgelieferten_taste` von der Seite
/// der gebauten Kommandos. Wer eine weitere Funktion ohne Kombination
/// ausliefert, traegt sie mit ihrem Datensatz hier nach; die Runde 23 hat es
/// fuer `spalte_marke_umschalten` getan, den vierten Spaltenschalter, der der
/// Nutzerantwort vom 260812-0306 folgt wie die drei vor ihm.
///
/// # Die Reihenfolge ist die der Belegungsdatei
///
/// Sie ist Teil der Zusage und keine Schreibweise: die tiefe Suche steht in
/// `resources/default-keymap.toml` hinter den Spaltenschaltern, weil sie wie
/// diese bestimmt, was die Dateiliste zeigt, und die Inhaltssuche hinter der
/// tiefen Suche, weil die beiden Schalter in der Bereichsleiste eine Reihe
/// bilden. `belegungsdatei_ansehen` steht **am Ende**, weil der Eintrag dort
/// hinter `belegung_ansehen` steht, also hinter den sechs davor.
///
/// Die Aufzaehlung steht ausgeschrieben statt als Zahl: eine Zahl sagte nicht,
/// **welche** Funktion aus der Markdown-Ausgabe faellt, und genau das ist die
/// Auskunft, die ein Leser braucht.
///
/// # Bis zum 260907 stand dieselbe Aufzaehlung ein zweites Mal
///
/// Sie stand als Literal im Rumpf von `belegungsausgabe::tests::
/// jede_belegte_funktion_steht_in_der_datei_und_keine_unbelegte`
/// (`crates/krk-ui/src/belegungsausgabe.rs`) und trug dort die zweite
/// Pruefrichtung: nicht nur "keine andere Funktion ist ab Werk unbelegt",
/// sondern auch "diese sieben tragen wirklich keine Taste". Beim vierten
/// Eintrag sind die beiden Listen auseinandergelaufen. Der Nutzer hat am
/// 260907 die eine Stelle im Pruefcode gewaehlt, und die zweite Richtung ist
/// mit hierher gezogen, nach `circles/
/// 260814-1551-tippen-filtert-dateiliste-flach-und-tief/decisions/
/// 260814-2326_*_wird-die-liste-der-funktionen-ohne-kombination-an-einer-stelle-gefuehrt.md`
/// (Moeglichkeit 3). Die Probe in `krk-ui` erreicht diese Konstante weiterhin
/// nicht — `krk-ui` hat kein Bibliotheksziel, und `crates/krk-core/tests/` ist
/// eine eigene Kiste —, sie braucht sie aber auch nicht mehr: sie rechnet die
/// unbelegten Funktionen fuer ihren Meldetext aus der Belegung aus, statt sie
/// hinzuschreiben.
///
/// **Der Durchlauf `jede_alle_liste_fuehrt_genau_die_varianten_ihrer_aufzaehlung`
/// (`crates/krk-core/tests/baum.rs`) haelt diese Liste nicht**, und das ist
/// richtig so: er greift Listen namens `ALLE` neben einer Aufzaehlung, und
/// hinter diesen Eintraegen steht keine Aufzaehlung, sondern die Kennungen
/// einer Datei. Die zweite Quelle ist hier `resources/default-keymap.toml`,
/// und die liest [`ab_werk_traegt_genau_diese_liste_keine_kombination`] ueber
/// [`Belegung::auslieferung`].
const OHNE_KOMBINATION_AB_WERK: [&str; 13] = [
    "spalte_groesse_umschalten",
    "spalte_datum_umschalten",
    "spalte_typ_umschalten",
    "spalte_marke_umschalten",
    "tiefe_suche_umschalten",
    "inhaltssuche_umschalten",
    // Ein seltener Befehl der Tabelle einer CSV (E2 und E14 des Plans der
    // CSV-Tabelle); er steht vor der Quicknote, weil sein Block in der
    // Belegungsdatei dort steht.
    "trenntext_trennzeichen_wechseln",
    "quicknote_leeren",
    // Singlestrip und Format (Entscheidung 13 des Plans
    // `261031-1034-plan-quicknote-sichert-sich-als-scratch-txt-und-traegt-strip-und-format.md`).
    "quicknote_singlestrip",
    "quicknote_format",
    "belegungsdatei_ansehen",
    "ort_waehlen",
    "werkseinstellungen",
];

/// Die Kombination zu einer Zeichenkette, oder ein Abbruch mit klarer Meldung.
///
/// **Nur fuer Kombinationen, an denen die Zusage selbst haengt**, etwa die ab
/// Werk freie Eingabetaste. Wer eine Kombination braucht, weil eine bestimmte
/// Funktion sie traegt, nimmt [`ausgeliefert`]; wer eine braucht, weil keine
/// Funktion sie traegt, nimmt [`frei`]. Eine hier hingeschriebene Kombination
/// bindet die Pruefung sonst an eine Belegung, die der Nutzer jederzeit aendert:
/// `oeffnen` ist in zwei Tagen von `return` ueber `cmd+right` auf `right`
/// gewandert und hat dabei dreimal Pruefungen umgeworfen, an deren Zusage
/// nichts kaputt war.
fn kombi(text: &str) -> Kombination {
    match Kombination::lesen(text) {
        Ok(kombination) => kombination,
        Err(fehler) => panic!("\"{text}\" ist keine Kombination: {fehler}"),
    }
}

/// Eine Kombination, die die Auslieferungsbelegung dieser Funktion gibt.
///
/// Die Quelle ist `resources/default-keymap.toml` und nicht diese Datei. Welche
/// der Wege es ist, wenn die Funktion mehrere traegt, bleibt offen: die
/// Pruefungen, die den Aufruf machen, brauchen eine ihrer Kombinationen und
/// nicht eine bestimmte.
fn ausgeliefert(kennung: &str) -> Kombination {
    let belegung = Belegung::auslieferung();
    let Some(funktion) = belegung.funktion(kennung) else {
        panic!("die Auslieferungsbelegung kennt die Funktion {kennung} nicht");
    };
    match funktion.tasten().first() {
        Some(kombination) => *kombination,
        None => panic!("{kennung} traegt ab Werk keine Kombination"),
    }
}

/// Eine Kombination mit Zusatztaste, die die Auslieferungsbelegung keiner
/// Funktion gibt.
///
/// Gesucht statt hingeschrieben, und aus demselben Grund, den der Datensatz
/// unten traegt:
/// jede hingeschriebene Kombination kann eines Tages belegt werden, und dann
/// faellt eine Pruefung um, die von der Belegung gar nicht handelt. `cmd+q` hat
/// genau das am 260805 getan
/// (`issues/260805-0820_*_die-belegungspruefung-nimmt-cmd-q-als-beispiel-fuer-eine-unbelegte-kombination.md`).
fn frei() -> Kombination {
    let belegung = Belegung::auslieferung();
    let vergeben: Vec<Tastendruck> = belegung
        .funktionen()
        .iter()
        .flat_map(|funktion| funktion.tasten())
        .map(|kombination| kombination.tastendruck())
        .collect();

    for taste in parser::TASTEN {
        for maske in masken_mit_zusatztaste() {
            let kombination = Kombination::neu(taste, maske);
            if !vergeben.contains(&kombination.tastendruck()) {
                return kombination;
            }
        }
    }
    panic!("die Auslieferungsbelegung laesst keine Kombination mit Zusatztaste frei");
}

/// Die Funktionen, die ein Nachschlag trifft: eine, zwei bei einer geteilten
/// Kombination, sonst keine.
///
/// **Die Proben, die jede ausgelieferte Kombination nachschlagen, fragen
/// hierueber**, seit eine Kombination zwei Funktionen tragen darf, deren
/// Wirkungsbereiche einander ausschliessen (Modulkopf von
/// `krk_core::tasten::belegung`): die gesuchte Funktion muss eine der
/// getroffenen sein, und welche der beiden ein Anschlag meint, entscheidet
/// erst die Oberflaeche an der Lage.
fn getroffene<'a>(nachschlag: Nachschlag<'a>) -> Vec<&'a belegung::Funktion> {
    match nachschlag {
        Nachschlag::Funktion(funktion) => vec![funktion],
        Nachschlag::Geteilt(erste, zweite) => vec![erste, zweite],
        Nachschlag::Tippen | Nachschlag::Unbelegt => Vec::new(),
    }
}

/// Die Auslieferungsbelegung als Nutzerdatei, in der jede genannte Funktion
/// die genannte Kombination **zuerst** traegt, vor ihren ausgelieferten.
///
/// Aus dem Text der Auslieferung und nicht von Hand, damit der Wortschatz
/// gilt und jede andere Funktion bleibt, wie sie ausgeliefert ist.
fn auslieferung_mit(zusaetze: &[(&str, &str)]) -> String {
    let mut text = belegung::AUSLIEFERUNGSTEXT.to_owned();
    for (kennung, kombination) in zusaetze {
        let kopf = format!("id = \"{kennung}\"\n");
        let beginn = text
            .find(&kopf)
            .unwrap_or_else(|| panic!("{kennung} steht nicht in der Auslieferung"));
        let tasten = beginn
            + text[beginn..]
                .find("tasten = [")
                .unwrap_or_else(|| panic!("{kennung} hat keine Zeile tasten"))
            + "tasten = [".len();
        let leer = text[tasten..].starts_with(']');
        let zusatz = if leer {
            format!("\"{kombination}\"")
        } else {
            format!("\"{kombination}\", ")
        };
        text.insert_str(tasten, &zusatz);
    }
    text
}

/// [`auslieferung_mit`] als Belegung des Nutzers gebaut, samt ihrem Fehler.
#[allow(clippy::result_large_err)]
fn nutzerbelegung_mit(zusaetze: &[(&str, &str)]) -> Result<Belegung, Belegungsfehler> {
    let datei: belegung::Belegungsdatei =
        toml::from_str(&auslieferung_mit(zusaetze)).expect("gueltiges TOML");
    Belegung::vom_nutzer(&datei)
}

// ---------------------------------------------------------------------------
// Die Auslieferungsbelegung
// ---------------------------------------------------------------------------

#[test]
fn die_auslieferungsbelegung_ist_konfliktfrei() {
    let belegung = Belegung::auslieferung();
    let konflikte = belegung.konflikte();

    assert!(
        konflikte.is_empty(),
        "die Auslieferungsbelegung ist nicht konfliktfrei: {}",
        konflikte
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<String>>()
            .join("; ")
    );
}

/// Jede Funktion steht genau einmal, traegt eine Beschriftung und mindestens
/// eine Kombination.
///
/// **Die Ausnahme fuer reservierte Funktionen bleibt stehen, obwohl die
/// Auslieferungsbelegung keine mehr fuehrt.** `bearbeiten` war bis zur
/// Editor-Runde die einzige, und sie traegt seit S6 die Taste F4.
/// `reserviert_fuer` ist damit nicht weg: es ist ein Feld der Belegungsdatei,
/// eine `keymap.toml` aus einer aelteren Fassung kann es tragen, und die Regel
/// "reserviert heisst ohne Kombination" gilt fuer sie weiter.
///
/// **Seit dem 260812 gibt es eine zweite Ausnahme, und sie haengt nicht an
/// `reserviert_fuer`.** Sie steht als [`OHNE_KOMBINATION_AB_WERK`] am Kopf
/// dieser Datei, samt ihrer Begruendung und dem Datensatz dazu; zwei weitere
/// Pruefungen lesen dieselbe Liste.
///
/// **Diese Probe haelt nur die eine Richtung.** Eine Funktion aus der Liste,
/// die spaeter doch eine Kombination bekommt, faellt hier still durch den
/// Ausnahmezweig; die Gegenrichtung haelt
/// [`ab_werk_traegt_genau_diese_liste_keine_kombination`].
#[test]
fn jede_funktion_traegt_genau_eine_zeile_und_eine_reservierte_keine_taste() {
    let belegung = Belegung::auslieferung();

    for (stelle, funktion) in belegung.funktionen().iter().enumerate() {
        for andere in belegung.funktionen().iter().skip(stelle + 1) {
            assert_ne!(
                funktion.kennung(),
                andere.kennung(),
                "{} steht zweimal",
                funktion.kennung()
            );
        }
        assert!(
            !funktion.name().is_empty(),
            "{} ohne Beschriftung",
            funktion.kennung()
        );
        // C3: jede Funktion ausser einer reservierten und den benannten
        // traegt mindestens eine Kombination.
        match funktion.reserviert_fuer() {
            Some(_) => assert!(
                funktion.tasten().is_empty(),
                "{} ist reserviert und traegt trotzdem eine Taste",
                funktion.kennung()
            ),
            None if OHNE_KOMBINATION_AB_WERK.contains(&funktion.kennung()) => {}
            None => assert!(
                !funktion.tasten().is_empty(),
                "{} traegt keine Kombination",
                funktion.kennung()
            ),
        }
    }
}

/// Ab Werk tragen genau die Funktionen aus [`OHNE_KOMBINATION_AB_WERK`] keine
/// Kombination, in deren Reihenfolge.
///
/// **Die Zusage geht in beide Richtungen, und darin liegt der Unterschied zu
/// `jede_funktion_traegt_genau_eine_zeile_und_eine_reservierte_keine_taste`.**
/// Jene liest die Liste als Ausnahme und haelt damit nur die eine Richtung:
/// keine Funktion ausserhalb der Liste steht ohne Kombination da. Eine Funktion
/// **in** der Liste, die spaeter doch eine Kombination bekommt, faellt dort
/// still durch den Ausnahmezweig. Diese Probe haelt die Gegenrichtung: jede
/// genannte traegt wirklich keine.
///
/// Bis zum 260907 stand die Gegenrichtung als `assert_eq!` gegen ein zweites
/// Literal in `crates/krk-ui/src/belegungsausgabe.rs`; der Umzug hierher folgt
/// dem Nutzerentscheid `circles/
/// 260814-1551-tippen-filtert-dateiliste-flach-und-tief/decisions/
/// 260814-2326_*_wird-die-liste-der-funktionen-ohne-kombination-an-einer-stelle-gefuehrt.md`
/// (Moeglichkeit 3).
///
/// **Verglichen wird mit Reihenfolge**, weil die Reihenfolge der Konstante die
/// der Belegungsdatei ist und der Kopf dieser Datei sie begruendet. Ein
/// Vergleich ohne sie liesse eine umgestellte `default-keymap.toml` durch, und
/// die Begruendung stuende dann neben einer Zusage, die sie nicht mehr traegt.
#[test]
fn ab_werk_traegt_genau_diese_liste_keine_kombination() {
    let belegung = Belegung::auslieferung();

    let unbelegt: Vec<&str> = belegung
        .funktionen()
        .iter()
        .filter(|funktion| funktion.tasten().is_empty())
        .map(|funktion| funktion.kennung())
        .collect();

    // Der Meldetext nennt beide Seiten beim Namen: `assert_eq!` schreibt die
    // gefundene und die erwartete Liste aus, und die zwei Zeilen darunter
    // sagen, welcher Eintrag zu viel und welcher zu wenig dasteht. Ohne sie
    // muesste ein Leser zwei siebenstellige Listen von Hand gegeneinander
    // halten.
    let zuviel: Vec<&str> = unbelegt
        .iter()
        .copied()
        .filter(|kennung| !OHNE_KOMBINATION_AB_WERK.contains(kennung))
        .collect();
    let zuwenig: Vec<&str> = OHNE_KOMBINATION_AB_WERK
        .iter()
        .copied()
        .filter(|kennung| !unbelegt.contains(kennung))
        .collect();

    assert_eq!(
        unbelegt, OHNE_KOMBINATION_AB_WERK,
        "ab Werk sind andere Funktionen unbelegt als die vier Spaltenschalter, die tiefe \
         Suche, die Inhaltssuche und die Belegungsdatei; ohne Kombination und nicht in der \
         Liste: {zuviel:?}; in der Liste und mit Kombination: {zuwenig:?}"
    );
}

#[test]
fn die_ab_werk_freien_kombinationen_kommen_nicht_vor() {
    // Die Zusage: eine Kombination, die ein Leser belegt erwartete und die
    // ausdruecklich frei bleibt, steht in keiner Tastenliste. Der Name nennt
    // ihre Zahl nicht, denn die Liste waechst und schrumpft; eine Zahl im Namen
    // bindet die Pruefung an ihre Groesse statt an ihre Zusage und muesste bei
    // jeder Aenderung mit umbenannt werden.
    //
    // **Zwischen dem 260811 und dem 260818 stand hier eine einzige Kombination
    // und keine Schleife**, weil Clippy eine Schleife ueber ein Element abweist
    // (`single_element_loop`). Seit Opt+Cmd+Entf danebensteht, traegt die
    // Pruefung wieder eine Liste, und die Liste ist die Zusage: sie und der
    // Kopfkommentar von `resources/default-keymap.toml` (`:62`-`:67`) nennen
    // dieselben Kombinationen.
    //
    // Umschalt+Entf bleibt ab Werk frei. Bis zum 260817 stand der Grund im
    // Datensatz `shared/decisions/
    // 260802-0842_*_loeschen-papierkorb-oder-endgueltig.md`, naemlich dass die
    // Kombination nichts endgueltig loesche; seit dem Wegfall des endgueltigen
    // Loeschens fuehrt der Kopfkommentar von `resources/default-keymap.toml`
    // sie ohne diesen Zusatz weiter.
    //
    // **Opt+Cmd+Entf ist am 260817 danebengetreten** (`82707ef`). Es trug bis
    // dahin das endgueltige Loeschen und ist mit ihm frei geworden. Neu
    // vergeben wird es nicht: im Finder bedeutet es "sofort loeschen", und
    // diese Bedeutung hat KRK nicht mehr (`shared/decisions/
    // 260817-0536_*_bekommt-f8-den-papierkorb-nachdem-das-endgueltige-loeschen-weggefallen-ist.md`).
    //
    // **Die Eingabetaste stand bis zum 260811 hier und steht es nicht mehr.**
    // Der Nutzer hatte sie am 260804 freigegeben, als der Einstieg in den
    // Ordner von ihr weggewandert ist (C2), und am 260811-1505 hat er sie fuer
    // `mit_standardprogramm_oeffnen` vergeben (`decisions/
    // 260811-1300_*_welche-vier-kombinationen-gelten-ab-werk.md`,
    // Moeglichkeit 1). Freihalten war nie das Ziel, sondern der Zwischenstand:
    // die Taste war fuer die Handlung reserviert, die sie jetzt traegt.
    //
    // Dass ein Blatt die Taste weiterhin an seine Vorgabeschaltflaeche
    // durchlaesst, ist keine Zusage dieser Pruefung und wird anderswo gehalten:
    // der Anwendungsdelegierte weist bei stehendem Blatt jeden Befehl ausser
    // dem Abbruch ab, und der Tastendruck laeuft danach unveraendert an AppKit
    // weiter.
    //
    // **Cmd+C und Cmd+V standen bis zum 260805 hier und stehen es nicht mehr.**
    // Seit S13b tragen sie die Textbefehle des Menues "Bearbeiten", und die
    // Zusage dieser Pruefung lautet "steht in keiner Tastenliste"; fuer die
    // beiden stimmt sie nicht mehr. Was sie heute zusagen, naemlich im
    // Dateifenster nichts auszuloesen, prueft
    // `der_nachschlag_haengt_nicht_an_der_reihenfolge_der_eintraege` weiter
    // unten, und dort steht es unter seinem richtigen Grund: nicht "unbelegt",
    // sondern "vom Menue zugestellt". Die Reservierung aus C3 ist fuer Cmd+C
    // damit eingeloest und nicht gebrochen (Nutzerentscheid vom 260805-0000,
    // `decisions/
    // 260805-0000_*_menuekuerzel-in-die-konflikterkennung-oder-daneben.md`).
    // Fuer Cmd+V ist sie seit dem 260907 wieder offen: das Einfuegen in den
    // Filtertext ist auf Cmd+F gewandert, der Anwendungsdelegierte beantwortet
    // `paste:` nicht mehr, und die Kombination wartet auf die Runde, die die
    // Dateizwischenablage baut.
    //
    // ctrl+b und ctrl+s sind mit derselben Aenderung unbelegt geworden und
    // gehoeren trotzdem nicht hierher. Sie waren eine Behelfsbelegung fuer den
    // Auf- und Abstieg, deren Grund weggefallen ist; niemand erwartet sie in
    // einem Dateimanager. Sie hier zu fuehren hiesse zusagen, dass sie frei
    // bleiben, und wuerde ausgerechnet ctrl+s dem Editor spaeterer Runden
    // verstellen.
    let belegung = Belegung::auslieferung();
    for text in ["shift+delete", "opt+cmd+delete"] {
        let druck = kombi(text).tastendruck();
        assert!(
            matches!(
                belegung.nachschlag(druck),
                Nachschlag::Tippen | Nachschlag::Unbelegt
            ),
            "{text} ist ab Werk belegt"
        );
    }
}

// ---------------------------------------------------------------------------
// Der Zusteller (Schritt 13c)
// ---------------------------------------------------------------------------
//
// Die Regel, an der die fuenf Pruefungen dieses Abschnitts haengen: zwei
// Funktionen sind genau dann ein Konflikt, wenn sie dieselbe Kombination tragen
// und denselben Zusteller haben. Der Zusteller steht in `gehalten_von`: ohne das
// Feld stellt der Ereignisabgriff aus C2 zu, mit dem Wert "menue" das
// Hauptmenue. Nutzerentscheid vom 260805, `decisions/
// 260805-0713_*_ist-eine-kombination-bei-zwei-zustellern-ein-konflikt.md`.

#[test]
fn cmd_a_steht_bei_zwei_funktionen_und_ist_kein_konflikt() {
    // Der Fall, der keiner ist: in der Liste markiert cmd+a alle Eintraege, im
    // Eingabefeld waehlt es den Text aus, wie auf dem Mac ueblich. **Bis zum
    // 260907 stand hier "und der einzige seiner Art in der
    // Auslieferungsbelegung"**; seither traegt cmd+f dieselbe Bauart, und
    // `cmd_f_steht_bei_zwei_funktionen_und_ist_kein_konflikt` darunter prueft
    // sie. Eine Zahl steht in keiner der beiden Pruefungen, weil die naechste
    // Doppelung sie falsch machte.
    let belegung = Belegung::auslieferung();
    let cmd_a = kombi("cmd+a");

    for kennung in ["alle_markieren", "text_alles_auswaehlen"] {
        let Some(funktion) = belegung.funktion(kennung) else {
            panic!("die Auslieferungsbelegung kennt {kennung} nicht");
        };
        assert!(
            funktion.tasten().contains(&cmd_a),
            "{kennung} traegt cmd+a nicht mehr; die Pruefung misst dann nichts"
        );
    }
    assert_eq!(
        belegung.funktion("alle_markieren").unwrap().gehalten_von(),
        None
    );
    assert_eq!(
        belegung
            .funktion("text_alles_auswaehlen")
            .unwrap()
            .gehalten_von(),
        Some("menue")
    );
    assert!(
        belegung.konflikte().is_empty(),
        "verschiedene Zusteller auf einer Kombination gelten als Konflikt"
    );
}

/// Cmd+F traegt zwei Funktionen mit verschiedenen Zustellern, und die
/// Trennung, soweit sie ohne Fenster pruefbar ist.
///
/// **Der zweite Fall der Bauart, seit dem Nutzerentscheid vom 260907-2009**
/// (`circles/260828-1041-dateilistenfilter-nimmt-eingaben-per-paste/decisions/260828-1041_*_was-tut-cmd-v-mit-einem-dateiverweis-sobald-die-dateizwischenablage-gebaut-ist.md`):
/// `editor_suchen` sucht im Editor im Text, `filter_einfuegen` haengt im
/// Dateifenster die Zwischenablage an den Filtertext. Kein Konflikt, weil der
/// erste vom Ereignisabgriff und der zweite vom Menue zugestellt wird.
///
/// **Die zwei Paare trennen an verschiedenen Stellen, und deshalb steht diese
/// Pruefung neben der zu cmd+a und nicht in ihr.** Bei cmd+a trennt der
/// Fokusvorbehalt: im Textfeld gehoert der Ersthelfer AppKit, und der Abgriff
/// gibt den Anschlag frei. Bei cmd+f gehoert der Ersthelfer im Dateifenster
/// KRK; der Abgriff schlaegt nach, **findet** `editor_suchen`, und erst der
/// Wirkungsbereich weist es ab. Genau diese Kette ist hier gemessen: der
/// Nachschlag liefert `editor_suchen` und nicht `filter_einfuegen`, und dessen
/// Wirkungsbereich ist der Editor. Was danach kommt — dass AppKit den
/// Anschlag ans Menue reicht und der Delegierte `filterEinfuegen:`
/// beantwortet — verlangt ein laufendes Buendel und steht nicht hier.
#[test]
fn cmd_f_steht_bei_zwei_funktionen_und_ist_kein_konflikt() {
    let belegung = Belegung::auslieferung();
    let cmd_f = kombi("cmd+f");

    for kennung in ["editor_suchen", "filter_einfuegen"] {
        let Some(funktion) = belegung.funktion(kennung) else {
            panic!("die Auslieferungsbelegung kennt {kennung} nicht");
        };
        assert!(
            funktion.tasten().contains(&cmd_f),
            "{kennung} traegt cmd+f nicht mehr; die Pruefung misst dann nichts"
        );
    }
    assert_eq!(
        belegung.funktion("editor_suchen").unwrap().gehalten_von(),
        None,
        "editor_suchen wird nicht mehr vom Ereignisabgriff zugestellt"
    );
    assert_eq!(
        belegung
            .funktion("filter_einfuegen")
            .unwrap()
            .gehalten_von(),
        Some("menue"),
        "filter_einfuegen wird nicht vom Menue zugestellt; ohne den anderen \
         Zusteller waere cmd+f ein Konflikt"
    );
    assert!(
        belegung.konflikte().is_empty(),
        "verschiedene Zusteller auf einer Kombination gelten als Konflikt"
    );

    // Die zugestellte Funktion traegt kein Kommando und ist damit ueber den
    // Abgriff auf keinem Weg erreichbar; wo sie wirkt, entscheidet die
    // Antwortkette und nicht diese Kiste.
    assert!(
        belegung
            .funktion("filter_einfuegen")
            .unwrap()
            .kommando()
            .is_none(),
        "filter_einfuegen traegt ein Kommando und liefe damit ueber den Abgriff"
    );

    // Die Trennung, soweit sie hier zu messen ist: der Abgriff schlaegt cmd+f
    // nach und bekommt `editor_suchen`, denn `nachschlag` ueberspringt jede vom
    // Menue gehaltene Funktion. Der Anschlag faellt erst am Wirkungsbereich
    // durch — nicht am Fokusvorbehalt, der im Dateifenster ja steht —, und
    // genau danach erreicht er das Menue.
    let Nachschlag::Funktion(gefunden) = belegung.nachschlag(cmd_f.tastendruck()) else {
        panic!("cmd+f wird nicht mehr nachgeschlagen");
    };
    assert_eq!(
        gefunden.kennung(),
        "editor_suchen",
        "der Nachschlag liefert fuer cmd+f eine andere Funktion; eine vom Menue \
         gehaltene darf er nie liefern"
    );
    // Seit Schritt 3.3 der krkhome-Arbeit traegt die Suche `Editortext` statt
    // `Editor`; beide verlangen den Fokus im Editor, und die Trennung bleibt.
    assert_eq!(
        gefunden.kommando().map(Kommando::wirkungsbereich),
        Some(Wirkungsbereich::Editortext),
        "editor_suchen wirkt nicht mehr allein im Text des Editors; dann trennt \
         der Wirkungsbereich das Paar womoeglich nicht mehr, und cmd+f schluckte \
         den Anschlag auch im Dateifenster"
    );
}

#[test]
fn zwei_funktionen_desselben_zustellers_auf_einer_kombination_bleiben_ein_konflikt() {
    // Beide Zusteller, damit die Regel nicht zu "kein Konflikt zwischen Menue
    // und Dateifenster" verwaessert: zwei Menueeintraege auf derselben
    // Kombination sind sehr wohl einer.
    let faelle = [
        (
            "abgriff",
            r#"
[[funktion]]
id = "kopieren"
name = "In das andere Fenster kopieren"
tasten = ["ctrl+j"]

[[funktion]]
id = "verschieben"
name = "In das andere Fenster verschieben"
tasten = ["ctrl+j"]
"#,
            "In das andere Fenster kopieren",
            "In das andere Fenster verschieben",
        ),
        (
            "menue",
            r#"
[[funktion]]
id = "text_kopieren"
name = "Kopieren"
tasten = ["ctrl+j"]
gehalten_von = "menue"

[[funktion]]
id = "text_einfuegen"
name = "Einfügen"
tasten = ["ctrl+j"]
gehalten_von = "menue"
"#,
            "Kopieren",
            "Einfügen",
        ),
    ];

    for (zweck, keymap, andere, bewerber) in faelle {
        let ordner = Pruefordner::neu(zweck);
        let ablage = ablage_mit(&ordner, keymap);

        let geladen = geladene_belegung(&ablage);

        assert_eq!(
            geladen.wert,
            Belegung::auslieferung(),
            "der Konflikt unter dem Zusteller {zweck} blieb unbemerkt"
        );
        let Some(ersetzung) = geladen.ersetzung else {
            panic!("der Konflikt unter dem Zusteller {zweck} blieb unbemerkt");
        };
        let meldung = ersetzung.grund.einzelheit();
        assert!(
            meldung.contains(andere) && meldung.contains(bewerber),
            "die Meldung nennt nicht beide Funktionen: {meldung}"
        );
    }
}

#[test]
fn die_umbelegung_vergleicht_den_zusteller_ebenso() {
    // Dieselbe Regel auf dem zweiten Weg in eine Belegung, den die
    // Belegungsansicht aus C3 geht.
    let mut belegung = Belegung::auslieferung();
    let cmd_a = kombi("cmd+a");
    let cmd_x = kombi("cmd+x");

    // Verschiedene Zusteller: kein Konflikt. cmd+x haelt der Menueeintrag
    // "Ausschneiden"; das Markieren aller Eintraege stellt der Abgriff zu.
    assert_eq!(belegung.zuweisen("alle_markieren", cmd_x), Ok(()));
    assert!(belegung.konflikte().is_empty());

    // Derselbe Zusteller, zweimal Menue: Konflikt, mit beiden Namen.
    let Err(Zuweisungsfehler::Konflikt(konflikt)) = belegung.zuweisen("text_ausschneiden", cmd_a)
    else {
        panic!("cmd+a an einen zweiten Menueeintrag lieferte keinen Konflikt");
    };
    assert_eq!(konflikt.andere.kennung, "text_alles_auswaehlen");
    assert_eq!(konflikt.bewerber.kennung, "text_ausschneiden");

    // Derselbe Zusteller, zweimal Abgriff: ebenso.
    let Err(Zuweisungsfehler::Konflikt(konflikt)) = belegung.zuweisen("markierung_aufheben", cmd_a)
    else {
        panic!("cmd+a an eine zweite Funktion des Dateifensters lieferte keinen Konflikt");
    };
    assert_eq!(konflikt.andere.kennung, "alle_markieren");
}

#[test]
fn eine_unbelegte_menuefunktion_nimmt_ihre_kombination_ohne_konflikt_an() {
    // Der Satz aus dem Abnahmekriterium, an einer Belegung gemessen, in der die
    // Zuweisung wirklich etwas aendert: `text_alles_auswaehlen` steht ohne
    // Taste da, `alle_markieren` haelt cmd+a.
    let ordner = Pruefordner::neu("zuweisen-menue");
    let ablage = ablage_mit(
        &ordner,
        r#"
[[funktion]]
id = "alle_markieren"
name = "Alle Einträge markieren"
tasten = ["cmd+a"]

[[funktion]]
id = "text_alles_auswaehlen"
name = "Alles auswählen"
tasten = []
gehalten_von = "menue"
"#,
    );
    let mut belegung = geladene_belegung(&ablage).wert;

    assert_eq!(
        belegung.zuweisen("text_alles_auswaehlen", kombi("cmd+a")),
        Ok(())
    );

    assert!(belegung.konflikte().is_empty());
    assert_eq!(
        belegung
            .funktion("text_alles_auswaehlen")
            .unwrap()
            .tasten()
            .len(),
        1
    );
}

#[test]
fn der_nachschlag_haengt_nicht_an_der_reihenfolge_der_eintraege() {
    // Ohne das Ueberspringen im Nachschlag bestimmte die Reihenfolge der
    // Eintraege in der Datei des Nutzers, ob das Markieren aller Eintraege noch
    // wirkt. Diese Datei stellt den Textbefehl bewusst nach vorn.
    let ordner = Pruefordner::neu("reihenfolge");
    let ablage = ablage_mit(
        &ordner,
        r#"
[[funktion]]
id = "text_alles_auswaehlen"
name = "Alles auswählen"
tasten = ["cmd+a"]
gehalten_von = "menue"

[[funktion]]
id = "alle_markieren"
name = "Alle Einträge markieren"
tasten = ["cmd+a"]

[[funktion]]
id = "fenster_schliessen"
name = "Fenster schließen"
tasten = ["shift+cmd+w"]
gehalten_von = "menue"
"#,
    );
    let geladen = geladene_belegung(&ablage);
    assert!(!geladen.ist_ersetzt(), "die Datei ist gueltig");
    let belegung = geladen.wert;

    let Nachschlag::Funktion(funktion) = belegung.nachschlag(kombi("cmd+a").tastendruck()) else {
        panic!("cmd+a trifft keine Funktion, obwohl alle_markieren sie traegt");
    };
    assert_eq!(funktion.kennung(), "alle_markieren");
    assert_eq!(funktion.kommando(), Some(Kommando::AlleMarkieren));

    // Die vierte Stelle der Regel, am Wortschatz gemessen: ein vom Hauptmenue
    // zugestellter Befehl liefert kein Kommando und wird vom Nachschlag
    // uebersprungen. Gemessen wird sie an `text_alles_auswaehlen`, das
    // `gehalten_von = "menue"` **ab Werk** traegt.
    let alles = belegung
        .funktion("text_alles_auswaehlen")
        .expect("die Funktion steht in der Datei");
    assert_eq!(alles.gehalten_von(), Some("menue"));
    assert_eq!(alles.kommando(), None);

    // **Und `fenster_schliessen` bleibt erreichbar, obwohl die Datei ihm einen
    // Zusteller gibt.** Bis zum 260908 nahm dieser eine Eintrag den gebauten
    // Befehl still aus dem Abgriff; seither kommen `name`, `reserviert_fuer`
    // und `gehalten_von` aus dem Wortschatz, und die Auslieferung gibt
    // `fenster_schliessen` ausdruecklich keinen Zusteller
    // (`shared/issues/260826-1223_*_die-nutzerdatei-setzt-den-zusteller-frei-*`).
    let geschlossen = belegung
        .funktion("fenster_schliessen")
        .expect("die Funktion steht in der Datei");
    assert_eq!(geschlossen.gehalten_von(), None);
    assert_eq!(geschlossen.kommando(), Some(Kommando::FensterSchliessen));
    assert!(matches!(
        belegung.nachschlag(kombi("shift+cmd+w").tastendruck()),
        Nachschlag::Funktion(_)
    ));

    // Die drei Textbefehle der Auslieferungsbelegung loesen im Dateifenster
    // nichts aus. cmd+a fehlt hier, weil es dort das Markieren traegt.
    let ab_werk = Belegung::auslieferung();
    for text in ["cmd+x", "cmd+c", "cmd+v"] {
        assert_eq!(
            ab_werk.nachschlag(kombi(text).tastendruck()),
            Nachschlag::Unbelegt,
            "{text} loest im Dateifenster etwas aus"
        );
    }
}

#[test]
fn der_rueckweg_ueber_die_belegungsdatei_traegt_den_zusteller_mit() {
    // Fehlte `gehalten_von` im Rueckweg, schriebe KRK beim Sichern eine Datei,
    // die es beim naechsten Start als widerspruechlich abweist.
    let ordner = Pruefordner::neu("rueckweg");
    let ablage =
        Ablage::oeffnen(Ablageort::an(ordner.pfad())).expect("die Ablage laesst sich oeffnen");
    let belegung = Belegung::auslieferung();

    let text = toml::to_string(&krk_core::tasten::Belegungsdatei::from(&belegung))
        .expect("die Belegung laesst sich schreiben");
    assert!(
        text.contains("gehalten_von"),
        "der Rueckweg laesst den Zusteller fallen"
    );
    let wieder: krk_core::tasten::Belegungsdatei =
        toml::from_str(&text).expect("und wieder einlesen");
    assert_eq!(Belegung::vom_nutzer(&wieder), Ok(belegung.clone()));

    // Und derselbe Weg ueber die Platte, den `Belegung::sichern` wirklich geht.
    belegung_sichern(&ablage, &belegung);
    let geladen = geladene_belegung(&ablage);
    assert!(
        !geladen.ist_ersetzt(),
        "die selbst geschriebene keymap.toml wurde beim Einlesen abgewiesen"
    );
    assert_eq!(geladen.wert, belegung);
}

// ---------------------------------------------------------------------------
// Einander ausschliessende Wirkungsbereiche (Schritt 3 des Plans
// `260926-2308_*_plan-termine-als-weitere-datei-im-heimordner.md`)
// ---------------------------------------------------------------------------
//
// Die zweite Haelfte der Konfliktregel: zwei Funktionen desselben Zustellers
// duerfen eine Kombination tragen, wenn ihre Wirkungsbereiche einander
// ausschliessen, also der eine allein im Editor und der andere allein
// ausserhalb wirkt (Entscheid
// `260926-2308_*_duerfen-zwei-funktionen-desselben-zustellers-eine-kombination-tragen-wenn-ihre-wirkungsbereiche-einander-ausschliessen.md`).
// Die Proben arbeiten mit `editor_sichern` auf `cmd+2`, der Kombination von
// `sortierung_groesse`: die Regel haengt an keiner Kennung. `cmd+1` trug vom
// 260926 bis zum 261111 in der Auslieferung selbst zwei Funktionen, die
// Sortierung nach Name und die Richtung der Termine; was aus der zweiten
// geworden ist, steht im Abschnitt darunter.

/// `editor_sichern` zusaetzlich auf `cmd+2` laedt ohne Ersetzung, und der
/// Nachschlag nennt beide Funktionen in der Reihenfolge der Belegung.
#[test]
fn eine_kombination_im_editor_und_im_dateifenster_ist_kein_konflikt() {
    let ordner = Pruefordner::neu("geteilt");
    let ablage = ablage_mit(&ordner, &auslieferung_mit(&[("editor_sichern", "cmd+2")]));
    let geladen = geladene_belegung(&ablage);
    assert!(
        !geladen.ist_ersetzt(),
        "cmd+2 auf Dateifenster und Editor ist ein Konflikt geworden"
    );
    let belegung = geladen.wert;
    let Nachschlag::Geteilt(erste, zweite) = belegung.nachschlag(kombi("cmd+2").tastendruck())
    else {
        panic!("cmd+2 ergibt keinen geteilten Nachschlag");
    };
    assert_eq!(erste.kennung(), "sortierung_groesse");
    assert_eq!(zweite.kennung(), "editor_sichern");
    assert_eq!(
        Wirkungsbereich::Dateifenster.seite(),
        Seite::Ausserhalb,
        "die Probe haengt an der Seite des Dateifensters"
    );
    assert!(Wirkungsbereich::Dateifenster.schliesst_aus(Wirkungsbereich::Editor));
    assert!(Wirkungsbereich::Editor.schliesst_aus(Wirkungsbereich::Dateifenster));
}

/// Zwei Funktionen, die beide ausserhalb des Editors wirken, bleiben auf
/// einer Kombination ein Konflikt, und die Meldung nennt beide.
#[test]
fn eine_kombination_zweimal_im_dateifenster_bleibt_ein_konflikt() {
    let Err(Belegungsfehler::Konflikt(konflikt)) =
        nutzerbelegung_mit(&[("sortierung_groesse", "cmd+1")])
    else {
        panic!("cmd+1 auf zwei Sortierungen ist kein Konflikt mehr");
    };
    assert_eq!(konflikt.andere.kennung, "sortierung_name");
    assert_eq!(konflikt.bewerber.kennung, "sortierung_groesse");
}

/// Ein Befehl, der ueberall wirkt, schliesst nichts aus und bleibt auf einer
/// Kombination mit jedem anderen ein Konflikt.
#[test]
fn eine_kombination_mit_einem_befehl_fuer_ueberall_bleibt_ein_konflikt() {
    assert_eq!(Wirkungsbereich::Ueberall.seite(), Seite::Beide);
    let Err(Belegungsfehler::Konflikt(konflikt)) =
        nutzerbelegung_mit(&[("fenster_schliessen", "cmd+1")])
    else {
        panic!("cmd+1 auf fenster_schliessen ist kein Konflikt mehr");
    };
    assert_eq!(konflikt.andere.kennung, "sortierung_name");
}

/// Drei Funktionen auf einer Kombination sind immer ein Konflikt: zwei davon
/// stehen auf derselben Seite.
#[test]
fn drei_funktionen_auf_einer_kombination_sind_ein_konflikt() {
    let Err(Belegungsfehler::Konflikt(konflikt)) =
        nutzerbelegung_mit(&[("editor_sichern", "cmd+2"), ("eintrag_loeschen", "cmd+2")])
    else {
        panic!("cmd+2 auf drei Funktionen ist kein Konflikt");
    };
    assert_eq!(konflikt.andere.kennung, "editor_sichern");
    assert_eq!(konflikt.bewerber.kennung, "eintrag_loeschen");
}

/// Die Umbelegung folgt derselben Regel wie das Einlesen, in beiden
/// Richtungen: was das Einlesen annimmt, nimmt `zuweisen` an, und was es
/// abweist, weist `zuweisen` ab, gleich welche der beiden Funktionen die
/// Kombination zuerst traegt.
#[test]
fn die_umbelegung_folgt_derselben_regel_wie_das_einlesen() {
    let cmd_2 = kombi("cmd+2");
    let cmd_s = ausgeliefert("editor_sichern");

    // Editor auf die Kombination des Dateifensters, und umgekehrt.
    let mut belegung = Belegung::auslieferung();
    assert_eq!(belegung.zuweisen("editor_sichern", cmd_2), Ok(()));
    assert!(belegung.konflikte().is_empty());
    assert_eq!(belegung.zuweisen("sortierung_datum", cmd_s), Ok(()));
    assert!(belegung.konflikte().is_empty());

    // Dieselbe Seite: Konflikt, in beiden Richtungen, mit beiden Namen.
    let Err(Zuweisungsfehler::Konflikt(konflikt)) =
        Belegung::auslieferung().zuweisen("sortierung_datum", cmd_2)
    else {
        panic!("cmd+2 an eine zweite Sortierung lieferte keinen Konflikt");
    };
    assert_eq!(konflikt.andere.kennung, "sortierung_groesse");
    let Err(Zuweisungsfehler::Konflikt(konflikt)) =
        Belegung::auslieferung().zuweisen("eintrag_loeschen", cmd_s)
    else {
        panic!("cmd+s an einen zweiten Befehl des Editors lieferte keinen Konflikt");
    };
    assert_eq!(konflikt.andere.kennung, "editor_sichern");

    // Das Einlesen gibt dieselben Antworten.
    assert!(nutzerbelegung_mit(&[("editor_sichern", "cmd+2")]).is_ok());
    assert!(nutzerbelegung_mit(&[("sortierung_datum", "cmd+s")]).is_ok());
    assert!(nutzerbelegung_mit(&[("eintrag_loeschen", "cmd+s")]).is_err());
}

// ---------------------------------------------------------------------------
// Die zurueckgezogene Kennung `termine_richtung_umkehren` (Schritt 3 des Plans
// `261111-0852-plan-menue-navigation-und-notizordner-mit-minutes.md`, C3.4 und
// C3.10 des Spec)
// ---------------------------------------------------------------------------
//
// Vom 260926 bis zum 261111 trug `cmd+1` in der Auslieferung zwei Funktionen,
// die Sortierung nach Name und die Richtung der Termintabelle. Mit der
// Termintabelle ist die zweite gefallen; ihre Kennung steht seitdem in
// `belegung::ZURUECKGEZOGENE_KENNUNGEN`.

/// C3.4, Kernhaelfte: die Auslieferung kennt die Funktion nicht mehr, und
/// `cmd+1` gehoert allein dem Sortieren nach Name.
#[test]
fn cmd_1_gehoert_in_der_auslieferung_allein_dem_sortieren_nach_name() {
    let belegung = Belegung::auslieferung();
    assert!(belegung.funktion("termine_richtung_umkehren").is_none());
    assert_eq!(Kommando::aus_kennung("termine_richtung_umkehren"), None);
    assert_eq!(
        Funktionsschluessel::aus_kennung("termine_richtung_umkehren"),
        None
    );
    assert_eq!(ausgeliefert("sortierung_name"), kombi("cmd+1"));
    assert!(matches!(
        belegung.nachschlag(kombi("cmd+1").tastendruck()),
        Nachschlag::Funktion(funktion) if funktion.kennung() == "sortierung_name"
    ));
    assert!(belegung.konflikte().is_empty());
}

/// Die Auslieferungsbelegung als Nutzerdatei aus der Zeit vor dem 261111:
/// mit dem Block der entfallenen Funktion, in der Form, in der
/// `Belegung::sichern` ihn geschrieben hat (mit `name`), und mit den
/// genannten eigenen Zuweisungen.
fn keymap_von_vor_dem_rueckzug(zusaetze: &[(&str, &str)]) -> String {
    let block = "\n[[funktion]]\nid = \"termine_richtung_umkehren\"\nname = \"Termine: Sortierrichtung umkehren\"\ntasten = [\"cmd+1\"]\n";
    let text = auslieferung_mit(zusaetze);
    // Mitten in die Datei und nicht ans Ende: hinter den Block von
    // `pin_aendern`, wo er bis zum 261111 stand.
    let anker = "id = \"pin_aendern\"\ntasten = [\"shift+cmd+p\"]\n";
    let stelle = text
        .find(anker)
        .expect("der Block von pin_aendern steht in der Auslieferung")
        + anker.len();
    format!("{}{block}{}", &text[..stelle], &text[stelle..])
}

/// C3.10: eine eigene `keymap.toml`, die `termine_richtung_umkehren` noch
/// nennt, laedt ohne Ersetzung; die uebrigen eigenen Zuweisungen gelten, die
/// Funktion fehlt in der geladenen Belegung, `cmd+1` sortiert nach Name, und
/// das Sichern schreibt die Kennung nicht zurueck.
#[test]
fn eine_keymap_mit_der_entfallenen_richtung_der_termine_laedt_und_sichert_ohne_sie() {
    let gesichert = keymap_von_vor_dem_rueckzug(&[("editor_sichern", "cmd+2")]);
    assert!(gesichert.contains("id = \"termine_richtung_umkehren\""));
    let ordner = Pruefordner::neu("zurueckgezogen");
    let ablage = ablage_mit(&ordner, &gesichert);

    let geladen = geladene_belegung(&ablage);
    assert!(
        !geladen.ist_ersetzt(),
        "die Belegung mit der entfallenen Kennung wurde verworfen"
    );
    let belegung = geladen.wert;
    assert!(belegung.funktion("termine_richtung_umkehren").is_none());
    assert!(belegung.konflikte().is_empty());

    // Die eigene Zuweisung des Nutzers gilt: `cmd+2` traegt neben der
    // Sortierung nach Groesse das Sichern, und `cmd+s` behaelt es auch.
    let Nachschlag::Geteilt(erste, zweite) = belegung.nachschlag(kombi("cmd+2").tastendruck())
    else {
        panic!("die eigene Zuweisung cmd+2 ist verloren");
    };
    assert_eq!(
        (erste.kennung(), zweite.kennung()),
        ("sortierung_groesse", "editor_sichern")
    );
    assert_ne!(
        belegung,
        Belegung::auslieferung(),
        "geladen ist die Auslieferung und nicht die Belegung des Nutzers"
    );
    // Bis auf die eine Zuweisung ist es die Auslieferung, Funktion fuer
    // Funktion: nichts sonst ist beim Uebergehen verloren gegangen.
    assert_eq!(kennungen(&belegung), kennungen(&Belegung::auslieferung()));
    assert!(matches!(
        belegung.nachschlag(kombi("cmd+1").tastendruck()),
        Nachschlag::Funktion(funktion) if funktion.kennung() == "sortierung_name"
    ));

    // Die Datei auf der Platte bleibt beim Laden, wie sie ist.
    let pfad = ablage.pfad(Datei::Belegung);
    assert_eq!(
        fs::read_to_string(&pfad).expect("keymap.toml ist lesbar"),
        gesichert,
        "das Laden hat die Datei angefasst"
    );

    // Das Sichern schreibt die Kennung nicht zurueck, und was es schreibt,
    // laedt wieder als dieselbe Belegung.
    belegung_sichern(&ablage, &belegung);
    let geschrieben = fs::read_to_string(&pfad).expect("keymap.toml ist lesbar");
    assert!(
        !geschrieben.contains("termine_richtung_umkehren"),
        "das Sichern schreibt die entfallene Kennung zurueck"
    );
    let wieder = geladene_belegung(&ablage);
    assert!(!wieder.ist_ersetzt());
    assert_eq!(wieder.wert, belegung);
}

/// Die Duldung reicht genau so weit wie die Liste: jede Kennung darin ist
/// keine Funktion mehr, `endgueltig_loeschen` steht nicht darin (Nutzerantwort
/// vom 260817, gehalten von
/// `eine_keymap_mit_der_zurueckgezogenen_kennung_wird_als_ganzes_verworfen`),
/// und eine unbekannte Kennung, die nicht in der Liste steht, verwirft die
/// Belegung weiter als Ganzes, auch neben einer geduldeten.
#[test]
fn geduldet_sind_allein_die_benannten_zurueckgezogenen_kennungen() {
    assert_eq!(
        belegung::ZURUECKGEZOGENE_KENNUNGEN,
        ["termine_richtung_umkehren"]
    );
    for kennung in belegung::ZURUECKGEZOGENE_KENNUNGEN {
        assert_eq!(
            Funktionsschluessel::aus_kennung(kennung),
            None,
            "{kennung} ist noch eine Funktion und steht in der Liste der zurueckgezogenen"
        );
    }

    let mit_tippfehler = format!(
        "{}\n[[funktion]]\nid = \"termine_richtung_umkeren\"\ntasten = []\n",
        keymap_von_vor_dem_rueckzug(&[])
    );
    let datei: belegung::Belegungsdatei = toml::from_str(&mit_tippfehler).expect("gueltiges TOML");
    assert_eq!(
        Belegung::vom_nutzer(&datei),
        Err(Belegungsfehler::UnbekannteFunktion(
            "termine_richtung_umkeren".to_owned()
        ))
    );

    // Die Regeln an den uebrigen Eintraegen gelten neben dem uebergangenen
    // weiter: ein Konflikt bleibt ein Konflikt.
    let mit_konflikt = keymap_von_vor_dem_rueckzug(&[("sortierung_groesse", "cmd+1")]);
    let datei: belegung::Belegungsdatei = toml::from_str(&mit_konflikt).expect("gueltiges TOML");
    let Err(Belegungsfehler::Konflikt(konflikt)) = Belegung::vom_nutzer(&datei) else {
        panic!("cmd+1 auf zwei Sortierungen ist kein Konflikt mehr");
    };
    assert_eq!(konflikt.andere.kennung, "sortierung_name");
    assert_eq!(konflikt.bewerber.kennung, "sortierung_groesse");
}

// ---------------------------------------------------------------------------
// Die drei Befehle der Quicknote (Schritt 1 des Plans
// `260927-0110_*_plan-f10-oeffnet-quicknote-mit-fluechtigem-puffer.md`)
// ---------------------------------------------------------------------------

/// Die Befehle der Quicknote tragen ihre Bereiche und ihre Kennungen, und die
/// Auslieferung legt F10 und `shift+f10` auf die ersten zwei; Singlestrip und Format
/// kamen am 261031 dazu. Seit dem 261111 tragen Kopieren, Singlestrip und
/// Format `Wirkungsbereich::Notiztext` und das Leeren allein weiter
/// `Wirkungsbereich::Quicknote`.
#[test]
fn die_drei_befehle_der_quicknote_tragen_ihre_bereiche_und_kennungen() {
    let faelle = [
        (
            Kommando::QuicknoteUmschalten,
            "quicknote_umschalten",
            Wirkungsbereich::Ueberall,
        ),
        (
            Kommando::QuicknoteKopieren,
            "quicknote_kopieren",
            Wirkungsbereich::Notiztext,
        ),
        (
            Kommando::QuicknoteLeeren,
            "quicknote_leeren",
            Wirkungsbereich::Quicknote,
        ),
        (
            Kommando::QuicknoteSinglestrip,
            "quicknote_singlestrip",
            Wirkungsbereich::Notiztext,
        ),
        (
            Kommando::QuicknoteFormat,
            "quicknote_format",
            Wirkungsbereich::Notiztext,
        ),
    ];
    for (kommando, kennung, bereich) in faelle {
        assert_eq!(kommando.wirkungsbereich(), bereich, "{kennung}");
        assert_eq!(Kommando::aus_kennung(kennung), Some(kommando));
        assert_eq!(kommando.kennung(), kennung);
    }
    assert_eq!(Wirkungsbereich::Quicknote.seite(), Seite::Editor);
    assert_eq!(Wirkungsbereich::Notiztext.seite(), Seite::Editor);
    assert_eq!(Wirkungsbereich::Notiztext.weiter(), None);

    let belegung = Belegung::auslieferung();
    assert!(matches!(
        belegung.nachschlag(kombi("f10").tastendruck()),
        Nachschlag::Funktion(funktion) if funktion.kennung() == "quicknote_umschalten"
    ));
    assert!(matches!(
        belegung.nachschlag(kombi("shift+f10").tastendruck()),
        Nachschlag::Funktion(funktion) if funktion.kennung() == "quicknote_kopieren"
    ));
    assert!(belegung.konflikte().is_empty());
}

/// Eine Nutzerbelegung von vor der Quicknote laedt ohne Ersetzung, fuehrt die
/// drei Funktionen unbelegt, und F10 trifft darin keine Funktion.
///
/// Der Beleg fuer den Satz in `HowTo.md`, dass F10 bei einer eigenen
/// `keymap.toml` erst nach „Zuweisen" wirkt.
#[test]
fn eine_eigene_belegung_ohne_die_quicknote_laedt_und_fuehrt_sie_unbelegt() {
    let beginn = belegung::AUSLIEFERUNGSTEXT
        .find("[[funktion]]\nid = \"quicknote_umschalten\"\n")
        .expect("der erste Block der Quicknote steht in der Auslieferung");
    let ende = belegung::AUSLIEFERUNGSTEXT
        .find("[[funktion]]\nid = \"belegung_ansehen\"\n")
        .expect("der Block der Belegungsansicht folgt");
    assert!(
        beginn < ende,
        "die Quicknote steht vor der Belegungsansicht"
    );
    let ohne = format!(
        "{}{}",
        &belegung::AUSLIEFERUNGSTEXT[..beginn],
        &belegung::AUSLIEFERUNGSTEXT[ende..]
    );
    assert!(!ohne.contains("id = \"quicknote_"));

    let ordner = Pruefordner::neu("quicknote-ohne");
    let ablage = ablage_mit(&ordner, &ohne);
    let geladen = geladene_belegung(&ablage);
    assert!(
        !geladen.ist_ersetzt(),
        "eine Belegung ohne die Quicknote wurde abgewiesen"
    );
    for kennung in [
        "quicknote_umschalten",
        "quicknote_kopieren",
        "quicknote_leeren",
        "quicknote_singlestrip",
        "quicknote_format",
    ] {
        let funktion = geladen
            .wert
            .funktion(kennung)
            .unwrap_or_else(|| panic!("{kennung} kommt nicht hinzu"));
        assert!(funktion.tasten().is_empty(), "{kennung} kommt belegt an");
    }
    assert!(
        !matches!(
            geladen.wert.nachschlag(kombi("f10").tastendruck()),
            Nachschlag::Funktion(_) | Nachschlag::Geteilt(..)
        ),
        "F10 trifft in einer Belegung ohne die Quicknote eine Funktion"
    );
}

/// C5.1 des Spec
/// `261111-0809-spec-menue-navigation-und-notizordner-mit-minutes.md`: `cmd+m`
/// traegt in der Auslieferung allein `protokoll_anlegen`, und die Funktion
/// traegt allein diese Kombination und ihr Kommando.
///
/// **`Nachschlag::Funktion` und nicht `Geteilt`**, anders als die Proben ueber
/// den Helfer [`getroffene`]: die Zusage ist gerade, dass keine zweite Funktion
/// die Taste teilt.
#[test]
fn cmd_m_traegt_in_der_auslieferung_allein_protokoll_anlegen() {
    let belegung = Belegung::auslieferung();
    let traeger: Vec<&str> = belegung
        .funktionen()
        .iter()
        .filter(|funktion| funktion.tasten().contains(&kombi("cmd+m")))
        .map(|funktion| funktion.kennung())
        .collect();
    assert_eq!(traeger, ["protokoll_anlegen"]);
    assert!(matches!(
        belegung.nachschlag(kombi("cmd+m").tastendruck()),
        Nachschlag::Funktion(funktion) if funktion.kennung() == "protokoll_anlegen"
    ));
    let funktion = belegung
        .funktion("protokoll_anlegen")
        .expect("die Auslieferung fuehrt protokoll_anlegen");
    assert_eq!(funktion.tasten(), [kombi("cmd+m")]);
    assert_eq!(funktion.kommando(), Some(Kommando::ProtokollAnlegen));
    assert_eq!(
        Kommando::ProtokollAnlegen.wirkungsbereich(),
        Kommando::Notizordner.wirkungsbereich(),
        "„Protokoll anlegen“ wirkt nicht ueberall wie F2 (C5.2)"
    );
    assert_eq!(
        Kommando::ProtokollAnlegen.ortsbedarf(),
        Kommando::Notizordner.ortsbedarf(),
        "„Protokoll anlegen“ traegt nicht den Ortsbedarf von F2"
    );
    assert!(belegung.konflikte().is_empty());
}

/// C5.10: eine Nutzerbelegung von vor dem Befehl laedt ohne Ersetzung, fuehrt
/// „Protokoll anlegen“ unbelegt, `cmd+m` trifft darin keine Funktion, und
/// „Zuweisen“ legt den Befehl auf `cmd+m`, ohne die uebrige Belegung zu
/// beruehren.
///
/// Der Beleg fuer den Satz am Eintrag in `resources/default-keymap.toml`, dass
/// `cmd+m` bei einer eigenen `keymap.toml` erst nach „Zuweisen“ wirkt.
#[test]
fn eine_eigene_belegung_ohne_protokoll_anlegen_fuehrt_es_unbelegt_und_nimmt_cmd_m_an() {
    let beginn = belegung::AUSLIEFERUNGSTEXT
        .find("[[funktion]]\nid = \"protokoll_anlegen\"\n")
        .expect("der Block von protokoll_anlegen steht in der Auslieferung");
    let ende = belegung::AUSLIEFERUNGSTEXT
        .find("[[funktion]]\nid = \"ort_waehlen\"\n")
        .expect("der Block von ort_waehlen folgt");
    assert!(beginn < ende, "protokoll_anlegen steht vor ort_waehlen");
    let ohne = format!(
        "{}{}",
        &belegung::AUSLIEFERUNGSTEXT[..beginn],
        &belegung::AUSLIEFERUNGSTEXT[ende..]
    );
    assert!(!ohne.contains("id = \"protokoll_anlegen\""));
    assert!(
        !ohne.contains("\"cmd+m\""),
        "eine zweite Tastenliste der Auslieferung nennt cmd+m"
    );

    let ordner = Pruefordner::neu("protokoll-ohne");
    let ablage = ablage_mit(&ordner, &ohne);
    let geladen = geladene_belegung(&ablage);
    assert!(
        !geladen.ist_ersetzt(),
        "eine Belegung ohne protokoll_anlegen wurde abgewiesen"
    );
    let mut eigene = geladen.wert;
    let funktion = eigene
        .funktion("protokoll_anlegen")
        .expect("protokoll_anlegen kommt nicht hinzu");
    assert!(
        funktion.tasten().is_empty(),
        "protokoll_anlegen kommt belegt an"
    );
    assert_eq!(funktion.kommando(), Some(Kommando::ProtokollAnlegen));
    assert!(
        !matches!(
            eigene.nachschlag(kombi("cmd+m").tastendruck()),
            Nachschlag::Funktion(_) | Nachschlag::Geteilt(..)
        ),
        "cmd+m trifft in einer Belegung ohne protokoll_anlegen eine Funktion"
    );

    // Die uebrige Belegung vor und nach dem Zuweisen: jede andere Funktion
    // traegt, was sie trug.
    let uebrige = |belegung: &Belegung| -> Vec<(String, Vec<Kombination>)> {
        belegung
            .funktionen()
            .iter()
            .filter(|funktion| funktion.kennung() != "protokoll_anlegen")
            .map(|funktion| (funktion.kennung().to_owned(), funktion.tasten().to_vec()))
            .collect()
    };
    let vorher = uebrige(&eigene);
    assert_eq!(eigene.zuweisen("protokoll_anlegen", kombi("cmd+m")), Ok(()));
    assert_eq!(
        uebrige(&eigene),
        vorher,
        "das Zuweisen beruehrt eine andere Funktion"
    );
    assert!(matches!(
        eigene.nachschlag(kombi("cmd+m").tastendruck()),
        Nachschlag::Funktion(funktion) if funktion.kennung() == "protokoll_anlegen"
    ));
    assert!(eigene.konflikte().is_empty());
}

/// C1.2 der Werkseinstellungen: eine Nutzerbelegung von vor dem Befehl laedt
/// ohne Ersetzung und fuehrt „Auf Werkseinstellungen zuruecksetzen…“
/// unbelegt; die Auslieferung fuehrt ihn ebenso ohne Kombination.
#[test]
fn eine_eigene_belegung_ohne_die_werkseinstellungen_laedt_und_fuehrt_sie_unbelegt() {
    let block = "[[funktion]]\nid = \"werkseinstellungen\"\ntasten = []\n";
    assert_eq!(
        belegung::AUSLIEFERUNGSTEXT.matches(block).count(),
        1,
        "der Block der Werkseinstellungen steht nicht genau einmal in der Auslieferung"
    );
    let ohne = belegung::AUSLIEFERUNGSTEXT.replace(block, "");
    assert!(!ohne.contains("id = \"werkseinstellungen\""));

    let ordner = Pruefordner::neu("werkseinstellungen-ohne");
    let ablage = ablage_mit(&ordner, &ohne);
    let geladen = geladene_belegung(&ablage);
    assert!(
        !geladen.ist_ersetzt(),
        "eine Belegung ohne die Werkseinstellungen wurde abgewiesen"
    );
    let funktion = geladen
        .wert
        .funktion("werkseinstellungen")
        .expect("werkseinstellungen kommt nicht hinzu");
    assert!(
        funktion.tasten().is_empty(),
        "werkseinstellungen kommt belegt an"
    );
    assert_eq!(funktion.kommando(), Some(Kommando::Werkseinstellungen));
    assert!(
        Belegung::auslieferung()
            .funktion("werkseinstellungen")
            .expect("die Auslieferung fuehrt werkseinstellungen")
            .tasten()
            .is_empty()
    );
}

// ---------------------------------------------------------------------------
// Die Tastencodes und ihre Herkunft
// ---------------------------------------------------------------------------

#[test]
fn die_gemessenen_drei_sind_gemessen_und_die_dokumentierten_drei_dokumentiert() {
    // Der Kern der Belegkette: F3, F5 und F8 hat das Projekt am 260802-1137
    // selbst gedrueckt (`spikes/fn-tasten/messung-A.txt`, Ereignisse #03 bis
    // #05). F4, F6 und F7 nicht. Ihre Codes stammen allein aus der
    // Carbon-Tabelle, und die Tabelle sagt das ueber sich selbst.
    let gemessen = [("f3", 99u16), ("f5", 96), ("f8", 100)];
    let dokumentiert = [("f4", 118u16), ("f6", 97), ("f7", 98)];

    for (name, code) in gemessen {
        let taste = parser::taste_mit_namen(name).expect("die Tabelle kennt die Taste");
        assert_eq!(taste.code, code);
        assert!(
            taste.herkunft.ist_gemessen(),
            "{name} steht als dokumentiert, ist aber gemessen"
        );
        let Herkunft::Gemessen { beleg, .. } = taste.herkunft else {
            panic!("{name} traegt keinen Beleg");
        };
        assert!(
            beleg.contains("messung-A.txt"),
            "der Beleg von {name} nennt die Messung nicht: {beleg}"
        );
    }

    for (name, code) in dokumentiert {
        let taste = parser::taste_mit_namen(name).expect("die Tabelle kennt die Taste");
        assert_eq!(taste.code, code);
        assert!(
            !taste.herkunft.ist_gemessen(),
            "{name} ist als gemessen gekennzeichnet, gemessen wurde es nie"
        );
    }
}

#[test]
fn genau_die_drei_funktionstasten_der_messung_sind_gemessen() {
    let gemessen: Vec<&str> = parser::TASTEN
        .iter()
        .filter(|taste| taste.herkunft.ist_gemessen())
        .map(|taste| taste.name)
        .collect();

    assert_eq!(gemessen, vec!["f3", "f5", "f8"]);
}

#[test]
fn die_tastencodes_stimmen_mit_der_carbon_tabelle_ueberein() {
    // Die Gegenprobe zur Tabelle: einmal als Zahl. Die Werte stammen aus
    // `kVK_*` in `HIToolbox.framework/Headers/Events.h` des macOS-SDK,
    // nachgesehen am 260803 und fuer die acht Nachtraege am 260804. `objc2`
    // fuehrt die Tastencodes nicht, sonst
    // stuende hier ein Vergleich gegen die Kiste wie in `krk-ui` fuer die acht
    // Modifikatorbits.
    //
    // Ohne diese Probe kann die Pruefung der Belegung nur scheitern, wenn
    // jemand die Tabelle aendert; ob `down` wirklich 125 ist, pruefte dann
    // nichts.
    let erwartet = [
        ("return", 0x24u16),
        ("tab", 0x30),
        ("space", 0x31),
        ("delete", 0x33),
        ("esc", 0x35),
        ("home", 0x73),
        ("pageup", 0x74),
        ("end", 0x77),
        ("pagedown", 0x79),
        ("down", 0x7D),
        ("up", 0x7E),
        ("left", 0x7B),
        ("right", 0x7C),
        ("f1", 0x7A),
        ("f2", 0x78),
        ("f3", 0x63),
        ("f4", 0x76),
        ("f5", 0x60),
        ("f6", 0x61),
        ("f7", 0x62),
        ("f8", 0x64),
        ("f9", 0x65),
        ("f10", 0x6D),
        ("f11", 0x67),
        ("f12", 0x6F),
        ("a", 0x00),
        ("k", 0x28),
        ("y", 0x10),
        ("1", 0x12),
        ("0", 0x1D),
    ];
    for (name, code) in erwartet {
        assert_eq!(parser::code_von(name), Some(code), "der Code von {name}");
    }
}

// ---------------------------------------------------------------------------
// Der Nachschlag
// ---------------------------------------------------------------------------

#[test]
fn tastencode_99_trifft_dieselbe_funktion_mit_und_ohne_function() {
    // C3 verlangt, dass fn keine Zusatztaste ist. Der Nachschlag darf die
    // beiden Faelle nicht unterscheiden, gleich welches Ereignis ein nacktes F3
    // erzeugt.
    let belegung = Belegung::auslieferung();
    let mit_function = Tastendruck::aus_ereignis(99, None, roh::FUNKTION);
    let ohne_function = Tastendruck::aus_ereignis(99, None, 0);

    let Nachschlag::Funktion(mit) = belegung.nachschlag(mit_function) else {
        panic!("F3 mit gesetztem function trifft keine Funktion");
    };
    let Nachschlag::Funktion(ohne) = belegung.nachschlag(ohne_function) else {
        panic!("F3 ohne gesetztes function trifft keine Funktion");
    };

    assert_eq!(mit.kennung(), ohne.kennung());
    assert_eq!(mit.kennung(), "vorschau_umschalten");
}

/// Eine Funktion mit mehreren ausgelieferten Wegen ist ueber jeden davon
/// erreichbar und bleibt eine Zeile der Belegungsansicht (C3).
///
/// **Ebenfalls ohne hingeschriebene Kombination.** Die Vorgaengerin fuehrte
/// sechs Zeilen aus Funktionstaste, Cmd-Kuerzel und Kennung. Das ist dieselbe
/// Bauart, an der `jedes_gebaute_kommando_haengt_an_seiner_ausgelieferten_taste`
/// dreimal zerbrochen ist, nur eine Tabelle weiter: wer `shift+cmd+k` vom
/// Kopieren wegnimmt, macht sie rot, ohne dass die Zusage verletzt waere.
///
/// Welche Funktionen mehrere Wege tragen, sagt `resources/default-keymap.toml`;
/// die Pruefung sucht sie dort und misst an allen, die sie findet. Eine Zahl
/// steht deshalb auch hier nicht: die Datei waechst mit jeder Runde, und die
/// spaeteren Runden geben Funktionen mehrere Wege, zu denen es noch kein
/// Kommando gibt. Genau die deckt die Pruefung ab, die
/// `jedes_gebaute_kommando_haengt_an_seiner_ausgelieferten_taste` nicht sieht.
#[test]
fn beide_ausgelieferten_wege_treffen_dieselbe_funktion() {
    let belegung = Belegung::auslieferung();

    let mut geprueft = 0usize;
    for funktion in belegung.funktionen() {
        // Was das Hauptmenue zustellt, kommt im Nachschlag nicht vor; der
        // Modulkopf von `tasten::belegung` schreibt aus, warum.
        if funktion.gehalten_von().is_some() || funktion.tasten().len() < 2 {
            continue;
        }
        geprueft += 1;
        for kombination in funktion.tasten() {
            let getroffen = getroffene(belegung.nachschlag(kombination.tastendruck()));
            assert!(
                !getroffen.is_empty(),
                "{kombination} trifft keine Funktion, obwohl {} sie traegt",
                funktion.kennung()
            );
            assert!(
                getroffen
                    .iter()
                    .any(|getroffen| getroffen.kennung() == funktion.kennung()),
                "{kombination} steht bei {} und trifft eine andere Funktion",
                funktion.kennung()
            );
        }
    }

    // Ohne diese Zeile bestuende die Pruefung auch dann, wenn die
    // Auslieferungsbelegung jeder Funktion nur noch einen Weg gaebe und es
    // nichts mehr zu messen gaebe.
    assert!(
        geprueft > 0,
        "keine Funktion der Auslieferungsbelegung traegt mehr als eine Kombination"
    );
}

#[test]
fn ein_unbelegter_buchstabe_ohne_zusatztaste_faellt_auf_das_tippen() {
    // C2 der Runde 1 liess die Auswahl auf den ersten Eintrag mit diesem
    // Anfangsbuchstaben springen; seit der Runde 10 verkuerzt derselbe
    // Tastendruck die Liste. Beide Male gilt dieselbe Voraussetzung, und die
    // prueft diese Probe: kein Buchstabe der Auslieferungsbelegung ist ohne
    // Zusatztaste belegt.
    let belegung = Belegung::auslieferung();
    for buchstabe in 'a'..='z' {
        let Some(code) = parser::code_von(&buchstabe.to_string()) else {
            panic!("die Tabelle kennt {buchstabe} nicht");
        };
        let druck = Tastendruck::neu(code, ModMaske::LEER);
        assert_eq!(
            belegung.nachschlag(druck),
            Nachschlag::Tippen,
            "{buchstabe} faellt nicht auf das Tippen durch"
        );
    }
}

/// Eine unbelegte Kombination mit **Befehlstaste** endet nicht im Tippen.
///
/// **Die Zusage hat sich am 260816 verschoben, und die Probe mit ihr.** Bis
/// dahin galt sie fuer jede der fuenfzehn Masken: eine Zusatztaste, gleich
/// welche, hielt den Tastendruck vom Tippen fern. Der Nutzerentscheid vom
/// 260816-1105 teilt die vier Zusatztasten in Schreibtasten (`shift`, `opt`)
/// und Befehlstasten (`cmd`, `ctrl`); die Zusage gilt seither fuer die
/// Masken, die eine Befehlstaste halten, und nur fuer sie. Die anderen prueft
/// `eine_unbelegte_kombination_aus_schreibtasten_faellt_auf_das_tippen`
/// darunter — dieselbe Schleife, die andere Haelfte, damit keine der fuenfzehn
/// Masken ungeprueft bleibt.
///
/// **Ohne festes Beispiel, und das ist der Punkt.** Die Vorgaengerin nannte
/// `cmd+q`. Der Nachtrag des Eintrags `beenden` am 260805-0820 belegte die
/// Kombination und machte die Pruefung rot, obwohl an der Zusage nichts kaputt
/// war (`issues/260805-0820_*_die-belegungspruefung-nimmt-cmd-q-als-beispiel-fuer-eine-unbelegte-kombination.md`).
/// Ein anderes Beispiel verschoebe den Fehlschlag nur: anders als bei einem
/// Tastennamen, den die Tabelle nie aufnehmen darf, kann jede Kombination
/// eines Tages belegt werden. Die Pruefung sucht deshalb selbst, welche
/// Kombinationen die Auslieferungsbelegung frei laesst, und prueft die Zusage
/// an allen. Ein Nachtrag in `resources/default-keymap.toml` nimmt ihr damit
/// einen Fall und laesst die uebrigen stehen.
#[test]
fn keine_unbelegte_kombination_mit_befehlstaste_faellt_auf_das_tippen() {
    let belegung = Belegung::auslieferung();
    let vergeben = vergebene_tastendruecke(&belegung);

    let mut geprueft = 0usize;
    for taste in parser::TASTEN {
        for maske in masken_mit_zusatztaste() {
            if !haelt_befehlstaste(maske) {
                continue;
            }
            let kombination = Kombination::neu(taste, maske);
            if vergeben.contains(&kombination.tastendruck()) {
                continue;
            }
            assert_eq!(
                belegung.nachschlag(kombination.tastendruck()),
                Nachschlag::Unbelegt,
                "{kombination} faellt auf das Tippen durch"
            );
            geprueft += 1;
        }
    }

    // Ohne diese Zeile bestuende die Pruefung auch dann, wenn die
    // Auslieferungsbelegung eines Tages jede Kombination mit Befehlstaste
    // vergibt und es nichts mehr zu pruefen gibt.
    assert!(
        geprueft > 0,
        "die Auslieferungsbelegung laesst keine Kombination mit Befehlstaste frei"
    );
}

/// Die Gegenprobe: eine unbelegte Kombination aus **Schreibtasten** tippt.
///
/// Das ist die Zusage des Nutzerentscheids vom 260816-1105, an allen drei
/// Masken ohne Befehlstaste — `shift`, `opt` und `opt+shift` — und an jeder
/// Taste, die die Auslieferungsbelegung dort frei laesst. Der gemeldete Fall
/// ist `shift` und der Bindestrich, also `_`; die Probe nennt ihn nicht
/// eigens, weil sie den ganzen Bereich abdeckt, aus dem er stammt, und weil
/// welche Taste den Unterstrich traegt eine Frage der Tastaturbelegung des
/// Geraets ist und nicht des Kerns.
///
/// **Der Kern entscheidet ueber den Tastendruck und nicht ueber das Zeichen.**
/// Dass aus `Nachschlag::Tippen` auch wirklich ein Zeichen im Filtertext wird,
/// haengt an `krk_core::verzeichnis::filter::traegt_ein_dateiname` und an der
/// Senke in `krk-ui`; diese Probe reicht bis an die Grenze des Kerns und
/// keinen Schritt weiter.
#[test]
fn eine_unbelegte_kombination_aus_schreibtasten_faellt_auf_das_tippen() {
    let belegung = Belegung::auslieferung();
    let vergeben = vergebene_tastendruecke(&belegung);

    let mut geprueft = 0usize;
    for taste in parser::TASTEN {
        for maske in masken_mit_zusatztaste() {
            if haelt_befehlstaste(maske) {
                continue;
            }
            let kombination = Kombination::neu(taste, maske);
            if vergeben.contains(&kombination.tastendruck()) {
                continue;
            }
            assert_eq!(
                belegung.nachschlag(kombination.tastendruck()),
                Nachschlag::Tippen,
                "{kombination} faellt nicht auf das Tippen durch"
            );
            geprueft += 1;
        }
    }

    assert!(
        geprueft > 0,
        "die Auslieferungsbelegung laesst keine Kombination aus Schreibtasten frei"
    );
}

/// Die vier Zusatztasten, jede einzeln, an einer Taste, die keine Funktion
/// traegt.
///
/// Die Abnahme des Nutzerentscheids vom 260816-1105 in ihrer knappsten Form:
/// `shift` und `opt` tippen, `cmd` und `ctrl` nicht. Die beiden Schleifen
/// darueber pruefen dieselbe Regel breiter; diese Probe steht daneben, weil
/// eine Schleife ueber alle freien Kombinationen ihre Zusage nicht mehr
/// benennt, sobald sie fehlschlaegt — hier steht in der Meldung, welche der
/// vier Zusatztasten sich falsch verhaelt.
///
/// **Die Taste sucht die Probe sich selbst.** Ein fest genanntes `f5` waere
/// dieselbe Falle, in die `cmd+q` am 260805-0820 gelaufen ist.
#[test]
fn die_vier_zusatztasten_trennen_schreiben_und_befehlen() {
    let belegung = Belegung::auslieferung();
    let vergeben = vergebene_tastendruecke(&belegung);

    for (maske, name) in ModMaske::BENANNT {
        let Some(taste) = parser::TASTEN
            .into_iter()
            .find(|taste| !vergeben.contains(&Kombination::neu(*taste, maske).tastendruck()))
        else {
            panic!("die Auslieferungsbelegung laesst mit {name} keine Taste frei");
        };
        let kombination = Kombination::neu(taste, maske);
        let erwartet = if haelt_befehlstaste(maske) {
            Nachschlag::Unbelegt
        } else {
            Nachschlag::Tippen
        };
        assert_eq!(
            belegung.nachschlag(kombination.tastendruck()),
            erwartet,
            "{name} ist als Zusatztaste falsch eingeordnet ({kombination})"
        );
    }
}

/// Jede belegte Kombination wird weiterhin als Funktion gefunden.
///
/// **Die Zusage, an der die ganze Aenderung vom 260816 haengt.** Die neue
/// Unterscheidung steht hinter der Belegungssuche und kann deshalb keinem
/// Kuerzel etwas wegnehmen; das misst diese Probe an **jeder** Kombination,
/// die die Auslieferungsbelegung vergibt.
///
/// **Der Unterschied zu `beide_ausgelieferten_wege_treffen_dieselbe_funktion`
/// ist das Wort „jeder", und er ist genau der Fall, in dem ein Rueckschritt
/// sich verstecken wuerde.** Jene Probe fragt nach C3 und ueberspringt deshalb
/// jede Funktion mit nur einem Weg; die allermeisten Kombinationen der
/// Auslieferungsbelegung sind aber genau das. Ein Fehler, der eine einzelne
/// belegte Taste ins Tippen fallen liesse, bliebe dort unsichtbar.
///
/// Zugestellte Funktionen bleiben aussen vor: sie kommen im Nachschlag
/// ueberhaupt nicht vor, und warum, steht im Modulkopf von
/// `krk_core::tasten::belegung`.
#[test]
fn jede_belegte_kombination_wird_weiterhin_als_funktion_gefunden() {
    let belegung = Belegung::auslieferung();

    let mut geprueft = 0usize;
    for funktion in belegung.funktionen() {
        if funktion.gehalten_von().is_some() {
            continue;
        }
        for kombination in funktion.tasten() {
            let getroffen = getroffene(belegung.nachschlag(kombination.tastendruck()));
            assert!(
                !getroffen.is_empty(),
                "{kombination} von {} faellt nicht mehr auf eine Funktion",
                funktion.kennung()
            );
            assert!(
                getroffen
                    .iter()
                    .any(|getroffen| getroffen.kennung() == funktion.kennung()),
                "{kombination} trifft eine andere Funktion"
            );
            geprueft += 1;
        }
    }

    assert!(
        geprueft > 0,
        "die Auslieferungsbelegung vergibt keine einzige Kombination"
    );
}

/// Ob diese Maske eine der beiden Befehlstasten haelt.
///
/// Die Probenseite der Regel aus `Belegung::nachschlag`. Sie steht hier
/// bewusst **zweitgeschrieben** und ruft nicht in den Kern hinein: eine Probe,
/// die ihre Erwartung aus derselben Zeile bezieht wie der Prueffling, bestaende
/// jede Aenderung dieser Zeile.
fn haelt_befehlstaste(maske: ModMaske) -> bool {
    maske.enthaelt(ModMaske::BEFEHL) || maske.enthaelt(ModMaske::STEUERUNG)
}

/// Jeder Tastendruck, den die Auslieferungsbelegung vergibt.
fn vergebene_tastendruecke(belegung: &Belegung) -> Vec<Tastendruck> {
    belegung
        .funktionen()
        .iter()
        .flat_map(|funktion| funktion.tasten())
        .map(|kombination| kombination.tastendruck())
        .collect()
}

/// Die fuenfzehn nicht leeren Masken ueber den vier Zusatztasten.
///
/// Gerechnet aus [`ModMaske::BENANNT`] und nicht hingeschrieben: kaeme eine
/// fuenfte Zusatztaste dazu, waere eine Liste von Hand still unvollstaendig.
fn masken_mit_zusatztaste() -> Vec<ModMaske> {
    let bits: Vec<ModMaske> = ModMaske::BENANNT.iter().map(|(bit, _)| *bit).collect();
    (1..(1u32 << bits.len()))
        .map(|muster| {
            bits.iter()
                .enumerate()
                .filter(|(stelle, _)| muster & (1 << stelle) != 0)
                .fold(ModMaske::LEER, |maske, (_, bit)| maske | *bit)
        })
        .collect()
}

/// Jedes gebaute Kommando ist ueber die Taste erreichbar, die die
/// Auslieferungsbelegung ihm gibt.
///
/// **Ohne hingeschriebene Kombination, und das ist der Punkt.** Die
/// Vorgaengerin fuehrte fuenf Paare aus Kombination und Kommando, und die Zeile
/// des Oeffnens hat in zwei Tagen dreimal gewechselt: `return`, dann
/// `cmd+right`, dann `right`. Jede Umbelegung machte die Pruefung rot, ohne
/// dass an ihrer Zusage etwas kaputt war
/// (`issues/260804-1214_*_die-belegungspruefung-bindet-return-noch-an-das-oeffnen.md`,
/// `issues/260805-1356_*_die-belegungspruefung-bindet-cmd-right-noch-an-das-oeffnen.md`).
///
/// Die Zusage braucht die Kombination gar nicht zu kennen. Sie lautet: **es
/// gibt eine, und der Nachschlag darauf trifft dieses Kommando.** Welche es
/// ist, sagt `resources/default-keymap.toml`, und das ist die einzige Stelle,
/// die es sagen darf; eine Wiederholung hier waere eine zweite Wahrheit
/// darueber, welche Taste was ausloest. Die Pruefung liest ihre Paare deshalb
/// aus [`Kommando::KENNUNGEN`] und der Belegung und ueberlebt damit jede
/// Umbelegung, die die Auslieferungsbelegung schluessig laesst.
///
/// Gemessen wird an allen gebauten Kommandos und an jeder ihrer
/// Kombinationen, nicht an fuenfen: das ist mehr Zusage als vorher, nicht
/// weniger, und sie waechst mit [`Kommando`] mit.
#[test]
fn jedes_gebaute_kommando_haengt_an_seiner_ausgelieferten_taste() {
    let belegung = Belegung::auslieferung();

    for (kommando, kennung) in Kommando::KENNUNGEN {
        let Some(funktion) = belegung.funktion(kennung) else {
            panic!("die Auslieferungsbelegung kennt die Funktion {kennung} nicht");
        };
        // Die Ausnahme aus [`OHNE_KOMBINATION_AB_WERK`]: ein gebautes Kommando
        // ohne ausgelieferte Kombination ist ab dem 260812 moeglich, und dann
        // gibt es nichts nachzuschlagen. Die Zusage darunter bleibt fuer jede
        // Kombination, die eine solche Funktion spaeter doch traegt.
        assert!(
            !funktion.tasten().is_empty() || OHNE_KOMBINATION_AB_WERK.contains(&kennung),
            "{kommando:?} ist gebaut, und {kennung} traegt ab Werk keine Kombination"
        );
        for kombination in funktion.tasten() {
            let getroffen = getroffene(belegung.nachschlag(kombination.tastendruck()));
            assert!(
                !getroffen.is_empty(),
                "{kombination} trifft keine Funktion, obwohl {kennung} sie traegt"
            );
            assert!(
                getroffen
                    .iter()
                    .any(|getroffen| getroffen.kommando() == Some(kommando)),
                "{kombination} steht bei {kennung} und fuehrt zu {:?}",
                getroffen
                    .iter()
                    .map(|getroffen| getroffen.kennung())
                    .collect::<Vec<_>>()
            );
        }
    }
}

#[test]
fn eine_gehaltene_zusatztaste_nimmt_der_taste_ihr_kommando() {
    // Umschalt+Pfeil ab gehoert spaeter der Bereichsauswahl aus C2 und darf
    // nicht wie ein nacktes Pfeil ab wirken.
    let belegung = Belegung::auslieferung();
    let Some(code) = parser::code_von("down") else {
        panic!("die Tabelle kennt \"down\" nicht");
    };
    for (zusatz, name) in ModMaske::BENANNT {
        let nachschlag = belegung.nachschlag(Tastendruck::neu(code, zusatz));
        if let Nachschlag::Funktion(funktion) = nachschlag {
            assert_ne!(
                funktion.kommando(),
                Some(Kommando::AuswahlRunter),
                "{name}+down wirkt wie ein nacktes down"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Die y-Kuerzel auf einer deutschen Tastatur
// ---------------------------------------------------------------------------

/// Ein Tastendruck auf einer deutschen Tastatur, nachgestellt: die Aufschrift
/// entscheidet und nicht die Stelle.
///
/// **Die Sache, um die es geht.** Ein virtueller Tastencode benennt eine
/// **Stelle**. Die Stelle `kVK_ANSI_Y` traegt den Code 16, und auf einer
/// deutschen Tastatur steht dort ein **Z**; auf `kVK_ANSI_Z` mit dem Code 6
/// steht ein **Y**. Solange der Ereignisabgriff auch Buchstaben ueber die
/// Stelle nachschlug, lag `cmd+y` unter der Aufschrift Z, und `cmd+z` aus dem
/// Hauptmenue, das ueber das Zeichen anschlaegt, stiess mit ihm auf einer
/// Taste zusammen (`issues/
/// 260809-1642_*_auf-einer-deutschen-tastatur-schluckt-cmd-y-das-rueckgaengig-des-editors.md`).
///
/// Seit S2 gehen Buchstaben und Ziffern ueber das gemeldete Zeichen. Die Probe
/// stellt beide Tastendruecke nach, wie der Abgriff sie meldet, und misst, was
/// die Belegung antwortet:
///
/// | Der Nutzer drueckt | Code | Zeichen | Erwartet |
/// |---|---|---|---|
/// | Taste mit der Aufschrift **Y** | 6 | `y` | `vorschau_umschalten` |
/// | Taste mit der Aufschrift **Z** | 16 | `z` | nichts, das der Abgriff zustellt |
///
/// Die zweite Zeile ist die Gegenprobe zur ersten: sie zeigt, dass nicht etwa
/// beide Tasten dieselbe Funktion treffen. Was auf ihr liegt, naemlich `cmd+z`
/// als Rueckgaengig, haelt das Hauptmenue; der Nachschlag sieht eine zugestellte
/// Funktion nie, und das Ereignis laeuft an das Menue weiter.
///
/// Der Vorgaengerdefekt ist
/// `shared/issues/260807-2112_*_cmd-y-und-shift-cmd-y-loesen-nichts-aus-f3-schon.md`,
/// der Vorgaenger derselben Sache
/// `circles/260802-0842-krk-mac-dateimanager-editor-git/issues/260803-2317_*_cmd-y-liegt-auf-einer-deutschen-tastatur-unter-der-taste-z.md`,
/// und die Entscheidung
/// `circles/260807-2116-eingebauter-editor-mit-textmarken/decisions/260808-0140_*_die-y-tasten-liegen-auf-einer-deutschen-tastatur-unter-anderen-buchstaben.md`.
///
/// **Die Kombination steht hier ausnahmsweise hingeschrieben.** Die uebrigen
/// Pruefungen dieser Datei suchen ihre Kombinationen in der Belegung, damit eine
/// Umbelegung sie nicht umwirft. Hier ist es umgekehrt: die Zusage handelt von
/// genau dieser Kombination und von den beiden Stellen, auf denen sie je nach
/// Tastatur liegt.
#[test]
fn auf_einer_deutschen_tastatur_findet_die_aufschrift_y_die_vorschau() {
    let belegung = Belegung::auslieferung();

    let Some(y) = parser::taste_mit_namen("y") else {
        panic!("die Tabelle kennt die Taste \"y\" nicht");
    };
    let Some(z) = parser::taste_mit_namen("z") else {
        panic!("die Tabelle kennt die Taste \"z\" nicht");
    };
    assert_eq!((y.code, y.herkunft.kvk()), (16, "kVK_ANSI_Y"));
    assert_eq!((z.code, z.herkunft.kvk()), (6, "kVK_ANSI_Z"));

    // Die Taste mit der Aufschrift Y: sie liegt auf der Stelle kVK_ANSI_Z und
    // meldet ein `y`.
    let aufschrift_y = Tastendruck::aus_ereignis(z.code, Some('y'), roh::BEFEHL);
    let Nachschlag::Funktion(getroffen) = belegung.nachschlag(aufschrift_y) else {
        panic!("die Taste mit der Aufschrift Y trifft keine Funktion");
    };
    assert_eq!(getroffen.kennung(), "vorschau_umschalten");

    // Dieselbe Taste mit Umschalt: der Fokusbefehl, der keinen zweiten Weg hat.
    let aufschrift_y_mit_umschalt =
        Tastendruck::aus_ereignis(z.code, Some('y'), roh::BEFEHL | roh::UMSCHALT);
    let Nachschlag::Funktion(getroffen) = belegung.nachschlag(aufschrift_y_mit_umschalt) else {
        panic!("die Taste mit der Aufschrift Y trifft mit Umschalt keine Funktion");
    };
    assert_eq!(getroffen.kennung(), "fokus_vorschau");

    // Die Gegenprobe: die Taste mit der Aufschrift Z liegt auf der Stelle
    // kVK_ANSI_Y und meldet ein `z`. Der Abgriff findet dort nichts, und das
    // Ereignis laeuft an das Hauptmenue, das Cmd+Z als Rueckgaengig fuehrt.
    for maske in [roh::BEFEHL, roh::BEFEHL | roh::UMSCHALT] {
        let aufschrift_z = Tastendruck::aus_ereignis(y.code, Some('z'), maske);
        assert_eq!(
            belegung.nachschlag(aufschrift_z),
            Nachschlag::Unbelegt,
            "die Taste mit der Aufschrift Z trifft eine Funktion des Abgriffs"
        );
    }
}

/// Die Funktionstasten bleiben an ihrer Stelle, gleich welches Zeichen das
/// Ereignis traegt.
///
/// Die andere Haelfte des Zuschnitts, und die, an der C3 der Runde 1 haengt:
/// F3 liefert denselben Tastencode auf jeder Tastaturbelegung und auch mit
/// gehaltener fn-Taste. Das Zeichen, das AppKit einer Funktionstaste beilegt,
/// liegt im privaten Bereich von Unicode und taugt als Kennung nicht; der
/// Nachschlag faellt deshalb auf die Stelle zurueck.
#[test]
fn eine_funktionstaste_wird_weiter_ueber_ihren_code_gefunden() {
    let belegung = Belegung::auslieferung();
    let Some(f3) = parser::taste_mit_namen("f3") else {
        panic!("die Tabelle kennt die Taste \"f3\" nicht");
    };

    // Drei Formen desselben Drucks: ohne Zeichen, mit dem Zeichen, das AppKit
    // einer F3 beilegt (`NSF3FunctionKey`), und mit gesetztem function-Bit.
    for (gemeldet, flaggen) in [
        (None, 0),
        (Some('\u{F706}'), 0),
        (Some('\u{F706}'), roh::FUNKTION),
    ] {
        let druck = Tastendruck::aus_ereignis(f3.code, gemeldet, flaggen);
        assert_eq!(
            druck.kennung(),
            krk_core::tasten::Tastenkennung::Code(f3.code),
            "F3 wird nicht mehr ueber ihre Stelle nachgeschlagen"
        );
        let Nachschlag::Funktion(getroffen) = belegung.nachschlag(druck) else {
            panic!("F3 trifft keine Funktion");
        };
        assert_eq!(getroffen.kennung(), "vorschau_umschalten");
    }
}

/// Jede Kombination der Auslieferungsbelegung wird ueber die Art
/// nachgeschlagen, die zu ihrer Taste gehoert.
///
/// Die Zusage in einem Satz: **jede Taste, der `zeichen_des_namens` ein
/// Zeichen zuordnet, ueber dieses Zeichen, alles uebrige ueber den Code**,
/// und zwar fuer jede der ausgelieferten Kombinationen und nicht fuer eine
/// Handvoll Beispiele. Welche Namen ein Zeichen tragen, sagt allein
/// `krk_core::tasten::parser::zeichen_des_namens` (Buchstaben, Ziffern,
/// `plus`, `minus`); die Probe wiederholt die Regel nicht, sondern haelt
/// die Kennung jeder Taste gegen dieselbe Funktion. Die Probe zaehlt
/// beide Sorten mit und besteht nur, wenn beide vorkommen; sonst bestuende sie
/// auch dann, wenn eine der beiden Nachschlagarten aus der
/// Auslieferungsbelegung verschwaende.
#[test]
fn jede_ausgelieferte_kombination_traegt_die_kennung_ihrer_tastensorte() {
    use krk_core::tasten::Tastenkennung;
    use krk_core::tasten::parser::zeichen_des_namens;

    let belegung = Belegung::auslieferung();
    let (mut ueber_zeichen, mut ueber_code) = (0usize, 0usize);

    for funktion in belegung.funktionen() {
        for kombination in funktion.tasten() {
            let taste = kombination.taste();
            match taste.kennung() {
                Tastenkennung::Zeichen(zeichen) => {
                    assert_eq!(
                        zeichen_des_namens(taste.name),
                        Some(zeichen),
                        "{kombination} bei {} geht ueber ein Zeichen, das nicht das \
                         Zeichen ihres Namens ist",
                        funktion.kennung()
                    );
                    ueber_zeichen += 1;
                }
                Tastenkennung::Code(code) => {
                    assert_eq!(
                        zeichen_des_namens(taste.name),
                        None,
                        "{kombination} bei {} traegt ein Zeichen und geht trotzdem ueber \
                         die Stelle",
                        funktion.kennung()
                    );
                    assert_eq!(code, taste.code);
                    ueber_code += 1;
                }
            }
        }
    }

    assert!(
        ueber_zeichen > 0 && ueber_code > 0,
        "die Auslieferungsbelegung kennt nur noch eine der beiden Nachschlagarten \
         ({ueber_zeichen} ueber das Zeichen, {ueber_code} ueber die Stelle)"
    );
}

// ---------------------------------------------------------------------------
// Zuweisen, Konflikt und Zuruecksetzen
// ---------------------------------------------------------------------------

#[test]
fn eine_bereits_vergebene_kombination_liefert_einen_konflikt_mit_dem_namen_der_anderen_funktion() {
    let mut belegung = Belegung::auslieferung();
    // Eine Kombination, die dem Kopieren gehoert; welche, sagt die
    // Auslieferungsbelegung.
    let kombination = ausgeliefert("kopieren");
    let name = belegung.funktion("kopieren").unwrap().name().to_owned();

    let ergebnis = belegung.zuweisen("verschieben", kombination);

    let Err(Zuweisungsfehler::Konflikt(konflikt)) = ergebnis else {
        panic!("die doppelte Zuweisung lieferte keinen Konflikt: {ergebnis:?}");
    };
    assert_eq!(konflikt.kombination, kombination);
    assert_eq!(konflikt.andere.kennung, "kopieren");
    assert_eq!(konflikt.andere.name, name);
    assert_eq!(konflikt.bewerber.kennung, "verschieben");
    assert!(
        konflikt.to_string().contains(&name),
        "die Meldung nennt die andere Funktion nicht: {konflikt}"
    );
    // Die Belegung bleibt unveraendert; nichts wird stillschweigend
    // ueberschrieben.
    assert_eq!(belegung, Belegung::auslieferung());
}

#[test]
fn eine_zweite_kombination_an_derselben_funktion_ist_kein_konflikt() {
    let mut belegung = Belegung::auslieferung();
    let neue = frei();

    assert_eq!(belegung.zuweisen("kopieren", neue), Ok(()));

    let Nachschlag::Funktion(funktion) = belegung.nachschlag(neue.tastendruck()) else {
        panic!("die neue Kombination trifft keine Funktion");
    };
    assert_eq!(funktion.kennung(), "kopieren");
    // Die ausgelieferten Wege bleiben daneben stehen. Wie viele es sind, sagt
    // die Auslieferungsbelegung und nicht eine Zahl an dieser Stelle.
    let ab_werk = Belegung::auslieferung();
    let Some(vorher) = ab_werk.funktion("kopieren") else {
        panic!("die Funktion kopieren fehlt in der Auslieferungsbelegung");
    };
    for weg in vorher.tasten() {
        assert!(
            funktion.tasten().contains(weg),
            "{weg} ist beim Zuweisen von {neue} verlorengegangen"
        );
    }
    assert_eq!(
        funktion.tasten().len(),
        vorher.tasten().len() + 1,
        "die neue Kombination kam nicht als einzige hinzu"
    );
    assert!(belegung.konflikte().is_empty());
}

#[test]
fn dieselbe_kombination_zweimal_an_dieselbe_funktion_aendert_nichts() {
    let mut belegung = Belegung::auslieferung();
    let schon_da = ausgeliefert("kopieren");

    assert_eq!(belegung.zuweisen("kopieren", schon_da), Ok(()));

    assert_eq!(belegung, Belegung::auslieferung());
}

#[test]
fn eine_unbekannte_funktion_laesst_sich_nicht_belegen() {
    let mut belegung = Belegung::auslieferung();

    assert_eq!(
        belegung.zuweisen("gibtsnicht", kombi("ctrl+j")),
        Err(Zuweisungsfehler::UnbekannteFunktion(
            "gibtsnicht".to_owned()
        ))
    );
}

#[test]
fn zuruecksetzen_stellt_die_eingebettete_tabelle_wieder_her() {
    let mut belegung = Belegung::auslieferung();
    let neue = frei();
    let ab_werk = ausgeliefert("kopieren");
    assert_eq!(belegung.zuweisen("kopieren", neue), Ok(()));
    assert_ne!(belegung, Belegung::auslieferung());

    belegung.zuruecksetzen();

    assert_eq!(belegung, Belegung::auslieferung());
    let Nachschlag::Funktion(funktion) = belegung.nachschlag(ab_werk.tastendruck()) else {
        panic!("{ab_werk} trifft nach dem Zuruecksetzen keine Funktion");
    };
    assert_eq!(funktion.kennung(), "kopieren");
    assert!(matches!(
        belegung.nachschlag(neue.tastendruck()),
        Nachschlag::Unbelegt
    ));
}

// ---------------------------------------------------------------------------
// Die Nutzerbelegung
// ---------------------------------------------------------------------------

#[test]
fn eine_fehlende_keymap_liefert_die_auslieferungsbelegung_ohne_meldung() {
    let ordner = Pruefordner::neu("fehlend");
    let ablage =
        Ablage::oeffnen(Ablageort::an(ordner.pfad())).expect("die Ablage laesst sich oeffnen");

    let geladen = geladene_belegung(&ablage);

    assert_eq!(geladen.wert, Belegung::auslieferung());
    assert!(
        !geladen.ist_ersetzt(),
        "der erste Start ist keine Meldung wert"
    );
}

#[test]
fn die_nutzerdatei_ersetzt_die_auslieferungsbelegung_und_ergaenzt_sie_nicht() {
    let ordner = Pruefordner::neu("ersetzen");
    let ablage = ablage_mit(
        &ordner,
        r#"
[[funktion]]
id = "kopieren"
name = "In das andere Fenster kopieren"
tasten = ["ctrl+c"]
"#,
    );

    let geladen = geladene_belegung(&ablage);
    assert!(!geladen.ist_ersetzt(), "die Datei ist gueltig");
    let belegung = geladen.wert;

    // Der neue Weg gilt.
    let Nachschlag::Funktion(funktion) = belegung.nachschlag(kombi("ctrl+c").tastendruck()) else {
        panic!("ctrl+c trifft keine Funktion");
    };
    assert_eq!(funktion.kennung(), "kopieren");
    // Die ausgelieferten Wege derselben Funktion sind fort: ersetzt, nicht
    // ergaenzt. Welche das sind, sagt die Auslieferungsbelegung; die Datei oben
    // gibt dem Kopieren einen Weg, den sie ab Werk nicht hat.
    for weg in Belegung::auslieferung()
        .funktion("kopieren")
        .unwrap()
        .tasten()
    {
        assert!(
            matches!(
                belegung.nachschlag(weg.tastendruck()),
                Nachschlag::Unbelegt | Nachschlag::Tippen
            ),
            "{weg} wirkt noch, obwohl die Nutzerdatei die Belegung ersetzt"
        );
    }
    // Und die Funktionen, die die Datei nicht nennt, stehen unbelegt da, damit
    // die Belegungsansicht sie weiter auffuehrt. Gemessen wird das am
    // Wortschatz der Auslieferungsbelegung und nicht an einer hier
    // aufgeschriebenen Zahl: die Belegungsdatei waechst mit jeder Runde, und
    // eine Zahl an dieser Stelle bindet die Pruefung an ihre Groesse statt an
    // ihre Zusage.
    let ab_werk = Belegung::auslieferung();
    assert_eq!(
        kennungen(&belegung),
        kennungen(&ab_werk),
        "die geladene Belegung fuehrt einen anderen Wortschatz als die Auslieferungsbelegung"
    );

    // Und das ist die Zusage des Namens: belegt ist allein, was die Nutzerdatei
    // nennt. Eine Datei mit einem Eintrag ergibt eine Funktion mit Tasten, nicht
    // diese eine und die ausgelieferten dazu.
    let belegt: Vec<&str> = belegung
        .funktionen()
        .iter()
        .filter(|funktion| !funktion.tasten().is_empty())
        .map(|funktion| funktion.kennung())
        .collect();
    assert_eq!(
        belegt,
        ["kopieren"],
        "die Nutzerdatei nennt eine Funktion, belegt sind aber mehrere"
    );
}

/// Eine vollstaendige eigene Belegung, die die Kennung `notizzettel` fuehrt,
/// laedt ohne Ersetzung, und die Kennung fuehrt zum Notizordner (C1 des Spec
/// `260926-0007_*_spec-f2-oeffnet-krkhome-mit-notizen-aufgaben-geheimnissen.md`).
///
/// **Das ist der Grund, warum die Kennung aelter ist als der Befehl.** Eine
/// Nutzerdatei ist eine vollstaendige Liste von Kennungen, und
/// `Belegung::bauen` weist eine unbekannte ab und setzt dann die ganze
/// Auslieferungsbelegung ein. Haette der Befehl mit seinem neuen Namen eine
/// neue Kennung bekommen, verloere jeder Nutzer mit eigener Belegung beim
/// ersten Start der neuen Fassung alle seine Tasten.
///
/// Die Datei ist die Auslieferungsbelegung, wie `Belegung::sichern` sie
/// schreibt, mit dem Namen, den die Funktion vor jener Arbeit trug: so sieht
/// die `keymap.toml` eines Nutzers aus, der seine Belegung vor dem Wechsel
/// einmal geaendert hat. **Seit der Sprachtabelle haelt die Probe damit auch
/// C3 der Lokalisierung**: eine Datei aus einer frueheren Fassung mit `name`
/// laedt ohne Fehler und ohne Meldung, der angezeigte Name kommt aus der
/// Tabelle und nicht aus der Datei, und `sichern` schreibt `name` in der
/// geltenden Sprache (der Block `block_neu`, gegen den die Probe die
/// geschriebene Datei haelt).
#[test]
fn eine_vollstaendige_nutzerbelegung_mit_notizzettel_laedt_ohne_ersetzung() {
    let ordner = Pruefordner::neu("notizzettel");
    let ablage =
        Ablage::oeffnen(Ablageort::an(ordner.pfad())).expect("die Ablage laesst sich oeffnen");
    belegung_sichern(&ablage, &Belegung::auslieferung());
    let geschrieben =
        fs::read_to_string(ablage.pfad(Datei::Belegung)).expect("keymap.toml laesst sich lesen");
    let ausgeliefert = Belegung::auslieferung()
        .funktion("notizzettel")
        .expect("die Auslieferung fuehrt notizzettel")
        .name()
        .to_owned();
    let alt = "Notizzettel anzeigen";
    let block_neu = format!("id = \"notizzettel\"\nname = \"{ausgeliefert}\"");
    let block_alt = format!("id = \"notizzettel\"\nname = \"{alt}\"");
    assert!(
        geschrieben.contains(&block_neu),
        "die geschriebene keymap.toml fuehrt den Block fuer notizzettel nicht in der erwarteten Form"
    );
    let nutzerdatei = geschrieben.replace(&block_neu, &block_alt);
    let ablage = ablage_mit(&ordner, &nutzerdatei);

    let geladen = geladene_belegung(&ablage);

    assert!(
        !geladen.ist_ersetzt(),
        "die eigene Belegung mit notizzettel wurde durch die Auslieferung ersetzt"
    );
    let belegung = geladen.wert;
    assert_eq!(
        kennungen(&belegung),
        kennungen(&Belegung::auslieferung()),
        "die Nutzerdatei ist nicht vollstaendig; die Probe misst dann nicht, was sie behauptet"
    );
    let funktion = belegung
        .funktion("notizzettel")
        .expect("die geladene Belegung fuehrt notizzettel");
    assert_eq!(funktion.kommando(), Some(Kommando::Notizordner));
    assert_eq!(
        funktion.name(),
        ausgeliefert,
        "der Name kommt aus der Nutzerdatei statt aus der Sprachtabelle"
    );
    let Nachschlag::Funktion(getroffen) = belegung.nachschlag(kombi("f2").tastendruck()) else {
        panic!("f2 trifft in der geladenen Belegung keine Funktion");
    };
    assert_eq!(getroffen.kennung(), "notizzettel");
}

#[test]
fn eine_geaenderte_belegung_ueberlebt_sichern_und_laden() {
    let ordner = Pruefordner::neu("sichern");
    let ablage =
        Ablage::oeffnen(Ablageort::an(ordner.pfad())).expect("die Ablage laesst sich oeffnen");
    let mut belegung = Belegung::auslieferung();
    assert_eq!(belegung.zuweisen("kopieren", frei()), Ok(()));

    belegung_sichern(&ablage, &belegung);
    let geladen = geladene_belegung(&ablage);

    assert!(!geladen.ist_ersetzt());
    assert_eq!(geladen.wert, belegung);
}

#[test]
fn eine_unbekannte_funktion_in_der_nutzerdatei_fuehrt_zum_auslieferungszustand() {
    let ordner = Pruefordner::neu("unbekannt");
    let ablage = ablage_mit(
        &ordner,
        r#"
[[funktion]]
id = "kaffee_kochen"
name = "Kaffee kochen"
tasten = ["ctrl+c"]
"#,
    );

    let geladen = geladene_belegung(&ablage);

    assert_eq!(geladen.wert, Belegung::auslieferung());
    let Some(ersetzung) = geladen.ersetzung else {
        panic!("die unbekannte Funktion blieb unbemerkt");
    };
    assert!(
        ersetzung.grund.einzelheit().contains("kaffee_kochen"),
        "die Meldung nennt die unbekannte Funktion nicht: {ersetzung}"
    );
    // Die Datei bleibt liegen: eine von Hand geaenderte keymap.toml darf ein
    // Tippfehler nicht loeschen.
    assert!(ablage.pfad(Datei::Belegung).exists());
}

#[test]
fn eine_falsch_geschriebene_kombination_fuehrt_zum_auslieferungszustand() {
    let ordner = Pruefordner::neu("schreibweise");
    let ablage = ablage_mit(
        &ordner,
        r#"
[[funktion]]
id = "kopieren"
name = "In das andere Fenster kopieren"
tasten = ["cmd+shift+k"]
"#,
    );

    let geladen = geladene_belegung(&ablage);

    assert_eq!(geladen.wert, Belegung::auslieferung());
    let Some(ersetzung) = geladen.ersetzung else {
        panic!("die verdrehte Reihenfolge blieb unbemerkt");
    };
    assert!(
        ersetzung.grund.einzelheit().contains("cmd+shift+k"),
        "die Meldung nennt die Kombination nicht: {ersetzung}"
    );
}

#[test]
fn eine_widerspruechliche_nutzerdatei_fuehrt_zum_auslieferungszustand() {
    let ordner = Pruefordner::neu("konflikt");
    let ablage = ablage_mit(
        &ordner,
        r#"
[[funktion]]
id = "kopieren"
name = "In das andere Fenster kopieren"
tasten = ["ctrl+c"]

[[funktion]]
id = "verschieben"
name = "In das andere Fenster verschieben"
tasten = ["ctrl+c"]
"#,
    );

    let geladen = geladene_belegung(&ablage);

    assert_eq!(geladen.wert, Belegung::auslieferung());
    let Some(ersetzung) = geladen.ersetzung else {
        panic!("der Konflikt in der Nutzerdatei blieb unbemerkt");
    };
    assert!(
        ersetzung
            .grund
            .einzelheit()
            .contains("In das andere Fenster kopieren"),
        "die Meldung nennt die andere Funktion nicht: {ersetzung}"
    );
}

#[test]
fn eine_syntaktisch_kaputte_keymap_fuehrt_zum_auslieferungszustand() {
    let ordner = Pruefordner::neu("kaputt");
    let ablage = ablage_mit(&ordner, "[[funktion]\nid = \"kopieren\"\n");

    let geladen = geladene_belegung(&ablage);

    assert_eq!(geladen.wert, Belegung::auslieferung());
    assert!(geladen.ist_ersetzt());
}

#[test]
fn ein_unbekanntes_feld_in_der_nutzerdatei_bleibt_nicht_unbemerkt() {
    // Ein Tippfehler im Feldnamen wuerde sonst still ignoriert, und der Nutzer
    // suchte die Wirkung einer Zeile, die niemand liest.
    let ordner = Pruefordner::neu("feld");
    let ablage = ablage_mit(
        &ordner,
        r#"
[[funktion]]
id = "kopieren"
name = "In das andere Fenster kopieren"
taste = ["ctrl+c"]
"#,
    );

    let geladen = geladene_belegung(&ablage);

    assert_eq!(geladen.wert, Belegung::auslieferung());
    assert!(geladen.ist_ersetzt());
}

#[test]
fn der_fehlertext_einer_unbekannten_funktion_nennt_sie() {
    let datei: krk_core::tasten::Belegungsdatei = toml::from_str(
        r#"
[[funktion]]
id = "kaffee_kochen"
name = "Kaffee kochen"
tasten = []
"#,
    )
    .expect("gueltiges TOML");

    assert_eq!(
        Belegung::vom_nutzer(&datei),
        Err(Belegungsfehler::UnbekannteFunktion(
            "kaffee_kochen".to_owned()
        ))
    );
}

/// Eine gesicherte `keymap.toml`, die die zurueckgezogene Kennung
/// `endgueltig_loeschen` noch fuehrt, wird als Ganzes verworfen.
///
/// **Die Probe misst eine Nutzerantwort, statt sie zu behaupten.** Mit dem
/// Wegfall des endgueltigen Loeschens zieht dieses Projekt zum ersten Mal eine
/// Funktionskennung zurueck. Wer seine Belegung je ueber die Belegungsansicht
/// gesichert hat, traegt sie in seiner Datei, denn gesichert wird die
/// vollstaendige Belegung und nicht nur das Geaenderte. Gefragt war, ob KRK den
/// einen Eintrag uebergeht, die Datei einmalig nachzieht oder es beim heutigen
/// Verhalten belaesst; der Nutzer hat am 260817 "bleibt wie heute" gewaehlt und
/// den Verlust der eigenen Belegung ausdruecklich in Kauf genommen
/// (`shared/decisions/260817-0536_*_was-geschieht-mit-einer-gespeicherten-keymap-die-die-entfallene-funktion-fuehrt.md`).
///
/// **Fuer diese Antwort ist nichts gebaut worden**, und genau deshalb steht die
/// Probe hier: ein Verhalten, das niemand geschrieben hat, haelt auch niemand
/// fest, und ein spaeterer Sonderweg fiele ohne sie erst dem Nutzer auf.
///
/// Zwei Haelften, weil die Antwort zwei Aussagen hat: der Wortschatz der
/// Auslieferung kennt die Kennung nicht mehr, und die Ladelogik faellt darauf
/// auf die **vollstaendige** Auslieferung zurueck und meldet die Ersetzung.
#[test]
fn eine_keymap_mit_der_zurueckgezogenen_kennung_wird_als_ganzes_verworfen() {
    let gesichert = r#"
[[funktion]]
id = "endgueltig_loeschen"
name = "Endgültig löschen"
tasten = ["f8", "opt+cmd+delete"]

[[funktion]]
id = "kopieren"
name = "In das andere Fenster kopieren"
tasten = ["ctrl+c"]
"#;

    let datei: krk_core::tasten::Belegungsdatei =
        toml::from_str(gesichert).expect("gueltiges TOML");
    assert_eq!(
        Belegung::vom_nutzer(&datei),
        Err(Belegungsfehler::UnbekannteFunktion(
            "endgueltig_loeschen".to_owned()
        ))
    );

    let ordner = Pruefordner::neu("zurueckgezogene-kennung");
    let ablage = ablage_mit(&ordner, gesichert);
    let geladen = geladene_belegung(&ablage);

    assert_eq!(
        geladen.wert,
        Belegung::auslieferung(),
        "die Auslieferung greift, und zwar vollstaendig"
    );
    assert!(
        geladen.ist_ersetzt(),
        "die zur Seite gelegte Datei wird gemeldet"
    );
}

// ---------------------------------------------------------------------------
// Der Wirkungsbereich (Schritt 18, C5)
// ---------------------------------------------------------------------------

/// Jedes Kommando traegt genau einen Wirkungsbereich.
///
/// "Genau einen" hat zwei Haelften, und der Uebersetzer traegt die eine schon:
/// [`Kommando::wirkungsbereich`] ist eine vollstaendige Fallunterscheidung ohne
/// Auffangzweig, also nennt jedes Kommando seinen Bereich, und mehr als einen
/// kann keines nennen. Diese Pruefung traegt die andere Haelfte, die der
/// Uebersetzer nicht sieht: dass kein Kommando **zweimal** in
/// [`Kommando::KENNUNGEN`] steht. Stuende eines zweimal darin, gaebe es zwei
/// Wege von einer Kennung zu einem Kommando, und der zweite koennte einen
/// anderen Bereich bekommen als der erste.
///
/// **Sie haelt die Eindeutigkeit und nicht die Vollstaendigkeit.** Sie laeuft
/// ueber `KENNUNGEN`, also ueber die Liste, deren Vollstaendigkeit die Frage
/// ist; ein Kommando, das dort fehlt, kommt in dieser Schleife nicht vor. Bis
/// zum 260826 sagte dieser Doc-Kommentar "jedes Kommando genau einmal" und
/// versprach damit beide Haelften
/// (`shared/issues/260826-1223_*_kennungen-ist-die-programmweite-kommandoliste-und-nichts-haelt-sie-vollstaendig.md`).
/// Die Vollstaendigkeit haelt seither
/// [`jede_variante_von_kommando_steht_genau_einmal_in_kennungen`], und die
/// liest die Varianten aus dem Quelltext.
#[test]
fn jedes_kommando_traegt_genau_einen_wirkungsbereich() {
    for (stelle, (kommando, kennung)) in Kommando::KENNUNGEN.into_iter().enumerate() {
        for (andere, weitere) in Kommando::KENNUNGEN.into_iter().skip(stelle + 1) {
            assert_ne!(kommando, andere, "{kennung} steht zweimal in KENNUNGEN");
            assert_ne!(kennung, weitere, "die Kennung {kennung} steht zweimal");
        }
        // Der Aufruf selbst ist die Probe: er liefert fuer jedes Kommando
        // einen der Werte und kann keinen zweiten liefern.
        // `Tabbereich` kam mit dem Vorschaufenster aus S19 dazu; `Dateibereiche`
        // (bis zum 260823 `Vorschau`), `Editor` und `Navigator` mit dem
        // eingebauten Editor, `Vorschau` mit den drei Zoombefehlen der Runde 20,
        // `Editortext`, `Eintraege` und `Aufgaben` mit den Eintragstabellen der
        // krkhome-Arbeit, `Geheimnisse` mit „PIN ändern" aus deren Schritt 5.5,
        // `Quicknote` mit der
        // Quicknote auf F10, `Notiztext` mit den Protokollknoepfen,
        // `Bildfolge` mit den drei Befehlen der Bildfolge,
        // `Trenntext` und `Csv` mit den Befehlen der Tabelle einer CSV,
        // `Geheimnistabelle` mit dem Verbinden aus der Tabelle.
        let bereich = kommando.wirkungsbereich();
        assert!(
            matches!(
                bereich,
                Wirkungsbereich::Dateifenster
                    | Wirkungsbereich::Leiste
                    | Wirkungsbereich::Dateibereiche
                    | Wirkungsbereich::Editor
                    | Wirkungsbereich::Editortext
                    | Wirkungsbereich::Eintraege
                    | Wirkungsbereich::Eintragsdatei
                    | Wirkungsbereich::Aufgaben
                    | Wirkungsbereich::Geheimnisse
                    | Wirkungsbereich::Geheimnistabelle
                    | Wirkungsbereich::Quicknote
                    | Wirkungsbereich::Notiztext
                    | Wirkungsbereich::Tabbereich
                    | Wirkungsbereich::Navigator
                    | Wirkungsbereich::Vorschau
                    | Wirkungsbereich::Bildfolge
                    | Wirkungsbereich::Trenntext
                    | Wirkungsbereich::Csv
                    | Wirkungsbereich::Ueberall
            ),
            "{kennung} traegt keinen der Bereiche"
        );
    }
}

/// Jede Variante von [`Kommando`] steht in [`Kommando::KENNUNGEN`], und jeder
/// Eintrag der Liste benennt eine Variante.
///
/// **Die Gegenprobe zu [`jedes_kommando_traegt_genau_einen_wirkungsbereich`].**
/// Jene laeuft ueber `KENNUNGEN` und haelt die Eindeutigkeit; die
/// Vollstaendigkeit kann sie nicht halten, weil sie ueber die Liste laeuft,
/// deren Vollstaendigkeit die Frage ist. Diese hier laeuft ueber die
/// **Varianten** aus dem Quelltext der Aufzaehlung und ist damit die zweite
/// Quelle, aus der die Frage entscheidbar wird.
///
/// **Was eine fehlende Zeile kostet.** `KENNUNGEN` ist die programmweite
/// Kommandoliste: `Kommando::kennung` endet ohne Eintrag auf `panic!`,
/// `tag_des_kommandos` in `krk-ui` auf `expect`, und `Kommando::aus_kennung`
/// liefert `None`, womit der Befehl in der Belegungsansicht steht und nichts
/// tut. Der Uebersetzer haelt davon nichts: die Laengenangabe
/// `[(Kommando, &'static str); N]` zwingt zu so vielen Eintraegen, wie sie
/// nennt, und sagt nicht, welche
/// (`shared/issues/260826-1223_*_kennungen-ist-die-programmweite-kommandoliste-und-nichts-haelt-sie-vollstaendig.md`).
///
/// Geprueft werden **beide** Richtungen. Die zweite ist nicht nur Zierrat: sie
/// faellt aus, wenn eine Variante fortfaellt und ihre Zeile stehen bleibt, und
/// eine solche Zeile uebersetzt heute noch, solange der Name als Alias
/// weiterlebt.
///
/// **Und die Vielfachheit, denn der Name sagt „genau einmal".** Bis zum 260908
/// verglich diese Probe zwei `BTreeSet`; eine Menge kennt keine Vielfachheit,
/// also fielen zwei Zeilen derselben Variante zu einer zusammen und die Probe
/// blieb gruen. Der Name versprach damit mehr als der Rumpf hielt — dieselbe
/// Fehlerklasse, aus der der Datensatz `260826-1223` entstanden ist, eine Ebene
/// tiefer
/// (`shared/issues/260826-2156_*_der-probenname-sagt-genau-einmal-*`). Gezaehlt
/// wird deshalb je Variante, statt umbenannt zu werden: der Name reist nach
/// `krk-ui/src/appkit/menue.rs` und nach `CLAUDE.md`, und ein Rumpf, der ihn
/// traegt, ist billiger als drei nachzuziehende Zitate.
///
/// Die Eindeutigkeit steht damit an **zwei** Stellen —
/// [`jedes_kommando_traegt_genau_einen_wirkungsbereich`] haelt sie ueber jedes
/// Paar —, und das ist kein Doppelbau, sondern zwei Fragen an denselben
/// Gegenstand: jene laeuft ueber `KENNUNGEN` und sieht eine fehlende Variante
/// nicht, diese laeuft ueber die Varianten und sieht eine ueberzaehlige Zeile
/// nur, weil sie sie zaehlt.
#[test]
fn jede_variante_von_kommando_steht_genau_einmal_in_kennungen() {
    let varianten = varianten_der_aufzaehlung("krk-core/src/tasten/belegung.rs", "Kommando");
    let gefuehrt: Vec<String> = Kommando::KENNUNGEN
        .into_iter()
        .map(|(kommando, _)| format!("{kommando:?}"))
        .collect();

    // **Je Variante gezaehlt und nicht als Menge verglichen.** Die Zahl 0 ist
    // die fehlende Zeile, jede Zahl ueber 1 die doppelte; beide nennt die
    // Meldung mit Namen.
    let daneben: Vec<String> = varianten
        .iter()
        .map(|name| (name, gefuehrt.iter().filter(|zeile| *zeile == name).count()))
        .filter(|(_, zahl)| *zahl != 1)
        .map(|(name, zahl)| format!("{name} ({zahl}-mal)"))
        .collect();
    assert!(
        daneben.is_empty(),
        "diese Varianten von Kommando stehen nicht genau einmal in KENNUNGEN; \
         keine Zeile heisst unbelegbar, zwei heissen zwei Wege von einer Kennung \
         zu einem Kommando: {}",
        daneben.join(", ")
    );

    let ueberzaehlig: Vec<&str> = gefuehrt
        .iter()
        .filter(|zeile| !varianten.contains(zeile))
        .map(String::as_str)
        .collect();
    assert!(
        ueberzaehlig.is_empty(),
        "diese Eintraege von KENNUNGEN benennen keine Variante der Aufzaehlung: {}",
        ueberzaehlig.join(", ")
    );
}

/// Die drei Faelle, die das Abnahmekriterium von C5 namentlich nennt.
///
/// Sie stehen hier als Zusage ueber die **Befehle** und nicht ueber die
/// Oberflaeche: dass `delete` das Dateifenster braucht und
/// `lesezeichen_loeschen` die Leiste, ist ohne Fenster pruefbar, und genau
/// deshalb wohnt der Wirkungsbereich im Kern.
#[test]
fn die_drei_faelle_aus_c5_tragen_die_bereiche_die_c5_verlangt() {
    assert_eq!(
        Kommando::InPapierkorb.wirkungsbereich(),
        Wirkungsbereich::Dateifenster,
        "delete darf in der Leiste keine Datei loeschen"
    );
    assert_eq!(
        Kommando::Oeffnen.wirkungsbereich(),
        Wirkungsbereich::Dateifenster,
        "right darf in der Leiste in keinen Ordner einsteigen"
    );
    assert_eq!(
        Kommando::OrdnerAufwaerts.wirkungsbereich(),
        Wirkungsbereich::Dateifenster,
        "left ebenso: seit der Umbelegung vom 260805 ist es eine nackte Taste"
    );
    assert_eq!(
        Kommando::LesezeichenLoeschen.wirkungsbereich(),
        Wirkungsbereich::Leiste,
        "lesezeichen_loeschen darf bei Fokus im Dateifenster nicht wirken"
    );
}

/// Die drei Zoombefehle des PDF-Betrachters tragen den Wert fuer die Vorschau
/// allein, und die drei Faelle aus C5 der Runde 1 bleiben, was sie sind (C3.5
/// und C3.7 der Runde 20, Kernhaelfte).
///
/// Der Wert `Vorschau` war vom 260823 bis zur Runde 20 nicht in der
/// Aufzaehlung; diese Probe haelt fest, dass er mit den dreien zurueck ist und
/// dass keiner der drei auf einen der weiteren Werte ausweicht, der die
/// Vorschau nur **mit** anderen Bereichen fuehrt. Die zweite Haelfte, dass die
/// Rueckkehr die alten Zusagen nicht verschiebt, steht als Aufruf der Probe
/// darueber und nicht als Abschrift ihrer vier Zeilen.
#[test]
fn die_drei_zoombefehle_tragen_die_vorschau_allein() {
    for kommando in [
        Kommando::VorschauVergroessern,
        Kommando::VorschauVerkleinern,
        Kommando::VorschauAusgangsgroesse,
    ] {
        assert_eq!(
            kommando.wirkungsbereich(),
            Wirkungsbereich::Vorschau,
            "{} wirkt allein im Vorschaufenster",
            kommando.kennung()
        );
    }
    die_drei_faelle_aus_c5_tragen_die_bereiche_die_c5_verlangt();
}

/// Die Belegungsdatei ist aus jedem Fokus zu bekommen (Nutzerauftrag vom
/// 260901).
///
/// **Nicht `Wirkungsbereich::Vorschau`, obwohl sie dort erscheint.** Der Befehl
/// **holt** die Vorschau hervor und den Fokus hinein; ein Vorbehalt auf das
/// Vorschaufenster verlangte damit genau den Zustand, den er selbst herstellt,
/// und der Nutzer bekaeme seine Belegungsdatei aus dem Dateifenster heraus nie
/// zu sehen. Dieselbe Erwaegung traegt `fokus_vorschau` in der Probe darunter.
///
/// Er steht daneben ohne Kombination in der Auslieferung und ist ueber das
/// Hauptmenue erreichbar; das Menue fragt dieselbe Regel wie der
/// Ereignisabgriff, und ein enger Wirkungsbereich graute seinen Eintrag aus.
#[test]
fn die_belegungsdatei_ist_aus_jedem_fokus_zu_bekommen() {
    assert_eq!(
        Kommando::BelegungsdateiAnsehen.wirkungsbereich(),
        Wirkungsbereich::Ueberall,
        "die Belegungsdatei braucht keinen bestimmten Bereich im Fokus"
    );
    assert_ne!(
        Kommando::BelegungsdateiAnsehen.wirkungsbereich(),
        Wirkungsbereich::Vorschau
    );
}

/// Der Fokuswechsel wirkt aus jedem Bereich heraus, und das Anlegen eines
/// Lesezeichens ebenso.
///
/// Ohne diese Zusage waere die Leiste nach C5 nicht bedienbar: der Befehl
/// zurueck in das Dateifenster muesste aus der Leiste heraus wirken, in der er
/// per Voraussetzung steht. Der vierte Fokusbefehl der Editor-Runde faellt
/// unter dieselbe Zeile.
#[test]
fn der_fokuswechsel_wirkt_aus_jedem_bereich_heraus() {
    for kommando in [
        Kommando::FokusLeiste,
        Kommando::FokusDateifenster,
        Kommando::FokusVorschau,
        Kommando::FokusEditor,
        Kommando::LesezeichenAnlegen,
    ] {
        assert_eq!(
            kommando.wirkungsbereich(),
            Wirkungsbereich::Ueberall,
            "{} braucht keinen bestimmten Bereich im Fokus",
            kommando.kennung()
        );
    }
}

/// Die sechs Befehle, die die Anwendung als ganze angehen, tragen
/// [`Wirkungsbereich::Ueberall`].
///
/// Sie sind keine Gruppe des Fensters, sondern der Anwendung: das Beenden, die
/// weitere Instanz, der Notizordner samt „Ort wählen…“ und die zwei Wege in
/// die Tastenbelegung.
/// Keiner von ihnen setzt einen Bereich voraus, und ein engerer Bereich waere
/// bei jedem von ihnen genau dann eine Sperre, wenn der Nutzer ihn braucht —
/// wer ein zweites KRK aus dem Editor heraus ruft, will nicht den Editor
/// verlassen.
///
/// **Wozu diese Probe.** C3.3 des Spec der Runde 7 sagt zu, dass
/// `WeitereInstanz` `Ueberall` traegt, und kennzeichnet die Zusage mit
/// **(Probe)**; der Abgleich jener Runde hat festgehalten, dass es keine gab
/// (`circles/260813-0100-suche-in-der-belegung-vollstaendiges-menue-weitere-instanz/issues/260813-0647_*_neun-abnahmekriterien-versprechen-eine-probe-und-haben-keine.md`).
/// Die vier daneben stehen im Quelltext im selben Zweig und aus derselben
/// Begruendung; eine Probe, die allein die weitere Instanz naehme, liesse die
/// Begruendung ungeprueft, die sie traegt.
///
/// [`jedes_kommando_traegt_genau_einen_wirkungsbereich`] haelt daneben, dass
/// **jedes** Kommando einen Bereich traegt; welchen, sagt es nicht. Diese Probe
/// sagt es fuer die, die sie aufzaehlt; seit dem Zuruecksetzen auf
/// Werkseinstellungen steht dieser Befehl mit darin.
#[test]
fn die_anwendungsweiten_befehle_wirken_aus_jedem_bereich_heraus() {
    for kommando in [
        Kommando::Beenden,
        Kommando::WeitereInstanz,
        Kommando::Notizordner,
        Kommando::OrtWaehlen,
        Kommando::BelegungAnsehen,
        Kommando::BelegungsdateiAnsehen,
        Kommando::Werkseinstellungen,
    ] {
        assert_eq!(
            kommando.wirkungsbereich(),
            Wirkungsbereich::Ueberall,
            "{} betrifft die Anwendung als ganze und darf keinen Bereich voraussetzen",
            kommando.kennung()
        );
    }
}

/// Die drei Befehle, deren Taste im Editor der Textflaeche gehoert, tragen den
/// Navigator und nicht mehr `Ueberall`.
///
/// Sie sind in der Runde 1 mit [`Wirkungsbereich::Ueberall`] entstanden, weil
/// es damals nichts gab, wovon sie auszunehmen waeren. Mit dem eingebauten
/// Editor gibt es etwas: `up` und `down` bewegen dort die Schreibmarke, `tab`
/// schreibt einen Tabulator. Ohne den Umzug bewegte ein `up` mit dem Fokus im
/// Editor die Auswahl im Dateifenster, und das erste Abnahmekriterium von C7
/// der Editor-Runde waere gebrochen.
///
/// Was daraus fuer die Fokuswerte folgt, prueft
/// `der_navigator_endet_am_editor_und_ueberall_nicht` in `krk-ui`; hier steht
/// allein die Aussage ueber die Befehle, die ohne Fenster pruefbar ist.
#[test]
fn die_drei_befehle_des_navigators_tragen_den_navigator() {
    for kommando in [
        Kommando::FensterWechseln,
        Kommando::AuswahlHoch,
        Kommando::AuswahlRunter,
    ] {
        assert_eq!(
            kommando.wirkungsbereich(),
            Wirkungsbereich::Navigator,
            "{} wirkt weiterhin ueberall und damit auch im Editor",
            kommando.kennung()
        );
    }
}

/// Die zwoelf Kommandos des Editors tragen die Bereiche, die der Plan ihnen
/// gibt, und die Aufteilung ist erschoepfend.
///
/// Vier Sorten, und die Grenze ist die Frage, was der Befehl voraussetzt.
/// `bearbeiten` setzt das Dateifenster voraus, dessen ausgewaehlten Eintrag es
/// oeffnet; der Fokusbefehl setzt nichts voraus, weil er den Fokus holt. Die
/// uebrigen arbeiten in der Datei, die der Editor haelt, und ohne Fokus dort
/// gibt es keine. **Seit Schritt 3.3 der krkhome-Arbeit teilen sie sich**:
/// Schliessen, Ansicht und Sichern wirken in jeder Form des Editors, der
/// Zeilensprung, die Suche und das Ersetzen allein, solange er die
/// Textflaeche zeigt, denn in einer Eintragstabelle landete ein Treffer
/// unsichtbar in der ausgeblendeten Textflaeche.
///
/// **Der Rundweg faellt aus dieser Dreiteilung heraus**, und seit dem
/// 260823-0942 ist das seine Aussage: er setzt keinen einzelnen Bereich voraus,
/// sondern bedeutet in dreien etwas. Bis dahin hiess er `editor_aus_vorschau`
/// und trug `Wirkungsbereich::Vorschau`.
#[test]
fn die_zwoelf_kommandos_des_editors_tragen_ihre_bereiche() {
    assert_eq!(
        Kommando::Bearbeiten.wirkungsbereich(),
        Wirkungsbereich::Dateifenster,
        "F4 oeffnet den ausgewaehlten Eintrag des Dateifensters"
    );
    assert_eq!(
        Kommando::EditorRundweg.wirkungsbereich(),
        Wirkungsbereich::Dateibereiche,
        "der Rundweg wirkt nicht in den drei Bereichen, in denen eine Datei im Spiel ist"
    );
    assert_eq!(
        Kommando::FokusEditor.wirkungsbereich(),
        Wirkungsbereich::Ueberall,
        "ein Befehl, der den Fokus holt, kann nicht voraussetzen, wo er steht"
    );
    for kommando in [
        Kommando::EditorSchliessen,
        Kommando::EditorAnsichtUmschalten,
        Kommando::EditorSichern,
    ] {
        assert_eq!(
            kommando.wirkungsbereich(),
            Wirkungsbereich::Editor,
            "{} arbeitet in der Datei des Editors und braucht dessen Fokus",
            kommando.kennung()
        );
    }
    for kommando in [
        Kommando::EditorZeileSpringen,
        Kommando::EditorSuchen,
        Kommando::EditorWeitersuchen,
        Kommando::EditorRueckwaertsSuchen,
        Kommando::EditorErsetzen,
        Kommando::EditorAlleErsetzen,
    ] {
        assert_eq!(
            kommando.wirkungsbereich(),
            Wirkungsbereich::Editortext,
            "{} arbeitet an der Textflaeche des Editors und braucht sie sichtbar",
            kommando.kennung()
        );
    }
}

/// Die sechs Befehle der Eintragstabelle tragen die Bereiche, die Schritt 3.3
/// der krkhome-Arbeit ihnen gibt (C6.5, C6.6, Kernhaelfte).
///
/// Das Anlegen wirkt vor jeder Eintragsdatei, vier wirken in jeder
/// Tabellenform, darunter seit dem 261111 wieder die zwei des Verschiebens
/// (ihr eigener Bereich unterschied allein die Termintabelle und ist mit ihr
/// gefallen), das
/// Abhaken allein in der Aufgabentabelle. Ob die Form passt, fragt `krk_ui`;
/// hier steht die Aussage ueber die Befehle, die ohne Fenster pruefbar ist,
/// und dass jede der sechs Kennungen zu ihrem Kommando fuehrt.
#[test]
fn die_sechs_befehle_der_eintragstabelle_tragen_ihre_bereiche() {
    for (kommando, kennung, bereich) in [
        (
            Kommando::EintragHinzufuegen,
            "eintrag_hinzufuegen",
            Wirkungsbereich::Eintragsdatei,
        ),
        (
            Kommando::EintragBearbeiten,
            "eintrag_bearbeiten",
            Wirkungsbereich::Eintraege,
        ),
        (
            Kommando::EintragHoch,
            "eintrag_hoch",
            Wirkungsbereich::Eintraege,
        ),
        (
            Kommando::EintragRunter,
            "eintrag_runter",
            Wirkungsbereich::Eintraege,
        ),
        (
            Kommando::EintragLoeschen,
            "eintrag_loeschen",
            Wirkungsbereich::Eintraege,
        ),
    ] {
        assert_eq!(kommando.wirkungsbereich(), bereich, "{kennung}");
        assert_eq!(Kommando::aus_kennung(kennung), Some(kommando));
    }
    assert_eq!(
        Kommando::AufgabeAbhaken.wirkungsbereich(),
        Wirkungsbereich::Aufgaben,
        "eine Notiz hat kein Kaestchen; das Abhaken braucht die Aufgabentabelle"
    );
    assert_eq!(
        Kommando::aus_kennung("aufgabe_abhaken"),
        Some(Kommando::AufgabeAbhaken)
    );
}

/// „PIN ändern" traegt den Bereich der Geheimnisse, und seine Kennung fuehrt
/// zu ihm (C7.15, Kernhaelfte; Schritt 5.5 der krkhome-Arbeit). Ob der Editor
/// `secrets.txt` mit einem Kopf haelt, fragt `krk_ui`.
#[test]
fn pin_aendern_traegt_den_bereich_der_geheimnisse() {
    assert_eq!(
        Kommando::PinAendern.wirkungsbereich(),
        Wirkungsbereich::Geheimnisse
    );
    assert_eq!(
        Kommando::aus_kennung("pin_aendern"),
        Some(Kommando::PinAendern)
    );
    assert_eq!(
        Wirkungsbereich::Geheimnisse.beschriftung(),
        "Geheimnisse im Editor"
    );
}

// ---------------------------------------------------------------------------
// Die Beschriftung der Wirkungsbereiche (Runde 3, S2, C3; Runde 20, C3.6;
// krkhome-Arbeit, Schritt 3.3)
// ---------------------------------------------------------------------------

/// Die Bereiche mit dem Text, den die Tastenbelegung als Markdown fuehrt.
///
/// Der Nutzer hat am 260811-0115 drei davon genannt, naemlich die drei, deren
/// Variantenname als Beschriftung unverstaendlich waere; die uebrigen tragen
/// den Namen aus dem Modulkopf von `belegung.rs`. `Vorschau` ist mit der
/// Runde 20 dazugekommen und verweist den Leser auf das Vorschaufenster
/// (C3.6). `Editortext`, `Eintraege` und `Aufgaben` kommen mit Schritt 3.3 der
/// krkhome-Arbeit, die zwei letzten mit dem Wortlaut des Plans;
/// `Geheimnisse` mit Schritt 5.5 derselben Arbeit, ebenfalls im Wortlaut des
/// Plans.
///
/// **Das Feld ist die Quelle des erwarteten Texts und nicht die Quelle der
/// Werte.** Welche Werte es gibt, lesen die drei Proben darunter ueber
/// [`varianten_der_aufzaehlung`] aus dem Quelltext der Aufzaehlung; ein Wert
/// ohne Zeile in diesem Feld wird dort rot, statt still ungeprueft zu bleiben
/// (`shared/issues/260826-1302_*_ein-achter-wirkungsbereich-uebersetzt-ohne-eintrag-im-beschriftungsfeld-der-doc-kommentar-sagt-das-gegenteil.md`).
const BESCHRIFTUNGEN: [(Wirkungsbereich, &str); 19] = [
    (Wirkungsbereich::Dateifenster, "Dateifenster"),
    (Wirkungsbereich::Leiste, "Lesezeichen- und Geräteleiste"),
    (
        Wirkungsbereich::Dateibereiche,
        "Dateifenster, Vorschau und Editor",
    ),
    (Wirkungsbereich::Editor, "Editor"),
    (Wirkungsbereich::Editortext, "Text im Editor"),
    (Wirkungsbereich::Eintraege, "Einträge im Editor"),
    (Wirkungsbereich::Aufgaben, "Aufgaben im Editor"),
    (Wirkungsbereich::Geheimnisse, "Geheimnisse im Editor"),
    (Wirkungsbereich::Quicknote, "Quicknote im Editor"),
    (Wirkungsbereich::Tabbereich, "Dateifenster und Vorschau"),
    (
        Wirkungsbereich::Navigator,
        "Dateifenster, Leiste, Vorschau und Git-Bereich",
    ),
    (Wirkungsbereich::Vorschau, "Vorschau"),
    (
        Wirkungsbereich::Bildfolge,
        "Dateifenster, solange die Vorschau eine Bildfolge zeigt",
    ),
    (Wirkungsbereich::Ueberall, "überall"),
    (Wirkungsbereich::Eintragsdatei, "Eintragsdateien im Editor"),
    (
        Wirkungsbereich::Trenntext,
        "Tabellen einer CSV- oder TSV-Datei im Editor",
    ),
    (Wirkungsbereich::Csv, "Tabellen einer CSV-Datei im Editor"),
    (
        Wirkungsbereich::Notiztext,
        "Quicknote und Protokolle im Editor",
    ),
    (
        Wirkungsbereich::Geheimnistabelle,
        "Tabelle der Geheimnisse im Editor",
    ),
];

/// Die Stelle eines Bereichs in [`BESCHRIFTUNGEN`].
///
/// **Der Grund fuer diese zweite Fallunterscheidung ist die erste.** Eine
/// Aufzaehlung in einer Probe waechst nicht von selbst mit der Aufzaehlung im
/// Kern: ein weiterer Wert bekaeme in `Wirkungsbereich::beschriftung` seine
/// Zeile vom Uebersetzer abverlangt, in einem Feld darueber aber nicht. Diese
/// Funktion ist ebenfalls ohne Auffangzweig, also uebersetzt ein solcher Wert
/// erst, wenn er auch hier steht. **Im Feld steht er damit noch nicht**: der
/// Zweig darf jede Zahl liefern, und das Feld zieht niemand nach. Dass jeder
/// Wert im Feld steht, haelt [`jeder_wirkungsbereich_im_quelltext`] ueber die
/// Varianten aus dem Quelltext und nicht ueber das Feld.
fn stelle_im_feld(bereich: Wirkungsbereich) -> usize {
    match bereich {
        Wirkungsbereich::Dateifenster => 0,
        Wirkungsbereich::Leiste => 1,
        Wirkungsbereich::Dateibereiche => 2,
        Wirkungsbereich::Editor => 3,
        Wirkungsbereich::Editortext => 4,
        Wirkungsbereich::Eintraege => 5,
        Wirkungsbereich::Aufgaben => 6,
        Wirkungsbereich::Geheimnisse => 7,
        Wirkungsbereich::Quicknote => 8,
        Wirkungsbereich::Tabbereich => 9,
        Wirkungsbereich::Navigator => 10,
        Wirkungsbereich::Vorschau => 11,
        Wirkungsbereich::Bildfolge => 12,
        Wirkungsbereich::Ueberall => 13,
        Wirkungsbereich::Eintragsdatei => 14,
        Wirkungsbereich::Trenntext => 15,
        Wirkungsbereich::Csv => 16,
        Wirkungsbereich::Notiztext => 17,
        Wirkungsbereich::Geheimnistabelle => 18,
    }
}

/// Jeder Wirkungsbereich, den der Quelltext der Aufzaehlung nennt, mit seiner
/// Zeile in [`BESCHRIFTUNGEN`].
///
/// **Die Varianten kommen aus dem Quelltext und nicht aus dem Feld.** Bis zum
/// 260828 liefen die drei Beschriftungsproben ueber das Feld selbst, und ein
/// Wert ohne Feldzeile blieb von allen dreien unberuehrt; sein Doc-Kommentar
/// behauptete das Gegenteil
/// (`shared/issues/260826-1302_*_ein-achter-wirkungsbereich-uebersetzt-ohne-eintrag-im-beschriftungsfeld-der-doc-kommentar-sagt-das-gegenteil.md`).
/// Diese Funktion ist der eine Weg der drei Proben zu ihren Werten: sie
/// bricht ab, wenn eine Variante keine Zeile im Feld hat oder eine Zeile keine
/// Variante benennt, und liefert sonst jede Variante mit ihrer Zeile.
///
/// Der Vergleich laeuft ueber `{:?}`, weil [`varianten_der_aufzaehlung`] Namen
/// liefert und keine Werte; `Debug` einer Variante ohne Daten ist ihr Name.
fn jeder_wirkungsbereich_im_quelltext() -> Vec<(Wirkungsbereich, &'static str)> {
    let varianten = varianten_der_aufzaehlung("krk-core/src/tasten/belegung.rs", "Wirkungsbereich");
    let mut gefunden = Vec::with_capacity(varianten.len());
    for name in &varianten {
        let zeilen: Vec<(Wirkungsbereich, &str)> = BESCHRIFTUNGEN
            .into_iter()
            .filter(|(bereich, _)| format!("{bereich:?}") == *name)
            .collect();
        assert_eq!(
            zeilen.len(),
            1,
            "Wirkungsbereich::{name} steht {}-mal im Beschriftungsfeld und nicht genau einmal",
            zeilen.len()
        );
        gefunden.push(zeilen[0]);
    }
    for (bereich, _) in BESCHRIFTUNGEN {
        assert!(
            varianten.contains(&format!("{bereich:?}")),
            "{bereich:?} steht im Beschriftungsfeld, aber nicht in der Aufzaehlung"
        );
    }
    gefunden
}

/// Jeder Bereich traegt die Beschriftung, die C3 ihm gibt.
///
/// Ausgeschrieben und ohne Legende: die Datei nennt "Dateifenster, Leiste,
/// Vorschau und Git-Bereich" und nicht "Navigator". Wer einen dieser Texte
/// aendert, aendert
/// den Text, den der Nutzer in `~/Downloads/KRK-Tastenbelegung.md` liest, und
/// diese Probe ist die Stelle, an der er es merkt.
#[test]
fn jeder_wirkungsbereich_traegt_seine_beschriftung() {
    for (bereich, erwartet) in jeder_wirkungsbereich_im_quelltext() {
        assert_eq!(
            stelle_im_feld(bereich),
            BESCHRIFTUNGEN
                .iter()
                .position(|(anderer, _)| *anderer == bereich)
                .expect("der Bereich steht nicht im Feld"),
            "{bereich:?} steht im Feld an einer anderen Stelle als in der Fallunterscheidung"
        );
        assert_eq!(
            bereich.beschriftung(),
            erwartet,
            "{bereich:?} traegt eine andere Beschriftung, als C3 sie nennt"
        );
    }
}

/// Keine zwei Bereiche tragen dieselbe Beschriftung.
///
/// Zwei gleiche Texte waeren eine Spalte, die zwei verschiedene Regeln gleich
/// benennt: wer "Dateifenster" liest, koennte nicht mehr sagen, ob der Befehl
/// den Fokus dort braucht oder ueberall wirkt. Der Uebersetzer sieht das nicht,
/// denn zwei Zweige duerfen dieselbe Zeichenkette liefern.
#[test]
fn keine_zwei_wirkungsbereiche_teilen_sich_eine_beschriftung() {
    let alle = jeder_wirkungsbereich_im_quelltext();
    for (stelle, (bereich, beschriftung)) in alle.iter().copied().enumerate() {
        for (anderer, weitere) in alle.iter().copied().skip(stelle + 1) {
            assert_ne!(bereich, anderer, "{bereich:?} steht zweimal im Feld");
            assert_ne!(
                beschriftung, weitere,
                "{bereich:?} und {anderer:?} tragen beide die Beschriftung {beschriftung:?}"
            );
        }
    }
}

/// Keine Beschriftung ist leer, und keine traegt einen senkrechten Strich.
///
/// Beides sind Zusagen an die Ausgabe und nicht an die Aufzaehlung: eine leere
/// dritte Zelle ist in der Datei die Auskunft "hier ist nichts entschieden",
/// und ein `|` in einer Zelle zerbraeche die Pipe-Tabelle. Ein Bereich, der
/// eines von beiden mitbraechte, machte aus einer Zusage einen Zufall.
#[test]
fn keine_beschriftung_ist_leer_oder_traegt_einen_senkrechten_strich() {
    for (bereich, beschriftung) in jeder_wirkungsbereich_im_quelltext() {
        assert!(
            !beschriftung.is_empty(),
            "{bereich:?} traegt eine leere Beschriftung"
        );
        assert!(
            !beschriftung.contains('|'),
            "{bereich:?} traegt einen senkrechten Strich und zerbraeche die Tabelle"
        );
    }
}

/// Die Kennungen, die die Editor-Runde der Belegungsdatei hinzugefuegt hat,
/// stehen darin.
///
/// **Der Name nennt keine Zahl, und die Probe zaehlt nicht.** Bis zum 260812
/// hiess sie `die_auslieferungsbelegung_fuehrt_vierundsiebzig_funktionen` und
/// verglich die Laenge der Belegung mit einem hingeschriebenen 74. Die Zusage
/// dahinter — die Kopfzeile von `resources/default-keymap.toml` stimmt mit dem
/// Inhalt der Datei ueberein — traegt
/// `die_zwei_zahlen_im_kopf_der_auslieferungsbelegung_stimmen_noch` in
/// `crates/krk-core/src/tasten/belegung.rs` vollstaendig und ohne Literal: sie
/// liest die Kopfzeile und zaehlt selbst nach. Zwei Proben fuer eine Zusage
/// hiessen, dass jeder neue Eintrag in der Belegungsdatei eine davon umbenennt
/// (`circles/260811-1304-statusleiste-mit-bereichsschaltern/issues/
/// 260812-0533_*_drei-proben-stehen-gegen-die-neuen-belegungseintraege-….md`).
///
/// **Was hier bleibt, ist die Anwesenheit der Kennungen**, und sie steht
/// nirgends sonst in dieser Kiste: `jede_kennung_der_kommandos_steht_in_der_
/// auslieferungsbelegung` erreicht elf der dreizehn, denn `text_rueckgaengig`
/// und `text_wiederholen` tragen kein Kommando — das Menue stellt sie zu.
///
/// **Eine der dreizehn steht unter einem juengeren Namen**, und die Ueberschrift
/// darueber ist insoweit zu lesen wie geschrieben: den **Eintrag**
/// `editor_rundweg` hat die Editor-Runde angelegt, seinen Namen nicht. Sie hiess
/// bis zum 260823-0942 `editor_aus_vorschau`; umbenannt hat sie der
/// Nutzerentscheid jenes Tages, der `cmd+e` zum Rundweg gemacht hat
/// (`shared/decisions/260820-1034_*_wie-kommt-eine-taste-zum-umschalten-zwischen-editor-und-vorschau.md`).
/// Wer fragt, was die Editor-Runde geliefert hat, findet den heutigen Namen in
/// keinem ihrer Datensaetze.
#[test]
fn die_kennungen_der_editor_runde_stehen_in_der_auslieferungsbelegung() {
    let belegung = Belegung::auslieferung();
    for kennung in [
        "editor_rundweg",
        "fokus_editor",
        "editor_schliessen",
        "editor_ansicht_umschalten",
        "editor_sichern",
        "editor_zeile_springen",
        "editor_suchen",
        "editor_weitersuchen",
        "editor_rueckwaerts_suchen",
        "editor_ersetzen",
        "editor_alle_ersetzen",
        "text_rueckgaengig",
        "text_wiederholen",
    ] {
        assert!(
            belegung.funktion(kennung).is_some(),
            "die Auslieferungsbelegung kennt {kennung} nicht"
        );
    }
}

// Hier stand bis zum 260810-0822 die Probe
// `keine_neue_kombination_liegt_auf_den_beiden_wandernden_stellen`. Sie hielt
// fest, dass keine vom Ereignisabgriff zugestellte Kombination auf `kVK_ANSI_Y`
// oder `kVK_ANSI_Z` liegt. Ihr Grund ist mit S2 weggefallen: der Abgriff
// schlaegt Buchstaben und Ziffern seither ueber das gemeldete Zeichen nach,
// keine Stelle wandert mehr, und die Zusage verbot kuenftigen Runden zwei
// Buchstaben ohne Grund. Was sie an Sache trug, tragen
// `auf_einer_deutschen_tastatur_findet_die_aufschrift_y_die_vorschau` und
// `jede_ausgelieferte_kombination_traegt_die_kennung_ihrer_tastensorte` oben,
// und zwar an der Nachschlagart selbst statt an einer Vorsichtsregel.
//
// Der Datensatz ist
// `issues/260809-1746_*_die-probe-auf-die-wandernden-stellen-hat-ihren-grund-verloren.md`,
// das Abnahmekriterium von S6 im Plan ist in derselben Aenderung nachgezogen.

/// Die sieben Funktionen aus C5 sind gebaut, und keine steht nur in der Datei.
#[test]
fn die_sieben_befehle_der_leiste_sind_gebaut() {
    let belegung = Belegung::auslieferung();
    for kennung in [
        "lesezeichen_anlegen",
        "lesezeichen_umbenennen",
        "lesezeichen_loeschen",
        "lesezeichen_hoch",
        "lesezeichen_runter",
        "fokus_leiste",
        "fokus_dateifenster",
    ] {
        let Some(funktion) = belegung.funktion(kennung) else {
            panic!("die Auslieferungsbelegung kennt {kennung} nicht");
        };
        assert!(
            funktion.kommando().is_some(),
            "{kennung} steht in der Belegung, hat aber kein Kommando"
        );
    }
}

/// Den Zusteller und den Namen setzt die Nutzerdatei nicht, den Vorbehalt
/// setzt sie weiter.
///
/// **Der Zusteller ist die tragende Haelfte der Zustellerregel**, und ein von
/// Hand gesetztes `gehalten_von = "menue"` an einem gebauten Befehl nahm ihn
/// bis zum 260908 aus dem Ereignisabgriff: `Belegung::nachschlag` uebersprang
/// die Funktion, `Funktion::kommando` lieferte `None`, `Belegung::konflikte`
/// vergleicht nur innerhalb desselben Zustellers und sah nichts, und `laden`
/// faellt nur bei einem `Belegungsfehler` zurueck — es entstand keiner. Der
/// Befehl stand danach in der Belegungsansicht und tat nichts
/// (`shared/issues/260826-1223_*_die-nutzerdatei-setzt-den-zusteller-frei-*`).
///
/// **Der Name kommt seit der Sprachtabelle aus dem Kern und nicht aus der
/// Datei** (Spec
/// `261001-0735_*_spec-oberflaeche-lokalisierbar-deutsch-und-franzoesisch.md`,
/// C3): bis zum 261001 hielt diese Probe das Gegenteil, weil eine Umbenennung
/// ueber die eigene Datei niemandem schadete; ein deutscher Name in der Datei
/// einer franzoesischen Oberflaeche schadet, und seitdem wird `name` gelesen,
/// geduldet und nie angezeigt. `reserviert_fuer` bleibt Sache der Datei, weil
/// `krk-ui/src/belegungsmodell.rs` fuer alte Dateien ausdruecklich damit
/// rechnet.
///
/// Die **Tasten** kommen weiterhin aus der Datei; sonst waere die Zusage „sie
/// darf jede Kombination frei verteilen" mit dieser Aenderung gefallen.
#[test]
fn die_nutzerdatei_setzt_weder_zusteller_noch_name_noch_vorbehalt() {
    let datei: krk_core::tasten::Belegungsdatei = toml::from_str(
        r#"
[[funktion]]
id = "kopieren"
name = "Kaffee kochen"
tasten = ["ctrl+c"]
reserviert_fuer = "irgendwas"
gehalten_von = "menue"
"#,
    )
    .expect("gueltiges TOML");

    let belegung = Belegung::vom_nutzer(&datei).expect("die Kennung steht im Wortschatz");
    let gebaut = belegung
        .funktion("kopieren")
        .expect("kopieren steht in der Belegung");
    let ausgeliefert = Belegung::auslieferung()
        .funktion("kopieren")
        .expect("kopieren steht in der Auslieferung")
        .clone();

    assert_eq!(
        gebaut.name(),
        ausgeliefert.name(),
        "der Name kommt aus der Nutzerdatei statt aus der Sprachtabelle"
    );
    assert_ne!(
        gebaut.name(),
        "Kaffee kochen",
        "der Name der Nutzerdatei wird angezeigt"
    );
    assert_eq!(
        gebaut.reserviert_fuer(),
        Some("irgendwas"),
        "der Vorbehalt kommt nicht mehr aus der Nutzerdatei"
    );
    assert!(
        gebaut.kommando().is_some(),
        "ein von Hand gesetztes gehalten_von hat den Befehl still unerreichbar gemacht"
    );
    assert_eq!(
        gebaut.tasten(),
        [Kombination::lesen("ctrl+c").expect("gueltige Schreibweise")],
        "die Tasten kommen nicht mehr aus der Nutzerdatei"
    );
}

// ---------------------------------------------------------------------------
// Die Verengung (Schritt 7 des Plans der Bildfolge)
// ---------------------------------------------------------------------------
//
// Die zweite Art des Teilens: ein Bereich verengt einen anderen, und die
// engere Funktion geht vor (Entscheid
// `260929-1423_*_wie-teilen-zwei-funktionen-eine-kombination-wenn-die-eine-nur-bei-stehender-bildfolge-wirkt.md`,
// Moeglichkeit 1, in der Mengenform der Klaerung
// `260929-1437-klaerung-verengung-in-der-konfliktregel.md`).

/// Kein Bereich verengt sich selbst.
#[test]
fn kein_bereich_verengt_sich_selbst() {
    for (bereich, _) in jeder_wirkungsbereich_im_quelltext() {
        assert_ne!(
            bereich.weiter(),
            Some(bereich),
            "{bereich:?} verengt sich selbst"
        );
        assert!(!bereich.verengt(bereich));
    }
}

/// Der weitere Bereich einer Verengung steht auf derselben Seite wie der
/// engere oder auf `Seite::Beide`; ueber die Grenze zwischen Editor und
/// Ausserhalb reicht keine. Damit sind Ausschluss und Verengung disjunkt, und
/// jedes Paar faellt in genau eine Klasse.
///
/// Bis zum 261005 hiess die Probe `eine_verengung_bleibt_auf_derselben_seite`
/// und verlangte die gleiche Seite; `Eintragsdatei` gegen `Ueberall` ist die erste
/// Verengung, deren weiterer Bereich auf beiden Seiten wirkt.
#[test]
fn eine_verengung_reicht_nie_ueber_die_grenze_der_seiten() {
    let mut verengungen = 0usize;
    for (bereich, _) in jeder_wirkungsbereich_im_quelltext() {
        if let Some(weiter) = bereich.weiter() {
            verengungen += 1;
            assert!(
                weiter.seite() == bereich.seite() || weiter.seite() == Seite::Beide,
                "{bereich:?} verengt {weiter:?} ueber die Grenze der Seiten"
            );
            assert_ne!(
                bereich.seite(),
                Seite::Beide,
                "{bereich:?} wirkt auf beiden Seiten und kann nichts verengen"
            );
            assert!(bereich.verengt(weiter));
            assert!(!weiter.verengt(bereich), "die Verengung ist gerichtet");
            assert!(!bereich.schliesst_aus(weiter));
        }
    }
    assert!(verengungen > 0, "kein Bereich verengt einen anderen");
    assert_eq!(
        Wirkungsbereich::Bildfolge.weiter(),
        Some(Wirkungsbereich::Dateifenster)
    );
    assert_eq!(
        Wirkungsbereich::Eintragsdatei.weiter(),
        Some(Wirkungsbereich::Ueberall)
    );
}

/// C3.7, C3.8 und C4: die Auslieferung teilt `cmd+up` und `return`, und der
/// Nachschlag nennt die engere zuerst, obwohl sie in der Datei spaeter steht.
#[test]
fn die_auslieferung_teilt_cmd_up_und_return_mit_der_bildfolge() {
    let belegung = Belegung::auslieferung();
    assert!(belegung.konflikte().is_empty());
    for (kombination, engere, weitere) in [
        ("cmd+up", "bild_zurueck", "ordner_aufwaerts"),
        ("return", "zum_bild", "mit_standardprogramm_oeffnen"),
    ] {
        let Nachschlag::Geteilt(erste, zweite) =
            belegung.nachschlag(kombi(kombination).tastendruck())
        else {
            panic!("{kombination} ergibt keinen geteilten Nachschlag");
        };
        assert_eq!(erste.kennung(), engere, "{kombination}");
        assert_eq!(zweite.kennung(), weitere, "{kombination}");
    }
    let Nachschlag::Funktion(vor) = belegung.nachschlag(kombi("cmd+down").tastendruck()) else {
        panic!("cmd+down gehoert nicht genau einer Funktion");
    };
    assert_eq!(vor.kennung(), "bild_vor");
}

/// Die zwei Teilungen vom 261005 (Nutzerauftrag vom selben Tag): das nackte
/// `delete` gehoert dem Papierkorb im Dateifenster und dem Loeschen in den
/// Eintragstabellen, ein Ausschluss in der Reihenfolge der Datei; `cmd+n`
/// gehoert dem Anlegen vor einer Eintragsdatei und „Fenster einblenden“, eine
/// Verengung mit der engeren zuerst, obwohl sie in der Datei spaeter steht.
/// Die Wege von vorher bleiben: `shift+cmd+delete` und `shift+cmd+return`
/// gehoeren je einer Funktion, ebenso `cmd+delete` und `f8`.
#[test]
fn die_auslieferung_teilt_delete_und_cmd_n_mit_den_eintragsbefehlen() {
    let belegung = Belegung::auslieferung();
    assert!(belegung.konflikte().is_empty());
    for (kombination, erste_kennung, zweite_kennung) in [
        ("delete", "in_papierkorb", "eintrag_loeschen"),
        ("cmd+n", "eintrag_hinzufuegen", "fenster_einblenden"),
    ] {
        let Nachschlag::Geteilt(erste, zweite) =
            belegung.nachschlag(kombi(kombination).tastendruck())
        else {
            panic!("{kombination} ergibt keinen geteilten Nachschlag");
        };
        assert_eq!(erste.kennung(), erste_kennung, "{kombination}");
        assert_eq!(zweite.kennung(), zweite_kennung, "{kombination}");
    }
    assert!(
        Kommando::InPapierkorb
            .wirkungsbereich()
            .schliesst_aus(Kommando::EintragLoeschen.wirkungsbereich())
    );
    assert!(
        Kommando::EintragHinzufuegen
            .wirkungsbereich()
            .verengt(Kommando::FensterEinblenden.wirkungsbereich())
    );
    for (kombination, kennung) in [
        ("shift+cmd+delete", "eintrag_loeschen"),
        ("shift+cmd+return", "eintrag_hinzufuegen"),
        ("cmd+delete", "in_papierkorb"),
        ("f8", "in_papierkorb"),
    ] {
        let Nachschlag::Funktion(funktion) = belegung.nachschlag(kombi(kombination).tastendruck())
        else {
            panic!("{kombination} gehoert nicht genau einer Funktion");
        };
        assert_eq!(funktion.kennung(), kennung, "{kombination}");
    }
    // Das Loeschen und das Bearbeiten verengen nichts: ihre Kombinationen
    // teilen sie mit keinem Befehl von `Ueberall`.
    assert!(nutzerbelegung_mit(&[("eintrag_loeschen", "esc")]).is_err());
}

/// `opt+cmd+e` teilen seit dem 261029 „Im Terminal bearbeiten“ und „Editor
/// schließen“, als Ausschluss (Schritt 4a des Plans
/// `261029-0920-plan-datei-im-terminal-mit-vim-und-sudo-e-oeffnen.md`): der
/// eine wirkt allein im Dateifenster, der andere allein im Editor. Bei einem
/// Ausschluss nennt der Nachschlag die zwei in der Reihenfolge der Datei, und
/// `im_terminal_bearbeiten` steht dort beim Terminal und damit vor
/// `editor_schliessen`. `opt+shift+cmd+e` bleibt unbelegt.
#[test]
fn die_auslieferung_teilt_opt_cmd_e_zwischen_terminal_und_editor() {
    let belegung = Belegung::auslieferung();
    assert!(belegung.konflikte().is_empty());
    let Nachschlag::Geteilt(erste, zweite) = belegung.nachschlag(kombi("opt+cmd+e").tastendruck())
    else {
        panic!("opt+cmd+e ergibt keinen geteilten Nachschlag");
    };
    assert_eq!(erste.kennung(), "im_terminal_bearbeiten");
    assert_eq!(zweite.kennung(), "editor_schliessen");
    assert!(
        Kommando::ImTerminalBearbeiten
            .wirkungsbereich()
            .schliesst_aus(Kommando::EditorSchliessen.wirkungsbereich())
    );
    assert!(
        matches!(
            belegung.nachschlag(kombi("opt+shift+cmd+e").tastendruck()),
            Nachschlag::Unbelegt
        ),
        "opt+shift+cmd+e ist belegt"
    );
}

/// `opt+return` teilen „Verbindung herstellen“ in der Leiste und „Verbindung
/// aus secrets.txt herstellen“ in der Tabelle der Geheimnisse, als Ausschluss
/// in der Reihenfolge der Datei. An der Reihenfolge haengt, welcher der zwei
/// im Menue das Kuerzel zeigt.
#[test]
fn die_auslieferung_teilt_opt_return_zwischen_leiste_und_geheimnistabelle() {
    let belegung = Belegung::auslieferung();
    assert!(belegung.konflikte().is_empty());
    let Nachschlag::Geteilt(erste, zweite) = belegung.nachschlag(kombi("opt+return").tastendruck())
    else {
        panic!("opt+return ergibt keinen geteilten Nachschlag");
    };
    assert_eq!(erste.kennung(), "verbindung_herstellen");
    assert_eq!(zweite.kennung(), "verbindung_aus_eintrag");
    assert_eq!(
        Kommando::VerbindungAusEintrag.wirkungsbereich(),
        Wirkungsbereich::Geheimnistabelle
    );
    assert!(
        Kommando::VerbindungHerstellen
            .wirkungsbereich()
            .schliesst_aus(Wirkungsbereich::Geheimnistabelle)
    );
}

/// C3.8: zwei Funktionen der Bildfolge auf einer Kombination bleiben ein
/// Konflikt, ebenso drei Funktionen desselben Zustellers, die sich paarweise
/// vertragen (Editor, Dateifenster, Bildfolge): mehr als zwei traegt keine
/// Kombination.
#[test]
fn die_verengung_laesst_hoechstens_zwei_zu() {
    let Err(Belegungsfehler::Konflikt(konflikt)) = nutzerbelegung_mit(&[("bild_vor", "cmd+up")])
    else {
        panic!("cmd+up auf zwei Befehlen der Bildfolge ist kein Konflikt");
    };
    assert_eq!(konflikt.bewerber.kennung, "bild_zurueck");

    let Err(Belegungsfehler::Konflikt(konflikt)) = nutzerbelegung_mit(&[("pin_aendern", "cmd+up")])
    else {
        panic!("cmd+up auf drei Funktionen ist kein Konflikt");
    };
    assert_eq!(konflikt.andere.kennung, "ordner_aufwaerts");
    assert_eq!(konflikt.bewerber.kennung, "pin_aendern");

    // Die Bildfolge verengt allein das Dateifenster und nicht den Navigator.
    assert!(nutzerbelegung_mit(&[("bild_vor", "up")]).is_err());
}

/// Die Umbelegung folgt derselben Regel: `zuweisen` laesst eine Kombination
/// des Dateifensters fuer einen Befehl der Bildfolge zu und weist eine
/// zweite der Bildfolge und eine dritte Funktion ab.
#[test]
fn die_umbelegung_folgt_der_verengung() {
    let mut belegung = Belegung::auslieferung();
    assert_eq!(belegung.zuweisen("bild_vor", kombi("left")), Ok(()));
    assert!(belegung.konflikte().is_empty());
    let Nachschlag::Geteilt(erste, zweite) = belegung.nachschlag(kombi("left").tastendruck())
    else {
        panic!("left ergibt keinen geteilten Nachschlag");
    };
    assert_eq!(
        (erste.kennung(), zweite.kennung()),
        ("bild_vor", "ordner_aufwaerts"),
        "die engere zuerst, obwohl sie in der Datei spaeter steht"
    );

    let Err(Zuweisungsfehler::Konflikt(konflikt)) =
        Belegung::auslieferung().zuweisen("bild_vor", kombi("cmd+up"))
    else {
        panic!("cmd+up an einen zweiten Befehl der Bildfolge lieferte keinen Konflikt");
    };
    assert_eq!(konflikt.andere.kennung, "bild_zurueck");
    let Err(Zuweisungsfehler::Konflikt(konflikt)) =
        Belegung::auslieferung().zuweisen("pin_aendern", kombi("cmd+up"))
    else {
        panic!("cmd+up an eine dritte Funktion lieferte keinen Konflikt");
    };
    assert_eq!(konflikt.andere.kennung, "ordner_aufwaerts");
}

// ---------------------------------------------------------------------------
// Die Befehlsnamen aus der Sprachtabelle (C3 des Spec
// `261001-0735_*_spec-oberflaeche-lokalisierbar-deutsch-und-franzoesisch.md`)
// ---------------------------------------------------------------------------
//
// Der Uebersetzer haelt, dass jedes Kommando und jede zugestellte Funktion in
// jeder Sprache einen Namen hat: `kommandoname` und `zugestellt_name` sind je
// Sprache ein `match` ohne Auffangzweig. Was er nicht haelt, halten die Proben
// hier: die Verbindung der Aufzaehlung `Zugestellt` zu ihren Kennungen, die
// Verbindung beider Aufzaehlungen zur Auslieferungsbelegung, und je Sprache
// die Eindeutigkeit, die Nichtleere und die Tabellentauglichkeit der Namen.
// Die Sprachen werden ueber `Funktion::name_in` mit ausdruecklicher Sprache
// gefragt, weil `geltende()` in `cargo test` immer Deutsch ist.

/// Jede Variante von [`Zugestellt`] steht genau einmal in
/// [`Zugestellt::KENNUNGEN`], und jeder Eintrag der Liste benennt eine
/// Variante; nach dem Vorbild von
/// [`jede_variante_von_kommando_steht_genau_einmal_in_kennungen`], aus
/// demselben Grund: ohne Zeile dort uebersetzt die Variante, laesst sich aber
/// in keiner Belegung an eine Taste binden.
#[test]
fn jede_variante_von_zugestellt_steht_genau_einmal_in_kennungen() {
    let varianten = varianten_der_aufzaehlung("krk-core/src/tasten/belegung.rs", "Zugestellt");
    let gefuehrt: Vec<String> = Zugestellt::KENNUNGEN
        .into_iter()
        .map(|(zugestellt, _)| format!("{zugestellt:?}"))
        .collect();

    let daneben: Vec<String> = varianten
        .iter()
        .map(|name| (name, gefuehrt.iter().filter(|zeile| *zeile == name).count()))
        .filter(|(_, zahl)| *zahl != 1)
        .map(|(name, zahl)| format!("{name} ({zahl}-mal)"))
        .collect();
    assert!(
        daneben.is_empty(),
        "diese Varianten von Zugestellt stehen nicht genau einmal in KENNUNGEN: {}",
        daneben.join(", ")
    );

    let ueberzaehlig: Vec<&str> = gefuehrt
        .iter()
        .filter(|zeile| !varianten.contains(zeile))
        .map(String::as_str)
        .collect();
    assert!(
        ueberzaehlig.is_empty(),
        "diese Eintraege von KENNUNGEN benennen keine Variante der Aufzaehlung: {}",
        ueberzaehlig.join(", ")
    );

    for (zugestellt, kennung) in Zugestellt::KENNUNGEN {
        assert_eq!(Zugestellt::aus_kennung(kennung), Some(zugestellt));
        assert_eq!(zugestellt.kennung(), kennung);
        assert_eq!(
            Kommando::aus_kennung(kennung),
            None,
            "{kennung} ist zugleich ein Kommando und eine zugestellte Funktion"
        );
    }
}

/// Jede `id` der Auslieferungsbelegung loest sich zu einem
/// [`Funktionsschluessel`] auf, und zwar zu dem, den die gebaute Funktion
/// traegt.
///
/// Dass es so ist, haelt schon der Bau der Auslieferung, der eine Kennung
/// ohne Schluessel abweist; die Probe sagt es mit Namen, statt den
/// `LazyLock` abbrechen zu lassen.
#[test]
fn jede_funktion_der_auslieferung_hat_einen_schluessel() {
    let belegung = Belegung::auslieferung();
    let ids: Vec<String> = toml::from_str::<toml::Value>(belegung::AUSLIEFERUNGSTEXT)
        .expect("gueltiges TOML")
        .get("funktion")
        .and_then(toml::Value::as_array)
        .expect("die Auslieferung fuehrt [[funktion]]-Bloecke")
        .iter()
        .map(|block| {
            block
                .get("id")
                .and_then(toml::Value::as_str)
                .expect("jeder Block traegt eine id")
                .to_owned()
        })
        .collect();
    assert_eq!(ids.len(), belegung.funktionen().len());
    for id in &ids {
        let schluessel = Funktionsschluessel::aus_kennung(id).unwrap_or_else(|| {
            panic!("die Auslieferung fuehrt {id}, aber kein Schluessel kennt es")
        });
        assert_eq!(schluessel.kennung(), id);
        let funktion = belegung
            .funktion(id)
            .unwrap_or_else(|| panic!("die gebaute Belegung fuehrt {id} nicht"));
        assert_eq!(funktion.schluessel(), schluessel);
    }
}

/// Die Umkehrung: jede Kennung aus [`Kommando::KENNUNGEN`] und
/// [`Zugestellt::KENNUNGEN`] steht in der Auslieferungsbelegung, mit dem
/// Zusteller, den ihre Art verlangt.
#[test]
fn jede_kennung_beider_listen_steht_in_der_auslieferung() {
    let belegung = Belegung::auslieferung();
    for (kommando, kennung) in Kommando::KENNUNGEN {
        let funktion = belegung
            .funktion(kennung)
            .unwrap_or_else(|| panic!("{kommando:?} nennt {kennung}, die Auslieferung nicht"));
        assert_eq!(
            funktion.schluessel(),
            Funktionsschluessel::Kommando(kommando)
        );
        assert_eq!(funktion.gehalten_von(), None, "{kennung} wird zugestellt");
    }
    for (zugestellt, kennung) in Zugestellt::KENNUNGEN {
        let funktion = belegung
            .funktion(kennung)
            .unwrap_or_else(|| panic!("{zugestellt:?} nennt {kennung}, die Auslieferung nicht"));
        assert_eq!(
            funktion.schluessel(),
            Funktionsschluessel::Zugestellt(zugestellt)
        );
        assert_eq!(
            funktion.gehalten_von(),
            Some("menue"),
            "{kennung} traegt in der Auslieferung keinen Zusteller"
        );
        assert_eq!(funktion.kommando(), None);
    }
    assert_eq!(
        Kommando::KENNUNGEN.len() + Zugestellt::KENNUNGEN.len(),
        belegung.funktionen().len(),
        "die Auslieferung fuehrt Funktionen, die in keiner der zwei Listen stehen"
    );
}

/// Je Sprache tragen keine zwei Funktionen der Auslieferung denselben Namen.
///
/// Die Belegungsansicht sucht im Namen und meldet Konflikte mit ihm; zwei
/// gleiche Namen liessen den Nutzer raten, welche Funktion gemeint ist. Der
/// Uebersetzer sieht das nicht, denn zwei Zweige duerfen dieselbe Zeichenkette
/// liefern. Die Erweiterung der Eindeutigkeitsprobe, die
/// `krk-ui/src/belegungsmodell.rs` fuer die geltende Sprache fuehrt, auf alle
/// drei.
#[test]
fn keine_zwei_funktionen_tragen_in_einer_sprache_denselben_namen() {
    let belegung = Belegung::auslieferung();
    for sprache in Sprache::ALLE {
        let funktionen = belegung.funktionen();
        for (stelle, eine) in funktionen.iter().enumerate() {
            for andere in funktionen.iter().skip(stelle + 1) {
                assert_ne!(
                    eine.name_in(sprache),
                    andere.name_in(sprache),
                    "{} und {} heissen in {} beide {:?}",
                    eine.kennung(),
                    andere.kennung(),
                    sprache.kennung(),
                    eine.name_in(sprache)
                );
            }
        }
    }
}

/// Je Sprache ist kein Name leer, und keiner traegt einen senkrechten Strich.
///
/// Dieselben zwei Zusagen, die
/// [`keine_beschriftung_ist_leer_oder_traegt_einen_senkrechten_strich`] fuer
/// die Wirkungsbereiche haelt, und aus demselben Grund: die Markdown-Ausgabe
/// maskiert ein `|` zwar, die Probe haelt, dass sie es nicht muss, und eine
/// leere Zelle waere in der Datei die Auskunft „hier ist nichts“.
#[test]
fn kein_funktionsname_ist_leer_oder_traegt_einen_senkrechten_strich() {
    for sprache in Sprache::ALLE {
        for funktion in Belegung::auslieferung().funktionen() {
            let name = funktion.name_in(sprache);
            assert!(
                !name.trim().is_empty(),
                "{} traegt in {} einen leeren Namen",
                funktion.kennung(),
                sprache.kennung()
            );
            assert!(
                !name.contains('|'),
                "{} traegt in {} einen senkrechten Strich: {name}",
                funktion.kennung(),
                sprache.kennung()
            );
        }
    }
}

/// Der deutsche Name ist der aus `name()` ohne `festlegen`, und `name_in`
/// antwortet je Sprache aus derselben Tabelle wie `sprache::funktionsname`.
#[test]
fn der_name_ohne_sprache_ist_der_deutsche_und_name_in_folgt_der_tabelle() {
    for funktion in Belegung::auslieferung().funktionen() {
        assert_eq!(funktion.name(), funktion.name_in(Sprache::De));
        for sprache in Sprache::ALLE {
            assert_eq!(
                funktion.name_in(sprache),
                sprache.funktionsname(funktion.schluessel())
            );
        }
    }
}

/// Eine Nutzerdatei ohne das Feld `name` laedt ohne Fehler und ohne Meldung,
/// und die Funktion traegt den Namen aus der Tabelle; die Auslieferungsfassung
/// fuehrt das Feld seit Schritt 6 des Plans nicht mehr, und eine eigene Datei
/// darf es ebenso auslassen.
#[test]
fn eine_nutzerdatei_ohne_name_laedt_ohne_fehler_und_ohne_meldung() {
    let ordner = Pruefordner::neu("ohne-name");
    let ablage = ablage_mit(
        &ordner,
        r#"
[[funktion]]
id = "kopieren"
tasten = ["ctrl+c"]
"#,
    );

    let geladen = geladene_belegung(&ablage);

    assert!(
        !geladen.ist_ersetzt(),
        "eine Nutzerdatei ohne name wurde durch die Auslieferung ersetzt"
    );
    let funktion = geladen
        .wert
        .funktion("kopieren")
        .expect("die geladene Belegung fuehrt kopieren");
    assert_eq!(funktion.tasten(), [kombi("ctrl+c")]);
    assert_eq!(
        funktion.name(),
        Belegung::auslieferung()
            .funktion("kopieren")
            .expect("die Auslieferung fuehrt kopieren")
            .name()
    );
}

/// Nach `sichern` traegt die geschriebene Datei an jeder Funktion `name` mit
/// dem Namen der geltenden Sprache, obwohl das Einlesen das Feld nie liest:
/// die Datei bleibt lesbar, wenn der Nutzer sie ueber „Tastaturdefinition
/// oeffnen“ ansieht (C3).
#[test]
fn nach_dem_sichern_traegt_jede_funktion_name_in_der_geltenden_sprache() {
    let ordner = Pruefordner::neu("name-gesichert");
    let ablage =
        Ablage::oeffnen(Ablageort::an(ordner.pfad())).expect("die Ablage laesst sich oeffnen");
    let belegung = Belegung::auslieferung();
    belegung_sichern(&ablage, &belegung);

    let geschrieben: toml::Value = toml::from_str(
        &fs::read_to_string(ablage.pfad(Datei::Belegung)).expect("keymap.toml laesst sich lesen"),
    )
    .expect("die geschriebene Datei ist gueltiges TOML");
    let bloecke = geschrieben
        .get("funktion")
        .and_then(toml::Value::as_array)
        .expect("die geschriebene Datei fuehrt [[funktion]]-Bloecke");
    assert_eq!(bloecke.len(), belegung.funktionen().len());
    for block in bloecke {
        let id = block
            .get("id")
            .and_then(toml::Value::as_str)
            .expect("jeder Block traegt eine id");
        let name = block.get("name").and_then(toml::Value::as_str);
        assert_eq!(
            name,
            Some(
                belegung
                    .funktion(id)
                    .expect("die Kennung ist bekannt")
                    .name()
            ),
            "{id} traegt in der geschriebenen Datei nicht den Namen der geltenden Sprache"
        );
    }
}

/// Genau diese Kommandos brauchen einen lokalen Ort oder einen, in den KRK
/// schreiben darf, und keines sonst (Entscheidung 13 des Plans der
/// sftp-Ordner, E14 des Plans der Archive).
///
/// Der Kern sagt, welcher Befehl seinen Gegenstand als lokalen Pfad aus dem
/// aktiven Dateifenster nimmt; ausgegraut wird in `krk-ui`. Die Liste steht
/// ausgeschrieben, damit ein weiteres `Lokal` bewusst hier landet. Die
/// Vollstaendigkeit ueber alle Kommandos haelt der Uebersetzer, denn
/// `Kommando::ortsbedarf` verzweigt ohne Auffangzweig; diese Probe haelt die
/// Zuordnung.
#[test]
fn genau_diese_kommandos_brauchen_einen_lokalen_ort() {
    use krk_core::tasten::Ortsbedarf;

    const LOKAL: [Kommando; 9] = [
        Kommando::TerminalOeffnen,
        Kommando::ImTerminalBearbeiten,
        Kommando::MitStandardprogrammOeffnen,
        Kommando::OrdnerpfadKopieren,
        Kommando::EintragspfadKopieren,
        Kommando::Bearbeiten,
        Kommando::TiefeSucheUmschalten,
        Kommando::InhaltssucheUmschalten,
        Kommando::UmbenennenStapel,
    ];
    const LOKAL_IM_DATEIFENSTER: [Kommando; 3] = [
        Kommando::Teilen,
        Kommando::LesezeichenAnlegen,
        Kommando::EditorRundweg,
    ];
    // Seit den Archiven (E14 des Plans der Archive): sie schreiben in den
    // angezeigten Ordner oder entfernen aus ihm und sind in einem Archiv, das
    // allein lesbar ist, ausgegraut. Lokal und fern sagt der Wert dasselbe
    // wie `Ueberall`; die Antworten dort haelt `krk-ui`.
    const BESCHREIBBAR: [Kommando; 5] = [
        Kommando::Verschieben,
        Kommando::InPapierkorb,
        Kommando::OrdnerAnlegen,
        Kommando::DateiAnlegen,
        Kommando::Umbenennen,
    ];
    // Seit dem 261019: an einem fernen Ort ausgegraut, im Archiv nicht.
    const NICHT_FERN: [Kommando; 1] = [Kommando::ZwischenablageSpringen];
    for (kommando, _) in Kommando::KENNUNGEN {
        let erwartet = if LOKAL.contains(&kommando) {
            Ortsbedarf::Lokal
        } else if LOKAL_IM_DATEIFENSTER.contains(&kommando) {
            Ortsbedarf::LokalImDateifenster
        } else if BESCHREIBBAR.contains(&kommando) {
            Ortsbedarf::Beschreibbar
        } else if NICHT_FERN.contains(&kommando) {
            Ortsbedarf::NichtFern
        } else {
            Ortsbedarf::Ueberall
        };
        assert_eq!(kommando.ortsbedarf(), erwartet, "{kommando:?}");
    }
}

/// Die fuenf Befehle allein der Tabelle einer CSV tragen ihre Bereiche, ihre
/// Kennungen fuehren zu ihnen, und die ausgelieferten Kombinationen treffen je
/// genau sie (E14 des Plans
/// `261018-0822_*_plan-csv-und-tsv-als-tabelle-in-vorschau-und-editor.md`).
/// „Trennzeichen wechseln“ ist ab Werk unbelegt.
#[test]
fn die_trenntextbefehle_tragen_ihre_bereiche_und_ihre_tasten() {
    for (kommando, kennung, bereich, tasten) in [
        (
            Kommando::TrenntextZeileEinfuegen,
            "trenntext_zeile_einfuegen",
            Wirkungsbereich::Trenntext,
            &["opt+cmd+return"][..],
        ),
        (
            Kommando::TrenntextSpalteEinfuegen,
            "trenntext_spalte_einfuegen",
            Wirkungsbereich::Trenntext,
            &["ctrl+cmd+return"][..],
        ),
        (
            Kommando::TrenntextSpalteAnhaengen,
            "trenntext_spalte_anhaengen",
            Wirkungsbereich::Trenntext,
            &["ctrl+shift+cmd+return"][..],
        ),
        (
            Kommando::TrenntextSpalteLoeschen,
            "trenntext_spalte_loeschen",
            Wirkungsbereich::Trenntext,
            &["ctrl+shift+cmd+delete"][..],
        ),
        (
            Kommando::TrenntextTrennzeichenWechseln,
            "trenntext_trennzeichen_wechseln",
            Wirkungsbereich::Csv,
            &[][..],
        ),
    ] {
        assert_eq!(kommando.wirkungsbereich(), bereich, "{kennung}");
        assert_eq!(
            kommando.wirkungsbereich().seite(),
            Seite::Editor,
            "{kennung}"
        );
        assert_eq!(Kommando::aus_kennung(kennung), Some(kommando));
        let belegung = Belegung::auslieferung();
        let funktion = belegung
            .funktion(kennung)
            .unwrap_or_else(|| panic!("die Auslieferung kennt {kennung} nicht"));
        let erwartet: Vec<Kombination> = tasten
            .iter()
            .map(|taste| Kombination::lesen(taste).expect("gueltige Schreibweise"))
            .collect();
        assert_eq!(funktion.tasten(), erwartet.as_slice(), "{kennung}");
        for kombination in erwartet {
            let getroffen = getroffene(belegung.nachschlag(kombination.tastendruck()));
            assert_eq!(
                getroffen
                    .iter()
                    .map(|funktion| funktion.kommando())
                    .collect::<Vec<_>>(),
                [Some(kommando)],
                "{kennung} teilt seine Kombination mit niemandem"
            );
        }
    }
}

/// Die neuen Kombinationen der Tabelle einer CSV tragen ab Werk keinen
/// Konflikt: die Konflikterkennung der Auslieferung bleibt leer (E14).
#[test]
fn die_neuen_kombinationen_tragen_ab_werk_keinen_konflikt() {
    let belegung = Belegung::auslieferung();
    assert!(
        belegung.konflikte().is_empty(),
        "die Auslieferung traegt Konflikte: {:?}",
        belegung.konflikte()
    );
}

/// `cmd+left` und `cmd+right` gehen im Verlauf des Tabs, jede allein, und
/// allein mit dem Fokus im Dateifenster: in jedem Textfeld bleiben sie die
/// Bewegung der Schreibmarke.
#[test]
fn cmd_links_und_cmd_rechts_gehen_im_verlauf_des_tabs() {
    let belegung = Belegung::auslieferung();
    for (taste, kommando) in [
        ("cmd+left", Kommando::OrtZurueck),
        ("cmd+right", Kommando::OrtVor),
    ] {
        assert!(matches!(
            belegung.nachschlag(kombi(taste).tastendruck()),
            Nachschlag::Funktion(funktion) if funktion.kommando() == Some(kommando)
        ));
        assert_eq!(kommando.wirkungsbereich(), Wirkungsbereich::Dateifenster);
        assert_eq!(
            kommando.ortsbedarf(),
            Kommando::OrdnerAufwaerts.ortsbedarf()
        );
    }
}
