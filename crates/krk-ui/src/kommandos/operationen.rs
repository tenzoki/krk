//! Der Ablauf der Dateioperationen aus C4, ohne AppKit.
//!
//! **Am Fuss der Datei stehen daneben die Texte zweier Befehlsgruppen, die
//! keine Dateioperation sind.** Seit Schritt 18c die beiden Antworten des
//! Terminal-Befehls aus C11, seit dem 260811 die Form und die Saetze der drei
//! Befehle der Runde 4: [`pfadtext`], [`pfadzeilen`], [`kopiermeldung`],
//! [`nichts_zu_kopieren`] und [`ablage_weist_ab`] fuer die beiden Pfadkopierer
//! aus C1 und C2, [`nichts_zu_oeffnen`] und [`oeffnungsmeldung`] fuer die
//! Uebergabe an das Standardprogramm aus C3, und seit dem 260812
//! [`nichts_zu_teilen`] fuer das Teilen aus C1 der Runde 6, und seit der
//! Runde 17 [`nichts_zu_packen`], [`kein_archiv`], [`mehrere_archive`] und
//! [`kein_finder`], seit dem 260907 [`nichts_anzuzeigen`] und seit dem 260930
//! [`duplikatfrage`], [`duplikat_bestaetigen`], [`name_vergeben`],
//! [`nichts_zu_duplizieren`], [`mehrere_zu_duplizieren`],
//! [`ordner_nicht_zu_duplizieren`] und [`verknuepfung_nicht_zu_duplizieren`]
//! fuer die eigenen Eintraege des Kontextmenues, deren Regel in
//! [`super::kontextmenue`] steht, und seit der Runde 22 [`Dateiablage`],
//! [`namenszeilen`], [`ablagemeldung`] und [`verweise_abgewiesen`] fuer die
//! Dateiverweise, die `cmd+c` und `cmd+x` im Dateifenster ablegen, und seit
//! der Runde 21 [`einfuegen_abgewiesen`] fuer das Einfuegen aus der
//! Zwischenablage in den Filtertext, das seit dem 260907 `cmd+f` daneben
//! ausloest und bis dahin `cmd+v` ausloeste, und seit dem
//! 260901 [`belegungsdatei_hat_zwei_schreiber`], [`keine_belegungsdatei`] und
//! [`belegungsdatei_ohne_ablageordner`] fuer den Menuebefehl, der die
//! Belegungsdatei des Nutzers in die Vorschau stellt. Die Texte
//! der Runde 4 tragen den Zuschnitt der Dateioperationen vollstaendig: ein Befehl,
//! der auf den sichtbaren Tab des aktiven Dateifensters wirkt und seine
//! Antwort als Befehlsantwort in die Statuszeile schreibt. **Das Teilen weicht
//! in der ersten Haelfte ab und nicht in der zweiten**: es wirkt aus jedem
//! Fokus und damit auch auf die angezeigte Datei, schreibt seine Antwort aber
//! in dieselbe Statuszeile wie jeder Befehl davor. Ein eigenes Modul fuer
//! diese Saetze waere ein sechstes unter [`crate::kommandos`] mit einer
//! einzigen Frage.
//!
//! **Keine Zeile AppKit.** Wie im ganzen Verzeichnis [`crate::kommandos`] steht
//! hier keine `use objc2`-Zeile. Die Ansichten dazu sind die vier Blaetter unter
//! `appkit/blaetter/`, die Zuleitung steht am Anwendungsdelegierten.
//!
//! ```text
//!  Tastenbefehl ──> Auswahl ──> Auftrag ──> krk_core::operation::starten
//!                                                     │
//!   Hauptfaden <── Weckruf <── Vermittlerfaden <── Meldung (Kanal)
//!        │                          │
//!        ├─ Statuszeile des         └─ Buendelung: verwirft den Weckruf,
//!        │  Quellfensters              solange der vorige nicht gezeichnet ist
//!        ├─ Konfliktblatt
//!        ├─ Loeschbestaetigung
//!        └─ Abschlussliste
//! ```
//!
//! # Die 150-ms-Regel
//!
//! C4 verlangt einen Fortschritt ab 100 Eintraegen oder 100 MB, L8 verlangt ihn
//! 200 ms nach dem Start sichtbar. Den Umfang eines Ordnerbaums vorher zu
//! bestimmen kostet einen eigenen Durchlauf, der die 200 ms selbst aufbrauchen
//! kann. Statt zweier Schwellen gilt deshalb eine Zeitspanne: die
//! Vorgangsanzeige erscheint, sobald die Operation [`ANZEIGEVERZUG`] gelaufen
//! ist (`### Frage 6` des Plans). Eine kleine Kopie ist vorher fertig und laesst
//! keine Zeile aufblitzen.
//!
//! **Der Verzug wird an einer Meldung gemessen und nicht an einem Zeitgeber.**
//! Die Zeile erscheint mit der ersten Meldung, die nach 150 ms eintrifft. Der
//! Arbeitsfaden meldet jeden fertigen Eintrag und, waehrend einer einzelnen
//! grossen Datei, alle 8 ms einen Zwischenstand; die Spanne zwischen dem
//! Ablauf der 150 ms und dem Erscheinen der Zeile ist damit im Regelfall
//! kleiner als eine Bildlaenge. Sie ist es **nicht** bei einer Operation, die
//! ueber Sekunden gar nichts meldet; der einzige solche Fall in dieser Runde
//! ist `NSFileManager.trashItemAtURL:` auf einem sehr grossen Ordner, der als
//! ein Eintrag zaehlt und erst am Ende meldet. Das ist der Preis der Wahl
//! "kein Takt" und im Bericht zu S16 ausgeschrieben.
//!
//! # Seit dem 260804-1832 traegt die Statuszeile den Fortschritt
//!
//! Bis S16 zeigte ihn ein Blatt am Fenster. Ein Blatt sperrt genau die
//! Oberflaeche, die C4 waehrend einer laufenden Operation bedienbar zusagt, und
//! braucht auf dem Referenzgeraet 354 bis 403 ms zum Aufgehen, waehrend L8 den
//! Fortschritt 200 ms nach Start sichtbar zusagt. Der Nutzer hat ihn in die
//! Statuszeile des Dateifensters verlegt, das die Operation begonnen hat
//! (`decisions/260804-1832_*_traegt-der-fortschritt-ein-blatt-oder-die-statuszeile.md`).
//! Zwei Folgen stehen in dieser Datei: [`vorgangszeile`] nennt den Abbruch im
//! eigenen Text, weil er seine Schaltflaeche verloren hat, und
//! [`waehrend_blatt_erlaubt`] gilt nur noch fuer ein stehendes Blatt.
//!
//! # Der Fokusvorbehalt der Loeschtasten ist mit Schritt 18 hier ausgezogen
//!
//! Er stand bis dahin in dieser Datei und galt allein fuer `delete` und `f8`.
//! Seit die Leiste aus C5 einen zweiten fokussierbaren Bereich stellt, ist die
//! Frage fuer jedes Kommando faellig und keine Frage der Dateioperationen mehr;
//! sie wohnt jetzt als eine Regel in [`crate::kommandos::fokus`], und die
//! Loeschtasten tragen sie ueber `Wirkungsbereich::Dateifenster` wie jeder
//! andere Befehl. Eine zweite Abfrage daneben gibt es nicht.
//!
//! # Die Buendelung ohne Takt
//!
//! Der Nutzer hat am 260804 Weg 3 aus
//! `issues/260803-2007_*_s16-nennt-keinen-mechanismus-fuer-die-buendelung-der-fortschrittsmeldungen.md`
//! gewaehlt: **gar kein Takt.** Der Arbeitsfaden meldet jeden Fortschritt, und
//! der Hauptfaden verwirft einen Weckruf, solange der vorige noch nicht
//! gezeichnet ist. Kein Zeitgeber, kein dritter Lebenszyklus neben Messlauf und
//! Anwendung, und kein Wecken des Prozesses im Leerlauf.
//!
//! Verworfen wird der **Weckruf** und nicht die Meldung: der Stand steht in
//! [`Vorgangszustand`], und der Hauptfaden liest beim naechsten Durchgang den
//! neuesten. Eine verworfene Meldung waere ein verlorener Zwischenstand, ein
//! verworfener Weckruf ist ein gesparter Zeichendurchgang.
//!
//! Die Reihenfolge auf dem Hauptfaden ist bindend und in
//! `die_buendelung_haelt_die_zahl_der_weckrufe_klein` festgehalten: **erst
//! [`Buendelung::gezeichnet`], dann den Stand lesen, dann zeichnen.** Umgekehrt
//! ginge eine Meldung verloren, die waehrend des Zeichnens eintrifft.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::SyncSender;
use std::time::{Duration, Instant};

use krk_core::ablage::Datei;
// Die Grenze fuer lange Listen und der Kuerzer selbst wohnen seit dem
// 260910 im Kern: das Blatt auf Abruf braucht denselben Wortlaut, und der
// Kern kann die Oberflaeche nicht rufen.
use krk_core::ablage::neuerungen::gekuerzt;
// Die Grenze selbst braucht nur noch die Probe, die sie nachrechnet: der
// Kuerzer haelt sie im Kern.
#[cfg(test)]
use krk_core::ablage::neuerungen::HOECHSTENS_EINZELN;
use krk_core::heimordner::ort::Notizort;
use krk_core::heimordner::protokollname;
use krk_core::operation::{
    Abbruchgriff, Abschluss, Anlegetyp, Art, Bericht, Fernart, Fortschritt, Konfliktentscheid,
    Namensfehler, Uebersprungen, fehlerart, name_pruefen,
};
use krk_core::ort::Ort;
use krk_core::sprache::{Text, Zahlwort, anzahl, satz, text};
use krk_core::tasten::Kommando;
use krk_core::verzeichnis::Ordnermodell;
use krk_core::verzeichnis::sys::Ortszeit;
use krk_core::zwischenablage::Einfuegehindernis;

/// Wie lange eine Operation laufen muss, bevor die Vorgangsanzeige erscheint.
///
/// 150 ms lassen L8 ("Fortschritt in der Statuszeile sichtbar, 200 ms nach
/// Start") 50 ms Reserve. Eine Operation ueber 100 Eintraege oder 100 MB, die
/// C4 als Schwelle nennt, ist nach 150 ms nachweislich noch nicht fertig.
///
/// Der Name hiess bis zum 260804-1832 `BLATTVERZUG`. Er trug das Blatt in sich,
/// und das gibt es seit S16b nicht mehr.
pub const ANZEIGEVERZUG: Duration = Duration::from_millis(150);

/// Ob die Vorgangsanzeige jetzt faellig ist.
#[must_use]
pub fn anzeige_faellig(begonnen: Instant, jetzt: Instant) -> bool {
    jetzt.duration_since(begonnen) >= ANZEIGEVERZUG
}

// ----------------------------------------------------------------------
// Worauf ein Auftrag wirkt
// ----------------------------------------------------------------------

/// Die Eintraege, auf die ein Tastenbefehl wirkt.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Auswahl {
    /// Die vollen Pfade, in der Reihenfolge, in der sie auf dem Schirm stehen.
    pub pfade: Vec<PathBuf>,
    /// Je Pfad, an derselben Stelle wie in [`Self::pfade`], ob er ein Ordner
    /// ist, wie ihn das Ordnermodell fuehrt (`Eintrag::ist_ordner`).
    ///
    /// **Die Art reist mit, damit niemand sie auf dem Hauptfaden erfragen
    /// muss.** Eine Dateiadresse ueber `fileURLWithPath:` ohne `isDirectory:`
    /// fragt das Dateisystem, ob der Pfad ein Ordner ist; mit der Art aus dem
    /// Modell entsteht sie ohne Frage ([`Self::adressen`]). Eine Verknuepfung
    /// zaehlt, wie im Modell, nicht als Ordner: die Adresse ist dann die der
    /// Verknuepfung, und das System loest sie selbst auf.
    ///
    /// Gefuellt wird die Liste allein in [`betroffene`], und dort waechst sie
    /// mit [`Self::pfade`] im selben Schritt; die gleiche Laenge haelt dieser
    /// eine Bauort, und eine Probe prueft sie.
    pub ist_ordner: Vec<bool>,
    /// Wie viele davon Ordner sind. Die Rueckfrage vor dem Raeumen in den
    /// Papierkorb nennt die Zahl gesondert (C4).
    pub ordner: usize,
}

impl Auswahl {
    /// Ob gar nichts betroffen ist.
    #[must_use]
    pub fn ist_leer(&self) -> bool {
        self.pfade.is_empty()
    }

    /// Wie viele Eintraege betroffen sind.
    #[must_use]
    pub fn zahl(&self) -> usize {
        self.pfade.len()
    }

    /// Je betroffenen Eintrag sein Pfad und ob er ein Ordner ist, in
    /// Sichtreihenfolge: der Stoff einer Dateiadresse ueber
    /// `fileURLWithPath:isDirectory:`, die das Dateisystem nicht fragt.
    pub fn adressen(&self) -> impl Iterator<Item = (&Path, bool)> {
        debug_assert_eq!(
            self.pfade.len(),
            self.ist_ordner.len(),
            "die Auswahl fuehrt nicht je Pfad eine Art"
        );
        self.pfade
            .iter()
            .map(PathBuf::as_path)
            .zip(self.ist_ordner.iter().copied())
    }
}

/// Worauf ein Tastenbefehl im genannten Ordner wirkt (C4).
///
/// **Die Markierung hat den Vorrang, sonst gilt der Eintrag unter der
/// Auswahl.** Das ist die Regel jedes Zweifensterverwalters, und sie steht hier
/// einmal statt in jedem der vier Befehle. Gezaehlt werden allein die
/// *sichtbaren* Eintraege, in Sichtreihenfolge: eine Markierung, die der Nutzer
/// beim Druecken der Taste nicht vor sich hatte, gehoert nicht in den Auftrag.
#[must_use]
pub fn betroffene(modell: &Ordnermodell, ordner: &Path) -> Auswahl {
    let mut auswahl = Auswahl::default();
    for eintrag in betroffene_im_modell(modell) {
        auswahl.pfade.push(ordner.join(&eintrag.name));
        auswahl.ist_ordner.push(eintrag.ist_ordner());
        auswahl.ordner += usize::from(eintrag.ist_ordner());
    }
    auswahl
}

/// Die Namen der Eintraege, auf die ein Tastenbefehl wirkt, an jedem Ort.
///
/// Dieselbe Regel wie [`betroffene`] und nicht eine zweite: ein ferner Ort hat
/// keinen lokalen Pfad, also gehen die Namen hinaus, und der Rufer setzt sie
/// an den Ort (Entscheidung 9 des Plans der sftp-Ordner).
#[must_use]
pub fn betroffene_namen(modell: &Ordnermodell) -> Vec<String> {
    betroffene_im_modell(modell)
        .into_iter()
        .map(|eintrag| eintrag.name.clone())
        .collect()
}

/// Die Namen der betroffenen Eintraege und wie viele davon Ordner sind, an
/// jedem Ort, nach derselben Regel wie [`betroffene`].
///
/// Fuer die Loeschrueckfrage an einem fernen Ort, die wie die lokale die Zahl
/// der Ordner gesondert nennt (Entscheidung 12 des Plans der sftp-Ordner).
#[must_use]
pub fn betroffene_namen_und_ordnerzahl(modell: &Ordnermodell) -> (Vec<String>, usize) {
    let eintraege = betroffene_im_modell(modell);
    let ordnerzahl = eintraege
        .iter()
        .filter(|eintrag| eintrag.ist_ordner())
        .count();
    (
        eintraege
            .into_iter()
            .map(|eintrag| eintrag.name.clone())
            .collect(),
        ordnerzahl,
    )
}

/// Die betroffenen Eintraege in Sichtreihenfolge: die markierten, sonst der
/// unter der Auswahl. Die eine Stelle der Regel aus [`betroffene`].
fn betroffene_im_modell(modell: &Ordnermodell) -> Vec<&krk_core::verzeichnis::Eintrag> {
    let mut markiert = Vec::new();
    for zeile in 0..modell.zeilenzahl() {
        let Some(index) = modell.eintragsindex(zeile) else {
            continue;
        };
        if !modell.ist_markiert(index) {
            continue;
        }
        if let Some(eintrag) = modell.zeile(zeile) {
            markiert.push(eintrag);
        }
    }
    if !markiert.is_empty() {
        return markiert;
    }
    modell
        .auswahl_zeile()
        .and_then(|zeile| modell.zeile(zeile))
        .into_iter()
        .collect()
}

/// Auf welche Zeile ein Rechtsklick die Auswahl setzt und dabei die Markierung
/// aufhebt, **bevor** [`betroffene`] gefragt wird (Nutzerentscheide vom
/// 260812-1200 und vom 260907-0703).
///
/// `None` heisst: Auswahl und Markierung bleiben stehen. `Some(zeile)` heisst:
/// der Aufrufer hebt **jede** Markierung auf und setzt die Auswahl auf diese
/// Zeile, und zwar auf demselben Weg wie ein Tastenbefehl, damit die Vorschau
/// davon erfaehrt.
///
/// **Eine zweite Auswahlregel entsteht hier nicht.** [`betroffene`] bleibt
/// unangetastet und beantwortet weiterhin allein, worauf ein Befehl wirkt;
/// geaendert werden Auswahl und Markierung vor ihr. Der Datensatz der Runde 6,
/// `decisions/260812-1145_*_bewegt-ein-rechtsklick-in-der-dateiliste-die-auswahl.md`,
/// lehnte den Rechtsklick ohne jede Wirkung ausdruecklich ab, weil ein Menue,
/// das auf A zeigt und auf B wirkt, bei einem spaeteren Eintrag mit
/// zerstoerender Wirkung der teuerste Fehler einer Oberflaeche ist.
///
/// **Seit dem 260907 hebt der Klick die Markierung auf, und damit ist genau
/// jener Fehler geschlossen.** Bis dahin galt die dritte Moeglichkeit des
/// Datensatzes als abgelehnt, und der Preis stand hier ausgeschrieben: ein
/// Klick auf eine **un**markierte Zeile rueckte die Auswahl nach, aenderte aber
/// nichts am Ergebnis, weil die Markierung in [`betroffene`] den Vorrang
/// behaelt — das Menue zeigte auf A und wirkte auf B. Der Nutzer hat die
/// Moeglichkeit nun gewaehlt, so wie der Finder es haelt; Anzeige und Wirkung
/// fallen danach wieder zusammen.
///
/// **Die Ausnahme traegt die Antwort weiter.** Ist die angeklickte Zeile
/// markiert, bleiben Auswahl und Markierung stehen: wer dreissig Eintraege
/// markiert hat und mit rechts auf einen davon klickt, verliert nichts, und die
/// dreissig sind dann die betroffene Menge. Ist sie es nicht, faellt die
/// Markierung und die Auswahl rueckt auf die angeklickte Zeile.
///
/// **Der Klick auf keine Zeile hebt nichts auf**, und das ist der Zuschnitt der
/// Nutzerantwort: sie spricht von der unmarkierten **Zeile**. Ein Klick unter
/// die letzte Zeile oder auf die leere Flaeche laesst deshalb alles stehen,
/// statt eine Markierung wegzunehmen, auf die das Menue danach wirkt.
///
/// `angeklickt` ist die Zeile, die der Rufer aus dem Mausereignis gerechnet
/// hat, seit dem 260918 also der Wert von `NSTableView.rowAtPoint:` und nicht
/// mehr der von `clickedRow`; warum, sagt der Kopf von
/// `crate::appkit::tabelle`. An dieser Rechnung aendert der Wechsel nichts:
/// beide antworten ausserhalb jeder Zeile negativ. Drei Faelle fuehren
/// zu `None` und einer zu `Some`:
///
/// - **negativ** — der Klick fiel auf keine Zeile, also unter die letzte oder
///   auf die leere Flaeche der Liste. Er darf in keine Auswahl laufen.
/// - **ausserhalb der Sichtreihenfolge** — [`Ordnermodell::eintragsindex`]
///   findet keinen Eintrag, etwa in einer leeren Liste.
/// - **markiert** — die Ausnahme oben.
/// - sonst die angeklickte Zeile.
#[must_use]
pub fn rechtsklick_zielzeile(modell: &Ordnermodell, angeklickt: isize) -> Option<usize> {
    let zeile = usize::try_from(angeklickt).ok()?;
    let eintrag = modell.eintragsindex(zeile)?;
    if modell.ist_markiert(eintrag) {
        return None;
    }
    Some(zeile)
}

// ----------------------------------------------------------------------
// Was die Blattsperre selbst durchlaesst
// ----------------------------------------------------------------------

/// Was die Blattsperre selbst durchlaesst.
///
/// Genau der Abbruchbefehl.
///
/// **Das ist nicht dasselbe wie „was durchkommt, solange ein Blatt steht".**
/// Diese Regel ist einer von zwei Eingaengen; der zweite ist
/// `crate::kommandos::zulaessigkeit::immer_erreichbar`, das die Blattsperre
/// ausdruecklich mit aufhebt und drei weitere Befehle durchlaesst. Waehrend
/// eines Blattes kommen also **vier** Kommandos durch und nicht eines, und
/// welche vier, schreibt
/// `zulaessigkeit::waehrend_eines_blattes_kommen_genau_diese_vier_durch` aus.
/// Bis zum 260818 stand die Zusammenfassung hier in der verkuerzten Form, und
/// vier weitere Stellen im Baum haben sie von hier uebernommen
/// (`issues/260817-1302_*_zwei-weitere-stellen-tragen-die-verkuerzte-blattsperre-*.md`,
/// `issues/260817-1419_*_ein-vierter-traeger-der-verkuerzten-blattsperre-*.md`).
///
/// Alles uebrige geht unveraendert an AppKit weiter, damit das Blatt seine
/// eigene Tastaturbedienung behaelt und der Abgriff kein Ereignis ins Leere
/// schluckt.
///
/// **Ohne diese Sperre waere kein Blatt mit mehr als einer Antwort bedienbar.**
/// Der Tabulator liegt in `resources/default-keymap.toml` auf
/// `fenster_wechseln`; der Abgriff schluckte ihn und wechselte hinter dem Blatt
/// das aktive Dateifenster, statt den Fokus im Blatt weiterzuruecken. Ebenso
/// loeste die Taste Delete vor der stehenden Rueckfrage eine Loeschung in dem
/// Ordner dahinter aus.
///
/// **Eine laufende Operation zaehlt seit S16b nicht mehr dazu.** Bis dahin
/// sperrte dieselbe Regel auch, solange ein Vorgang lief, weil er ein Blatt
/// zeigte. Der Fortschritt steht jetzt in der Statuszeile, es gibt nichts mehr
/// zu sperren, und die Bedienbarkeit waehrend der Operation ist genau die
/// Zusage aus C4, um die es geht. Der Name bleibt und trifft ab hier genau:
/// die Regel gilt fuer ein stehendes Blatt.
#[must_use = "fallengelassen laeuft der Befehl an der Blattsperre vorbei"]
pub fn waehrend_blatt_erlaubt(kommando: Kommando) -> bool {
    kommando == Kommando::Abbrechen
}

// ----------------------------------------------------------------------
// Die Buendelung ohne Takt
// ----------------------------------------------------------------------

/// Die Buendelung der Fortschrittsmeldungen, ohne Zeitgeber.
///
/// Siehe den Modulkopf. `melden` sagt dem Vermittlerfaden, ob er den
/// Hauptfaden wecken soll; `gezeichnet` meldet vom Hauptfaden zurueck, dass der
/// naechste Weckruf wieder gebraucht wird.
#[derive(Debug, Default)]
pub struct Buendelung {
    /// Wahr, solange ein Weckruf unterwegs oder unbearbeitet ist.
    offen: AtomicBool,
}

impl Buendelung {
    /// Eine Buendelung ohne ausstehenden Weckruf.
    #[must_use]
    pub const fn neu() -> Self {
        Self {
            offen: AtomicBool::new(false),
        }
    }

    /// Meldet einen Fortschritt. Liefert, ob der Hauptfaden zu wecken ist.
    ///
    /// Der Tausch ist atomar, damit zwei Arbeitsfaeden nicht beide `false`
    /// lesen und beide wecken. KRK laeuft heute mit einem, und die Richtigkeit
    /// haengt nicht daran.
    #[must_use = "die Antwort ist der Weckruf, und der Aufruf schaltet dabei `offen` um; fallengelassen geht der Zeichendurchgang verloren"]
    pub fn melden(&self) -> bool {
        !self.offen.swap(true, Ordering::AcqRel)
    }

    /// Der Hauptfaden hat den Stand uebernommen.
    ///
    /// **Vor** dem Lesen des Standes zu rufen, nicht danach: sonst faellt eine
    /// Meldung, die waehrend des Zeichnens eintrifft, zwischen die beiden
    /// Schritte und wird nie gezeichnet.
    pub fn gezeichnet(&self) {
        self.offen.store(false, Ordering::Release);
    }

    /// Ob gerade ein Weckruf aussteht. Nur zum Ablesen und fuer die Pruefung.
    #[cfg(test)]
    #[must_use]
    pub fn steht_aus(&self) -> bool {
        self.offen.load(Ordering::Acquire)
    }
}

// ----------------------------------------------------------------------
// Der Zustand, den beide Faeden teilen
// ----------------------------------------------------------------------

/// Ein Namenskonflikt, der auf die Antwort des Nutzers wartet (C4).
pub struct Konfliktfrage {
    /// Der Eintrag, der uebertragen werden soll.
    pub quelle: PathBuf,
    /// Der Eintrag, der schon da ist.
    pub ziel: PathBuf,
    /// Der Weg zurueck zum Arbeitsfaden.
    pub antwort: SyncSender<Konfliktentscheid>,
}

/// Was der Hauptfaden anzeigt, gefuellt vom Vermittlerfaden.
#[derive(Default)]
pub struct Anzeigestand {
    /// Der neueste Zwischenstand.
    pub fortschritt: Option<Fortschritt>,
    /// Die uebersprungenen Eintraege, in der Reihenfolge ihres Auftretens.
    pub uebersprungen: Vec<Uebersprungen>,
    /// Eine unbeantwortete Konfliktfrage.
    pub konflikt: Option<Konfliktfrage>,
    /// Der Abschlussbericht. Kommt genau einmal und zuletzt.
    pub bericht: Option<Bericht>,
}

