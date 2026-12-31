//! Die Menueleiste als Wert, ohne AppKit (C2 der Runde 7).
//!
//! **Keine Zeile AppKit.** Dieses Modul liegt neben `appkit` und nicht darin;
//! es nennt keine `objc2`-Kiste. Was hier entsteht, ist die **Beschreibung**
//! der Leiste: welche Obermenues es gibt, wie sie heissen, welche Eintraege sie
//! tragen, welche Beschriftung und welche Kombination jeder Eintrag bekommt und
//! wer ihn ausfuehrt. `super::appkit::menue` setzt diese Beschreibung danach
//! in `NSMenu` und `NSMenuItem` um und tut sonst nichts mehr.
//!
//! ```text
//!   Belegung ──> belegungsmodell::nach_bereichen ──> aufbau() ──> Vec<Obermenue>
//!                (die eine Gliederung,                             │
//!                 dritter Abnehmer)                                ▼
//!                                                        appkit::menue::hauptmenue
//! ```
//!
//! # Was dieser Zuschnitt kauft
//!
//! Die Menueleiste traegt nach dieser Runde einen Eintrag je Funktion der
//! Belegung statt der zehn von vorher, und ohne
//! dieses Modul waeren sie samt Reihenfolge, Titeln und Kuerzeln allein am
//! laufenden Buendel nachzusehen. `krk-ui` hat kein Bibliotheksziel, und eine
//! Probe, die ein `NSMenu` baut, braucht den Hauptfaden, den `libtest` nicht
//! hergibt. Ein Wert dagegen ist eine gewoehnliche Probe: die Kriterien C2.1 bis
//! C2.4 und C2.9 laufen hier unten ohne Fenster durch.
//!
//! # Eine Gliederung, drei Abnehmer
//!
//! [`aufbau`] fragt [`belegungsmodell::nach_bereichen`] und keine eigene
//! Ordnung. Es ist damit deren **dritter** Abnehmer neben der Belegungsansicht
//! und der Markdown-Ausgabe der Runde 3 (C2.2). Je besetztem
//! [`Funktionsbereich`] entsteht ein Obermenue, in der Reihenfolge von
//! [`Funktionsbereich::ALLE`], mit dem Titel aus
//! [`Funktionsbereich::name`] (C2.3); innerhalb eines Bereichs bleibt die
//! Reihenfolge von `resources/default-keymap.toml` erhalten.
//!
//! Dass diese Folge mit „Anwendung" beginnt und mit „Fenster" endet und dass
//! das Obermenue der Textbefehle „Bearbeiten" heisst, ist die Leistung von
//! [`Funktionsbereich`] selbst und keine Tabelle hier. Der Grund steht dort;
//! eine zweite Ordnung neben ihr waere genau die Verdopplung, die diese Runde
//! einspart.
//!
//! # Drei Sorten Eintrag, und wer sie ausfuehrt
//!
//! - **[`Eintrag::Befehl`]** traegt ein [`Kommando`] und laeuft ueber
//!   `Anwendungsdelegierter::kommando_ausfuehren`, also ueber denselben einen
//!   Ausfuehrungsweg wie der Tastendruck (C2.14). Sein Kommando steht am
//!   `NSMenuItem` im `tag`; die Uebersetzung dorthin und zurueck macht
//!   `super::appkit::menue` und nicht dieses Modul, denn `tag` ist ein
//!   AppKit-Begriff.
//! - **[`Eintrag::Textbefehl`]** traegt statt eines Kommandos den Namen eines
//!   Selektors und laeuft ueber die Antwortkette (C2.8). Es sind genau die
//!   Funktionen mit `gehalten_von = "menue"`, und die Zuordnung ihrer
//!   Kennungen zu den Selektoren steht als [`ZUSTELLER`] an dieser einen
//!   Stelle; sie hat bis zur Runde 7 im Programmtext von `hauptmenue` gestanden
//!   und steht dort nicht mehr daneben. **Der Variantenname sagt seit dem
//!   260907 weniger, als er verspricht**: `filter_einfuegen` ist zugestellt und
//!   kein Textbefehl, und sein Selektor kommt von KRK und nicht von AppKit.
//!   Der Doc-Kommentar von [`ZUSTELLER`] trennt die zwei Sorten; die Variante
//!   heisst weiter so, weil sie die **Zustellung** benennt und nicht den
//!   Gegenstand.
//! - **[`Eintrag::Sonderposten`]** ist ein benannter Zusatz, der in keiner
//!   Belegung steht. Es sind zwei, beide im Anwendungsmenue und beide bewusst
//!   ohne Kennung und ohne Kuerzel: „Über KRK" ganz oben, das den
//!   Standard-Ueber-Dialog von AppKit oeffnet (C5.1), und „Tastenbelegung
//!   als Markdown sichern" ueber dem Beenden (C2.9). Beide tragen einen
//!   Selektor, und **beantwortet werden sie nicht an derselben Stelle**: der
//!   der Markdown-Ausgabe beim Anwendungsdelegierten, der des Ueber-Eintrags
//!   eine Station davor bei `NSApplication`.
//!
//! Dazu [`Eintrag::Trenner`]. Die Aufzaehlung ist **vollstaendig und ohne
//! Auffangzweig**: eine neue Sorte haelt den Bau in der Umsetzung an, statt
//! dort stillschweigend zu verschwinden.
//!
//! # Zwei Funktionen auf einer Kombination, und nur ein Kuerzel
//!
//! Eine Menueleiste vertraegt dieselbe Tastenentsprechung nicht zweimal: AppKit
//! nimmt sie dem spaeter stehenden Eintrag still weg. Ausgeliefert faellt das
//! bei `cmd+a` und seit dem 260907 bei `cmd+f` an; eine Zahl steht hier nicht,
//! weil die naechste Doppelung sie falsch machte. Wer die Kombination behaelt
//! und warum, steht an [`zugestellte_kuerzel`]; kurz: der Zusteller, weil ein
//! Befehl von KRK ohnehin ueber den Ereignisabgriff erreichbar bleibt und eine
//! zugestellte Funktion nicht.
//!
//! **Seit dem 260926 koennen auch zwei Befehle des Ereignisabgriffs eine
//! Kombination tragen**, wenn ihre Wirkungsbereiche einander ausschliessen
//! (Modulkopf von `krk_core::tasten::belegung`). Dann behaelt der Befehl das
//! Kuerzel, der in der Leiste frueher steht; die Rechnung steht an
//! [`fruehere_behalten_das_kuerzel`].
//!
//! **Ein Befehl auf `cmd+left` oder `cmd+right` zeigt kein Kuerzel**, auch wenn
//! ihn niemand teilt; der Grund steht an [`gehoert_der_schreibmarke`].
//!
//! # Was diese Runde am sichtbaren Menue aendert, ohne es zu wollen
//!
//! Die Reihenfolge innerhalb eines Obermenues kommt jetzt aus der
//! Belegungsdatei. Im Menue „Bearbeiten" stehen „Rueckgaengig" und
//! „Wiederholen" deshalb **unter** den vier Zwischenablage-Befehlen und nicht
//! mehr darueber, und der Trenner zwischen beiden Gruppen faellt weg — das
//! Modell fuehrt allein die zwei Trenner des Anwendungsmenues, den unter dem
//! Ueber-Eintrag und den ueber dem Beenden. Beides ist die
//! Folge davon, dass die Gliederung die eine Quelle ist, und beides ist am
//! billigsten in `resources/default-keymap.toml` zu beheben, nicht hier.
//! Gemeldet als
//! `issues/260813-0420_*_das-menue-bearbeiten-verliert-seine-mac-uebliche-reihenfolge-und-seinen-trenner.md`.

use core::ffi::CStr;

use krk_core::sprache::{Text, text};
use krk_core::tasten::{Belegung, Funktion, Kombination, Kommando, ModMaske};

use crate::belegungsmodell::{self, Funktionsbereich};

/// Die Kennung des Befehls, ueber dem der Markdown-Eintrag steht.
///
/// „Beenden" liegt auf dem Mac unten im Anwendungsmenue; der Sonderposten und
/// sein Trenner schieben sich davor. Fuehrt die Belegung diese Kennung nicht,
/// haengt der Sonderposten ans Ende des Anwendungsmenues, statt zu
/// verschwinden.
const BEENDEN: &str = "beenden";

/// Die Beschriftung des Markdown-Sonderpostens (C1 der Runde 3), als
/// Schluessel der Sprachtabelle; der Wortlaut kommt in der geltenden Sprache.
const MARKDOWN_BESCHRIFTUNG: Text = Text::MenueTastenbelegungAlsMarkdown;

/// Der Selektor, den der Anwendungsdelegierte fuer den Markdown-Sonderposten
/// fuehrt.
const MARKDOWN_SELEKTOR: &CStr = c"tastenbelegungSichern:";

/// Die Beschriftung des Ueber-Sonderpostens (C5.1), als Schluessel der
/// Sprachtabelle.
///
/// Die Mac-Gewohnheit setzt diesen Eintrag ganz oben ins Anwendungsmenue, so
/// wie sie das Beenden nach unten setzt.
const UEBER_BESCHRIFTUNG: Text = Text::MenueUeberKrk;

/// Der Selektor, den die Antwortkette fuer den Ueber-Sonderposten beantwortet.
///
/// **Er steht an `NSApplication` und nicht am Anwendungsdelegierten.** AppKit
/// baut daraus den Standard-Ueber-Dialog und liest, was darin steht, aus der
/// `Info.plist` des Buendels; KRK stellt weder eine eigene Flaeche noch einen
/// eigenen Inhalt daneben (C5.3, C5.4).
const UEBER_SELEKTOR: &CStr = c"orderFrontStandardAboutPanel:";

