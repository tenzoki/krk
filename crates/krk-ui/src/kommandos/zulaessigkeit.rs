//! Die eine Zulaessigkeitsfrage: darf dieser Befehl hier gerade wirken (C2)?
//!
//! **Keine Zeile AppKit.** Wie im ganzen Verzeichnis [`crate::kommandos`] steht
//! hier keine `use objc2`-Zeile. Die vier Eingaben liest der
//! Anwendungsdelegierte und stellt sie als [`Lage`] zusammen; die Regel selbst
//! steht hier und ist ohne Fenster pruefbar.
//!
//! ```text
//!  zulaessig(Kommando) ──> Anspruch::Kommando ─┐
//!  dateiablage_zulaessig() ─> Anspruch::Dateiablage ┤ (copy:, cut:, filterEinfuegen:)
//!                                               ├─> Wirkungsbereich ─┐
//!                                               └─> Ausnahmeliste ───┤
//!                                                                    ├──> gestattet()
//!  Lage ─────┬─> blatt_steht ────────────────────────────────────────┤
//!            ├─> Ersthelferbefund ──────────────────────────────────┤
//!            ├─> Fokus ──────────────────────────────────────────────┤
//!            └─> Schluesselfenster ──────────────────────────────────┘
//! ```
//!
//! # Eine Frage, zwei Frager
//!
//! Der Ereignisabgriff fragt ueber `Anwendungsdelegierter::kommando_ausfuehren`,
//! ob er den Tastendruck schlucken darf; das Hauptmenue fragt ueber
//! `validateMenuItem:`, ob es seinen Eintrag freigeben darf. Beide fragen
//! **dieselbe** Funktion auf **derselben** [`Lage`], und ihre Antworten koennen
//! deshalb nicht auseinanderlaufen. Genau das ist der Grund, aus dem die Regel
//! eine Funktion ist und nicht zwei Abfragen an zwei Stellen: ein freigegebener
//! Menueeintrag zu einem abgewiesenen Tastendruck fuehrte den Befehl aus, den
//! der Abgriff eben verweigert hat.
//!
//! # Ein Rumpf, zwei Eingaenge (Runde 22)
//!
//! Seit der Runde 22 hat die Regel **einen** Rumpf, [`gestattet`], und zwei
//! benannte Eingaenge davor. [`zulaessig`] nimmt ein [`Kommando`] und ist der
//! Eingang der zwei Frager oben; [`dateiablage_zulaessig`] nimmt allein die
//! [`Lage`] und ist der Eingang fuer die Dateiablage, also fuer die drei
//! Selektoren, die der Delegierte am Dateifenster beantwortet: `copy:` und
//! `cut:` aus dem Menue „Bearbeiten" seit der Runde 22 und, seit dem 260907,
//! `filterEinfuegen:` aus dem Menue „Dateiliste". Keiner der drei ist ein
//! Kommando, und keiner bekommt eines
//! (Constraint 3 der Runde 22, Constraint 3 und 5 der Runde 21). Was der
//! Rumpf vom Befehl wissen will, sind
//! drei Antworten, und die gibt [`Anspruch`] fuer beide Eingaenge vollstaendig
//! und ohne Auffangzweig: den Wirkungsbereich, ob der Befehl waehrend eines
//! Blattes erlaubt ist, ob er immer erreichbar ist. Die Dateiablage antwortet
//! `Dateifenster`, nein, nein (A11 der Runde 22), und die Ausnahmeliste
//! waechst nicht.
//!
//! **Das Einfuegen in den Filtertext nimmt seit der Runde 21 denselben
//! Eingang und bekommt keinen dritten Wert von [`Anspruch`].** Es stellt
//! byteweise denselben Anspruch wie das Kopieren und das Ausschneiden:
//! `Wirkungsbereich::Dateifenster`, nicht waehrend eines Blattes, nicht immer
//! erreichbar (A9 der Runde 21). Ein Wert `Anspruch::Einfuegen` mit denselben
//! drei Antworten waere eine zweite Kopie der drei Antworten, die sich allein
//! im Namen unterschiede; darum liest sich `Dateiablage` seit der Runde 21 als
//! „der Ablage-Einhaengepunkt des Dateifensters" und nicht mehr als „die zwei
//! Selektoren, die Verweise ablegen". Ob der Name umbenannt gehoert, ist eine
//! offene Frage des Plans der Runde 21 und keine dieser Datei.
//!
//! **Welcher Selektor das Einfuegen traegt, hat der 260907 gewechselt, und der
//! Anspruch hat es nicht gemerkt.** Von der Runde 21 bis dahin war es `paste:`
//! und damit `cmd+v`; seither ist es `filterEinfuegen:` auf `cmd+f`, ein
//! Selektor, den KRK selbst fuehrt, waehrend `cmd+v` im Dateifenster
//! schweigt, bis eine spaetere Runde die Dateizwischenablage baut. Diese Datei
//! aendert das nicht: sie fragt nach dem Anspruch und nicht nach dem Namen des
//! Selektors.
//!
//! **Der zweite Eingang hat seine zwei eigenen Frager, und es sind dieselben
//! zwei Stellen**: `validateMenuItem:` fuer die Ausgrauung von „Kopieren",
//! „Ausschneiden" und „In den Filter einfuegen", und
//! `Anwendungsdelegierter::bearbeiten_am_dateifenster` fuer die Antwort auf
//! den Selektor, seit der Runde 21 der eine Vorspann, durch den alle drei
//! Selektoren gehen (bis dahin hiess er `dateiablage_ausfuehren` und bediente
//! zwei). Beide fragen [`dateiablage_zulaessig`] auf derselben [`Lage`]; die
//! Zaehlprobe `die_zwei_frager_der_dateiablage_rufen_dieselbe_regel` haelt
//! die Zahl, wie `beide_frager_rufen_die_eine_regel` sie fuer den
//! Kommando-Eingang haelt. Dass die Zahl mit dem dritten Selektor nicht
//! gewachsen ist, ist der Zweck des einen Vorspanns.
//! Ein generisches `zulaessig(impl Into<Anspruch>, Lage)` waere die andere Form
//! gewesen; sie haette den Kommando-Frager auf drei gehoben und die Tafel ueber
//! alle Faelle an einen Trait gebunden. Zwei benannte Huellen um einen
//! privaten Rumpf lassen beides, wie es ist.
//!
//! # Die vier Bestandteile
//!
//! 1. **Es steht kein Blatt**, oder der Befehl ist waehrend eines Blattes
//!    erlaubt. Die zweite Haelfte beantwortet
//!    [`operationen::waehrend_blatt_erlaubt`]
//!    und keine zweite Fassung daneben.
//! 2. **Der Ersthelfer des Schluesselfensters gehoert nicht AppKit.** Dieselbe
//!    Frage, die der Fokusvorbehalt bis zum 260813 im Ereignisabgriff selbst
//!    gestellt hat; sie ist hierher gewandert und steht nicht mehr daneben.
//! 3. **[`fokus::wirkt`] sagt ja** zum Wirkungsbereich des
//!    Befehls und zum Fokus des Augenblicks, **und die Form des Editors
//!    passt** (Schritt 3.3 der krkhome-Arbeit). Die zweite Haelfte fragt
//!    allein fuer die drei Wirkungsbereiche, die eine Form verlangen —
//!    `Editortext`, `Eintraege` und `Aufgaben` —, ob der Editor gerade Text
//!    oder eine Eintragstabelle zeigt; jeder andere Bereich sagt dazu ja. Sie
//!    steht bei (3) und nicht als fuenfter Bestandteil, weil sie wie der
//!    Fokus nach dem Wirkungsbereich fragt und nicht nach der Lage; die
//!    Ausnahmeliste hebt sie deshalb ebenso wenig auf. Aus demselben Grund
//!    stehen hier die Datei, die der Editor haelt ([`datei_passt`]), seit
//!    der Bildfolge, ob die Vorschau eine Bildfolge zeigt ([`folge_passt`]),
//!    und seit den sftp-Ordnern, ob der Befehl einen lokalen Ort braucht und
//!    der aktive Tab einen fernen zeigt ([`ort_passt`]), seit den Archiven
//!    auch, ob er einen beschreibbaren braucht und der Tab ein Archiv zeigt,
//!    das allein lesbar ist. Die letzte fragt
//!    nicht den Wirkungsbereich, sondern den Ortsbedarf des Befehls; sie
//!    steht trotzdem hier, weil sie wie die anderen nach dem **Befehl** fragt
//!    und die Ausnahmeliste sie deshalb nicht aufhebt.
//! 4. **Das Schluesselfenster gehoert KRK.** Es ist das Hauptfenster oder ein
//!    Blatt, das daran haengt; steht ein fremdes Fenster vorn, wirkt kein
//!    Befehl.
//!
//! **Der vierte Bestandteil ist der juengste, und er schliesst die Luecke, die
//! der Ueber-Dialog aufreisst.** Ein freistehendes Panel ist kein Blatt, also
//! sagt (1) nichts dazu, und welchen Ersthelfer AppKit darin einsetzt, ist
//! nicht zugesagt, also traegt (2) den Fall nicht. Bestandteil (3) weist vor
//! einem fremden Fenster schon heute jeden Befehl ab, dessen Wirkungsbereich
//! ein Bereich ist, denn `Anwendungsdelegierter::fokus` antwortet dann
//! `Anderswo`; durch kommt genau, was `Wirkungsbereich::Ueberall` traegt, und
//! das ist der Rest, den (4) aufhaelt. Entschieden hat das der Nutzer am
//! 260813-1055 mit Moeglichkeit 2 aus
//! `decisions/260813-1037_*_wirken-krks-tastenbefehle-weiter-waehrend-der-ueber-dialog-steht.md`.
//!
//! **Ein anhaengendes Blatt braucht dafuer keinen Sonderfall.** Es **ist** das
//! Schluesselfenster, also sagt (4) fuer ein stehendes Blatt ja, und ueber das
//! Blatt entscheidet allein (1) wie bisher. Der Abbruch aus dem Blatt heraus
//! bleibt damit erreichbar, ohne dass eine Ausnahme dafuer geschrieben waere.
//!
//! **(4) steht neben (1) und (2) und nicht ueber ihnen.** Alle drei fragen nach
//! der Lage, und die Ausnahmeliste hebt sie deshalb gemeinsam auf; nur (3)
//! fragt nach dem Wirkungsbereich und bleibt unberuehrt. Der naechste Abschnitt
//! fuehrt es aus.
//!
//! **Der zweite Bestandteil ist der, den man weglaesst, und er traegt den
//! gefaehrlichsten Fall.** Beim Umbenennen direkt in der Dateiliste haelt der
//! Feldeditor eines `NSTextField` den Ersthelferrang. Es steht dabei **kein**
//! Blatt, und `Anwendungsdelegierter::fokus` antwortet fuer diesen Feldeditor
//! `Dateifenster`, weil er eine Unteransicht des Dateifensters ist. Die beiden
//! anderen Bestandteile sagen also beide freundlich ja, und ohne den zweiten
//! waere jeder Befehl des Dateifensters freigegeben — `up`, `down`, `return`,
//! `space` und `tab` liegen in `resources/default-keymap.toml` ohne Zusatztaste.
//! Der Nutzer benennt um, drueckt `up`, und die Auswahl in der Liste springt.
//!
//! # Die Ausnahmeliste
//!
//! [`immer_erreichbar`] hebt die Bestandteile (1), (2) und (4) auf, den
//! dritten **nicht**. In einem Satz: sie hebt jede Sperre auf, die nach der
//! **Lage** fragt, und keine, die nach dem **Wirkungsbereich** fragt.
//!
//! Sie ist aus „kein Verlust gegenueber heute" abgeleitet: `beenden`
//! und `fenster_schliessen` sind heute waehrend einer Umbenennung in der Liste
//! und waehrend eines stehenden Blattes allein ueber ihren Menueeintrag
//! erreichbar, weil der Abgriff den Tastendruck an AppKit weiterreicht und das
//! Hauptmenue ihn aufnimmt. Sobald jeder Eintrag des Menues seine Zulaessigkeit
//! von hier bezieht, naehme die Regel ohne Ausnahme genau diesen Weg weg.
//!
//! **`fenster_einblenden` steht aus derselben Randbedingung darauf, und an ihm
//! trifft (4) am haertesten.** Ein geschlossenes Fenster gibt den
//! Schluesselrang ab, KRK haelt genau eines, also meldet die Lage danach
//! dasselbe `schluesselfenster_gehoert_krk == false` wie vor einem fremden
//! Fenster. Cmd+N ist der eine Rueckweg aus dieser Lage; ohne den Eintrag
//! wiese (4) ihn ab und uebrig bliebe der Klick auf das Dock-Symbol
//! (`issues/260813-1258_*_fenster-einblenden-ist-nach-dem-schliessen-des-fensters-nicht-mehr-erreichbar.md`).
//!
//! **Dass sie auch (4) aufhebt, ist eine Wahl und keine Ableitung.** Der
//! Wortlaut des Entscheids sagt „wirkt kein Befehl", und unter dieser Fassung
//! wirken `beenden` und `fenster_schliessen` doch. Der Grund ist dieselbe
//! Randbedingung: vor dem Freigabewaehler der Runde 6 beendet Cmd+Q die
//! Anwendung heute, und die strenge Lesart naehme diesen Weg weg, ohne dass
//! ihn jemand genannt haette. Der Nutzer hat es am 260813 mit Moeglichkeit 1
//! aus
//! `decisions/260813-1110_*_hebt-die-ausnahmeliste-auch-die-neue-schluesselfensterfrage-auf.md`
//! so festgelegt.
//!
//! Dass sie den dritten Bestandteil nicht aufhebt, faellt heute nicht auf:
//! jeder Eintrag der Liste traegt `Wirkungsbereich::Ueberall`, und
//! [`fokus::wirkt`] sagt dafuer in jedem Fokus ja. Sobald
//! ein Eintrag der Liste einen Bereich braucht, faellt der Unterschied an, und
//! die Probe `die_ausnahmeliste_hebt_den_fokusvorbehalt_nicht_auf` haelt ihn
//! fest. Eine Ordnungszahl steht hier bewusst nicht: sie altert mit jedem
//! neuen Eintrag, die Regel darueber nicht.

use krk_core::ort::Ortsart;
use krk_core::tasten::{Kommando, Ortsbedarf, Wirkungsbereich};

use super::fokus::{self, Fokus};
use super::operationen;

/// Was die Oberflaeche im Augenblick der Frage ueber sich weiss.
///
/// Die Eingaben der Zulaessigkeitsfrage an **einer** Stelle, damit die
/// Frage rein bleibt und die Tafel ueber alle Faelle sie ohne Fenster stellen
/// kann. Erhoben werden sie von `Anwendungsdelegierter::lage`, und zwar einmal
/// je Eingabe: der Kommandozweig gibt die `Lage` an [`zulaessig`], der
/// Zeichenzweig liest drei davon heraus. Zwei Erhebungen
/// desselben Augenblicks koennten auseinanderlaufen, eine kann es nicht.
///
/// `Copy`, weil der Wert nur kleine Felder traegt und die Tafel ihn einmal je
/// Fall durchreicht. **Wie viele Faelle das sind, steht hier nicht**, sondern
/// rechnet `die_tafel_aus_allen_faellen_geht_auf` in dieser Datei aus dem
/// Produkt der drei Aufzaehlungen; die Zahl stand einmal auf 140, dann auf 280,
/// dann auf 320 und ist jedes Mal mit der naechsten Runde falsch geworden.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lage {
    /// Ob am Hauptfenster gerade ein Blatt haengt.
    pub blatt_steht: bool,
    /// Ob der Ersthelfer des Schluesselfensters seine AppKit-Bedeutung behaelt.
    ///
    /// Die eigenen Textflaechen von KRK sind die Ausnahme davon und melden
    /// hier `false`: die Textflaeche des eingebauten Editors, die Textanzeige
    /// der Vorschau, die laufende Zelle der Eintragstabelle und die Flaeche der
    /// Quicknote. Welche es sind, sagt der Rumpf von `ist_eigene_textflaeche`
    /// beim Anwendungsdelegierten, der die Naemlichkeitsfrage beantwortet. Die Flaeche eines Blattes gehoert ausdruecklich
    /// nicht dazu und meldet `true`, denn nur so bleibt `Abbrechen` dort
    /// unzulaessig und schliesst `Esc` das Blatt.
    pub ersthelfer_gehoert_appkit: bool,
    /// Ob das Schluesselfenster KRKs Hauptfenster oder ein daran haengendes
    /// Blatt ist.
    ///
    /// **Ein anhaengendes Blatt meldet hier `true`**, denn es ist selbst das
    /// Schluesselfenster; ueber das Blatt entscheidet allein
    /// [`blatt_steht`](Self::blatt_steht) zusammen mit
    /// [`operationen::waehrend_blatt_erlaubt`].
    /// Die beiden Felder sind unabhaengig: steht ein Blatt und oeffnet der
    /// Nutzer den Ueber-Dialog, ist `blatt_steht` wahr und dieses Feld `false`.
    ///
    /// `false` meldet jedes fremde Fenster, das freistehende Panel des
    /// Ueber-Dialogs so gut wie das Fenster einer anderen Anwendung, und
    /// ebenso ein KRK ohne Schluesselfenster, also im Hintergrund.
    pub schluesselfenster_gehoert_krk: bool,
    /// Wo der Eingabefokus steht.
    pub fokus: Fokus,
    /// Was der Editor gerade zeigt, aus `Editorbereich::form`.
    ///
    /// Erhoben wird es auch dann, wenn der Fokus nicht im Editor steht; die
    /// Regel fragt es nur fuer die Wirkungsbereiche, die ohnehin den Fokus im
    /// Editor verlangen, und dort ist die Form die des Editors vor dem Nutzer.
    pub editorform: Editorform,
    /// Ob sich die PIN der gehaltenen Datei aendern laesst: der Editor haelt
    /// `secrets.txt` entsperrt, und auf der Platte steht schon ein Kopf, also
    /// eine gesicherte PIN (Schritt 5.4b der krkhome-Arbeit).
    ///
    /// Erhoben von `Anwendungsdelegierter::lage` ueber
    /// `Editorbereich::pin_aenderbar`; gelesen seit Schritt 5.5 von
    /// [`datei_passt`] fuer den Wirkungsbereich des Befehls „PIN ändern",
    /// `Wirkungsbereich::Geheimnisse`. Eine leere `secrets.txt`
    /// meldet `false`: ihre PIN steht noch in keinem Kopf, und geaendert wird
    /// eine, mit der eine Datei auf der Platte liegt.
    pub pin_aenderbar: bool,
    /// Ob der Editor eine Eintragsdatei haelt (`tasks.txt` oder eine
    /// entsperrte `secrets.txt`, an jedem Ort, oder eine CSV- oder TSV-Datei),
    /// gleich in welcher Ansicht.
    ///
    /// Erhoben von `Anwendungsdelegierter::lage` ueber
    /// `Editorbereich::haelt_eintragsdatei`, das den Dateityp des Modells
    /// liest; der steht seit dem Laden fest und kostet keinen Systemaufruf.
    /// Gelesen allein von [`datei_passt`] fuer
    /// `Wirkungsbereich::Eintragsdatei`, den Bereich von „Eintrag
    /// hinzufügen“, das seit dem 261005 auch in der Rohansicht wirkt. Zeigt
    /// der Editor eine Eintragstabelle, ist das Feld wahr; die Umkehrung gilt
    /// nicht, und daran haengt die Rohansicht.
    pub eintragsdatei: bool,
    /// Ob der Editor eine `.csv` haelt, deren Trennzeichen eine Regel gewaehlt
    /// hat und sich wechseln laesst (E2 des Plans
    /// `261018-0822_*_plan-csv-und-tsv-als-tabelle-in-vorschau-und-editor.md`);
    /// eine `.tsv` und eine `.tab` melden `false`.
    ///
    /// Erhoben von `Anwendungsdelegierter::lage` ueber
    /// `Editorbereich::haelt_csv`, am Namen, den das Modell beim Laden gelesen
    /// hat, und ohne Systemaufruf; gelesen allein von [`datei_passt`] fuer
    /// `Wirkungsbereich::Csv`, den Bereich von „Trennzeichen wechseln“.
    pub csv: bool,
    /// Ob der Editor eine Protokolldatei haelt, also eine Datei unmittelbar
    /// in `minutes/` des geltenden Notizordners, gleich in welcher Ansicht
    /// (E2 des Plans
    /// `261111-2248-plan-protokolldatei-traegt-kopieren-singlestrip-format.md`).
    ///
    /// Erhoben von `Anwendungsdelegierter::lage` ueber
    /// `Editorbereich::haelt_protokolldatei`, das das Kennzeichen des Modells
    /// liest; das steht seit dem Laden fest und kostet keinen Systemaufruf.
    /// Gelesen allein von [`datei_passt`] fuer `Wirkungsbereich::Notiztext`,
    /// und dort ueber [`protokolltext`], das daneben die Form fragt: eine CSV
    /// in `minutes/` meldet hier `true` und traegt die drei Befehle trotzdem
    /// allein in der Rohansicht.
    pub protokolldatei: bool,
    /// Ob die Vorschau sichtbar ist und im aktiven Tab eine Bildfolge fuer
    /// genau den Pfad zeigt, den das aktive Dateifenster beschreibt, ohne
    /// wartenden neueren Auftrag
    /// (Spec `260929-1313_*_spec-vorschau-blaettert-fotos-nach-aufnahmedatum.md`).
    ///
    /// Erhoben von `Anwendungsdelegierter::bildfolge_steht` innerhalb von
    /// `Anwendungsdelegierter::lage`, ueber
    /// `Vorschaufenster::zeigt_bildfolge_von` und die Sichtbarkeit des Bereichs;
    /// gelesen allein von [`folge_passt`] fuer `Wirkungsbereich::Bildfolge`.
    /// Dieselbe Bauart wie [`Lage::editorform`]: der Kern sagt, dass die Frage
    /// zu stellen ist, und die Oberflaeche beantwortet sie.
    pub bildfolge: bool,
    /// Welche Art Ort der sichtbare Tab des aktiven Dateifensters zeigt:
    /// einen lokalen Ordner, einen auf einem Server oder einen in einem
    /// Archiv, beschreibbar oder nicht (Entscheidung 13 des Plans der
    /// sftp-Ordner, E14 des Plans der Archive).
    ///
    /// Erhoben von `Anwendungsdelegierter::lage` ueber
    /// `DateifensterQuelle::ortsart`, am Wert des Tabs und ohne Systemaufruf;
    /// gelesen allein von [`ort_passt`]. Vor dem Aufbau der Oberflaeche ist es
    /// [`Ortsart::Lokal`]. Bis zu den Archiven stand hier `aktiv_fern: bool`;
    /// `Ortsart::Fern` ist dessen `true`.
    pub aktiv_ort: Ortsart,
}