/// Der Zustand eines laufenden Vorgangs, geteilt zwischen Haupt- und
/// Vermittlerfaden.
pub struct Vorgangszustand {
    /// Die Buendelung der Weckrufe.
    pub buendelung: Buendelung,
    /// Der Griff an das Abbruchkennzeichen des Laufs.
    ///
    /// **Das Kennzeichen des Laufs selbst und keine Kopie davon.** Bis zum
    /// 260805 stand hier ein zweiter `AtomicBool`: der Hauptfaden setzte ihn,
    /// und der Vermittlerfaden reichte ihn an den Lauf weiter, sobald die
    /// naechste Meldung ihn aufweckte. Bei einer Operation, die ueber Sekunden
    /// nichts meldet, wirkte der Abbruch entsprechend spaet
    /// (`issues/260804-1816_*_der-abbruchwunsch-erreicht-den-lauf-erst-mit-der-naechsten-meldung.md`).
    /// Seit `Lauf::abbruchgriff` das Kennzeichen herausgibt, setzt der
    /// Hauptfaden es unmittelbar, und der Arbeitsfaden liest es beim naechsten
    /// Eintrag oder im Statusrueckruf von `copyfile(3)`.
    abbruch: Abbruchgriff,
    stand: Mutex<Anzeigestand>,
}

impl Vorgangszustand {
    /// Ein leerer Zustand zu einem eben gestarteten Lauf.
    #[must_use]
    pub fn neu(abbruch: Abbruchgriff) -> Self {
        Self {
            buendelung: Buendelung::neu(),
            abbruch,
            stand: Mutex::new(Anzeigestand::default()),
        }
    }

    /// Der Nutzer hat abgebrochen.
    pub fn abbrechen(&self) {
        self.abbruch.abbrechen();
    }

    /// Reicht eine Aenderung an den Anzeigestand durch.
    ///
    /// Ein vergifteter Mutex wird uebergangen: er entstuende nur aus einem
    /// Absturz auf dem anderen Faden, und ein zweiter Absturz hier machte den
    /// ersten nicht besser.
    pub fn aendern<T>(&self, aendern: impl FnOnce(&mut Anzeigestand) -> T) -> T {
        let mut stand = match self.stand.lock() {
            Ok(stand) => stand,
            Err(vergiftet) => vergiftet.into_inner(),
        };
        aendern(&mut stand)
    }
}

// ----------------------------------------------------------------------
// Die Texte, die der Nutzer liest
// ----------------------------------------------------------------------

/// Was die Zeile ueber den Abbruch sagt.
///
/// Er hat mit dem Blatt seine Schaltflaeche verloren und liegt weiter auf
/// `esc` (`resources/default-keymap.toml`, Kennung `abbrechen`). Damit der
/// Nutzer ihn findet, nennt die Zeile ihn; das ist die Antwort auf den
/// Einwand, eine Zeile am Fuss sei leichter zu uebersehen als ein Blatt. Der
/// Wortlaut steht in der Sprachtabelle unter `VorgangAbbruchhinweis`; die
/// Mittelpunkte, die die Zeile als Trenner fuehrt, stehen in den zwei
/// Vorgangssaetzen selbst, weil die Statuszeile einzeilig ist
/// (`NSTextField::setMaximumNumberOfLines(1)`) und ein Umbruch dort
/// abgeschnitten statt gelesen wuerde.
#[must_use]
fn abbruchhinweis() -> &'static str {
    text(Text::VorgangAbbruchhinweis)
}

/// Was ein laufender Vorgang ist, aus der Sicht der Anzeige: ein lokaler
/// Auftrag oder einer, bei dem eine Seite auf einem Server liegt
/// (Entscheidung 2 und 9 des Plans der sftp-Ordner).
///
/// **Die Anzeige verzweigt hier und nicht an jedem Rufer.** Zeile,
/// Abbruchzeile, Abschlusstext und die Wahl des Konfliktblattes nehmen diesen
/// Wert; die Rechnungen ueber [`Art`] darunter bleiben, was sie waren, und die
/// ferne Haelfte steht je daneben, vollstaendig ueber [`Fernart`] und ohne
/// Auffangzweig.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Vorgangsart {
    /// Ein Auftrag der lokalen Maschine.
    Lokal(Art),
    /// Ein Auftrag mit einer Seite auf einem Server.
    Fern(Fernart),
}

/// Womit eine Operation in der Zeile benannt wird.
///
/// Eine vollstaendige Fallunterscheidung ueber [`Art`] und [`Fernart`], die
/// ihre Variante auf einen Schluessel der Sprachtabelle abbildet; ein weiterer
/// Wert haelt den Bau an. Ein ferner Vorgang heisst wie der lokale derselben
/// Art.
#[must_use]
fn ueberschrift(art: &Vorgangsart) -> &'static str {
    match art {
        Vorgangsart::Lokal(Art::Kopieren { .. }) | Vorgangsart::Fern(Fernart::Kopieren { .. }) => {
            text(Text::VorgangsartKopieren)
        }
        Vorgangsart::Lokal(Art::Verschieben { .. })
        | Vorgangsart::Fern(Fernart::Verschieben { .. }) => text(Text::VorgangsartVerschieben),
        Vorgangsart::Lokal(Art::InDenPapierkorb) => text(Text::VorgangsartInDenPapierkorb),
        Vorgangsart::Lokal(Art::EndgueltigLoeschen) | Vorgangsart::Fern(Fernart::Loeschen) => {
            text(Text::VorgangsartEndgueltigLoeschen)
        }
        Vorgangsart::Lokal(Art::UmbenennenImStapel { .. })
        | Vorgangsart::Fern(Fernart::Umbenennen { .. }) => text(Text::VorgangsartUmbenennen),
        Vorgangsart::Fern(Fernart::Anlegen { .. }) => text(Text::VorgangsartAnlegen),
        Vorgangsart::Lokal(Art::Zippen { .. }) => text(Text::VorgangsartPacken),
        Vorgangsart::Lokal(Art::Entpacken { .. }) => text(Text::VorgangsartEntpacken),
        Vorgangsart::Lokal(Art::Duplizieren { .. }) => text(Text::VorgangsartDuplizieren),
    }
}

/// Ob der Vorgang genau **eine** Zieldatei erzeugt.
///
/// Die zweite vollstaendige Rechnung ueber [`Art`], und sie steht neben der
/// ersten: wer einen weiteren Wert hinzufuegt, findet die Stellen an einem
/// Fleck statt verstreut. Seit dem 260907 steht [`ersetzungsweg`] als dritte
/// daneben, und [`konfliktgestalt`] fasst diese beiden zusammen, weil sie
/// dieselbe Frage an dieselbe [`Art`] stellen.
///
/// **Gefragt wird sie vom Konfliktblatt**, das in dieser Lage drei Antworten
/// statt vier zeigt und das Ankreuzfeld „fuer alle weiteren" weglaesst: es
/// haette keinen Gegenstand, und „Ueberspringen" fiele mit „Abbrechen"
/// zusammen, weil der Vorgang danach ohnehin endet. So hat der Nutzer es am
/// 260824-2120 gewaehlt
/// (`decisions/260825-0711_*_welche-antworten-bietet-das-konfliktblatt-bei-genau-einer-zieldatei.md`,
/// Moeglichkeit 2).
///
/// Die Werte und ihre Antwort:
///
/// | Art | genau ein Ziel | warum |
/// |---|---|---|
/// | Kopieren | nein | je Quelle ein Ziel |
/// | Verschieben | nein | ebenso |
/// | InDenPapierkorb | nein | kein Ziel, und kein Konflikt |
/// | EndgueltigLoeschen | nein | ebenso |
/// | UmbenennenImStapel | nein | je Quelle ein neuer Name |
/// | Zippen | **ja** | ein Archiv fuer den ganzen Lauf |
/// | Entpacken | wenn genau ein Archiv | je Archiv ein Zielordner |
/// | Duplizieren | **ja** | eine Quelle, ein Duplikat |
///
/// **Das Duplizieren erzeugt genau ein Ziel und stellt trotzdem nicht die
/// Frage dieses Blattes.** Sein Konflikt ist ein vergebener Name, und gefragt
/// wird nach einem anderen Namen und nie nach dem Ersetzen
/// (`krk_core::operation::Art::Duplizieren`). Der Wert steht hier, weil die
/// Rechnung vollstaendig ist und die Aussage stimmt.
///
/// **Das Entpacken haengt an einer Zahl und nicht am Wert**, und das ist die
/// Folge der dritten Nutzerentscheidung dieser Runde: seit ein Vorgang mehrere
/// Archive tragen kann, wird der Zielordner-Konflikt je Archiv gefragt, und
/// dann traegt das Ankreuzfeld wieder seinen Gegenstand. Bei genau einem Archiv
/// traegt es ihn nicht, und die Antwort ist dieselbe wie beim Packen.
///
/// `#[must_use]`: der Rueckgabewert entscheidet, welche Gestalt das Blatt
/// annimmt; fiele er still weg, stuende das Blatt in der vierantwortigen
/// Gestalt da, ohne dass eine Probe es saehe.
///
/// Gefragt wird sie ueber [`konfliktgestalt`], das seit dem 260930 allein
/// [`konfliktform`] ruft, und die eine Stelle, die jenes ruft, ist
/// `Anwendungsdelegierter::konflikt_fragen`; sie reicht die Vorgabe an
/// `crate::appkit::blaetter::konflikt::zeigen` weiter. Das Blatt selbst kennt
/// die [`Art`] nicht und soll sie nicht kennenlernen.
#[must_use]
pub fn erzeugt_genau_ein_ziel(art: &Art) -> bool {
    match art {
        Art::Kopieren { .. }
        | Art::Verschieben { .. }
        | Art::InDenPapierkorb
        | Art::EndgueltigLoeschen
        | Art::UmbenennenImStapel { .. } => false,
        Art::Zippen { .. } | Art::Duplizieren { .. } => true,
        Art::Entpacken { ziele } => ziele.len() == 1,
    }
}

/// Wohin der Eintrag geht, der am Ziel steht, wenn der Nutzer ihn ersetzen
/// laesst.
///
/// **Die beiden Werte sind zwei verschiedene Wirkungen und nicht zwei
/// Schreibweisen derselben**, und genau deshalb gibt es sie: seit dem 260825
/// raeumt das Packen und das Entpacken den vorhandenen Eintrag in den
/// Papierkorb, waehrend das Kopieren und das Verschieben ihn ueber
/// `krk_core::operation::loeschen::baum_entfernen` endgueltig fallen lassen.
/// Der Nutzer hat am 260907 entschieden, dass die Ungleichheit bleibt und die
/// Schaltflaeche sagt, was sie tut
/// (`decisions/260826-1221_*_raeumt-ueberschreiben-auch-beim-kopieren-und-verschieben-in-den-papierkorb.md`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Ersetzungsweg {
    /// Der vorhandene Eintrag geht in den Papierkorb und ist von dort zu holen.
    Papierkorb,
    /// Der vorhandene Eintrag faellt endgueltig und ist nicht zu holen.
    Endgueltig,
}

/// Welchen Weg das Ersetzen des vorhandenen Eintrags bei dieser [`Art`] nimmt.
///
/// Die dritte vollstaendige Rechnung ueber [`Art`], und sie steht neben den
/// beiden anderen: wer einen weiteren Wert hinzufuegt, findet alle drei Stellen
/// an einem Fleck.
///
/// **Geraten wird hier nichts.** Jeder Wert bekommt den Weg, den sein
/// Ausfuehrungszweig im Kern wirklich nimmt, und die Fallunterscheidung hat
/// keinen Auffangzweig: eine weitere Vorgangsart haelt den Bau an, statt still
/// in eine Beschriftung zu fallen, die ihre Wirkung falsch ansagt.
///
/// Die Werte, ihr Weg und die Stelle, die ihn nimmt:
///
/// | Art | Weg | wer raeumt |
/// |---|---|---|
/// | Kopieren | endgueltig | `ziel_klaeren` ueber `loeschen::baum_entfernen` |
/// | Verschieben | endgueltig | dieselbe Stelle |
/// | InDenPapierkorb | endgueltig | **niemand**, siehe unten |
/// | EndgueltigLoeschen | endgueltig | **niemand**, siehe unten |
/// | UmbenennenImStapel | endgueltig | **niemand**, siehe unten |
/// | Zippen | Papierkorb | `zielarchiv_klaeren` ueber die `Papierkorb`-Schnittstelle |
/// | Entpacken | Papierkorb | `zielordner_klaeren` ueber dieselbe Schnittstelle |
/// | Duplizieren | endgueltig | **niemand**, siehe unten |
///
/// **Bei den Arten, die nie nach dem Ersetzen fragen, raeumt niemand, und sie
/// bekommen trotzdem einen Wert.** Weder das Raeumen in den Papierkorb noch
/// das Stapel-Umbenennen ruft `Steuerung::konflikt_loesen`; das Konfliktblatt
/// steht in beiden Faellen nicht, und welchen Wert sie tragen, sieht der Nutzer
/// heute nicht. **Das Duplizieren ersetzt nie**: es ruft `konflikt_loesen`
/// ebenso wenig, seine Frage bei einem vergebenen Namen geht ueber
/// `Steuerung::namen_erfragen` und lautet „unter welchem anderen Namen?", und
/// jede Antwort, die kein Name ist, beendet den Vorgang, ohne etwas anzulegen.
/// Eine Beschriftung ueber das Ersetzen hat an ihm keinen Gegenstand. Alle
/// diese Arten tragen `Endgueltig`, weil von den zwei moeglichen Irrtuemern nur
/// einer etwas kostet: eine Beschriftung, die zu viel ankuendigt, erschreckt
/// einmal; eine, die zu wenig ankuendigt, laesst den Nutzer eine Datei fuer
/// holbar halten, die weg ist. Wer einer dieser Arten spaeter einen Zweig gibt,
/// der ersetzt, aendert die Zeile hier mit.
///
/// `#[must_use]`: der Rueckgabewert entscheidet die Beschriftung der ersten
/// Schaltflaeche des Konfliktblattes; fiele er still weg, stuende dort der Weg
/// des jeweils anderen Falles.
#[must_use]
pub fn ersetzungsweg(art: &Art) -> Ersetzungsweg {
    match art {
        Art::Kopieren { .. } | Art::Verschieben { .. } => Ersetzungsweg::Endgueltig,
        // Die Arten, die nie nach dem Ersetzen fragen; die Begruendung steht im
        // Doc-Kommentar.
        Art::InDenPapierkorb
        | Art::EndgueltigLoeschen
        | Art::UmbenennenImStapel { .. }
        | Art::Duplizieren { .. } => Ersetzungsweg::Endgueltig,
        Art::Zippen { .. } | Art::Entpacken { .. } => Ersetzungsweg::Papierkorb,
    }
}

/// Was die [`Art`] eines Vorgangs dem Konfliktblatt vorgibt.
///
/// **Beide Angaben zusammen und nicht einzeln**, weil sie dieselbe Frage an
/// dieselbe [`Art`] stellen und beide auf demselben Weg zum Blatt gehen. Das
/// Blatt kennt die [`Art`] weiterhin nicht und soll sie nicht kennenlernen; es
/// bekommt diese Vorgabe und sonst nichts.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Konfliktgestalt {
    /// Ob der Vorgang genau **eine** Zieldatei erzeugt; siehe
    /// [`erzeugt_genau_ein_ziel`].
    pub genau_ein_ziel: bool,
    /// Wohin der ersetzte Eintrag geht; siehe [`ersetzungsweg`].
    pub ersetzung: Ersetzungsweg,
}

/// Die Vorgabe des Konfliktblattes fuer diese [`Art`].
///
/// Gefragt wird sie an genau einer Stelle, naemlich in [`konfliktform`], und
/// ueber deren Wert reicht `Anwendungsdelegierter::konflikt_fragen` sie an
/// `crate::appkit::blaetter::konflikt::zeigen` weiter. Bis zum 260930 fragte
/// `konflikt_fragen` unmittelbar; seit das Duplizieren seine Konfliktfrage mit
/// einem anderen Blatt beantwortet, steht die Wahl des Blattes davor.
///
/// `#[must_use]`: sie rechnet nur und wirkt nicht; fiele sie still weg, bekaeme
/// das Blatt eine Vorgabe, die niemand gerechnet hat.
#[must_use]
pub fn konfliktgestalt(art: &Art) -> Konfliktgestalt {
    Konfliktgestalt {
        genau_ein_ziel: erzeugt_genau_ein_ziel(art),
        ersetzung: ersetzungsweg(art),
    }
}

/// Mit welchem Blatt der Hauptfaden die Konfliktfrage einer [`Art`]
/// beantwortet (260930).
///
/// **Zwei Fragen reisen ueber denselben Kanal**, und sie brauchen zwei
/// Blaetter. Das Kopieren, Verschieben, Packen und Entpacken fragen „am Ziel
/// steht schon ein Eintrag, was nun?" und bekommen das Konfliktblatt mit den
/// Antworten Ersetzen, Ueberspringen, Umbenennen, Abbrechen. Das Duplizieren
/// fragt „der Name ist vergeben, unter welchem anderen?" und bekommt das
/// Namensblatt erneut, mit dem Grund unter dem Feld; eine Antwort, die
/// ersetzt, gibt es auf diesem Weg nicht (`krk_core::operation::Art::Duplizieren`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Konfliktform {
    /// Das Konfliktblatt, mit dieser Vorgabe.
    Blatt(Konfliktgestalt),
    /// Das Namensblatt, erneut, mit dem zuletzt versuchten Namen als Vorgabe
    /// und dem Grund unter dem Feld.
    Namensnachfrage,
}

/// Die Vorgabe des Konfliktblattes fuer einen fernen Vorgang.
///
/// Das Gegenstueck zu [`konfliktgestalt`], vollstaendig ueber [`Fernart`] und
/// ohne Auffangzweig. Kopieren und Verschieben mit einer fernen Seite haben je
/// Quelle ein Ziel, und „Ueberschreiben“ entfernt dort endgueltig wie lokal
/// (`krk_core::operation::fern`), also dieselbe Gestalt wie die lokalen zwei.
///
/// **Umbenennen, Anlegen und Loeschen fragen nie**: ein vergebener Name laesst
/// die ersten beiden scheitern, wie lokal, und das Loeschen hat kein Ziel. Sie
/// bekommen trotzdem einen Wert, aus dem Grund, den [`ersetzungsweg`] fuer die
/// lokalen Arten ohne Frage ausschreibt; Umbenennen und Anlegen haetten genau
/// ein Ziel.
#[must_use]
pub fn fern_konfliktgestalt(art: &Fernart) -> Konfliktgestalt {
    match art {
        Fernart::Kopieren { .. } | Fernart::Verschieben { .. } | Fernart::Loeschen => {
            Konfliktgestalt {
                genau_ein_ziel: false,
                ersetzung: Ersetzungsweg::Endgueltig,
            }
        }
        Fernart::Umbenennen { .. } | Fernart::Anlegen { .. } => Konfliktgestalt {
            genau_ein_ziel: true,
            ersetzung: Ersetzungsweg::Endgueltig,
        },
    }
}

/// Welches Blatt die Konfliktfrage dieser [`Art`] bekommt.
///
/// Die vierte vollstaendige Rechnung ueber [`Art`] in dieser Datei, und wie
/// die drei davor ohne Auffangzweig: eine weitere Vorgangsart haelt den Bau
/// hier an, statt still das Konfliktblatt zu bekommen, das fuer sie das
/// Ersetzen anboete. Gefragt wird sie an genau einer Stelle,
/// `Anwendungsdelegierter::konflikt_fragen`, die ueber den Wert vollstaendig
/// verzweigt.
///
/// **Die Arten, die nie fragen, bekommen trotzdem einen Wert**, denselben wie
/// bei [`ersetzungsweg`] und aus demselben Grund: die Rechnung ist
/// vollstaendig, und ein Zweig, der spaeter fragt, findet seine Zeile vor.
///
/// `#[must_use]`: der Wert entscheidet, welches Blatt aufgeht; fiele er still
/// weg, stuende das Konfliktblatt vor einer Frage, die es nicht beantworten
/// kann.
///
/// **Ein ferner Vorgang bekommt das Konfliktblatt wie lokal**, mit der
/// Vorgabe aus [`fern_konfliktgestalt`].
#[must_use]
pub fn konfliktform(art: &Vorgangsart) -> Konfliktform {
    match art {
        Vorgangsart::Lokal(art) => match art {
            Art::Duplizieren { .. } => Konfliktform::Namensnachfrage,
            Art::Kopieren { .. }
            | Art::Verschieben { .. }
            | Art::InDenPapierkorb
            | Art::EndgueltigLoeschen
            | Art::UmbenennenImStapel { .. }
            | Art::Zippen { .. }
            | Art::Entpacken { .. } => Konfliktform::Blatt(konfliktgestalt(art)),
        },
        Vorgangsart::Fern(art) => Konfliktform::Blatt(fern_konfliktgestalt(art)),
    }
}

/// Die Zeile, die waehrend eines laufenden Vorgangs in der Statuszeile steht.
///
/// Sie nennt vier Dinge: was laeuft, wie weit es ist, worauf es wirkt und wie
/// man es abbricht. Der Abbruchhinweis steht am Ende und nicht am Anfang, weil
/// der Stand die Angabe ist, auf die der Nutzer wartet.
///
/// **Zwei Zahlen, weil eine von beiden je nach Fall nichts sagt.** Die Zahl der
/// Eintraege ist die des Kerns: was die Operation angefasst hat. Beim
/// Verschieben innerhalb eines Datentraegers ist das genau ein Eintrag je
/// Position, weil `rename(2)` den Inhalt nie beruehrt; beim Kopieren desselben
/// Ordners sind es Hunderte. Die Zahl der Positionen daneben ist ueber alle
/// Faelle dieselbe. Der Widerspruch ist als Defekt
/// `issues/260804-1649_*_die-gemeldete-eintragszahl-bedeutet-beim-verschieben-etwas-anderes-als-beim-kopieren.md`
/// festgehalten; dieser Schritt entscheidet ihn nicht, er zeigt beide Zahlen
/// nebeneinander und benennt sie.
#[must_use]
pub fn vorgangszeile(
    art: &Vorgangsart,
    fortschritt: Option<&Fortschritt>,
    positionen: usize,
) -> String {
    let was = ueberschrift(art);
    let Some(fortschritt) = fortschritt else {
        return satz(
            Text::VorgangWirdVorbereitet,
            &[
                ("was", &was),
                ("positionen", &positionen_text(positionen)),
                ("abbruch", &abbruchhinweis()),
            ],
        );
    };
    let name = fortschritt
        .eintrag
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    satz(
        Text::VorgangZeile,
        &[
            ("was", &was),
            ("eintraege", &eintraege_text(fortschritt.eintraege as usize)),
            ("menge", &menge(fortschritt.bytes)),
            ("positionen", &positionen_text(positionen)),
            ("name", &name),
            ("abbruch", &abbruchhinweis()),
        ],
    )
}

/// Die Zeile, sobald der Nutzer den Abbruch angefordert hat.
///
/// Der Vorgang laeuft bis zu seinem Bericht weiter; die Zeile sagt das, statt
/// stehen zu bleiben, als waere nichts geschehen. Der Abbruchhinweis faellt
/// weg, weil er beantwortet ist.
#[must_use]
pub fn abbruchzeile(art: &Vorgangsart) -> String {
    satz(Text::VorgangWirdAbgebrochen, &[("was", &ueberschrift(art))])
}

/// Die Meldung auf einen zweiten Operationsbefehl waehrend eines laufenden
/// Vorgangs (C4).
///
/// KRK haelt genau einen Vorgang. Eine Warteschlange waere die andere Antwort;
/// sie baut einen Zustand mehr, den keine Zusage verlangt.
#[must_use]
pub fn schon_ein_vorgang(art: &Vorgangsart) -> String {
    satz(Text::VorgangSchonEiner, &[("was", &ueberschrift(art))])
}

/// Die Meldung, die nach dem Ende eines Vorgangs in der Statuszeile steht.
///
/// Nach einem Abbruch nennt sie, wie viele Eintraege bereits uebertragen wurden
/// (C4).
///
/// **`ausgelassen` sind Eintraege, die gar nicht erst in den Auftrag kamen**
/// (Runde 17), und deshalb steht ihre Zahl **hinter** der der uebersprungenen:
/// uebersprungen hat der Vorgang, was er angefasst und liegengelassen hat,
/// ausgelassen ist, was ihm nie vorlag. Zip und Unzip nehmen einen markierten
/// Eintrag aus dem Lauf, wenn derselbe Lauf ihn als Ziel anlegt
/// (`crate::kommandos::kontextmenue`); ohne diesen Halbsatz taete der Befehl
/// wortlos weniger, als der Nutzer markiert hat
/// (`issues/260825-1249_*_der-schnitt-nimmt-markierte-eintraege-aus-dem-lauf-*`).
/// Jeder andere Weg reicht hier null herein; welche und warum, steht bei
/// `Vorgang::ausgelassen`.
#[must_use]
pub fn abschlusstext(
    art: &Vorgangsart,
    bericht: &Bericht,
    positionen: usize,
    ausgelassen: usize,
) -> String {
    let was = ueberschrift(art);
    let uebertragen = satz(
        Text::VorgangUebertragen,
        &[
            ("eintraege", &eintraege_text(bericht.eintraege as usize)),
            ("menge", &menge(bericht.bytes)),
            ("positionen", &positionen_text(positionen)),
        ],
    );
    let werte: [(&str, &dyn std::fmt::Display); 2] = [("was", &was), ("uebertragen", &uebertragen)];
    let mut meldung = match bericht.abschluss {
        Abschluss::Abgebrochen => satz(Text::VorgangAbgebrochen, &werte),
        Abschluss::Fertig => satz(Text::VorgangFertig, &werte),
    };
    // Die zwei Zusaetze sind je ein Zahlwort und kein Satz mit eingesetzter
    // Zahl: in einer Sprache, die das Mitwort an die Zahl angleicht, haengt
    // mehr als das Hauptwort an der Einzahl.
    if !bericht.uebersprungen.is_empty() {
        meldung.push_str(&anzahl(
            Zahlwort::VorgangUebersprungen,
            bericht.uebersprungen.len() as u64,
            &[],
        ));
    }
    if ausgelassen > 0 {
        meldung.push_str(&anzahl(
            Zahlwort::VorgangAusgelassen,
            ausgelassen as u64,
            &[],
        ));
    }
    meldung
}

/// Ob ein Duplizierlauf sein Duplikat angelegt hat (260930).
///
/// **Gefragt wird am Bericht und nicht am Dateisystem**: der Hauptfaden
/// stellt keinen Systemaufruf. Ja heisst [`Abschluss::Fertig`] und genau ein
/// uebertragener Eintrag; ein abgebrochener Lauf und ein Lauf, der die eine
/// Quelle uebersprungen hat, haben nichts angelegt, und die Auswahl bleibt
/// dann, wo sie war (Entscheidung 9 des Plans
/// `260930-1928_*_plan-kontextmenue-traegt-duplizieren-mit-namensblatt.md`).
///
/// Ein Rufer, der Abschlusszweig `Art::Duplizieren` in
/// `Anwendungsdelegierter::vorgang_beenden`.
#[must_use]
pub fn duplikat_entstanden(bericht: &Bericht) -> bool {
    bericht.abschluss == Abschluss::Fertig && bericht.eintraege == 1
}