/// Die vom Menue zugestellten Funktionen mit ihrem Selektor.
///
/// **Die eine Zuordnung, und sie ist ein Wert und kein Programmtext.** Bis zur
/// Runde 7 stand sie als sechs `sel!`-Literale mitten im Aufbau des Menues und
/// war damit weder aufzaehlbar noch ohne Fenster pruefbar. Eine Zahl steht in
/// diesem Doc-Kommentar nicht mehr: sie stand bis zum 260907 auf sechs und ist
/// mit `filter_einfuegen` falsch geworden. Wer sie braucht, liest
/// `ZUSTELLER.len()` oder zaehlt in der Belegungsdatei mit
/// `grep -c 'gehalten_von = "menue"' resources/default-keymap.toml`.
///
/// Es sind genau die Funktionen, die `resources/default-keymap.toml` mit
/// `gehalten_von = "menue"` fuehrt und die deshalb kein [`Kommando`] tragen: wo
/// sie wirken, entscheidet die Antwortkette von AppKit und nicht KRK.
///
/// **Seit dem 260907 sind es zwei Sorten, und die zweite hat genau ein
/// Mitglied.** Die sechs Textbefehle des Menues „Bearbeiten" tragen einen
/// Selektor **von AppKit**; welche Klasse jeden von ihnen beantwortet, ist
/// gemessen und steht im Modulkopf von `super::appkit::menue`.
/// `filter_einfuegen` dagegen traegt einen Selektor, den **KRK selbst fuehrt**:
/// `filterEinfuegen:` beantwortet allein der Anwendungsdelegierte, keine
/// AppKit-Klasse kennt ihn, und die Messtafel jenes Modulkopfs sagt ueber ihn
/// deshalb nichts. Zugestellt wird er trotzdem vom Menue und nicht vom
/// Ereignisabgriff, denn `cmd+f` gehoert dort schon `editor_suchen`
/// (Nutzerentscheid vom 260907-2009,
/// `circles/260828-1041-dateilistenfilter-nimmt-eingaben-per-paste/decisions/260828-1041_*_was-tut-cmd-v-mit-einem-dateiverweis-sobald-die-dateizwischenablage-gebaut-ist.md`).
const ZUSTELLER: [(&str, &CStr); 7] = [
    ("text_ausschneiden", c"cut:"),
    ("text_kopieren", c"copy:"),
    ("text_einfuegen", c"paste:"),
    ("text_alles_auswaehlen", c"selectAll:"),
    ("text_rueckgaengig", c"undo:"),
    ("text_wiederholen", c"redo:"),
    ("filter_einfuegen", c"filterEinfuegen:"),
];

/// Ein Obermenue der Leiste: ein [`Funktionsbereich`] mit seinen Eintraegen.
///
/// Der Titel des **ersten** wirkt nicht: macOS ersetzt ihn durch den Namen aus
/// der `Info.plist`. Er steht trotzdem da, weil er in der Belegungsansicht und
/// in der Markdown-Ausgabe wirkt und diese Runde keine zweite Namensliste
/// aufmacht.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Obermenue<'a> {
    /// Die Aufschrift, aus [`Funktionsbereich::name`].
    pub titel: &'static str,
    /// Die Eintraege, in der Reihenfolge der Belegungsdatei.
    pub eintraege: Vec<Eintrag<'a>>,
}

/// Ein Eintrag eines Obermenues.
///
/// **Vollstaendig und ohne Auffangzweig.** Die Umsetzung in
/// `super::appkit::menue` zaehlt jede Sorte auf; eine neue haelt dort den Bau
/// an und erzwingt eine bewusste Einordnung, statt still nicht im Menue zu
/// erscheinen.
///
/// Die Zeichenketten sind geliehen und nicht kopiert: sie stehen in der
/// [`Belegung`], die [`aufbau`] gereicht bekommt, und leben laenger als das
/// Modell. Der Aufbau liegt auf dem Startpfad und damit in der Messstrecke von
/// L4; 162 Zeichenketten je Start waeren dort Arbeit ohne Gegenwert.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Eintrag<'a> {
    /// Ein Befehl von KRK. Sein [`Kommando`] laeuft ueber
    /// `kommando_ausfuehren`, also ueber den einen Ausfuehrungsweg (C2.14).
    ///
    /// `kommando` ist `None` fuer eine benannte Funktion, die diese Runde noch
    /// nicht ausfuehrt. Der Eintrag steht dann ohne Aktion da und ist grau —
    /// eine ehrliche Auskunft, und keine, die den Nutzer ins Leere greifen
    /// laesst. In der Auslieferungsbelegung kommt der Fall nicht vor.
    Befehl {
        /// Die Aufschrift, aus [`Funktion::name`].
        beschriftung: &'a str,
        /// Die Kennung der Funktion, aus [`Funktion::kennung`].
        kennung: &'a str,
        /// Die **erste** Kombination der Funktion, oder keine (C2.4).
        kombination: Option<Kombination>,
        /// Das Kommando, falls diese Runde es ausfuehrt.
        kommando: Option<Kommando>,
    },
    /// Eine vom Menue zugestellte Funktion: Selektor statt Kommando,
    /// Antwortkette statt `kommando_ausfuehren` (C2.8). Welche das sind und
    /// welche zwei Sorten von Selektor darunter liegen, sagt [`ZUSTELLER`].
    Textbefehl {
        /// Die Aufschrift, aus [`Funktion::name`].
        beschriftung: &'a str,
        /// Die Kennung der Funktion, aus [`Funktion::kennung`].
        kennung: &'a str,
        /// Die **erste** Kombination der Funktion, oder keine (C2.4).
        kombination: Option<Kombination>,
        /// Der Selektor aus [`ZUSTELLER`].
        selektor: &'static CStr,
    },
    /// Ein benannter Zusatz, der in keiner Belegung steht: der Ueber-Eintrag
    /// (C5.1) und der Eintrag der Markdown-Ausgabe (C2.9). Ohne Kennung und
    /// ohne Kuerzel.
    Sonderposten {
        /// Die Aufschrift.
        beschriftung: &'static str,
        /// Der Selektor, den die Antwortkette beantwortet.
        ///
        /// **Nicht notwendig der Anwendungsdelegierte**, und bis zur
        /// Titelleisten-Runde stand hier genau das. `tastenbelegungSichern:`
        /// erreicht ihn, weil die Kette bei ihm endet;
        /// `orderFrontStandardAboutPanel:` steht an `NSApplication` und wird
        /// eine Station davor beantwortet. Dieses Feld sagt, **was** gerufen
        /// wird, und nicht, wer antwortet.
        selektor: &'static CStr,
    },
    /// Eine Trennlinie.
    Trenner,
}

/// Die ganze Menueleiste aus einer Belegung.
///
/// **Eine reine Rechnung.** Sie liest die Belegung und sonst nichts; dieselbe
/// Belegung liefert dieselbe Leiste. Aufgerufen wird sie an den zwei Stellen,
/// die das Menue bauen — beim Start und nach einer Aenderung in der
/// Belegungsansicht (C2.11) —, und zwar aus `super::appkit::menue::hauptmenue`.
///
/// Jede Funktion der Belegung bekommt genau einen Eintrag (C2.1); die Zahl
/// steht nirgends im Programmtext, sie ergibt sich aus der Belegung. Ein
/// Bereich ohne Funktion bekommt kein Obermenue — in der Auslieferungsbelegung
/// ist jeder besetzt.
pub fn aufbau(belegung: &Belegung) -> Vec<Obermenue<'_>> {
    let funktionen = belegung.funktionen();
    let zugestellt = zugestellte_kuerzel(belegung);
    let mut leiste: Vec<Obermenue<'_>> = belegungsmodell::nach_bereichen(belegung)
        .into_iter()
        .map(|(bereich, stellen)| {
            let mut eintraege: Vec<Eintrag<'_>> = stellen
                .into_iter()
                .map(|stelle| eintrag(&funktionen[stelle], &zugestellt))
                .collect();
            if bereich == Funktionsbereich::Anwendung {
                ueber_eintrag_einfuegen(&mut eintraege);
                markdownausgabe_einfuegen(&mut eintraege);
            }
            Obermenue {
                titel: bereich.name(),
                eintraege,
            }
        })
        .collect();
    fruehere_behalten_das_kuerzel(&mut leiste);
    leiste
}

/// Nimmt einem Befehl das Kuerzel, das ein frueher in der Leiste stehender
/// Befehl schon traegt.
///
/// **Die Regel, die AppKit ohnehin anwendet, als Rechnung im Modell
/// ausgeschrieben**: zwei gleiche Tastenentsprechungen in einer Leiste
/// entscheidet AppKit fuer den frueher stehenden Eintrag und nimmt dem
/// spaeteren das Zeichen still (gemessen am 260813, siehe
/// [`zugestellte_kuerzel`]). Seit dem 260926 duerfen zwei Befehle des
/// Ereignisabgriffs eine Kombination teilen, wenn ihre Wirkungsbereiche
/// einander ausschliessen (Entscheid
/// `260926-2308_*_duerfen-zwei-funktionen-desselben-zustellers-eine-kombination-tragen-wenn-ihre-wirkungsbereiche-einander-ausschliessen.md`,
/// Entscheidung 7 des Plans `260926-2308_*_plan-termine-als-weitere-datei-im-heimordner.md`).
/// Beide bleiben ueber den Abgriff erreichbar, der jeden Tastendruck vor dem
/// Menue sieht und den zulaessigen ausfuehrt; der spaetere verliert allein
/// die **Anzeige**, denselben Preis, den `cmd+a` seit dem 260813 traegt. Die
/// Probe `keine_zwei_eintraege_tragen_dieselbe_kombination` bleibt damit
/// gruen, ohne dass die Reihenfolge der Belegungsdatei still entscheidet.
///
/// Gefragt werden allein [`Eintrag::Befehl`]e; ein Textbefehl hat den
/// Vortritt schon ueber [`zugestellte_kuerzel`] bekommen. Ein Durchgang ueber
/// eine Leiste von einigen Dutzend Eintraegen, einmal beim Bau des Menues.
fn fruehere_behalten_das_kuerzel(leiste: &mut [Obermenue<'_>]) {
    let mut vergeben: Vec<Kombination> = Vec::new();
    for eintrag in leiste
        .iter_mut()
        .flat_map(|obermenue| obermenue.eintraege.iter_mut())
    {
        let Eintrag::Befehl { kombination, .. } = eintrag else {
            continue;
        };
        let Some(gefuehrt) = *kombination else {
            continue;
        };
        if vergeben.contains(&gefuehrt) {
            *kombination = None;
        } else {
            vergeben.push(gefuehrt);
        }
    }
}

/// Der Eintrag zu einer Funktion.
///
/// **Die Frage lautet, wer den Befehl ausfuehrt, und
/// [`Funktion::kommando`] beantwortet sie schon.** Es liefert `None` fuer jede
/// zugestellte Funktion, denn was das Hauptmenue zustellt, fuehrt die
/// Antwortkette aus. Erst danach fragt [`ZUSTELLER`] nach dem Selektor; eine
/// zweite Stelle, die „ist das ein Textbefehl" entscheidet, entsteht damit
/// nicht.
fn eintrag<'a>(funktion: &'a Funktion, zugestellt: &[Kombination]) -> Eintrag<'a> {
    let beschriftung = funktion.name();
    let kennung = funktion.kennung();
    // C2.4: mehrere Kombinationen zeigen die erste, keine zeigt keine. Ein
    // `NSMenuItem` haelt genau eine Tastenentsprechung; der zweite Weg bleibt
    // ueber den Ereignisabgriff erreichbar.
    let kombination = funktion.tasten().first().copied();
    // Der Zusteller hat den Vortritt; der Grund steht an
    // [`zugestellte_kuerzel`]. **Der Filter steht vor der Fallunterscheidung
    // und nicht in einem ihrer Zweige**: er gilt fuer beide Sorten von
    // `Eintrag::Befehl` gleich, die mit Kommando und die ohne. Bis zur Runde 7
    // filterte allein der Kommandozweig, und eine benannte Funktion ohne
    // Kommando haette dieselbe Kombination ungefiltert in die Leiste getragen
    // (`issues/260813-0540_*_der-kuerzelfilter-des-menuemodells-greift-nur-am-kommandozweig.md`).
    // Der Textbefehlszweig unten behaelt die ungefilterte Kombination, denn er
    // **ist** der Zusteller.
    let eigenes = kombination
        .filter(|k| !zugestellt.contains(k))
        .filter(|k| !gehoert_der_schreibmarke(*k));
    match funktion.kommando() {
        Some(kommando) => Eintrag::Befehl {
            beschriftung,
            kennung,
            kombination: eigenes,
            kommando: Some(kommando),
        },
        None => match zusteller(kennung) {
            Some(selektor) => Eintrag::Textbefehl {
                beschriftung,
                kennung,
                kombination,
                selektor,
            },
            None => Eintrag::Befehl {
                beschriftung,
                kennung,
                kombination: eigenes,
                kommando: None,
            },
        },
    }
}