/// Was der Editor gerade zeigt: Text in der Textflaeche oder die Eintraege
/// einer Datei aus `~/krkhome/` als Tabelle.
///
/// **Der Typ steht hier und nicht im Editor**, weil die Frage, die ihn braucht,
/// hier gestellt wird: seit Schritt 3.3 des Plans
/// `260926-0050_*_plan-f2-oeffnet-krkhome-mit-notizen-aufgaben-geheimnissen.md`
/// traegt die [`Lage`] ihn als eigenes Feld, und die Befehle der Tabelle wirken
/// nur in der passenden Form, die Textbefehle nur in der Textflaeche. Erzeugt
/// wird er im Editor, der ihn in `Editorbereich::form` aus Ansicht und
/// Dateityp ableitet; ohne AppKit bleibt dieses Modul trotzdem, denn der Wert
/// ist eine Aufzaehlung und keine Flaeche.
///
/// **Gewachsen mit den Eintragsdateien**: die Geheimnisse sind mit Schritt
/// 5.4b als `Geheimnisse` dazugekommen. Bis zum 261111 standen daneben die
/// Notiztabelle (`Notizen`, seit Schritt 4.3) und die Termintabelle als eigene
/// Werte; beide sind gefallen, und `notes.txt` und `appointments.md` zeigt der
/// Editor seitdem in der Form `Text`. Jede vollstaendige Fallunterscheidung ueber
/// diesen Typ haelt den Bau an, sobald einer dazukommt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Editorform {
    /// Die Textflaeche: jede Datei in der Rohansicht und jede Datei ausser
    /// `tasks.txt`, `secrets.txt` (beide an jedem Ort) und einer CSV- oder
    /// TSV-Datei in der Formatansicht.
    Text,
    /// Die Aufgabentabelle: jede Datei namens `tasks.txt`, an jedem Ort, in
    /// der Formatansicht.
    Aufgaben,
    /// Die Tabelle der Geheimnisse: jede `secrets.txt`, an jedem Ort, in
    /// der Formatansicht, entsperrt mit der PIN (Schritt 5.4b). Eine
    /// Eintragstabelle ohne Kaestchen; „PIN ändern" aus Schritt 5.5 wirkt
    /// allein vor dieser Datei.
    Geheimnisse,
    /// Die Tabelle einer CSV- oder TSV-Datei in der Formatansicht (Plan
    /// `261018-0822_*_plan-csv-und-tsv-als-tabelle-in-vorschau-und-editor.md`,
    /// Schritt 3), eine weitere Art der Eintragstabelle mit Spalten aus der
    /// Datei.
    ///
    /// **Die Zeilen sind ihre Eintraege**: Anlegen, Bearbeiten, Verschieben
    /// und Loeschen wirken auf Zeilen der Datei (E13), ein Kaestchen und eine
    /// Ordnung nach dem Datum hat sie nicht, und Suche und Zeilensprung der
    /// Textflaeche wirken hier nicht, weil die Textflaeche ausgeblendet ist.
    Trenntext,
    /// Die Quicknote: ein Puffer allein im Arbeitsspeicher, ueber einer im
    /// Editor gehaltenen Datei oder ohne eine (Plan
    /// `260927-0110_*_plan-f10-oeffnet-quicknote-mit-fluechtigem-puffer.md`).
    ///
    /// **Sie folgt nicht aus Ansicht und Dateityp**, sondern daraus, ob der
    /// Editorbereich die Rueckkehr einer offenen Quicknote haelt; solange er
    /// das tut, zeigt er diese Form, gleich welche Datei darunter liegt. In
    /// ihr wirken allein Kopieren und Leeren; jeder Befehl, der an der Datei
    /// darunter arbeitet, ist ausgegraut.
    Quicknote,
}

/// Ob dieser Befehl in dieser Lage wirken darf.
///
/// **Die eine Stelle, an der die Frage beantwortet wird**, und die eine
/// Antwort, die der Ereignisabgriff und die Ausgrauung des Hauptmenues
/// gemeinsam bekommen. Die vier Bestandteile und ihre Herleitung stehen im
/// Modulkopf.
///
/// Eine Sonderbehandlung fuer ein einzelnes Kommando gibt es hier nicht:
/// welcher Bereich noetig ist, sagt der [`Wirkungsbereich`] des Kerns, was
/// waehrend eines Blattes durchkommt, sagt
/// [`operationen::waehrend_blatt_erlaubt`],
/// und was ohne Ruecksicht auf beides erreichbar bleibt, sagt
/// [`immer_erreichbar`].
///
/// [`Wirkungsbereich`]: krk_core::tasten::Wirkungsbereich
#[must_use = "fallengelassen laeuft der Befehl ungeprueft weiter"]
pub fn zulaessig(kommando: Kommando, lage: Lage) -> bool {
    gestattet(Anspruch::Kommando(kommando), lage)
}

/// Welches von zwei Kommandos derselben Kombination ein Tastendruck in dieser
/// Lage meint.
///
/// Gerufen fuer [`krk_core::tasten::Nachschlag::Geteilt`]: die Belegung laesst
/// zwei Funktionen eines Zustellers eine Kombination nur tragen, wenn ihre
/// Wirkungsbereiche einander ausschliessen oder der eine den anderen verengt
/// (Entscheide
/// `260926-2308_*_duerfen-zwei-funktionen-desselben-zustellers-eine-kombination-tragen-wenn-ihre-wirkungsbereiche-einander-ausschliessen.md`
/// und
/// `260929-1423_*_wie-teilen-zwei-funktionen-eine-kombination-wenn-die-eine-nur-bei-stehender-bildfolge-wirkt.md`).
/// Bei einem Ausschluss ist in jeder Lage hoechstens eine zulaessig; bei einer
/// Verengung liefert der Nachschlag die engere zuerst, und sind beide
/// zulaessig, geht sie vor. **`zweite`, wenn allein sie zulaessig ist, sonst
/// `erste`**, und diese eine Regel traegt beide Arten. Ist keine zulaessig,
/// bleibt es bei der ersten, und ihre Abweisung verhaelt sich wie vor dieser
/// Regel, samt der Meldung einer Blattsperre.
///
/// Rein und auf derselben [`Lage`], die der Rufer danach an die Ausfuehrung
/// gibt: die Wahl erhebt nichts und ist kein dritter Frager ausserhalb dieser
/// Datei, denn sie ruft [`zulaessig`] hier.
#[must_use = "fallengelassen laeuft der Tastendruck mit keinem der beiden Kommandos weiter"]
pub fn waehlen(erste: Kommando, zweite: Kommando, lage: Lage) -> Kommando {
    if !zulaessig(erste, lage) && zulaessig(zweite, lage) {
        zweite
    } else {
        erste
    }
}

/// Ob die Dateiablage in dieser Lage wirken darf (A11 der Runde 22, A9 der
/// Runde 21): die drei Selektoren, die der Delegierte am Dateifenster
/// beantwortet, `copy:` und `cut:` seit der Runde 22 und `filterEinfuegen:`
/// seit dem 260907.
///
/// **Der zweite Eingang zur einen Regel, und kein zweiter Rumpf.** Die
/// Dateiablage ist kein [`Kommando`]: sie haengt an keiner Taste der
/// Belegung und an keinem `krkKommando:`-Eintrag, sondern an den drei
/// Aktionsselektoren, die AppKit dem Anwendungsdelegierten am Ende der
/// Antwortkette zustellt. Ein Kommando dafuer anzulegen hiesse, `cmd+c` oder
/// `cmd+v` in `resources/default-keymap.toml` zu binden, und das Ereignis
/// kaeme im Editor nie mehr beim Textsystem an. `filterEinfuegen:` traegt seit
/// dem 260907 zwar eine Belegungszeile, aber eine vom Menue gehaltene: sie
/// bindet kein Kommando, und `Belegung::nachschlag` ueberspringt sie. Also
/// fragt sie die Regel ohne
/// Kommando, mit dem [`Anspruch`], den ein Kommando mit
/// `Wirkungsbereich::Dateifenster` stellte: kein stehendes Blatt, ein
/// Ersthelfer, der nicht AppKit gehoert, der Fokus im Dateifenster und KRKs
/// eigenes Schluesselfenster.
///
/// Das Einfuegen stellt denselben Anspruch wie das Kopieren und das
/// Ausschneiden, Byte fuer Byte, und bekommt deshalb weder einen eigenen
/// Eingang noch einen dritten Wert von [`Anspruch`]; der Grund steht im
/// Modulkopf unter „Ein Rumpf, zwei Eingaenge".
///
/// Warum eine zweite benannte Huelle und nicht eine generische Signatur an
/// [`zulaessig`], steht ebenfalls dort.
///
/// `#[must_use]`, weil ein Rufer, der die Antwort fallen liesse, den Befehl
/// ausfuehrte, den die Regel eben verweigert hat.
#[must_use]
pub fn dateiablage_zulaessig(lage: Lage) -> bool {
    gestattet(Anspruch::Dateiablage, lage)
}

/// Was die Regel vom Befehl wissen will, fuer jeden ihrer Eingaenge.
///
/// Drei Antworten braucht [`gestattet`], und jede Methode gibt sie als
/// vollstaendiges `match` ueber die zwei Varianten, ohne Auffangzweig: ein
/// dritter Eingang haelt den Bau an und bekommt seine Einordnung bewusst.
/// Fuer ein Kommando kommen die Antworten aus dem Kern und aus
/// [`operationen::waehrend_blatt_erlaubt`];
/// die Dateiablage antwortet fest, denn sie hat kein Kommando, das man fragen
/// koennte.
///
/// Privat: die Aufzaehlung ist die Innenseite der Regel, und die Rufer kennen
/// allein die zwei benannten Eingaenge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Anspruch {
    /// Ein Tastenbefehl oder ein Eintrag des Hauptmenues.
    Kommando(Kommando),
    /// Der Ablage-Einhaengepunkt des Dateifensters: `copy:` und `cut:` seit
    /// der Runde 22, das Einfuegen in den Filtertext seit der Runde 21 (bis
    /// zum 260907 als `paste:`, seither als `filterEinfuegen:`). Ein eigener
    /// Wert fuer das Einfuegen entsteht nicht, weil er dieselben drei
    /// Antworten gaebe (A9 der Runde 21).
    Dateiablage,
}

impl Anspruch {
    /// Welchen Bereich der Befehl braucht.
    #[must_use]
    fn wirkungsbereich(self) -> Wirkungsbereich {
        match self {
            Anspruch::Kommando(kommando) => kommando.wirkungsbereich(),
            Anspruch::Dateiablage => Wirkungsbereich::Dateifenster,
        }
    }

    /// Ob der Befehl waehrend eines stehenden Blattes durchkommt.
    #[must_use]
    fn waehrend_blatt_erlaubt(self) -> bool {
        match self {
            Anspruch::Kommando(kommando) => operationen::waehrend_blatt_erlaubt(kommando),
            Anspruch::Dateiablage => false,
        }
    }

    /// Welchen Ort der Befehl im aktiven Dateifenster braucht.
    ///
    /// Die Dateiablage braucht keinen: `copy:` und `cut:` melden an einem
    /// fernen Ort selbst, dass sie dort keine Verweise ablegen (Entscheidung
    /// 13 des Plans der sftp-Ordner), und das Einfuegen in den Filter wirkt
    /// dort wie lokal.
    #[must_use]
    fn ortsbedarf(self) -> Ortsbedarf {
        match self {
            Anspruch::Kommando(kommando) => kommando.ortsbedarf(),
            Anspruch::Dateiablage => Ortsbedarf::Ueberall,
        }
    }

    /// Ob der Befehl auf der Ausnahmeliste steht.
    ///
    /// Die Dateiablage steht nicht darauf, und die Liste waechst mit ihr
    /// nicht (C4.2 der Runde 22).
    #[must_use]
    fn immer_erreichbar(self) -> bool {
        match self {
            Anspruch::Kommando(kommando) => immer_erreichbar(kommando),
            Anspruch::Dateiablage => false,
        }
    }
}

/// Der eine Rumpf der Regel: die Bestandteile aus dem Modulkopf.
///
/// Bis zur Runde 22 war das der Rumpf von [`zulaessig`]; er ist unveraendert
/// hierher gewandert und fragt seit dem den [`Anspruch`] statt das Kommando.
/// Beide oeffentlichen Eingaenge sind Einzeiler auf diese Funktion, und die
/// Zaehlprobe `die_zulaessigkeitsregel_ist_genau_einmal_erklaert` haelt fest,
/// dass es sie genau einmal gibt.
#[must_use = "fallengelassen laeuft der Befehl ungeprueft weiter"]
fn gestattet(anspruch: Anspruch, lage: Lage) -> bool {
    let kein_blatt_oder_erlaubt = !lage.blatt_steht || anspruch.waehrend_blatt_erlaubt();
    let durchgelassen = anspruch.immer_erreichbar()
        || (lage.schluesselfenster_gehoert_krk
            && kein_blatt_oder_erlaubt
            && !lage.ersthelfer_gehoert_appkit);

    let bereich = anspruch.wirkungsbereich();
    durchgelassen
        && fokus::wirkt(bereich, lage.fokus)
        && form_passt(bereich, lage.editorform)
        && datei_passt(bereich, lage)
        && folge_passt(bereich, lage.bildfolge)
        && ort_passt(anspruch.ortsbedarf(), lage.aktiv_ort, lage.fokus)
}

/// Ob der Ort des aktiven Dateifensters dem Ortsbedarf des Befehls genuegt
/// (Entscheidung 13 des Plans der sftp-Ordner).
///
/// **Vollstaendig ueber [`Ortsbedarf`] und [`Ortsart`] und ohne
/// Auffangzweig**, wie [`form_passt`]. An einem lokalen Ort sagt sie zu jedem
/// Befehl ja, und die Regel antwortet dort, wie sie vor den sftp-Ordnern
/// antwortete; die Probe `an_einem_lokalen_ort_aendert_der_ortsbedarf_nichts`
/// haelt das, und `an_einem_fernen_ort_aendert_der_ortsbedarf_nichts` haelt,
/// dass ein ferner Ort antwortet wie vor den Archiven.
///
/// **Ein Ordner in einem Archiv ist fuer die zwei lokalen Werte wie ein
/// ferner**: er hat keinen lokalen Pfad. [`Ortsbedarf::Beschreibbar`] sagt
/// allein in einem Archiv nein, das KRK nicht beschreiben darf, und wirkt
/// sonst wie [`Ortsbedarf::Ueberall`] (E14 des Plans der Archive).
/// [`Ortsbedarf::NichtFern`] sagt allein an einem fernen Ort nein und im
/// Archiv ja (Nutzerentscheid vom 261019 zu „Zur Zwischenablage springen“).
///
/// **Sie fragt neben dem Ort den Fokus, und das ist eine Abweichung vom
/// Plan der sftp-Ordner**, der allein den Ort nennt:
/// [`Ortsbedarf::LokalImDateifenster`] sagt nur mit dem Fokus im Dateifenster
/// nein, weil die drei Befehle mit diesem Wert ihren Gegenstand sonst aus
/// Editor oder Vorschau nehmen. Der Grund steht bei [`Ortsbedarf`].
#[must_use = "fallengelassen laeuft der Befehl am fernen Ort weiter"]
fn ort_passt(bedarf: Ortsbedarf, ort: Ortsart, fokus: Fokus) -> bool {
    match (bedarf, ort) {
        (Ortsbedarf::Ueberall, _) | (_, Ortsart::Lokal) => true,
        (Ortsbedarf::Lokal, Ortsart::Fern | Ortsart::Archiv { .. }) => false,
        (Ortsbedarf::LokalImDateifenster, Ortsart::Fern | Ortsart::Archiv { .. }) => {
            fokus != Fokus::Dateifenster
        }
        (Ortsbedarf::Beschreibbar, Ortsart::Fern) => true,
        (Ortsbedarf::Beschreibbar, Ortsart::Archiv { beschreibbar }) => beschreibbar,
        (Ortsbedarf::NichtFern, Ortsart::Fern) => false,
        (Ortsbedarf::NichtFern, Ortsart::Archiv { .. }) => true,
    }
}

/// Ob der Editor in der Form ist, die dieser Wirkungsbereich verlangt (die
/// zweite Haelfte von Bestandteil (3), Schritt 3.3 der krkhome-Arbeit).
///
/// **Vollstaendig ueber beide Aufzaehlungen und ohne Auffangzweig.** Ein
/// weiterer Wirkungsbereich haelt den Bau hier an und bekommt seine Antwort
/// bewusst, ebenso eine weitere Form: die Geheimnistabelle sagt
/// hier, dass sie eine Eintragstabelle ist und keine Kaestchen traegt. Die
/// Bereiche ohne eigene Form antworten ja, gleich was der Editor zeigt; das
/// Sichern, das Schliessen und der Ansichtswechsel wirken damit auch aus der
/// Tabelle heraus. **Die Quicknote ist die Ausnahme davon**: in ihr sagen
/// `Editor` und `Geheimnisse` nein, weil die Datei darunter nicht zu sehen
/// ist, und allein `Quicknote` und `Notiztext` sagen ja.
///
/// **Etwas fragen hier die Bereiche mit eigenem Zweig**, je einer oder zwei
/// darin: `Editortext`, `Eintraege`, `Eintragsdatei`, `Aufgaben`, `Quicknote`,
/// `Notiztext`, `Editor`, `Geheimnisse`, `Geheimnistabelle` und das Paar
/// `Trenntext` und `Csv` in einem. Jeder andere steht im letzten Zweig und
/// bekommt ja.
///
/// Die Form fragt allein nach dem Editor und nicht nach dem Fokus. Das ist
/// ohne Folgen, weil jeder Bereich, der hier nein sagen kann, von
/// [`fokus::wirkt`] ohnehin nur mit dem Fokus im Editor durchgelassen wird.
#[must_use = "fallengelassen laeuft der Befehl in der falschen Form weiter"]
fn form_passt(bereich: Wirkungsbereich, form: Editorform) -> bool {
    match bereich {
        Wirkungsbereich::Editortext => match form {
            Editorform::Text => true,
            Editorform::Aufgaben
            | Editorform::Geheimnisse
            | Editorform::Trenntext
            | Editorform::Quicknote => false,
        },
        // Die Tabelle einer CSV ist eine Eintragstabelle, ihre Zeilen sind
        // ihre Eintraege (E13 des Plans der CSV-Tabelle). Das Verschieben
        // traegt diesen Bereich seit dem 261111 wieder mit: der eigene Wert
        // dafuer unterschied allein die Termintabelle und ist mit ihr
        // gefallen.
        Wirkungsbereich::Eintraege => match form {
            Editorform::Text | Editorform::Quicknote => false,
            Editorform::Aufgaben | Editorform::Geheimnisse | Editorform::Trenntext => true,
        },
        // Das Anlegen wirkt in jeder Tabellenform und in der Textflaeche,
        // denn die Rohansicht einer Eintragsdatei ist eine Textflaeche
        // (Nutzerauftrag vom 261005); ob der Editor ueberhaupt eine
        // Eintragsdatei haelt, fragt `datei_passt`. Allein die Quicknote sagt
        // nein, sonst schriebe der Befehl durch sie hindurch in die Datei
        // darunter.
        Wirkungsbereich::Eintragsdatei => match form {
            Editorform::Text
            | Editorform::Aufgaben
            | Editorform::Geheimnisse
            | Editorform::Trenntext => true,
            Editorform::Quicknote => false,
        },
        // Die Tabelle der Geheimnisse traegt keine Kaestchen, und die einer
        // CSV auch nicht.
        Wirkungsbereich::Aufgaben => match form {
            Editorform::Text
            | Editorform::Geheimnisse
            | Editorform::Trenntext
            | Editorform::Quicknote => false,
            Editorform::Aufgaben => true,
        },
        // Das Leeren der Quicknote wirkt allein an ihrem Puffer, und den
        // zeigt der Editor allein in dieser Form.
        Wirkungsbereich::Quicknote => match form {
            Editorform::Text
            | Editorform::Aufgaben
            | Editorform::Geheimnisse
            | Editorform::Trenntext => false,
            Editorform::Quicknote => true,
        },
        // Kopieren, Singlestrip und Format wirken an einem Notiztext: in der
        // Quicknote an ihrem Puffer, in der Textflaeche am Text einer
        // Protokolldatei (E3 des Plans der Protokollknoepfe). Ob die Datei in
        // der Textflaeche eine Protokolldatei ist, fragt `datei_passt`; in
        // jeder Tabellenform ist die Textflaeche ausgeblendet, und die drei
        // haetten keinen Text vor dem Nutzer.
        Wirkungsbereich::Notiztext => match form {
            Editorform::Text | Editorform::Quicknote => true,
            Editorform::Aufgaben | Editorform::Geheimnisse | Editorform::Trenntext => false,
        },
        // Sichern, Schliessen und der Ansichtswechsel arbeiten an der Datei,
        // die der Editor haelt; in der Quicknote liegt sie unsichtbar darunter,
        // und ein Befehl an ihr taete etwas, das der Nutzer nicht vor Augen
        // hat (Entscheidung 7 des Plans der Quicknote). Jede andere Form nimmt
        // sie an.
        Wirkungsbereich::Editor => match form {
            Editorform::Text
            | Editorform::Aufgaben
            | Editorform::Geheimnisse
            | Editorform::Trenntext => true,
            Editorform::Quicknote => false,
        },
        // „PIN ändern" fragt sonst die Datei und nicht die Form, in
        // `datei_passt`; auch in der Rohansicht haelt der Editor dieselbe
        // `secrets.txt` mit derselben PIN. Allein die Quicknote sagt hier
        // nein, sonst wirkte der Befehl durch sie hindurch auf eine darunter
        // entsperrte `secrets.txt`.
        Wirkungsbereich::Geheimnisse => match form {
            Editorform::Text
            | Editorform::Aufgaben
            | Editorform::Geheimnisse
            | Editorform::Trenntext => true,
            Editorform::Quicknote => false,
        },
        // Verbunden wird der gewaehlte Eintrag, und gewaehlt ist einer allein
        // in der Tabelle.
        Wirkungsbereich::Geheimnistabelle => match form {
            Editorform::Text
            | Editorform::Aufgaben
            | Editorform::Trenntext
            | Editorform::Quicknote => false,
            Editorform::Geheimnisse => true,
        },
        // Die Befehle allein der Tabelle einer CSV und das Trennzeichen
        // wirken allein, solange der Editor sie zeigt (E14 des Plans der
        // CSV-Tabelle); ob die Datei eine `.csv` ist, fragt `datei_passt`.
        Wirkungsbereich::Trenntext | Wirkungsbereich::Csv => match form {
            Editorform::Text
            | Editorform::Aufgaben
            | Editorform::Geheimnisse
            | Editorform::Quicknote => false,
            Editorform::Trenntext => true,
        },
        Wirkungsbereich::Dateifenster
        | Wirkungsbereich::Leiste
        | Wirkungsbereich::Dateibereiche
        | Wirkungsbereich::Tabbereich
        | Wirkungsbereich::Navigator
        | Wirkungsbereich::Vorschau
        | Wirkungsbereich::Bildfolge
        | Wirkungsbereich::Ueberall => true,
    }
}