/// Die Abschlussliste der uebersprungenen Eintraege mit ihrem Grund (C4).
///
/// `None`, wenn nichts uebersprungen wurde: dann gibt es kein Blatt.
#[must_use]
pub fn uebersprungenliste(uebersprungen: &[Uebersprungen]) -> Option<(String, String)> {
    if uebersprungen.is_empty() {
        return None;
    }
    let frage = anzahl(
        Zahlwort::UebersprungenFrage,
        uebersprungen.len() as u64,
        &[],
    );
    // Gebaut werden alle Zeilen und gekuerzt wird danach. Der umgekehrte Weg
    // (erst `take`, dann zaehlen) sparte das Formatieren der weggeworfenen
    // Zeilen und verlangte dafuer den Wortlaut „… und N weitere" ein zweites
    // Mal hier; genau den traegt [`gekuerzt`] an seiner einen Stelle.
    let zeilen: Vec<String> = uebersprungen
        .iter()
        .map(|eintrag| {
            let name = eintrag.pfad.file_name().map_or_else(
                || eintrag.pfad.display().to_string(),
                |name| name.to_string_lossy().into_owned(),
            );
            satz(
                Text::UebersprungenZeile,
                &[("name", &name), ("grund", &eintrag.grund)],
            )
        })
        .collect();
    Some((frage, gekuerzte_liste(zeilen)))
}

/// Zeilen fuer ein Hinweisblatt, untereinander und so gekuerzt, dass das Blatt
/// auf den Schirm passt. Der zweite Rufer ist `crate::pinumstellung`.
#[must_use]
pub fn gekuerzte_liste(zeilen: Vec<String>) -> String {
    gekuerzt(zeilen).join("\n")
}

// ----------------------------------------------------------------------
// Anlegen und Umbenennen im Stapel (C4, Schritt 17)
// ----------------------------------------------------------------------

/// Was einer der beiden Anlegebefehle anlegt (C4).
///
/// Eine Aufzaehlung und keine zwei Befehlswege: die Frage an den Nutzer, die
/// Namenspruefung und die Auswahl auf dem neuen Eintrag sind fuer Ordner und
/// Datei dieselben. Verschieden ist allein die Kernfunktion, die den Eintrag
/// anlegt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Anlegeart {
    /// Ein Ordner (`f7`, `shift+cmd+n`).
    Ordner,
    /// Eine leere Datei (`ctrl+cmd+n`).
    Datei,
}

impl Anlegeart {
    /// Was der Kern an einem fernen Ort anlegt (Entscheidung 11 des Plans der
    /// sftp-Ordner).
    #[must_use]
    pub fn anlegetyp(self) -> Anlegetyp {
        match self {
            Anlegeart::Ordner => Anlegetyp::Ordner,
            Anlegeart::Datei => Anlegetyp::Datei,
        }
    }

    /// Die Frage in der Kopfzeile des Eingabeblattes.
    #[must_use]
    pub fn frage(self) -> &'static str {
        match self {
            Anlegeart::Ordner => text(Text::AnlegenFrageOrdner),
            Anlegeart::Datei => text(Text::AnlegenFrageDatei),
        }
    }

    /// Die Beschriftung der bestaetigenden Schaltflaeche.
    #[must_use]
    pub fn bestaetigen(self) -> &'static str {
        text(Text::AnlegenBestaetigen)
    }
}

/// Ob „Leere Datei anlegen“ an diesem Ort den Namen eines Protokolls bildet:
/// der Ort ist lokal und liegt unmittelbar als `minutes/` im geltenden
/// Notizordner (C4.2 und C4.6 des Spec
/// `261111-0809-spec-menue-navigation-und-notizordner-mit-minutes.md`).
///
/// **Kein Systemaufruf**: gefragt wird
/// [`Heimordner::ist_protokollordner`](krk_core::heimordner::Heimordner::ist_protokollordner),
/// ein Textvergleich gegen die zwei Formen, die der Notizordner haelt. Ein
/// Ordner auf einem Server und einer in einem Archiv sind es nie, und ohne
/// geltenden Notizort ist es keiner; der Schutzort aus `heimgriff::lesen`
/// zaehlt hier nicht, denn dort legt KRK nichts an. Unter einer dritten
/// Schreibweise desselben Ordners ist die Antwort nein, und die Datei
/// entsteht unter dem getippten Namen.
#[must_use]
pub fn im_protokollordner(notizort: &Notizort, ort: &Ort) -> bool {
    match (notizort, ort) {
        (Ok(heim), Ort::Lokal(ordner)) => heim.ist_protokollordner(ordner),
        (Ok(_), Ort::Fern(_) | Ort::Archiv(_)) | (Err(_), _) => false,
    }
}

/// Ob dieses Anlegen den Namen eines Protokolls bildet: allein eine Datei im
/// Protokollordner. Die eine Stelle der Bedingung, gefragt vom Hinweis im
/// Blatt ([`anlegehinweis`]) und vom Namen ([`anlegename`]), damit das Blatt
/// nie etwas anderes ankuendigt, als entsteht.
fn bildet_protokollnamen(art: Anlegeart, im_protokollordner: bool) -> bool {
    match art {
        Anlegeart::Datei => im_protokollordner,
        Anlegeart::Ordner => false,
    }
}

/// Die Zeile unter dem Feld des Namensblatts, oder `None`, wenn der getippte
/// Name der entstehende ist (C4.10).
#[must_use]
pub fn anlegehinweis(art: Anlegeart, im_protokollordner: bool) -> Option<&'static str> {
    bildet_protokollnamen(art, im_protokollordner).then(|| text(Text::ProtokollnameHinweis))
}

/// Warum [`anlegename`] keinen Namen nennt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Anlegehindernis {
    /// Die Ortszeit liess sich nicht bestimmen, und ohne sie hat ein
    /// Protokoll keinen Namen. Angelegt wird dann nichts: eine Datei unter
    /// dem getippten Namen waere in `minutes/` genau die, die der Hinweis im
    /// Blatt ausgeschlossen hat.
    OhneOrtszeit,
}

impl Anlegehindernis {
    /// Der Satz fuer die Statuszeile.
    #[must_use]
    pub fn grund(self) -> &'static str {
        match self {
            Anlegehindernis::OhneOrtszeit => text(Text::DatumUnbestimmt),
        }
    }
}

/// Unter welchem Namen ein Eintrag entsteht (C4.2 bis C4.7).
///
/// Eine Datei im Protokollordner bekommt Datum, Uhrzeit und `.md` ueber
/// [`protokollname`]; jeder andere Eintrag entsteht unter genau dem getippten
/// Namen, also ein Ordner in `minutes/` und jede Datei an jedem anderen Ort.
/// **`protokollname` hat im Betriebscode dieser Kiste diesen einen Rufer**,
/// und diese Funktion ihrerseits einen, `anlegen_ausfuehren` im lokalen Zweig;
/// Umbenennen, Stapelumbenennen, Duplizieren, Kopieren und Verschieben
/// erreichen die Namensregel deshalb nicht (C4.7). Gehalten von
/// `die_namensregel_hat_genau_einen_rufer` im Pruefmodul dieser Datei.
///
/// `uhr` wird allein gefragt, wenn ein Protokollname entsteht, und dann genau
/// einmal: der Rufer liest darin die Ortszeit im Augenblick des Bestaetigens,
/// und ein Anlegen an jedem anderen Ort liest keine Uhr. Antwortet sie `None`,
/// entsteht kein Name.
///
/// # Errors
///
/// [`Anlegehindernis::OhneOrtszeit`], wenn ein Protokollname zu bilden ist
/// und `uhr` keine Ortszeit liefert.
pub fn anlegename(
    art: Anlegeart,
    im_protokollordner: bool,
    getippt: &str,
    uhr: impl FnOnce() -> Option<Ortszeit>,
) -> Result<String, Anlegehindernis> {
    if !bildet_protokollnamen(art, im_protokollordner) {
        return Ok(getippt.to_owned());
    }
    let zeit = uhr().ok_or(Anlegehindernis::OhneOrtszeit)?;
    Ok(protokollname(getippt, zeit))
}

/// Die Meldung, wenn ein Eintrag angelegt wurde (C4).
///
/// Je Art ein ganzer Satz und nicht ein Hauptwort, das in einen Satz
/// eingesetzt wird: welche Form das Hauptwort am Satzanfang traegt,
/// entscheidet die Sprache, und die Tabelle entscheidet sie je Satz.
#[must_use]
pub fn angelegt_text(art: Anlegeart, name: &str) -> String {
    let schluessel = match art {
        Anlegeart::Ordner => Text::AngelegtOrdner,
        Anlegeart::Datei => Text::AngelegtDatei,
    };
    satz(schluessel, &[("name", &name)])
}

/// Die Meldung, wenn ein Eintrag nicht angelegt werden konnte (C4).
///
/// Der haeufigste Fall ist der bereits vergebene Name, und er bekommt deshalb
/// einen eigenen Satz statt des Systemwortlauts. Die uebrigen behalten ihn: eine
/// erfundene Uebersetzung waere ungenauer als das Original. Dieselbe Abwaegung
/// wie in `krk_core::operation::grund`, die hier nicht wiederverwendet werden
/// kann, weil sie kistenintern ist und weil sie den Namen des Eintrags nicht
/// nennt.
#[must_use]
pub fn anlegefehler(art: Anlegeart, name: &str, fehler: &io::Error) -> String {
    match fehler.kind() {
        io::ErrorKind::AlreadyExists => schon_vergeben(name),
        io::ErrorKind::PermissionDenied => {
            let schluessel = match art {
                Anlegeart::Ordner => Text::AnlegenKeineRechteOrdner,
                Anlegeart::Datei => Text::AnlegenKeineRechteDatei,
            };
            satz(schluessel, &[("name", &name)])
        }
        _ => satz(
            Text::AnlegenGescheitert,
            &[("name", &name), ("fehler", &fehler)],
        ),
    }
}

/// Was nach einem fernen Umbenennen oder Anlegen geschieht: welche Meldung in
/// der Statuszeile steht und welcher Name gewaehlt wird (Entscheidungen 10 und
/// 11 des Plans der sftp-Ordner).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Namensabschluss {
    /// Die Meldung, oder `None`, wenn wie nach einem lokalen Umbenennen
    /// nichts gemeldet wird.
    pub meldung: Option<String>,
    /// Der Name, auf den die Auswahl springt, oder `None` nach einem
    /// Scheitern.
    pub waehlen: Option<String>,
}

/// Der Abschluss eines fernen Umbenennens oder Anlegens, **mit denselben
/// Saetzen wie lokal**; `None` fuer jede andere Art und fuer einen Abbruch, der
/// nichts uebersprungen hat, und dann gilt der gewoehnliche Abschlusstext.
///
/// Lokal laufen beide Befehle synchron und melden ueber [`angelegt_text`],
/// [`anlegefehler`] und [`umbenennungsfehler`]; fern laufen sie ueber die
/// Maschine, und ihr Ergebnis steht im [`Bericht`]. Gelungen ist der Vorgang,
/// wenn er fertig ist und genau einen Eintrag nennt. Gescheitert traegt der
/// erste uebersprungene Eintrag den Grund, und
/// [`krk_core::operation::fehlerart`] liest daraus die Art zurueck, die lokal
/// das System nennt: ein vergebener Name ergibt damit [`schon_vergeben`] wie
/// lokal.
///
/// Gerufen von `Anwendungsdelegierter::vorgang_beenden`; vollstaendig ueber
/// [`Fernart`] und ohne Auffangzweig.
#[must_use]
pub fn namensabschluss(art: &Fernart, bericht: &Bericht) -> Option<Namensabschluss> {
    let (name, anlegeart) = match art {
        Fernart::Umbenennen { neuer_name } => (neuer_name, None),
        Fernart::Anlegen { name, typ } => (
            name,
            Some(match typ {
                Anlegetyp::Ordner => Anlegeart::Ordner,
                Anlegetyp::Datei => Anlegeart::Datei,
            }),
        ),
        Fernart::Kopieren { .. } | Fernart::Verschieben { .. } | Fernart::Loeschen => return None,
    };
    if bericht.abschluss == Abschluss::Fertig && bericht.eintraege == 1 {
        return Some(Namensabschluss {
            meldung: anlegeart.map(|anlegeart| angelegt_text(anlegeart, name)),
            waehlen: Some(name.clone()),
        });
    }
    let eintrag = bericht.uebersprungen.first()?;
    let fehler = io::Error::new(
        fehlerart(&eintrag.grund).unwrap_or(io::ErrorKind::Other),
        eintrag.grund.clone(),
    );
    let meldung = match anlegeart {
        Some(anlegeart) => anlegefehler(anlegeart, name, &fehler),
        None => umbenennungsfehler(name, &fehler),
    };
    Some(Namensabschluss {
        meldung: Some(meldung),
        waehlen: None,
    })
}

/// Der Satz zum bereits vergebenen Namen, fuer das Anlegen und das Umbenennen.
///
/// Beide Befehle scheitern am selben Zustand des Ordners und sagen deshalb
/// denselben Satz. Zwei Formulierungen dafuer waeren zwei Erklaerungen fuer
/// dieselbe Lage.
#[must_use]
fn schon_vergeben(name: &str) -> String {
    satz(Text::NameSchonVergeben, &[("name", &name)])
}

// ----------------------------------------------------------------------
// Duplizieren aus dem Kontextmenue (260930)
// ----------------------------------------------------------------------

/// Die Frage in der Kopfzeile des Namensblatts beim Duplizieren.
///
/// Nach dem Muster von [`Anlegeart::frage`]: dieselbe Bauform, ein anderer
/// Gegenstand (Entscheidung 8 des Plans
/// `260930-1928_*_plan-kontextmenue-traegt-duplizieren-mit-namensblatt.md`).
/// **Beim erneuten Aufgehen dieselbe Frage**, denn es ist dieselbe Frage; was
/// sich unterscheidet, ist der Grund unter dem Feld ([`name_vergeben`]).
#[must_use]
pub fn duplikatfrage() -> &'static str {
    text(Text::DuplikatFrage)
}

/// Die Beschriftung der bestaetigenden Schaltflaeche des Namensblatts beim
/// Duplizieren.
///
/// Sie nennt die Wirkung wie „Anlegen" beim Anlegen; „Abbrechen" daneben
/// kommt aus den Standardschaltflaechen jedes Blattes.
#[must_use]
pub fn duplikat_bestaetigen() -> &'static str {
    text(Text::DuplikatBestaetigen)
}

/// Der Grund unter dem Feld, wenn das Namensblatt erneut aufgeht, weil der
/// Name vergeben ist.
///
/// **Derselbe Satz wie beim Anlegen und beim Umbenennen** ([`schon_vergeben`]):
/// dieselbe Lage des Ordners, derselbe Satz. `name` ist der zuletzt
/// versuchte Name, den der Kern als vergeben gemeldet hat; beim ersten Versuch
/// ist das meist der unveraenderte alte, und auch der bekommt keinen eigenen
/// Satz.
#[must_use]
pub fn name_vergeben(name: &str) -> String {
    schon_vergeben(name)
}

/// Die Pruefung des Namensblatts beim Duplizieren: der Grund, aus dem die
/// getrimmte Eingabe nicht bestaetigt werden darf, oder `None`.
///
/// **Ueber [`name_pruefen`] und keine zweite Regel** (Entscheidung 6 des
/// Plans): der leere Name, der Schraegstrich, das Nullbyte und `.` und `..`
/// werden hier abgefangen, mit dem Satz aus `Namensfehler::grund`. Ob der
/// Name vergeben ist, prueft diese Funktion nicht; das beantwortet das
/// Dateisystem im Kern, und die Antwort oeffnet das Blatt erneut.
///
/// Die Signatur ist die von `blaetter::namenseingabe::Namenspruefung`, ein
/// `fn` ohne Umgebung, damit das Blatt sie halten kann, ohne etwas zu
/// halten. Getrimmt hat das Blatt vorher; die Pruefung trimmt nicht noch
/// einmal, und `name_pruefen` faengt den Namen aus Leerzeichen ohnehin.
#[must_use]
pub fn namensgrund(eingabe: &str) -> Option<&'static str> {
    name_pruefen(eingabe).err().map(Namensfehler::grund)
}

/// Der Satz, wenn „Duplizieren…" keinen Eintrag vorfindet.
///
/// **Ein weiterer Eingang von [`nichts_betroffen`]**, aus demselben Grund
/// wie beim Packen und beim Aufdecken: der Eintrag wirkt auf
/// [`betroffene`] und findet auf dieselbe Weise nichts. Ein Rufer, der
/// Duplizier-Zweig des Kontextmenues
/// (`Anwendungsdelegierter::duplikat_erfragen`), auf den Befund
/// [`super::kontextmenue::Duplikatbefund::Nichts`].
#[must_use]
pub fn nichts_zu_duplizieren() -> String {
    nichts_betroffen(Text::NennformZuDuplizieren)
}

/// Der Satz, wenn „Duplizieren…" mehrere Eintraege vorfindet.
///
/// Er beginnt wie [`nichts_zu_duplizieren`], damit beide Saetze als dieselbe
/// Folge lesbar sind, und nennt danach die Regel: dupliziert wird genau eine
/// Datei. Derselbe Rufer, auf den Befund
/// [`super::kontextmenue::Duplikatbefund::Mehrere`].
#[must_use]
pub fn mehrere_zu_duplizieren() -> String {
    text(Text::DuplikatMehrere).to_owned()
}

/// Der Satz, wenn der eine betroffene Eintrag ein Ordner ist.
///
/// Er nennt den Namen, damit der Nutzer sieht, worauf der Klick gefallen
/// ist, und die Regel aus dem Nutzerentscheid N1 vom 260930. Derselbe
/// Rufer, auf den Befund [`super::kontextmenue::Duplikatbefund::Ordner`].
#[must_use]
pub fn ordner_nicht_zu_duplizieren(name: &str) -> String {
    nicht_zu_duplizieren(name, Text::DuplikatTypOrdner)
}

/// Der Satz, wenn der eine betroffene Eintrag eine Verknuepfung ist.
///
/// Dieselbe Bauform wie [`ordner_nicht_zu_duplizieren`], mit dem anderen
/// Typ. Derselbe Rufer, auf den Befund
/// [`super::kontextmenue::Duplikatbefund::Verknuepfung`].
#[must_use]
pub fn verknuepfung_nicht_zu_duplizieren(name: &str) -> String {
    nicht_zu_duplizieren(name, Text::DuplikatTypVerknuepfung)
}

/// Die gemeinsame Haelfte der zwei Saetze darueber.
///
/// Getrennt wird nur, was sich unterscheidet, naemlich der Typ; die Regel
/// dahinter steht an einer Stelle. `typ` ist einer der `DuplikatTyp…`
/// der Tabelle.
#[must_use]
fn nicht_zu_duplizieren(name: &str, typ: Text) -> String {
    satz(
        Text::DuplikatNichtGewoehnlich,
        &[("name", &name), ("typ", &text(typ))],
    )
}

// ----------------------------------------------------------------------
// Umbenennen eines einzelnen Eintrags in der Liste (C4, Schritt 17b)
// ----------------------------------------------------------------------

/// Was aus dem Namen wird, den der Nutzer in die Namenszelle geschrieben hat.
///
/// Drei Ausgaenge und kein `Result`: das Gleichbleiben ist weder ein Erfolg
/// noch ein Fehler, sondern der haeufigste Ausgang ueberhaupt. Wer die Zelle
/// oeffnet und sie mit Return wieder schliesst, hat nichts umbenannt und will
/// darueber auch nichts lesen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Umbenennungswunsch {
    /// Der Name ist derselbe geblieben. Nichts tun, nichts melden.
    Unveraendert,
    /// Ein zulaessiger neuer Name, getrimmt.
    Neu(String),
    /// Der Name taugt nicht; der Grund steht im Klartext dabei.
    Abgelehnt(&'static str),
}

/// Prueft, was der Nutzer in die Namenszelle geschrieben hat (C4).
///
/// Getrimmt wird aus demselben Grund wie in der Namenseingabe des Anlegens:
/// fuehrende und schliessende Leerzeichen sind so gut wie immer ein Versehen,
/// und ein Eintrag, den man von seinem Nachbarn nicht unterscheiden kann, ist
/// keine Hilfe.
///
/// **Ob der Name schon vergeben ist, prueft diese Funktion nicht.** Das
/// beantwortet das Dateisystem beim Umbenennen selbst, und zwar in dem
/// Augenblick, in dem es zaehlt; eine Vorabprueferei gegen die gelesene Liste
/// waere eine zweite Wahrheit ueber denselben Ordner und ginge zwischen Lesen
/// und Umbenennen ohnehin ins Leere. Den Satz dazu liefert
/// [`umbenennungsfehler`].
#[must_use]
pub fn umbenennung_pruefen(alt: &str, eingabe: &str) -> Umbenennungswunsch {
    let neu = eingabe.trim();
    if neu == alt {
        return Umbenennungswunsch::Unveraendert;
    }
    match name_pruefen(neu) {
        Ok(()) => Umbenennungswunsch::Neu(neu.to_owned()),
        Err(fehler) => Umbenennungswunsch::Abgelehnt(fehler.grund()),
    }
}

/// Die Meldung, wenn ein Eintrag nicht umbenannt werden konnte (C4).
///
/// Genannt wird der **neue** Name: der alte steht dem Nutzer noch in der Liste,
/// der neue ist der, an dem es lag. Der bereits vergebene Name bekommt denselben
/// Satz wie beim Anlegen; die uebrigen behalten den Systemwortlaut, dieselbe
/// Abwaegung wie in [`anlegefehler`].
#[must_use]
pub fn umbenennungsfehler(neuer_name: &str, fehler: &io::Error) -> String {
    match fehler.kind() {
        io::ErrorKind::AlreadyExists => schon_vergeben(neuer_name),
        io::ErrorKind::PermissionDenied => {
            satz(Text::UmbenennenKeineRechte, &[("name", &neuer_name)])
        }
        _ => satz(
            Text::UmbenennenGescheitert,
            &[("name", &neuer_name), ("fehler", &fehler)],
        ),
    }
}

/// Die Zahl der Eintraege eines Vorgangs, "ein Eintrag" beziehungsweise
/// "4.812 Einträge" (C4).
///
/// Einzahl und Mehrzahl kommen aus dem [`Zahlwort`] und nicht aus einem
/// Zweig hier; welche Form welche Zahl bekommt, entscheidet die Sprache.
#[must_use]
fn eintraege_text(eintraege: usize) -> String {
    anzahl(Zahlwort::Eintraege, eintraege as u64, &[])
}

/// "3 ausgewählte Positionen" beziehungsweise "eine ausgewählte Position".
#[must_use]
fn positionen_text(positionen: usize) -> String {
    anzahl(Zahlwort::AusgewaehltePositionen, positionen as u64, &[])
}

/// "ein Ordner" beziehungsweise "3 Ordner".
///
/// Auch der Markierungsstand aus S16c nennt die Ordner gesondert und benutzt
/// dieselbe Wendung; die Loeschfrage hat sie zuerst gebraucht, deshalb steht
/// sie hier und nicht in [`super::auswahl`]. Seit der Runde 12 nimmt sie
/// [`super::loeschwarnung`] mit, dem die Loeschfrage gehoert; die Wendung
/// bleibt trotzdem hier, denn sie ist ein Zahlwort und kein Loeschtext.
#[must_use]
pub(crate) fn ordner_text(ordner: usize) -> String {
    anzahl(Zahlwort::Ordner, ordner as u64, &[])
}

/// Eine Zahl mit gruppierten Tausendern, wie sie der Nutzer liest.
///
/// Die eine Schreibweise fuer Zahlen in der Oberflaeche. [`super::auswahl`]
/// nimmt sie fuer den Markierungsstand mit, damit eine markierte Liste
/// dieselbe Gruppierung zeigt wie ein laufender Vorgang; seit der Runde 12
/// auch [`super::loeschwarnung`] fuer die Zahl der Eintraege in der
/// Loeschfrage.
///
/// **`pub(crate)` und nicht `pub(super)`**, und das ist kein Versehen: der
/// dritte Aufrufer ist `crate::appkit::statuszeile` und liegt ausserhalb von
/// [`super`]. Die enge Sichtbarkeit haelt der Uebersetzer dort nicht ein.
///
/// **Der Rumpf steht seit dem 260910 im Kern** und hier nur noch der Zeiger
/// darauf: [`gekuerzt`] beziffert seinen Rest in derselben Schreibweise und
/// wird auch vom Blatt auf Abruf gerufen, das der Kern baut. Zwei Fassungen
/// haetten dem Nutzer dieselbe Zahl an zwei Blaettern verschieden
/// geschrieben. Seit der Sprachtabelle steht er in `krk_core::sprache`, wo
/// das Trennzeichen je Sprache entschieden wird. Die Rufer haben von beiden
/// Umzuegen nichts gemerkt: der Name steht hier weiter, und
/// [`super::auswahl`], [`super::loeschwarnung`], `crate::appkit::statuszeile`
/// und diese Datei greifen ihn wie zuvor.
pub(crate) use krk_core::sprache::zahl;

/// Eine Datenmenge in der Schreibweise, die der Nutzer im Blatt liest.
///
/// Dezimalpraefixe, wie der Finder sie zeigt. Die Tabelle im Dateifenster
/// formatiert ueber `NSByteCountFormatter` und bleibt dabei; sie beschriftet
/// eine Zelle fester Breite, und diese Zeile beschriftet einen Satz. Zwei
/// Aufrufer, zwei Anforderungen, und diese hier soll ohne AppKit pruefbar
/// sein. **Der Rumpf steht seit der Sprachtabelle in `krk_core::sprache`**,
/// weil Dezimaltrenner und Einheit je Sprache entschieden werden; die zwei
/// Rufer in dieser Datei greifen den Namen wie zuvor.
use krk_core::sprache::menge;

// ----------------------------------------------------------------------
// Der angezeigte Ordner an einer benannten Anwendung (C11, Schritt 18c)
// ----------------------------------------------------------------------