/// Die Kombinationen, die eine zugestellte Funktion als Menuekuerzel traegt.
///
/// **Zwei Menueeintraege mit demselben Kuerzel vertraegt eine Menueleiste
/// nicht, und AppKit entscheidet den Streit still.** Am 260813 ueber
/// `--menue-protokoll` gemessen: tragen zwei Eintraege dieselbe
/// Tastenentsprechung, behaelt der **frueher** stehende sie, und dem spaeteren
/// wird das Zeichen entfernt — die Maske bleibt, das Zeichen ist leer. Bis zur
/// Runde 7 fiel das nicht an, weil das Menue zehn Eintraege trug und die
/// Doppelung nicht darunter war.
///
/// **Ausgeliefert steht die Doppelung bei `cmd+a` und seit dem 260907 bei
/// `cmd+f`, und beide Male hat ein Nutzerentscheid sie ausdruecklich
/// erlaubt.** Eine Zahl steht hier nicht, weil die naechste Doppelung sie
/// falsch machte; bis zum 260907 stand hier „genau einen solchen Fall".
/// `cmd+a` markiert im Dateifenster ueber `alle_markieren` alle Eintraege und
/// waehlt im Textfeld ueber `text_alles_auswaehlen` den Text aus (Entscheid vom
/// 260805). `cmd+f` sucht im Editor ueber `editor_suchen` im Text und haengt im
/// Dateifenster ueber `filter_einfuegen` die Zwischenablage an den Filtertext
/// an (Entscheid vom 260907-2009). Die Begruendung lautete beide Male, zwei
/// Funktionen mit verschiedenen Zustellern begegneten einander nie. In der
/// Belegungsdatei stimmt das weiterhin; in der Menueleiste stimmt es seit der
/// Runde 7 nicht mehr.
///
/// **Die zwei Paare trennen den Anschlag an verschiedenen Bestandteilen der
/// Zulaessigkeitsregel, und `cmd+a` ist deshalb kein Beleg fuer `cmd+f`.** Bei
/// `cmd+a` trennt der Fokusvorbehalt: im Textfeld gehoert der Ersthelfer
/// AppKit. Bei `cmd+f` gehoert der Ersthelfer im Dateifenster KRK, der Abgriff
/// schlaegt `editor_suchen` nach und findet es, und erst
/// `crate::kommandos::fokus::wirkt` weist es ab, weil es im Editor wirkt. Ob
/// das reicht oder gemessen gehoert, ist offen
/// (`shared/decisions/260907-2046_*_traegt-das-cmd-f-paar-auf-demselben-grund-wie-cmd-a-oder-auf-einem-dritten.md`).
///
/// **Das Kuerzel bekommt der Zusteller, und das ist kein Muenzwurf.** Ein
/// Befehl von KRK braucht sein Menuekuerzel nicht: der Ereignisabgriff sieht
/// jeden Tastendruck **vor** dem Menue und fuehrt ihn aus, wo er zulaessig ist.
/// Eine zugestellte Funktion hat keinen zweiten Weg — `Belegung::nachschlag`
/// ueberspringt sie, und ohne Menuekuerzel erreicht `cmd+a` den Feldeditor auf
/// keinem Weg (gemessen am 260804-1309,
/// `issues/260804-1309_*_ohne-menue-bearbeiten-laesst-sich-in-kein-textfeld-einfuegen.md`).
/// Andersherum entschieden verloere der Nutzer das Auswaehlen im Textfeld; so
/// entschieden verliert er nichts als die **Anzeige** des Kuerzels an einem
/// Eintrag, der es weiterhin annimmt.
///
/// Der Preis steht damit im Menue: „Alle Eintraege markieren" zeigt kein
/// `Cmd+A`, obwohl `Cmd+A` es ausloest. Die Belegungsansicht und die
/// Markdown-Ausgabe zeigen die Kombination unveraendert; sie fragen die
/// Belegung und nicht diese Datei. Der Datensatz dazu ist
/// `decisions/260813-0430_*_wer-bekommt-das-menuekuerzel-wenn-zwei-funktionen-sich-eine-kombination-teilen.md`.
fn zugestellte_kuerzel(belegung: &Belegung) -> Vec<Kombination> {
    belegung
        .funktionen()
        .iter()
        .filter(|funktion| zusteller(funktion.kennung()).is_some())
        .filter_map(|funktion| funktion.tasten().first().copied())
        .collect()
}

/// Ob ein Textfeld diese Kombination fuer seine Schreibmarke braucht:
/// `cmd+left` und `cmd+right`, Anfang und Ende der Zeile.
///
/// Ein Befehl darauf zeigt im Menue kein Kuerzel. **Ein ausgegrauter
/// Menueeintrag nimmt AppKit seinen Anschlag trotzdem weg**: am 261231 an einer
/// `NSTextView` nachgestellt, blieb die Schreibmarke bei `cmd+left` stehen,
/// solange ein ausgegrauter Eintrag das Kuerzel trug, und sprang ohne ihn an den
/// Zeilenanfang. Gemessen ist das an einem Fenster, das nicht Schluesselfenster
/// war, und nicht am laufenden Buendel. Ausgeloest wird der Befehl trotzdem: der
/// Ereignisabgriff sieht den Anschlag vor dem Menue.
///
/// Gefragt ist die Kombination und nicht der Befehl, damit die Regel auch fuer
/// eine eigene `keymap.toml` gilt. `cmd+up` und `cmd+down` stehen nicht darin,
/// obwohl das Textsystem auch sie kennt: die Befehle der Bildfolge zeigen sie
/// seit jeher.
fn gehoert_der_schreibmarke(kombination: Kombination) -> bool {
    kombination.maske() == ModMaske::BEFEHL && matches!(kombination.taste().name, "left" | "right")
}

/// Der AppKit-Selektor zu einer zugestellten Kennung, falls sie eine ist.
fn zusteller(kennung: &str) -> Option<&'static CStr> {
    ZUSTELLER
        .into_iter()
        .find(|(gefuehrt, _)| *gefuehrt == kennung)
        .map(|(_, selektor)| selektor)
}

/// Stellt den Ueber-Eintrag samt Trenner an den Anfang des Anwendungsmenues
/// (C5.1).
///
/// **An den Anfang, gespiegelt zu [`markdownausgabe_einfuegen`]:** das Beenden
/// liegt auf dem Mac unten im Anwendungsmenue, der Ueber-Eintrag ganz oben.
/// Eine Kennung, an der die Stelle sich festmachen muesste, braucht es dafuer
/// nicht — der Anfang der Liste ist der Anfang, ob sie nun leer ist oder
/// nicht.
///
/// Ein Kuerzel traegt der Eintrag nicht (C5.2). Es waere nach dem
/// Nutzerentscheid vom 260805-0000 zwingend ein Belegungseintrag geworden und
/// haette die Bauart geaendert, nicht nur die Bequemlichkeit; der Nutzer hat
/// den Eintrag am 260813-1010 ausdruecklich ohne Kuerzel bestellt.
fn ueber_eintrag_einfuegen(eintraege: &mut Vec<Eintrag<'_>>) {
    let zusatz = [
        Eintrag::Sonderposten {
            beschriftung: text(UEBER_BESCHRIFTUNG),
            selektor: UEBER_SELEKTOR,
        },
        Eintrag::Trenner,
    ];
    eintraege.splice(0..0, zusatz);
}