/// Ob der Editor die Datei haelt, die dieser Wirkungsbereich verlangt (die
/// dritte Haelfte von Bestandteil (3), Schritt 5.5 der krkhome-Arbeit).
///
/// **Vier Bereiche fragen hier etwas.** [`Wirkungsbereich::Geheimnisse`]
/// fragt [`Lage::pin_aenderbar`]: „PIN ändern" wirkt nur, solange der Editor
/// `secrets.txt` entsperrt haelt und ihre PIN schon in einem Kopf auf der
/// Platte steht. [`Wirkungsbereich::Eintragsdatei`] fragt seit dem 261005
/// [`Lage::eintragsdatei`]: „Eintrag hinzufügen“ wirkt vor jeder
/// Eintragsdatei, als Tabelle wie in der Rohansicht, und vor keiner anderen
/// Datei. [`Wirkungsbereich::Csv`] fragt [`Lage::csv`]: „Trennzeichen
/// wechseln“ wirkt allein an einer `.csv`, denn eine `.tsv` trennt fest mit
/// dem Tabulator (E1, E2 des Plans der CSV-Tabelle).
/// [`Wirkungsbereich::Notiztext`] fragt seit dem 261111
/// [`Lage::protokolldatei`], und zwar ueber [`protokolltext`] zusammen mit
/// der Form: Kopieren, Singlestrip und Format wirken in der Quicknote immer
/// und sonst allein vor dem Text einer Protokolldatei. Er ist der eine
/// Bereich, der hier neben dem Feld die Form liest, weil die Antwort in der
/// Quicknote nicht an der Datei darunter haengt.
/// Vollstaendig und ohne Auffangzweig wie [`form_passt`]: ein
/// weiterer Wirkungsbereich haelt den Bau hier an und bekommt seine Antwort
/// bewusst.
///
/// Eine eigene Funktion und keine Zeile in [`form_passt`], weil die Frage eine
/// andere ist: die Form sagt, was der Editor zeigt, dieses Feld, was er haelt.
#[must_use = "fallengelassen laeuft der Befehl an der falschen Datei weiter"]
fn datei_passt(bereich: Wirkungsbereich, lage: Lage) -> bool {
    match bereich {
        Wirkungsbereich::Geheimnisse => lage.pin_aenderbar,
        Wirkungsbereich::Eintragsdatei => lage.eintragsdatei,
        Wirkungsbereich::Csv => lage.csv,
        // Der Puffer der Quicknote ist ein Notiztext, gleich welche Datei
        // darunter liegt; sonst entscheidet die eine Regel `protokolltext`.
        Wirkungsbereich::Notiztext => {
            lage.editorform == Editorform::Quicknote
                || protokolltext(lage.editorform, lage.protokolldatei)
        }
        Wirkungsbereich::Dateifenster
        | Wirkungsbereich::Leiste
        | Wirkungsbereich::Dateibereiche
        | Wirkungsbereich::Editor
        | Wirkungsbereich::Editortext
        | Wirkungsbereich::Eintraege
        | Wirkungsbereich::Aufgaben
        | Wirkungsbereich::Geheimnistabelle
        | Wirkungsbereich::Quicknote
        | Wirkungsbereich::Tabbereich
        | Wirkungsbereich::Navigator
        | Wirkungsbereich::Vorschau
        | Wirkungsbereich::Bildfolge
        | Wirkungsbereich::Trenntext
        | Wirkungsbereich::Ueberall => true,
    }
}

/// Ob die Vorschau zeigt, was dieser Wirkungsbereich verlangt (eine weitere
/// Haelfte von Bestandteil (3), seit der Bildfolge).
///
/// **Allein [`Wirkungsbereich::Bildfolge`] fragt hier etwas**, naemlich
/// [`Lage::bildfolge`]. Vollstaendig und ohne Auffangzweig wie
/// [`form_passt`] und [`datei_passt`]: ein weiterer Wirkungsbereich haelt den
/// Bau hier an. Eine eigene Funktion, weil die Frage eine dritte ist: nicht
/// was der Editor zeigt oder haelt, sondern was die Vorschau zeigt.
#[must_use = "fallengelassen laeuft der Befehl ohne stehende Bildfolge weiter"]
fn folge_passt(bereich: Wirkungsbereich, bildfolge: bool) -> bool {
    match bereich {
        Wirkungsbereich::Bildfolge => bildfolge,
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
        | Wirkungsbereich::Trenntext
        | Wirkungsbereich::Csv
        | Wirkungsbereich::Ueberall => true,
    }
}

/// Ob der Editor den Text einer Protokolldatei zeigt: die Textflaeche und
/// darin eine Datei unmittelbar in `minutes/` des Notizordners (E4 des Plans
/// `261111-2248-plan-protokolldatei-traegt-kopieren-singlestrip-format.md`).
///
/// **Die Regel steht einmal, und an ihr haengen Geltung und Anzeige
/// gemeinsam.** [`datei_passt`] fragt sie fuer `Wirkungsbereich::Notiztext`,
/// und der Editorbereich fragt sie fuer seinen Protokolltext
/// (`Editorbereich::protokolltext`), fuer das Umformen
/// (`Editorbereich::protokoll_umformen`) und fuer die Sichtbarkeit der
/// Schaltflaechenreihe. Eine zweite Fassung der Bedingung daneben liesse die
/// Reihe erscheinen, wo die Befehle nicht wirken, oder umgekehrt.
///
/// Vollstaendig ueber [`Editorform`] und ohne Auffangzweig: eine weitere Form
/// bekommt ihre Antwort bewusst. Eine CSV in `minutes/` traegt den
/// Protokolltext in der Rohansicht und nicht in der Tabelle; die Quicknote
/// sagt hier nein, denn ihr Text ist nicht der der Datei darunter.
#[must_use = "fallengelassen wirkt ein Befehl des Protokolls an einer anderen Datei"]
pub const fn protokolltext(form: Editorform, protokolldatei: bool) -> bool {
    match form {
        Editorform::Text => protokolldatei,
        Editorform::Aufgaben
        | Editorform::Geheimnisse
        | Editorform::Trenntext
        | Editorform::Quicknote => false,
    }
}

/// Die benannte Liste der Befehle, die ein Blatt, ein Textfeld und ein fremdes
/// oder fehlendes Schluesselfenster nicht aufhalten.
///
/// **Bewusst keine vollstaendige Fallunterscheidung.** Die uebrigen
/// Fallunterscheidungen dieses Projekts zaehlen jedes Kommando auf, damit ein
/// neues den Bau anhaelt und eine bewusste Einordnung erzwingt. Hier waere das
/// falsch herum: die Liste soll **nicht** mit jedem neuen Befehl wachsen,
/// sondern nur mit einem genannten Grund. Der Vorgabewert ist „gehoert nicht
/// dazu", und ein neues Kommando bekommt ihn stillschweigend und richtig.
///
/// Alle drei Eintraege stammen aus „kein Verlust gegenueber heute"; die
/// Herleitung steht im Modulkopf. Die Liste hebt die Bestandteile (1), (2) und (4) auf und
/// den dritten nicht: sie hebt jede Sperre auf, die nach der Lage fragt, und
/// keine, die nach dem Wirkungsbereich fragt.
#[must_use = "fallengelassen laeuft der Befehl ungeprueft weiter"]
pub fn immer_erreichbar(kommando: Kommando) -> bool {
    matches!(
        kommando,
        Kommando::Beenden | Kommando::FensterSchliessen | Kommando::FensterEinblenden
    )
}

#[cfg(test)]
mod tests {
    use crate::quellbaum::{quelldateien, varianten};

    use super::*;

    /// Die Zulaessigkeitsregel ist im Baum genau einmal erklaert (C2.16, erste
    /// Haelfte).
    ///
    /// **Eine Erklaerungszaehlung und keine Aufruferzaehlung.** Sie haelt die
    /// eine Haelfte: eine zweite Fassung derselben Regel laesst sie rot werden.
    /// Die andere Haelfte, dass beide Frager diese eine Stelle rufen, zaehlt
    /// [`beide_frager_rufen_die_eine_regel`] daneben. Die Begruendung fuer die
    /// Unterscheidung steht in [`crate::quellbaum`].
    ///
    /// Die Nadel steht zusammengesetzt da, wie bei
    /// `es_gibt_genau_einen_menuebauer` in
    /// [`crate::appkit::teilen`]: als ein Stueck
    /// geschrieben faende sie sich selbst und zaehlte eine Fundstelle zu viel.
    ///
    /// **Seit der Runde 22 sind es zwei Nadeln**: der oeffentliche Eingang
    /// [`zulaessig`] und der private Rumpf [`gestattet`], jeder genau einmal
    /// erklaert. Die Erklaerung von [`dateiablage_zulaessig`] trifft die erste
    /// Nadel nicht, weil die Nadel mit dem Schluesselwort und einem
    /// Leerzeichen beginnt. Beide Nadeln stehen zusammengesetzt da und werden
    /// in dieser Prosa nicht ausgeschrieben, aus dem Grund im Absatz darueber.
    #[test]
    fn die_zulaessigkeitsregel_ist_genau_einmal_erklaert() {
        for regel in [concat!("fn ", "zulaessig("), concat!("fn ", "gestattet(")] {
            let erklaerungen: usize = quelldateien()
                .iter()
                .map(|(_, inhalt)| inhalt.matches(regel).count())
                .sum();
            assert_eq!(erklaerungen, 1, "`{regel}` ist nicht genau einmal erklaert");
        }
    }

    /// Genau zwei Stellen rufen die Regel, und es sind der Abgriff und die
    /// Ausgrauung (C2.16, zweite Haelfte).
    ///
    /// **Eine Aufruferzaehlung, und sie steht hier, weil C2.16 die Zahl selbst
    /// zusagt.** Der eine Frager ist `Anwendungsdelegierter::kommando_ausfuehren`
    /// und entscheidet, ob der Ereignisabgriff den Tastendruck schluckt; der
    /// andere ist `validateMenuItem:` und entscheidet, ob der Menueeintrag
    /// bedienbar ist. Beide fragen dieselbe Funktion auf derselben [`Lage`], und
    /// **daran** haengt die Runde: gaeben sie verschiedene Antworten, fuehrte
    /// ein freigegebener Eintrag den Befehl aus, den der Abgriff eben verweigert
    /// hat — mit dem Fokus im Editor bewegte ein Auf-Pfeil die Dateiliste.
    ///
    /// Rot wird die Probe, wenn ein dritter berechtigter Frager hinzukommt. Die
    /// richtige Antwort darauf ist die Zahl hier und nicht das Streichen eines
    /// Fragers; was eine Aufruferzaehlung leistet und was nicht, steht in
    /// [`crate::quellbaum`].
    ///
    /// **Gezaehlt wird der Aufruf und nicht seine Schreibweise.** Die Nadel war
    /// bis zur Runde 7 `zulaessigkeit::zulaessig(`, und ein dritter Frager mit
    /// einem `use` und einem unqualifizierten Aufruf waere ihr entgangen — also
    /// genau der Fall, fuer den die Probe steht
    /// (`issues/260813-0540_*_zwei-aufruferzaehlungen-haengen-an-der-schreibweise-des-aufrufs.md`).
    /// [`crate::quellbaum::aufrufstellen`] zaehlt jetzt jede Empfaengerform und
    /// jeden Pfad.
    ///
    /// **Diese Datei bleibt aussen vor**, so wie
    /// `das_menue_wird_an_zwei_anlaessen_gebaut` `menue.rs` aussen vor laesst:
    /// hier stehen die Erklaerung und die Tafel ueber alle Faelle, die
    /// [`zulaessig`] einmal je Fall ruft. Ein dritter Frager **in** dieser
    /// Datei waere Teil der Regel und nicht ein zweiter Weg an ihr vorbei.
    #[test]
    fn beide_frager_rufen_die_eine_regel() {
        let zuhause = "krk-ui/src/kommandos/zulaessigkeit.rs";
        let name = concat!("zulaes", "sig");
        let aufrufe: usize = quelldateien()
            .iter()
            .filter(|(datei, _)| datei != zuhause)
            .map(|(_, inhalt)| crate::quellbaum::aufrufstellen(inhalt, name))
            .sum();
        assert_eq!(
            aufrufe, 2,
            "die Regel hat nicht die zwei Frager Ereignisabgriff und Ausgrauung"
        );
    }

    /// Der Dateiablage-Eingang hat genau zwei Frager, und es sind dieselben
    /// zwei Stellen wie beim Kommando-Eingang (C4.5 der Runde 22, Baumhaelfte;
    /// C3.6 der Runde 21).
    ///
    /// `validateMenuItem:` fragt fuer die Ausgrauung von „Kopieren",
    /// „Ausschneiden" und „In den Filter einfuegen",
    /// `Anwendungsdelegierter::bearbeiten_am_dateifenster` fuer die Antwort auf
    /// `copy:`, `cut:` und `filterEinfuegen:`; seit der Runde 21 ist dieser eine
    /// Vorspann der Rumpf aller drei Selektoren, und deshalb bleibt die Zahl
    /// beim dritten Selektor bei zwei. Beide rufen
    /// [`dateiablage_zulaessig`] auf derselben [`Lage`], aus demselben Grund
    /// wie in [`beide_frager_rufen_die_eine_regel`]: ein freigegebener Eintrag
    /// zu einer abgewiesenen Antwort legte Verweise ab oder fuellte den
    /// Filtertext, was die Regel eben verweigert hat.
    ///
    /// Die Nadel `dateiablage_zulaessig` zaehlt die Nachbarin nicht mit: vor
    /// deren `zulaessig(` steht ein Unterstrich, und
    /// [`crate::quellbaum::aufrufstellen`] laesst eine Fundstelle mitten in
    /// einem Namen heraus. Diese Datei bleibt aussen vor, wie dort.
    #[test]
    fn die_zwei_frager_der_dateiablage_rufen_dieselbe_regel() {
        let zuhause = "krk-ui/src/kommandos/zulaessigkeit.rs";
        let name = concat!("dateiablage_", "zulaessig");
        let aufrufe: usize = quelldateien()
            .iter()
            .filter(|(datei, _)| datei != zuhause)
            .map(|(_, inhalt)| crate::quellbaum::aufrufstellen(inhalt, name))
            .sum();
        assert_eq!(
            aufrufe, 2,
            "die Dateiablage hat nicht die zwei Frager Ausgrauung und Antwortkette"
        );
    }

    /// Die Dateiablage wirkt genau mit dem Fokus im Dateifenster, und jedes
    /// Hindernis der Lage weist sie ab (C4.1 bis C4.4 der Runde 22,
    /// Probenhaelften).
    ///
    /// Ueber [`Fokus::ALLE`] und nicht ueber eine zweite Liste, aus dem Grund
    /// bei [`JEDER_FOKUS`]. Die Hindernisse sind die sieben aus
    /// [`HINDERNISSE`]: jede Kombination, in der ein Blatt steht, der
    /// Ersthelfer AppKit gehoert oder das Schluesselfenster fremd ist, weist
    /// ab, in jedem Fokus, denn die Dateiablage steht auf keiner
    /// Ausnahmeliste.
    ///
    /// Seit der Runde 21 haelt die Tafel auch das Einfuegen (C3.2, C3.4, C3.5,
    /// Probenhaelften): `filterEinfuegen:` fragt denselben Eingang mit
    /// demselben Anspruch, also ist jede Zeile hier zugleich seine.
    #[test]
    fn die_dateiablage_wirkt_genau_mit_dem_fokus_im_dateifenster() {
        let (blatt, appkit, krk) = OHNE_HINDERNIS;
        for fokus in JEDER_FOKUS {
            assert_eq!(
                dateiablage_zulaessig(lage(blatt, appkit, krk, fokus)),
                fokus == Fokus::Dateifenster,
                "die Dateiablage antwortet mit dem Fokus {fokus:?} falsch"
            );
        }
        for (blatt, appkit, krk) in HINDERNISSE {
            for fokus in JEDER_FOKUS {
                assert!(
                    !dateiablage_zulaessig(lage(blatt, appkit, krk, fokus)),
                    "die Dateiablage kommt bei Blatt={blatt}, AppKit={appkit}, \
                     KRK={krk} mit dem Fokus {fokus:?} durch"
                );
            }
        }
    }

    /// Die Aufzaehlung der Pruefungen ist die des Programms.
    ///
    /// Dieselbe Begruendung wie in [`super::super::fokus`]: eine zweite Liste
    /// derselben Werte pruefte womoeglich eine andere Menge als die, ueber
    /// die das Programm laeuft.
    const JEDER_FOKUS: [Fokus; 6] = Fokus::ALLE;

    /// Ein Befehl je Wirkungsbereich, und keiner von ihnen steht auf der
    /// Ausnahmeliste oder kommt waehrend eines Blattes durch.
    ///
    /// Die Tafel unten braucht zu jedem Wirkungsbereich ein
    /// Kommando, denn [`zulaessig`] fragt nach einem Kommando und nicht nach
    /// einem Bereich. Die Paarung ist nicht behauptet: die Probe
    /// `jeder_stellvertreter_traegt_den_bereich_den_er_vertritt` haelt sie gegen
    /// [`Kommando::wirkungsbereich`], und sie haelt daneben fest, dass keiner
    /// der Stellvertreter eine der beiden Ausnahmen traegt. Ohne das zweite koennte ein
    /// Stellvertreter die sieben abweisenden Achtel der Tafel gruen faerben,
    /// ohne dass die Regel sie traegt.
    ///
    /// **Die Feldbreite haelt den Bau nicht an, wenn ein Wert dazukommt**: hier
    /// steht kein `match`, und ein weiterer Wirkungsbereich ohne Zeile bliebe
    /// von der Tafel unbemerkt. Was ihn faengt, ist die Tafel in
    /// [`super::super::fokus`], die als `match` ohne Auffangzweig uebersetzt
    /// wird, und die Probe `jeder_wirkungsbereich_hat_einen_stellvertreter`
    /// darunter, die die Zahl der Zeilen gegen die Aufzaehlung im Quelltext
    /// haelt.
    const STELLVERTRETER: [(Wirkungsbereich, Kommando); 19] = [
        (Wirkungsbereich::Dateifenster, Kommando::Oeffnen),
        (Wirkungsbereich::Leiste, Kommando::LesezeichenLoeschen),
        (Wirkungsbereich::Dateibereiche, Kommando::EditorRundweg),
        (Wirkungsbereich::Editor, Kommando::EditorSichern),
        (Wirkungsbereich::Editortext, Kommando::EditorWeitersuchen),
        // `EintragLoeschen`, seit das Anlegen einen eigenen Bereich traegt;
        // er steht auf keiner Ausnahmeliste und kommt waehrend eines Blattes
        // nicht durch.
        (Wirkungsbereich::Eintraege, Kommando::EintragLoeschen),
        (Wirkungsbereich::Aufgaben, Kommando::AufgabeAbhaken),
        (Wirkungsbereich::Geheimnisse, Kommando::PinAendern),
        (Wirkungsbereich::Quicknote, Kommando::QuicknoteLeeren),
        (Wirkungsbereich::Tabbereich, Kommando::TabNeu),
        (Wirkungsbereich::Navigator, Kommando::AuswahlHoch),
        (Wirkungsbereich::Vorschau, Kommando::VorschauVergroessern),
        (Wirkungsbereich::Bildfolge, Kommando::BildZurueck),
        (Wirkungsbereich::Ueberall, Kommando::LeisteUmschalten),
        // Am Ende und nicht bei `Eintraege`, damit die Zeilen der Tafeln
        // darunter ihre Stelle behalten.
        (Wirkungsbereich::Eintragsdatei, Kommando::EintragHinzufuegen),
        // Die zwei Bereiche der Tabelle einer CSV, aus demselben Grund am
        // Ende (E14 des Plans der CSV-Tabelle).
        (
            Wirkungsbereich::Trenntext,
            Kommando::TrenntextSpalteEinfuegen,
        ),
        (
            Wirkungsbereich::Csv,
            Kommando::TrenntextTrennzeichenWechseln,
        ),
        // Der Bereich der drei Befehle an Quicknote und Protokoll, aus
        // demselben Grund am Ende (E3 des Plans der Protokollknoepfe).
        (Wirkungsbereich::Notiztext, Kommando::QuicknoteFormat),
        // Die Tabelle der Geheimnisse, aus demselben Grund am Ende.
        (
            Wirkungsbereich::Geheimnistabelle,
            Kommando::VerbindungAusEintrag,
        ),
    ];