/// Ob der Ordner noch da ist, den ein Befehl uebergeben soll.
///
/// `None`, wenn er sich uebergeben laesst; sonst der Satz fuer die Statuszeile.
/// Der Fall ist der ausgeworfene Datentraeger: der sichtbare Tab traegt den
/// Pfad noch, den Ordner gibt es nicht mehr.
///
/// **Der Name nennt das Terminal nicht mehr, und das ist der Punkt.** Der
/// Rumpf war seit C11 allgemein und die zwei Saetze sind es auch; gefragt wird
/// von jedem Befehl, der einen Ordner an eine ueber ihre Buendelkennung
/// benannte Anwendung uebergibt. Der Terminal-Befehl aus C11 stellt die Frage,
/// der Finder-Eintrag des Kontextmenues aus der Runde 17 stellt dieselbe,
/// beide seit dem 261030 ueber `crate::appkit::terminal::ordner_pruefen_lassen`
/// auf dem Faden `krk-terminal` und nie auf dem Hauptfaden, denn das
/// `metadata` hier wartet auf einer haengenden Freigabe. Ein
/// Aufruf mit "terminal" im Namen aus dem Finder-Zweig waere die
/// Doppelbenennung, die dieses Projekt vermeidet.
///
/// **Geprueft wird vor dem Aufruf und nicht nach ihm.** Der Rueckruf von
/// `openURLs:…` bleibt leer (siehe `crate::appkit::terminal`), also ist dies
/// die eine Gelegenheit, dem Nutzer etwas zu sagen, das er beheben kann.
///
/// Nicht ueber [`super::pfadeingabe::pruefen`]: jene Funktion beantwortet
/// "wohin geht KRK", und ihre Antwort traegt ein Sprungziel samt Auswahl, das
/// dieser Befehl nicht braucht und nicht auswerten wuerde. Sie verlangte zudem
/// das Leserecht, das weder eine Terminal-Sitzung noch ein Finder-Fenster in
/// einem Ordner braucht.
#[must_use]
pub fn ordner_fehlt(ordner: &Path) -> Option<String> {
    match std::fs::metadata(ordner) {
        Ok(angaben) if angaben.is_dir() => None,
        Ok(_) => Some(satz(
            Text::OrdnerKeinOrdnerMehr,
            &[("pfad", &ordner.display())],
        )),
        Err(fehler) => Some(ordner_unerreichbar(ordner, &fehler)),
    }
}

/// Der Satz fuer einen Ordner, den KRK nicht erreicht, mit dem Fehler, der es
/// sagt.
///
/// Der eine Wortlaut fuer zwei Wege: den gescheiterten `metadata` in
/// [`ordner_fehlt`] und den gescheiterten Fadenstart in
/// `crate::appkit::terminal::ordner_pruefen_lassen`, nach dem gar nicht
/// gefragt ist.
#[must_use]
pub fn ordner_unerreichbar(ordner: &Path, fehler: &std::io::Error) -> String {
    satz(
        Text::OrdnerNichtMehrErreichbar,
        &[("pfad", &ordner.display()), ("fehler", fehler)],
    )
}

/// Die Meldung auf eine Kennung, zu der keine Anwendung installiert ist (C11).
///
/// **Sie nennt die eingestellte Kennung**, denn das ist die Angabe, mit der der
/// Nutzer `settings.toml` berichtigen kann. Auf die Vorbelegung weicht KRK
/// nicht aus: dann oeffnete sich ein Terminal, das er nicht gewaehlt hat, und
/// sein Tippfehler bliebe unbemerkt in der Datei stehen.
///
/// **Sie nennt daneben den Neustart**, denn `settings.toml` wird einmal beim
/// Start gelesen (Entscheid des Nutzers vom 260807,
/// `decisions/260805-1845_*_wann-eine-von-hand-geaenderte-settings-toml-wirkt.md`).
/// Ohne den Halbsatz fuehrt die Meldung das fuenfte Abnahmekriterium von C11
/// nicht zu Ende: der Nutzer behebt den Tippfehler, drueckt erneut Ctrl+O und
/// bekommt dieselbe Meldung, ohne dass etwas auf den fehlenden Neustart deutet.
/// Ein zweiter Lesepfad entsteht daraus ausdruecklich nicht.
#[must_use]
pub fn kein_terminal(kennung: &str) -> String {
    satz(Text::KeinTerminal, &[("kennung", &kennung)])
}

// ----------------------------------------------------------------------
// Die Pfade in der Zwischenablage (C1 und C2 der Runde 4)
// ----------------------------------------------------------------------

/// Ein Pfad in der Form, die C1 zusagt.
///
/// Ausgeschrieben und absolut, mit einem abschliessenden Trenner allein beim
/// Wurzelverzeichnis, dessen Pfad aus ihm besteht.
///
/// **Die Form entsteht hier und nicht an der Quelle.**
/// [`super::pfadeingabe::pruefen`] uebernimmt den eingegebenen Text woertlich,
/// also traegt der Ordner eines Tabs den abschliessenden Schraegstrich, den der
/// Nutzer getippt hat. Ihn dort abzuschneiden aenderte die Identitaet des
/// angezeigten Ordners, an der `gleicher_ordner`, die Dateisystembeobachtung
/// und die Lesezeichen haengen, und loeste ein Formproblem an einer Stelle, die
/// keine Form zusagt.
///
/// **Aufgeloest wird nichts.** `canonicalize` kommt nicht vor: C1 verlangt, dass
/// ein zwischenzeitlich verschwundener Ordner trotzdem kopiert wird, und ein
/// Aufruf, der das Dateisystem fragt, braeche das Kriterium und die Zusage,
/// dass der Befehl kopiert, was auf dem Schirm steht. Ebenso wenig gerufen wird
/// die Anzeigenfunktion aus `krk_core::ablage::pfade`, die aus dem
/// Benutzerverzeichnis eine Tilde macht: eine Tilde gehoert nicht in die
/// Zwischenablage, und die Meldung nennt denselben Text, der abgelegt wurde.
#[must_use]
pub fn pfadtext(pfad: &Path) -> String {
    let text = pfad.display().to_string();
    let ohne_trenner = text.trim_end_matches(std::path::MAIN_SEPARATOR);
    if ohne_trenner.is_empty() {
        // Der Pfad bestand aus Trennern; das ist das Wurzelverzeichnis, und
        // sein Pfad ist der Trenner selbst.
        return std::path::MAIN_SEPARATOR.to_string();
    }
    ohne_trenner.to_owned()
}

/// Mehrere Pfade als ein Text, einen je Zeile (C2).
///
/// Getrennt durch `\n`, **ohne** Schlusszeilenumbruch: die letzte Zeile endet
/// mit dem Pfad, damit ein Einfuegen in ein Terminal nicht von sich aus die
/// Eingabetaste mitbringt. Die Reihenfolge ist die der uebergebenen Pfade, also
/// die Sichtreihenfolge aus [`betroffene`].
#[must_use]
pub fn pfadzeilen(pfade: &[PathBuf]) -> String {
    pfade
        .iter()
        .map(|pfad| pfadtext(pfad))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Die Meldung nach einem geglueckten Kopieren (C1, C2).
///
/// Bei einem Pfad nennt sie den Pfad, bei mehreren ihre Zahl. Der genannte Pfad
/// ist derselbe Text, der in der Zwischenablage steht; ein gekuerzter zeigte
/// etwas anderes an, als der Nutzer gleich einfuegt.
///
/// Eine leere Menge erreicht diese Funktion nicht: beide Aufrufer fangen sie
/// vorher mit [`nichts_zu_kopieren`] ab, weil dann auch nichts geschrieben wird.
#[must_use]
pub fn kopiermeldung(pfade: &[PathBuf]) -> String {
    match pfade {
        [einziger] => satz(Text::PfadKopiert, &[("pfad", &pfadtext(einziger))]),
        mehrere => satz(Text::PfadeKopiert, &[("n", &zahl(mehrere.len()))]),
    }
}

/// Der Satz, wenn beim Kopierer kein Eintrag betroffen ist (C2).
///
/// C2 verlangt den Wortlaut: die Statuszeile sagt, **dass nichts zu kopieren
/// war**, und nicht bloss, wie die Lage ist. Der Satz nennt deshalb die Folge
/// zuerst und die Lage danach.
///
/// **Seit der Runde 22 hat der Satz einen weiteren Rufer**, die Dateiablage
/// ueber `cmd+c` und `cmd+x` (`DateifensterQuelle::dateiverweise_ablegen`):
/// sie wirkt auf dieselbe Menge wie die zwei Pfadkopierer, naemlich auf
/// [`betroffene`], und findet auf dieselbe Weise nichts. Ein eigener Satz
/// daneben saehe wie eine andere Lage aus (C1.7 der Runde 22).
#[must_use]
pub fn nichts_zu_kopieren() -> String {
    nichts_betroffen(Text::NennformZuKopieren)
}

/// Der Satz, wenn beim Oeffner kein Eintrag betroffen ist (C3).
///
/// Dasselbe fuer die andere Folge. C3 verlangt keinen Wortlaut fuer die leere
/// Menge; der Satz folgt trotzdem dem des Kopierers, weil derselbe Anlass zwei
/// verschieden gebaute Saetze sonst wie zwei verschiedene Lagen aussaehe.
#[must_use]
pub fn nichts_zu_oeffnen() -> String {
    nichts_betroffen(Text::NennformZuOeffnen)
}

/// Der Satz, wenn beim Packen kein Eintrag betroffen ist (Runde 17).
///
/// **Der dritte Eingang von [`nichts_betroffen`], und er steht neben seinen
/// zwei Geschwistern und nicht bei den Archivsaetzen darunter.** Zip wirkt auf
/// dieselbe Menge wie die beiden Befehle darueber, naemlich auf
/// [`betroffene`], und findet auf dieselbe Weise nichts: nichts markiert und
/// nichts ausgewaehlt. Ein eigener Satz daneben saehe wie eine andere Lage aus.
///
/// **Der Entwurf dieser Runde haette bei leerer Markierung den ganzen
/// angezeigten Ordner gepackt**; der Nutzer hat das verworfen und die
/// bestehende Regel gewaehlt. Dieser Satz ist die Stelle, an der die Wahl
/// sichtbar wird: statt einer ungefragten Handlung steht eine Auskunft.
/// **Ein Rufer**, der Zip-Zweig des Kontextmenues
/// (`Anwendungsdelegierter::zipauftrag_stellen`).
#[must_use]
pub fn nichts_zu_packen() -> String {
    nichts_betroffen(Text::NennformZuPacken)
}

/// Der Satz, wenn „Im Finder anzeigen" keinen Eintrag vorfindet (260907).
///
/// **Der vierte Eingang von [`nichts_betroffen`], und er steht aus demselben
/// Grund dort wie das Packen darueber:** der Eintrag wirkt auf dieselbe Menge
/// wie F5, F6 und die zwei Archivwege, naemlich auf [`betroffene`], und findet
/// auf dieselbe Weise nichts — nichts markiert und nichts ausgewaehlt.
///
/// **Der Nachbareintrag „Im Finder oeffnen" hat keinen solchen Satz**, und das
/// ist kein Versehen: er wirkt auf den angezeigten Ordner, und den gibt es
/// immer. Genau daran haengt der Unterschied der zwei Eintraege, und hier wird
/// er zum ersten Mal sichtbar.
/// **Ein Rufer**, der Anzeige-Zweig des Kontextmenues
/// (`Anwendungsdelegierter::im_finder_anzeigen`).
#[must_use]
pub fn nichts_anzuzeigen() -> String {
    nichts_betroffen(Text::NennformAnzuzeigen)
}

/// Der Satz, wenn beim Teilen nichts zu uebergeben ist (C1 der Runde 6).
///
/// **Er geht nicht durch [`nichts_betroffen`], und das ist der Unterschied
/// zwischen einem Befehl und dreien.** Die beiden Saetze darueber gelten je
/// einem Befehl im Dateifenster, und "nichts markiert und nichts ausgewaehlt"
/// ist dort die Lage. Das Teilen wirkt aus jedem Fokus und findet auf drei
/// verschiedene Weisen nichts: kein betroffener Eintrag im Dateifenster, keine
/// angezeigte Datei in Vorschau und Editor, und in der Leiste nichts, was ein
/// Freigabedienst annaehme. Ein Satz, der von Markierung und Auswahl spraeche,
/// waere in zwei der drei Lagen falsch — in der Leiste hat der Nutzer ein
/// Lesezeichen ausgewaehlt vor sich und laese, es sei nichts ausgewaehlt.
///
/// Der Satz nennt deshalb das **Ergebnis** und keine Ursache, wie es der
/// Ordnersprung aus C2 derselben Runde tut. Er stimmt in allen drei Lagen und
/// bleibt einzeilig.
#[must_use]
pub fn nichts_zu_teilen() -> String {
    text(Text::NichtsZuTeilen).to_owned()
}

/// Der Satz, wenn Unzip kein Archiv vorfindet (Runde 17).
///
/// **Er geht nicht durch [`nichts_betroffen`]**, und der Grund ist derselbe,
/// aus dem [`nichts_zu_teilen`] es nicht tut: „nichts markiert und nichts
/// ausgewaehlt" waere hier falsch. Unzip findet auch dann nichts, wenn der
/// Nutzer eine Datei ausgewaehlt hat — sie ist nur kein Archiv, und der Ordner
/// traegt keines.
///
/// **Er nennt die Endung**, denn sie ist die ganze Regel: KRK erkennt ein
/// Archiv am Namen und nicht am Inhalt
/// (`decisions/260825-0711_*_woran-erkennt-unzip-dass-eine-datei-ein-zip-ist.md`,
/// Moeglichkeit 1). Ohne den Halbsatz suchte der Nutzer den Grund an der
/// falschen Stelle, wenn sein Archiv anders heisst.
/// **Ein Rufer**, der Unzip-Zweig des Kontextmenues
/// (`Anwendungsdelegierter::entpackauftrag_stellen`), auf den Befund
/// [`super::kontextmenue::Entpackbefund::Keines`].
#[must_use]
pub fn kein_archiv() -> String {
    text(Text::KeinArchiv).to_owned()
}

/// Der Satz, wenn die Ersatzregel von Unzip mehrere Archive vorfindet
/// (Runde 17).
///
/// Der zweite Fehlbefund neben [`kein_archiv`]. Er gilt **allein der
/// Ersatzregel**: mehrere **betroffene** Archive sind kein Fehlbefund, sondern
/// der Regelfall seit dem Nutzerentscheid vom 260824-2120, und sie werden alle
/// entpackt.
///
/// **Er sagt, was zu tun ist, ohne den Nutzer anzureden**, wie es
/// [`kein_terminal`] mit seinem Hinweis auf `settings.toml` vormacht: die
/// Auskunft, dass die Auswahl auf keines der Archive zeigt, ist zugleich der
/// Weg heraus.
/// **Ein Rufer**, derselbe Zweig wie bei [`kein_archiv`], auf den Befund
/// [`super::kontextmenue::Entpackbefund::Mehrere`].
#[must_use]
pub fn mehrere_archive() -> String {
    text(Text::MehrereArchive).to_owned()
}

/// Der Satz, wenn das System keinen Finder nennt (Runde 17).
///
/// **Er nennt die Buendelkennung nicht**, anders als [`kein_terminal`]. Dort
/// ist sie die Angabe, mit der der Nutzer `settings.toml` berichtigen kann;
/// hier steht sie fest im Baum, und ein Nutzer, der `com.apple.finder` liest,
/// haette nichts, was er damit anfangen koennte. Sie stuende dann zudem an zwei
/// Stellen, hier und am Aufruf.
///
/// **Der Fall ist selten und wird trotzdem gemeldet**, aus demselben Grund wie
/// bei [`ablage_weist_ab`]: ein Befehl, der still nichts tut, sieht aus wie
/// einer, der nicht angekommen ist.
///
/// **Zwei Rufer, und sie fragen an verschiedenen Stellen.**
/// `Anwendungsdelegierter::im_finder_oeffnen` meldet ueber
/// `finderordner_einziehen`, auf dem Rueckweg der Ordnerpruefung vom Faden
/// (seit dem 261030), wenn `crate::appkit::terminal::ordner_oeffnen` `false`
/// liefert, also **nachdem** die Uebergabe an der fehlenden Anwendung
/// gescheitert ist.
/// `Anwendungsdelegierter::im_finder_anzeigen` meldet **vor** seinem Aufruf,
/// auf `crate::appkit::terminal::anwendung_vorhanden`, denn sein eigener
/// Aufruf gibt nichts zurueck (seit dem 260907). Derselbe Satz fuer beide, weil die
/// Lage dieselbe ist: das System nennt keinen Finder.
#[must_use]
pub fn kein_finder() -> String {
    text(Text::KeinFinder).to_owned()
}

/// Der Satz, wenn „Auswerfen" keinen Datentraeger vorfindet (261016).
///
/// **Ein Satz fuer beide Lagen**, nichts betroffen und nichts davon ein
/// Einhaengepunkt: der Nutzer bekommt in beiden dieselbe Auskunft, dass er auf
/// keinen eingehaengten Datentraeger gezeigt hat, und der Weg heraus ist
/// derselbe. Der Rufer ist der Auswurf-Zweig des Kontextmenues
/// (`Anwendungsdelegierter::auswurf_beginnen`), auf eine leere Liste aus
/// [`super::kontextmenue::auswurfbezug`].
#[must_use]
pub fn nichts_auszuwerfen() -> String {
    text(Text::NichtsAuszuwerfen).to_owned()
}

/// Der Satz, solange ein Datentraeger ausgeworfen wird (261016).
///
/// Das System antwortet erst nach einer Weile, bei einer Netzfreigabe auch
/// nach Sekunden; bis dahin sagt die Statuszeile, dass der Klick angekommen ist.
#[must_use]
pub fn auswurf_beginnt(name: &str) -> String {
    satz(Text::AuswurfBeginnt, &[("name", &name)])
}

/// Der Satz auf einen zweiten Klick, waehrend derselbe Datentraeger noch
/// ausgeworfen wird (261016).
///
/// Der Rufer stellt in diesem Fall keinen zweiten Auftrag an das System: dessen
/// Antwort auf den zweiten traefe einen Datentraeger, der gerade aushaengt, und
/// koennte als Fehlschlag nach dem Erfolg in der Statuszeile stehen bleiben.
#[must_use]
pub fn auswurf_laeuft_schon(name: &str) -> String {
    satz(Text::AuswurfLaeuftSchon, &[("name", &name)])
}

/// Der Satz, wenn das System den Auswurf bestaetigt hat (261016).
#[must_use]
pub fn auswurf_erfolgt(name: &str) -> String {
    satz(Text::AuswurfErfolgt, &[("name", &name)])
}

/// Der Satz, wenn das System den Auswurf abgewiesen hat (261016).
///
/// `fehler` ist der Wortlaut des Systems (`localizedDescription`) und damit
/// in der Sprache, die macOS fuer KRK gewaehlt hat; bei einer noch offenen
/// Datei nennt er, dass der Datentraeger in Gebrauch ist.
#[must_use]
pub fn auswurf_gescheitert(name: &str, fehler: &str) -> String {
    satz(
        Text::AuswurfGescheitert,
        &[("name", &name), ("fehler", &fehler)],
    )
}

/// Die gemeinsame Haelfte der Saetze darueber.
///
/// **Mehrere Eingaenge und ein Rumpf, und die Aufteilung hat einen Grund.** Bis
/// zum 260811 war es ein einziger Satz ohne Verb, gemeinsam fuer beide
/// Befehle; er nannte die Lage und traf damit den Wortlaut von C2 nicht.
/// Getrennt wird nur, was sich zwischen den Befehlen unterscheidet; die Lage
/// dahinter steht weiter an einer Stelle.
///
/// **Uebergeben wird die ganze `zu`-Nennform und nicht das nackte Verb.** Bis
/// zum 260907 stand das `zu` im Rumpf und der Eingang reichte "kopieren",
/// "öffnen" oder "packen" herein. Das traegt genau solange, wie kein trennbares
/// Verb dabei ist: bei „anzeigen" wandert das `zu` in das Wort hinein
/// („anzuzeigen"), und ein Rumpf mit festem `zu` haette „nichts zu anzeigen"
/// geschrieben. Der Schnitt liegt deshalb eine Silbe frueher, und die drei
/// aelteren Saetze lauten Zeichen fuer Zeichen wie zuvor. Seit der
/// Sprachtabelle ist die Nennform ein Schluessel (`Nennform…`) und der Rumpf
/// der Satz `NichtsBetroffen`, der sie als `{nennform}` einsetzt.
///
/// Sie sagt **nicht** "der Ordner ist leer": eine leere Menge entsteht auch in
/// einem vollen Ordner, naemlich waehrend eines Lesevorgangs, nachdem
/// `Ordnermodell::ersatz_einloesen` Markierung und Auswahl geleert hat und
/// bevor die Auswahl wieder steht.
#[must_use]
fn nichts_betroffen(nennform: Text) -> String {
    satz(Text::NichtsBetroffen, &[("nennform", &text(nennform))])
}

/// Die Meldung, wenn die Zwischenablage den Text nicht annimmt (C1, C2).
///
/// Der Fall ist selten und wird trotzdem gemeldet: `setString:forType:` liefert
/// ein `bool`, und ein Kopierer, der still nichts kopiert haette, liesse den
/// Nutzer einen alten Inhalt einfuegen, den er fuer den neuen haelt.
///
/// **Sie nennt den Text und nicht den Pfad**, und das ist keine Wortklauberei:
/// `ordnerpfad_kopieren` legt einen Pfad ab, `eintragspfad_kopieren` bei
/// dreissig markierten Eintraegen dreissig, und beide legen dabei **einen**
/// Text ab, denn genau einen nimmt `setString:forType:`. Der Satz braucht so
/// keine Fallunterscheidung nach der Zahl, waehrend [`kopiermeldung`] und
/// [`oeffnungsmeldung`] sie tragen: die beiden melden, was abgelegt wurde,
/// dieser meldet, dass die Ablage selbst nicht stattgefunden hat.
#[must_use]
pub fn ablage_weist_ab() -> String {
    text(Text::AblageWeistTextAb).to_owned()
}

// ----------------------------------------------------------------------
// Die Dateiverweise in der Zwischenablage (Runde 22)
// ----------------------------------------------------------------------

/// Die zwei Befehle, die im Dateifenster Dateiverweise ablegen (Runde 22).
///
/// `cmd+c` und `cmd+x`, die `copy:`- und die `cut:`-Haelfte des
/// Einhaengepunkts, den Belegung und Menue "Bearbeiten" seit dem 260805
/// freihalten. **Beide legen dasselbe ab, und Ausschneiden verschiebt
/// nichts** (A4 des Specs): `NSPasteboard` traegt keine Sorte, die
/// "ausgeschnitten" bedeutet, KRK erfaehrt nie, ob das Ziel nach dem Einfuegen
/// die Quelle entfernt, und die Dateizelle bekommt keinen dritten Zustand. Der
/// ganze Unterschied zwischen den zwei Werten ist ein Satz in der Statuszeile,
/// den [`ablagemeldung`] anhaengt: das Verschieben liegt beim Ziel.
///
/// Kein `Kommando`: die zwei Befehle haben keine Zeile in der Belegung, sie
/// kommen als Aktionsselektoren beim Anwendungsdelegierten an. Der `match`
/// in [`ablagemeldung`] ist ueber die zwei Werte vollstaendig, damit ein
/// dritter den Bau anhaelt statt still den Satz des ersten zu bekommen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dateiablage {
    /// `cmd+c`, "Bearbeiten › Kopieren".
    Kopieren,
    /// `cmd+x`, "Bearbeiten › Ausschneiden": dasselbe Ablegen, ein Satz mehr.
    Ausschneiden,
}