/// Schiebt den Markdown-Eintrag samt Trenner ueber das Beenden (C2.9).
///
/// Der Nutzer hat den Eintrag am 260811-0110 ausdruecklich ohne Kuerzel
/// bestellt; ein Kuerzel waere nach dem Entscheid vom 260805-0000 zwingend ein
/// Belegungseintrag geworden und haette damit die Bauart geaendert, nicht nur
/// die Bequemlichkeit. Deshalb steht er hier als Sonderposten und nicht in
/// `resources/default-keymap.toml`.
fn markdownausgabe_einfuegen(eintraege: &mut Vec<Eintrag<'_>>) {
    let sonderposten = [
        Eintrag::Sonderposten {
            beschriftung: text(MARKDOWN_BESCHRIFTUNG),
            selektor: MARKDOWN_SELEKTOR,
        },
        Eintrag::Trenner,
    ];
    let stelle = eintraege
        .iter()
        .position(ist_beenden)
        .unwrap_or(eintraege.len());
    eintraege.splice(stelle..stelle, sonderposten);
}

/// Ob dieser Eintrag das Beenden ist.
fn ist_beenden(eintrag: &Eintrag<'_>) -> bool {
    matches!(eintrag, Eintrag::Befehl { kennung, .. } if *kennung == BEENDEN)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Die Kennung jedes Eintrags, der eine Funktion vertritt, in der
    /// Reihenfolge der Leiste.
    fn kennungen(leiste: &[Obermenue<'_>]) -> Vec<String> {
        leiste
            .iter()
            .flat_map(|obermenue| obermenue.eintraege.iter())
            .filter_map(|eintrag| match eintrag {
                Eintrag::Befehl { kennung, .. } | Eintrag::Textbefehl { kennung, .. } => {
                    Some((*kennung).to_owned())
                }
                Eintrag::Sonderposten { .. } | Eintrag::Trenner => None,
            })
            .collect()
    }

    /// Die Eintraege eines Obermenues mit diesem Titel.
    fn unter<'a, 'b>(leiste: &'a [Obermenue<'b>], titel: &str) -> &'a [Eintrag<'b>] {
        leiste
            .iter()
            .find(|obermenue| obermenue.titel == titel)
            .unwrap_or_else(|| panic!("die Leiste fuehrt kein Obermenue {titel}"))
            .eintraege
            .as_slice()
    }

    // -----------------------------------------------------------------------
    // C2.1: jede Funktion genau einmal
    // -----------------------------------------------------------------------

    /// **Die Zahl steht nicht im Programmtext.** Sie wird gegen
    /// [`Belegung::funktionen`] gezaehlt, denn das Menue entsteht aus der
    /// Belegung; eine Zahl hier waere eine zweite Wahrheit darueber, wie viele
    /// Funktionen KRK hat, und veraltete mit der naechsten Zeile in
    /// `resources/default-keymap.toml`.
    #[test]
    fn jede_funktion_der_belegung_steht_genau_einmal_im_menue() {
        let belegung = Belegung::auslieferung();
        let leiste = aufbau(&belegung);
        let mut gefunden = kennungen(&leiste);
        let mut erwartet: Vec<String> = belegung
            .funktionen()
            .iter()
            .map(|funktion| funktion.kennung().to_owned())
            .collect();

        assert_eq!(
            gefunden.len(),
            erwartet.len(),
            "das Menue fuehrt nicht so viele Befehlseintraege, wie die Belegung \
             Funktionen hat"
        );
        gefunden.sort();
        erwartet.sort();
        assert_eq!(
            gefunden, erwartet,
            "eine Funktion fehlt im Menue oder steht doppelt darin"
        );
    }

    /// Die zugestellten Funktionen sind genau die Eintraege ohne Kommando, und
    /// jede traegt ihren Selektor aus [`ZUSTELLER`] (C2.8).
    ///
    /// **Die Zahl steht nicht im Namen und nicht im Rumpf.** Sie stand bis zum
    /// 260907 als „sechs" im Namen und ist mit `filter_einfuegen` falsch
    /// geworden; verglichen wird gegen [`ZUSTELLER`], das mit der naechsten
    /// zugestellten Funktion von selbst mitwaechst.
    #[test]
    fn die_zugestellten_tragen_ihren_selektor_und_kein_kommando() {
        let belegung = Belegung::auslieferung();
        let leiste = aufbau(&belegung);
        let mut gefunden: Vec<(&str, &CStr)> = leiste
            .iter()
            .flat_map(|obermenue| obermenue.eintraege.iter())
            .filter_map(|eintrag| match eintrag {
                Eintrag::Textbefehl {
                    kennung, selektor, ..
                } => Some((*kennung, *selektor)),
                _ => None,
            })
            .collect();
        let mut erwartet: Vec<(&str, &CStr)> = ZUSTELLER.into_iter().collect();
        gefunden.sort();
        erwartet.sort();
        assert_eq!(gefunden, erwartet);

        for eintrag in leiste
            .iter()
            .flat_map(|obermenue| obermenue.eintraege.iter())
        {
            if let Eintrag::Befehl {
                kennung, kommando, ..
            } = eintrag
            {
                assert!(
                    kommando.is_some(),
                    "{kennung} steht ohne Kommando und ohne Selektor im Menue und \
                     waere damit grau"
                );
            }
        }
    }

    /// C1.1 und C1.2 der Werkseinstellungen: im Menue der Anwendung steht
    /// „Auf Werkseinstellungen zurücksetzen…“ unmittelbar hinter „Neuerungen
    /// anzeigen“, und ohne Kuerzel.
    #[test]
    fn die_werkseinstellungen_stehen_hinter_den_neuerungen_und_ohne_kuerzel() {
        let belegung = Belegung::auslieferung();
        let leiste = aufbau(&belegung);
        let anwendung = leiste
            .iter()
            .find(|obermenue| obermenue.titel == Funktionsbereich::Anwendung.name())
            .expect("das Menue der Anwendung steht in der Leiste");
        let befehle: Vec<(&str, Option<Kombination>)> = anwendung
            .eintraege
            .iter()
            .filter_map(|eintrag| match eintrag {
                Eintrag::Befehl {
                    kennung,
                    kombination,
                    ..
                } => Some((*kennung, *kombination)),
                _ => None,
            })
            .collect();
        let stelle = befehle
            .iter()
            .position(|(kennung, _)| *kennung == "neuerungen_zeigen")
            .expect("„Neuerungen anzeigen“ steht im Menue der Anwendung");
        assert_eq!(
            befehle.get(stelle + 1),
            Some(&("werkseinstellungen", None)),
            "hinter „Neuerungen anzeigen“ steht nicht der Befehl ohne Kuerzel"
        );
    }

    // -----------------------------------------------------------------------
    // C2.2: die eine Gliederung, drei Abnehmer
    // -----------------------------------------------------------------------

    /// Genau drei Dateien nennen die Gliederung, und das sind ihre drei
    /// Abnehmer.
    ///
    /// **Eine Aufruferzaehlung, und sie steht hier, weil C2.2 die Zahl selbst
    /// zusagt.** Gezaehlt werden Dateien und nicht Fundstellen: ein Abnehmer,
    /// der die Gliederung zweimal in derselben Datei fragt — die
    /// Markdown-Ausgabe tut das in ihrem Pruefmodul —, ist derselbe Abnehmer.
    /// Rot wird die Probe, wenn ein vierter dazukommt, und die richtige Antwort
    /// darauf ist die Zahl hier und nicht das Streichen des Abnehmers.
    #[test]
    fn die_gliederung_hat_drei_abnehmer() {
        let nadel = concat!("nach_", "bereichen");
        let dateien: Vec<String> = crate::quellbaum::quelldateien()
            .into_iter()
            .filter(|(_, inhalt)| inhalt.contains(nadel))
            .map(|(name, _)| name)
            .collect();
        assert_eq!(
            dateien,
            [
                "krk-ui/src/belegungsausgabe.rs".to_owned(),
                "krk-ui/src/belegungsmodell.rs".to_owned(),
                "krk-ui/src/menuemodell.rs".to_owned(),
            ],
            "die eine Gliederung hat andere Abnehmer als die Belegungsansicht, \
             die Markdown-Ausgabe und das Hauptmenue"
        );
    }

    // -----------------------------------------------------------------------
    // C2.3: je besetztem Bereich ein Obermenue, ihre Folge und ihre Titel
    // -----------------------------------------------------------------------

    /// Je besetztem Bereich ein Obermenue, in der Reihenfolge und mit den
    /// Namen von [`Funktionsbereich`].
    #[test]
    fn die_obermenues_folgen_der_gliederung() {
        let belegung = Belegung::auslieferung();
        let leiste = aufbau(&belegung);
        let titel: Vec<&str> = leiste.iter().map(|obermenue| obermenue.titel).collect();
        let erwartet: Vec<&str> = Funktionsbereich::ALLE
            .iter()
            .map(|bereich| bereich.name())
            .collect();
        assert_eq!(
            titel, erwartet,
            "ab Werk ist jeder Bereich besetzt, also steht jeder von ihnen in \
             seiner Reihenfolge"
        );
    }

    /// „Navigation" steht unmittelbar rechts neben „Dateiliste" und fuehrt
    /// die Befehle aus C1.4 in dessen Folge, jeden mit dem Kuerzel, das er vor
    /// dem Umzug zeigte, dazu ohne Kuerzel die zwei des Tabverlaufs (C1.3, C1.4 und C1.6 des Spec
    /// `261111-0809-spec-menue-navigation-und-notizordner-mit-minutes.md`).
    ///
    /// Dieselbe Liste wie
    /// `der_bereich_navigation_fuehrt_genau_diese_befehle_in_dieser_folge` im
    /// Belegungsmodell, hier am fertigen Wert der Leiste: der Aufbau koennte
    /// einem Eintrag das Kuerzel nehmen, das die Belegung ihm gibt. Ob AppKit
    /// es am laufenden Buendel zeigt, sieht auch diese Probe nicht.
    #[test]
    fn navigation_steht_rechts_neben_der_dateiliste_mit_ihren_eintraegen() {
        const ERWARTET: [(&str, Option<&str>); 14] = [
            ("auswahl_hoch", Some("up")),
            ("auswahl_runter", Some("down")),
            ("seite_hoch", Some("pageup")),
            ("seite_runter", Some("pagedown")),
            ("listenanfang", Some("home")),
            ("listenende", Some("end")),
            ("oeffnen", Some("right")),
            ("ordner_aufwaerts", Some("left")),
            ("ort_zurueck", None),
            ("ort_vor", None),
            ("ordner_der_datei", Some("opt+cmd+o")),
            ("ordner_angleichen", Some("opt+cmd+s")),
            ("pfadeingabe", Some("shift+cmd+g")),
            ("zwischenablage_springen", Some("opt+cmd+g")),
        ];

        let belegung = Belegung::auslieferung();
        let leiste = aufbau(&belegung);
        let stelle = leiste
            .iter()
            .position(|obermenue| obermenue.titel == Funktionsbereich::Dateilisting.name())
            .expect("es gibt ein Obermenue der Dateiliste");
        let navigation = leiste
            .get(stelle + 1)
            .expect("hinter der Dateiliste steht kein Obermenue");
        assert_eq!(
            navigation.titel,
            Funktionsbereich::Navigation.name(),
            "rechts neben der Dateiliste steht nicht die Navigation"
        );

        let gefuehrt: Vec<(&str, Option<String>)> = navigation
            .eintraege
            .iter()
            .filter_map(|eintrag| match eintrag {
                Eintrag::Befehl {
                    kennung,
                    kombination,
                    ..
                } => Some((*kennung, kombination.map(|kuerzel| kuerzel.to_string()))),
                _ => None,
            })
            .collect();
        let erwartet: Vec<(&str, Option<String>)> = ERWARTET
            .iter()
            .map(|(kennung, kuerzel)| (*kennung, kuerzel.map(str::to_owned)))
            .collect();
        assert_eq!(
            gefuehrt, erwartet,
            "die Navigation fuehrt andere Befehle, eine andere Folge oder andere Kuerzel"
        );

        let dateiliste: Vec<&str> = leiste[stelle]
            .eintraege
            .iter()
            .filter_map(|eintrag| match eintrag {
                Eintrag::Befehl { kennung, .. } | Eintrag::Textbefehl { kennung, .. } => {
                    Some(*kennung)
                }
                _ => None,
            })
            .collect();
        assert_eq!(
            dateiliste.first(),
            Some(&"markierung_umschalten"),
            "die Dateiliste beginnt nicht mit dem Markieren"
        );
        for (kennung, _) in ERWARTET {
            assert!(
                !dateiliste.contains(&kennung),
                "{kennung} steht noch unter der Dateiliste"
            );
        }
    }

    /// Das erste Obermenue traegt den Anwendungsbereich, das letzte das
    /// Fenster.
    ///
    /// Dieselbe Zusage wie die Probe an [`Funktionsbereich::ALLE`], einmal am
    /// fertigen Wert nachgerechnet: die Gliederung koennte in der richtigen
    /// Folge stehen und der Aufbau sie trotzdem umsortieren.
    #[test]
    fn die_leiste_beginnt_mit_der_anwendung_und_endet_mit_dem_fenster() {
        let belegung = Belegung::auslieferung();
        let leiste = aufbau(&belegung);
        assert_eq!(
            leiste.first().map(|obermenue| obermenue.titel),
            Some(Funktionsbereich::Anwendung.name())
        );
        assert_eq!(
            leiste.last().map(|obermenue| obermenue.titel),
            Some(Funktionsbereich::Fenster.name())
        );
    }

    /// „Home" ist das zweite Obermenue, unmittelbar hinter dem der Anwendung
    /// (H1 des Spec `260926-1451_*_spec-home-menue-und-einstellbarer-ort.md`).
    ///
    /// Die Stelle ist eine Vorgabe des Spec und keine Mac-Regel; wer sie in der
    /// Durchsicht verschiebt, zieht diese Probe mit. Dass jede Funktion dabei
    /// genau einmal in der Leiste steht, also nichts unter „Anwendung" oder
    /// „Editor" zurueckbleibt, haelt
    /// `jede_funktion_der_belegung_steht_genau_einmal_im_menue`.
    #[test]
    fn home_ist_das_zweite_obermenue() {
        let belegung = Belegung::auslieferung();
        let leiste = aufbau(&belegung);
        assert_eq!(
            leiste.get(1).map(|obermenue| obermenue.titel),
            Some(Funktionsbereich::Home.name()),
            "das Obermenue des Notizordners steht nicht hinter dem der Anwendung"
        );
    }

    /// Innerhalb eines Obermenues bleibt die Reihenfolge der Belegungsdatei
    /// erhalten; eine zweite Sortierung entsteht nicht.
    #[test]
    fn innerhalb_eines_obermenues_bleibt_die_reihenfolge_der_datei() {
        let belegung = Belegung::auslieferung();
        let leiste = aufbau(&belegung);
        let erwartet: Vec<String> = belegungsmodell::nach_bereichen(&belegung)
            .into_iter()
            .flat_map(|(_, stellen)| stellen)
            .map(|stelle| belegung.funktionen()[stelle].kennung().to_owned())
            .collect();
        assert_eq!(kennungen(&leiste), erwartet);
    }

    // -----------------------------------------------------------------------
    // C2.4: das Kuerzel kommt aus der Belegung
    // -----------------------------------------------------------------------

    /// Eine Funktion mit mehreren Kombinationen zeigt die erste, eine ohne
    /// zeigt keine.
    ///
    /// Gesucht werden beide Faelle in der Auslieferungsbelegung selbst, statt
    /// eine eigene Belegung zu bauen: die Zusage gilt fuer die Belegung, die
    /// KRK wirklich ausliefert.
    #[test]
    fn ein_eintrag_zeigt_die_erste_kombination_oder_keine() {
        let belegung = Belegung::auslieferung();
        let leiste = aufbau(&belegung);
        let mut mit_mehreren = 0_usize;
        let mut ohne = 0_usize;
        // Die Kuerzel, die Befehle frueher in der Leiste schon zeigen; die
        // zweite Ausnahme unten fragt sie.
        let mut frueher: Vec<Kombination> = Vec::new();

        for eintrag in leiste
            .iter()
            .flat_map(|obermenue| obermenue.eintraege.iter())
        {
            let (kennung, kombination) = match eintrag {
                Eintrag::Befehl {
                    kennung,
                    kombination,
                    ..
                }
                | Eintrag::Textbefehl {
                    kennung,
                    kombination,
                    ..
                } => (*kennung, *kombination),
                Eintrag::Sonderposten { .. } | Eintrag::Trenner => continue,
            };
            let tasten = belegung
                .funktion(kennung)
                .expect("jeder Eintrag kommt aus der Belegung")
                .tasten();
            let erste = tasten.first().copied();
            // Drei Ausnahmen: ein Befehl, dessen erste Kombination schon ein
            // Zusteller als Kuerzel traegt, zeigt keines, und ebenso einer,
            // dessen erste Kombination ein frueher stehender Befehl zeigt oder
            // die Schreibmarke braucht. Die Proben daneben halten sie fest.
            let ist_befehl = matches!(eintrag, Eintrag::Befehl { .. });
            let abgetreten = erste.is_some_and(|erste| {
                (zugestellte_kuerzel(&belegung).contains(&erste) && zusteller(kennung).is_none())
                    || (ist_befehl && (frueher.contains(&erste) || gehoert_der_schreibmarke(erste)))
            });
            if ist_befehl && let Some(gezeigt) = kombination {
                frueher.push(gezeigt);
            }
            assert_eq!(
                kombination,
                if abgetreten { None } else { erste },
                "{kennung} zeigt nicht die erste Kombination"
            );
            if tasten.len() > 1 {
                mit_mehreren += 1;
            }
            if tasten.is_empty() {
                ohne += 1;
            }
        }

        assert!(
            mit_mehreren > 0,
            "die Auslieferungsbelegung fuehrt keine Funktion mit zwei \
             Kombinationen mehr; die erste Haelfte von C2.4 ist damit ungeprueft"
        );
        assert!(
            ohne > 0,
            "die Auslieferungsbelegung fuehrt keine unbelegte Funktion mehr; die \
             zweite Haelfte von C2.4 ist damit ungeprueft"
        );
    }

    /// Teilen sich zwei Funktionen eine Kombination, traegt der Zusteller sie
    /// im Menue.
    ///
    /// **Der Fall ist am 260813 an der Auslieferungsbelegung gemessen und nicht
    /// hergeleitet**: `--menue-protokoll` zeigte „Alles auswaehlen" ohne Zeichen
    /// und mit Befehlstaste in der Maske, weil „Alle Eintraege markieren" weiter
    /// vorn in der Leiste dieselbe Entsprechung trug und AppKit sie dem
    /// spaeteren still nimmt. Ohne diese Regel erreichte `cmd+a` den Feldeditor
    /// auf keinem Weg mehr, und C2.18 waere gebrochen.
    ///
    /// Die Probe sucht sich den Fall selbst und behauptet ihn nicht: sie
    /// vergleicht die Kuerzel der Zusteller gegen die der Befehle. Faellt die
    /// Doppelung eines Tages weg, faellt auch die Probe — deshalb prueft sie
    /// zuerst, dass es sie noch gibt.
    #[test]
    fn bei_einer_doppelten_kombination_traegt_der_zusteller_das_kuerzel() {
        let belegung = Belegung::auslieferung();
        let zugestellt = zugestellte_kuerzel(&belegung);
        let doppelt: Vec<&Funktion> = belegung
            .funktionen()
            .iter()
            .filter(|funktion| zusteller(funktion.kennung()).is_none())
            .filter(|funktion| {
                funktion
                    .tasten()
                    .first()
                    .is_some_and(|erste| zugestellt.contains(erste))
            })
            .collect();
        assert!(
            !doppelt.is_empty(),
            "keine Kombination steht mehr bei zwei Zustellern; die Regel an \
             zugestellte_kuerzel hat keinen Fall mehr und gehoert geprueft"
        );

        let leiste = aufbau(&belegung);
        for funktion in doppelt {
            let eintrag = leiste
                .iter()
                .flat_map(|obermenue| obermenue.eintraege.iter())
                .find(|eintrag| {
                    matches!(eintrag, Eintrag::Befehl { kennung, .. }
                        if *kennung == funktion.kennung())
                })
                .expect("jede Funktion steht im Menue");
            assert!(
                matches!(
                    eintrag,
                    Eintrag::Befehl {
                        kombination: None,
                        ..
                    }
                ),
                "{} traegt sein Kuerzel, obwohl ein Zusteller es beansprucht: \
                 {eintrag:?}",
                funktion.kennung()
            );
        }
    }

    /// Cmd+F steht bei zwei Eintraegen der Leiste, und das Kuerzel bekommt der
    /// zugestellte.
    ///
    /// **Die Menuehaelfte des Paares, das
    /// `cmd_f_steht_bei_zwei_funktionen_und_ist_kein_konflikt`
    /// (`krk-core/tests/belegung.rs`) an der Belegung haelt.** Die Probe
    /// darueber sucht sich ihre Faelle selbst und deckt cmd+f damit schon mit
    /// ab; diese hier nennt ihn beim Namen, weil an ihm ausserdem zwei Dinge
    /// haengen, die kein anderer Fall traegt: `filter_einfuegen` ist die erste
    /// zugestellte Funktion **ausserhalb** des Menues „Bearbeiten", und ihr
    /// Selektor ist der erste, den KRK selbst fuehrt.
    ///
    /// Was hier **nicht** steht, weil es ohne Fenster nicht zu haben ist: dass
    /// AppKit den Anschlag nach der Abweisung durch den Wirkungsbereich
    /// tatsaechlich an diesen Eintrag reicht und der Delegierte daraufhin den
    /// Filtertext fuellt.
    #[test]
    fn cmd_f_traegt_im_menue_das_filtereinfuegen_und_nicht_die_editorsuche() {
        let belegung = Belegung::auslieferung();
        let leiste = aufbau(&belegung);
        let cmd_f = Kombination::lesen("cmd+f").expect("cmd+f ist eine Kombination");

        let (bereich, eintrag) = leiste
            .iter()
            .flat_map(|obermenue| {
                obermenue
                    .eintraege
                    .iter()
                    .map(move |eintrag| (obermenue.titel, eintrag))
            })
            .find(|(_, eintrag)| {
                matches!(eintrag, Eintrag::Textbefehl { kennung, .. }
                    if *kennung == "filter_einfuegen")
            })
            .expect("filter_einfuegen steht als zugestellter Eintrag im Menue");
        assert_eq!(
            bereich,
            Funktionsbereich::Dateilisting.name(),
            "filter_einfuegen steht nicht im Obermenue seines Funktionsbereichs"
        );
        assert!(
            matches!(
                eintrag,
                Eintrag::Textbefehl {
                    kombination: Some(gefuehrt),
                    selektor,
                    ..
                } if *gefuehrt == cmd_f && *selektor == c"filterEinfuegen:"
            ),
            "der zugestellte Eintrag traegt cmd+f oder seinen Selektor nicht: {eintrag:?}"
        );

        let suche = leiste
            .iter()
            .flat_map(|obermenue| obermenue.eintraege.iter())
            .find(|eintrag| {
                matches!(eintrag, Eintrag::Befehl { kennung, .. }
                    if *kennung == "editor_suchen")
            })
            .expect("editor_suchen steht im Menue");
        assert!(
            matches!(
                suche,
                Eintrag::Befehl {
                    kombination: None,
                    ..
                }
            ),
            "editor_suchen traegt cmd+f als Menuekuerzel, obwohl der Zusteller es \
             beansprucht; AppKit naehme es dem spaeteren der beiden still weg: \
             {suche:?}"
        );
    }

    /// Keine zwei Eintraege der Leiste tragen dieselbe Kombination.
    ///
    /// **Die eigentliche Zusage, und die Regel darueber ist nur ihr Mittel.**
    /// Zwei gleiche Tastenentsprechungen in einer Leiste entscheidet AppKit
    /// still nach der Stellung; welcher Eintrag dabei verliert, haengt dann an
    /// der Reihenfolge der Belegungsdatei und nicht an einer Ueberlegung.
    #[test]
    fn keine_zwei_eintraege_tragen_dieselbe_kombination() {
        keine_doppelte_kombination_in(&Belegung::auslieferung());
        keine_doppelte_kombination_in(&mit_geteilter_kombination());
    }

    /// Die Auslieferungsbelegung, in der `editor_sichern` statt `cmd+s` die
    /// Kombination `cmd+2` von `sortierung_groesse` teilt: Dateifenster und
    /// Editor schliessen einander aus, also laedt sie ohne Konflikt. `cmd+2`
    /// und nicht `cmd+1`, weil `cmd+1` vom 260926 bis zum 261111 in der
    /// Auslieferung selbst schon zwei Funktionen trug und die Probe aus jener
    /// Zeit stammt.
    fn mit_geteilter_kombination() -> Belegung {
        use krk_core::tasten::Belegungsdatei;
        use krk_core::tasten::belegung::AUSLIEFERUNGSTEXT;
        let alt = "id = \"editor_sichern\"\ntasten = [\"cmd+s\"]";
        assert!(
            AUSLIEFERUNGSTEXT.contains(alt),
            "der Eintrag von editor_sichern steht nicht mehr in dieser Form in der Auslieferung"
        );
        let text =
            AUSLIEFERUNGSTEXT.replacen(alt, "id = \"editor_sichern\"\ntasten = [\"cmd+2\"]", 1);
        let datei: Belegungsdatei = toml::from_str(&text).expect("gueltiges TOML");
        Belegung::vom_nutzer(&datei).expect("die geteilte Kombination ist kein Konflikt")
    }

    /// Bei einer Kombination auf zwei Befehlen behaelt der frueher in der
    /// Leiste stehende das Kuerzel, und der spaetere zeigt keines
    /// (Entscheidung 7 des Plans
    /// `260926-2308_*_plan-termine-als-weitere-datei-im-heimordner.md`).
    #[test]
    fn bei_einer_geteilten_kombination_behaelt_der_fruehere_befehl_das_kuerzel() {
        let belegung = mit_geteilter_kombination();
        let leiste = aufbau(&belegung);
        let cmd_2 = Kombination::lesen("cmd+2").expect("cmd+2 ist eine Kombination");
        let befehle: Vec<(&str, Option<Kombination>)> = leiste
            .iter()
            .flat_map(|obermenue| obermenue.eintraege.iter())
            .filter_map(|eintrag| match eintrag {
                Eintrag::Befehl {
                    kennung,
                    kombination,
                    ..
                } if ["sortierung_groesse", "editor_sichern"].contains(kennung) => {
                    Some((*kennung, *kombination))
                }
                _ => None,
            })
            .collect();
        assert_eq!(befehle.len(), 2, "{befehle:?}");
        assert_eq!(befehle[0].1, Some(cmd_2), "der fruehere zeigt cmd+2 nicht");
        assert_eq!(befehle[1].1, None, "der spaetere zeigt ein Kuerzel");
    }

    /// C3.4 des Spec
    /// `261111-0809-spec-menue-navigation-und-notizordner-mit-minutes.md`:
    /// „Termine: Sortierrichtung umkehren“ steht in keinem Obermenue mehr,
    /// und „Nach Name sortieren“ zeigt `cmd+1` wieder selbst. Vom 260926 bis
    /// zum 261111 teilten die zwei die Kombination, und der fruehere Eintrag
    /// der Leiste, der unter „Home“, nahm dem Sortieren die Anzeige.
    #[test]
    fn nach_name_sortieren_zeigt_cmd_1_und_die_richtung_der_termine_steht_nirgends() {
        let belegung = Belegung::auslieferung();
        let leiste = aufbau(&belegung);
        let cmd_1 = Kombination::lesen("cmd+1").expect("cmd+1 ist eine Kombination");
        let kuerzel = |gesucht: &str| {
            leiste
                .iter()
                .flat_map(|obermenue| obermenue.eintraege.iter())
                .find_map(|eintrag| match eintrag {
                    Eintrag::Befehl {
                        kennung,
                        kombination,
                        ..
                    } if *kennung == gesucht => Some(*kombination),
                    _ => None,
                })
        };
        assert_eq!(
            kuerzel("sortierung_name"),
            Some(Some(cmd_1)),
            "„Nach Name sortieren“ zeigt cmd+1 nicht"
        );
        assert_eq!(
            kuerzel("termine_richtung_umkehren"),
            None,
            "der entfallene Befehl steht noch im Menue"
        );
        let traeger: Vec<&str> = leiste
            .iter()
            .flat_map(|obermenue| obermenue.eintraege.iter())
            .filter_map(|eintrag| match eintrag {
                Eintrag::Befehl {
                    kennung,
                    kombination,
                    ..
                } if *kombination == Some(cmd_1) => Some(*kennung),
                _ => None,
            })
            .collect();
        assert_eq!(
            traeger,
            ["sortierung_name"],
            "cmd+1 zeigt ein zweiter Eintrag"
        );
    }

    /// C3.7 des Spec der Bildfolge: nach der bestehenden Regel fuer geteilte
    /// Kuerzel zeigt „Voriges Bild" `cmd+up`, „Nächstes Bild" `cmd+down`,
    /// „Zum angezeigten Bild springen" kein Kuerzel, und „In den
    /// übergeordneten Ordner" weiter seine erste Kombination `left`.
    #[test]
    fn die_befehle_der_bildfolge_tragen_ihre_kuerzel_nach_der_regel() {
        let belegung = Belegung::auslieferung();
        let leiste = aufbau(&belegung);
        let kuerzel = |gesucht: &str| {
            leiste
                .iter()
                .flat_map(|obermenue| obermenue.eintraege.iter())
                .find_map(|eintrag| match eintrag {
                    Eintrag::Befehl {
                        kennung,
                        kombination,
                        ..
                    } if *kennung == gesucht => Some(*kombination),
                    _ => None,
                })
                .unwrap_or_else(|| panic!("{gesucht} steht nicht im Menue"))
        };
        let lesen = |text: &str| Kombination::lesen(text).expect("eine Kombination");
        assert_eq!(kuerzel("bild_zurueck"), Some(lesen("cmd+up")));
        assert_eq!(kuerzel("bild_vor"), Some(lesen("cmd+down")));
        assert_eq!(kuerzel("zum_bild"), None);
        assert_eq!(kuerzel("ordner_aufwaerts"), Some(lesen("left")));
        assert_eq!(
            kuerzel("mit_standardprogramm_oeffnen"),
            Some(lesen("return"))
        );
    }

    /// Die zwei Teilungen vom 261005 kosten im Menue kein Kuerzel: „Eintrag
    /// löschen“ und „Eintrag hinzufügen“ fuehren ihre geteilte Kombination
    /// als zweite, und das Menue zeigt die erste. „In den Papierkorb räumen“
    /// zeigt weiter `delete`, „Fenster einblenden“ weiter `cmd+n`.
    #[test]
    fn die_geteilten_tasten_der_eintragsbefehle_kosten_kein_kuerzel() {
        let belegung = Belegung::auslieferung();
        let leiste = aufbau(&belegung);
        let kuerzel = |gesucht: &str| {
            leiste
                .iter()
                .flat_map(|obermenue| obermenue.eintraege.iter())
                .find_map(|eintrag| match eintrag {
                    Eintrag::Befehl {
                        kennung,
                        kombination,
                        ..
                    } if *kennung == gesucht => Some(*kombination),
                    _ => None,
                })
                .unwrap_or_else(|| panic!("{gesucht} steht nicht im Menue"))
        };
        let lesen = |text: &str| Kombination::lesen(text).expect("eine Kombination");
        assert_eq!(kuerzel("in_papierkorb"), Some(lesen("delete")));
        assert_eq!(kuerzel("eintrag_loeschen"), Some(lesen("shift+cmd+delete")));
        assert_eq!(kuerzel("fenster_einblenden"), Some(lesen("cmd+n")));
        assert_eq!(
            kuerzel("eintrag_hinzufuegen"),
            Some(lesen("shift+cmd+return"))
        );
    }

    /// `opt+return` zeigt im Menue allein „Verbindung herstellen“; „Verbindung
    /// aus secrets.txt herstellen“ steht unmittelbar darunter, ohne Kuerzel.
    ///
    /// Damit bleibt das Kuerzel, wo es vor dem zweiten Befehl stand. Der
    /// Menueweg reicht ausserdem keinen Anschlag herein und fragt nicht, ob
    /// eine Zelle laeuft ([`crate::kommandos::zellentaste`]); ohne Kuerzel am
    /// zweiten Eintrag haengt der Zeilenumbruch in der Zelle nicht daran, ob
    /// AppKit eine Kombination ohne `cmd` im Menue sucht.
    #[test]
    fn opt_return_zeigt_im_menue_allein_die_leiste() {
        let belegung = Belegung::auslieferung();
        let leiste = aufbau(&belegung);
        let mut gefunden: Vec<(&str, Option<Kombination>)> = Vec::new();
        for obermenue in &leiste {
            for paar in obermenue.eintraege.windows(2) {
                if let [
                    Eintrag::Befehl {
                        kennung: "verbindung_herstellen",
                        kombination: erste,
                        ..
                    },
                    Eintrag::Befehl {
                        kennung,
                        kombination: zweite,
                        ..
                    },
                ] = paar
                {
                    gefunden.push(("verbindung_herstellen", *erste));
                    gefunden.push((kennung, *zweite));
                }
            }
        }
        assert_eq!(
            gefunden,
            [
                (
                    "verbindung_herstellen",
                    Some(Kombination::lesen("opt+return").expect("eine Kombination"))
                ),
                ("verbindung_aus_eintrag", None)
            ]
        );
    }

    /// C5.1 des Spec
    /// `261111-0809-spec-menue-navigation-und-notizordner-mit-minutes.md`: das
    /// Menue „Home“ fuehrt „Protokoll anlegen“ unmittelbar hinter „Notizordner
    /// öffnen“, mit dem Kuerzel `cmd+m` und einem Kommando, und der Name
    /// steht in allen drei Sprachen.
    ///
    /// **Was sie nicht sieht:** ob macOS `cmd+m` am laufenden Buendel an KRK
    /// zustellt oder das Fenster minimiert; das zeigt allein ein Lauf des
    /// Nutzers. Am Quelltext haelt
    /// `kein_menueeintrag_und_kein_code_minimiert_das_fenster` daneben, dass
    /// KRK selbst das Minimieren an keiner Stelle ruft.
    #[test]
    fn protokoll_anlegen_steht_unter_home_hinter_dem_notizordner_mit_cmd_m() {
        use krk_core::sprache::Sprache;
        use krk_core::tasten::belegung::Funktionsschluessel;

        let belegung = Belegung::auslieferung();
        let leiste = aufbau(&belegung);
        let home = leiste
            .iter()
            .find(|obermenue| obermenue.titel == Funktionsbereich::Home.name())
            .expect("die Leiste fuehrt das Obermenue Home");
        let befehle: Vec<_> = home
            .eintraege
            .iter()
            .filter_map(|eintrag| match eintrag {
                Eintrag::Befehl {
                    beschriftung,
                    kennung,
                    kombination,
                    kommando,
                } => Some((*kennung, *beschriftung, *kombination, *kommando)),
                _ => None,
            })
            .collect();
        let stelle = befehle
            .iter()
            .position(|(kennung, ..)| *kennung == "notizzettel")
            .expect("Home fuehrt „Notizordner öffnen“");
        let (kennung, beschriftung, kombination, kommando) = befehle
            .get(stelle + 1)
            .copied()
            .expect("hinter „Notizordner öffnen“ steht kein Befehl");
        assert_eq!(
            kennung, "protokoll_anlegen",
            "unmittelbar hinter „Notizordner öffnen“ steht ein anderer Befehl"
        );
        assert_eq!(beschriftung, "Protokoll anlegen");
        assert_eq!(
            kombination,
            Some(Kombination::lesen("cmd+m").expect("eine Kombination")),
            "der Menueeintrag zeigt nicht cmd+m"
        );
        assert_eq!(kommando, Some(Kommando::ProtokollAnlegen));
        for (sprache, name) in [
            (Sprache::De, "Protokoll anlegen"),
            (Sprache::En, "New Minutes File"),
            (Sprache::Fr, "Créer un compte rendu"),
        ] {
            assert_eq!(
                sprache.funktionsname(Funktionsschluessel::Kommando(Kommando::ProtokollAnlegen)),
                name,
                "der Befehlsname in {sprache:?}"
            );
        }
    }

    /// `cmd+m` minimiert auf dem Mac gewoehnlich das Fenster. KRK ruft das
    /// Minimieren an keiner Stelle selbst: der Selektor steht in keiner
    /// Codezeile unter `crates/krk-ui/src`, also traegt ihn auch kein
    /// Menueeintrag, und der Ereignisabgriff bekommt den Tastendruck vor der
    /// Menueleiste (Schritt 7 des Plans
    /// `261111-0852-plan-menue-navigation-und-notizordner-mit-minutes.md`).
    ///
    /// **Was sie nicht sieht:** was macOS mit der Taste tut, bevor oder
    /// nachdem KRK sie sieht, und einen Selektor, der aus Teilen
    /// zusammengesetzt wird, wie die Nadel dieser Probe selbst. Kommentare
    /// fallen heraus; dort darf das Wort stehen.
    #[test]
    fn kein_menueeintrag_und_kein_code_minimiert_das_fenster() {
        let nadel = concat!("perform", "Miniaturize");
        let treffer: Vec<String> = crate::quellbaum::quelldateien()
            .into_iter()
            .filter(|(datei, _)| datei.starts_with("krk-ui/src/"))
            .flat_map(|(datei, inhalt)| {
                crate::quellbaum::codezeilen(&inhalt)
                    .filter(|zeile| zeile.contains(nadel))
                    .map(|zeile| format!("{datei}: {}", zeile.trim()))
                    .collect::<Vec<_>>()
            })
            .collect();
        assert!(
            treffer.is_empty(),
            "eine Codezeile unter crates/krk-ui/src nennt {nadel}: {treffer:?}"
        );
        // Die Gegenprobe: die Suche liest wirklich Dateien dieser Kiste.
        assert!(
            crate::quellbaum::quelldateien()
                .iter()
                .any(|(datei, _)| datei == "krk-ui/src/menuemodell.rs"),
            "die Suche liest krk-ui/src nicht; sie bestaetigte dann alles"
        );
    }

    /// `opt+cmd+e` zeigt im Menue „Im Terminal bearbeiten“, und „Editor
    /// schließen“ steht ohne Kuerzel da (Schritt 4c des Plans
    /// `261029-0920-plan-datei-im-terminal-mit-vim-und-sudo-e-oeffnen.md`,
    /// Moeglichkeit 1 von
    /// `261029-0921-welcher-menueeintrag-zeigt-opt-cmd-e-editor-schliessen-oder-mit-vim-bearbeiten.md`):
    /// „Dateioperation“ steht in der Leiste vor „Editor“, und AppKit nimmt
    /// dem spaeteren von zwei gleichen Kuerzeln das Zeichen.
    #[test]
    fn opt_cmd_e_zeigt_im_menue_das_terminal_und_nicht_das_schliessen() {
        let belegung = Belegung::auslieferung();
        let leiste = aufbau(&belegung);
        let kuerzel = |gesucht: &str| {
            leiste
                .iter()
                .flat_map(|obermenue| obermenue.eintraege.iter())
                .find_map(|eintrag| match eintrag {
                    Eintrag::Befehl {
                        kennung,
                        kombination,
                        ..
                    } if *kennung == gesucht => Some(*kombination),
                    _ => None,
                })
                .unwrap_or_else(|| panic!("{gesucht} steht nicht im Menue"))
        };
        let opt_cmd_e = Kombination::lesen("opt+cmd+e").expect("eine Kombination");
        assert_eq!(kuerzel("im_terminal_bearbeiten"), Some(opt_cmd_e));
        assert_eq!(kuerzel("editor_schliessen"), None);
    }

    /// Die Befehle der Quicknote stehen im Obermenue „Editor", in der
    /// Reihenfolge der Auslieferungsbelegung, zwei mit Kuerzel und „Quicknote
    /// leeren" ohne (Schritt 1 des Plans
    /// `260927-0110_*_plan-f10-oeffnet-quicknote-mit-fluechtigem-puffer.md`),
    /// dahinter Singlestrip und Format ebenso ohne (Entscheidung 13 des Plans
    /// `261031-1034-plan-quicknote-sichert-sich-als-scratch-txt-und-traegt-strip-und-format.md`).
    #[test]
    fn die_quicknote_steht_mit_ihren_kuerzeln_im_menue_editor() {
        let belegung = Belegung::auslieferung();
        let leiste = aufbau(&belegung);
        let editor = leiste
            .iter()
            .find(|obermenue| obermenue.titel == Funktionsbereich::Editor.name())
            .expect("es gibt ein Obermenue Editor");
        let befehle: Vec<(&str, Option<Kombination>)> = editor
            .eintraege
            .iter()
            .filter_map(|eintrag| match eintrag {
                Eintrag::Befehl {
                    kennung,
                    kombination,
                    ..
                } if kennung.starts_with("quicknote_") => Some((*kennung, *kombination)),
                _ => None,
            })
            .collect();
        let f10 = Kombination::lesen("f10").expect("f10 ist eine Kombination");
        let shift_f10 = Kombination::lesen("shift+f10").expect("shift+f10 ist eine Kombination");
        assert_eq!(
            befehle,
            [
                ("quicknote_umschalten", Some(f10)),
                ("quicknote_kopieren", Some(shift_f10)),
                ("quicknote_leeren", None),
                ("quicknote_singlestrip", None),
                ("quicknote_format", None),
            ]
        );
    }

    /// Die Zusage von [`keine_zwei_eintraege_tragen_dieselbe_kombination`]
    /// fuer eine Belegung.
    fn keine_doppelte_kombination_in(belegung: &Belegung) {
        let leiste = aufbau(belegung);
        let mut gesehen: Vec<(Kombination, &str)> = Vec::new();
        for eintrag in leiste
            .iter()
            .flat_map(|obermenue| obermenue.eintraege.iter())
        {
            let (kennung, Some(kombination)) = (match eintrag {
                Eintrag::Befehl {
                    kennung,
                    kombination,
                    ..
                }
                | Eintrag::Textbefehl {
                    kennung,
                    kombination,
                    ..
                } => (*kennung, *kombination),
                Eintrag::Sonderposten { .. } | Eintrag::Trenner => continue,
            }) else {
                continue;
            };
            if let Some((_, andere)) = gesehen
                .iter()
                .find(|(gefuehrt, _)| *gefuehrt == kombination)
            {
                panic!("{kennung} und {andere} tragen beide {kombination} im Menue");
            }
            gesehen.push((kombination, kennung));
        }
    }

    // -----------------------------------------------------------------------
    // C2.9 und C5.1: die zwei Sonderposten
    // -----------------------------------------------------------------------

    /// Der Markdown-Eintrag steht im Anwendungsmenue, ohne Kuerzel, unmittelbar
    /// ueber dem Beenden und durch einen Trenner davon geschieden.
    #[test]
    fn der_markdown_eintrag_steht_ueber_dem_beenden() {
        let belegung = Belegung::auslieferung();
        let leiste = aufbau(&belegung);
        let eintraege = unter(&leiste, Funktionsbereich::Anwendung.name());
        let stelle = eintraege
            .iter()
            .position(|eintrag| {
                matches!(eintrag, Eintrag::Sonderposten { beschriftung, .. }
                    if *beschriftung == text(MARKDOWN_BESCHRIFTUNG))
            })
            .expect("der Markdown-Eintrag steht im Anwendungsmenue");

        assert!(
            matches!(eintraege.get(stelle + 1), Some(Eintrag::Trenner)),
            "unter dem Markdown-Eintrag steht kein Trenner"
        );
        assert!(
            matches!(eintraege.get(stelle + 2), Some(Eintrag::Befehl { kennung, .. })
                if *kennung == BEENDEN),
            "unter dem Trenner steht nicht das Beenden"
        );
    }

    /// „Über KRK" steht als **erster** Eintrag des Anwendungsmenues,
    /// unmittelbar gefolgt von einem Trenner, und traegt den Selektor des
    /// Standard-Ueber-Dialogs (C5.1, C5.3).
    ///
    /// **Die Stelle wird relativ geprueft**, wie in
    /// [`der_markdown_eintrag_steht_ueber_dem_beenden`]: gesucht wird der
    /// Eintrag, gemessen wird seine Umgebung. Ein fester Index waere eine
    /// zweite Aussage darueber, wie viele Funktionen der Bereich
    /// „Anwendung" fuehrt, und wuerde rot, sobald jemand eine Zeile in
    /// `resources/default-keymap.toml` verschiebt, ohne dass an dieser Zusage
    /// etwas faul waere.
    ///
    /// **Der Selektorname steht hier ausgeschrieben und nicht als
    /// [`UEBER_SELEKTOR`]:** gegen die Konstante geprueft waere die Zusicherung
    /// eine Tautologie, und ein Tippfehler darin bliebe unbemerkt. Dass
    /// `NSApplication` ihn beantwortet, ist keine Aussage ueber diesen Wert und
    /// steht deshalb an der Konstanten und im Modulkopf von
    /// [`crate::appkit::menue`], nicht hier.
    #[test]
    fn der_ueber_eintrag_steht_ganz_oben() {
        let belegung = Belegung::auslieferung();
        let leiste = aufbau(&belegung);
        let eintraege = unter(&leiste, Funktionsbereich::Anwendung.name());
        let (stelle, selektor) = eintraege
            .iter()
            .enumerate()
            .find_map(|(stelle, eintrag)| match eintrag {
                Eintrag::Sonderposten {
                    beschriftung,
                    selektor,
                } if *beschriftung == text(UEBER_BESCHRIFTUNG) => Some((stelle, *selektor)),
                _ => None,
            })
            .expect("der Ueber-Eintrag steht im Anwendungsmenue");

        assert_eq!(
            stelle,
            0,
            "vor dem Ueber-Eintrag steht {:?}",
            &eintraege[..stelle]
        );
        assert!(
            matches!(eintraege.get(stelle + 1), Some(Eintrag::Trenner)),
            "unter dem Ueber-Eintrag steht kein Trenner"
        );
        assert_eq!(
            selektor.to_bytes(),
            b"orderFrontStandardAboutPanel:",
            "der Ueber-Eintrag traegt nicht den Selektor des Standard-Dialogs"
        );
    }

    /// Die ganze Leiste traegt genau zwei Sonderposten und genau zwei Trenner
    /// (C6.3).
    ///
    /// Ohne diese Zusage staende ein dritter Zusatz irgendwo, ohne dass eine
    /// Probe ihn benennt. Die Zahlen sind klein und ausdruecklich: waechst
    /// eine, gehoert der neue Zusatz hier genannt.
    ///
    /// **Gezaehlt werden beide Sorten getrennt**, denn eine Summe von vier
    /// bliebe auch dann stehen, wenn ein Sonderposten ohne seinen Trenner
    /// dazukaeme und ein anderer seinen verloere.
    #[test]
    fn die_leiste_traegt_zwei_sonderposten_und_zwei_trenner() {
        let belegung = Belegung::auslieferung();
        let leiste = aufbau(&belegung);
        let zusaetze: Vec<&Eintrag<'_>> = leiste
            .iter()
            .flat_map(|obermenue| obermenue.eintraege.iter())
            .filter(|eintrag| matches!(eintrag, Eintrag::Sonderposten { .. } | Eintrag::Trenner))
            .collect();
        let sonderposten = zusaetze
            .iter()
            .filter(|eintrag| matches!(eintrag, Eintrag::Sonderposten { .. }))
            .count();
        let trenner = zusaetze
            .iter()
            .filter(|eintrag| matches!(eintrag, Eintrag::Trenner))
            .count();
        assert_eq!(sonderposten, 2, "{zusaetze:?}");
        assert_eq!(trenner, 2, "{zusaetze:?}");
    }

    /// Der Sonderposten haengt ans Ende, wenn kein Beenden dasteht.
    ///
    /// Der Fall kommt in der Auslieferungsbelegung nicht vor, und deshalb wird
    /// hier die Einfuegung selbst gefragt und nicht der ganze Aufbau. Er steht
    /// ueberhaupt da, weil die Alternative waere, den Eintrag stillschweigend
    /// wegzulassen — und dann faende der Nutzer die Markdown-Ausgabe nirgends
    /// mehr.
    #[test]
    fn ohne_beenden_haengt_der_sonderposten_ans_ende() {
        let mut eintraege = vec![Eintrag::Befehl {
            beschriftung: "Tastaturbelegung anzeigen",
            kennung: "belegung_ansehen",
            kombination: None,
            kommando: None,
        }];
        markdownausgabe_einfuegen(&mut eintraege);
        assert!(
            matches!(
                eintraege.as_slice(),
                [_, Eintrag::Sonderposten { .. }, Eintrag::Trenner]
            ),
            "{eintraege:?}"
        );
    }

    // -----------------------------------------------------------------------
    // Die Zustellertabelle
    // -----------------------------------------------------------------------

    /// Jede Kennung aus [`ZUSTELLER`] steht in der Auslieferungsbelegung und
    /// traegt dort `gehalten_von = "menue"`.
    ///
    /// Ohne diese Zusage stuende eine Kennung in der Tabelle, die keine
    /// Funktion hat, und der zugehoerige Eintrag fehlte im Menue, ohne dass
    /// jemand es merkte.
    #[test]
    fn jede_zugestellte_kennung_steht_in_der_auslieferungsbelegung() {
        let belegung = Belegung::auslieferung();
        for (kennung, _) in ZUSTELLER {
            let Some(funktion) = belegung.funktion(kennung) else {
                panic!("die Auslieferungsbelegung kennt {kennung} nicht");
            };
            assert_eq!(
                funktion.gehalten_von(),
                Some("menue"),
                "{kennung} wird nicht vom Menue zugestellt"
            );
            assert!(
                funktion.kommando().is_none(),
                "{kennung} traegt ein Kommando und laeuft damit nicht ueber die \
                 Antwortkette"
            );
        }
    }

    /// Keine zwei Kennungen teilen sich einen Selektor, und keine steht
    /// doppelt.
    #[test]
    fn die_zustellertabelle_ist_eindeutig() {
        for (stelle, (kennung, selektor)) in ZUSTELLER.into_iter().enumerate() {
            for (andere, anderer) in ZUSTELLER.into_iter().skip(stelle + 1) {
                assert_ne!(kennung, andere, "{kennung} steht doppelt");
                assert_ne!(
                    selektor, anderer,
                    "{kennung} und {andere} teilen sich einen Selektor"
                );
            }
        }
    }
}