    /// Jede Variante von [`Wirkungsbereich`] hat genau einen Stellvertreter.
    ///
    /// Die Varianten kommen aus dem Quelltext der Aufzaehlung und nicht aus
    /// [`STELLVERTRETER`]: eine Probe, die ueber das Feld laeuft, kann die
    /// Vollstaendigkeit des Feldes nicht halten. Gelesen wird der Block der
    /// Aufzaehlung in `belegung.rs` ueber [`quelldateien`], und zwar mit
    /// [`crate::quellbaum::varianten`] — der einen Fassung dieser Lesart in
    /// dieser Kiste. Bis zum 260908 stand sie hier eingesetzt da, ein zweites
    /// Mal im Pruefmodul des PDF-Betrachters
    /// (`circles/260827-2028-vorschau-rendert-pdf-als-betrachter/issues/260828-1046_*_der-variantenleser-*`).
    /// Warum die anerkannte Kernfassung `varianten_der_aufzaehlung` diese Kiste
    /// nicht erreicht, steht bei [`crate::quellbaum::varianten`].
    #[test]
    fn jeder_wirkungsbereich_hat_einen_stellvertreter() {
        let quellen = quelldateien();
        let (_, inhalt) = quellen
            .iter()
            .find(|(pfad, _)| pfad == "krk-core/src/tasten/belegung.rs")
            .expect("unter crates/ steht keine belegung.rs");
        let varianten = varianten(inhalt, "Wirkungsbereich");
        assert!(
            !varianten.is_empty(),
            "die Aufzaehlung ist nicht gefunden worden"
        );
        for name in &varianten {
            let zeilen = STELLVERTRETER
                .iter()
                .filter(|(bereich, _)| format!("{bereich:?}") == *name)
                .count();
            assert_eq!(
                zeilen, 1,
                "Wirkungsbereich::{name} hat {zeilen} Stellvertreter und nicht genau einen"
            );
        }
        assert_eq!(
            varianten.len(),
            STELLVERTRETER.len(),
            "die Stellvertreter zaehlen anders als die Aufzaehlung"
        );
    }

    /// Die Lage aus vier Werten, kurz geschrieben, mit dem Editor in der
    /// Textflaeche.
    ///
    /// Die Reihenfolge ist die der Felder: Blattstand, Ersthelferbefund,
    /// Schluesselfenster, Fokus. Die Form steht auf [`Editorform::Text`], der
    /// Form jeder Datei ausserhalb von `~/krkhome/` und damit der Lage, die
    /// jede Probe vor Schritt 3.3 stillschweigend annahm; wer eine andere
    /// braucht, nimmt [`lage_in`].
    fn lage(
        blatt_steht: bool,
        ersthelfer_gehoert_appkit: bool,
        schluesselfenster_gehoert_krk: bool,
        fokus: Fokus,
    ) -> Lage {
        lage_in(
            blatt_steht,
            ersthelfer_gehoert_appkit,
            schluesselfenster_gehoert_krk,
            fokus,
            Editorform::Text,
        )
    }

    /// Die Lage aus fuenf Werten, in der Reihenfolge der Felder.
    ///
    /// `pin_aenderbar` steht auf `false`: der Editor haelt darin keine
    /// entsperrte `secrets.txt` mit Kopf, und „PIN ändern" ist in der Tafel
    /// deshalb ueberall abgewiesen. Die Lage mit `true` baut
    /// [`pin_aendern_wirkt_allein_mit_dem_fokus_im_editor_und_pin_aenderbar`]
    /// selbst. `bildfolge` steht ebenso auf `false`, und die drei Befehle der
    /// Bildfolge sind in der Tafel ueberall abgewiesen; die Lage mit `true`
    /// bauen [`jede_lage`] und die Proben der Bildfolge. `eintragsdatei` steht
    /// auch in den Tabellenformen auf `false`, eine Lage, die der Betrieb
    /// nicht kennt: so ist „Eintrag hinzufügen“ in der Tafel ueberall
    /// abgewiesen, und die Lage mit `true` baut
    /// [`eintrag_hinzufuegen_wirkt_vor_jeder_eintragsdatei_in_tabelle_und_rohansicht`].
    /// `protokolldatei` steht auf `false`: Kopieren, Singlestrip und Format
    /// sind in der Tafel allein in der Quicknote zugelassen, und die Lage mit
    /// `true` bauen [`jede_lage`] und
    /// [`die_drei_notiztextbefehle_wirken_in_der_quicknote_und_vor_dem_text_einer_protokolldatei`].
    fn lage_in(
        blatt_steht: bool,
        ersthelfer_gehoert_appkit: bool,
        schluesselfenster_gehoert_krk: bool,
        fokus: Fokus,
        editorform: Editorform,
    ) -> Lage {
        Lage {
            blatt_steht,
            ersthelfer_gehoert_appkit,
            schluesselfenster_gehoert_krk,
            fokus,
            editorform,
            pin_aenderbar: false,
            eintragsdatei: false,
            csv: false,
            protokolldatei: false,
            bildfolge: false,
            aktiv_ort: Ortsart::Lokal,
        }
    }

    /// Jede Art Ort, fuer die Proben: lokal, fern und ein Archiv, das KRK
    /// beschreiben darf, und eines, das es allein lesen darf.
    const JEDE_ORTSART: [Ortsart; 4] = [
        Ortsart::Lokal,
        Ortsart::Fern,
        Ortsart::Archiv { beschreibbar: true },
        Ortsart::Archiv {
            beschreibbar: false,
        },
    ];

    /// [`JEDE_ORTSART`] fuehrt jeden Wert von [`Ortsart`] genau einmal. Die
    /// Fallunterscheidung ist vollstaendig und ohne Auffangzweig, also haelt
    /// ein weiterer Wert den Bau hier an.
    #[test]
    fn jede_ortsart_steht_in_der_probenliste() {
        let stelle = |ort: Ortsart| match ort {
            Ortsart::Lokal => 0,
            Ortsart::Fern => 1,
            Ortsart::Archiv { beschreibbar: true } => 2,
            Ortsart::Archiv {
                beschreibbar: false,
            } => 3,
        };
        let mut gesehen = [0usize; 4];
        for ort in JEDE_ORTSART {
            gesehen[stelle(ort)] += 1;
        }
        assert_eq!(gesehen, [1; 4]);
    }

    /// Jede Form des Editors, fuer die Proben.
    ///
    /// Die Vollstaendigkeit haelt
    /// [`jede_form_des_editors_steht_in_der_probenliste`] ueber die Varianten
    /// aus dem Quelltext und nicht die Feldbreite; ein Programmfeld
    /// `Editorform::ALLE` gibt es nicht, weil nur Proben ueber die Formen
    /// laufen.
    const JEDE_FORM: [Editorform; 5] = [
        Editorform::Text,
        Editorform::Aufgaben,
        Editorform::Geheimnisse,
        Editorform::Trenntext,
        Editorform::Quicknote,
    ];

    /// [`JEDE_FORM`] fuehrt jede Variante von [`Editorform`] genau einmal.
    #[test]
    fn jede_form_des_editors_steht_in_der_probenliste() {
        let quellen = quelldateien();
        let (_, inhalt) = quellen
            .iter()
            .find(|(pfad, _)| pfad == "krk-ui/src/kommandos/zulaessigkeit.rs")
            .expect("unter crates/ steht keine zulaessigkeit.rs");
        let varianten = varianten(inhalt, "Editorform");
        assert!(
            !varianten.is_empty(),
            "die Aufzaehlung ist nicht gefunden worden"
        );
        for name in &varianten {
            let zeilen = JEDE_FORM
                .iter()
                .filter(|form| format!("{form:?}") == *name)
                .count();
            assert_eq!(
                zeilen, 1,
                "Editorform::{name} steht {zeilen}-mal in JEDE_FORM"
            );
        }
        assert_eq!(varianten.len(), JEDE_FORM.len());
    }

    /// Die eine Lage ohne jedes Hindernis: kein Blatt, ein Ersthelfer, der
    /// nicht AppKit gehoert, und KRKs eigenes Schluesselfenster.
    ///
    /// Die Reihenfolge ist die von [`lage`], ohne den Fokus.
    const OHNE_HINDERNIS: (bool, bool, bool) = (false, false, true);

    /// Die sieben Lagen, in denen mindestens eine der drei aufhebbaren
    /// Bedingungen einen Befehl aufhaelt.
    ///
    /// Alle acht Wahrheitskombinationen aus Blattstand, Ersthelferbefund und
    /// Schluesselfenster **ausser** [`OHNE_HINDERNIS`]. Die Liste steht
    /// ausgeschrieben und nicht gerechnet, aus demselben Grund wie die Tafel:
    /// eine gerechnete Menge waere die Umsetzung ein zweites Mal.
    const HINDERNISSE: [(bool, bool, bool); 7] = [
        (false, false, false),
        (false, true, false),
        (false, true, true),
        (true, false, false),
        (true, false, true),
        (true, true, false),
        (true, true, true),
    ];

    #[test]
    fn jeder_stellvertreter_traegt_den_bereich_den_er_vertritt() {
        for (bereich, kommando) in STELLVERTRETER {
            assert_eq!(
                kommando.wirkungsbereich(),
                bereich,
                "{kommando:?} vertritt {bereich:?} nicht"
            );
            assert!(
                !immer_erreichbar(kommando),
                "{kommando:?} steht auf der Ausnahmeliste und taugt nicht als Stellvertreter"
            );
            assert!(
                !operationen::waehrend_blatt_erlaubt(kommando),
                "{kommando:?} kommt waehrend eines Blattes durch und taugt nicht als \
                 Stellvertreter"
            );
        }
    }

    /// Die ganze Regel auf einen Blick: jeder Wirkungsbereich mal sechs
    /// Fokuswerte mal zwei Blattstaende mal zwei Ersthelferbefunde mal zwei
    /// Schluesselfensterbefunde mal jede Form des Editors.
    ///
    /// **Die Zahl der Faelle steht nicht mehr im Namen, sondern wird
    /// gerechnet.** Sie stand bis zur Git-Runde auf 320 und ist mit dem
    /// sechsten Fokuswert falsch geworden; die Zusicherung am Ende haelt die
    /// gezaehlten Faelle gegen das Produkt der drei Aufzaehlungen, statt gegen
    /// eine Zahl im Quelltext.
    ///
    /// Die Tafel steht in der Form der Tafel aus [`super::super::fokus`], nur um
    /// drei Wahrheitswerte erweitert. Ein Achtel traegt die Zeilen des
    /// Fokusvorbehalts, die sieben uebrigen weisen jeden Befehl ab: ein Blatt
    /// haelt alles auf, was nicht waehrend eines Blattes erlaubt ist, ein
    /// Ersthelfer, der AppKit gehoert, ebenso, und ein fremdes
    /// Schluesselfenster ebenso. Dass die sieben Achtel wirklich leer sind und
    /// nicht bloss so aussehen, haengt an den Stellvertretern; die Probe
    /// darueber haelt ihre beiden Voraussetzungen fest.
    ///
    /// **Seit Schritt 3.3 der krkhome-Arbeit steht die Tafel ohne Sperre
    /// zweimal da**, einmal je Form des Editors. Die beiden unterscheiden sich
    /// allein in der Spalte `Editor` der drei Zeilen `Editortext`, `Eintraege`
    /// und `Aufgaben`; ausgeschrieben sind sie trotzdem beide, aus dem Grund
    /// oben.
    ///
    /// Die Pruefungen darunter zeigen einzelne Felder dieser Tafel mit ihrer
    /// Begruendung; die Tafel zeigt fuer die heutigen Zeilen und Spalten, dass
    /// keine fehlt, und fuer keine andere Zahl. **Die
    /// beiden Feldbreiten sichern das nicht**: `[[bool; 6]; N]` zwingt zu so
    /// vielen Zeilen zu je sechs Spalten, wie dort stehen, und sagt nichts
    /// darueber, welche Zeilen und welche Spalten. Ein weiterer Wirkungsbereich faellt an der Zaehlprobe
    /// `jeder_wirkungsbereich_hat_einen_stellvertreter` auf und ein siebter
    /// Fokuswert an der Zusicherung unter der Tafel, die die Spaltenzahl gegen
    /// `Fokus::ALLE.len()` haelt; keiner von beiden am Bau.
    #[test]
    fn die_tafel_aus_allen_faellen_geht_auf() {
        // Eine Zeile je Wirkungsbereich; die Spalten stehen in der Reihenfolge
        // von JEDER_FOKUS: Dateifenster, Leiste, Vorschau, Editor, Git,
        // Anderswo. Es ist dieselbe Tafel, die `fokus::wirkt` traegt, und sie
        // steht hier ausgeschrieben und nicht gerechnet: eine gerechnete
        // Erwartung waere die Umsetzung ein zweites Mal.
        //
        // **Die sechste Spalte steht von Hand da und faellt nicht aus `zip`
        // an**: `JEDER_FOKUS.into_iter().zip(zeile)` bricht bei der kuerzeren
        // Seite ab, und fuenfspaltige Zeilen liessen den sechsten Fokuswert
        // ungeprueft. Die Zusicherung unter der Tafel haelt die Spaltenzahl
        // gegen `Fokus::ALLE`.
        //
        // Die Zeilen stehen in der Reihenfolge von STELLVERTRETER.
        const IN_DER_TEXTFLAECHE: [[bool; 6]; 19] = [
            [true, false, false, false, false, false],
            [false, true, false, false, false, false],
            [true, false, true, true, false, false],
            [false, false, false, true, false, false],
            // Editortext
            [false, false, false, true, false, false],
            // Eintraege
            [false, false, false, false, false, false],
            // Aufgaben
            [false, false, false, false, false, false],
            // Geheimnisse: ohne `pin_aenderbar` nirgends
            [false, false, false, false, false, false],
            // Quicknote: in keiner Form dieser Tafel
            [false, false, false, false, false, false],
            [true, false, true, false, false, false],
            [true, true, true, false, true, false],
            [false, false, true, false, false, false],
            // Bildfolge: ohne stehende Bildfolge nirgends
            [false, false, false, false, false, false],
            [true, true, true, true, true, true],
            // Eintragsdatei: ohne `eintragsdatei` nirgends
            [false, false, false, false, false, false],
            // Trenntext: allein in der Tabelle einer CSV
            [false, false, false, false, false, false],
            // Csv: ohne `csv` nirgends
            [false, false, false, false, false, false],
            // Notiztext: ohne `protokolldatei` nirgends
            [false, false, false, false, false, false],
            // Geheimnistabelle: allein in der Tabelle der Geheimnisse
            [false, false, false, false, false, false],
        ];
        const IN_DER_AUFGABENTABELLE: [[bool; 6]; 19] = [
            [true, false, false, false, false, false],
            [false, true, false, false, false, false],
            [true, false, true, true, false, false],
            [false, false, false, true, false, false],
            // Editortext
            [false, false, false, false, false, false],
            // Eintraege
            [false, false, false, true, false, false],
            // Aufgaben
            [false, false, false, true, false, false],
            // Geheimnisse: ohne `pin_aenderbar` nirgends
            [false, false, false, false, false, false],
            // Quicknote: in keiner Form dieser Tafel
            [false, false, false, false, false, false],
            [true, false, true, false, false, false],
            [true, true, true, false, true, false],
            [false, false, true, false, false, false],
            // Bildfolge: ohne stehende Bildfolge nirgends
            [false, false, false, false, false, false],
            [true, true, true, true, true, true],
            // Eintragsdatei: ohne `eintragsdatei` nirgends
            [false, false, false, false, false, false],
            // Trenntext: allein in der Tabelle einer CSV
            [false, false, false, false, false, false],
            // Csv: ohne `csv` nirgends
            [false, false, false, false, false, false],
            // Notiztext: in keiner Tabellenform
            [false, false, false, false, false, false],
            // Geheimnistabelle: allein in der Tabelle der Geheimnisse
            [false, false, false, false, false, false],
        ];
        // Wie die Aufgabentabelle, nur ohne die Zeile `Aufgaben`: die
        // Geheimnistabelle traegt keine Kaestchen.
        const IN_DER_GEHEIMNISTABELLE: [[bool; 6]; 19] = [
            [true, false, false, false, false, false],
            [false, true, false, false, false, false],
            [true, false, true, true, false, false],
            [false, false, false, true, false, false],
            // Editortext
            [false, false, false, false, false, false],
            // Eintraege
            [false, false, false, true, false, false],
            // Aufgaben
            [false, false, false, false, false, false],
            // Geheimnisse: ohne `pin_aenderbar` nirgends
            [false, false, false, false, false, false],
            // Quicknote: in keiner Form dieser Tafel
            [false, false, false, false, false, false],
            [true, false, true, false, false, false],
            [true, true, true, false, true, false],
            [false, false, true, false, false, false],
            // Bildfolge: ohne stehende Bildfolge nirgends
            [false, false, false, false, false, false],
            [true, true, true, true, true, true],
            // Eintragsdatei: ohne `eintragsdatei` nirgends
            [false, false, false, false, false, false],
            // Trenntext: allein in der Tabelle einer CSV
            [false, false, false, false, false, false],
            // Csv: ohne `csv` nirgends
            [false, false, false, false, false, false],
            // Notiztext: in keiner Tabellenform
            [false, false, false, false, false, false],
            // Geheimnistabelle: allein in der Tabelle der Geheimnisse
            [false, false, false, true, false, false],
        ];
        // Wie die Textflaeche, nur dass jede Zeile, die an der Datei darunter
        // arbeitet, ueberall nein sagt und allein die Zeile `Quicknote` mit
        // dem Fokus im Editor ja (Schritt 2 des Plans der Quicknote,
        // Entscheidung 7).
        const IN_DER_QUICKNOTE: [[bool; 6]; 19] = [
            [true, false, false, false, false, false],
            [false, true, false, false, false, false],
            [true, false, true, true, false, false],
            // Editor: Sichern, Schliessen, Ansicht nirgends
            [false, false, false, false, false, false],
            // Editortext
            [false, false, false, false, false, false],
            // Eintraege
            [false, false, false, false, false, false],
            // Aufgaben
            [false, false, false, false, false, false],
            // Geheimnisse: ohne `pin_aenderbar` ohnehin nirgends
            [false, false, false, false, false, false],
            // Quicknote: allein hier, mit dem Fokus im Editor
            [false, false, false, true, false, false],
            [true, false, true, false, false, false],
            [true, true, true, false, true, false],
            [false, false, true, false, false, false],
            // Bildfolge: ohne stehende Bildfolge nirgends
            [false, false, false, false, false, false],
            [true, true, true, true, true, true],
            // Eintragsdatei: ohne `eintragsdatei` nirgends
            [false, false, false, false, false, false],
            // Trenntext: allein in der Tabelle einer CSV
            [false, false, false, false, false, false],
            // Csv: ohne `csv` nirgends
            [false, false, false, false, false, false],
            // Notiztext: hier immer, mit dem Fokus im Editor
            [false, false, false, true, false, false],
            // Geheimnistabelle: allein in der Tabelle der Geheimnisse
            [false, false, false, false, false, false],
        ];
        // Wie die Geheimnistabelle, dazu die Zeile `Trenntext`: die Befehle allein
        // der Tabelle einer CSV wirken hier und sonst nirgends (E14 des Plans
        // der CSV-Tabelle). Die Zeile `Csv` bleibt ohne `csv` leer.
        const IN_DER_TRENNTEXTTABELLE: [[bool; 6]; 19] = [
            [true, false, false, false, false, false],
            [false, true, false, false, false, false],
            [true, false, true, true, false, false],
            [false, false, false, true, false, false],
            // Editortext
            [false, false, false, false, false, false],
            // Eintraege
            [false, false, false, true, false, false],
            // Aufgaben
            [false, false, false, false, false, false],
            // Geheimnisse: ohne `pin_aenderbar` nirgends
            [false, false, false, false, false, false],
            // Quicknote: in keiner Form dieser Tafel
            [false, false, false, false, false, false],
            [true, false, true, false, false, false],
            [true, true, true, false, true, false],
            [false, false, true, false, false, false],
            // Bildfolge: ohne stehende Bildfolge nirgends
            [false, false, false, false, false, false],
            [true, true, true, true, true, true],
            // Eintragsdatei: ohne `eintragsdatei` nirgends
            [false, false, false, false, false, false],
            // Trenntext: allein hier, mit dem Fokus im Editor
            [false, false, false, true, false, false],
            // Csv: ohne `csv` nirgends
            [false, false, false, false, false, false],
            // Notiztext: in keiner Tabellenform
            [false, false, false, false, false, false],
            // Geheimnistabelle: allein in der Tabelle der Geheimnisse
            [false, false, false, false, false, false],
        ];
        const ALLES_ABGEWIESEN: [[bool; 6]; 19] = [[false; 6]; 19];

        // Je Form die Tafel ohne Sperre. Ein `match` und keine Liste, damit
        // eine weitere Form den Bau hier anhaelt.
        let ohne_sperre = |form: Editorform| match form {
            Editorform::Text => IN_DER_TEXTFLAECHE,
            Editorform::Aufgaben => IN_DER_AUFGABENTABELLE,
            Editorform::Geheimnisse => IN_DER_GEHEIMNISTABELLE,
            // Die Tabelle einer CSV antwortet wie die Geheimnistabelle:
            // Zeilenbefehle und Verschieben ja, Kaestchen und
            // Textflaeche nein (E13 des Plans der CSV-Tabelle), und dazu ihre
            // eigenen Befehle (E14).
            Editorform::Trenntext => IN_DER_TRENNTEXTTABELLE,
            Editorform::Quicknote => IN_DER_QUICKNOTE,
        };

        let mut geprueft = 0usize;
        let mut achtel_zahl = 0usize;
        for form in JEDE_FORM {
            // blatt_steht, ersthelfer_gehoert_appkit,
            // schluesselfenster_gehoert_krk, und welches Achtel gilt.
            let achtel: [(bool, bool, bool, [[bool; 6]; 19]); 8] = [
                (false, false, true, ohne_sperre(form)),
                (false, false, false, ALLES_ABGEWIESEN),
                (false, true, true, ALLES_ABGEWIESEN),
                (false, true, false, ALLES_ABGEWIESEN),
                (true, false, true, ALLES_ABGEWIESEN),
                (true, false, false, ALLES_ABGEWIESEN),
                (true, true, true, ALLES_ABGEWIESEN),
                (true, true, false, ALLES_ABGEWIESEN),
            ];
            achtel_zahl = achtel.len();
            for (blatt, ersthelfer, schluessel, tafel) in achtel {
                for ((_, kommando), zeile) in STELLVERTRETER.into_iter().zip(tafel) {
                    assert_eq!(
                        zeile.len(),
                        Fokus::ALLE.len(),
                        "die Zeile {kommando:?} hat nicht so viele Spalten wie Fokus::ALLE \
                         Werte fuehrt"
                    );
                    for (fokus, erwartet) in JEDER_FOKUS.into_iter().zip(zeile) {
                        assert_eq!(
                            zulaessig(
                                kommando,
                                lage_in(blatt, ersthelfer, schluessel, fokus, form)
                            ),
                            erwartet,
                            "{kommando:?} bei blatt={blatt} ersthelfer={ersthelfer} \
                             schluessel={schluessel} in {fokus:?} und {form:?}"
                        );
                        geprueft += 1;
                    }
                }
            }
        }
        assert_eq!(
            geprueft,
            JEDE_FORM.len() * achtel_zahl * STELLVERTRETER.len() * Fokus::ALLE.len(),
            "die Tafel deckt nicht jeden Fall ab"
        );
    }