/// Die Namen der abgelegten Eintraege als ein Text, einer je Zeile (C2 der
/// Runde 22).
///
/// Die Schwester von [`pfadzeilen`]: `\n`-getrennt, **ohne** Schlusszeilen-
/// umbruch, in der Reihenfolge der uebergebenen Pfade, also der
/// Sichtreihenfolge aus [`betroffene`]. Ein Ordner steht ohne abschliessenden
/// Trenner, weil [`eintragsname`] ihn nicht mitfuehrt.
///
/// **Es ist der Name und nicht der Pfad, und das ist keine Sparsamkeit** (A3):
/// der Pfad ist die Textsorte von `shift+cmd+c`, und zwei Befehle mit
/// derselben Textsorte waeren einer zu viel. Der Finder legt beim Kopieren
/// einer Datei ebenfalls ihren Namen als Text daneben. Die Huelle um die
/// Zwischenablage deutet nicht und bekommt diesen Text fertig herein; so ist
/// der Name in der Ablage derselbe, den [`ablagemeldung`] in der Statuszeile
/// nennt.
#[must_use]
pub fn namenszeilen(pfade: &[PathBuf]) -> String {
    pfade
        .iter()
        .map(|pfad| eintragsname(pfad))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Die Meldung nach einem geglueckten Ablegen der Dateiverweise (A6 der
/// Runde 22).
///
/// Bei einem Eintrag nennt sie seinen Namen, bei mehreren ihre Zahl (C1.8);
/// der Name ist derselbe, der ueber [`namenszeilen`] in der Ablage steht. Nach
/// [`Dateiablage::Ausschneiden`] haengt derselbe Satz den Zusatz an, dass das
/// Verschieben beim Ziel liegt (C3.2): KRK verschiebt nichts (A4), und der
/// Nutzer erfaehrt an dieser Stelle, wo er es bekommt.
///
/// Eine leere Menge erreicht diese Funktion nicht: der Rufer faengt sie vorher
/// mit [`nichts_zu_kopieren`] ab, weil dann auch nichts geschrieben wird.
#[must_use]
pub fn ablagemeldung(befehl: Dateiablage, pfade: &[PathBuf]) -> String {
    let kopiert = match pfade {
        [einziger] => satz(Text::AbgelegtEiner, &[("name", &eintragsname(einziger))]),
        mehrere => satz(Text::AbgelegtMehrere, &[("n", &zahl(mehrere.len()))]),
    };
    match befehl {
        Dateiablage::Kopieren => kopiert,
        Dateiablage::Ausschneiden => satz(Text::AbgelegtAusgeschnitten, &[("kopiert", &kopiert)]),
    }
}

/// Die Meldung, wenn die Zwischenablage die Dateiverweise nicht annimmt (A6,
/// A12 der Runde 22).
///
/// Nach dem Muster von [`ablage_weist_ab`]: `writeObjects:` und
/// `setString:forType:` liefern je ein `bool`, und ein Befehl, der still
/// nichts abgelegt haette, liesse den Nutzer einen alten Inhalt einfuegen, den
/// er fuer den neuen haelt.
///
/// **Sie nennt die Eintraege und nicht den Text**, denn abgelegt werden hier
/// Verweise, und der Text daneben ist die Beigabe. Wie ihr Vorbild braucht sie
/// keine Fallunterscheidung nach der Zahl: sie meldet, dass die Ablage nicht
/// stattgefunden hat, und nicht, was abgelegt wurde.
#[must_use]
pub fn verweise_abgewiesen() -> String {
    text(Text::AblageWeistVerweiseAb).to_owned()
}

// ----------------------------------------------------------------------
// Das Einfuegen in den Filter (Runde 21)
// ----------------------------------------------------------------------

/// Der Satz der Statuszeile, wenn `cmd+f` nichts in den Filtertext eingefuegt
/// hat (A5 der Runde 21).
///
/// Bis zum 260907 loeste das `cmd+v` aus; die Saetze selbst nennen keine
/// Taste und sind vom Wechsel unberuehrt geblieben.
///
/// Vier Hindernisse, vier Saetze, in der Reihenfolge der Aufzaehlung: eine
/// Ablage ohne Text und ohne Verweis, ein mehrzeiliger Text, mehrere
/// Dateiverweise, und ein Text, von dem nach der Reinigung kein Zeichen
/// uebrig ist. Der `match` ist vollstaendig und ohne Auffangzweig, damit ein
/// fuenftes Hindernis den Bau anhaelt statt still einen der vier Saetze zu
/// bekommen. Die Zahl der Verweise steht in der Schreibweise von [`zahl`],
/// wie `<n> Einträge kopiert` in [`ablagemeldung`].
///
/// **Ein geglücktes Einfuegen bekommt keinen Satz** (A5, C2.8): seine
/// Antwort ist der Rang `Filterstand`, der den neuen Filtertext samt Wirkung
/// zeigt, und eine Befehlsantwort darueber sagte nichts, was jene Zeile nicht
/// sagt. Diese Funktion schreibt deshalb nur den Fall, in dem der Filtertext
/// so geblieben ist, wie er war.
#[must_use]
pub fn einfuegen_abgewiesen(hindernis: Einfuegehindernis) -> String {
    match hindernis {
        Einfuegehindernis::KeinText => text(Text::EinfuegenKeinText).to_owned(),
        Einfuegehindernis::Mehrzeilig => text(Text::EinfuegenMehrzeilig).to_owned(),
        Einfuegehindernis::MehrereVerweise(verweise) => {
            anzahl(Zahlwort::EinfuegenDateiverweise, verweise as u64, &[])
        }
        Einfuegehindernis::NichtsTragbar => text(Text::EinfuegenNichtsTragbar).to_owned(),
    }
}

// ----------------------------------------------------------------------
// Die Uebergabe an das Standardprogramm (C3 der Runde 4)
// ----------------------------------------------------------------------

/// Der Name eines Eintrags fuer eine Meldung, ersatzweise sein Pfad.
///
/// Ein Pfad ohne letzten Bestandteil ist das Wurzelverzeichnis oder endet auf
/// `..`; dann steht der Pfad in der Meldung, denn ein leerer Name benennte
/// nichts.
#[must_use]
fn eintragsname(pfad: &Path) -> String {
    match pfad.file_name() {
        Some(name) => name.to_string_lossy().into_owned(),
        None => pfadtext(pfad),
    }
}

/// Die Meldung nach der Uebergabe an das Standardprogramm (C3).
///
/// **Sie sagt "an das System uebergeben" und nicht "geoeffnet", und das ist
/// keine Umstaendlichkeit.** `NSWorkspace::openURL:` meldet synchron allein, ob
/// das System die Adresse angenommen hat; ob das aufgeloeste Programm danach
/// startet, erfuehre KRK nur ueber einen Rueckruf, den es nicht fuehrt (siehe
/// `crate::appkit::standardprogramm`). Die Meldung behauptet deshalb genau
/// das, was die Rueckgabe hergibt, und keinen Schritt mehr.
///
/// Bei einem Eintrag nennt sie seinen **Namen** und nicht seinen Pfad — anders
/// als [`kopiermeldung`], und aus einem Grund: der Kopierer meldet, was in der
/// Zwischenablage steht und gleich eingefuegt wird, der Oeffner meldet, womit
/// der Nutzer gerade etwas getan hat. Bei mehreren nennt sie ihre Zahl.
///
/// Der abgewiesene Teil haengt hinten an, sofern es einen gibt; **warum** ein
/// Eintrag abgewiesen wurde, steht nicht darin, denn `openURL:` nennt es nicht.
/// Sind beide Mengen leer, faellt die Meldung auf [`nichts_zu_oeffnen`] zurueck;
/// der Aufrufer faengt den Fall schon vorher ab, weil dann auch nichts
/// uebergeben wird.
#[must_use]
pub fn oeffnungsmeldung(uebergeben: &[PathBuf], abgewiesen: &[PathBuf]) -> String {
    let angenommen = match uebergeben {
        [] => None,
        [einziger] => Some(satz(
            Text::UebergebenEiner,
            &[("name", &eintragsname(einziger))],
        )),
        mehrere => Some(satz(
            Text::UebergebenMehrere,
            &[("n", &zahl(mehrere.len()))],
        )),
    };
    let zurueck = match abgewiesen {
        [] => None,
        [einziger] => Some(satz(
            Text::NichtAngenommenEiner,
            &[("name", &eintragsname(einziger))],
        )),
        mehrere => Some(satz(
            Text::NichtAngenommenMehrere,
            &[
                ("n", &zahl(mehrere.len())),
                ("gesamt", &zahl(uebergeben.len() + mehrere.len())),
            ],
        )),
    };
    match (angenommen, zurueck) {
        (Some(genommen), Some(abgelehnt)) => satz(
            Text::UebergebenUndAbgelehnt,
            &[("genommen", &genommen), ("abgelehnt", &abgelehnt)],
        ),
        (Some(genommen), None) => genommen,
        (None, Some(abgelehnt)) => abgelehnt,
        (None, None) => nichts_zu_oeffnen(),
    }
}

// ----------------------------------------------------------------------
// Das Untermenue „Öffnen mit" (260918)
// ----------------------------------------------------------------------

/// Der Satz, wenn das System fuer den Bezugseintrag keine Anwendung nennt
/// (260918).
///
/// **Er geht nicht durch [`nichts_betroffen`]**, und der Grund ist derselbe,
/// aus dem [`kein_archiv`] es nicht tut: „nichts markiert und nichts
/// ausgewaehlt" waere hier falsch. Der Nutzer hat einen Eintrag vor sich und
/// hat ihn angeklickt; was fehlt, ist eine Anwendung dafuer. Ist wirklich nichts
/// betroffen, meldet der Eintrag [`nichts_zu_oeffnen`] und nicht diesen Satz —
/// die zwei Lagen sind geschieden, und geschieden werden sie an
/// [`super::kontextmenue::oeffnungsbezug`], das ohne betroffenen Eintrag `None`
/// liefert.
///
/// **Er nennt nicht, woran es liegt**, denn das System nennt es nicht:
/// `URLsForApplicationsToOpenURL:` liefert dieselbe leere Liste fuer einen
/// Eintrag, fuer den keine Anwendung angemeldet ist, und fuer einen, den es
/// nicht mehr gibt (`crate::appkit::oeffnenmit`). Zwei Texte fuer eine Antwort
/// waeren eine Vermutung, wie sie [`kein_finder`] und der Oeffner aus der
/// Runde 4 ebenfalls ablehnen.
///
/// **Ein Rufer**, der Zweig
/// [`Kontextbefehl::OeffnenMit`](super::kontextmenue::Kontextbefehl::OeffnenMit)
/// beim Anwendungsdelegierten. Er wird nur erreicht, wenn der Eintrag gar kein
/// Untermenue traegt; steht eines da, ist die Lage nicht diese.
#[must_use]
pub fn keine_anwendung() -> String {
    text(Text::KeineAnwendung).to_owned()
}

/// Die Meldung nach der Uebergabe an eine benannte Anwendung (260918).
///
/// **Das Gegenstueck zu [`oeffnungsmeldung`], und es sagt noch weniger.** Jene
/// meldet „an das System uebergeben", weil `openURL:` immerhin die Annahme
/// zurueckgibt; `openURLs:withApplicationAtURL:configuration:completionHandler:`
/// gibt gar nichts zurueck (`crate::appkit::oeffnenmit`). Der Satz nennt
/// deshalb die Anwendung, an die uebergeben wurde, und behauptet ueber den
/// Ausgang nichts.
///
/// **Die Anwendung steht im Satz**, und das ist der ganze Unterschied zum
/// Nachbarn: der Nutzer hat sie eben ausgewaehlt, und die Antwort bestaetigt
/// ihm die Wahl. Ihr Name ist der, den er im Untermenue gelesen hat.
///
/// Bei einem Eintrag nennt sie seinen **Namen**, bei mehreren ihre Zahl — die
/// Regel von [`oeffnungsmeldung`], und sie steht dort begruendet. Eine leere
/// Menge erreicht diese Funktion nicht: ohne betroffenen Eintrag traegt das
/// Untermenue keine Anwendung, die anzuklicken waere.
#[must_use]
pub fn oeffnungsmeldung_an(anwendung: &str, uebergeben: &[PathBuf]) -> String {
    match uebergeben {
        [] => nichts_zu_oeffnen(),
        [einziger] => satz(
            Text::UebergebenAnEiner,
            &[("anwendung", &anwendung), ("name", &eintragsname(einziger))],
        ),
        mehrere => satz(
            Text::UebergebenAnMehrere,
            &[("n", &zahl(mehrere.len())), ("anwendung", &anwendung)],
        ),
    }
}

/// Der Satz, wenn die Uebergabe an eine Anwendung nicht stattgefunden hat
/// (260918).
///
/// **Ein Pfad ohne gueltiges UTF-8 ist der einzige Grund**, und der Satz nennt
/// ihn, statt die Lage offenzulassen: `crate::appkit::oeffnenmit::oeffnen_mit`
/// weist die ganze Menge ab, bevor es das System fragt, und tut es an genau
/// dieser einen Stelle. Ein Satz, der bloss „nicht uebergeben" sagte, liesse den
/// Nutzer den Grund bei der Anwendung suchen.
///
/// **Der Fall ist selten und wird trotzdem gemeldet**, aus demselben Grund wie
/// bei [`ablage_weist_ab`] und [`kein_finder`]: ein Befehl, der still nichts
/// tut, sieht aus wie einer, der nicht angekommen ist. Auf dem Bauziel entsteht
/// er kaum, denn APFS nimmt einen solchen Namen gar nicht an.
#[must_use]
pub fn nicht_uebergeben(anwendung: &str) -> String {
    satz(Text::NichtUebergebenAn, &[("anwendung", &anwendung)])
}

// ----------------------------------------------------------------------
// Die Belegungsdatei in der Vorschau (Nutzerauftrag vom 260901)
// ----------------------------------------------------------------------

/// Der Name der Belegungsdatei, wie er in den drei Saetzen darunter steht.
///
/// Er kommt aus [`Datei::Belegung`] und steht nicht als Zeichenkette in den
/// Saetzen: der Dateiname wohnt in `krk_core::ablage::pfade`, und eine zweite
/// Schreibweise daneben liefe beim naechsten Umbenennen aus dem Tritt.
#[must_use]
fn belegungsdateiname() -> &'static str {
    Datei::Belegung.dateiname()
}

/// Der Satz, der beim Oeffnen der Belegungsdatei vor ihren zwei Schreibern
/// warnt (Nutzerauftrag vom 260901).
///
/// **Die Datei hat zwei Schreiber, und keiner von beiden weiss vom anderen.**
/// KRK liest sie einmal beim Start
/// (`krk_core::tasten::belegung::fuer_den_betrieb`) und laedt sie im Betrieb
/// nicht nach; eine Aenderung von Hand wirkt deshalb erst beim naechsten Start.
/// Die Belegungsansicht auf `f1` schreibt beim Verlassen die ganze Arbeitskopie
/// zurueck, die sie aus dem Stand des **Starts** gebaut hat
/// (`Anwendungsdelegierter::belegungsansicht_verlassen`); jede Handaenderung
/// seither ist danach fort.
///
/// **KRK tut nichts dagegen und sagt es** — die vom Nutzer angenommene
/// Vorbelegung. Ein Neuladen im Betrieb, eine Sperre und eine Warnung beim
/// Ueberschreiben stehen ausserhalb dieses Auftrags; die Frage ist als
/// `260901-0734_*_haelt-krk-die-belegungsdatei-gegen-ihren-zweiten-schreiber-oder-bleibt-es-beim-hinweis.md`
/// im gemeinsamen Speicher aufgehoben.
#[must_use]
pub fn belegungsdatei_hat_zwei_schreiber() -> String {
    satz(
        Text::BelegungsdateiZweiSchreiber,
        &[("datei", &belegungsdateiname())],
    )
}

/// Der Satz, wenn es die Belegungsdatei noch nicht gibt (Nutzerauftrag vom
/// 260901).
///
/// **Der Regelfall und kein Fehler.** KRK legt `keymap.toml` beim ersten Start
/// nicht an, anders als `settings.toml` und `readers.toml`: eine fehlende
/// Belegungsdatei ist der erste Start und liefert die Auslieferungsbelegung
/// ohne Meldung (`krk_core::tasten::belegung::laden`). Wer nie eine Taste
/// umbelegt hat, hat deshalb keine, und der Satz sagt ihm, woher sie kaeme.
///
/// **Er nennt nicht die eingebaute Auslieferungsbelegung als Ersatz**, denn die
/// liegt im Buendel nicht als Datei; ein Verweis darauf schickte den Nutzer an
/// einen Ort, an dem nichts steht.
#[must_use]
pub fn keine_belegungsdatei() -> String {
    satz(
        Text::BelegungsdateiFehltNoch,
        &[("datei", &belegungsdateiname())],
    )
}

/// Der Satz, wenn KRK ohne Ablageordner laeuft (Nutzerauftrag vom 260901).
///
/// Der dritte und letzte Ausgang des Befehls, und er ist ein anderer als
/// [`keine_belegungsdatei`] daneben: ohne Ablageordner gibt es die Datei nicht
/// nur noch nicht, sondern es gibt auch keinen Ort, an dem sie entstehen
/// koennte. Der Satz von nebenan schickte den Nutzer dann in eine
/// Belegungsansicht, deren Sicherung ebenfalls scheitert.
///
/// Der Start hat den unerreichbaren Ablageordner schon gemeldet; **diese
/// Wiederholung ist gewollt**, weil der Nutzer hier selbst nach der Datei
/// gefragt hat und eine Antwort schuldet ist. Still nichts zu tun waere der
/// Fehler, den die Meldung vermeidet.
#[must_use]
pub fn belegungsdatei_ohne_ablageordner() -> String {
    satz(
        Text::BelegungsdateiOhneAblageordner,
        &[("datei", &belegungsdateiname())],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::sync::Arc;
    use std::thread;

    use krk_core::verzeichnis::{Eintrag, Typ};

    use crate::pruefordner::Pruefordner;

    fn eintrag(name: &str, typ: Typ) -> Eintrag {
        Eintrag::mit_versteckt(
            name.to_owned(),
            0,
            std::time::SystemTime::UNIX_EPOCH,
            typ,
            false,
        )
    }

    fn modell_mit(namen: &[(&str, Typ)]) -> Ordnermodell {
        let mut modell = Ordnermodell::neu(1);
        modell.anhaengen(namen.iter().map(|(name, typ)| eintrag(name, *typ)));
        modell.abschliessen();
        modell
    }

    /// Der 11.11.2026 um 14:32 Uhr, das Beispiel aus C4.2.
    fn beispielzeit() -> Ortszeit {
        Ortszeit {
            jahr: 2026,
            monat: 11,
            tag: 11,
            stunde: 14,
            minute: 32,
            sekunde: 7,
        }
    }

    /// Ein Notizordner in einem Pruefpfad, gebaut ohne Systemaufruf; auf der
    /// Platte steht er nicht, und die Erkennung fragt sie auch nicht.
    fn probeheim() -> krk_core::heimordner::Heimordner {
        krk_core::heimordner::Heimordner::ohne_aufloesung(
            PathBuf::from("/pruefpfad/notizen"),
            Some(Path::new("/pruefpfad")),
        )
    }

    /// Die Tafel von [`anlegename`] (C4.2 bis C4.7): allein eine Datei im
    /// Protokollordner bekommt Datum, Uhrzeit und `.md`; ein Ordner dort und
    /// jede Datei an jedem anderen Ort entstehen unter dem getippten Namen,
    /// und ohne Ortszeit entsteht in `minutes/` kein Name.
    #[test]
    fn die_tafel_des_anzulegenden_namens() {
        let uhr = || Some(beispielzeit());
        let tafel: [(Anlegeart, bool, &str, &str); 9] = [
            // C4.2: das Beispiel der Spezifikation.
            (
                Anlegeart::Datei,
                true,
                "besprechung",
                "261111-1432-besprechung.md",
            ),
            // C4.4: eine vorhandene Endung `.md` wird nicht verdoppelt.
            (
                Anlegeart::Datei,
                true,
                "besprechung.md",
                "261111-1432-besprechung.md",
            ),
            (
                Anlegeart::Datei,
                true,
                "Besprechung.MD",
                "261111-1432-Besprechung.MD",
            ),
            // C4.5: eine andere Endung bleibt und bekommt `.md` dahinter.
            (
                Anlegeart::Datei,
                true,
                "liste.txt",
                "261111-1432-liste.txt.md",
            ),
            // C4.7: ein Ordner in `minutes/` bleibt, wie er getippt ist.
            (Anlegeart::Ordner, true, "besprechung", "besprechung"),
            (Anlegeart::Ordner, true, "liste.md", "liste.md"),
            // C4.6: in jedem anderen Ordner entsteht der getippte Name.
            (Anlegeart::Datei, false, "besprechung", "besprechung"),
            (Anlegeart::Datei, false, "liste.txt", "liste.txt"),
            (Anlegeart::Ordner, false, "besprechung", "besprechung"),
        ];
        for (art, im_protokollordner, getippt, erwartet) in tafel {
            assert_eq!(
                anlegename(art, im_protokollordner, getippt, uhr),
                Ok(erwartet.to_owned()),
                "{art:?}, im Protokollordner: {im_protokollordner}, getippt: {getippt}"
            );
        }

        // Ohne Ortszeit die Abweisung, und allein dort, wo sie gebraucht wird.
        assert_eq!(
            anlegename(Anlegeart::Datei, true, "besprechung", || None),
            Err(Anlegehindernis::OhneOrtszeit)
        );
        assert_eq!(
            Anlegehindernis::OhneOrtszeit.grund(),
            "Das heutige Datum ließ sich nicht bestimmen."
        );
        for (art, im_protokollordner) in [
            (Anlegeart::Ordner, true),
            (Anlegeart::Datei, false),
            (Anlegeart::Ordner, false),
        ] {
            assert_eq!(
                anlegename(art, im_protokollordner, "besprechung", || None),
                Ok("besprechung".to_owned()),
                "{art:?}, im Protokollordner: {im_protokollordner}: braucht keine Uhr"
            );
        }
    }

    /// Die Uhr wird allein gelesen, wenn ein Protokollname entsteht, und dann
    /// genau einmal: ein Anlegen an jedem anderen Ort liest keine.
    #[test]
    fn die_uhr_wird_allein_fuer_einen_protokollnamen_gelesen() {
        for (art, im_protokollordner, erwartet) in [
            (Anlegeart::Datei, true, 1),
            (Anlegeart::Ordner, true, 0),
            (Anlegeart::Datei, false, 0),
            (Anlegeart::Ordner, false, 0),
        ] {
            let mut gelesen = 0;
            let _ = anlegename(art, im_protokollordner, "a", || {
                gelesen += 1;
                Some(beispielzeit())
            });
            assert_eq!(
                gelesen, erwartet,
                "{art:?}, im Protokollordner: {im_protokollordner}"
            );
        }
    }

    /// Der Hinweis des Blattes steht genau dort, wo [`anlegename`] einen
    /// anderen Namen bildet als den getippten, und in allen drei Sprachen
    /// (C4.10).
    #[test]
    fn der_hinweis_steht_genau_wo_ein_protokollname_entsteht() {
        assert_eq!(
            anlegehinweis(Anlegeart::Datei, true),
            Some("Datum, Uhrzeit und .md werden ergänzt: JJMMTT-HHMM-<Name>.md")
        );
        assert_eq!(anlegehinweis(Anlegeart::Ordner, true), None);
        assert_eq!(anlegehinweis(Anlegeart::Datei, false), None);
        assert_eq!(anlegehinweis(Anlegeart::Ordner, false), None);

        use krk_core::sprache::Sprache;
        assert_eq!(
            Sprache::En.text(Text::ProtokollnameHinweis),
            "Date, time and .md are added: YYMMDD-HHMM-<name>.md"
        );
        assert_eq!(
            Sprache::Fr.text(Text::ProtokollnameHinweis),
            "La date, l’heure et .md sont ajoutées\u{a0}: AAMMJJ-HHMM-<nom>.md"
        );
    }

    /// Die Tafel von [`im_protokollordner`] (C4.6): allein `minutes`
    /// unmittelbar im geltenden Notizordner, an einem lokalen Ort.
    #[test]
    fn der_protokollordner_ist_allein_minutes_im_geltenden_notizordner() {
        let heim = probeheim();
        let gilt: Notizort = Ok(heim.clone());
        let minutes = heim.protokollordner();
        assert_eq!(minutes, PathBuf::from("/pruefpfad/notizen/minutes"));

        assert!(im_protokollordner(&gilt, &Ort::Lokal(minutes.clone())));
        for anders in [
            minutes.join("2026"),
            heim.geschrieben().to_path_buf(),
            PathBuf::from("/pruefpfad/minutes"),
            PathBuf::from("/pruefpfad/anderswo/minutes"),
            PathBuf::from("/pruefpfad/notizen/Minutes"),
        ] {
            assert!(
                !im_protokollordner(&gilt, &Ort::Lokal(anders.clone())),
                "{} gilt als Protokollordner",
                anders.display()
            );
        }

        // Ein Ordner auf einem Server ist es nie, auch unter demselben Pfad.
        let fern = Ort::Fern(crate::fernprobe::ferner_ort(
            "rechner",
            None,
            "/pruefpfad/notizen/minutes",
        ));
        assert!(!im_protokollordner(&gilt, &fern));

        // Ohne geltenden Notizort ist es keiner.
        let ohne: Notizort = Err(krk_core::heimordner::ort::Ortsfehler::Leer);
        assert!(!im_protokollordner(&ohne, &Ort::Lokal(minutes)));
    }

    /// C4.8: steht in `minutes/` schon eine Datei mit dem entstehenden Namen,
    /// wird sie nicht ueberschrieben, und die Meldung nennt den entstehenden
    /// Namen und nicht den getippten, in demselben Satz wie in jedem anderen
    /// Ordner.
    #[test]
    fn ein_vergebener_protokollname_wird_mit_dem_entstehenden_namen_gemeldet() {
        let pruefordner = Pruefordner::neu("protokollname-vergeben");
        let minutes = pruefordner.ordner("minutes");
        let vorhanden = pruefordner.datei("minutes/261111-1432-besprechung.md", "steht schon da");

        let name = anlegename(Anlegeart::Datei, true, "besprechung", || {
            Some(beispielzeit())
        })
        .expect("mit Ortszeit entsteht ein Name");
        let fehler = krk_core::operation::datei_anlegen(&minutes, &name)
            .expect_err("der Name ist vergeben, das Anlegen muss scheitern");
        assert_eq!(fehler.kind(), io::ErrorKind::AlreadyExists);

        let meldung = anlegefehler(Anlegeart::Datei, &name, &fehler);
        assert_eq!(
            meldung,
            satz(
                Text::NameSchonVergeben,
                &[("name", &"261111-1432-besprechung.md")]
            )
        );
        assert!(
            meldung.contains("261111-1432-besprechung.md"),
            "die Meldung nennt den entstehenden Namen nicht: {meldung}"
        );
        assert_eq!(
            std::fs::read(&vorhanden).expect("die vorhandene Datei ist lesbar"),
            b"steht schon da",
            "die vorhandene Datei ist ueberschrieben"
        );
        assert!(
            !minutes.join("besprechung").exists(),
            "unter dem getippten Namen ist etwas entstanden"
        );

        // Derselbe Weg ohne vergebenen Namen legt genau die eine Datei an.
        let frei = anlegename(Anlegeart::Datei, true, "frei", || Some(beispielzeit()))
            .expect("mit Ortszeit entsteht ein Name");
        let pfad = krk_core::operation::datei_anlegen(&minutes, &frei)
            .expect("ein freier Name laesst sich anlegen");
        assert_eq!(pfad, minutes.join("261111-1432-frei.md"));
    }

    /// Der Betriebscode einer Datei dieser Kiste: alles vor ihrem ersten
    /// Pruefmodul, also vor der ersten Zeile `mod …` unmittelbar unter der
    /// Attributzeile des Probenbaus. Derselbe Schnitt wie `betriebscode` in
    /// `appkit/anwendung.rs`; eine `use`-Zeile unter dem Attribut schneidet
    /// nicht.
    fn vor_dem_pruefmodul(inhalt: &str) -> &str {
        let attribut = concat!("#[cfg(", "test)]");
        let mut stelle = 0;
        let mut davor_attribut = None;
        for zeile in inhalt.split_inclusive('\n') {
            let kern = zeile.trim_end();
            if let Some(beginn) = davor_attribut
                && ["mod ", "pub(super) mod ", "pub(crate) mod "]
                    .iter()
                    .any(|kopf| kern.starts_with(kopf))
            {
                return &inhalt[..beginn];
            }
            davor_attribut = (kern == attribut).then_some(stelle);
            stelle += zeile.len();
        }
        inhalt
    }

    /// C4.7: die Namensregel hat im Betriebscode von `krk-ui` genau einen
    /// Rufer, [`anlegename`] in dieser Datei, und der seinerseits genau
    /// einen, `anlegen_ausfuehren`. „Ordner anlegen“, Umbenennen,
    /// Stapelumbenennen, Duplizieren, Kopieren und Verschieben erreichen sie
    /// damit nicht.
    ///
    /// **Was sie nicht sieht:** einen Aufruf unter anderem Namen (`use … as`)
    /// und einen Rufer im Kern; dort hat die Regel keinen im Betriebscode,
    /// und das haelt diese Probe nicht.
    #[test]
    fn die_namensregel_hat_genau_einen_rufer() {
        let mut regel = Vec::new();
        let mut name = Vec::new();
        for (datei, inhalt) in crate::quellbaum::quelldateien() {
            if !datei.starts_with("krk-ui/src/") {
                continue;
            }
            let code = vor_dem_pruefmodul(&inhalt);
            for _ in 0..crate::quellbaum::aufrufstellen(code, "protokollname") {
                regel.push(datei.clone());
            }
            for _ in 0..crate::quellbaum::aufrufstellen(code, "anlegename") {
                name.push(datei.clone());
            }
        }
        assert_eq!(
            regel,
            ["krk-ui/src/kommandos/operationen.rs"],
            "die Namensregel hat einen Rufer zu viel oder keinen"
        );
        assert_eq!(
            name,
            ["krk-ui/src/appkit/anwendung.rs"],
            "die Entscheidung ueber den Namen hat einen Rufer zu viel oder keinen"
        );
        let anwendung = crate::quellbaum::quelldateien()
            .into_iter()
            .find(|(datei, _)| datei == "krk-ui/src/appkit/anwendung.rs")
            .expect("anwendung.rs steht im Quellbaum")
            .1;
        let kopf = concat!("fn anlegen_", "ausfuehren(");
        let beginn = anwendung.find(kopf).expect("der Rumpf steht in der Datei");
        let rumpf = &anwendung[beginn..];
        let rumpf = &rumpf[..rumpf.find("\n    }\n").expect("der Rumpf endet")];
        assert_eq!(
            crate::quellbaum::aufrufstellen(rumpf, "anlegename"),
            1,
            "der eine Rufer ist nicht das Anlegen im lokalen Zweig"
        );
    }

    #[test]
    fn ohne_markierung_wirkt_der_befehl_auf_den_eintrag_unter_der_auswahl() {
        let mut modell = modell_mit(&[("a.txt", Typ::Datei), ("b.txt", Typ::Datei)]);
        let index = modell.index_von_namen("b.txt").expect("b.txt steht da");
        modell.auswahl_setzen(Some(index));

        let auswahl = betroffene(&modell, Path::new("/tmp/x"));
        assert_eq!(auswahl.pfade, [PathBuf::from("/tmp/x/b.txt")]);
        assert_eq!(auswahl.ordner, 0);
    }

    #[test]
    fn die_markierung_hat_vorrang_vor_der_auswahl() {
        let mut modell = modell_mit(&[
            ("a.txt", Typ::Datei),
            ("unten", Typ::Ordner),
            ("c.txt", Typ::Datei),
        ]);
        let auswahl_index = modell.index_von_namen("c.txt").expect("c.txt steht da");
        modell.auswahl_setzen(Some(auswahl_index));
        for name in ["a.txt", "unten"] {
            let index = modell.index_von_namen(name).expect("steht da");
            modell.markierung_umschalten(index);
        }

        let auswahl = betroffene(&modell, Path::new("/tmp/x"));
        // Sichtreihenfolge, nicht Lesereihenfolge: die Vorgabesortierung
        // stellt Ordner vor Dateien.
        assert_eq!(
            auswahl.pfade,
            [PathBuf::from("/tmp/x/unten"), PathBuf::from("/tmp/x/a.txt")],
            "die markierten Eintraege, in Sichtreihenfolge"
        );
        assert_eq!(auswahl.ordner, 1, "der Ordner wird gesondert gezaehlt");
    }

    #[test]
    fn ohne_auswahl_und_ohne_markierung_ist_nichts_betroffen() {
        let modell = modell_mit(&[("a.txt", Typ::Datei)]);
        assert!(betroffene(&modell, Path::new("/tmp/x")).ist_leer());
    }

    /// Die Auswahl fuehrt je Pfad genau eine Art, an derselben Stelle, und die
    /// Art ist die des Modells: ein Ordner ist ein Ordner, eine Verknuepfung
    /// auf was auch immer ist keiner.
    ///
    /// Die gleiche Laenge haelt allein der Bauort [`betroffene`]; diese Probe
    /// ist sein Zeuge, und [`Auswahl::adressen`] stuende ohne sie auf einem
    /// stillschweigend kuerzeren `zip`.
    #[test]
    fn die_auswahl_fuehrt_je_pfad_seine_art_aus_dem_modell() {
        let mut modell = modell_mit(&[
            ("a.txt", Typ::Datei),
            ("unten", Typ::Ordner),
            ("zeiger", Typ::Verknuepfung),
        ]);
        for name in ["a.txt", "unten", "zeiger"] {
            let index = modell.index_von_namen(name).expect("steht da");
            modell.markierung_umschalten(index);
        }

        let auswahl = betroffene(&modell, Path::new("/tmp/x"));
        assert_eq!(
            auswahl.pfade.len(),
            auswahl.ist_ordner.len(),
            "je Pfad eine Art"
        );
        let adressen: Vec<(PathBuf, bool)> = auswahl
            .adressen()
            .map(|(pfad, ist_ordner)| (pfad.to_path_buf(), ist_ordner))
            .collect();
        assert_eq!(
            adressen.len(),
            auswahl.zahl(),
            "keine Adresse geht verloren"
        );
        for (pfad, ist_ordner) in adressen {
            let name = pfad.file_name().and_then(|n| n.to_str()).unwrap_or("");
            assert_eq!(ist_ordner, name == "unten", "{name} traegt die falsche Art");
        }
        assert_eq!(auswahl.ordner, 1);
    }

    // ------------------------------------------------------------------
    // Die Auswahl vor dem Rechtsklick (Nutzerentscheid vom 260812-1200)
    // ------------------------------------------------------------------

    /// Der Regelfall: die angeklickte Zeile ist nicht markiert, die Auswahl
    /// rueckt auf sie.
    #[test]
    fn der_rechtsklick_setzt_die_auswahl_auf_die_angeklickte_zeile() {
        let mut modell = modell_mit(&[("a.txt", Typ::Datei), ("b.txt", Typ::Datei)]);
        let index = modell.index_von_namen("a.txt").expect("a.txt steht da");
        modell.auswahl_setzen(Some(index));

        assert_eq!(
            rechtsklick_zielzeile(&modell, 1),
            Some(1),
            "b.txt steht in Zeile 1 und ist nicht markiert"
        );
    }

    /// Die tragende Ausnahme: auf einer markierten Zeile bleibt alles stehen.
    ///
    /// Sie ist der Grund, aus dem die dritte Moeglichkeit des Datensatzes
    /// abgelehnt ist. Geprueft wird sie mit einer Markierung ueber mehrere
    /// Zeilen, weil genau das der Fall ist, den der Nutzer verlieren wuerde.
    #[test]
    fn auf_einer_markierten_zeile_bewegt_der_rechtsklick_nichts() {
        let mut modell = modell_mit(&[
            ("a.txt", Typ::Datei),
            ("b.txt", Typ::Datei),
            ("c.txt", Typ::Datei),
        ]);
        for name in ["a.txt", "b.txt", "c.txt"] {
            let index = modell.index_von_namen(name).expect("steht da");
            modell.markierung_umschalten(index);
        }

        assert_eq!(rechtsklick_zielzeile(&modell, 0), None);
        assert_eq!(rechtsklick_zielzeile(&modell, 1), None);
        assert_eq!(rechtsklick_zielzeile(&modell, 2), None);
    }

    /// Eine Markierung anderswo haelt den Rechtsklick auf einer unmarkierten
    /// Zeile nicht auf.
    ///
    /// Die Ausnahme fragt nach der angeklickten Zeile und nicht danach, ob
    /// ueberhaupt etwas markiert ist.
    #[test]
    fn eine_markierung_anderswo_haelt_den_rechtsklick_nicht_auf() {
        let mut modell = modell_mit(&[("a.txt", Typ::Datei), ("b.txt", Typ::Datei)]);
        let index = modell.index_von_namen("a.txt").expect("a.txt steht da");
        modell.markierung_umschalten(index);

        assert_eq!(rechtsklick_zielzeile(&modell, 1), Some(1));
    }

    /// Nach dem Rechtsklick auf eine unmarkierte Zeile wirkt der Befehl auf
    /// genau diese Zeile (Nutzerentscheid vom 260907-0703).
    ///
    /// **Die Probe zum Fall, den der Entscheid geschlossen hat**, und sie hat
    /// zwei Haelften, weil erst beide zusammen die Aussage tragen: die Antwort
    /// von [`rechtsklick_zielzeile`] allein sagt nur, wohin die Auswahl rueckt,
    /// und was danach betroffen ist, entscheidet [`betroffene`]. Bis zum
    /// 260907 zeigte das Menue in dieser Lage auf `b.txt` und wirkte auf
    /// `a.txt`.
    ///
    /// Nachgestellt wird der Weg des Aufrufers Zug um Zug: die Markierung
    /// aufheben, die Auswahl auf die zurueckgegebene Zeile setzen, dann
    /// [`betroffene`] fragen. Was der Aufrufer daraus in AppKit macht, steht in
    /// `crate::appkit::tabelle::DateifensterQuelle::rechtsklick_auswahl_nachziehen`.
    #[test]
    fn nach_dem_rechtsklick_wirkt_der_befehl_auf_die_angeklickte_zeile() {
        let mut modell = modell_mit(&[("a.txt", Typ::Datei), ("b.txt", Typ::Datei)]);
        let index = modell.index_von_namen("a.txt").expect("a.txt steht da");
        modell.markierung_umschalten(index);
        modell.auswahl_setzen(Some(index));

        let zeile = rechtsklick_zielzeile(&modell, 1).expect("b.txt ist nicht markiert");
        modell.markierung_aufheben();
        let eintrag = modell.eintragsindex(zeile).expect("die Zeile traegt einen");
        modell.auswahl_setzen(Some(eintrag));

        assert_eq!(
            betroffene(&modell, Path::new("/tmp/x")).pfade,
            [PathBuf::from("/tmp/x/b.txt")],
            "der Befehl wirkt auf die angeklickte Zeile und nicht auf die \
             Markierung anderswo"
        );
    }

    /// Auf einer markierten Zeile bleibt die Markierung die betroffene Menge.
    ///
    /// Die Gegenprobe zur vorigen: [`rechtsklick_zielzeile`] antwortet `None`,
    /// der Aufrufer hebt deshalb nichts auf, und [`betroffene`] liefert weiter
    /// alle markierten Eintraege. Ohne diese Probe waere ein Aufheben ohne
    /// jede Ausnahme gruen — und wer dreissig Eintraege markiert hat und mit
    /// rechts auf einen davon klickt, verloere sie.
    #[test]
    fn auf_einer_markierten_zeile_bleibt_die_markierung_die_betroffene_menge() {
        let mut modell = modell_mit(&[("a.txt", Typ::Datei), ("b.txt", Typ::Datei)]);
        for name in ["a.txt", "b.txt"] {
            let index = modell.index_von_namen(name).expect("steht da");
            modell.markierung_umschalten(index);
        }

        assert_eq!(rechtsklick_zielzeile(&modell, 1), None);
        assert_eq!(
            betroffene(&modell, Path::new("/tmp/x")).pfade,
            [PathBuf::from("/tmp/x/a.txt"), PathBuf::from("/tmp/x/b.txt")],
            "beide markierten Eintraege bleiben betroffen"
        );
    }

    /// `rowAtPoint:` liefert -1, wenn der Klick auf keine Zeile fiel.
    #[test]
    fn ein_klick_auf_keine_zeile_setzt_keine_auswahl() {
        let modell = modell_mit(&[("a.txt", Typ::Datei)]);
        assert_eq!(rechtsklick_zielzeile(&modell, -1), None);
    }

    /// Eine Zeilennummer jenseits der Liste faellt in dieselbe Antwort.
    #[test]
    fn eine_zeile_jenseits_der_liste_setzt_keine_auswahl() {
        let modell = modell_mit(&[("a.txt", Typ::Datei)]);
        assert_eq!(rechtsklick_zielzeile(&modell, 1), None);
        assert_eq!(
            rechtsklick_zielzeile(&modell_mit(&[]), 0),
            None,
            "die leere Liste hat keine Zeile 0"
        );
    }

    /// Der Beleg zur Wahl "kein Takt": viele Meldungen, wenige Weckrufe.
    ///
    /// Die Prueflast ist die des namentlichen Abnahmepunkts von S16: eine Kopie
    /// von 5.000 Eintraegen meldet 5.000-mal. Gezeichnet wird dazwischen
    /// zehnmal, und genau zehn Weckrufe duerfen es sein — je einer nach jedem
    /// Zeichendurchgang, und der erste davor.
    #[test]
    fn die_buendelung_haelt_die_zahl_der_weckrufe_klein() {
        let buendelung = Buendelung::neu();
        let mut weckrufe = 0;
        for meldung in 0..5_000 {
            if buendelung.melden() {
                weckrufe += 1;
            }
            // Alle 500 Meldungen kommt der Hauptfaden dazwischen und zeichnet.
            if meldung % 500 == 499 {
                buendelung.gezeichnet();
            }
        }
        assert_eq!(
            weckrufe, 10,
            "5.000 Meldungen bei zehn Zeichendurchgaengen ergeben zehn Weckrufe"
        );
    }

    /// Ohne einen Zeichendurchgang bleibt es bei einem einzigen Weckruf.
    #[test]
    fn ohne_zeichendurchgang_weckt_nur_die_erste_meldung() {
        let buendelung = Buendelung::neu();
        let geweckt = (0..100_000).filter(|_| buendelung.melden()).count();
        assert_eq!(geweckt, 1);
        assert!(buendelung.steht_aus());
    }

    /// Dieselbe Rechnung ueber die Fadengrenze, wie sie im Betrieb laeuft.
    ///
    /// Geteilt wird die [`Buendelung`] und nicht der ganze [`Vorgangszustand`]
    /// darum. Im Betrieb steckt sie in ihm, und er steckt in einem `Arc`, den
    /// sich Haupt- und Vermittlerfaden teilen; gerechnet wird aber allein in
    /// ihr. Seit der Zustand den Abbruchgriff eines wirklichen Laufs traegt,
    /// braeuchte diese Pruefung sonst einen Lauf, den sie nicht startet, oder
    /// einen Griff ohne Lauf, den es zu bauen nicht wert waere.
    #[test]
    fn auch_ueber_die_fadengrenze_weckt_nicht_jede_meldung() {
        let buendelung = Arc::new(Buendelung::neu());
        let arbeiter = Arc::clone(&buendelung);
        let melder = thread::spawn(move || (0..20_000).filter(|_| arbeiter.melden()).count());
        let weckrufe = melder.join().expect("der Melderfaden ist gescheitert");
        assert!(
            weckrufe <= 20_000,
            "eine Obergrenze, die immer haelt; die Aussage steht darunter"
        );
        assert_eq!(
            weckrufe, 1,
            "ohne einen einzigen Zeichendurchgang bleibt es bei einem Weckruf"
        );
    }

    #[test]
    fn die_vorgangsanzeige_erscheint_erst_nach_150_ms() {
        let begonnen = Instant::now();
        assert!(!anzeige_faellig(begonnen, begonnen));
        assert!(!anzeige_faellig(
            begonnen,
            begonnen + Duration::from_millis(149)
        ));
        assert!(anzeige_faellig(begonnen, begonnen + ANZEIGEVERZUG));
    }

    /// Die Zeile nennt den Abbruch, weil er seine Schaltflaeche verloren hat.
    #[test]
    fn die_vorgangszeile_nennt_den_abbruch_und_bleibt_einzeilig() {
        let art = Vorgangsart::Lokal(Art::Kopieren {
            ziel: "/tmp".into(),
        });
        let vorbereitung = vorgangszeile(&art, None, 3);
        assert!(vorbereitung.contains("Esc bricht ab"), "{vorbereitung}");
        assert!(vorbereitung.starts_with("Kopieren"), "{vorbereitung}");

        let zeile = vorgangszeile(
            &art,
            Some(&Fortschritt {
                eintraege: 4_812,
                bytes: 1_200_000_000,
                eintrag: PathBuf::from("/tmp/quelle/beispiel.txt"),
            }),
            3,
        );
        assert!(zeile.contains("4.812"), "{zeile}");
        assert!(zeile.contains("1,2 GB"), "{zeile}");
        assert!(zeile.contains("3 ausgewählte Positionen"), "{zeile}");
        assert!(zeile.contains("beispiel.txt"), "{zeile}");
        assert!(zeile.contains("Esc bricht ab"), "{zeile}");
        for text in [&vorbereitung, &zeile] {
            assert!(
                !text.contains('\n'),
                "die Statuszeile ist einzeilig: {text}"
            );
        }
    }

    #[test]
    fn ein_zweiter_befehl_meldet_den_laufenden_vorgang() {
        let text = schon_ein_vorgang(&Vorgangsart::Lokal(Art::InDenPapierkorb));
        assert!(text.contains("bereits"), "{text}");
        assert!(text.contains("In den Papierkorb räumen"), "{text}");
    }

    /// Die Sperre gilt fuer ein stehendes Blatt und nicht mehr fuer einen
    /// laufenden Vorgang; der zweite Fall wohnt in `kommando_ausfuehren`.
    ///
    /// **Der Name sagt „die Blattsperre" und nicht „ein stehendes Blatt".**
    /// Gemessen wird diese eine Regel; was insgesamt durchkommt, solange ein
    /// Blatt steht, sind vier Kommandos, und das misst
    /// `zulaessigkeit::waehrend_eines_blattes_kommen_genau_diese_vier_durch`.
    #[test]
    fn die_blattsperre_laesst_allein_den_abbruch_durch() {
        assert!(waehrend_blatt_erlaubt(Kommando::Abbrechen));
        assert!(!waehrend_blatt_erlaubt(Kommando::InPapierkorb));
        assert!(!waehrend_blatt_erlaubt(Kommando::AuswahlRunter));
        assert!(
            !waehrend_blatt_erlaubt(Kommando::FensterWechseln),
            "der Tabulator gehoert dem Blatt, sonst ist es ohne Maus nicht zu beantworten"
        );
    }

    /// Die eine Ausnahme bleibt die eine, und der Notizordner steht
    /// ausdruecklich nicht darin.
    ///
    /// **Der Durchgang geht ueber alle Kommandos**, damit die Aussage „genau
    /// der Abbruch, und zwar in dieser Regel" nicht an einer Handvoll
    /// ausgesuchter Gegenbeispiele haengt wie die Nachbarin darueber. Die
    /// Aussage handelt von [`waehrend_blatt_erlaubt`] und nicht von der Lage
    /// „ein Blatt steht"; der Unterschied steht am Doc-Kommentar der Regel.
    /// Ein neues Kommando kommt hier stillschweigend
    /// und richtig mit „gehoert nicht dazu" an; wer es dennoch eintraegt, sieht
    /// diese Probe rot.
    ///
    /// **Warum der Notizordner eine eigene Zeile bekommt, obwohl der Durchgang
    /// ihn schon deckt:** F2 wirkt aus jedem Bereich heraus, und ein Eintrag
    /// hier waere der naheliegende Griff, ihn auch aus einem stehenden Blatt
    /// heraus wirken zu lassen. C1 des Spec
    /// `260926-0007_*_spec-f2-oeffnet-krkhome-mit-notizen-aufgaben-geheimnissen.md`
    /// sagt das Gegenteil zu: wie jeder andere Befehl nicht, solange ein Blatt
    /// steht. Die Zeile nennt den Befehl deshalb beim Namen und macht den
    /// Fehlschlag lesbar.
    #[test]
    fn in_der_blattsperre_bleibt_es_bei_dem_einen_abbruch() {
        let erlaubt: Vec<Kommando> = Kommando::KENNUNGEN
            .into_iter()
            .map(|(kommando, _)| kommando)
            .filter(|kommando| waehrend_blatt_erlaubt(*kommando))
            .collect();

        assert_eq!(
            erlaubt,
            vec![Kommando::Abbrechen],
            "die Blattsperre laesst nicht mehr allein den Abbruch durch"
        );
        assert!(
            !waehrend_blatt_erlaubt(Kommando::Notizordner),
            "der Notizordner steht in der Ausnahme; er soll wie jeder andere Befehl \
             nicht wirken, solange ein Blatt steht"
        );
    }

    #[test]
    fn der_abbruch_nennt_die_uebertragene_zahl() {
        let bericht = Bericht {
            abschluss: Abschluss::Abgebrochen,
            eintraege: 4_812,
            bytes: 1_200_000_000,
            uebersprungen: Vec::new(),
        };
        let text = abschlusstext(
            &Vorgangsart::Lokal(Art::Kopieren {
                ziel: "/tmp".into(),
            }),
            &bericht,
            5,
            0,
        );
        assert!(text.contains("4.812"), "{text}");
        assert!(text.contains("abgebrochen"), "{text}");
        assert!(
            text.contains("5 ausgewählte Positionen"),
            "beide Zahlen stehen nebeneinander: {text}"
        );
    }

    #[test]
    fn ohne_uebersprungene_eintraege_gibt_es_kein_blatt() {
        assert!(uebersprungenliste(&[]).is_none());
    }

    #[test]
    fn eine_lange_liste_uebersprungener_eintraege_wird_gekuerzt() {
        let viele: Vec<Uebersprungen> = (0..30)
            .map(|nummer| Uebersprungen {
                pfad: PathBuf::from(format!("/tmp/datei{nummer}")),
                grund: "keine Rechte".to_owned(),
            })
            .collect();
        let (frage, liste) = uebersprungenliste(&viele).expect("30 Eintraege ergeben ein Blatt");
        assert!(frage.contains("30"), "{frage}");
        assert_eq!(liste.lines().count(), HOECHSTENS_EINZELN + 1);
        assert!(liste.ends_with("… und 18 weitere"), "{liste}");
    }

    #[test]
    fn ein_vergebener_name_meldet_den_grund_und_nicht_den_systemwortlaut() {
        let fehler = io::Error::from(io::ErrorKind::AlreadyExists);
        let text = anlegefehler(Anlegeart::Ordner, "Bilder", &fehler);
        assert!(text.contains("Bilder"), "{text}");
        assert!(text.contains("schon"), "{text}");
        assert!(!text.contains("kind"), "{text}");
    }

    #[test]
    fn beide_anlegebefehle_fragen_dieselbe_frage_mit_eigenem_gegenstand() {
        assert!(Anlegeart::Ordner.frage().contains("Ordner"));
        assert!(Anlegeart::Datei.frage().contains("Datei"));
        assert_eq!(
            Anlegeart::Ordner.bestaetigen(),
            Anlegeart::Datei.bestaetigen(),
            "die Schaltflaeche heisst in beiden Faellen gleich"
        );
        assert_eq!(
            angelegt_text(Anlegeart::Datei, "notiz.md"),
            "Datei „notiz.md“ angelegt"
        );
    }

    /// Seit S17c laeuft das Stapel-Umbenennen ueber die Operationsmaschine und
    /// bekommt denselben Abschlusstext wie die uebrigen Arten. Die beiden
    /// Zahlen darin sagen zusammen, was `stapelbericht` vorher in einem eigenen
    /// Satz sagte: umbenannt wurden 48 Eintraege, bestaetigt hatte der Nutzer
    /// 50 Zeilen, also sind zwei stehengeblieben.
    #[test]
    fn der_abschlusstext_des_stapels_nennt_umbenannte_und_bestaetigte_zeilen() {
        let bericht = Bericht {
            abschluss: Abschluss::Fertig,
            eintraege: 48,
            bytes: 4_812,
            uebersprungen: Vec::new(),
        };
        let text = abschlusstext(
            &Vorgangsart::Lokal(Art::UmbenennenImStapel {
                neue_namen: Vec::new(),
            }),
            &bericht,
            50,
            0,
        );
        assert!(text.starts_with("Umbenennen fertig: "), "{text}");
        assert!(text.contains("48 Einträge"), "{text}");
        assert!(text.contains("50 ausgewählte Positionen"), "{text}");
    }

    /// Der geschnittene Eintrag kommt im Abschlusstext vor (Runde 17).
    ///
    /// **Die eine Stelle, an der der Nutzer davon erfaehrt.** Zip nimmt das
    /// Archiv des vorigen Laufs aus den Quellen; ohne diesen Halbsatz zeigte
    /// die Statuszeile eine Position weniger und beantwortete nicht, warum
    /// (`issues/260825-1249_*_der-schnitt-nimmt-markierte-eintraege-aus-dem-lauf-*`).
    #[test]
    fn der_abschlusstext_nennt_die_ausgelassenen_eintraege() {
        let bericht = Bericht {
            abschluss: Abschluss::Fertig,
            eintraege: 2,
            bytes: 4_812,
            uebersprungen: Vec::new(),
        };
        let art = Vorgangsart::Lokal(Art::Zippen {
            ziel: "/tmp/Projekte/Projekte.zip".into(),
        });

        let ohne = abschlusstext(&art, &bericht, 2, 0);
        assert!(
            !ohne.contains("ausgelassen"),
            "ein Lauf ohne Schnitt bekommt den Halbsatz nicht: {ohne}"
        );

        let mit = abschlusstext(&art, &bericht, 2, 1);
        assert!(
            mit.contains("ein Eintrag als Ziel dieses Laufs ausgelassen"),
            "{mit}"
        );
    }

    #[test]
    fn zahlen_bekommen_tausenderpunkte() {
        assert_eq!(zahl(0), "0");
        assert_eq!(zahl(999), "999");
        assert_eq!(zahl(1_000), "1.000");
        assert_eq!(zahl(4_812), "4.812");
        assert_eq!(zahl(1_234_567), "1.234.567");
    }

    // ------------------------------------------------------------------
    // Umbenennen eines einzelnen Eintrags (C4, Schritt 17b)
    // ------------------------------------------------------------------

    #[test]
    fn ein_unveraenderter_name_benennt_nichts_um() {
        assert_eq!(
            umbenennung_pruefen("bericht.txt", "bericht.txt"),
            Umbenennungswunsch::Unveraendert
        );
    }

    /// Der haeufigste Weg zum unveraenderten Namen: der Nutzer hat die Zelle
    /// geoeffnet und nur Leerzeichen angehaengt.
    #[test]
    fn leerzeichen_am_rand_fallen_weg_und_ergeben_denselben_namen() {
        assert_eq!(
            umbenennung_pruefen("bericht.txt", "  bericht.txt  "),
            Umbenennungswunsch::Unveraendert
        );
    }

    #[test]
    fn ein_neuer_name_kommt_getrimmt_zurueck() {
        assert_eq!(
            umbenennung_pruefen("alt.txt", "  neu.txt "),
            Umbenennungswunsch::Neu("neu.txt".to_owned())
        );
    }

    #[test]
    fn ein_unzulaessiger_name_wird_mit_grund_abgelehnt() {
        assert_eq!(
            umbenennung_pruefen("alt.txt", "   "),
            Umbenennungswunsch::Abgelehnt("der Name ist leer")
        );
        assert_eq!(
            umbenennung_pruefen("alt.txt", "unter/ordner"),
            Umbenennungswunsch::Abgelehnt("ein Name darf keinen Schrägstrich enthalten")
        );
        assert_eq!(
            umbenennung_pruefen("alt.txt", ".."),
            Umbenennungswunsch::Abgelehnt("'.' und '..' sind keine Namen")
        );
    }

    /// Der vergebene Name kommt vom Dateisystem und bekommt denselben Satz wie
    /// beim Anlegen.
    #[test]
    fn ein_vergebener_name_meldet_denselben_satz_wie_beim_anlegen() {
        let vergeben = io::Error::from(io::ErrorKind::AlreadyExists);
        assert_eq!(
            umbenennungsfehler("neu.txt", &vergeben),
            anlegefehler(Anlegeart::Datei, "neu.txt", &vergeben)
        );
        assert_eq!(
            umbenennungsfehler("neu.txt", &vergeben),
            "es gibt schon einen Eintrag namens „neu.txt“"
        );
    }

    /// Ein fernes Umbenennen oder Anlegen meldet sich mit denselben Saetzen
    /// wie das lokale (Entscheidungen 10 und 11 des Plans der sftp-Ordner):
    /// gelungen waehlt es den Namen und meldet beim Anlegen den neuen Eintrag,
    /// an einem vergebenen Namen gescheitert sagt es den Satz, den lokal
    /// `AlreadyExists` bekommt, und ein Grund im Wortlaut des Servers bleibt
    /// stehen. Kopieren, Verschieben und Loeschen bekommen keinen
    /// Namensabschluss.
    #[test]
    fn ein_fernes_umbenennen_und_anlegen_melden_sich_wie_die_lokalen() {
        let gelungen = Bericht {
            abschluss: Abschluss::Fertig,
            eintraege: 1,
            bytes: 0,
            uebersprungen: Vec::new(),
        };
        let gescheitert = |grund: String| Bericht {
            abschluss: Abschluss::Fertig,
            eintraege: 0,
            bytes: 0,
            uebersprungen: vec![Uebersprungen {
                pfad: PathBuf::from("kai@rechner:/srv/neu.txt"),
                grund,
            }],
        };
        let umbenennen = Fernart::Umbenennen {
            neuer_name: "neu.txt".to_owned(),
        };
        let anlegen = Fernart::Anlegen {
            name: "neu.txt".to_owned(),
            typ: Anlegetyp::Datei,
        };
        let vergeben = io::Error::from(io::ErrorKind::AlreadyExists);
        let grund_vergeben = text(Text::VorgangAmZielStehtEintrag).to_owned();

        assert_eq!(
            namensabschluss(&umbenennen, &gelungen),
            Some(Namensabschluss {
                meldung: None,
                waehlen: Some("neu.txt".to_owned()),
            })
        );
        assert_eq!(
            namensabschluss(&anlegen, &gelungen),
            Some(Namensabschluss {
                meldung: Some(angelegt_text(Anlegeart::Datei, "neu.txt")),
                waehlen: Some("neu.txt".to_owned()),
            })
        );
        assert_eq!(
            namensabschluss(&umbenennen, &gescheitert(grund_vergeben.clone())),
            Some(Namensabschluss {
                meldung: Some(umbenennungsfehler("neu.txt", &vergeben)),
                waehlen: None,
            })
        );
        assert_eq!(
            namensabschluss(&anlegen, &gescheitert(grund_vergeben)),
            Some(Namensabschluss {
                meldung: Some(anlegefehler(Anlegeart::Datei, "neu.txt", &vergeben)),
                waehlen: None,
            })
        );
        let fremd = namensabschluss(&umbenennen, &gescheitert("Operation timed out".to_owned()))
            .and_then(|abschluss| abschluss.meldung)
            .unwrap_or_default();
        assert!(fremd.ends_with("Operation timed out"), "{fremd}");

        for art in [
            Fernart::Loeschen,
            Fernart::Kopieren {
                ziel: krk_core::ort::Ort::Lokal(PathBuf::from("/ziel")),
            },
        ] {
            assert_eq!(namensabschluss(&art, &gelungen), None, "{art:?}");
        }
        let abgebrochen = Bericht {
            abschluss: Abschluss::Abgebrochen,
            ..gelungen
        };
        assert_eq!(
            namensabschluss(&umbenennen, &abgebrochen),
            None,
            "ein Abbruch ohne Grund nimmt den Abschlusstext"
        );
    }

    #[test]
    fn ein_anderer_fehler_behaelt_den_systemwortlaut() {
        let text = umbenennungsfehler("neu.txt", &io::Error::from(io::ErrorKind::NotFound));
        assert!(
            text.starts_with("„neu.txt“ ließ sich nicht vergeben: "),
            "{text}"
        );
    }

    #[test]
    fn datenmengen_bekommen_eine_einheit() {
        assert_eq!(menge(512), "512 Bytes");
        assert_eq!(menge(1_500), "1,5 kB");
        assert_eq!(menge(200_000_000), "200,0 MB");
        assert_eq!(menge(1_200_000_000), "1,2 GB");
    }

    /// Das fuenfte Abnahmekriterium von C11 als Probe: die Meldung nennt die
    /// **eingestellte** Kennung, nicht die Vorbelegung.
    ///
    /// Bis zum 260810 hielt diese Zusage allein der Abnahmelauf, und der ist
    /// Nutzerarbeit; wer den Satz umformulierte, konnte die Kennung
    /// herausnehmen, ohne dass `make check` etwas sagte
    /// (`issues/260810-1753_*_die-beiden-meldungen-des-terminal-befehls-sind-als-einzige-ihres-moduls-ungeprueft.md`).
    /// Der Halbsatz zum Neustart steht mit in der Probe: er ist die Antwort auf
    /// `issues/260807-0930_*_die-meldung-zur-buendelkennung-sagt-nicht-dass-settings-toml-erst-beim-start-gelesen-wird.md`
    /// und stuende sonst genauso ungedeckt da.
    #[test]
    fn die_meldung_zur_buendelkennung_nennt_die_eingestellte_kennung() {
        let text = kein_terminal("com.beispiel.KeinTerminal");
        assert!(
            text.contains("com.beispiel.KeinTerminal"),
            "die Meldung nennt die eingestellte Kennung nicht: {text}"
        );
        assert!(
            text.contains("settings.toml"),
            "die Meldung sagt nicht, wo die Kennung steht: {text}"
        );
        assert!(
            text.contains("Neustart"),
            "die Meldung sagt nicht, dass eine Aenderung erst nach einem Neustart wirkt: {text}"
        );
    }

    /// Alle drei Zweige von [`ordner_fehlt`].
    ///
    /// Der Fall, den C11 meint, ist der dritte: der sichtbare Tab traegt den
    /// Pfad noch, der Datentraeger ist weg. Geprueft wird jeweils, dass der
    /// Pfad in der Meldung steht — er ist die Angabe, mit der der Nutzer etwas
    /// anfangen kann.
    #[test]
    fn ein_fehlender_terminalordner_nennt_den_pfad() {
        let ordner = Pruefordner::neu("terminalordner");
        assert_eq!(
            ordner_fehlt(ordner.pfad()),
            None,
            "ein vorhandener Ordner laesst sich uebergeben"
        );

        let datei = ordner.datei("keine-mappe.txt", b"x");
        let text = ordner_fehlt(&datei).expect("eine Datei ist kein Ordner");
        assert!(
            text.contains(&datei.display().to_string()),
            "die Meldung nennt den Pfad nicht: {text}"
        );
        assert!(text.contains("kein Ordner mehr"), "{text}");

        let fehlt = ordner.unter("ausgeworfen");
        let text = ordner_fehlt(&fehlt).expect("ein fehlender Eintrag ist kein Ordner");
        assert!(
            text.contains(&fehlt.display().to_string()),
            "die Meldung nennt den Pfad nicht: {text}"
        );
        assert!(text.contains("nicht mehr erreichbar"), "{text}");
    }

    // ------------------------------------------------------------------
    // Die Pfade in der Zwischenablage (C1 und C2 der Runde 4)
    // ------------------------------------------------------------------

    /// Die Form aus C1 an den drei Faellen, die sie unterscheidet.
    ///
    /// Der abschliessende Schraegstrich ist keine Erfindung der Probe: die
    /// Pfadeingabe uebernimmt den getippten Text woertlich, also traegt ein Tab
    /// den Ordner `/tmp/x/`, wenn der Nutzer ihn so eingegeben hat.
    #[test]
    fn ein_abschliessender_trenner_faellt_ueberall_ausser_an_der_wurzel() {
        assert_eq!(
            pfadtext(Path::new("/Users/kai/Projekte")),
            "/Users/kai/Projekte"
        );
        assert_eq!(
            pfadtext(Path::new("/Users/kai/Projekte/")),
            "/Users/kai/Projekte"
        );
        assert_eq!(pfadtext(Path::new("/")), "/");
    }

    /// Eine Tilde entsteht auf diesem Weg nicht.
    ///
    /// [`pfadtext`] ruft die Anzeigenfunktion aus `krk_core::ablage::pfade`
    /// nicht; die Probe haelt fest, dass der Pfad ausgeschrieben bleibt, auch
    /// wenn er unter dem Benutzerverzeichnis liegt.
    #[test]
    fn der_pfadtext_bleibt_ausgeschrieben() {
        let heim = std::env::var("HOME").expect("HOME steht in der Umgebung");
        let pfad = PathBuf::from(&heim).join("Schreibtisch");
        let text = pfadtext(&pfad);
        assert!(text.starts_with(&heim), "{text}");
        assert!(!text.contains('~'), "{text}");
    }

    /// Ein Pfad je Zeile, und nach der letzten Zeile kein Umbruch (C2).
    #[test]
    fn pfadzeilen_trennt_mit_umbruechen_und_endet_ohne_einen() {
        let einer = [PathBuf::from("/tmp/x/a.txt")];
        assert_eq!(pfadzeilen(&einer), "/tmp/x/a.txt");
        assert_eq!(pfadzeilen(&einer).matches('\n').count(), 0);

        let drei = [
            PathBuf::from("/tmp/x/a.txt"),
            PathBuf::from("/tmp/x/b.txt"),
            PathBuf::from("/tmp/x/Unterordner/"),
        ];
        assert_eq!(
            pfadzeilen(&drei),
            "/tmp/x/a.txt\n/tmp/x/b.txt\n/tmp/x/Unterordner"
        );
        assert_eq!(pfadzeilen(&drei).matches('\n').count(), 2);
    }

    /// Die Meldung wechselt bei zwei Pfaden vom Pfad auf die Zahl (C1, C2).
    #[test]
    fn die_kopiermeldung_nennt_einen_pfad_und_sonst_die_zahl() {
        let einer = [PathBuf::from("/Users/kai/Projekte/")];
        assert_eq!(kopiermeldung(&einer), "Pfad kopiert: /Users/kai/Projekte");

        let zwei = [PathBuf::from("/tmp/x/a.txt"), PathBuf::from("/tmp/x/b.txt")];
        assert_eq!(kopiermeldung(&zwei), "2 Pfade kopiert");
    }

    /// Jeder der beiden Saetze fuer die leere Menge nennt seine eigene Folge.
    ///
    /// C2 verlangt den Wortlaut: die Statuszeile sagt, dass nichts zu
    /// **kopieren** war. Der Satz des Oeffners sagt dasselbe fuer sein Verb,
    /// und keiner der beiden nennt das des anderen. Die Lage dahinter ist
    /// dieselbe und steht an einer Stelle.
    #[test]
    fn jeder_satz_fuer_die_leere_menge_nennt_seine_eigene_folge() {
        // Kleingeschrieben verglichen: `str::contains` vergleicht
        // buchstabengenau, und ein "Kopier..." oder "Öffn..." am Satzanfang
        // entginge einer Zusicherung gegen die Kleinschreibung.
        let kopieren = nichts_zu_kopieren();
        let klein = kopieren.to_lowercase();
        assert!(klein.contains("kopieren"), "{kopieren}");
        assert!(!klein.contains("öffn"), "{kopieren}");

        let oeffnen = nichts_zu_oeffnen();
        let klein = oeffnen.to_lowercase();
        assert!(klein.contains("öffnen"), "{oeffnen}");
        assert!(!klein.contains("kopier"), "{oeffnen}");

        let lage = "nichts markiert und nichts ausgewählt";
        assert!(kopieren.ends_with(lage), "{kopieren}");
        assert!(oeffnen.ends_with(lage), "{oeffnen}");
    }

    /// Der dritte Satz durch [`nichts_betroffen`] ist der des Packens.
    ///
    /// Er steht in derselben Form wie seine zwei Geschwister darueber und nennt
    /// dieselbe Lage, weil Zip auf dieselbe Menge wirkt wie sie: auf
    /// [`betroffene`]. Ein anders gebauter Satz saehe wie eine andere Lage aus.
    #[test]
    fn der_satz_des_packens_steht_in_der_form_seiner_zwei_geschwister() {
        let packen = nichts_zu_packen();
        let klein = packen.to_lowercase();
        assert!(klein.contains("packen"), "{packen}");
        assert!(!klein.contains("kopier"), "{packen}");
        assert!(!klein.contains("öffn"), "{packen}");
        assert!(
            packen.ends_with("nichts markiert und nichts ausgewählt"),
            "{packen}"
        );
    }

    /// Der vierte Satz durch [`nichts_betroffen`] ist der des Aufdeckens.
    ///
    /// **Er traegt die Nennform, die das Deutsche fuer ein trennbares Verb
    /// verlangt**, und daran haengt der Schnitt des Rumpfes: „nichts zu
    /// anzeigen" waere kein Satz. Die drei aelteren lauten unveraendert, und
    /// genau das haelt die zweite Haelfte dieser Probe.
    #[test]
    fn der_satz_des_aufdeckens_traegt_die_getrennte_nennform() {
        let anzeigen = nichts_anzuzeigen();
        assert!(anzeigen.contains("anzuzeigen"), "{anzeigen}");
        assert!(!anzeigen.contains("zu anzeigen"), "{anzeigen}");
        assert!(
            anzeigen.ends_with("nichts markiert und nichts ausgewählt"),
            "{anzeigen}"
        );

        for satz in [
            nichts_zu_kopieren(),
            nichts_zu_oeffnen(),
            nichts_zu_packen(),
        ] {
            assert!(
                satz.starts_with("nichts zu "),
                "der Schnitt hat einen aelteren Satz veraendert: {satz}"
            );
        }
    }

    /// Die zwei Fehlbefunde von Unzip nennen zwei verschiedene Lagen.
    ///
    /// **Sie gehen bewusst nicht durch [`nichts_betroffen`]**, aus demselben
    /// Grund wie der Satz des Teilens: Unzip findet auch dann nichts, wenn
    /// etwas ausgewaehlt ist — es ist nur kein Archiv.
    ///
    /// Der erste nennt die Endung, denn sie ist die ganze Erkennungsregel; der
    /// zweite nennt die Auswahl, denn ueber sie kommt der Nutzer heraus.
    #[test]
    fn die_zwei_fehlbefunde_von_unzip_nennen_zwei_lagen() {
        let keines = kein_archiv();
        let mehrere = mehrere_archive();
        assert_ne!(keines, mehrere);
        for satz in [&keines, &mehrere] {
            assert!(satz.to_lowercase().contains("entpacken"), "{satz}");
            assert!(!satz.contains("markiert"), "{satz}");
            assert!(
                !satz.contains('\n'),
                "die Statuszeile ist einzeilig: {satz}"
            );
        }
        assert!(keines.contains(".zip"), "{keines}");
        assert!(mehrere.contains("Auswahl"), "{mehrere}");
    }

    /// Der Satz des Finders nennt die Buendelkennung nicht.
    ///
    /// Der Unterschied zu [`kein_terminal`], und er ist keine Wortklauberei:
    /// dort ist die Kennung die Angabe, mit der der Nutzer `settings.toml`
    /// berichtigt. Fuer den Finder steht sie fest im Baum; sie zu nennen gaebe
    /// dem Nutzer nichts und stellte dieselbe Zeichenfolge an eine zweite
    /// Stelle.
    #[test]
    fn der_satz_des_finders_nennt_die_kennung_nicht() {
        let finder = kein_finder();
        assert!(finder.contains("Finder"), "{finder}");
        assert!(!finder.contains("com.apple"), "{finder}");
        assert!(!finder.contains("settings.toml"), "{finder}");
        assert!(
            !finder.contains('\n'),
            "die Statuszeile ist einzeilig: {finder}"
        );
    }

    // ------------------------------------------------------------------
    // Duplizieren aus dem Kontextmenue (260930)
    // ------------------------------------------------------------------

    /// Der Wortlaut jedes Satzes des Duplizierens, Zeichen fuer Zeichen.
    ///
    /// **Von Hand geschrieben und mit Umlauten**, weil das der Nutzerentscheid
    /// N2 vom 260930 ist („ja, mach das auch auf deutsch") und keine Probe
    /// die Naht zwischen Umlaut und Umschrift haelt: hier steht jeder Satz,
    /// den der Nutzer auf diesem Weg liest, so da, wie er ihn liest.
    #[test]
    fn jeder_satz_des_duplizierens_traegt_seinen_wortlaut_mit_umlauten() {
        assert_eq!(duplikatfrage(), "Wie soll das Duplikat heißen?");
        assert_eq!(duplikat_bestaetigen(), "Duplizieren");
        assert_eq!(
            name_vergeben("bericht.txt"),
            "es gibt schon einen Eintrag namens „bericht.txt“"
        );
        assert_eq!(
            nichts_zu_duplizieren(),
            "nichts zu duplizieren: nichts markiert und nichts ausgewählt"
        );
        assert_eq!(
            mehrere_zu_duplizieren(),
            "nichts zu duplizieren: es sind mehrere Einträge markiert, und dupliziert wird \
             genau eine Datei"
        );
        assert_eq!(
            ordner_nicht_zu_duplizieren("Unterlagen"),
            "nichts zu duplizieren: „Unterlagen“ ist ein Ordner, und dupliziert wird allein \
             eine gewöhnliche Datei"
        );
        assert_eq!(
            verknuepfung_nicht_zu_duplizieren("verweis"),
            "nichts zu duplizieren: „verweis“ ist eine Verknüpfung, und dupliziert wird \
             allein eine gewöhnliche Datei"
        );
    }

    /// Die Saetze der Statuszeile bleiben einzeilig, und der vergebene Name
    /// bekommt denselben Satz wie beim Anlegen.
    #[test]
    fn die_saetze_des_duplizierens_sind_einzeilig_und_der_vergebene_name_teilt_seinen_satz() {
        for satz in [
            nichts_zu_duplizieren(),
            mehrere_zu_duplizieren(),
            ordner_nicht_zu_duplizieren("a"),
            verknuepfung_nicht_zu_duplizieren("a"),
        ] {
            assert!(satz.starts_with("nichts zu duplizieren: "), "{satz}");
            assert!(
                !satz.contains('\n'),
                "die Statuszeile ist einzeilig: {satz}"
            );
        }
        let fehler = io::Error::from(io::ErrorKind::AlreadyExists);
        assert_eq!(
            name_vergeben("a.txt"),
            anlegefehler(Anlegeart::Datei, "a.txt", &fehler)
        );
    }

    /// Die Pruefung des Namensblatts antwortet mit dem Satz aus
    /// `Namensfehler::grund` und mit nichts sonst.
    ///
    /// Die fuenf Fehleingaben aus Entscheidung 6 des Plans und ein
    /// gewoehnlicher Name, je gegen die Quelle des Satzes gehalten, damit
    /// keine zweite Fassung entsteht.
    #[test]
    fn namensgrund_nennt_den_grund_aus_namensfehler_und_sonst_keinen() {
        let tafel = [
            ("", Some(Namensfehler::Leer)),
            ("  ", Some(Namensfehler::Leer)),
            ("a/b", Some(Namensfehler::Schraegstrich)),
            (".", Some(Namensfehler::Punktname)),
            ("..", Some(Namensfehler::Punktname)),
            ("bericht.txt", None),
        ];
        for (eingabe, erwartet) in tafel {
            assert_eq!(
                namensgrund(eingabe),
                erwartet.map(Namensfehler::grund),
                "{eingabe:?}"
            );
        }
    }

    /// Die Tafel von [`konfliktform`] ueber alle Werte von [`Art`], von Hand
    /// geschrieben.
    ///
    /// **Dieselbe zweite Haelfte wie bei den drei Rechnungen davor**: der
    /// Uebersetzer erzwingt, dass jeder Wert beantwortet wird, nicht, dass
    /// eine Probe jeden nennt. Allein das Duplizieren bekommt die
    /// Namensnachfrage; jede andere Art bekommt das Konfliktblatt mit genau
    /// der Vorgabe, die [`konfliktgestalt`] ihr rechnet.
    #[test]
    fn allein_das_duplizieren_bekommt_die_namensnachfrage() {
        let ziel = PathBuf::from("/tmp/x");
        let blatt = |genau_ein_ziel, ersetzung| {
            Konfliktform::Blatt(Konfliktgestalt {
                genau_ein_ziel,
                ersetzung,
            })
        };
        let tafel: [(Art, Konfliktform); 7] = [
            (
                Art::Kopieren { ziel: ziel.clone() },
                blatt(false, Ersetzungsweg::Endgueltig),
            ),
            (
                Art::Verschieben { ziel: ziel.clone() },
                blatt(false, Ersetzungsweg::Endgueltig),
            ),
            (
                Art::InDenPapierkorb,
                blatt(false, Ersetzungsweg::Endgueltig),
            ),
            (
                Art::UmbenennenImStapel {
                    neue_namen: Vec::new(),
                },
                blatt(false, Ersetzungsweg::Endgueltig),
            ),
            (
                Art::Zippen { ziel: ziel.clone() },
                blatt(true, Ersetzungsweg::Papierkorb),
            ),
            (
                Art::Entpacken {
                    ziele: vec![ziel.clone()],
                },
                blatt(true, Ersetzungsweg::Papierkorb),
            ),
            (
                Art::Duplizieren {
                    neuer_name: "a".to_owned(),
                },
                Konfliktform::Namensnachfrage,
            ),
        ];
        for (art, erwartet) in tafel {
            assert_eq!(
                konfliktform(&Vorgangsart::Lokal(art.clone())),
                erwartet,
                "{art:?}"
            );
        }
    }

    /// Ein Vorgang mit einer fernen Seite bekommt das Konfliktblatt wie der
    /// lokale derselben Art, und seine Zeile heisst wie dessen (Schritt 5 des
    /// Plans der sftp-Ordner). „Ueberschreiben“ entfernt dort endgueltig, und
    /// die Schaltflaeche sagt es.
    #[test]
    fn ein_ferner_vorgang_bekommt_das_konfliktblatt_und_die_zeile_wie_lokal() {
        let ort = krk_core::ort::Ort::Lokal(PathBuf::from("/tmp/ziel"));
        let paare = [
            (
                Vorgangsart::Fern(Fernart::Kopieren { ziel: ort.clone() }),
                Vorgangsart::Lokal(Art::Kopieren {
                    ziel: "/tmp/ziel".into(),
                }),
            ),
            (
                Vorgangsart::Fern(Fernart::Verschieben { ziel: ort }),
                Vorgangsart::Lokal(Art::Verschieben {
                    ziel: "/tmp/ziel".into(),
                }),
            ),
        ];
        for (fern, lokal) in paare {
            assert_eq!(konfliktform(&fern), konfliktform(&lokal), "{fern:?}");
            assert_eq!(
                konfliktform(&fern),
                Konfliktform::Blatt(Konfliktgestalt {
                    genau_ein_ziel: false,
                    ersetzung: Ersetzungsweg::Endgueltig,
                })
            );
            assert_eq!(
                vorgangszeile(&fern, None, 2),
                vorgangszeile(&lokal, None, 2)
            );
            assert_eq!(schon_ein_vorgang(&fern), schon_ein_vorgang(&lokal));
        }
    }

    /// Die Namen der betroffenen Eintraege folgen derselben Regel wie die
    /// Pfade: die markierten haben den Vorrang, sonst gilt die Auswahl.
    #[test]
    fn die_betroffenen_namen_folgen_der_regel_der_pfade() {
        let mut modell = modell_mit(&[
            ("a.txt", Typ::Datei),
            ("unten", Typ::Ordner),
            ("c.txt", Typ::Datei),
        ]);
        let namen_der_pfade = |modell: &Ordnermodell| -> Vec<String> {
            betroffene(modell, Path::new("/tmp/x"))
                .pfade
                .iter()
                .map(|pfad| {
                    pfad.strip_prefix("/tmp/x")
                        .expect("im Ordner")
                        .display()
                        .to_string()
                })
                .collect()
        };
        assert!(betroffene_namen(&modell).is_empty());

        let auswahl = modell.index_von_namen("c.txt").expect("c.txt steht da");
        modell.auswahl_setzen(Some(auswahl));
        assert_eq!(betroffene_namen(&modell), ["c.txt"]);
        assert_eq!(betroffene_namen(&modell), namen_der_pfade(&modell));

        for name in ["a.txt", "unten"] {
            let index = modell.index_von_namen(name).expect("steht da");
            modell.markierung_umschalten(index);
        }
        assert_eq!(betroffene_namen(&modell), ["unten", "a.txt"]);
        assert_eq!(betroffene_namen(&modell), namen_der_pfade(&modell));
    }

    /// Ein Duplikat ist entstanden, wenn der Lauf fertig ist und genau einen
    /// Eintrag uebertragen hat.
    #[test]
    fn ein_duplikat_ist_entstanden_wenn_der_lauf_fertig_ist_und_einen_eintrag_traegt() {
        let bericht = |abschluss, eintraege| Bericht {
            abschluss,
            eintraege,
            bytes: 0,
            uebersprungen: Vec::new(),
        };
        assert!(duplikat_entstanden(&bericht(Abschluss::Fertig, 1)));
        assert!(!duplikat_entstanden(&bericht(Abschluss::Fertig, 0)));
        assert!(!duplikat_entstanden(&bericht(Abschluss::Abgebrochen, 1)));
    }

    // ------------------------------------------------------------------
    // Die Dateiverweise in der Zwischenablage (Runde 22)
    // ------------------------------------------------------------------

    /// Ein Name je Zeile, ohne Schlusszeilenumbruch, in gegebener Reihenfolge,
    /// und ein Ordner ohne abschliessenden Trenner (C2.1 bis C2.3).
    #[test]
    fn namenszeilen_tragen_namen_ohne_umbruch_am_ende_und_ohne_trenner() {
        let einer = [PathBuf::from("/tmp/x/a.txt")];
        assert_eq!(namenszeilen(&einer), "a.txt");
        assert_eq!(namenszeilen(&einer).matches('\n').count(), 0);

        let drei = [
            PathBuf::from("/tmp/x/c.txt"),
            PathBuf::from("/tmp/x/a.txt"),
            PathBuf::from("/tmp/x/b.txt"),
        ];
        assert_eq!(namenszeilen(&drei), "c.txt\na.txt\nb.txt");
        assert_eq!(namenszeilen(&drei).matches('\n').count(), 2);

        let ordner = [PathBuf::from("/tmp/x/Unterordner/")];
        assert_eq!(namenszeilen(&ordner), "Unterordner");
        assert!(!namenszeilen(&ordner).contains(std::path::MAIN_SEPARATOR));
    }

    /// Die Meldung nach `cmd+c` nennt einen Namen und sonst die Zahl (C1.8, A6).
    #[test]
    fn die_ablagemeldung_nach_kopieren_nennt_einen_namen_und_sonst_die_zahl() {
        let einer = [PathBuf::from("/tmp/x/Übergabe.txt")];
        assert_eq!(
            ablagemeldung(Dateiablage::Kopieren, &einer),
            "kopiert: Übergabe.txt"
        );

        let drei = [
            PathBuf::from("/tmp/x/a.txt"),
            PathBuf::from("/tmp/x/b.txt"),
            PathBuf::from("/tmp/x/Ordner/"),
        ];
        assert_eq!(
            ablagemeldung(Dateiablage::Kopieren, &drei),
            "3 Einträge kopiert"
        );
    }

    /// Die Meldung nach `cmd+x` traegt den Zusatz, dass das Ziel verschiebt
    /// (C3.2, A6).
    #[test]
    fn die_ablagemeldung_nach_ausschneiden_sagt_dass_das_ziel_verschiebt() {
        let einer = [PathBuf::from("/tmp/x/Übergabe.txt")];
        assert_eq!(
            ablagemeldung(Dateiablage::Ausschneiden, &einer),
            "kopiert: Übergabe.txt – verschieben tut das Ziel (Finder: opt+cmd+v)"
        );

        let drei = [
            PathBuf::from("/tmp/x/a.txt"),
            PathBuf::from("/tmp/x/b.txt"),
            PathBuf::from("/tmp/x/Ordner/"),
        ];
        assert_eq!(
            ablagemeldung(Dateiablage::Ausschneiden, &drei),
            "3 Einträge kopiert – verschieben tut das Ziel (Finder: opt+cmd+v)"
        );
    }

    /// Die zwei Befehle unterscheiden sich allein im Zusatz (C3.1, Texthaelfte).
    ///
    /// Ausschneiden ist ein Kopieren mit einem Satz (A4): die Meldung nach
    /// `cmd+x` beginnt mit der ganzen Meldung nach `cmd+c`, und was danach
    /// kommt, ist der eine Zusatz.
    #[test]
    fn die_meldung_nach_ausschneiden_beginnt_mit_der_nach_kopieren() {
        let zusatz = " – verschieben tut das Ziel (Finder: opt+cmd+v)";
        let mengen: [&[PathBuf]; 2] = [
            &[PathBuf::from("/tmp/x/a.txt")],
            &[PathBuf::from("/tmp/x/a.txt"), PathBuf::from("/tmp/x/b.txt")],
        ];
        for pfade in mengen {
            let kopieren = ablagemeldung(Dateiablage::Kopieren, pfade);
            let ausschneiden = ablagemeldung(Dateiablage::Ausschneiden, pfade);
            assert!(ausschneiden.starts_with(&kopieren), "{ausschneiden}");
            assert_eq!(&ausschneiden[kopieren.len()..], zusatz);
            assert!(!kopieren.contains("verschieben"), "{kopieren}");
        }
    }

    /// Der Satz der abweisenden Ablage nennt die Eintraege (A6, A12).
    #[test]
    fn der_satz_der_abgewiesenen_verweise_nennt_die_eintraege() {
        assert_eq!(
            verweise_abgewiesen(),
            "die Zwischenablage hat die Einträge nicht angenommen"
        );
        assert_ne!(verweise_abgewiesen(), ablage_weist_ab());
    }

    // ------------------------------------------------------------------
    // Das Einfuegen in den Filter (Runde 21)
    // ------------------------------------------------------------------

    /// C2.6: die leere Ablage (A5).
    #[test]
    fn der_satz_ohne_text_nennt_die_zwischenablage() {
        assert_eq!(
            einfuegen_abgewiesen(Einfuegehindernis::KeinText),
            "nichts einzufügen: die Zwischenablage trägt keinen Text"
        );
    }

    /// C2.4: der mehrzeilige Text (A5).
    #[test]
    fn der_satz_bei_mehreren_zeilen_nennt_die_zeilen() {
        assert_eq!(
            einfuegen_abgewiesen(Einfuegehindernis::Mehrzeilig),
            "nicht eingefügt: der Text hat mehrere Zeilen"
        );
    }

    /// C2.5: mehrere Dateiverweise, die Zahl in der Schreibweise von
    /// [`zahl`] (A5, C2.9).
    #[test]
    fn der_satz_bei_mehreren_verweisen_traegt_die_zahl_mit_tausenderpunkt() {
        assert_eq!(
            einfuegen_abgewiesen(Einfuegehindernis::MehrereVerweise(3)),
            "nicht eingefügt: die Zwischenablage trägt 3 Dateiverweise"
        );
        assert_eq!(
            einfuegen_abgewiesen(Einfuegehindernis::MehrereVerweise(1234)),
            "nicht eingefügt: die Zwischenablage trägt 1.234 Dateiverweise"
        );
    }

    /// C2.7: nach der Reinigung bleibt kein Zeichen (A5).
    #[test]
    fn der_satz_ohne_tragbares_zeichen_nennt_den_namen() {
        assert_eq!(
            einfuegen_abgewiesen(Einfuegehindernis::NichtsTragbar),
            "nichts einzufügen: der Text trägt kein Zeichen, das ein Name tragen kann"
        );
    }

    // ------------------------------------------------------------------
    // Was ein Vorgang erzeugt (Runde 17)
    // ------------------------------------------------------------------

    /// Die Tafel ueber alle Werte von [`Art`], von Hand geschrieben.
    ///
    /// **Sie ist die zweite Haelfte der Vollstaendigkeit.** Der Uebersetzer
    /// erzwingt, dass [`erzeugt_genau_ein_ziel`] jeden Wert beantwortet, aber
    /// nicht, dass eine Probe jeden nennt; ein weiterer Wert liefe sonst
    /// ungeprueft mit.
    ///
    /// Bis zum Duplizieren hiess die Probe
    /// `genau_ein_ziel_erzeugt_allein_das_packen`; seither erzeugt auch das
    /// Duplizieren genau ein Ziel, und das Entpacken eines einzelnen Archivs
    /// tat es schon vorher (die Probe darunter).
    #[test]
    fn genau_ein_ziel_erzeugen_das_packen_und_das_duplizieren() {
        let ziel = PathBuf::from("/tmp/x");
        let tafel: [(Art, bool); 7] = [
            (Art::Kopieren { ziel: ziel.clone() }, false),
            (Art::Verschieben { ziel: ziel.clone() }, false),
            (Art::InDenPapierkorb, false),
            (
                Art::UmbenennenImStapel {
                    neue_namen: vec!["a".to_owned()],
                },
                false,
            ),
            (Art::Zippen { ziel: ziel.clone() }, true),
            (
                Art::Entpacken {
                    ziele: vec![ziel.clone(), ziel.clone()],
                },
                false,
            ),
            (
                Art::Duplizieren {
                    neuer_name: "a".to_owned(),
                },
                true,
            ),
        ];
        for (art, erwartet) in tafel {
            assert_eq!(
                erzeugt_genau_ein_ziel(&art),
                erwartet,
                "{art:?} wird falsch eingeordnet"
            );
        }
    }

    /// Ein Vorgang ueber **ein** Archiv erzeugt genau ein Ziel, einer ueber
    /// zwei nicht.
    ///
    /// **Der Fall, um dessentwillen das Entpacken an einer Zahl haengt und
    /// nicht am Wert.** Seit der Nutzerentscheidung vom 260824-2120 kann ein
    /// Vorgang mehrere Archive tragen; dann wird der Zielordner-Konflikt je
    /// Archiv gefragt, und das Ankreuzfeld „fuer alle weiteren" traegt wieder
    /// seinen Gegenstand. Bei genau einem traegt es ihn nicht.
    #[test]
    fn ein_einzelnes_archiv_entpackt_in_genau_ein_ziel() {
        let eines = Art::Entpacken {
            ziele: vec![PathBuf::from("/tmp/x/eins")],
        };
        assert!(erzeugt_genau_ein_ziel(&eines));

        let zwei = Art::Entpacken {
            ziele: vec![PathBuf::from("/tmp/x/eins"), PathBuf::from("/tmp/x/zwei")],
        };
        assert!(!erzeugt_genau_ein_ziel(&zwei));
    }

    /// Die Tafel ueber alle Werte von [`Art`], von Hand geschrieben.
    ///
    /// **Dieselbe zweite Haelfte wie eine Tafel weiter oben**, fuer die zweite
    /// Rechnung: der Uebersetzer erzwingt, dass [`ersetzungsweg`] jeden Wert
    /// beantwortet, aber nicht, dass eine Probe jeden nennt. Ein weiterer Wert
    /// haelt den Bau an; ein vorhandener, der spaeter den Weg wechselt, faellt
    /// hier auf.
    ///
    /// Die Zeilen fuer `InDenPapierkorb`, `UmbenennenImStapel` und
    /// `Duplizieren` halten den Wert der Arten fest, die nie nach dem Ersetzen
    /// fragen. Sie stehen hier, damit ein spaeterer Zweig, der ersetzt, fuer
    /// eine von ihnen nicht stillschweigend die Beschriftung des anderen
    /// Falles bekommt.
    #[test]
    fn der_ersetzungsweg_folgt_der_stelle_die_wegraeumt() {
        let ziel = PathBuf::from("/tmp/x");
        let tafel: [(Art, Ersetzungsweg); 7] = [
            (
                Art::Kopieren { ziel: ziel.clone() },
                Ersetzungsweg::Endgueltig,
            ),
            (
                Art::Verschieben { ziel: ziel.clone() },
                Ersetzungsweg::Endgueltig,
            ),
            (Art::InDenPapierkorb, Ersetzungsweg::Endgueltig),
            (
                Art::UmbenennenImStapel {
                    neue_namen: vec!["a".to_owned()],
                },
                Ersetzungsweg::Endgueltig,
            ),
            (
                Art::Zippen { ziel: ziel.clone() },
                Ersetzungsweg::Papierkorb,
            ),
            (
                Art::Entpacken {
                    ziele: vec![ziel.clone()],
                },
                Ersetzungsweg::Papierkorb,
            ),
            (
                Art::Duplizieren {
                    neuer_name: "a".to_owned(),
                },
                Ersetzungsweg::Endgueltig,
            ),
        ];
        for (art, erwartet) in tafel {
            assert_eq!(
                ersetzungsweg(&art),
                erwartet,
                "{art:?} wird falsch eingeordnet"
            );
        }
    }

    /// Die Vorgabe fasst die zwei Rechnungen zusammen und rechnet nicht neu.
    ///
    /// Die eine Zusage, die [`konfliktgestalt`] traegt: sie ist die Summe von
    /// [`erzeugt_genau_ein_ziel`] und [`ersetzungsweg`] und nichts daneben. Ein
    /// dritter Wert im Rumpf, der beide Quellen umgeht, faellt hier auf.
    #[test]
    fn die_vorgabe_ist_die_summe_der_zwei_rechnungen() {
        let ziel = PathBuf::from("/tmp/x");
        let arten = [
            Art::Kopieren { ziel: ziel.clone() },
            Art::Verschieben { ziel: ziel.clone() },
            Art::InDenPapierkorb,
            Art::UmbenennenImStapel {
                neue_namen: vec!["a".to_owned()],
            },
            Art::Zippen { ziel: ziel.clone() },
            Art::Entpacken {
                ziele: vec![ziel.clone()],
            },
            Art::Duplizieren {
                neuer_name: "a".to_owned(),
            },
        ];
        for art in arten {
            let gestalt = konfliktgestalt(&art);
            assert_eq!(
                gestalt.genau_ein_ziel,
                erzeugt_genau_ein_ziel(&art),
                "{art:?}: die Vorgabe weicht in der Gestalt ab"
            );
            assert_eq!(
                gestalt.ersetzung,
                ersetzungsweg(&art),
                "{art:?}: die Vorgabe weicht im Weg ab"
            );
        }
    }

    /// Der Satz des Teilens nennt seine Folge und **keine** Ursache.
    ///
    /// Er steht neben den beiden darueber und geht bewusst nicht durch
    /// [`nichts_betroffen`]: das Teilen wirkt aus jedem Fokus und findet auf
    /// drei Weisen nichts, und ein Satz ueber Markierung und Auswahl waere in
    /// zweien davon falsch. In der Leiste hat der Nutzer ein Lesezeichen
    /// ausgewaehlt vor sich und laese, es sei nichts ausgewaehlt.
    ///
    /// Einzeilig wie jede Antwort der Statuszeile.
    #[test]
    fn der_satz_des_teilens_nennt_die_folge_und_keine_ursache() {
        let teilen = nichts_zu_teilen();
        assert!(teilen.to_lowercase().contains("teilen"), "{teilen}");
        assert!(!teilen.contains("markiert"), "{teilen}");
        assert!(!teilen.contains("ausgewählt"), "{teilen}");
        assert!(
            !teilen.contains('\n'),
            "die Statuszeile ist einzeilig: {teilen}"
        );
    }

    // ------------------------------------------------------------------
    // Die Belegungsdatei in der Vorschau (Nutzerauftrag vom 260901)
    // ------------------------------------------------------------------

    /// Der Hinweis nennt **beide** Schreiber und beide Folgen.
    ///
    /// Die ganze Zusage des Auftrags steht in diesem einen Satz: wer die Datei
    /// von Hand aendert, sieht die Wirkung erst beim naechsten Start, und wer
    /// danach in der Belegungsansicht etwas zuweist, verliert sie. Faellt eine
    /// der beiden Haelften weg, bleibt eine halbe Warnung stehen, die den
    /// Nutzer in genau den Verlust laufen laesst, vor dem sie warnen soll.
    ///
    /// **Die Taste steht mit im Satz.** Der Nutzer soll die zweite Schreibstelle
    /// finden, ohne den Namen „Belegungsansicht" erst in einem Menue suchen zu
    /// muessen.
    #[test]
    fn der_hinweis_nennt_beide_schreiber_der_belegungsdatei() {
        let satz = belegungsdatei_hat_zwei_schreiber();
        assert!(satz.contains("keymap.toml"), "{satz}");
        assert!(satz.contains("Hand"), "{satz}");
        assert!(satz.contains("Start"), "{satz}");
        assert!(satz.contains("Belegungsansicht"), "{satz}");
        assert!(satz.contains("F1"), "{satz}");
        assert!(
            !satz.contains('\n'),
            "die Statuszeile ist einzeilig: {satz}"
        );
    }

    /// Die drei Saetze nennen die Datei bei ihrem Namen aus der Ablage.
    ///
    /// Der Name steht in keinem der drei als Zeichenkette, sondern kommt aus
    /// [`Datei::Belegung`]; diese Probe ist die Gegenprobe dazu. Wer die Datei
    /// dort umbenennt, bekommt hier keine Zeile zu aendern — und ein Satz, der
    /// den alten Namen weiterschriebe, faellt auf.
    #[test]
    fn die_drei_saetze_nennen_die_datei_aus_der_ablage() {
        let name = Datei::Belegung.dateiname();
        for satz in [
            belegungsdatei_hat_zwei_schreiber(),
            keine_belegungsdatei(),
            belegungsdatei_ohne_ablageordner(),
        ] {
            assert!(satz.contains(name), "{satz}");
            assert!(
                !satz.contains('\n'),
                "die Statuszeile ist einzeilig: {satz}"
            );
        }
    }

    /// Die zwei Saetze ohne Datei sagen Verschiedenes und nennen die
    /// Auslieferungsbelegung nicht.
    ///
    /// Sie beantworten zwei Lagen, die der Nutzer verschieden beheben muss: die
    /// fehlende Datei entsteht mit der ersten gesicherten Umbelegung, der
    /// fehlende Ablageordner tut es nicht. Ein gemeinsamer Satz schickte die
    /// zweite Haelfte in eine Belegungsansicht, deren Sicherung ebenfalls
    /// scheitert.
    ///
    /// **Keiner der beiden verweist auf `default-keymap.toml`.** Sie ist zur
    /// Bauzeit einkompiliert und liegt im ausgelieferten Buendel nicht als
    /// Datei; ein Verweis darauf schickte den Nutzer an einen leeren Ort.
    #[test]
    fn die_zwei_saetze_ohne_datei_sagen_verschiedenes() {
        let fehlt = keine_belegungsdatei();
        let ohne_ordner = belegungsdatei_ohne_ablageordner();
        assert_ne!(fehlt, ohne_ordner);
        assert!(fehlt.contains("F1"), "{fehlt}");
        assert!(ohne_ordner.contains("Ablageordner"), "{ohne_ordner}");
        assert!(!ohne_ordner.contains("F1"), "{ohne_ordner}");
        for satz in [&fehlt, &ohne_ordner] {
            assert!(!satz.contains("default-keymap"), "{satz}");
        }
    }

    // ------------------------------------------------------------------
    // Die Uebergabe an das Standardprogramm (C3 der Runde 4)
    // ------------------------------------------------------------------

    /// Die vier Faelle der Meldung aus C3.
    ///
    /// Einer angenommen nennt seinen Namen, mehrere ihre Zahl; einer abgewiesen
    /// nennt seinen Namen, ein abgewiesener Teil nennt seine Zahl und die
    /// Gesamtzahl.
    #[test]
    fn die_oeffnungsmeldung_nennt_einen_namen_und_sonst_die_zahl() {
        let einer = [PathBuf::from("/tmp/x/Bericht.pdf")];
        let zwei = [
            PathBuf::from("/tmp/x/Bericht.pdf"),
            PathBuf::from("/tmp/x/Notiz.txt"),
        ];
        let keiner: [PathBuf; 0] = [];

        assert_eq!(
            oeffnungsmeldung(&einer, &keiner),
            "an das System übergeben: Bericht.pdf"
        );
        assert_eq!(
            oeffnungsmeldung(&zwei, &keiner),
            "2 Einträge an das System übergeben"
        );
        assert_eq!(
            oeffnungsmeldung(&keiner, &einer),
            "das System hat Bericht.pdf nicht angenommen"
        );
        assert_eq!(
            oeffnungsmeldung(&einer, &zwei),
            "an das System übergeben: Bericht.pdf; \
             das System hat 2 von 3 Einträgen nicht angenommen"
        );
    }

    /// Die Meldung behauptet nicht, ein Programm habe den Eintrag geoeffnet.
    ///
    /// Das ist die Zusage aus dem Kopf des Umsetzungsplans und aus
    /// [`crate::appkit::standardprogramm`]: `openURL:` meldet die Annahme und
    /// nicht den Start. Die Probe haelt den Wortlaut daran fest, damit ein
    /// spaeteres Umformulieren nicht unbemerkt mehr zusagt, als KRK weiss.
    #[test]
    fn die_oeffnungsmeldung_behauptet_kein_geoeffnet() {
        let einer = [PathBuf::from("/tmp/x/Bericht.pdf")];
        let drei = [
            PathBuf::from("/tmp/x/a.txt"),
            PathBuf::from("/tmp/x/b.txt"),
            PathBuf::from("/tmp/x/c.txt"),
        ];
        let keiner: [PathBuf; 0] = [];

        for meldung in [
            oeffnungsmeldung(&einer, &keiner),
            oeffnungsmeldung(&drei, &keiner),
            oeffnungsmeldung(&keiner, &einer),
            oeffnungsmeldung(&einer, &drei),
        ] {
            // "öffn" faengt "öffnet" und "geöffnet" zugleich, und die
            // Kleinschreibung des Vergleichs faengt daneben ein "Öffnet ..."
            // am Satzanfang: `str::contains` vergleicht buchstabengenau, und
            // "Ö" ist ein anderes Zeichen als "ö".
            let klein = meldung.to_lowercase();
            assert!(!klein.contains("öffn"), "{meldung}");
            assert!(!klein.contains("gestartet"), "{meldung}");
            assert!(meldung.contains("System"), "{meldung}");
        }
    }

    /// Ein Pfad ohne letzten Bestandteil steht mit seinem Pfad in der Meldung.
    ///
    /// Das Wurzelverzeichnis ist der Fall, den es wirklich gibt: er entsteht,
    /// wenn die Auswahl auf `/` steht.
    #[test]
    fn ein_eintrag_ohne_namen_erscheint_mit_seinem_pfad() {
        let wurzel = [PathBuf::from("/")];
        let keiner: [PathBuf; 0] = [];
        assert_eq!(
            oeffnungsmeldung(&wurzel, &keiner),
            "an das System übergeben: /"
        );
    }

    /// Zwei leere Mengen ergeben den Satz der leeren Menge und keinen Unsinn.
    ///
    /// Der Aufrufer faengt den Fall vorher ab; die Probe haelt fest, dass die
    /// Funktion ihn trotzdem beantwortet, statt eine Meldung ohne Gegenstand zu
    /// bauen.
    #[test]
    fn zwei_leere_mengen_ergeben_den_satz_der_leeren_menge() {
        let keiner: [PathBuf; 0] = [];
        assert_eq!(oeffnungsmeldung(&keiner, &keiner), nichts_zu_oeffnen());
    }
}

/// Die Probenhaelfte von C1.7 der Runde 10: die Rangfolge des Abbruchbefehls.
///
/// **Wozu ein eigenes Modul.** Der Gegenstand ist nicht eine reine Funktion
/// dieser Datei, sondern die Reihenfolge dreier Raenge in
/// `Anwendungsdelegierter::abbrechen`, und die steht in einer anderen. Die
/// Probe wohnt trotzdem hier, wie es der Befund vorgeschlagen hat
/// (`circles/260814-1551-tippen-filtert-dateiliste-flach-und-tief/issues/260815-0020_*_c1-7-verlangt-eine-probe-fuer-die-reihenfolge-von-esc-und-b2-hat-keinen-ort-dafuer.md`):
/// neben `waehrend_blatt_erlaubt` und `abbruchzeile`, den zwei anderen reinen
/// Stuecken desselben Befehls. Eine sechste Datei unter `kommandos/` entsteht
/// nicht.
///
/// **Warum am Quelltext und nicht am Verhalten.** Die Rangfolge haengt an drei
/// Ivars des Anwendungsdelegierten und ist ohne laufendes AppKit nicht zu
/// stellen; `krk-ui` hat kein Bibliotheksziel, eine Probe daneben muesste einen
/// Anwendungsdelegierten bauen. Der Befund nennt als Ausweg eine reine
/// Funktion samt Tafel ueber acht Faelle und haelt dagegen, dass sie einen
/// siebten Typ der Runde erzwaenge und jeden Zweig den Wert zweimal holen
/// liesse — eine Entwurfsfrage, die dem Planner gehoert. Diese Probe geht den
/// dritten Weg: sie misst die **Reihenfolge**, und genau die sagt C1.7 zu.
/// Was sie nicht misst, ist, ob jeder Rang das Richtige tut; dafuer steht die
/// Buendelhaelfte in G2.
#[cfg(test)]
mod abbruchrangfolge {
    use crate::quellbaum::quelldateien;

    /// Der Rumpf von `Anwendungsdelegierter::abbrechen`.
    fn rumpf_von_abbrechen() -> String {
        let (_, anwendung) = quelldateien()
            .into_iter()
            .find(|(datei, _)| datei == "krk-ui/src/appkit/anwendung.rs")
            .expect("krk-ui/src/appkit/anwendung.rs steht im Quellbaum");
        let (_, ab_hier) = anwendung
            .split_once("    fn abbrechen(&self) -> bool {")
            .expect("abbrechen steht in anwendung.rs");
        let (rumpf, _) = ab_hier
            .split_once("\n    }\n")
            .expect("der Rumpf von abbrechen endet an einer schliessenden Klammer");
        rumpf.to_owned()
    }

    /// Die vier Raenge stehen in der zugesagten Reihenfolge: Blatt, Zelle der
    /// Eintragstabelle, Vorgang, Filtertext.
    ///
    /// Der Rang der Zelle kam mit Schritt 3.2b der krkhome-Arbeit dazu und
    /// steht unmittelbar nach dem Blatt; vor dem Filtertext muss er stehen,
    /// sonst leerte `esc` in einer Zelle den Filter und liesse die Zelle offen.
    ///
    /// Gesucht wird je Rang das Stueck, an dem er seinen Gegenstand holt, und
    /// verglichen werden die Fundstellen. Ein vertauschter Rang verschiebt die
    /// Reihenfolge und laesst die Probe rot werden; ein Rang, der ganz
    /// verschwindet, laesst sie an seiner eigenen Zusicherung scheitern.
    #[test]
    fn die_vier_raenge_stehen_in_der_zugesagten_reihenfolge() {
        let rumpf = rumpf_von_abbrechen();
        let stelle = |nadel: &str| {
            rumpf
                .find(nadel)
                .unwrap_or_else(|| panic!("{nadel} steht nicht mehr im Rumpf von abbrechen"))
        };

        let blatt = stelle("offenes_blatt");
        let zelle = stelle("zelle_abbrechen()");
        let vorgang = stelle("ivars().vorgang");
        let filter = stelle("filter_leeren()");

        assert!(
            blatt < zelle,
            "das offene Blatt steht nicht mehr vor der Zelle der Eintragstabelle"
        );
        assert!(
            zelle < vorgang,
            "die Zelle der Eintragstabelle steht nicht mehr vor der laufenden Operation"
        );
        assert!(
            vorgang < filter,
            "die laufende Operation steht nicht mehr vor dem Filtertext"
        );
    }

    /// Die drei vorderen Raenge springen frueh zurueck, und der letzte ist der
    /// letzte Ausdruck.
    ///
    /// Ohne den fruehen Ruecksprung waere die Reihenfolge keine: ein Blatt, eine
    /// Zelle und ein laufender Vorgang wuerden alle abgebrochen, und der
    /// Filtertext dazu. Gezaehlt werden deshalb die drei `return true;` vor dem
    /// letzten Rang; bis Schritt 3.2b der krkhome-Arbeit waren es zwei.
    ///
    /// **Ein fuenfter Rang haelt die Probe an** (C3.5): das Anhalten des
    /// Durchlaufs bekommt keinen eigenen, weil das Loeschen des Filtertexts
    /// ihn beendet.
    #[test]
    fn die_drei_vorderen_raenge_springen_frueh_zurueck() {
        let rumpf = rumpf_von_abbrechen();
        let filter = rumpf
            .find("filter_leeren()")
            .expect("der letzte Rang steht nicht mehr im Rumpf von abbrechen");

        let ruecksprunge = rumpf[..filter].matches("return true;").count();
        assert_eq!(
            ruecksprunge, 3,
            "vor dem letzten Rang stehen {ruecksprunge} fruehe Ruecksprunge und nicht drei"
        );
        assert_eq!(
            rumpf.matches("filter_leeren()").count(),
            1,
            "der letzte Rang steht nicht genau einmal da"
        );
    }
}