    /// Jede Lage, die die Regel unterscheidet: jeder Fokus, jede Form, alle
    /// acht Achtel aus Blattstand, Ersthelferbefund und Schluesselfenster und
    /// beide Werte von `pin_aenderbar`, von `eintragsdatei`, von `csv`, von
    /// `protokolldatei` und von `bildfolge` und jede Art Ort aus
    /// [`JEDE_ORTSART`].
    ///
    /// **Die zweite Dimension von `bildfolge` und die Arten Ort stehen von
    /// Hand da**: das Literal in [`lage_in`] zwingt nur zu einem Wert, und eine
    /// Schleife ueber beide ergaenzt niemand von selbst.
    fn jede_lage() -> Vec<Lage> {
        let mut lagen = Vec::new();
        for fokus in JEDER_FOKUS {
            for form in JEDE_FORM {
                for (blatt, appkit, krk) in HINDERNISSE.into_iter().chain([OHNE_HINDERNIS]) {
                    for pin_aenderbar in [false, true] {
                        for eintragsdatei in [false, true] {
                            for csv in [false, true] {
                                for protokolldatei in [false, true] {
                                    for bildfolge in [false, true] {
                                        for aktiv_ort in JEDE_ORTSART {
                                            lagen.push(Lage {
                                                pin_aenderbar,
                                                eintragsdatei,
                                                csv,
                                                protokolldatei,
                                                bildfolge,
                                                aktiv_ort,
                                                ..lage_in(blatt, appkit, krk, fokus, form)
                                            });
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        lagen
    }

    /// Eine Verengung ist in keiner Lage ohne ihren weiteren Bereich
    /// zulaessig: wo die engere Funktion zulaessig ist, ist es die weitere
    /// auch (Entscheid
    /// `260929-1423_*_wie-teilen-zwei-funktionen-eine-kombination-wenn-die-eine-nur-bei-stehender-bildfolge-wirkt.md`).
    ///
    /// Laeuft ueber jedes Paar aus `KENNUNGEN` und nicht allein ueber die
    /// Stellvertreter, damit die Ausnahmelisten mitgeprueft sind: stuende ein
    /// Befehl der Bildfolge auf `immer_erreichbar` oder
    /// `waehrend_blatt_erlaubt` und sein weiterer nicht, waere er waehrend
    /// eines Blattes zulaessig und jener nicht. Zwei Absicherungen gegen einen
    /// leeren Lauf: mindestens ein Paar, und mindestens eine Lage, in der die
    /// engere zulaessig ist.
    ///
    /// **Seit den sftp-Ordnern gilt die Aussage fuer die Bereiche und nicht
    /// fuer den Ortsbedarf.** Ein weiterer Befehl, den an einem fernen Ort
    /// allein sein eigener Ortsbedarf anhaelt — etwa das Umschalten der tiefen
    /// Suche neben „Eintrag hinzufügen“ —, wird an derselben Lage mit lokalem
    /// Ort gefragt. Was die Probe damit nicht mehr sieht: eine engere
    /// Funktion, die am fernen Ort durchkommt, waehrend ihre weitere dort
    /// ausgegraut ist. Unter den ausgelieferten Teilungen trifft das allein
    /// `return` mit „Zum angezeigten Bild springen“ und „Mit dem
    /// Standardprogramm öffnen“, und dort nur in einer Lage, die der Betrieb
    /// nicht kennt: an einem fernen Ort steht keine Bildfolge
    /// (`Anwendungsdelegierter::bildfolge_steht`).
    #[test]
    fn eine_verengung_ist_nie_ohne_ihren_weiteren_bereich_zulaessig() {
        let lagen = jede_lage();
        let mut paare = 0usize;
        let mut engere_zulaessig = 0usize;
        for (eine, _) in Kommando::KENNUNGEN {
            for (andere, _) in Kommando::KENNUNGEN {
                if !eine.wirkungsbereich().verengt(andere.wirkungsbereich()) {
                    continue;
                }
                paare += 1;
                for &lage in &lagen {
                    if zulaessig(eine, lage) {
                        engere_zulaessig += 1;
                        // Der Ortsbedarf ist eine Eigenschaft des einzelnen
                        // Befehls und nicht seines Bereichs: haelt allein er
                        // den weiteren am fernen Ort an, sagt das ueber die
                        // Verengung der Bereiche nichts. Gefragt wird dann an
                        // derselben Lage mit lokalem Ort, und dort muss der
                        // weitere zulaessig sein wie vor den sftp-Ordnern.
                        let ohne_ort = Lage {
                            aktiv_ort: Ortsart::Lokal,
                            ..lage
                        };
                        assert!(
                            zulaessig(andere, lage) || zulaessig(andere, ohne_ort),
                            "{eine:?} verengt {andere:?} und ist ohne ihn zulaessig in {lage:?}"
                        );
                    }
                }
            }
        }
        assert!(
            paare > 0,
            "kein Paar verengt einander; die Probe prueft nichts"
        );
        assert!(
            engere_zulaessig > 0,
            "die engere ist in keiner Lage zulaessig; jede_lage fuehrt `bildfolge` nicht"
        );
    }

    /// C3.1, C3.4 und C4 des Spec der Bildfolge: mit stehender Bildfolge und
    /// dem Fokus in der Dateiliste waehlt `cmd+up` „Voriges Bild“ und `return`
    /// den Sprung, ohne Bildfolge die bisherigen Befehle, und mit dem Fokus in
    /// der Vorschau ist keiner der beiden zulaessig.
    #[test]
    fn die_bildfolge_geht_vor_und_wirkt_allein_in_der_dateiliste() {
        let (blatt, appkit, krk) = OHNE_HINDERNIS;
        let in_der_liste = lage(blatt, appkit, krk, Fokus::Dateifenster);
        let mit_folge = Lage {
            bildfolge: true,
            ..in_der_liste
        };
        for (engere, weitere) in [
            (Kommando::BildZurueck, Kommando::OrdnerAufwaerts),
            (Kommando::ZumBild, Kommando::MitStandardprogrammOeffnen),
        ] {
            assert_eq!(waehlen(engere, weitere, mit_folge), engere);
            assert_eq!(waehlen(engere, weitere, in_der_liste), weitere);
            for fokus in [Fokus::Vorschau, Fokus::Editor, Fokus::Leiste] {
                let anderswo = Lage { fokus, ..mit_folge };
                assert!(!zulaessig(engere, anderswo), "{engere:?} in {fokus:?}");
                assert!(!zulaessig(weitere, anderswo), "{weitere:?} in {fokus:?}");
            }
        }
        assert!(zulaessig(Kommando::BildVor, mit_folge));
        assert!(!zulaessig(Kommando::BildVor, in_der_liste));
    }

    /// Zwei Kommandos, deren Wirkungsbereiche einander nach dem Kern
    /// ausschliessen, sind in keiner Lage zugleich zulaessig.
    ///
    /// **Sie haelt die Seiten des Kerns gegen die wirkliche Regel**
    /// (Entscheid `260926-2308_*_duerfen-zwei-funktionen-desselben-zustellers-eine-kombination-tragen-wenn-ihre-wirkungsbereiche-einander-ausschliessen.md`):
    /// `Wirkungsbereich::seite` ist eine grobe Einteilung im Kern, die
    /// Zulaessigkeit steht hier. Laeuft ueber jedes gebaute Kommando und nicht
    /// allein ueber die Stellvertreter, damit auch ein Befehl der
    /// Ausnahmelisten mitgeprueft ist; die Probe ist damit vom Tag an gehalten,
    /// an dem ein neuer Wirkungsbereich oder ein neuer Fokuswert dazukommt.
    #[test]
    fn einander_ausschliessende_bereiche_sind_nie_zugleich_zulaessig() {
        let lagen = jede_lage();
        let mut paare = 0usize;
        for (eine, _) in Kommando::KENNUNGEN {
            for (andere, _) in Kommando::KENNUNGEN {
                if !eine
                    .wirkungsbereich()
                    .schliesst_aus(andere.wirkungsbereich())
                {
                    continue;
                }
                paare += 1;
                for &lage in &lagen {
                    assert!(
                        !(zulaessig(eine, lage) && zulaessig(andere, lage)),
                        "{eine:?} und {andere:?} schliessen einander nach dem Kern aus und \
                         sind zugleich zulaessig in {lage:?}"
                    );
                }
            }
        }
        assert!(
            paare > 0,
            "kein Paar schliesst einander aus; die Probe prueft nichts"
        );
    }

    /// Die Wahl zwischen zwei Kommandos einer geteilten Kombination: ist die
    /// erste zulaessig, bleibt sie; ist allein die zweite zulaessig, gilt die
    /// zweite; ist keine zulaessig, bleibt die erste.
    #[test]
    fn waehlen_nimmt_die_zulaessige_der_beiden() {
        let lagen = jede_lage();
        let mut zweite_gewaehlt = 0usize;
        for (eine_seite, erste) in STELLVERTRETER {
            for (andere_seite, zweite) in STELLVERTRETER {
                if !eine_seite.schliesst_aus(andere_seite) {
                    continue;
                }
                for &lage in &lagen {
                    let gewaehlt = waehlen(erste, zweite, lage);
                    if zulaessig(erste, lage) {
                        assert_eq!(gewaehlt, erste, "{erste:?}/{zweite:?} in {lage:?}");
                    } else if zulaessig(zweite, lage) {
                        assert_eq!(gewaehlt, zweite, "{erste:?}/{zweite:?} in {lage:?}");
                        zweite_gewaehlt += 1;
                    } else {
                        assert_eq!(gewaehlt, erste, "{erste:?}/{zweite:?} in {lage:?}");
                    }
                }
            }
        }
        assert!(zweite_gewaehlt > 0, "die zweite ist nie gewaehlt worden");
        // Der Fall dieser Arbeit, ausgeschrieben: `cmd+1` sortiert mit dem
        // Fokus im Dateifenster nach Name und sichert im Editor.
        let (blatt, appkit, krk) = OHNE_HINDERNIS;
        assert_eq!(
            waehlen(
                Kommando::SortierungName,
                Kommando::EditorSichern,
                lage(blatt, appkit, krk, Fokus::Dateifenster)
            ),
            Kommando::SortierungName
        );
        assert_eq!(
            waehlen(
                Kommando::SortierungName,
                Kommando::EditorSichern,
                lage(blatt, appkit, krk, Fokus::Editor)
            ),
            Kommando::EditorSichern
        );
    }

    /// Mit dem Fokus im Editor ist ein Befehl des Dateifensters unzulaessig.
    ///
    /// Der Bestandteil (3) allein, ohne Blatt und ohne Textfeld:
    /// [`Kommando::Oeffnen`] liegt auf `right`, und mit der Schreibmarke im
    /// Editor soll die Taste die Schreibmarke bewegen und in keinen Ordner
    /// einsteigen.
    #[test]
    fn ein_befehl_des_dateifensters_wirkt_im_editor_nicht() {
        assert!(!zulaessig(
            Kommando::Oeffnen,
            lage(false, false, true, Fokus::Editor)
        ));
        assert!(zulaessig(
            Kommando::Oeffnen,
            lage(false, false, true, Fokus::Dateifenster)
        ));
    }

    /// Beim Umbenennen direkt in der Liste ist derselbe Befehl unzulaessig,
    /// obwohl kein Blatt steht und der Fokus im Dateifenster liegt.
    ///
    /// **Der Fall, um dessentwillen die Regel den Bestandteil (2) hat.** Der
    /// Feldeditor der Namensspalte haelt den Ersthelferrang, es steht kein
    /// Blatt, und `Anwendungsdelegierter::fokus` antwortet `Dateifenster`. Ohne
    /// Bestandteil (2) waere hier jeder Befehl des Dateifensters freigegeben.
    #[test]
    fn beim_umbenennen_in_der_liste_wirkt_kein_befehl_des_dateifensters() {
        let umbenennung = lage(false, true, true, Fokus::Dateifenster);
        for kommando in [
            Kommando::Oeffnen,
            Kommando::AuswahlHoch,
            Kommando::AuswahlRunter,
            Kommando::MarkierungUmschalten,
            Kommando::FensterWechseln,
        ] {
            assert!(
                !zulaessig(kommando, umbenennung),
                "{kommando:?} kommt waehrend einer Umbenennung in der Liste durch"
            );
        }
    }

    /// Vor einem fremden Schluesselfenster wirkt auch ein fensterweiter Befehl
    /// nicht (C5.6).
    ///
    /// **Die eine Probe, die den Unterschied zwischen der Regel der Runde 7 und
    /// der dieser Runde zeigt.** Vor einem fremden Fenster antwortet
    /// `Anwendungsdelegierter::fokus` schon vorher [`Fokus::Anderswo`], und
    /// damit weist Bestandteil (3) jeden Befehl ab, dessen Wirkungsbereich ein
    /// Bereich ist. Uebrig bleibt allein die Zeile `Ueberall`, fuer die
    /// [`fokus::wirkt`](super::super::fokus::wirkt) in jedem Fokus ja sagt;
    /// dort und nur dort faellt der vierte Bestandteil ueberhaupt an. Ohne
    /// diese Probe zeigte keine der uebrigen ihn.
    ///
    /// Der Stellvertreter ist [`Kommando::LeisteUmschalten`], derselbe, den die
    /// Tafel fuer `Ueberall` fuehrt: er traegt den Bereich und steht nicht auf
    /// der Ausnahmeliste. Die zweite Zusicherung haelt fest, dass die neue
    /// Bedingung nichts anderes wegnimmt: vor KRKs eigenem Schluesselfenster
    /// kommt derselbe Befehl in jedem Fokus durch.
    #[test]
    fn vor_einem_fremden_schluesselfenster_wirkt_kein_fensterweiter_befehl() {
        let kommando = Kommando::LeisteUmschalten;
        assert_eq!(kommando.wirkungsbereich(), Wirkungsbereich::Ueberall);
        assert!(!immer_erreichbar(kommando));

        for fokus in JEDER_FOKUS {
            assert!(
                !zulaessig(kommando, lage(false, false, false, fokus)),
                "{kommando:?} kommt vor einem fremden Schluesselfenster in {fokus:?} durch"
            );
            assert!(
                zulaessig(kommando, lage(false, false, true, fokus)),
                "{kommando:?} kommt vor KRKs eigenem Schluesselfenster in {fokus:?} nicht durch"
            );
        }
    }

    /// Ohne Schluesselfenster kommt `fenster_einblenden` durch.
    ///
    /// **Der Rueckweg, und das Gegenstueck zu
    /// [`vor_einem_fremden_schluesselfenster_wirkt_kein_fensterweiter_befehl`].**
    /// Nach Shift+Cmd+W ist das Fenster ausgeordnet, `keyWindow()` liefert
    /// nichts, und die Lage traegt darum denselben Wert wie vor einem fremden
    /// Fenster. Bestandteil (4) wiese Cmd+N damit ab, und der Nutzer kaeme an
    /// sein Fenster nur noch ueber das Dock-Symbol
    /// (`issues/260813-1258_*_fenster-einblenden-ist-nach-dem-schliessen-des-fensters-nicht-mehr-erreichbar.md`).
    ///
    /// Die erste Zusicherung nennt den Weg, ueber den der Befehl durchkommt:
    /// ohne die Ausnahmeliste bliebe die Schleife darunter rot, und mit einem
    /// engeren Wirkungsbereich waere sie es ebenfalls.
    #[test]
    fn ohne_schluesselfenster_kommt_fenster_einblenden_durch() {
        let kommando = Kommando::FensterEinblenden;
        assert!(immer_erreichbar(kommando));
        assert_eq!(kommando.wirkungsbereich(), Wirkungsbereich::Ueberall);

        for fokus in JEDER_FOKUS {
            assert!(
                zulaessig(kommando, lage(false, false, false, fokus)),
                "{kommando:?} kommt ohne Schluesselfenster in {fokus:?} nicht durch"
            );
        }
    }

    /// `beenden` und `fenster_schliessen` bleiben in jeder Lage erreichbar.
    ///
    /// Die Pruefung der Ausnahmeliste und zugleich ihre Herleitung: heute
    /// erreichen beide Befehle waehrend einer Umbenennung und waehrend eines
    /// Blattes ihr Ziel ueber den Menueeintrag, und die neue Regel naehme ihnen
    /// das ohne Ausnahme weg.
    ///
    /// **Der vierte Bestandteil steht seit der Runde 8 mit in der Schleife**,
    /// und die Probe haelt damit die Wahl aus
    /// `decisions/260813-1110_*_hebt-die-ausnahmeliste-auch-die-neue-schluesselfensterfrage-auf.md`
    /// fest: `beenden` kommt auch vor einem fremden Schluesselfenster durch,
    /// also beendet Cmd+Q die Anwendung, waehrend der Ueber-Dialog steht.
    /// Ohne diese Zeile waere der Weg lautlos weg.
    #[test]
    fn die_ausnahmeliste_kommt_durch_blatt_und_textfeld() {
        for kommando in [Kommando::Beenden, Kommando::FensterSchliessen] {
            assert!(immer_erreichbar(kommando));
            for fokus in JEDER_FOKUS {
                for (blatt, ersthelfer, schluessel) in HINDERNISSE {
                    assert!(
                        zulaessig(kommando, lage(blatt, ersthelfer, schluessel, fokus)),
                        "{kommando:?} kommt bei blatt={blatt} ersthelfer={ersthelfer} \
                         schluessel={schluessel} in {fokus:?} nicht durch"
                    );
                }
            }
        }
    }

    /// Die Ausnahmeliste hebt den Fokusvorbehalt **nicht** auf.
    ///
    /// **Was die Zusage genau sagt:** fuer einen Befehl auf der Liste
    /// entscheidet allein der dritte Bestandteil, und zwar in jeder Lage. Die
    /// Erwartung steht deshalb als [`fokus::wirkt`](super::super::fokus::wirkt)
    /// da und nicht als `true`.
    ///
    /// **Warum sie so und nicht mit einem Gegenbeispiel geprueft ist:** die
    /// Liste geht ueber [`Kommando`], und alle drei heutigen Eintraege tragen
    /// `Wirkungsbereich::Ueberall`, fuer das `wirkt` in jedem Fokus ja sagt. Ein
    /// Befehl mit einem engeren Bereich laesst sich nicht dazuerfinden. Traegt
    /// ein kuenftiger weiterer Eintrag einen engeren Bereich, faellt der
    /// Unterschied an, und diese Probe misst ihn dann; heute haelt sie fest,
    /// dass die Rechnung ihn ueberhaupt stellt.
    #[test]
    fn die_ausnahmeliste_hebt_den_fokusvorbehalt_nicht_auf() {
        for kommando in Kommando::KENNUNGEN.map(|(kommando, _)| kommando) {
            if !immer_erreichbar(kommando) {
                continue;
            }
            for fokus in JEDER_FOKUS {
                for (blatt, ersthelfer, schluessel) in
                    HINDERNISSE.into_iter().chain([OHNE_HINDERNIS])
                {
                    assert_eq!(
                        zulaessig(kommando, lage(blatt, ersthelfer, schluessel, fokus)),
                        fokus::wirkt(kommando.wirkungsbereich(), fokus),
                        "{kommando:?} bei blatt={blatt} ersthelfer={ersthelfer} \
                         schluessel={schluessel} in {fokus:?} haengt nicht allein am \
                         Wirkungsbereich"
                    );
                }
            }
        }
    }

    /// Waehrend eines Blattes kommt der Abbruch durch, und sonst nur die
    /// Ausnahmeliste.
    ///
    /// Der Durchgang geht ueber **alle** Kommandos und nicht ueber eine zweite
    /// Liste: die Zusage aus C2.7 handelt von jedem Eintrag des Menues.
    #[test]
    fn waehrend_eines_blattes_kommt_allein_der_abbruch_und_die_ausnahmeliste_durch() {
        let blatt = lage(true, false, true, Fokus::Anderswo);
        for kommando in Kommando::KENNUNGEN.map(|(kommando, _)| kommando) {
            let erwartet =
                operationen::waehrend_blatt_erlaubt(kommando) || immer_erreichbar(kommando);
            assert_eq!(
                zulaessig(kommando, blatt),
                erwartet,
                "{kommando:?} verhaelt sich waehrend eines Blattes anders als zugesagt"
            );
        }
    }

    /// Waehrend eines Blattes kommen genau diese vier durch, ausgeschrieben.
    ///
    /// **Die Zahl vier ist in diesem Baum bisher Prosa gewesen, und sie ist
    /// vier Prosastellen falsch geraten.** Die Nachbarin darueber prueft
    /// `zulaessig` gegen `waehrend_blatt_erlaubt(k) || immer_erreichbar(k)`,
    /// also gegen die beiden Quellen selbst; sie haelt, dass die Zusammenrechnung
    /// stimmt, und sagt nichts darueber, **wie viele** Kommandos das sind. Wer
    /// einen fuenften auf die Ausnahmeliste setzt, sieht sie gruen bleiben.
    ///
    /// Diese Probe schreibt die Liste aus. Sie ist damit die eine Stelle, an
    /// der die Zahl gemessen und nicht behauptet steht, und jede Prosastelle,
    /// die von „vier" spricht, hat hier ihren Beleg
    /// (`issues/260817-1302_*_zwei-weitere-stellen-tragen-die-verkuerzte-blattsperre-*.md`,
    /// `issues/260817-1419_*_ein-vierter-traeger-der-verkuerzten-blattsperre-*.md`).
    ///
    /// **Sie wird rot, wenn die Liste waechst oder schrumpft**, und der
    /// Fehlschlag nennt die Kommandos beim Namen statt einer Zahl. Sie ist
    /// ausdruecklich **keine** Aufruferzaehlung, die man durch Streichen eines
    /// Fragers wieder gruen bekommt: ein neuer Eintrag ist eine Erweiterung der
    /// Zulaessigkeit, und der Weg ins Gruene ist, ihn hier einzutragen und die
    /// Prosastellen mitzuziehen, die die Zahl nennen. Genau dieses Mitziehen ist
    /// viermal unterblieben.
    ///
    /// Der Fokus steht auf [`Fokus::Anderswo`], damit allein die Lage
    /// entscheidet: alle vier tragen `Wirkungsbereich::Ueberall`, und ein
    /// Kommando, das das eines Tages nicht mehr taete, faellt hier heraus und
    /// meldet sich.
    ///
    /// Die Zahl steht als eigene Zusicherung vor der Mitgliedschaft, in der
    /// Bauform von [`die_ausnahmeliste_fuehrt_dieselben_drei_befehle_wie_vor_dieser_runde`]
    /// darunter: die Laenge schliesst einen fuenften aus, die vier
    /// Zusicherungen darunter das Verschwinden eines der bekannten. Verglichen
    /// wird nicht mit einer festen Reihenfolge, denn die waere die von
    /// `Kommando::KENNUNGEN` und sagt ueber die Zulaessigkeit nichts.
    ///
    /// **Seit der Runde 22 steht der zweite Eingang daneben**: die Dateiablage
    /// ist kein Kommando und kommt in `KENNUNGEN` nicht vor, also haelt die
    /// Zaehlung sie nicht. Die letzte Zusicherung fragt sie deshalb eigens und
    /// erwartet die Abweisung (C4.2): die Liste bleibt bei vier. Das Einfuegen
    /// der Runde 21 erweitert sie nicht (C3.2): es geht durch denselben
    /// Eingang, und die Abweisung gilt ihm mit.
    #[test]
    fn waehrend_eines_blattes_kommen_genau_diese_vier_durch() {
        let blatt = lage(true, false, true, Fokus::Anderswo);
        assert!(
            !dateiablage_zulaessig(blatt),
            "die Dateiablage kommt waehrend eines Blattes durch"
        );
        assert!(
            !dateiablage_zulaessig(lage(true, false, true, Fokus::Dateifenster)),
            "die Dateiablage kommt waehrend eines Blattes mit dem Fokus im Dateifenster durch"
        );
        let durchgelassen: Vec<Kommando> = Kommando::KENNUNGEN
            .into_iter()
            .map(|(kommando, _)| kommando)
            .filter(|kommando| zulaessig(*kommando, blatt))
            .collect();

        assert_eq!(
            durchgelassen.len(),
            4,
            "waehrend eines Blattes kommen nicht mehr vier Kommandos durch, sondern \
             {durchgelassen:?}; wer die Liste aendert, zieht die Prosastellen mit, \
             die ihre Laenge nennen"
        );
        for kommando in [
            Kommando::Abbrechen,
            Kommando::Beenden,
            Kommando::FensterSchliessen,
            Kommando::FensterEinblenden,
        ] {
            assert!(
                durchgelassen.contains(&kommando),
                "{kommando:?} kommt waehrend eines Blattes nicht mehr durch"
            );
        }
        // C2.11 der Runde 23: die beiden Befehle des Git-Bereichs sind bei
        // stehendem Blatt abgewiesen. Sie tragen `Wirkungsbereich::Ueberall`
        // wie die fuenf anderen Bereichsumschalter und die vier anderen
        // Fokusbefehle, und `immer_erreichbar` ist fuer sie ausdruecklich
        // **nicht** gewachsen: ein Bereich, der sich hinter einer stehenden
        // Rueckfrage ein- und ausblenden liesse, waere die Ausnahme ohne Grund.
        for kommando in [Kommando::GitBereichUmschalten, Kommando::FokusGit] {
            assert!(
                !durchgelassen.contains(&kommando),
                "{kommando:?} kommt waehrend eines Blattes durch"
            );
        }
    }

    /// Steht die Schreibmarke im Textfeld eines Blattes, ist auch der Abbruch
    /// abgewiesen.
    ///
    /// Die zweite Haelfte von C2.7: `esc` erreicht dann AppKit wie heute und
    /// schliesst das Blatt ueber dessen eigene Abbruchschaltflaeche.
    ///
    /// **An dieser Abweisung haengt jedes Blatt mit Textfeld.** Sein Feld
    /// haelt den Ersthelferrang und ist in `ersthelfer_gehoert_appkit`
    /// **nicht** als Ausnahme angemeldet, also meldet die Lage hier `true`,
    /// der Abbruch ist abgewiesen, und `esc` geht unveraendert an AppKit. Erst
    /// dadurch kommt `cancelOperation:` beim Waechter des Blattes an und
    /// schliesst es. Waere diese zweite Zusicherung eines Tages `true`,
    /// schluckte KRK die Taste, und das Blatt bliebe stehen; die Kette steht im
    /// Modulkopf von `appkit/blaetter/mod.rs`.
    #[test]
    fn im_textfeld_eines_blattes_ist_auch_der_abbruch_abgewiesen() {
        assert!(zulaessig(
            Kommando::Abbrechen,
            lage(true, false, true, Fokus::Anderswo)
        ));
        assert!(!zulaessig(
            Kommando::Abbrechen,
            lage(true, true, true, Fokus::Anderswo)
        ));
    }

    /// Steht ein Blatt, kommt der Notizordner nicht durch; ohne Blatt kommt er
    /// aus jedem Fokuswert.
    ///
    /// **Keine Luecke, sondern die Regel.** Der Notizordner steht weder auf der
    /// Ausnahmeliste noch unter
    /// [`operationen::waehrend_blatt_erlaubt`](super::operationen::waehrend_blatt_erlaubt),
    /// und C1 des Spec
    /// `260926-0007_*_spec-f2-oeffnet-krkhome-mit-notizen-aufgaben-geheimnissen.md`
    /// sagt genau das zu: der Befehl wirkt aus jedem Fokuswert heraus und, wie
    /// jeder andere Befehl, nicht, solange ein Blatt steht.
    ///
    /// Die drei Zusicherungen ueber der Schleife nennen die Herleitung, damit
    /// ein Fehlschlag sagt, **welche** der drei Voraussetzungen gewichen ist.
    /// Die Schleife selbst haelt daneben die Gegenrichtung fest: ohne Blatt
    /// wirkt der Befehl aus jedem Fokuswert, und genau dafuer traegt
    /// er [`Wirkungsbereich::Ueberall`].
    ///
    /// **Seit dem 261111 gilt dieselbe Probe „Protokoll anlegen“** (`cmd+m`),
    /// das F2 mit einem anderen Ziel ist: es wirkt aus jedem Fokuswert (C5.2
    /// des Spec `261111-0809-spec-menue-navigation-und-notizordner-mit-minutes.md`)
    /// und tut nichts, solange ein Blatt steht (C5.9), auch nicht waehrend
    /// des Namensblatts, das es selbst oeffnet.
    #[test]
    fn der_notizordner_kommt_bei_stehendem_blatt_nicht_durch() {
        for kommando in [Kommando::Notizordner, Kommando::ProtokollAnlegen] {
            assert_eq!(kommando.wirkungsbereich(), Wirkungsbereich::Ueberall);
            assert!(!immer_erreichbar(kommando));
            assert!(!operationen::waehrend_blatt_erlaubt(kommando));

            for fokus in JEDER_FOKUS {
                assert!(
                    zulaessig(kommando, lage(false, false, true, fokus)),
                    "{kommando:?} kommt ohne Blatt in {fokus:?} nicht durch"
                );
                assert!(
                    !zulaessig(kommando, lage(true, false, true, fokus)),
                    "{kommando:?} kommt bei stehendem Blatt in {fokus:?} durch"
                );
            }
        }
    }

    /// Steht ein Blatt, kommt „Ort waehlen…“ nicht durch; ohne Blatt kommt es
    /// aus jedem Fokuswert (H3 des Spec
    /// `260926-1451_*_spec-home-menue-und-einstellbarer-ort.md`).
    ///
    /// **Das ist die Regel, und sie traegt hier doppelt.** Der Befehl oeffnet
    /// selbst ein Blatt, den Ordnerdialog; kaeme er waehrend eines anderen
    /// Blattes durch, stuende ein zweites Blatt ueber dem ersten, und waehrend
    /// des eigenen Dialogs oeffnete ein zweiter Anschlag einen zweiten. Dasselbe
    /// Muster wie die Probe zum Notizordner darueber; die Zaehlprobe
    /// `waehrend_eines_blattes_kommen_genau_diese_vier_durch` bleibt dabei, wie
    /// sie ist.
    #[test]
    fn der_ortswahlbefehl_kommt_bei_stehendem_blatt_nicht_durch() {
        let kommando = Kommando::OrtWaehlen;
        assert_eq!(kommando.wirkungsbereich(), Wirkungsbereich::Ueberall);
        assert!(!immer_erreichbar(kommando));
        assert!(!operationen::waehrend_blatt_erlaubt(kommando));

        for fokus in JEDER_FOKUS {
            assert!(
                zulaessig(kommando, lage(false, false, true, fokus)),
                "„Ort waehlen…“ kommt ohne Blatt in {fokus:?} nicht durch"
            );
            assert!(
                !zulaessig(kommando, lage(true, false, true, fokus)),
                "„Ort waehlen…“ kommt bei stehendem Blatt in {fokus:?} durch"
            );
        }
    }

    /// C1.7 der Werkseinstellungen: „Auf Werkseinstellungen zuruecksetzen…“
    /// kommt ohne Blatt aus jedem Fokus durch und bei stehendem Blatt in
    /// keinem.
    ///
    /// Derselbe Grund wie bei „Ort waehlen…“ darueber: der Befehl oeffnet
    /// selbst ein Blatt, die Rueckfrage, und kaeme er waehrend eines anderen
    /// durch, stuende ein zweites ueber dem ersten. Die Zaehlprobe
    /// `waehrend_eines_blattes_kommen_genau_diese_vier_durch` bleibt, wie sie
    /// ist.
    #[test]
    fn der_werkseinstellungsbefehl_kommt_bei_stehendem_blatt_nicht_durch() {
        let kommando = Kommando::Werkseinstellungen;
        assert_eq!(kommando.wirkungsbereich(), Wirkungsbereich::Ueberall);
        assert!(!immer_erreichbar(kommando));
        assert!(!operationen::waehrend_blatt_erlaubt(kommando));

        for fokus in JEDER_FOKUS {
            assert!(
                zulaessig(kommando, lage(false, false, true, fokus)),
                "der Befehl kommt ohne Blatt in {fokus:?} nicht durch"
            );
            assert!(
                !zulaessig(kommando, lage(true, false, true, fokus)),
                "der Befehl kommt bei stehendem Blatt in {fokus:?} durch"
            );
        }
    }

    /// Die Ausnahmeliste fuehrt nach der Notizzettel-Runde dieselben drei
    /// Befehle wie davor.
    ///
    /// **Der Durchgang geht ueber alle Kommandos und nicht ueber eine zweite
    /// Liste.** Eine ausgeschriebene Erwartung neben [`immer_erreichbar`] waere
    /// die Umsetzung ein zweites Mal; gezaehlt wird deshalb, welche Kommandos
    /// die Funktion selbst bejaht.
    ///
    /// Die Zahl steht als eigene Zusicherung vor der Mitgliedschaft, weil erst
    /// beides zusammen „genau diese drei" sagt: die Laenge schliesst einen
    /// vierten Eintrag aus, die drei Zusicherungen darunter das Verschwinden
    /// eines der bekannten.
    #[test]
    fn die_ausnahmeliste_fuehrt_dieselben_drei_befehle_wie_vor_dieser_runde() {
        let auf_der_liste: Vec<Kommando> = Kommando::KENNUNGEN
            .into_iter()
            .map(|(kommando, _)| kommando)
            .filter(|kommando| immer_erreichbar(*kommando))
            .collect();

        assert_eq!(
            auf_der_liste.len(),
            3,
            "die Ausnahmeliste fuehrt nicht mehr drei Befehle, sondern {auf_der_liste:?}"
        );
        for kommando in [
            Kommando::Beenden,
            Kommando::FensterSchliessen,
            Kommando::FensterEinblenden,
        ] {
            assert!(
                auf_der_liste.contains(&kommando),
                "{kommando:?} steht nicht mehr auf der Ausnahmeliste"
            );
        }
    }

    /// Die vier Tabbefehle aus C1 der Runde 2 wirken mit dem Fokus in der
    /// Vorschau (C1.6, Probenhaelfte).
    ///
    /// **Die Zulaessigkeitshaelfte der Anmeldung im Ereignisabgriff.** Seit die
    /// Textanzeige der Vorschau auswaehlbar ist, nimmt sie den Ersthelferrang;
    /// gehoerte er AppKit, waere `ersthelfer_gehoert_appkit` wahr, Bestandteil
    /// (2) wiese ab, und mit dem Fokus in der Vorschau wirkte keiner der vier.
    /// Die Probe rechnet genau die Lage, die die Anmeldung herstellt: kein
    /// Blatt, KRKs eigenes Schluesselfenster, [`Fokus::Vorschau`] und ein
    /// Ersthelfer, der nicht AppKit gehoert.
    ///
    /// **Die zweite Zusicherung ist die eigentliche Aussage.** Ohne sie bliebe
    /// offen, ob die vier auch ohne die Anmeldung durchkaemen; mit ihr zeigt
    /// die Probe, dass allein der Ersthelferbefund den Unterschied macht. Sie
    /// ist damit die Probe, die rot wird, wenn die Anmeldung wieder faellt.
    ///
    /// Die Tastendruecke selbst misst keine Probe, sondern der Buendellauf;
    /// `krk-ui` hat kein Bibliotheksziel, und eine Probe, die den Hauptfaden
    /// behauptet, ist der bekannte Defekt `issues/260810-1001_*`.
    #[test]
    fn die_vier_tabbefehle_wirken_mit_dem_fokus_in_der_vorschau() {
        let vorschau = lage(false, false, true, Fokus::Vorschau);
        let ohne_anmeldung = lage(false, true, true, Fokus::Vorschau);
        for kommando in [
            Kommando::TabNeu,
            Kommando::TabSchliessen,
            Kommando::TabNaechster,
            Kommando::TabVoriger,
        ] {
            assert!(
                zulaessig(kommando, vorschau),
                "{kommando:?} wirkt mit dem Fokus in der Vorschau nicht"
            );
            assert!(
                !zulaessig(kommando, ohne_anmeldung),
                "{kommando:?} kaeme auch ohne die Anmeldung der Textflaeche durch"
            );
        }
    }

    /// Pfeil hoch und Pfeil runter bleiben mit dem Fokus in der Vorschau
    /// zulaessig (C1.10, Probenhaelfte fuer die Zulaessigkeit).
    ///
    /// **Zulaessig heisst hier ausdruecklich nicht „bewegt etwas".** Beide
    /// tragen [`Wirkungsbereich::Navigator`], der die Vorschau seit der Runde 1
    /// mitfuehrt; sie werden von KRK entgegengenommen, von der Vorschau nicht
    /// ausgefuehrt und erreichen AppKit deshalb nicht. Genau daran haengt die
    /// Zusage: waeren sie unzulaessig, liefen sie an AppKit weiter, und die
    /// Schreibmarke der auswaehlbaren Textanzeige begaenne zu wandern. Der
    /// Verbrauch ist die andere Haelfte und wird am Buendel abgenommen.
    ///
    /// Der Nutzerentscheid dazu ist
    /// `shared/decisions/260819-2216_*_was-tun-pfeil-hoch-und-runter-in-der-auswaehlbaren-vorschau.md`.
    #[test]
    fn die_beiden_pfeiltasten_bleiben_in_der_vorschau_zulaessig() {
        let vorschau = lage(false, false, true, Fokus::Vorschau);
        for kommando in [Kommando::AuswahlHoch, Kommando::AuswahlRunter] {
            assert!(
                zulaessig(kommando, vorschau),
                "{kommando:?} ist mit dem Fokus in der Vorschau nicht mehr zulaessig"
            );
        }
    }

    /// Die drei Zoombefehle des PDF-Betrachters, kurz geschrieben.
    const ZOOMBEFEHLE: [Kommando; 3] = [
        Kommando::VorschauVergroessern,
        Kommando::VorschauVerkleinern,
        Kommando::VorschauAusgangsgroesse,
    ];

    /// Mit dem Fokus in der Vorschau sind die drei Zoombefehle zulaessig
    /// (C3.7 der Runde 20, Probenhaelfte).
    ///
    /// **Zulaessig heisst auch hier nicht „zoomt etwas".** Die Lage kennt
    /// keinen Inhalt, und die Regel fragt nicht danach (A6): mit dem Fokus in
    /// der Vorschau und ohne angezeigtes PDF werden die drei entgegengenommen
    /// und tun nichts. Daran haengt dieselbe Zusage wie bei den Pfeiltasten
    /// darueber: waeren sie unzulaessig, liefen `cmd+plus` und `cmd+minus` an
    /// AppKit weiter. Ohne die Anmeldung der Textflaeche kommen sie nicht
    /// durch, wie jeder andere Befehl.
    #[test]
    fn die_drei_zoombefehle_wirken_mit_dem_fokus_in_der_vorschau() {
        let vorschau = lage(false, false, true, Fokus::Vorschau);
        let ohne_anmeldung = lage(false, true, true, Fokus::Vorschau);
        for kommando in ZOOMBEFEHLE {
            assert!(
                zulaessig(kommando, vorschau),
                "{kommando:?} wirkt mit dem Fokus in der Vorschau nicht"
            );
            assert!(
                !zulaessig(kommando, ohne_anmeldung),
                "{kommando:?} kaeme auch ohne die Anmeldung der Textflaeche durch"
            );
        }
    }

    /// Mit dem Fokus im Dateifenster, in der Leiste oder im Editor sind die
    /// drei Zoombefehle unzulaessig (C3.5 der Runde 20, Probenhaelfte).
    ///
    /// Das ist die Zeile `Vorschau` der Tafel, einzeln und mit Begruendung:
    /// der Betrachter steht allein im Vorschaufenster, und ein Zoom mit dem
    /// Fokus anderswo haette keinen Gegenstand. Weil `validateMenuItem:`
    /// dieselbe Regel ruft, sind die drei Menueeintraege dort ausgegraut. Die
    /// Schriftgroesse von Editor und Textvorschau ruehrt keiner der drei an;
    /// das ist keine Frage der Zulaessigkeit, sondern der Ausfuehrung, und die
    /// gibt es fuer die drei allein am Betrachter.
    #[test]
    fn die_drei_zoombefehle_wirken_ausserhalb_der_vorschau_nicht() {
        for fokus in [
            Fokus::Dateifenster,
            Fokus::Leiste,
            Fokus::Editor,
            Fokus::Git,
            Fokus::Anderswo,
        ] {
            let anderswo = lage(false, false, true, fokus);
            for kommando in ZOOMBEFEHLE {
                assert!(
                    !zulaessig(kommando, anderswo),
                    "{kommando:?} kaeme mit dem Fokus in {fokus:?} durch"
                );
            }
        }
    }

    /// Die sechs Befehle der Eintragstabelle wirken allein mit dem Fokus im
    /// Editor und in der passenden Form (C6.5, C6.6, Probenhaelfte; Schritt
    /// 3.3 der krkhome-Arbeit).
    ///
    /// Ueber jeden Fokuswert und jede Form, ohne Hindernis der Lage. In der
    /// Textflaeche wirkt keiner. **Sie trennen sich**: die fuenf `Eintrag*`
    /// wirken in jeder Tabellenform, `AufgabeAbhaken` allein in der
    /// Aufgabentabelle und in der Geheimnistabelle nicht (C5: dieselben Befehle und keine zweiten). Die Erwartung steht
    /// deshalb als `match` ueber Befehl und Form, und eine weitere Form haelt
    /// den Bau hier an, statt still als „keine Tabelle" zu gelten.
    ///
    /// **Seit dem 261005 wirkt das Anlegen auch in der Textflaeche**, sofern
    /// der Editor eine Eintragsdatei haelt (die Rohansicht). Die Lage dieser
    /// Probe meldet deshalb `eintragsdatei`, wie der Betrieb es vor jeder
    /// Tabelle tut; die Lage ohne sie haelt
    /// `eintrag_hinzufuegen_wirkt_vor_jeder_eintragsdatei_in_tabelle_und_rohansicht`.
    #[test]
    fn die_sechs_befehle_der_eintragstabelle_wirken_nur_im_editor_in_passender_form() {
        let (blatt, appkit, krk) = OHNE_HINDERNIS;
        for kommando in [
            Kommando::EintragHinzufuegen,
            Kommando::EintragBearbeiten,
            Kommando::EintragHoch,
            Kommando::EintragRunter,
            Kommando::EintragLoeschen,
            Kommando::AufgabeAbhaken,
        ] {
            for form in JEDE_FORM {
                let form_passt = match form {
                    // Die Rohansicht einer Eintragsdatei: allein das Anlegen.
                    Editorform::Text => kommando == Kommando::EintragHinzufuegen,
                    // Die Quicknote zeigt keine Tabelle (Schritt 2 des Plans
                    // der Quicknote).
                    Editorform::Quicknote => false,
                    Editorform::Aufgaben => true,
                    Editorform::Geheimnisse => kommando != Kommando::AufgabeAbhaken,
                    // Die Tabelle einer CSV: jeder Zeilenbefehl, kein
                    // Kaestchen (E13 des Plans der CSV-Tabelle).
                    Editorform::Trenntext => kommando != Kommando::AufgabeAbhaken,
                };
                for fokus in JEDER_FOKUS {
                    let lage = Lage {
                        eintragsdatei: true,
                        ..lage_in(blatt, appkit, krk, fokus, form)
                    };
                    assert_eq!(
                        zulaessig(kommando, lage),
                        fokus == Fokus::Editor && form_passt,
                        "{kommando:?} antwortet in {fokus:?} bei {form:?} falsch"
                    );
                }
            }
        }
    }

    /// Zeigt der Editor eine Eintragstabelle, sind Zeilensprung, Suche und
    /// Ersetzen abgewiesen und im Menue ausgegraut; in der Textflaeche wirken
    /// sie wie bisher (Schritt 3.3 der krkhome-Arbeit).
    ///
    /// **Der Grund ist die ausgeblendete Textflaeche.** Die sechs setzen
    /// Schreibmarke und Auswahl der Textflaeche; mit der Tabelle davor landete
    /// ein Treffer oder ein Sprung unsichtbar darin, und ein Ersetzen aenderte
    /// die Datei an einer Stelle, die der Nutzer nicht sieht. Die Vorgabe
    /// unter „Open Questions" des Plans
    /// `260926-0050_*_plan-f2-oeffnet-krkhome-mit-notizen-aufgaben-geheimnissen.md`
    /// liess sie zulaessig und nannte einen weiteren Wirkungsbereich als
    /// Alternative; gebaut ist mit Schritt 3.3 die Alternative,
    /// `Wirkungsbereich::Editortext`.
    #[test]
    fn in_der_tabelle_sind_zeilensprung_suche_und_ersetzen_abgewiesen() {
        let (blatt, appkit, krk) = OHNE_HINDERNIS;
        for kommando in [
            Kommando::EditorZeileSpringen,
            Kommando::EditorSuchen,
            Kommando::EditorWeitersuchen,
            Kommando::EditorRueckwaertsSuchen,
            Kommando::EditorErsetzen,
            Kommando::EditorAlleErsetzen,
        ] {
            assert!(
                zulaessig(
                    kommando,
                    lage_in(blatt, appkit, krk, Fokus::Editor, Editorform::Text)
                ),
                "{kommando:?} wirkt in der Textflaeche nicht mehr"
            );
            for tabelle in [Editorform::Aufgaben, Editorform::Geheimnisse] {
                assert!(
                    !zulaessig(
                        kommando,
                        lage_in(blatt, appkit, krk, Fokus::Editor, tabelle)
                    ),
                    "{kommando:?} wirkt in der Tabelle {tabelle:?} auf die ausgeblendete Textflaeche"
                );
            }
        }
    }

    /// „PIN ändern" wirkt allein mit dem Fokus im Editor und nur, solange die
    /// Lage `pin_aenderbar` meldet; die Form des Editors fragt es nicht
    /// (C7.15, Probenhaelfte; Schritt 5.5 der krkhome-Arbeit), **bis auf die
    /// Quicknote**: durch sie hindurch wirkt es nicht (Schritt 2 des Plans der
    /// Quicknote).
    ///
    /// Ueber jeden Fokuswert, jede Form und beide Werte von `pin_aenderbar`,
    /// ohne Hindernis der Lage; mit jedem Hindernis ist der Befehl abgewiesen
    /// wie jeder andere. Ohne `pin_aenderbar` ist er also auch mit dem Fokus in
    /// der Tabelle der Geheimnisse unzulaessig und im Menue ausgegraut: eine
    /// leere `secrets.txt`, deren PIN noch in keinem Kopf steht, hat keine
    /// PIN zu aendern.
    #[test]
    fn pin_aendern_wirkt_allein_mit_dem_fokus_im_editor_und_pin_aenderbar() {
        let kommando = Kommando::PinAendern;
        assert_eq!(kommando.wirkungsbereich(), Wirkungsbereich::Geheimnisse);
        let (blatt, appkit, krk) = OHNE_HINDERNIS;
        for pin_aenderbar in [false, true] {
            for form in JEDE_FORM {
                for fokus in JEDER_FOKUS {
                    let lage = Lage {
                        pin_aenderbar,
                        ..lage_in(blatt, appkit, krk, fokus, form)
                    };
                    assert_eq!(
                        zulaessig(kommando, lage),
                        fokus == Fokus::Editor && pin_aenderbar && form != Editorform::Quicknote,
                        "„PIN ändern“ antwortet in {fokus:?} bei {form:?} mit \
                         pin_aenderbar={pin_aenderbar} falsch"
                    );
                    for (blatt, appkit, krk) in HINDERNISSE {
                        let gesperrt = Lage {
                            pin_aenderbar,
                            ..lage_in(blatt, appkit, krk, fokus, form)
                        };
                        assert!(!zulaessig(kommando, gesperrt));
                    }
                }
            }
        }
    }

    /// Kein anderer Befehl fragt `pin_aenderbar`: mit ihm und ohne ihn gibt die
    /// Regel fuer jedes Kommando ausser „PIN ändern" dieselbe Antwort.
    #[test]
    fn allein_pin_aendern_fragt_pin_aenderbar() {
        for kommando in Kommando::KENNUNGEN.map(|(kommando, _)| kommando) {
            if kommando == Kommando::PinAendern {
                continue;
            }
            for form in JEDE_FORM {
                for fokus in JEDER_FOKUS {
                    let ohne = lage_in(false, false, true, fokus, form);
                    let mit = Lage {
                        pin_aenderbar: true,
                        ..ohne
                    };
                    assert_eq!(
                        zulaessig(kommando, ohne),
                        zulaessig(kommando, mit),
                        "{kommando:?} fragt pin_aenderbar in {fokus:?} bei {form:?}"
                    );
                }
            }
        }
    }

    /// „Eintrag hinzufügen“ wirkt allein mit dem Fokus im Editor und nur,
    /// wenn die Lage `eintragsdatei` meldet, dann aber in jeder Tabellenform
    /// **und in der Textflaeche**, also in der Rohansicht (Nutzerauftrag vom
    /// 261005). Allein die Quicknote sagt nein.
    ///
    /// Ueber jeden Fokuswert, jede Form und beide Werte von `eintragsdatei`,
    /// ohne Hindernis der Lage; mit jedem Hindernis ist der Befehl abgewiesen
    /// wie jeder andere. In einer gewoehnlichen Textdatei und ausserhalb des
    /// Editors bleibt er damit unzulaessig, und `cmd+n` gehoert dort „Fenster
    /// einblenden“.
    #[test]
    fn eintrag_hinzufuegen_wirkt_vor_jeder_eintragsdatei_in_tabelle_und_rohansicht() {
        let kommando = Kommando::EintragHinzufuegen;
        assert_eq!(kommando.wirkungsbereich(), Wirkungsbereich::Eintragsdatei);
        let (blatt, appkit, krk) = OHNE_HINDERNIS;
        for eintragsdatei in [false, true] {
            for form in JEDE_FORM {
                for fokus in JEDER_FOKUS {
                    let lage = Lage {
                        eintragsdatei,
                        ..lage_in(blatt, appkit, krk, fokus, form)
                    };
                    assert_eq!(
                        zulaessig(kommando, lage),
                        fokus == Fokus::Editor && eintragsdatei && form != Editorform::Quicknote,
                        "das Anlegen antwortet in {fokus:?} bei {form:?} mit \
                         eintragsdatei={eintragsdatei} falsch"
                    );
                    for (blatt, appkit, krk) in HINDERNISSE {
                        let gesperrt = Lage {
                            eintragsdatei,
                            ..lage_in(blatt, appkit, krk, fokus, form)
                        };
                        assert!(!zulaessig(kommando, gesperrt));
                    }
                }
            }
        }
    }

    /// Die Befehle allein der Tabelle einer CSV wirken allein mit dem Fokus
    /// im Editor und in der Form `Trenntext`; „Trennzeichen wechseln“ dazu
    /// allein an einer `.csv` (E14 des Plans der CSV-Tabelle). Kein anderer
    /// Befehl fragt `csv`.
    #[test]
    fn die_trenntextbefehle_wirken_nur_in_der_trenntextform() {
        let zeilen_und_spalten = [
            Kommando::TrenntextZeileEinfuegen,
            Kommando::TrenntextSpalteEinfuegen,
            Kommando::TrenntextSpalteAnhaengen,
            Kommando::TrenntextSpalteLoeschen,
        ];
        let trennzeichen = Kommando::TrenntextTrennzeichenWechseln;
        let (blatt, appkit, krk) = OHNE_HINDERNIS;
        for csv in [false, true] {
            for form in JEDE_FORM {
                for fokus in JEDER_FOKUS {
                    let lage = Lage {
                        csv,
                        ..lage_in(blatt, appkit, krk, fokus, form)
                    };
                    let tabelle = fokus == Fokus::Editor && form == Editorform::Trenntext;
                    for kommando in zeilen_und_spalten {
                        assert_eq!(
                            zulaessig(kommando, lage),
                            tabelle,
                            "{kommando:?} in {fokus:?} bei {form:?} mit csv={csv}"
                        );
                    }
                    assert_eq!(
                        zulaessig(trennzeichen, lage),
                        tabelle && csv,
                        "das Trennzeichen in {fokus:?} bei {form:?} mit csv={csv}"
                    );
                    for (blatt, appkit, krk) in HINDERNISSE {
                        let gesperrt = Lage {
                            csv,
                            ..lage_in(blatt, appkit, krk, fokus, form)
                        };
                        for kommando in zeilen_und_spalten.into_iter().chain([trennzeichen]) {
                            assert!(!zulaessig(kommando, gesperrt), "{kommando:?}");
                        }
                    }
                }
            }
        }
        for kommando in Kommando::KENNUNGEN.map(|(kommando, _)| kommando) {
            if kommando == trennzeichen {
                continue;
            }
            for lage in jede_lage() {
                assert_eq!(
                    zulaessig(kommando, Lage { csv: true, ..lage }),
                    zulaessig(kommando, Lage { csv: false, ..lage }),
                    "{kommando:?} fragt csv"
                );
            }
        }
    }

    /// „Verbindung aus secrets.txt herstellen“ wirkt allein mit dem Fokus im
    /// Editor und in der Tabelle der Geheimnisse, und auf der geteilten
    /// `opt+return` geht in der Leiste „Verbindung herstellen“ vor. In jeder
    /// anderen Form ist keiner der zwei Befehle zulaessig, der Anschlag geht
    /// also an AppKit: daran haengt der Zeilenumbruch in den Zellen der
    /// Aufgaben- und der CSV-Tabelle und in der Rohansicht. Fuer die Zellen der
    /// Geheimnistabelle selbst steht die Regel in
    /// [`super::super::zellentaste`].
    #[test]
    fn opt_return_verbindet_in_der_leiste_und_in_der_geheimnistabelle() {
        let (leiste, tabelle) = (
            Kommando::VerbindungHerstellen,
            Kommando::VerbindungAusEintrag,
        );
        let (blatt, appkit, krk) = OHNE_HINDERNIS;
        for form in JEDE_FORM {
            for fokus in JEDER_FOKUS {
                let lage = lage_in(blatt, appkit, krk, fokus, form);
                let in_der_tabelle = fokus == Fokus::Editor && form == Editorform::Geheimnisse;
                assert_eq!(
                    zulaessig(tabelle, lage),
                    in_der_tabelle,
                    "{fokus:?} bei {form:?}"
                );
                assert_eq!(zulaessig(leiste, lage), fokus == Fokus::Leiste);
                let gewaehlt = waehlen(leiste, tabelle, lage);
                assert_eq!(gewaehlt, if in_der_tabelle { tabelle } else { leiste });
                assert_eq!(
                    zulaessig(gewaehlt, lage),
                    in_der_tabelle || fokus == Fokus::Leiste
                );
                for (blatt, appkit, krk) in HINDERNISSE {
                    assert!(!zulaessig(
                        tabelle,
                        lage_in(blatt, appkit, krk, fokus, form)
                    ));
                }
            }
        }
    }

    /// Kein anderer Befehl fragt `eintragsdatei`: mit ihm und ohne ihn gibt
    /// die Regel fuer jedes Kommando ausser dem Anlegen dieselbe Antwort.
    /// Das Loeschen und das Bearbeiten bleiben damit Befehle der Tabelle und
    /// wirken in der Rohansicht nicht.
    #[test]
    fn allein_eintrag_hinzufuegen_fragt_eintragsdatei() {
        for kommando in Kommando::KENNUNGEN.map(|(kommando, _)| kommando) {
            if kommando == Kommando::EintragHinzufuegen {
                continue;
            }
            for form in JEDE_FORM {
                for fokus in JEDER_FOKUS {
                    let ohne = lage_in(false, false, true, fokus, form);
                    let mit = Lage {
                        eintragsdatei: true,
                        ..ohne
                    };
                    assert_eq!(
                        zulaessig(kommando, ohne),
                        zulaessig(kommando, mit),
                        "{kommando:?} fragt eintragsdatei in {fokus:?} bei {form:?}"
                    );
                }
            }
        }
    }

    /// Die eine Regel aus E4 des Plans der Protokollknoepfe als Tafel: allein
    /// die Textflaeche mit dem Kennzeichen zeigt den Text einer
    /// Protokolldatei, keine Tabellenform und nicht die Quicknote.
    #[test]
    fn protokolltext_gilt_allein_in_der_textflaeche_vor_einer_protokolldatei() {
        for form in JEDE_FORM {
            assert!(!protokolltext(form, false), "{form:?} ohne Protokolldatei");
            assert_eq!(
                protokolltext(form, true),
                form == Editorform::Text,
                "{form:?} vor einer Protokolldatei"
            );
        }
    }

    /// E3 und E4 des Plans
    /// `261111-2248-plan-protokolldatei-traegt-kopieren-singlestrip-format.md`:
    /// Kopieren, Singlestrip und Format sind genau dann zulaessig, wenn kein
    /// Hindernis steht, der Fokus im Editor ist und der Editor die Quicknote
    /// zeigt oder den Text einer Protokolldatei; das Leeren ist vor einer
    /// Protokolldatei nie zulaessig, sondern allein in der Quicknote.
    ///
    /// Ueber jede Lage aus [`jede_lage`], also auch ueber jede Art Ort und
    /// jeden Wert der uebrigen Felder: keines davon aendert die Antwort. Die
    /// Erwartung ist ausgeschrieben und ruft `protokolltext` nicht, sonst
    /// waere sie die Umsetzung ein zweites Mal.
    #[test]
    fn die_drei_notiztextbefehle_wirken_in_der_quicknote_und_vor_dem_text_einer_protokolldatei() {
        let mut vor_dem_protokoll = 0usize;
        for lage in jede_lage() {
            let frei = !lage.blatt_steht
                && !lage.ersthelfer_gehoert_appkit
                && lage.schluesselfenster_gehoert_krk
                && lage.fokus == Fokus::Editor;
            let in_der_quicknote = lage.editorform == Editorform::Quicknote;
            let vor_protokolltext = lage.editorform == Editorform::Text && lage.protokolldatei;
            for kommando in [
                Kommando::QuicknoteKopieren,
                Kommando::QuicknoteSinglestrip,
                Kommando::QuicknoteFormat,
            ] {
                assert_eq!(
                    zulaessig(kommando, lage),
                    frei && (in_der_quicknote || vor_protokolltext),
                    "{kommando:?} in {lage:?}"
                );
            }
            assert_eq!(
                zulaessig(Kommando::QuicknoteLeeren, lage),
                frei && in_der_quicknote,
                "das Leeren in {lage:?}"
            );
            if frei && vor_protokolltext {
                vor_dem_protokoll += 1;
            }
        }
        assert!(
            vor_dem_protokoll > 0,
            "jede_lage fuehrt keine Lage vor dem Text einer Protokolldatei; die Probe prueft \
             den neuen Zweig nicht"
        );
    }

    /// Kein anderer Befehl fragt `protokolldatei`: mit ihm und ohne ihn gibt
    /// die Regel fuer jedes Kommando ausser den dreien dieselbe Antwort, auch
    /// fuer das Leeren der Quicknote. Dasselbe Muster wie
    /// [`allein_eintrag_hinzufuegen_fragt_eintragsdatei`].
    #[test]
    fn allein_die_drei_notiztextbefehle_fragen_protokolldatei() {
        for kommando in Kommando::KENNUNGEN.map(|(kommando, _)| kommando) {
            if matches!(
                kommando,
                Kommando::QuicknoteKopieren
                    | Kommando::QuicknoteSinglestrip
                    | Kommando::QuicknoteFormat
            ) {
                continue;
            }
            for form in JEDE_FORM {
                for fokus in JEDER_FOKUS {
                    let ohne = lage_in(false, false, true, fokus, form);
                    let mit = Lage {
                        protokolldatei: true,
                        ..ohne
                    };
                    assert_eq!(
                        zulaessig(kommando, ohne),
                        zulaessig(kommando, mit),
                        "{kommando:?} fragt protokolldatei in {fokus:?} bei {form:?}"
                    );
                }
            }
        }
    }

    /// `cmd+n` am ausgelieferten Stand (Nutzerauftrag vom 261005): mit dem
    /// Fokus im Editor vor einer Eintragsdatei legt es einen Eintrag an, in
    /// der Tabelle, in der Rohansicht und aus einer laufenden Zelle heraus,
    /// die eine eigene Textflaeche ist; in jeder anderen Lage holt es das
    /// Fenster zurueck wie bisher, auch vor einem Blatt, in einem Textfeld von
    /// AppKit und ohne Schluesselfenster.
    ///
    /// Der Nachschlag nennt die engere Funktion zuerst, und
    /// [`waehlen`] nimmt die zweite, wo allein sie zulaessig ist; „Fenster
    /// einblenden“ ist es als Befehl der Ausnahmeliste in jeder Lage.
    #[test]
    fn cmd_n_legt_vor_einer_eintragsdatei_an_und_holt_sonst_das_fenster() {
        use krk_core::tasten::{Belegung, Kombination, Nachschlag};
        let belegung = Belegung::auslieferung();
        let druck = Kombination::lesen("cmd+n")
            .expect("gueltige Schreibweise")
            .tastendruck();
        let Nachschlag::Geteilt(erste, zweite) = belegung.nachschlag(druck) else {
            panic!("cmd+n ergibt keinen geteilten Nachschlag");
        };
        let erste = erste.kommando().expect("ein Kommando");
        let zweite = zweite.kommando().expect("ein Kommando");
        assert_eq!(
            (erste, zweite),
            (Kommando::EintragHinzufuegen, Kommando::FensterEinblenden),
            "die engere zuerst"
        );
        let mut angelegt = 0usize;
        for lage in jede_lage() {
            let vor_eintragsdatei = lage.fokus == Fokus::Editor
                && lage.eintragsdatei
                && lage.editorform != Editorform::Quicknote
                && !lage.blatt_steht
                && !lage.ersthelfer_gehoert_appkit
                && lage.schluesselfenster_gehoert_krk;
            let erwartet = if vor_eintragsdatei {
                angelegt += 1;
                Kommando::EintragHinzufuegen
            } else {
                Kommando::FensterEinblenden
            };
            let gewaehlt = waehlen(erste, zweite, lage);
            assert_eq!(gewaehlt, erwartet, "{lage:?}");
            assert!(zulaessig(gewaehlt, lage), "{lage:?}");
        }
        assert!(angelegt > 0, "keine Lage legt an; die Probe prueft nichts");
    }

    /// `opt+cmd+e` am ausgelieferten Stand (Schritt 4b des Plans
    /// `261029-0920-plan-datei-im-terminal-mit-vim-und-sudo-e-oeffnen.md`):
    /// mit dem Fokus im Dateifenster an einem lokalen Ort oeffnet es die Datei
    /// im Terminal, mit dem Fokus im Editor schliesst es ihn wie bisher, in
    /// jeder Form ausser der Quicknote, und an einem fernen Ort oder im Archiv
    /// ist mit dem Fokus im Dateifenster keiner der zwei zulaessig. In jeder
    /// anderen Lage ebenso keiner.
    ///
    /// Ein Ausschluss, also nennt der Nachschlag die zwei in der Reihenfolge
    /// der Datei; [`waehlen`] nimmt die zweite, wo allein sie zulaessig ist.
    #[test]
    fn opt_cmd_e_oeffnet_im_dateifenster_das_terminal_und_schliesst_im_editor() {
        use krk_core::tasten::{Belegung, Kombination, Nachschlag};
        let belegung = Belegung::auslieferung();
        let druck = Kombination::lesen("opt+cmd+e")
            .expect("gueltige Schreibweise")
            .tastendruck();
        let Nachschlag::Geteilt(erste, zweite) = belegung.nachschlag(druck) else {
            panic!("opt+cmd+e ergibt keinen geteilten Nachschlag");
        };
        let erste = erste.kommando().expect("ein Kommando");
        let zweite = zweite.kommando().expect("ein Kommando");
        assert_eq!(
            (erste, zweite),
            (Kommando::ImTerminalBearbeiten, Kommando::EditorSchliessen),
            "in der Reihenfolge der Datei"
        );
        let (mut terminal, mut geschlossen, mut im_text, mut ausgegraut) =
            (0usize, 0usize, 0usize, 0usize);
        for lage in jede_lage() {
            let frei = !lage.blatt_steht
                && !lage.ersthelfer_gehoert_appkit
                && lage.schluesselfenster_gehoert_krk;
            let erwartet = match lage.fokus {
                Fokus::Dateifenster if frei && lage.aktiv_ort == Ortsart::Lokal => {
                    terminal += 1;
                    Some(Kommando::ImTerminalBearbeiten)
                }
                Fokus::Dateifenster if frei => {
                    ausgegraut += 1;
                    None
                }
                Fokus::Editor if frei && lage.editorform != Editorform::Quicknote => {
                    geschlossen += 1;
                    if lage.editorform == Editorform::Text {
                        im_text += 1;
                    }
                    Some(Kommando::EditorSchliessen)
                }
                _ => None,
            };
            let gewaehlt = waehlen(erste, zweite, lage);
            match erwartet {
                Some(kommando) => {
                    assert_eq!(gewaehlt, kommando, "{lage:?}");
                    assert!(zulaessig(gewaehlt, lage), "{lage:?}");
                }
                None => {
                    assert!(!zulaessig(erste, lage), "{erste:?} in {lage:?}");
                    assert!(!zulaessig(zweite, lage), "{zweite:?} in {lage:?}");
                }
            }
        }
        assert!(
            terminal > 0 && geschlossen > 0 && im_text > 0 && ausgegraut > 0,
            "eine der vier Lagen fehlt; die Probe prueft sie nicht"
        );
    }

    /// Sichern, Schliessen und der Ansichtswechsel wirken in jeder Form, in
    /// der der Editor die Datei zeigt.
    ///
    /// Ohne sie kaeme der Nutzer aus der Tabelle weder in die Rohansicht noch
    /// zu einer gesicherten Datei; `form_passt` sagt fuer
    /// `Wirkungsbereich::Editor` deshalb in jeder dieser Formen ja. **Die
    /// Quicknote zeigt die Datei nicht**, und dort sagt es nein; das haelt
    /// [`in_der_quicknote_wirkt_kein_befehl_der_datei`].
    #[test]
    fn sichern_schliessen_und_ansicht_wirken_in_jeder_form() {
        let (blatt, appkit, krk) = OHNE_HINDERNIS;
        for kommando in [
            Kommando::EditorSichern,
            Kommando::EditorSchliessen,
            Kommando::EditorAnsichtUmschalten,
        ] {
            for form in JEDE_FORM {
                if form == Editorform::Quicknote {
                    continue;
                }
                assert!(
                    zulaessig(kommando, lage_in(blatt, appkit, krk, Fokus::Editor, form)),
                    "{kommando:?} wirkt bei {form:?} nicht"
                );
            }
        }
    }

    /// In der Quicknote wirkt kein Befehl, der an der Datei darunter arbeitet,
    /// und ihre zwei eigenen Befehle wirken dort und nirgends sonst
    /// (Entscheidung 7 des Plans
    /// `260927-0110_*_plan-f10-oeffnet-quicknote-mit-fluechtigem-puffer.md`).
    ///
    /// Ausgeschrieben mit dem Fokus im Editor, und „PIN ändern" mit
    /// `pin_aenderbar`: sonst waere es ohnehin abgewiesen, und die Probe
    /// maesse die Form nicht.
    #[test]
    fn in_der_quicknote_wirkt_kein_befehl_der_datei() {
        let (blatt, appkit, krk) = OHNE_HINDERNIS;
        let quicknote = Lage {
            pin_aenderbar: true,
            ..lage_in(blatt, appkit, krk, Fokus::Editor, Editorform::Quicknote)
        };
        for kommando in [
            Kommando::EditorSichern,
            Kommando::EditorSchliessen,
            Kommando::EditorAnsichtUmschalten,
            Kommando::EditorSuchen,
            Kommando::EditorZeileSpringen,
            Kommando::PinAendern,
        ] {
            assert!(
                !zulaessig(kommando, quicknote),
                "{kommando:?} wirkt durch die Quicknote hindurch"
            );
        }
        for kommando in [
            Kommando::QuicknoteKopieren,
            Kommando::QuicknoteLeeren,
            Kommando::QuicknoteSinglestrip,
            Kommando::QuicknoteFormat,
        ] {
            assert!(zulaessig(kommando, quicknote), "{kommando:?} wirkt nicht");
            for form in JEDE_FORM {
                if form == Editorform::Quicknote {
                    continue;
                }
                assert!(
                    !zulaessig(kommando, lage_in(blatt, appkit, krk, Fokus::Editor, form)),
                    "{kommando:?} wirkt bei {form:?}"
                );
            }
        }
        assert!(zulaessig(Kommando::QuicknoteUmschalten, quicknote));
    }
    /// E5 des Plans
    /// `261111-0852-plan-menue-navigation-und-notizordner-mit-minutes.md`:
    /// seit die Termintabelle gefallen ist, wirkt das Verschieben in jeder
    /// Tabellenform, die „Eintrag bearbeiten“ annimmt, und in keiner anderen;
    /// einen eigenen Wirkungsbereich dafuer gibt es nicht mehr.
    #[test]
    fn das_verschieben_wirkt_wo_das_bearbeiten_wirkt() {
        assert_eq!(
            Kommando::EintragHoch.wirkungsbereich(),
            Kommando::EintragBearbeiten.wirkungsbereich()
        );
        assert_eq!(
            Kommando::EintragRunter.wirkungsbereich(),
            Kommando::EintragBearbeiten.wirkungsbereich()
        );
        for lage in jede_lage() {
            for kommando in [Kommando::EintragHoch, Kommando::EintragRunter] {
                assert_eq!(
                    zulaessig(kommando, lage),
                    zulaessig(Kommando::EintragBearbeiten, lage),
                    "{kommando:?} in {lage:?}"
                );
            }
        }
    }

    /// An einem fernen Ort sind genau diese Befehle ausgegraut, und keiner
    /// sonst (Entscheidung 13 des Plans der sftp-Ordner).
    ///
    /// **Gemessen an der Regel und nicht am Ortsbedarf allein**: ein Befehl
    /// zaehlt als ausgegraut, wenn es eine Lage gibt, in der er mit lokalem
    /// Ort zulaessig ist und mit fernem nicht. Die Namen stehen ausgeschrieben
    /// da; ein weiteres `Ortsbedarf::Lokal` im Kern macht die Probe rot, und
    /// die richtige Antwort darauf ist ein Name mehr hier, bewusst.
    ///
    /// Die drei Befehle mit `Ortsbedarf::LokalImDateifenster` sind daneben
    /// mit dem Fokus im Editor auch am fernen Ort zulaessig, wo sie es lokal
    /// sind; daran haengt, dass Teilen, Textmarke und Rundweg an einer
    /// lokalen Datei im Editor weiter wirken.
    ///
    /// **Was sie nicht sieht:** ob der Ausfuehrungszweig eines Befehls, der
    /// hier zulaessig bleibt, am fernen Ort wirklich wirkt oder meldet. Das
    /// halten die Zweige selbst, ueber `lokaler_ordner_oder_melden` und
    /// `betroffene_oder_melden` beim Anwendungsdelegierten.
    #[test]
    fn an_einem_fernen_ort_sind_genau_diese_befehle_ausgegraut() {
        const AUSGEGRAUT: [Kommando; 13] = [
            Kommando::TerminalOeffnen,
            Kommando::ImTerminalBearbeiten,
            Kommando::MitStandardprogrammOeffnen,
            Kommando::Teilen,
            Kommando::OrdnerpfadKopieren,
            Kommando::EintragspfadKopieren,
            Kommando::LesezeichenAnlegen,
            Kommando::Bearbeiten,
            Kommando::TiefeSucheUmschalten,
            Kommando::InhaltssucheUmschalten,
            Kommando::UmbenennenStapel,
            // Der Rundweg oeffnet mit dem Fokus in der Dateiliste den
            // ausgewaehlten Eintrag im Editor, wie `Bearbeiten`; der Plan
            // nennt ihn nicht, der Bearbeiter hat ihn gefunden.
            Kommando::EditorRundweg,
            // Seit dem 261019 (`Ortsbedarf::NichtFern`): der Pfad aus der
            // Zwischenablage ist ein Pfad auf diesem Mac; im Archiv bleibt der
            // Sprung zulaessig.
            Kommando::ZwischenablageSpringen,
        ];
        let lagen = jede_lage();
        let mut gefunden = Vec::new();
        for (kommando, _) in Kommando::KENNUNGEN {
            let ausgegraut = lagen
                .iter()
                .filter(|lage| lage.aktiv_ort == Ortsart::Lokal)
                .any(|&lokal| {
                    let fern = Lage {
                        aktiv_ort: Ortsart::Fern,
                        ..lokal
                    };
                    zulaessig(kommando, lokal) && !zulaessig(kommando, fern)
                });
            if ausgegraut {
                gefunden.push(kommando);
            }
        }
        for kommando in AUSGEGRAUT {
            assert!(
                gefunden.contains(&kommando),
                "{kommando:?} ist an einem fernen Ort nicht ausgegraut"
            );
        }
        for kommando in &gefunden {
            assert!(
                AUSGEGRAUT.contains(kommando),
                "{kommando:?} ist an einem fernen Ort ausgegraut und steht nicht in der Liste"
            );
        }

        // Kopieren, Verschieben, Loeschen, Umbenennen und Anlegen bleiben
        // zulaessig: sie wirken am fernen Ort ueber `operation::fern`.
        let (blatt, appkit, krk) = OHNE_HINDERNIS;
        let fern_in_der_liste = Lage {
            aktiv_ort: Ortsart::Fern,
            ..lage(blatt, appkit, krk, Fokus::Dateifenster)
        };
        for kommando in [
            Kommando::Kopieren,
            Kommando::Verschieben,
            Kommando::InPapierkorb,
            Kommando::Umbenennen,
            Kommando::OrdnerAnlegen,
            Kommando::DateiAnlegen,
            Kommando::Oeffnen,
            Kommando::OrdnerAufwaerts,
            Kommando::OrtZurueck,
            Kommando::OrtVor,
            Kommando::OrdnerAngleichen,
            Kommando::Pfadeingabe,
        ] {
            assert!(
                zulaessig(kommando, fern_in_der_liste),
                "{kommando:?} ist an einem fernen Ort ausgegraut"
            );
        }

        // Mit dem Fokus im Editor wirken die drei, deren Gegenstand der Fokus
        // waehlt, auch vor einem fernen Dateifenster.
        let fern_im_editor = Lage {
            fokus: Fokus::Editor,
            ..fern_in_der_liste
        };
        for kommando in [
            Kommando::Teilen,
            Kommando::LesezeichenAnlegen,
            Kommando::EditorRundweg,
        ] {
            assert!(
                zulaessig(kommando, fern_im_editor),
                "{kommando:?} ist mit dem Fokus im Editor vor einem fernen Ort ausgegraut"
            );
            assert!(
                !zulaessig(kommando, fern_in_der_liste),
                "{kommando:?} ist mit dem Fokus in der Liste an einem fernen Ort zulaessig"
            );
        }
    }

    /// An einem lokalen Ort aendert der Ortsbedarf nichts: jede Lage mit
    /// `aktiv_ort = Ortsart::Lokal` gibt dieselbe Antwort wie vor den
    /// sftp-Ordnern.
    ///
    /// **Zwei Haelften.** Die erste steht hier: [`ort_passt`] sagt mit
    /// lokalem Ort zu jedem Ortsbedarf in jedem Fokus ja, und weil sie in
    /// [`gestattet`] als letztes Glied einer Konjunktion steht, faellt sie an
    /// einem lokalen Ort aus der Regel heraus. Eine zweite Fassung des alten
    /// Rumpfs zum Vergleich steht bewusst nicht da: sie waere die Regel ein
    /// zweites Mal. Die zweite Haelfte ist die Tafel
    /// `die_tafel_aus_allen_faellen_geht_auf`, die ihre Lagen ueber
    /// [`lage_in`] mit lokalem Ort baut und mit unveraenderten Erwartungen
    /// gruen bleibt.
    ///
    /// **Was sie nicht sieht:** ein Glied, das jemand vor `ort_passt` in den
    /// Rumpf setzt und das den Ort selbst fragt. Sie liest die Funktion und
    /// nicht den Rumpf.
    #[test]
    fn an_einem_lokalen_ort_aendert_der_ortsbedarf_nichts() {
        for bedarf in JEDER_ORTSBEDARF {
            for fokus in JEDER_FOKUS {
                assert!(
                    ort_passt(bedarf, Ortsart::Lokal, fokus),
                    "{bedarf:?} sagt an einem lokalen Ort mit dem Fokus {fokus:?} nein"
                );
            }
        }
    }

    /// Jeder Ortsbedarf, fuer die Proben. Die Vollstaendigkeit haelt
    /// [`ort_passt`], das ueber ihn ohne Auffangzweig verzweigt; dass die
    /// Liste ihm folgt, haelt die Zahl hier mit der Zuordnung darunter.
    const JEDER_ORTSBEDARF: [Ortsbedarf; 5] = [
        Ortsbedarf::Ueberall,
        Ortsbedarf::Lokal,
        Ortsbedarf::LokalImDateifenster,
        Ortsbedarf::Beschreibbar,
        Ortsbedarf::NichtFern,
    ];

    /// An einem fernen Ort aendert der vierte Ortsbedarf nichts: jede
    /// Verbindung aus Bedarf und Fokus antwortet, wie sie vor den Archiven
    /// antwortete (E19 des Plans der Archive).
    ///
    /// Vor den Archiven trugen die fuenf Befehle mit
    /// [`Ortsbedarf::Beschreibbar`] den Wert [`Ortsbedarf::Ueberall`]; die
    /// erwartete Antwort steht deshalb fuer beide als ja da, und die zwei
    /// lokalen Werte antworten wie unter `aktiv_fern = true`. Der fuenfte Wert,
    /// [`Ortsbedarf::NichtFern`], ist die eine bewusste Aenderung am fernen
    /// Ort seitdem (261019) und steht als nein da.
    #[test]
    fn an_einem_fernen_ort_aendert_der_ortsbedarf_nichts() {
        for bedarf in JEDER_ORTSBEDARF {
            for fokus in JEDER_FOKUS {
                let vorher = match bedarf {
                    Ortsbedarf::Ueberall | Ortsbedarf::Beschreibbar => true,
                    Ortsbedarf::Lokal => false,
                    Ortsbedarf::LokalImDateifenster => fokus != Fokus::Dateifenster,
                    // Der fuenfte Wert kam am 261019 und graut bewusst aus:
                    // „Zur Zwischenablage springen“ trug vorher `Ueberall`.
                    Ortsbedarf::NichtFern => false,
                };
                assert_eq!(
                    ort_passt(bedarf, Ortsart::Fern, fokus),
                    vorher,
                    "{bedarf:?} antwortet an einem fernen Ort mit dem Fokus {fokus:?} anders"
                );
            }
        }
    }

    /// Die Befehle, die in einem Ordner einer Archivart ausgegraut sind, wo
    /// sie lokal zulaessig waeren: es gibt eine Lage, in der der Befehl mit
    /// lokalem Ort zulaessig ist und mit diesem nicht.
    fn ausgegraut_an(ort: Ortsart) -> Vec<Kommando> {
        let lagen = jede_lage();
        Kommando::KENNUNGEN
            .into_iter()
            .map(|(kommando, _)| kommando)
            .filter(|&kommando| {
                lagen
                    .iter()
                    .filter(|lage| lage.aktiv_ort == Ortsart::Lokal)
                    .any(|&lokal| {
                        zulaessig(kommando, lokal)
                            && !zulaessig(
                                kommando,
                                Lage {
                                    aktiv_ort: ort,
                                    ..lokal
                                },
                            )
                    })
            })
            .collect()
    }

    /// In einem Archiv sind genau diese Befehle ausgegraut, und keiner sonst
    /// (E14 des Plans der Archive), getrennt nach einem Archiv, in das KRK
    /// schreiben darf, und einer `.gz`-Datei, die allein lesbar ist.
    ///
    /// **Gemessen an der Regel und nicht am Ortsbedarf allein**, wie
    /// `an_einem_fernen_ort_sind_genau_diese_befehle_ausgegraut`. In einem
    /// beschreibbaren Archiv ist es die Liste von fern ohne „Zur
    /// Zwischenablage springen“ (`Ortsbedarf::NichtFern`, 261019): was einen
    /// lokalen Pfad braucht. In einer `.gz`-Datei kommen die fuenf dazu, die in den
    /// angezeigten Ordner schreiben oder aus ihm entfernen.
    ///
    /// **Was sie nicht sieht:** ob ein Befehl, der hier zulaessig bleibt, im
    /// Archiv wirkt oder meldet; Kopieren heraus wirkt (Schritt 4), Kopieren
    /// hinein, Verschieben, Umbenennen, Anlegen und Loeschen melden bis zu den
    /// Schritten 6 und 7 in ihren Zweigen beim Anwendungsdelegierten.
    #[test]
    fn im_archiv_sind_genau_diese_befehle_ausgegraut() {
        const LOKALER_PFAD: [Kommando; 12] = [
            Kommando::TerminalOeffnen,
            Kommando::ImTerminalBearbeiten,
            Kommando::MitStandardprogrammOeffnen,
            Kommando::Teilen,
            Kommando::OrdnerpfadKopieren,
            Kommando::EintragspfadKopieren,
            Kommando::LesezeichenAnlegen,
            Kommando::Bearbeiten,
            Kommando::TiefeSucheUmschalten,
            Kommando::InhaltssucheUmschalten,
            Kommando::UmbenennenStapel,
            Kommando::EditorRundweg,
        ];
        const SCHREIBEND: [Kommando; 5] = [
            Kommando::Verschieben,
            Kommando::InPapierkorb,
            Kommando::OrdnerAnlegen,
            Kommando::DateiAnlegen,
            Kommando::Umbenennen,
        ];
        let mut im_zip = ausgegraut_an(Ortsart::Archiv { beschreibbar: true });
        let mut im_gz = ausgegraut_an(Ortsart::Archiv {
            beschreibbar: false,
        });
        let mut erwartet_zip = LOKALER_PFAD.to_vec();
        let mut erwartet_gz: Vec<Kommando> =
            LOKALER_PFAD.iter().chain(&SCHREIBEND).copied().collect();
        for liste in [&mut im_zip, &mut im_gz, &mut erwartet_zip, &mut erwartet_gz] {
            liste.sort_by_key(|kommando| format!("{kommando:?}"));
        }
        assert_eq!(im_zip, erwartet_zip, "beschreibbares Archiv");
        assert_eq!(im_gz, erwartet_gz, "allein lesbares Archiv");

        // Kopieren, Navigation und Markierung bleiben auch in einer
        // `.gz`-Datei zulaessig: herauskopieren geht.
        let (blatt, appkit, krk) = OHNE_HINDERNIS;
        let gz_in_der_liste = Lage {
            aktiv_ort: Ortsart::Archiv {
                beschreibbar: false,
            },
            ..lage(blatt, appkit, krk, Fokus::Dateifenster)
        };
        for kommando in [
            Kommando::Kopieren,
            Kommando::Oeffnen,
            Kommando::OrdnerAufwaerts,
            Kommando::OrtZurueck,
            Kommando::OrtVor,
            Kommando::MarkierungUmschalten,
            Kommando::Pfadeingabe,
        ] {
            assert!(
                zulaessig(kommando, gz_in_der_liste),
                "{kommando:?} ist in einer .gz-Datei ausgegraut"
            );
        }
    }
}
