//! Der Weg von `secrets.txt` zwischen Platte und Speicher: lesen und
//! entsperren, verschliessen und schreiben, und die Uhr des
//! Schluesselmerkers (Schritt 5 des Plans
//! `261016-0306_*_plan-secrets-mit-sechs-feldern-schluesselmerker-und-verbindungen.md`).
//!
//! **Herausgehoben aus `editormodell.rs`, damit es ein Weg bleibt.** Bis zum
//! 261016 las und schrieb allein der Editor `secrets.txt`, und Leseroutine und
//! Schreibtyp standen in seinem Modell. Mit den Verbindungen lesen auch der
//! Klick auf ein Verbindungs-Lesezeichen und „Verbinden…“ die Datei; ein
//! zweiter Leseweg daneben haette die Sperre, die Grenze und die Abweisungen
//! ein zweites Mal formuliert. Hier stehen sie einmal:
//!
//! ```text
//!  geheimnisse_lesen(pfad, mittel) ──> bis_zur_grenze_lesen(GEHEIMNISGRENZE)
//!                                       leer?  Pin: neuer_schluessel (Festlegen)
//!                                              Schluessel: gesperrt, mittel_abgewiesen
//!                                       sonst: tresor::oeffnen_mittels
//!                                   ──> Entsperrt { stand, schluessel, eingegeben }
//!
//!  Chiffrat::verschliessen(stand, schluessel) ──> Chiffrat::schreiben(ziel)
//! ```
//!
//! # Die gemeinsame PIN jeder `secrets.txt`
//!
//! ```text
//!  befund_erheben(pfad, pruefstueck, heim) ──> Befund { lage, bezug, verweise, … }
//!  geheimnisse_lesen_am_bezug(pfad, mittel, bezug, …) ──> Oeffnungsfall
//!  umstellen(pfad, quelle, gemeinsamer)    ──> Umschluss::bauen ──> vollziehen
//!  umstellung_fahren(orte, alt, pin, neu)  ──> dasselbe je Datei
//! ```
//!
//! Schritt 4 des Plans
//! `261215-1945-plan-jede-secrets-txt-hinter-einer-gemeinsamen-pin.md`; was
//! entschieden wird, entscheidet `krk_core::heimordner::gemeinsam`, hier
//! stehen die Plattenzugriffe dazu. **Alle vier laufen auf einem Arbeitsfaden**
//! und fassen weder das Register noch den Merker an.
//!
//! [`geheimnisse_lesen`] bleibt daneben der Weg **ohne** Bezug: fuer die Datei
//! im Notizordner, wenn das Register nicht zugaenglich ist (`## Approach`,
//! Frage 4 des Plans), und fuer jeden, der den Schluessel der Datei schon hat,
//! also das Neuladen im Editor und die zwei Wege der Verbindungen.
//!
//! **Eine Datei wird nur ersetzt, wenn alles davon stimmt** ([`Umschluss`]):
//! ihr Inhalt ist ganz gelesen und, wenn sie verschlossen war, vom Verfahren
//! bestaetigt; das neue Chiffrat ist im Speicher wieder aufgegangen und gleicht
//! ihm Byte fuer Byte; Stempel **und** Inhalt auf der Platte sind noch die
//! gelesenen. Jeder andere Ausgang schreibt nichts. Geschrieben wird in eine
//! Nachbardatei, die allein diesem Vorgang gehoert ([`Chiffrat::schreiben`]),
//! also steht am Platz auch dann eine ganze Datei, wenn zwei zugleich schreiben.
//!
//! # `secrets.txt` geht allein als Chiffrat auf die Platte
//!
//! [`Chiffrat`] ist der eine Typ, den der Schreibweg nimmt; sein Feld ist
//! privat, und er entsteht an genau einer Stelle, dem privaten
//! `Chiffrat::bauen`, aus `tresor::verschliessen`. Zwei Eingaenge fuehren
//! dorthin: [`Chiffrat::verschliessen`] fuer einen Stand des Editors, in seiner
//! Sicherungsform, und [`Chiffrat::unveraendert`] fuer gelesene Bytes, so wie
//! sie sind. Die Probe `kein_weg_schreibt_klartext_nach_secrets_txt`
//! (`editormodell.rs`) liest diese Datei und das Modell des Editors zusammen
//! und haelt die Baustelle, das eine atomare Schreiben und die benannten Rufer
//! von [`Chiffrat::schreiben`].
//!
//! # Die Uhr des Merkers
//!
//! Der gemerkte Schluessel gilt zehn Minuten ab der Eingabe
//! (`krk_core::heimordner::schluesselmerker`), gemessen mit `CLOCK_MONOTONIC`
//! und nicht mit `std::time::Instant`, das im Ruhezustand stillsteht. **In
//! dieser Kiste liest allein [`wachzeit`] die Uhr**; die Probe
//! `die_wachzeit_wird_in_dieser_kiste_an_einer_stelle_gelesen` haelt das.
//! Geschrieben wird der Merker allein beim Anwendungsdelegierten
//! (`schluessel_merken`, `schluessel_verwerfen`); gelesen wird er ueber
//! [`gemerkter_schluessel`].
//!
//! # Die zwei Wege der Verbindungen (Schritte 6 und 7 des Plans der sechs Felder)
//!
//! ```text
//!  Geheimnisgang (Zweck Klick, Eintragen) ──> geprueftes Pruefstueck, Schluessel
//!
//!  Klick ──> verbindung_vorbereiten(pfad, name, schluessel)
//!              geheimnisse_lesen ──> geheimnisse::finden ──> verbindung::verbindungsziel
//!          ──> Verbindungsplan | Verbindungshindernis
//!
//!  „Verbinden…“ ──> anhaengen(pfad, entwurf, schluessel, leer_erlaubt)
//!              geheimnisse_lesen ──> name_frei ──> geheimnisse::hinzufuegen
//!              ──> Chiffrat::verschliessen ──> Chiffrat::schreiben
//!          ──> Anhaengausgang
//! ```
//!
//! **Beide laufen auf einem Arbeitsfaden und lesen den gesicherten Stand der
//! Platte**, nie den ungesicherten des Editors (Entscheidung 15). **Beide
//! nehmen allein einen Schluessel und nie eine PIN**: geprueft hat sie vorher
//! [`crate::geheimnisgang`], also entsteht hier kein Salz und wird hier nichts
//! gemerkt. Oeffnet der Schluessel die Datei nicht mehr, hat sie sich seit der
//! Pruefung geaendert, und der Rufer beginnt den Gang neu.
//! [`anhaengen`] ruft [`Chiffrat::schreiben`] neben den Wegen des Editors, wie
//! [`umstellen`] und [`umstellung_fahren`] auch, und die Probe
//! `kein_weg_schreibt_klartext_nach_secrets_txt` fuehrt jeden mit Namen.
//!
//! **Das Passwort reist hier als `Passwort` und nie als Text**: aus
//! [`verbindung_vorbereiten`] im [`Verbindungsplan::Einhaengen`] und im
//! [`Verbindungsplan::Sftp`], und in [`anhaengen`] im `Geheimnisentwurf`, den
//! [`Verbindungsentwurf::entwurf`] baut. Herausgegeben wird es allein an zwei
//! Stellen: in `appkit/verbinden.rs` an NetFS und in `anmeldehilfe.rs` an
//! `ssh`.
//!
//! **Was die zwei Wege tilgen und was nicht.** Der entschluesselte Text der
//! Datei steht in [`Entsperrt::stand`] und vorher in den entschluesselten
//! Bytes, beide in einem `Zeroizing`, und faellt getilgt, sobald der Gang
//! endet; ebenso der neue Text, den [`anhaengen`] verschliesst. Nicht getilgt
//! werden die uebrigen Felder des Eintrags neben dem Text (Name, Protokoll,
//! Adresse, Konto, Notizen), die inneren Arbeitsdaten der Verfahren und Reste,
//! die eine Zeichenkette beim Wachsen zuruecklaesst, etwa die der
//! Sicherungsform. `HowTo.md` sagt dem Nutzer dasselbe, unter „Was getilgt
//! wird und was nicht“.

use std::borrow::Cow;
use std::cell::RefCell;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use krk_core::ablage::atomar;
use krk_core::fern::Fernziel;
use krk_core::heimordner::eintraege::geheimnisse::{self, Geheimnisentwurf, Passwort, Suchfehler};
use krk_core::heimordner::gemeinsam::{
    self, Bezug, Bezugsabweisung, Dateilage, Gemeinsamkeit, Notizdateibefund, Oeffnungsfall,
    Pruefstueck,
};
use krk_core::heimordner::schluesselmerker::Schluesselmerker;
use krk_core::heimordner::tresor::{
    self, Kopf, Oeffnungsfehler, Oeffnungsmittel, Pin, Schluessel, Tresorfehler,
};
use krk_core::heimordner::verbindung::{self, Verbindungsziel, Zielfehler};
use krk_core::heimordner::{ALTER_GEHEIMNISNAME, Heimordner, Sonderdatei};
use krk_core::sprache::{Text, text};
use krk_core::text::Abweisung;
use krk_core::text::datei::{self, Lesehindernis};
use zeroize::Zeroizing;

use crate::editormodell::Stempel;

/// Die Grenze fuer das Lesen einer `secrets.txt`: die Editorgrenze fuer den
/// Klartext, dazu der Kopf und die 16 Byte Pruefwert von Poly1305 (Kopftabelle
/// im Modulkopf von `krk_core::heimordner::tresor`). Mehr kann ein Chiffrat
/// nicht tragen, dessen Klartext der Editor annimmt.
pub const GEHEIMNISGRENZE: u64 = datei::EDITORGRENZE + tresor::KOPFLAENGE as u64 + 16;

/// Die Bytes, die von einem verschluesselten Stand auf die Platte gehen.
///
/// **Ein eigener Typ, damit der Schreibweg fuer `secrets.txt` keinen
/// Klartext annehmen kann**: [`Chiffrat::schreiben`] nimmt allein diesen Wert,
/// und er entsteht an genau einer Stelle, im privaten `Chiffrat::bauen`, aus
/// `tresor::verschliessen`. Das Feld ist privat; die Probe
/// `kein_weg_schreibt_klartext_nach_secrets_txt` haelt die eine Baustelle.
#[derive(Debug)]
pub struct Chiffrat(Vec<u8>);

impl Chiffrat {
    /// Der Stand in seiner Sicherungsform, verschlossen mit dem gehaltenen
    /// Schluessel: frische Nonce, Salz und Parameter aus dem Schluessel,
    /// **keine Ableitung**. Die Sicherungsform zuerst, damit der Rundlauf
    /// derselbe ist wie bei `tasks.txt` (ein Stand ohne Schlussumbruch kommt
    /// mit einem zurueck).
    ///
    /// Eine Sicherungsform, die eine eigene Zeichenkette braucht (der Stand
    /// endet ohne Umbruch), tilgt sich beim Fallen.
    pub fn verschliessen(stand: &str, schluessel: &Schluessel) -> Result<Chiffrat, Tresorfehler> {
        let mut gewachsen: Option<Zeroizing<String>> = None;
        let form: &str = match datei::sicherungsform(stand) {
            Cow::Borrowed(form) => form,
            Cow::Owned(form) => gewachsen.insert(Zeroizing::new(form)),
        };
        Self::bauen(form.as_bytes(), schluessel)
    }

    /// Genau diese Bytes, verschlossen: keine Sicherungsform, also bleiben
    /// Bytefolgenmarke, Zeilenenden und ein fehlender Schlussumbruch. Fuer eine
    /// Datei, die unter einen anderen Schluessel kommt, ohne dass sie jemand
    /// bearbeitet hat.
    pub fn unveraendert(bytes: &[u8], schluessel: &Schluessel) -> Result<Chiffrat, Tresorfehler> {
        Self::bauen(bytes, schluessel)
    }

    /// Verschliesst und macht die Gegenprobe: **ein Wert dieses Typs ist im
    /// Speicher schon einmal wieder aufgegangen** und hat die Bytes ergeben,
    /// aus denen er entstand. Er ersetzt auf der Platte den einzigen Bestand,
    /// also wird er vorher geprueft und nicht nachher. Geht er nicht auf, ist
    /// das ein Versagen der Verschluesselung.
    fn bauen(klartext: &[u8], schluessel: &Schluessel) -> Result<Chiffrat, Tresorfehler> {
        let bytes = tresor::verschliessen(klartext, schluessel)?;
        let geht_auf = tresor::oeffnen_mit(&bytes, schluessel)
            .map(Zeroizing::new)
            .is_ok_and(|zurueck| zurueck.as_slice() == klartext);
        if !geht_auf {
            return Err(Tresorfehler::Verschluesselung);
        }
        Ok(Chiffrat(bytes))
    }

    /// Der Schreibweg des Alltags: atomar, erst in die Nachbardatei, dann
    /// `rename`. Die Nachbardatei traegt damit zu keinem Zeitpunkt Klartext.
    ///
    /// **Jeder Vorgang schreibt in eine eigene Nachbardatei**
    /// (`atomar::schreiben_je_vorgang`): an einer `secrets.txt` haelt KRK keine
    /// Sperre, und zugleich schreiben koennen zwei Faeden der Umstellung, die
    /// dieselbe Datei unter zwei Pfaden kennen, der Editor daneben und eine
    /// zweite Instanz. Am Platz steht dann immer eine ganze Datei, die des
    /// letzten.
    ///
    /// **Durch eine Verknuepfung wird an ihr Ziel geschrieben.** `rename`
    /// ersetzte sonst die Verknuepfung, und am Ziel bliebe der alte Inhalt
    /// liegen, beim ersten Verschluesseln also der Klartext. Eine Verknuepfung
    /// ohne Ziel ist ein Fehler, und sie bleibt, was sie ist.
    pub fn schreiben(&self, ziel: &Path) -> io::Result<()> {
        atomar::schreiben_je_vorgang(&Self::schreibziel(ziel)?, &mut self.0.as_slice())
    }

    /// Das Ziel ohne Verknuepfung, siehe [`Self::schreiben`].
    fn schreibziel(ziel: &Path) -> io::Result<Cow<'_, Path>> {
        let ist_verknuepfung = match std::fs::symlink_metadata(ziel) {
            Ok(angaben) => angaben.file_type().is_symlink(),
            Err(fehler) if fehler.kind() == io::ErrorKind::NotFound => false,
            Err(fehler) => return Err(fehler),
        };
        Ok(if ist_verknuepfung {
            Cow::Owned(std::fs::canonicalize(ziel)?)
        } else {
            Cow::Borrowed(ziel)
        })
    }

    /// Die erste Haelfte von [`Self::schreiben`], allein fuer die Proben, die
    /// zwischen Nachbardatei und `rename` anhalten.
    #[cfg(test)]
    pub fn vorbereiten(&self, ziel: &Path) -> io::Result<atomar::Nachbardatei> {
        atomar::vorbereiten_je_vorgang(&Self::schreibziel(ziel)?, &mut self.0.as_slice())
    }
}

/// Eine entsperrte `secrets.txt`: der Stand und der Schluessel, mit dem jede
/// Sicherung verschliesst.
///
/// **Der Stand tilgt sich beim Fallen**, denn er traegt jedes Passwort der
/// Datei: Klick und „Verbinden…“ lassen ihn am Ende ihres Fadens fallen, und
/// der Editor nimmt ihn ueber `std::mem::take` heraus, sodass in seinem Fall
/// eine leere Zeichenkette faellt und der Text im Editor weiterlebt. `Debug`
/// zeigt ihn nicht
/// (`issues/261016-0532_*_howto-verspricht-ein-tilgen-des-verbindungspassworts-das-klick-und-anhaengeweg-nicht-halten.md`).
pub struct Entsperrt {
    /// Der Klartext in gehaltener Form, getilgt beim Fallen.
    pub stand: Zeroizing<String>,
    /// Der Schluessel aus dem Oeffnen oder, bei einer leeren Datei, aus der
    /// eben festgelegten PIN.
    pub schluessel: Schluessel,
    /// Ob auf der Platte ein Kopf steht: falsch allein fuer eine leere Datei.
    pub kopf_auf_platte: bool,
    /// Ob der Schluessel aus einer eben geprueften Eingabe stammt (Oeffnen
    /// mit PIN, Festlegen). **Nur dann darf er gemerkt werden**; ein Oeffnen
    /// mit einem gehaltenen Schluessel verlaengert keine Frist (Entscheidung 3
    /// des Plans).
    pub eingegeben: bool,
}

impl std::fmt::Debug for Entsperrt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Entsperrt")
            .field("stand", &format_args!("<{} Bytes>", self.stand.len()))
            .field("schluessel", &self.schluessel)
            .field("kopf_auf_platte", &self.kopf_auf_platte)
            .field("eingegeben", &self.eingegeben)
            .finish()
    }
}

/// Warum [`geheimnisse_lesen`] nichts entsperrt hat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gesperrt {
    /// Die Abweisung im Wortlaut des Editors: Pfad und Grund.
    pub abweisung: Abweisung,
    /// Ob das Mittel selbst abgewiesen wurde: die PIN ist falsch, der
    /// Schluessel gehoert nicht zur Datei, oder ein Byte ist veraendert, oder
    /// ein Schluessel kam an eine leere Datei. Der Rufer verwirft dann einen
    /// gemerkten Schluessel und fragt nach der PIN (Entscheidung 6 des Plans).
    pub mittel_abgewiesen: bool,
    /// Ob die Datei leer gelesen wurde; die PIN wird dann festgelegt und
    /// nicht eingegeben.
    pub datei_leer: bool,
}

/// Eine Abweisung fuer `secrets.txt`, im Wortlaut des Editors: der Pfad,
/// "laesst sich nicht im Editor oeffnen:" und der Grund.
///
/// **`KeinGueltigesZiel` und kein neuer Wert**, weil der Satz passt und die
/// Behandlung dieselbe ist: der bisherige Stand bleibt, der Grund geht in die
/// Statuszeile. Fuer eine falsche PIN und ein veraendertes Byte ist der Grund
/// derselbe, `Oeffnungsfehler::meldung`.
#[must_use]
pub fn gesperrt(pfad: &Path, grund: String) -> Abweisung {
    Abweisung::KeinGueltigesZiel {
        pfad: pfad.to_path_buf(),
        grund,
        mangel: false,
    }
}

/// Die ganze Datei, hoechstens [`GEHEIMNISGRENZE`].
fn ganz_lesen(pfad: &Path) -> Result<Vec<u8>, Lesehindernis> {
    datei::bis_zur_grenze_lesen(
        pfad,
        GEHEIMNISGRENZE,
        datei::Platzhalterregel::Laden,
        &|| true,
    )
}

/// Der Satzteil zu einem Lesehindernis an `secrets.txt`, und ob es am Vorrat
/// an Deskriptoren liegt.
fn lesegrund(hindernis: Lesehindernis) -> (&'static str, bool) {
    let (grund, mangel) = match hindernis {
        Lesehindernis::ZuGross => (Text::EditorGeheimnisseZuGross, false),
        Lesehindernis::KeineDatei => (Text::EditorKeineGewoehnlicheDatei, false),
        Lesehindernis::Deskriptormangel => (Text::EditorGeheimnisseKeinDateizugriff, true),
        // `Platzhalter` und `Abgebrochen` sind unter `Laden` und einem
        // `weiter`, das nie nein sagt, unerreichbar; sie bekommen den Satz
        // eines Lesefehlers.
        Lesehindernis::Fehler | Lesehindernis::Platzhalter | Lesehindernis::Abgebrochen => {
            (Text::EditorGeheimnisseNichtLesbar, false)
        }
    };
    (text(grund), mangel)
}

/// Die Abweisung zu einem Lesehindernis.
pub fn unlesbar(pfad: &Path, hindernis: Lesehindernis) -> Abweisung {
    let (grund, mangel) = lesegrund(hindernis);
    Abweisung::KeinGueltigesZiel {
        pfad: pfad.to_path_buf(),
        grund: grund.to_owned(),
        mangel,
    }
}

/// Der Stand des Editors aus entschluesselten Bytes; eine Abweisung, wenn sie
/// kein UTF-8 sind.
///
/// Gewandelt wird geliehen und in genau eine neue Zeichenkette, die sich beim
/// Fallen tilgt; die Bytes tilgt das `Zeroizing` des Rufers.
/// `datei::einlesen` naehme sie und liesse sie bei einem Fehler ungetilgt
/// fallen.
pub fn stand_aus(pfad: &Path, klartext: &[u8]) -> Result<Zeroizing<String>, Abweisung> {
    std::str::from_utf8(klartext)
        .map(|text| Zeroizing::new(datei::gehaltene_form(text).into_owned()))
        .map_err(|_| Abweisung::NichtAlsTextLesbar {
            pfad: pfad.to_path_buf(),
        })
}

/// Liest `secrets.txt` und entsperrt sie mit dem Mittel des Rufers; laeuft
/// auf einem Arbeitsfaden, weil die Ableitung aus einer PIN rund eine halbe
/// Sekunde kostet.
///
/// **Die Leere wird an den gelesenen Bytes entschieden und nicht an einem
/// `stat(2)` davor**: null Bytes heisst neue Datei, und mit einer PIN entsteht
/// der Schluessel dann aus der eben festgelegten PIN mit frischem Salz.
/// **Mit einem Schluessel entsteht keine neue Datei**: eine neue Datei bekommt
/// ein frisches Salz, also gehoert zu ihr kein gehaltener Schluessel, und die
/// Antwort ist [`Gesperrt::mittel_abgewiesen`] mit [`Gesperrt::datei_leer`]
/// (Entscheidung 6 des Plans). Geschrieben wird hier nichts; eine leere Datei
/// bleibt leer, bis gesichert wird.
///
/// Jeder Fehler ist eine Abweisung mit genau einem Grund: fuer eine falsche PIN,
/// einen fremden Schluessel und eine veraenderte Datei derselbe, fuer einen
/// beschaedigten Kopf der Schaden, fuer ein Versagen des Systems dessen Satz.
pub fn geheimnisse_lesen(pfad: &Path, mittel: &Oeffnungsmittel) -> Result<Entsperrt, Gesperrt> {
    let ohne_mittel = |abweisung| Gesperrt {
        abweisung,
        mittel_abgewiesen: false,
        datei_leer: false,
    };
    let bytes = ganz_lesen(pfad).map_err(|hindernis| ohne_mittel(unlesbar(pfad, hindernis)))?;
    let (klartext, schluessel, eingegeben) = if bytes.is_empty() {
        match mittel {
            Oeffnungsmittel::Pin(pin) => {
                let schluessel = tresor::neuer_schluessel(pin)
                    .map_err(|fehler| ohne_mittel(gesperrt(pfad, fehler.meldung())))?;
                (Zeroizing::new(Vec::new()), schluessel, true)
            }
            Oeffnungsmittel::Schluessel(_) => {
                return Err(Gesperrt {
                    abweisung: gesperrt(pfad, text(Text::EditorOhnePin).to_owned()),
                    mittel_abgewiesen: true,
                    datei_leer: true,
                });
            }
        }
    } else {
        let geoeffnet = tresor::oeffnen_mittels(&bytes, mittel).map_err(|fehler| Gesperrt {
            abweisung: gesperrt(pfad, fehler.meldung()),
            mittel_abgewiesen: fehler == Oeffnungsfehler::PinFalschOderVeraendert,
            datei_leer: false,
        })?;
        (
            Zeroizing::new(geoeffnet.klartext),
            geoeffnet.schluessel,
            geoeffnet.eingegeben,
        )
    };
    let stand = stand_aus(pfad, &klartext).map_err(ohne_mittel)?;
    Ok(Entsperrt {
        stand,
        schluessel,
        kopf_auf_platte: !bytes.is_empty(),
        eingegeben,
    })
}

// ---------------------------------------------------------------------------
// Die gemeinsame PIN: Befund, Oeffnen am Bezug, Umstellen
// ---------------------------------------------------------------------------

/// Was vor dem ersten Blatt ueber eine `secrets.txt` bekannt ist; erhoben in
/// [`befund_erheben`].
#[derive(Debug, Clone)]
#[must_use = "ohne Befund ist nicht entschieden, was der Nutzer gefragt wird"]
pub struct Befund {
    /// Leer, Klartext oder verschlossen.
    pub lage: Dateilage,
    /// Woran die gemeinsame PIN geprueft wird.
    pub bezug: Bezug,
    /// Die Zahl der harten Verweise auf den Inhalt. Ueber eins behaelt jeder
    /// andere Name nach dem Schreiben den alten Inhalt, denn das atomare
    /// Schreiben trennt ihn ab.
    pub verweise: u64,
    /// Der Pfad ohne Verknuepfungen; unter ihm steht die Datei im Register.
    pub aufgeloest: PathBuf,
    /// Ob es die Datei im Notizordner ist, die die gemeinsame PIN fuehrt.
    pub ist_notizdatei: bool,
}

/// Erhebt den [`Befund`]. Schreibt nichts und leitet nicht ab.
///
/// **Eine Datei im Klartext, die sich nicht verschluesseln laesst**, also eine
/// zu grosse oder eine ohne UTF-8, weist schon der Befund ab: der Nutzer soll
/// nicht erst zustimmen und eine PIN eingeben.
///
/// `heim` ist der geltende Notizordner, sonst der Schutzort; `None` allein,
/// wenn es keinen von beiden gibt.
pub fn befund_erheben(
    pfad: &Path,
    pruefstueck: Option<Pruefstueck>,
    heim: Option<&Heimordner>,
) -> Result<Befund, Abweisung> {
    use std::os::unix::fs::MetadataExt;
    let anfang = datei::anlesen(
        pfad,
        tresor::KOPFLAENGE as u64,
        datei::Platzhalterregel::Laden,
        &|| true,
    )
    .map_err(|hindernis| unlesbar(pfad, hindernis))?;
    let nicht_lesbar = |_| unlesbar(pfad, Lesehindernis::Fehler);
    let aufgeloest = std::fs::canonicalize(pfad).map_err(nicht_lesbar)?;
    let verweise = std::fs::metadata(&aufgeloest)
        .map_err(nicht_lesbar)?
        .nlink();
    let lage = Dateilage::aus_anfang(&anfang);
    if lage == Dateilage::Klartext {
        klartext_pruefen(&aufgeloest).map_err(|hindernis| match hindernis {
            Some(hindernis) => unlesbar(pfad, hindernis),
            None => Abweisung::NichtAlsTextLesbar {
                pfad: pfad.to_path_buf(),
            },
        })?;
    }
    Ok(Befund {
        lage,
        bezug: Bezug::bestimmen(pruefstueck, || notizdatei_befund(heim)),
        verweise,
        aufgeloest,
        ist_notizdatei: heim.is_some_and(|heim| ist_notizdatei(heim, pfad)),
    })
}

/// Ob eine Datei im Klartext unter die Grenze passt und Text ist; `Err(None)`
/// heisst, sie ist keiner.
fn klartext_pruefen(pfad: &Path) -> Result<(), Option<Lesehindernis>> {
    let bytes = Zeroizing::new(ganz_lesen(pfad).map_err(Some)?);
    if bytes.len() as u64 > datei::EDITORGRENZE {
        return Err(Some(Lesehindernis::ZuGross));
    }
    std::str::from_utf8(&bytes).map(|_| ()).map_err(|_| None)
}

/// Der Pfad von `secrets.txt` im Notizordner, in der geschriebenen Form.
fn notizdatei(heim: &Heimordner) -> PathBuf {
    heim.geschrieben()
        .join(Sonderdatei::Geheimnisse.dateiname())
}

/// Ob `pfad` die `secrets.txt` des Notizordners ist, unter jeder Schreibweise.
///
/// **Im Zweifel nein, anders als [`Heimordner::sonderdatei_genau`]**, die ja
/// sagt, wenn sie eine Seite nicht erheben kann: hier haengt das Ersetzen der
/// gemeinsamen PIN an der Antwort, und den Klartextschutz traegt schon der Name
/// der Datei. Fragt die Platte,
/// wenn der Pfadtext nicht genuegt, und laeuft deshalb auf einem Arbeitsfaden.
pub fn ist_notizdatei(heim: &Heimordner, pfad: &Path) -> bool {
    heim.sonderdatei_genau(pfad) == Some(Sonderdatei::Geheimnisse)
        && (heim.sonderdatei(pfad).is_some() || std::fs::metadata(notizdatei(heim)).is_ok())
}

/// Woran KRK eine schon bestehende PIN erkennt, wenn im Register keine steht:
/// `secrets.txt` im Notizordner und, solange es die nicht gibt, die Datei unter
/// ihrem frueheren Namen.
///
/// Die fruehere benennt erst F2 um. Liefe die Frage an ihr vorbei, liesse KRK
/// neben ihrer PIN eine zweite festlegen. Hier wird sie allein gelesen.
fn notizdatei_befund(heim: Option<&Heimordner>) -> Notizdateibefund {
    let Some(heim) = heim else {
        return Notizdateibefund::Fehlt;
    };
    match geheimnis_im_ordner(heim, Sonderdatei::Geheimnisse.dateiname()) {
        Notizdateibefund::Fehlt => geheimnis_im_ordner(heim, ALTER_GEHEIMNISNAME),
        befund => befund,
    }
}

/// Was unter einem Namen im Notizordner steht, ganz gelesen.
///
/// **`Fehlt` ist die enge Antwort**, weil an ihr haengt, dass eine PIN
/// festgelegt werden darf: der Name ist frei, und entweder steht der Notizordner
/// selbst, oder auch sein Name ist frei, und der Ordner darueber steht
/// ([`ordner_steht`]). Fuehrt der Notizordner oder die Datei als Verknuepfung
/// ins Leere, ist sie nicht erreichbar. Eine Datei ueber [`GEHEIMNISGRENZE`]
/// gilt als nicht lesbar, auch wenn sie Klartext waere.
fn geheimnis_im_ordner(heim: &Heimordner, name: &str) -> Notizdateibefund {
    let datei = heim.geschrieben().join(name);
    match anwesenheit(&datei) {
        Anwesenheit::Da => match ganz_lesen(&datei) {
            Ok(bytes) => Notizdateibefund::Gelesen(Zeroizing::new(bytes)),
            Err(hindernis) => match anwesenheit_des_ziels(&datei) {
                // Eine Verknuepfung ins Leere, oder die Datei ist eben
                // verschwunden.
                Anwesenheit::Fehlt | Anwesenheit::NichtErreichbar => {
                    Notizdateibefund::NichtErreichbar
                }
                Anwesenheit::Da | Anwesenheit::Unklar(_) => {
                    Notizdateibefund::NichtLesbar(lesegrund(hindernis).0.to_owned())
                }
            },
        },
        Anwesenheit::Fehlt => Notizdateibefund::Fehlt,
        Anwesenheit::NichtErreichbar if ist_nicht_angelegt(heim.geschrieben()) => {
            Notizdateibefund::Fehlt
        }
        Anwesenheit::NichtErreichbar => Notizdateibefund::NichtErreichbar,
        Anwesenheit::Unklar(grund) => Notizdateibefund::NichtLesbar(grund),
    }
}

/// Ob es diesen Notizordner nicht gibt, waehrend der Ordner darueber steht; ein
/// Ordner auf einem fehlenden Laufwerk ist deshalb nicht gemeint.
///
/// Er ist dann noch nie angelegt worden, oder jemand hat ihn entfernt: beides
/// sieht gleich aus, und wer es unterscheiden muss, fragt das Register. Fragt
/// die Platte, laeuft also auf einem Arbeitsfaden.
pub fn ist_nicht_angelegt(notizordner: &Path) -> bool {
    anwesenheit(notizordner) == Anwesenheit::Fehlt
}

/// Ob unter einem Namen etwas steht.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Anwesenheit {
    /// Unter dem Namen steht etwas, vielleicht eine Verknuepfung ins Leere.
    Da,
    /// Der Name ist frei, und sein Ordner steht ([`ordner_steht`]).
    Fehlt,
    /// Der Name ist frei, und sein Ordner steht nicht oder nicht sicher.
    NichtErreichbar,
    /// Das System verweigert die Auskunft; sein Grund.
    Unklar(String),
}

/// Fragt den Namen selbst, also nicht das Ziel einer Verknuepfung.
fn anwesenheit(pfad: &Path) -> Anwesenheit {
    match std::fs::symlink_metadata(pfad) {
        Ok(_) => Anwesenheit::Da,
        Err(fehler) if fehler.kind() == io::ErrorKind::NotFound => {
            if pfad.parent().is_some_and(ordner_steht) {
                Anwesenheit::Fehlt
            } else {
                Anwesenheit::NichtErreichbar
            }
        }
        Err(fehler) => Anwesenheit::Unklar(fehler.to_string()),
    }
}

/// [`anwesenheit`] am Ende der Verknuepfungen; [`Anwesenheit::Fehlt`] kommt
/// hier nicht vor, weil der Ordner des Ziels nicht bekannt ist.
fn anwesenheit_des_ziels(pfad: &Path) -> Anwesenheit {
    match std::fs::metadata(pfad) {
        Ok(_) => Anwesenheit::Da,
        Err(fehler) if fehler.kind() == io::ErrorKind::NotFound => Anwesenheit::NichtErreichbar,
        Err(fehler) => Anwesenheit::Unklar(fehler.to_string()),
    }
}

/// Wo macOS Datentraeger und Freigaben einhaengt.
const EINHAENGEORTE: [&str; 2] = ["/Volumes", "/net"];

/// Ob der Ordner dasteht und, unter einem der [`EINHAENGEORTE`], sein Laufwerk
/// auch eingehaengt ist.
fn ordner_steht(ordner: &Path) -> bool {
    ordner_steht_neben(ordner, &EINHAENGEORTE.map(Path::new))
}

/// [`ordner_steht`] mit hereingereichten Einhaengeorten.
///
/// **Ein Ordner unter `/Volumes` beweist kein Laufwerk**: nach einem
/// unsauberen Auswurf bleibt dort ein leerer stehen, und in ihm „fehlt“ jede
/// Datei. Eingehaengt ist ein Laufwerk, wenn der Ordner auf einem anderen
/// Geraet liegt als der Einhaengeort. Gefragt wird am aufgeloesten Pfad, also
/// zaehlt auch ein Ordner, der ueber eine Verknuepfung dorthin fuehrt, und der
/// Einhaengeort wird an Geraet und Inode erkannt statt am Text, also auch in
/// anderer Gross- und Kleinschreibung. Einen leeren Einhaengepunkt an anderer
/// Stelle erkennt die Funktion nicht.
fn ordner_steht_neben(ordner: &Path, einhaengeorte: &[&Path]) -> bool {
    use std::os::unix::fs::MetadataExt;
    let Ok(aufgeloest) = std::fs::canonicalize(ordner) else {
        return false;
    };
    let Ok(angaben) = std::fs::metadata(&aufgeloest) else {
        return false;
    };
    let kennung = |pfad: &Path| {
        std::fs::metadata(pfad)
            .ok()
            .map(|angaben| (angaben.dev(), angaben.ino()))
    };
    let ueber_ihm: Vec<_> = aufgeloest.ancestors().filter_map(kennung).collect();
    let eingehaengt = einhaengeorte
        .iter()
        .filter_map(|ort| kennung(ort))
        .filter(|ort| ueber_ihm.contains(ort))
        .all(|(geraet, _)| geraet != angaben.dev());
    angaben.is_dir() && eingehaengt
}

/// Ob das Mittel die gemeinsame PIN oder der gemeinsame Schluessel ist; ohne
/// Bezug ([`Bezug::Keiner`]) **legt eine PIN ihn fest**, mit frischem Salz.
/// Leitet ab, schreibt nichts.
///
/// Der Rufer schreibt nach [`Gemeinsamkeit::Ja`] das Pruefstueck, wenn
/// [`Bezug::pruefstueck_fehlt`] es sagt, **bevor** eine Datei unter den
/// Schluessel kommt: ein festgelegter entsteht kein zweites Mal.
///
/// Ein gehaltener Schluessel gilt ohne Bezug nicht.
pub fn gemeinsamen_schluessel_fragen(
    bezug: &Bezug,
    mittel: &Oeffnungsmittel,
) -> Result<Gemeinsamkeit, Bezugsabweisung> {
    match (bezug, mittel) {
        (Bezug::Keiner, Oeffnungsmittel::Pin(pin)) => tresor::neuer_schluessel(pin)
            .map(Gemeinsamkeit::Ja)
            .map_err(Bezugsabweisung::System),
        (Bezug::Keiner, Oeffnungsmittel::Schluessel(_)) => Ok(Gemeinsamkeit::Nein),
        (Bezug::Pruefstueck(_) | Bezug::Notizdatei(_) | Bezug::Unbestimmt(_), _) => {
            bezug.fragen(mittel)
        }
    }
}

/// Was [`geheimnisse_lesen_am_bezug`] gelesen und entschieden hat.
#[derive(Debug)]
#[must_use = "traegt den Klartext oder die naechste Frage"]
pub struct Bezugslesung {
    /// Was folgt; den Stand des Editors baut [`stand_aus`] aus dem Klartext.
    pub fall: Oeffnungsfall,
    /// Was beim Lesen auf der Platte stand; [`Dateilage::Chiffrat`] heisst, ein
    /// Kopf steht da.
    pub lage: Dateilage,
}

/// Warum [`geheimnisse_lesen_am_bezug`] zu keiner Entscheidung kam.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Bezugslesefehler {
    /// Die Datei laesst sich nicht lesen.
    Datei(Abweisung),
    /// Die gemeinsame PIN ist nicht zu erfahren, oder das System versagte.
    Bezug(Bezugsabweisung),
}

/// Liest eine `secrets.txt` und entscheidet, was aus der Eingabe folgt, nach
/// `gemeinsam::oeffnungsfall`. **Schreibt nichts**; umgestellt wird ueber
/// [`umstellen`], das neu liest.
///
/// Eine leere Datei bekommt den gemeinsamen Schluessel; ein neuer entsteht
/// allein ohne Bezug ([`gemeinsamen_schluessel_fragen`]). Eine Datei im
/// Klartext wird abgewiesen: ihr Rufer fragt die gemeinsame PIN und stellt sie
/// nach der Zustimmung des Nutzers um.
pub fn geheimnisse_lesen_am_bezug(
    pfad: &Path,
    mittel: &Oeffnungsmittel,
    bezug: &Bezug,
    ist_notizdatei: bool,
) -> Result<Bezugslesung, Bezugslesefehler> {
    let bytes = ganz_lesen(pfad)
        .map(Zeroizing::new)
        .map_err(|hindernis| Bezugslesefehler::Datei(unlesbar(pfad, hindernis)))?;
    let gemeinsamkeit =
        gemeinsamen_schluessel_fragen(bezug, mittel).map_err(Bezugslesefehler::Bezug)?;
    Ok(Bezugslesung {
        fall: gemeinsam::oeffnungsfall(gemeinsamkeit, mittel, &bytes, ist_notizdatei),
        lage: Dateilage::aus_anfang(&bytes),
    })
}

/// Womit der heutige Inhalt einer Datei zu gewinnen ist, die unter einen
/// anderen Schluessel kommt.
#[derive(Debug)]
pub enum Umstellquelle<'a> {
    /// Sie liegt im Klartext da, und der Nutzer hat dem Verschluesseln
    /// zugestimmt. Ist sie inzwischen etwas anderes, gilt sie als veraendert;
    /// verschlossene Bytes werden so nie ein zweites Mal verschlossen.
    Klartext,
    /// Sie liegt unter diesem Schluessel.
    Schluessel(&'a Schluessel),
    /// Sie liegt unter dieser frueheren PIN.
    Pin(&'a Pin),
    /// Die PIN wird geaendert: sie liegt unter dem bisherigen gemeinsamen
    /// Schluessel oder, bei anderem Salz, unter der bisherigen PIN. An einer
    /// leeren Datei ist dann nichts zu tun.
    Pinwechsel {
        /// Der bisherige gemeinsame Schluessel.
        schluessel: &'a Schluessel,
        /// Die bisherige PIN.
        pin: &'a Pin,
    },
}

/// Wie eine Datei unter den neuen Schluessel kam.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Umstellerfolg {
    /// Sie ist geschrieben.
    Umgestellt,
    /// Geschrieben wurde nichts: sie oeffnet schon mit dem neuen Schluessel,
    /// oder sie ist leer und beim Wechsel der PIN nicht umzustellen.
    SchonNeu,
}

/// Warum eine Datei nicht umgestellt ist. **Sie steht Byte fuer Byte da wie
/// vorher.**
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Umstellhindernis {
    /// Es gibt sie nicht, und ihr Ordner steht. Allein hieran darf ein Ort aus
    /// dem Register fallen.
    Fehlt,
    /// Ihr Ordner oder ihr Laufwerk ist nicht da, oder der Pfad ist eine
    /// Verknuepfung ins Leere.
    OrdnerFehlt,
    /// Ein anderes Programm hat sie waehrend des Vorgangs veraendert.
    Veraendert,
    /// Beim Wechsel der PIN liegt sie als Text im Klartext da. Sie hat also keine
    /// PIN, und verschluesselt wird sie allein nach einer Frage, mit F4.
    Unverschluesselt,
    /// Sie laesst sich nicht lesen, ist zu gross, kein UTF-8, oder ihr Kopf ist
    /// beschaedigt, ausserhalb eines Wechsels der PIN auch weil sie entgegen der
    /// Erwartung Klartext ist.
    NichtLesbar(Abweisung),
    /// Das Verschliessen oder das Schreiben ist gescheitert; der Grund.
    NichtGeschrieben(String),
    /// Keiner der genannten Schluessel oeffnet sie.
    PasstNicht,
}

/// Was je Datei aus einer Umstellung wurde.
pub type Umstellergebnis = Result<Umstellerfolg, Umstellhindernis>;

/// Eine Datei, die jetzt unter dem neuen Schluessel liegt.
pub struct Umgestellt {
    /// Ihr Inhalt als Stand des Editors, getilgt beim Fallen.
    pub stand: Zeroizing<String>,
    /// Ob dafuer geschrieben wurde.
    pub erfolg: Umstellerfolg,
    /// Der Pfad ohne Verknuepfungen, fuer das Register.
    pub aufgeloest: PathBuf,
    /// Der Stempel zum Stand, fuer die Frage nach einer fremden Aenderung.
    pub stempel: Option<Stempel>,
}

impl std::fmt::Debug for Umgestellt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Umgestellt")
            .field("stand", &format_args!("<{} Bytes>", self.stand.len()))
            .field("erfolg", &self.erfolg)
            .field("aufgeloest", &self.aufgeloest)
            .field("stempel", &self.stempel)
            .finish()
    }
}

/// Bringt eine `secrets.txt` unter den gemeinsamen Schluessel, Byte fuer Byte
/// mit demselben Inhalt, und liefert ihn als Stand.
///
/// **Das Pruefstueck zu `gemeinsamer` steht dann schon im Register**: sonst
/// laege die Datei nach einem Absturz unter einem Schluessel, dessen PIN KRK
/// nicht als die gemeinsame kennt. Die Regeln des Schreibens stehen an
/// [`Umschluss`].
pub fn umstellen(
    pfad: &Path,
    quelle: &Umstellquelle<'_>,
    gemeinsamer: &Schluessel,
) -> Result<Umgestellt, Umstellhindernis> {
    Umschluss::bauen(pfad, quelle, gemeinsamer)?
        .vollziehen(|ziel, chiffrat| chiffrat.schreiben(ziel))
}

/// Stellt die Dateien einer Laufwerksgruppe nach einer Aenderung der PIN
/// nacheinander um und meldet jede, sobald sie entschieden ist; die erste
/// ungemeldete ist damit die, auf die gewartet wird.
///
/// Eine gescheiterte haelt die naechste nicht auf und bleibt unter der
/// bisherigen PIN. **Eine, die sich unterdessen geaendert hat, kommt einmal neu
/// dran**: kennt ein zweiter Faden dieselbe Datei unter einem anderen Pfad, war
/// er es, und sie liegt schon unter der neuen PIN.
pub fn umstellung_fahren(
    orte: &[PathBuf],
    bisheriger: &Schluessel,
    bisherige_pin: &Pin,
    neuer: &Schluessel,
    melden: impl FnMut(&Path, Umstellergebnis),
) {
    umstellung_fahren_ueber(
        orte,
        &Umstellquelle::Pinwechsel {
            schluessel: bisheriger,
            pin: bisherige_pin,
        },
        neuer,
        |ziel, chiffrat| chiffrat.schreiben(ziel),
        melden,
    );
}

/// [`umstellung_fahren`] mit hereingereichtem Schreibweg, fuer die Proben.
fn umstellung_fahren_ueber(
    orte: &[PathBuf],
    quelle: &Umstellquelle<'_>,
    neuer: &Schluessel,
    mut schreiben: impl FnMut(&Path, &Chiffrat) -> io::Result<()>,
    mut melden: impl FnMut(&Path, Umstellergebnis),
) {
    for ort in orte {
        let ergebnis = mit_zweitem_versuch(|| {
            Umschluss::bauen(ort, quelle, neuer)
                .and_then(|umschluss| umschluss.vollziehen(&mut schreiben))
                .map(|umgestellt| umgestellt.erfolg)
        });
        melden(ort, ergebnis);
    }
}

/// Ein zweiter Versuch allein nach [`Umstellhindernis::Veraendert`]; warum, sagt
/// [`umstellung_fahren`].
fn mit_zweitem_versuch(mut versuchen: impl FnMut() -> Umstellergebnis) -> Umstellergebnis {
    match versuchen() {
        Err(Umstellhindernis::Veraendert) => versuchen(),
        entschieden => entschieden,
    }
}

/// Eine gelesene Datei samt dem Chiffrat, das sie ersetzen soll; auf der Platte
/// hat sich noch nichts bewegt.
///
/// In dieser Reihenfolge, und **jeder Fehler endet ohne einen Schreibzugriff**:
///
/// 1. [`Self::bauen`]: den Pfad aufloesen, den Stempel nehmen, die ganze Datei
///    lesen, den Inhalt gewinnen, Groesse und UTF-8 pruefen und verschliessen,
///    samt der Gegenprobe im Speicher ([`Chiffrat::unveraendert`]).
/// 2. [`Self::vollziehen`]: Stempel und Inhalt noch einmal gegen die Platte
///    halten, dann atomar schreiben. Vor dem `rename` steht am Pfad die alte
///    Datei, danach die neue, und der Nachbar traegt allein Chiffrat.
///
/// **Verglichen wird auch der Inhalt**, weil der Stempel eine Aenderung
/// gleicher Laenge mit zurueckgesetzter Zeit nicht sieht. Zwischen diesem
/// Vergleich und dem `rename` bleibt das Fenster, das jedes Sichern hat.
struct Umschluss {
    aufgeloest: PathBuf,
    stempel: Stempel,
    gelesen: Zeroizing<Vec<u8>>,
    stand: Zeroizing<String>,
    /// `None`, wenn nichts zu schreiben ist.
    chiffrat: Option<Chiffrat>,
}

impl Umschluss {
    fn bauen(
        pfad: &Path,
        quelle: &Umstellquelle<'_>,
        neuer: &Schluessel,
    ) -> Result<Self, Umstellhindernis> {
        let nicht_lesbar = |hindernis| Umstellhindernis::NichtLesbar(unlesbar(pfad, hindernis));
        let aufgeloest = match std::fs::canonicalize(pfad) {
            Ok(aufgeloest) => aufgeloest,
            Err(fehler) if fehler.kind() == io::ErrorKind::NotFound => {
                return Err(match anwesenheit(pfad) {
                    Anwesenheit::Fehlt => Umstellhindernis::Fehlt,
                    Anwesenheit::Da | Anwesenheit::NichtErreichbar => Umstellhindernis::OrdnerFehlt,
                    Anwesenheit::Unklar(grund) => {
                        Umstellhindernis::NichtLesbar(gesperrt(pfad, grund))
                    }
                });
            }
            Err(fehler) => {
                return Err(Umstellhindernis::NichtLesbar(gesperrt(
                    pfad,
                    fehler.to_string(),
                )));
            }
        };
        // Der Stempel vor dem Lesen: aendert sich die Datei waehrenddessen, ist
        // er aelter als der Inhalt, und der Vergleich faellt auf.
        let stempel =
            Stempel::von_pfad(&aufgeloest).ok_or_else(|| nicht_lesbar(Lesehindernis::Fehler))?;
        let gelesen = Zeroizing::new(ganz_lesen(&aufgeloest).map_err(nicht_lesbar)?);
        let inhalt = Inhalt::gewinnen(pfad, &gelesen, quelle, neuer)?;
        if inhalt.klartext.len() as u64 > datei::EDITORGRENZE {
            return Err(nicht_lesbar(Lesehindernis::ZuGross));
        }
        let stand = stand_aus(pfad, &inhalt.klartext).map_err(Umstellhindernis::NichtLesbar)?;
        let chiffrat = match inhalt.erfolg {
            Umstellerfolg::SchonNeu => None,
            Umstellerfolg::Umgestellt => Some(
                Chiffrat::unveraendert(&inhalt.klartext, neuer)
                    .map_err(|fehler| Umstellhindernis::NichtGeschrieben(fehler.meldung()))?,
            ),
        };
        Ok(Self {
            aufgeloest,
            stempel,
            gelesen,
            stand,
            chiffrat,
        })
    }

    fn vollziehen(
        self,
        schreiben: impl FnOnce(&Path, &Chiffrat) -> io::Result<()>,
    ) -> Result<Umgestellt, Umstellhindernis> {
        let (erfolg, stempel) = match &self.chiffrat {
            None => (Umstellerfolg::SchonNeu, Some(self.stempel)),
            Some(chiffrat) => {
                if !self.unveraendert_auf_der_platte() {
                    return Err(Umstellhindernis::Veraendert);
                }
                schreiben(&self.aufgeloest, chiffrat)
                    .map_err(|fehler| Umstellhindernis::NichtGeschrieben(fehler.to_string()))?;
                (
                    Umstellerfolg::Umgestellt,
                    Stempel::von_pfad(&self.aufgeloest),
                )
            }
        };
        Ok(Umgestellt {
            stand: self.stand,
            erfolg,
            aufgeloest: self.aufgeloest,
            stempel,
        })
    }

    /// Ob Stempel und Inhalt noch die gelesenen sind; im Zweifel nein.
    fn unveraendert_auf_der_platte(&self) -> bool {
        Stempel::von_pfad(&self.aufgeloest).is_some_and(|jetzt| jetzt.gleicht(&self.stempel))
            && ganz_lesen(&self.aufgeloest)
                .map(Zeroizing::new)
                .is_ok_and(|jetzt| *jetzt == *self.gelesen)
    }
}

/// Der Klartext einer umzustellenden Datei, und ob sie dafuer zu schreiben ist.
struct Inhalt {
    klartext: Zeroizing<Vec<u8>>,
    erfolg: Umstellerfolg,
}

impl Inhalt {
    /// Gewinnt den Klartext aus den gelesenen Bytes. `pfad` steht allein in
    /// einer Abweisung.
    fn gewinnen(
        pfad: &Path,
        gelesen: &[u8],
        quelle: &Umstellquelle<'_>,
        neuer: &Schluessel,
    ) -> Result<Self, Umstellhindernis> {
        if let Ok(klartext) = tresor::oeffnen_mit(gelesen, neuer) {
            return Ok(Self {
                klartext: Zeroizing::new(klartext),
                erfolg: Umstellerfolg::SchonNeu,
            });
        }
        let umzustellen = |klartext| Self {
            klartext: Zeroizing::new(klartext),
            erfolg: Umstellerfolg::Umgestellt,
        };
        let geoeffnet = match (Dateilage::aus_anfang(gelesen), quelle) {
            (Dateilage::Klartext, Umstellquelle::Klartext) => {
                return Ok(umzustellen(gelesen.to_vec()));
            }
            // Was keine Kennung traegt und kein Text ist, faellt durch und gilt
            // als beschaedigt.
            (Dateilage::Klartext, Umstellquelle::Pinwechsel { .. })
                if std::str::from_utf8(gelesen).is_ok() =>
            {
                return Err(Umstellhindernis::Unverschluesselt);
            }
            (Dateilage::Leer, Umstellquelle::Pinwechsel { .. }) => {
                return Ok(Self {
                    klartext: Zeroizing::new(Vec::new()),
                    erfolg: Umstellerfolg::SchonNeu,
                });
            }
            (Dateilage::Leer, _) | (Dateilage::Chiffrat, Umstellquelle::Klartext) => {
                return Err(Umstellhindernis::Veraendert);
            }
            (_, Umstellquelle::Schluessel(schluessel)) => tresor::oeffnen_mit(gelesen, schluessel),
            (_, Umstellquelle::Pin(pin)) => {
                tresor::oeffnen(gelesen, pin).map(|geoeffnet| geoeffnet.klartext)
            }
            (_, Umstellquelle::Pinwechsel { schluessel, pin }) => {
                // Traegt die Datei das Salz des bisherigen Schluessels, sagt die
                // PIN nichts, was er nicht schon sagt.
                if Kopf::lesen(gelesen).is_ok_and(|kopf| kopf.gehoert_zu(schluessel)) {
                    tresor::oeffnen_mit(gelesen, schluessel)
                } else {
                    tresor::oeffnen(gelesen, pin).map(|geoeffnet| geoeffnet.klartext)
                }
            }
        };
        geoeffnet.map(umzustellen).map_err(|fehler| match fehler {
            Oeffnungsfehler::PinFalschOderVeraendert => Umstellhindernis::PasstNicht,
            Oeffnungsfehler::KopfBeschaedigt(_) | Oeffnungsfehler::System(_) => {
                Umstellhindernis::NichtLesbar(gesperrt(pfad, fehler.meldung()))
            }
        })
    }
}

/// Die Felder des Blattes „Verbinden“, so wie der Nutzer sie getippt hat
/// (Entscheidung 13 des Plans).
///
/// **Sie bleiben bis zum Ausgang des Schreibgangs im Speicher**, damit eine
/// falsche PIN oder ein vergebener Name keine Eingabe kostet: das Blatt geht
/// mit genau diesen Feldern wieder auf. Das Passwort steht dafuer als Text in
/// einem `Zeroizing`, das sich beim Fallen tilgt, und nicht als `Passwort`:
/// das Feld des Blattes muss es wieder anzeigen koennen, und ein zweiter Weg
/// aus `Passwort` heraus naehme dem Typ die Zusage, die er haelt (sein einer
/// Weg heraus geht an NetFS). Zum `Passwort` wird es in [`Self::entwurf`],
/// unmittelbar vor dem Schreibgang. `Debug` zeigt es nicht.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Verbindungsentwurf {
    /// Der Name des Eintrags und der Beschriftung in der Leiste.
    pub name: String,
    /// Das Protokoll als Text.
    pub protokoll: String,
    /// Die Adresse.
    pub adresse: String,
    /// Das Konto.
    pub konto: String,
    /// Das Passwort, getilgt beim Fallen.
    pub passwort: Zeroizing<String>,
    /// Die Notizen, im Blatt einzeilig.
    pub notizen: String,
}

impl std::fmt::Debug for Verbindungsentwurf {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Verbindungsentwurf")
            .field("name", &self.name)
            .field("protokoll", &self.protokoll)
            .field("adresse", &self.adresse)
            .field("konto", &self.konto)
            .field("passwort", &"****")
            .field("notizen", &self.notizen)
            .finish()
    }
}

impl Verbindungsentwurf {
    /// Der Eintrag fuer `geheimnisse::hinzufuegen`, die Felder ohne Leerraum
    /// an den Enden bis auf Passwort und Notizen, die so gelten, wie sie
    /// getippt sind.
    #[must_use]
    pub fn entwurf(&self) -> Geheimnisentwurf {
        Geheimnisentwurf {
            name: self.name.trim().to_owned(),
            protokoll: self.protokoll.trim().to_owned(),
            adresse: self.adresse.trim().to_owned(),
            konto: self.konto.trim().to_owned(),
            passwort: Passwort::neu(self.passwort.to_string()),
            notizen: self.notizen.clone(),
        }
    }
}

/// Warum das Blatt „Verbinden“ seine Felder noch nicht annimmt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entwurfsfehler {
    /// Der Name ist leer.
    NameLeer,
    /// Protokoll oder Adresse taugen nicht; den Satz liefert der Kern.
    Ziel(Zielfehler),
    /// Ein Feld traegt einen Zeilenumbruch.
    Umbruch,
    /// Aus Protokoll und Adresse entsteht auch kodiert keine URL; gefragt
    /// vom Blatt ueber `appkit::verbinden::url_aus`, nicht von
    /// [`entwurf_pruefen`], das ohne Foundation auskommt.
    KeineUrl,
}

impl Entwurfsfehler {
    /// Der Satz fuer die Zeile unter den Feldern des Blattes.
    #[must_use]
    pub fn meldung(&self) -> String {
        match self {
            Entwurfsfehler::NameLeer => text(Text::VerbindenNameLeer).to_owned(),
            Entwurfsfehler::Ziel(fehler) => fehler.meldung(),
            Entwurfsfehler::Umbruch => text(Text::AbweisungUmbruchImGeheimnisfeld).to_owned(),
            Entwurfsfehler::KeineUrl => text(Text::VerbindenKeineUrl).to_owned(),
        }
    }
}

/// Die Pruefregel des Blattes „Verbinden“ (Entscheidung 16): Name nicht
/// leer, Protokoll bekannt, Adresse nicht leer und ohne `://`, kein
/// Zeilenumbruch in einem Feld.
///
/// **Protokoll und Adresse fragen dieselbe Regel wie der Klick**
/// (`verbindung::verbindungsziel`), bei `sftp` samt der Form der Adresse
/// (Entscheidung 7 des Plans
/// `261016-1956-plan-sftp-ordner-im-dateifenster-wie-lokal.md`). Rein
/// und ohne Fenster pruefbar, und deshalb ohne die dritte Frage des Klicks,
/// ob aus der Adresse eine URL entsteht: die stellt Foundation, und das Blatt
/// fragt sie danach selbst (`appkit::blaetter::verbindung::pruefen`), damit
/// es nichts annimmt, was der Klick danach abweist.
pub fn entwurf_pruefen(entwurf: &Verbindungsentwurf) -> Result<(), Entwurfsfehler> {
    let felder = [
        entwurf.name.as_str(),
        &entwurf.protokoll,
        &entwurf.adresse,
        &entwurf.konto,
        entwurf.passwort.as_str(),
        &entwurf.notizen,
    ];
    if felder.iter().any(|feld| feld.contains(['\n', '\r'])) {
        return Err(Entwurfsfehler::Umbruch);
    }
    if entwurf.name.trim().is_empty() {
        return Err(Entwurfsfehler::NameLeer);
    }
    verbindung::verbindungsziel(&entwurf.protokoll, &entwurf.adresse, &entwurf.konto)
        .map_err(Entwurfsfehler::Ziel)?;
    Ok(())
}

/// Was [`anhaengen`] ausgerichtet hat (Entscheidung 13).
#[derive(Debug)]
#[must_use = "der Ausgang entscheidet, ob ein Lesezeichen entsteht oder das Blatt wieder aufgeht"]
pub enum Anhaengausgang {
    /// Der Eintrag steht am Ende von `secrets.txt`.
    Angehaengt,
    /// Ein Eintrag gleichen Namens steht schon da; geschrieben ist nichts.
    NameVergeben,
    /// Der Schluessel oeffnet die Datei nicht, oder sie ist leer und darf es
    /// nicht sein: sie hat sich seit der Pruefung der PIN geaendert.
    /// Geschrieben ist nichts.
    SchluesselPasstNicht,
    /// Jeder andere Fehler, mit seinem Satz; geschrieben ist nichts, oder
    /// das Schreiben selbst ist gescheitert.
    Gescheitert(String),
}

/// Haengt einen Eintrag in der Grundform an `secrets.txt` an, in einem
/// Schreibgang (Entscheidung 13): lesen, oeffnen, Name frei?, anhaengen,
/// verschliessen, atomar schreiben. Laeuft auf dem Faden `krk-tresor`.
///
/// **Ein vergebener Name und ein Schluessel, der nicht passt, schreiben
/// nichts**, und jede Abweisung vor dem Schreiben laesst Bytes und Stempel der
/// Datei, wie sie sind.
///
/// `leer_erlaubt` sagt, ob das Pruefstueck zu diesem Schluessel im Register
/// steht. **Nur dann bekommt eine leere Datei ihr erstes Chiffrat**, wie beim
/// ersten Sichern im Editor; ohne Register entstuende sonst eine PIN, von der
/// KRK nichts weiss.
pub fn anhaengen(
    pfad: &Path,
    entwurf: &Geheimnisentwurf,
    schluessel: &Schluessel,
    leer_erlaubt: bool,
) -> Anhaengausgang {
    let mittel = Oeffnungsmittel::Schluessel(schluessel.clone());
    let stand = match geheimnisse_lesen(pfad, &mittel) {
        Ok(entsperrt) => entsperrt.stand,
        Err(gesperrt) if gesperrt.datei_leer && leer_erlaubt => Zeroizing::new(String::new()),
        Err(gesperrt) if gesperrt.mittel_abgewiesen => {
            return Anhaengausgang::SchluesselPasstNicht;
        }
        Err(gesperrt) => return Anhaengausgang::Gescheitert(gesperrt.abweisung.meldung()),
    };
    if !geheimnisse::name_frei(&stand, &entwurf.name) {
        return Anhaengausgang::NameVergeben;
    }
    let neutext = match geheimnisse::hinzufuegen(&stand, entwurf) {
        Ok(neustand) => Zeroizing::new(neustand.text),
        Err(abweisung) => return Anhaengausgang::Gescheitert(abweisung.meldung().to_owned()),
    };
    let chiffrat = match Chiffrat::verschliessen(&neutext, schluessel) {
        Ok(chiffrat) => chiffrat,
        Err(fehler) => return Anhaengausgang::Gescheitert(fehler.meldung()),
    };
    match chiffrat.schreiben(pfad) {
        Ok(()) => Anhaengausgang::Angehaengt,
        Err(fehler) => Anhaengausgang::Gescheitert(fehler.to_string()),
    }
}

/// Was der Faden `krk-verbinden` nach dem Lesen tun soll (Entscheidung 10).
#[derive(Debug)]
pub enum Verbindungsplan {
    /// Ueber NetFS einhaengen, Konto und Passwort als eigene Argumente.
    Einhaengen {
        /// `<schema>://<adresse>`, ohne Konto.
        url: String,
        /// Das Konto, wenn der Eintrag eines nennt.
        konto: Option<String>,
        /// Das Passwort; leer heisst, NetFS bekommt keines.
        passwort: Passwort,
    },
    /// An das System uebergeben, ohne Passwort.
    Uebergeben {
        /// `<schema>://[konto@]adresse`.
        url: String,
    },
    /// SFTP ueber `ssh`; das Passwort geht, wenn es nicht leer ist, ueber die
    /// Anmeldehilfe an `ssh` (`crate::anmeldehilfe`).
    Sftp {
        /// Rechner, Port, Konto und Startordner.
        ziel: Fernziel,
        /// Das Passwort; leer heisst, `ssh` meldet sich ohne an.
        passwort: Passwort,
    },
}

/// Warum aus einem Klick keine Verbindung entsteht, bevor NetFS gefragt ist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verbindungshindernis {
    /// `secrets.txt` laesst sich mit dem Mittel nicht entsperren.
    Gesperrt(Gesperrt),
    /// Kein Eintrag oder mehrere tragen den Namen.
    Suche(Suchfehler),
    /// Protokoll oder Adresse des Eintrags taugen nicht.
    Ziel(Zielfehler),
}

/// Liest `secrets.txt`, findet den Eintrag `name` und baut daraus den Plan
/// der Verbindung (Entscheidungen 9 und 10). Laeuft auf dem Faden
/// `krk-verbinden`.
///
/// **Eine leere Datei hat keinen Eintrag.** Der Klick kommt hier mit einer
/// leeren Datei ohnehin nicht an, er fragt vorher die Groesse (Entscheidung 14).
pub fn verbindung_vorbereiten(
    pfad: &Path,
    name: &str,
    schluessel: &Schluessel,
) -> Result<Verbindungsplan, Verbindungshindernis> {
    let mittel = Oeffnungsmittel::Schluessel(schluessel.clone());
    let entsperrt = match geheimnisse_lesen(pfad, &mittel) {
        Ok(entsperrt) => entsperrt,
        Err(gesperrt) if gesperrt.datei_leer => {
            return Err(Verbindungshindernis::Suche(Suchfehler::Keiner));
        }
        Err(gesperrt) => return Err(Verbindungshindernis::Gesperrt(gesperrt)),
    };
    let daten = geheimnisse::finden(&entsperrt.stand, name).map_err(Verbindungshindernis::Suche)?;
    let ziel = verbindung::verbindungsziel(&daten.protokoll, &daten.adresse, &daten.konto)
        .map_err(Verbindungshindernis::Ziel)?;
    Ok(match ziel {
        Verbindungsziel::Einhaengen { url, konto } => Verbindungsplan::Einhaengen {
            url,
            konto,
            passwort: daten.passwort,
        },
        Verbindungsziel::Uebergeben { url } => Verbindungsplan::Uebergeben { url },
        Verbindungsziel::Sftp(ziel) => Verbindungsplan::Sftp {
            ziel,
            passwort: daten.passwort,
        },
    })
}

/// Die Groesse von `secrets.txt`: der eine `stat(2)`, den die zwei Wege der
/// Verbindungen auf dem Hauptfaden stellen (Entscheidung 14).
///
/// Gelesen wird nichts, entschieden wird allein, ob es die Datei gibt und, beim Klick, ob sie
/// leer ist. Ein Fehler mit `NotFound` heisst, sie fehlt.
pub fn groesse(pfad: &Path) -> io::Result<u64> {
    std::fs::metadata(pfad).map(|daten| daten.len())
}

/// Die Wachzeit, an der der Merker gefragt und beschrieben wird: die eine
/// Stelle dieser Kiste, die `verzeichnis::sys::wachzeit` liest
/// (`CLOCK_MONOTONIC`, zaehlt den Ruhezustand mit).
#[must_use]
pub fn wachzeit() -> Duration {
    krk_core::verzeichnis::sys::wachzeit()
}

/// Der gemerkte Schluessel, wenn er jetzt noch gilt, als Abschrift fuer ein
/// [`Oeffnungsmittel::Schluessel`].
///
/// **Ein Leser und kein Schreiber**: er merkt nichts und verlaengert keine
/// Frist. Ist die Frist um, faellt der Schluessel im Merker und wird getilgt,
/// wie `Schluesselmerker::gueltiger` es zusagt; das ist das Tilgen beim
/// Ablauf, das der Wecker beim Anwendungsdelegierten sonst nachholt.
#[must_use]
pub fn gemerkter_schluessel(merker: &RefCell<Schluesselmerker>) -> Option<Schluessel> {
    merker.borrow_mut().gueltiger(wachzeit()).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pruefordner::Pruefordner;
    use krk_core::heimordner::tresor::{Parameter, Pin, SALZLAENGE};

    fn pin(ziffern: &str) -> Pin {
        Pin::aus_eingabe(ziffern).expect("vier Ziffern")
    }

    /// Ein Schluessel mit kleinen Parametern, damit die Proben nicht je
    /// Ableitung eine halbe Sekunde warten.
    fn kleiner_schluessel(ziffern: &str, salz: u8) -> Schluessel {
        let klein = Parameter::neu(64, 1, 1).expect("gueltige Parameter");
        tresor::schluessel_ableiten(&pin(ziffern), &[salz; SALZLAENGE], klein).expect("Ableitung")
    }

    /// Mit dem passenden Schluessel oeffnet die Datei ohne Ableitung, und der
    /// Schluessel gilt nicht als eingegeben; mit einer PIN ist er eingegeben.
    /// Ein Schluessel mit fremdem Salz ist ein abgewiesenes Mittel.
    #[test]
    fn das_mittel_entscheidet_ob_der_schluessel_eingegeben_ist() {
        let ordner = Pruefordner::neu("tresorweg-mittel");
        let pfad = ordner.pfad().join("secrets.txt");
        let schluessel = kleiner_schluessel("0417", 5);
        let chiffrat = Chiffrat::verschliessen("## A\nx\n", &schluessel).expect("verschliessen");
        chiffrat.schreiben(&pfad).expect("schreiben");

        let mit_schluessel =
            geheimnisse_lesen(&pfad, &Oeffnungsmittel::Schluessel(schluessel.clone()))
                .expect("der eigene Schluessel oeffnet");
        assert_eq!(mit_schluessel.stand.as_str(), "## A\nx\n");
        assert!(!mit_schluessel.eingegeben);
        assert!(mit_schluessel.kopf_auf_platte);

        let mit_pin = geheimnisse_lesen(&pfad, &Oeffnungsmittel::Pin(pin("0417")))
            .expect("die eigene PIN oeffnet");
        assert!(mit_pin.eingegeben);
        assert_eq!(mit_pin.schluessel, schluessel);

        let fremd = geheimnisse_lesen(
            &pfad,
            &Oeffnungsmittel::Schluessel(kleiner_schluessel("0417", 6)),
        )
        .expect_err("ein fremdes Salz oeffnet nicht");
        assert!(fremd.mittel_abgewiesen);
        assert!(!fremd.datei_leer);

        let falsch = geheimnisse_lesen(&pfad, &Oeffnungsmittel::Pin(pin("1111")))
            .expect_err("eine falsche PIN oeffnet nicht");
        assert!(falsch.mittel_abgewiesen);
    }

    /// `Debug` einer entsperrten Datei zeigt keinen Wert aus dem Klartext,
    /// allein dessen Laenge
    /// (`issues/261016-0532_*_howto-verspricht-ein-tilgen-des-verbindungspassworts-das-klick-und-anhaengeweg-nicht-halten.md`).
    #[test]
    fn debug_einer_entsperrten_datei_zeigt_keinen_klartext() {
        let ordner = Pruefordner::neu("tresorweg-debug");
        let pfad = ordner.pfad().join("secrets.txt");
        let schluessel = kleiner_schluessel("0417", 5);
        let klartext =
            "## NAS\nprotocol: smb\naddress: nas.local\naccount: kai\npassword: geheim-4711\n";
        Chiffrat::verschliessen(klartext, &schluessel)
            .expect("verschliessen")
            .schreiben(&pfad)
            .expect("schreiben");

        let entsperrt = geheimnisse_lesen(&pfad, &Oeffnungsmittel::Schluessel(schluessel))
            .expect("der eigene Schluessel oeffnet");
        assert_eq!(entsperrt.stand.as_str(), klartext);
        let gezeigt = format!("{entsperrt:?}");
        for wert in ["geheim-4711", "nas.local", "NAS", "kai", "smb"] {
            assert!(!gezeigt.contains(wert), "Debug zeigt {wert}: {gezeigt}");
        }
        assert!(
            gezeigt.contains(&format!("<{} Bytes>", klartext.len())),
            "{gezeigt}"
        );
    }

    /// Eine leere Datei: mit PIN entsteht ein neuer Schluessel, der als
    /// eingegeben gilt; mit einem Schluessel wird abgewiesen, und die Antwort
    /// nennt die Leere, damit der Rufer festlegen laesst.
    #[test]
    fn eine_leere_datei_nimmt_allein_eine_pin_an() {
        let ordner = Pruefordner::neu("tresorweg-leer");
        let pfad = ordner.pfad().join("secrets.txt");
        std::fs::write(&pfad, b"").expect("leere Datei");

        let gesperrt = geheimnisse_lesen(
            &pfad,
            &Oeffnungsmittel::Schluessel(kleiner_schluessel("0417", 5)),
        )
        .expect_err("ein Schluessel legt keine neue Datei an");
        assert!(gesperrt.mittel_abgewiesen && gesperrt.datei_leer);
        assert_eq!(std::fs::metadata(&pfad).expect("stat").len(), 0);

        let neu = geheimnisse_lesen(&pfad, &Oeffnungsmittel::Pin(pin("2468")))
            .expect("mit PIN entsteht ein Schluessel");
        assert!(neu.eingegeben && !neu.kopf_auf_platte);
        assert!(neu.stand.is_empty());
        assert_eq!(neu.schluessel.parameter(), Parameter::DES_CODES);
    }

    /// Ein Merker ohne Schluessel liefert keinen; mit einem frisch gemerkten
    /// liefert er eine Abschrift, und die Frage merkt nicht neu.
    #[test]
    fn der_leser_des_merkers_liefert_eine_abschrift_und_merkt_nicht() {
        let merker = RefCell::new(Schluesselmerker::neu());
        assert_eq!(gemerkter_schluessel(&merker), None);
        let schluessel = kleiner_schluessel("0417", 5);
        let jetzt = wachzeit();
        merker.borrow_mut().merken(schluessel.clone(), jetzt);
        assert_eq!(gemerkter_schluessel(&merker), Some(schluessel));
        let rest = merker
            .borrow()
            .restdauer(jetzt)
            .expect("die Frist laeuft ab dem Merken");
        assert_eq!(
            rest,
            krk_core::heimordner::schluesselmerker::GUELTIGKEIT,
            "die Frage verlaengert nichts"
        );
    }

    /// Ein Entwurf mit eindeutigen Feldwerten.
    fn verbindungsentwurf(name: &str) -> Verbindungsentwurf {
        Verbindungsentwurf {
            name: name.to_owned(),
            protokoll: "smb".to_owned(),
            adresse: "nas.local/daten".to_owned(),
            konto: "kai".to_owned(),
            passwort: zeroize::Zeroizing::new("geheim-4711".to_owned()),
            notizen: "Zugang nur im Büronetz.".to_owned(),
        }
    }

    /// Der Klartext einer verschluesselten Datei, geoeffnet mit der PIN.
    fn klartext(pfad: &Path, ziffern: &str) -> String {
        let bytes = std::fs::read(pfad).expect("lesen");
        let geoeffnet = tresor::oeffnen(&bytes, &pin(ziffern)).expect("die PIN oeffnet");
        String::from_utf8(geoeffnet.klartext).expect("UTF-8")
    }

    /// Akzeptanz (1) von Schritt 7: an eine leere Datei schreibt der
    /// Schreibgang das erste Chiffrat, unter genau dem gereichten Schluessel und
    /// mit genau dem Eintrag in der Grundform. **Ohne die Erlaubnis bleibt sie
    /// leer.**
    #[test]
    fn anhaengen_an_eine_leere_datei_verlangt_die_erlaubnis() {
        let ordner = Pruefordner::neu("tresorweg-anhaengen-leer");
        let pfad = ordner.pfad().join("secrets.txt");
        std::fs::write(&pfad, b"").expect("leere Datei");
        let schluessel = kleiner_schluessel("2468", 5);
        let entwurf = verbindungsentwurf("NAS").entwurf();

        let ausgang = anhaengen(&pfad, &entwurf, &schluessel, false);
        assert!(
            matches!(ausgang, Anhaengausgang::SchluesselPasstNicht),
            "{ausgang:?}"
        );
        assert_eq!(std::fs::metadata(&pfad).expect("stat").len(), 0);

        let ausgang = anhaengen(&pfad, &entwurf, &schluessel, true);
        assert!(matches!(ausgang, Anhaengausgang::Angehaengt), "{ausgang:?}");
        let bytes = std::fs::read(&pfad).expect("lesen");
        assert!(
            Kopf::lesen(&bytes)
                .expect("ein Kopf")
                .gehoert_zu(&schluessel)
        );
        assert_eq!(
            klartext(&pfad, "2468"),
            "## NAS\nprotocol: smb\naddress: nas.local/daten\naccount: kai\n\
             password: geheim-4711\nZugang nur im Büronetz.\n"
        );
    }

    /// Akzeptanz (2): an eine Datei im alten Format bleiben alle alten
    /// Eintraege Byte fuer Byte, und der neue steht hinten. Dafuer braucht es
    /// keine Erlaubnis fuer eine leere Datei.
    #[test]
    fn anhaengen_an_das_alte_format_laesst_die_alten_eintraege_stehen() {
        let ordner = Pruefordner::neu("tresorweg-anhaengen-alt");
        let pfad = ordner.pfad().join("secrets.txt");
        let schluessel = kleiner_schluessel("0417", 5);
        let alt = "Vorspann\n## Bank\nPIN 1234\n\n## Mail\nkai@example.org\n";
        Chiffrat::verschliessen(alt, &schluessel)
            .expect("verschliessen")
            .schreiben(&pfad)
            .expect("schreiben");

        let ausgang = anhaengen(
            &pfad,
            &verbindungsentwurf("NAS").entwurf(),
            &schluessel,
            false,
        );
        assert!(matches!(ausgang, Anhaengausgang::Angehaengt), "{ausgang:?}");
        let neu = klartext(&pfad, "0417");
        assert!(neu.starts_with(alt), "die alten Eintraege bleiben: {neu}");
        assert!(
            neu[alt.len()..].contains("## NAS\nprotocol: smb\n"),
            "{neu}"
        );
    }

    /// Akzeptanz (3) und (4): ein vergebener Name, ein fremder Schluessel und
    /// eine Datei, die inzwischen im Klartext daliegt, schreiben nichts; Bytes
    /// und Stempel bleiben.
    #[test]
    fn ein_vergebener_name_und_ein_fremder_schluessel_schreiben_nichts() {
        let ordner = Pruefordner::neu("tresorweg-anhaengen-nichts");
        let pfad = ordner.pfad().join("secrets.txt");
        let schluessel = kleiner_schluessel("0417", 5);
        let klartext = b"## NAS\nalt\n";
        let chiffrat = verschlossen(klartext, &schluessel);
        let versuchen = |inhalt: &[u8], name: &str, schluessel: &Schluessel| {
            std::fs::write(&pfad, inhalt).expect("schreiben");
            let stempel = Stempel::von_pfad(&pfad);
            let ausgang = anhaengen(&pfad, &verbindungsentwurf(name).entwurf(), schluessel, true);
            assert_eq!(std::fs::read(&pfad).expect("lesen"), inhalt);
            assert!(Stempel::von_pfad(&pfad) == stempel);
            ausgang
        };
        let vergeben = versuchen(&chiffrat, "  NAS ", &schluessel);
        assert!(
            matches!(vergeben, Anhaengausgang::NameVergeben),
            "{vergeben:?}"
        );
        let fremd = versuchen(&chiffrat, "Server", &kleiner_schluessel("0417", 6));
        assert!(
            matches!(fremd, Anhaengausgang::SchluesselPasstNicht),
            "{fremd:?}"
        );
        let offen = versuchen(klartext, "Server", &schluessel);
        assert!(matches!(offen, Anhaengausgang::Gescheitert(_)), "{offen:?}");
    }

    /// Der Plan einer Verbindung: einhaengen mit Konto und Passwort neben der
    /// URL, uebergeben ohne Passwort; keiner, mehrere und ein unbekanntes
    /// Protokoll sind Hindernisse, und ein fremder Schluessel ist ein
    /// abgewiesenes Mittel.
    #[test]
    fn der_plan_einer_verbindung_folgt_dem_eintrag() {
        let ordner = Pruefordner::neu("tresorweg-vorbereiten");
        let pfad = ordner.pfad().join("secrets.txt");
        let schluessel = kleiner_schluessel("0417", 5);
        let stand = "## NAS\nprotocol: smb\naddress: nas.local/daten\naccount: kai\n\
                     password: geheim\n\n## Shell\nprotocol: SSH\naddress: host\n\
                     account: root\npassword: x\n\n## Doppelt\n\n## Doppelt\n\n\
                     ## Alt\nprotocol: gopher\naddress: a\n";
        Chiffrat::verschliessen(stand, &schluessel)
            .expect("verschliessen")
            .schreiben(&pfad)
            .expect("schreiben");

        match verbindung_vorbereiten(&pfad, " NAS ", &schluessel) {
            Ok(Verbindungsplan::Einhaengen {
                url,
                konto,
                passwort,
            }) => {
                assert_eq!(url, "smb://nas.local/daten");
                assert_eq!(konto.as_deref(), Some("kai"));
                assert!(!passwort.ist_leer());
                assert!(!format!("{passwort:?}").contains("geheim"));
            }
            anders => panic!("{anders:?}"),
        }
        match verbindung_vorbereiten(&pfad, "Shell", &schluessel) {
            Ok(Verbindungsplan::Uebergeben { url }) => assert_eq!(url, "ssh://root@host"),
            anders => panic!("{anders:?}"),
        }
        assert!(matches!(
            verbindung_vorbereiten(&pfad, "Fehlt", &schluessel),
            Err(Verbindungshindernis::Suche(Suchfehler::Keiner))
        ));
        assert!(matches!(
            verbindung_vorbereiten(&pfad, "Doppelt", &schluessel),
            Err(Verbindungshindernis::Suche(Suchfehler::Mehrdeutig(2)))
        ));
        assert!(matches!(
            verbindung_vorbereiten(&pfad, "Alt", &schluessel),
            Err(Verbindungshindernis::Ziel(
                Zielfehler::UnbekanntesProtokoll(_)
            ))
        ));
        assert!(matches!(
            verbindung_vorbereiten(&pfad, "NAS", &kleiner_schluessel("0417", 6)),
            Err(Verbindungshindernis::Gesperrt(Gesperrt {
                mittel_abgewiesen: true,
                ..
            }))
        ));
    }

    /// Eine leere Datei hat keinen Eintrag, und sie bleibt leer.
    #[test]
    fn eine_leere_datei_hat_keinen_eintrag() {
        let ordner = Pruefordner::neu("tresorweg-vorbereiten-leer");
        let pfad = ordner.pfad().join("secrets.txt");
        std::fs::write(&pfad, b"").expect("leere Datei");
        assert!(matches!(
            verbindung_vorbereiten(&pfad, "NAS", &kleiner_schluessel("2468", 5)),
            Err(Verbindungshindernis::Suche(Suchfehler::Keiner))
        ));
        assert_eq!(std::fs::metadata(&pfad).expect("stat").len(), 0);
    }

    /// `Debug` eines Entwurfs zeigt das Passwort nicht, und der Entwurf fuer
    /// den Kern nimmt die Felder ohne Leerraum an den Enden.
    #[test]
    fn der_entwurf_verbirgt_das_passwort() {
        let mut entwurf = verbindungsentwurf(" NAS ");
        entwurf.protokoll = " smb ".to_owned();
        assert!(!format!("{entwurf:?}").contains("geheim-4711"));
        let kern = entwurf.entwurf();
        assert_eq!(kern.name, "NAS");
        assert_eq!(kern.protokoll, "smb");
        assert!(!format!("{kern:?}").contains("geheim-4711"));
    }

    /// In dieser Kiste liest allein [`wachzeit`] die Uhr des Merkers, und
    /// `Instant` liest hier niemand fuer ihn.
    #[test]
    fn die_wachzeit_wird_in_dieser_kiste_an_einer_stelle_gelesen() {
        let nadel = concat!("sys::", "wachzeit(");
        let fundstellen: Vec<(String, usize)> = crate::quellbaum::quelldateien()
            .into_iter()
            .filter(|(name, _)| name.starts_with("krk-ui/"))
            .map(|(name, inhalt)| {
                let zahl = crate::quellbaum::codezeilen(&inhalt)
                    .filter(|zeile| zeile.contains(nadel))
                    .count();
                (name, zahl)
            })
            .filter(|(_, zahl)| *zahl > 0)
            .collect();
        assert_eq!(fundstellen, [("krk-ui/src/tresorweg.rs".to_owned(), 1)]);
    }

    // -- die gemeinsame PIN --------------------------------------------------

    /// Ein Pruefordner mit einer Datei, der auch den Ordner darum herum zeigt.
    fn geheimdatei(name: &str, bytes: &[u8]) -> (Pruefordner, PathBuf) {
        let ordner = Pruefordner::neu(name);
        let pfad = ordner.pfad().join("secrets.txt");
        std::fs::write(&pfad, bytes).expect("schreiben");
        (ordner, pfad)
    }

    /// Die Namen im Ordner, sortiert.
    fn namen(ordner: &Path) -> Vec<String> {
        let mut namen: Vec<String> = std::fs::read_dir(ordner)
            .expect("lesen")
            .map(|eintrag| {
                eintrag
                    .expect("Eintrag")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        namen.sort();
        namen
    }

    fn verschlossen(klartext: &[u8], schluessel: &Schluessel) -> Vec<u8> {
        tresor::verschliessen(klartext, schluessel).expect("verschliessen")
    }

    /// Mit Bytefolgenmarke, `\r\n` und ohne Schlussumbruch: die Sicherungsform
    /// des Editors aenderte alle drei.
    const EIGENWILLIG: &[u8] = b"\xEF\xBB\xBF## A\r\npassword: x\r\n\r\n## B\nnote: y";

    /// Nach dem Umstellen oeffnet die Datei mit dem neuen Schluessel und ergibt
    /// genau die Bytes von vorher, aus jeder Quelle, mit den alten Rechten und
    /// ohne Nachbardatei.
    #[test]
    fn umstellen_erhaelt_den_inhalt_byte_fuer_byte_aus_jeder_quelle() {
        use std::os::unix::fs::PermissionsExt;
        let alt = kleiner_schluessel("1111", 1);
        let neu = kleiner_schluessel("0417", 2);
        let alte_pin = pin("1111");
        let chiffrat = verschlossen(EIGENWILLIG, &alt);
        let pinwechsel = Umstellquelle::Pinwechsel {
            schluessel: &neu,
            pin: &alte_pin,
        };
        let faelle: [(&str, &[u8], Umstellquelle<'_>); 4] = [
            ("klartext", EIGENWILLIG, Umstellquelle::Klartext),
            ("schluessel", &chiffrat, Umstellquelle::Schluessel(&alt)),
            ("pin", &chiffrat, Umstellquelle::Pin(&alte_pin)),
            // Das Salz der Datei ist ein anderes als das des genannten
            // Schluessels, also entscheidet die PIN.
            ("pinwechsel", &chiffrat, pinwechsel),
        ];
        for (name, bytes, quelle) in faelle {
            let (ordner, pfad) = geheimdatei(&format!("umstellen-{name}"), bytes);
            std::fs::set_permissions(&pfad, std::fs::Permissions::from_mode(0o600))
                .expect("Rechte");
            let ergebnis = umstellen(&pfad, &quelle, &neu).expect(name);
            assert_eq!(ergebnis.erfolg, Umstellerfolg::Umgestellt, "{name}");
            assert_eq!(
                ergebnis.aufgeloest,
                std::fs::canonicalize(&pfad).expect("aufloesen")
            );
            assert_eq!(
                ergebnis.stand.as_str(),
                "## A\npassword: x\n\n## B\nnote: y",
                "{name}"
            );
            let jetzt = Stempel::von_pfad(&pfad).expect("Stempel");
            assert!(
                ergebnis
                    .stempel
                    .is_some_and(|stempel| stempel.gleicht(&jetzt))
            );

            let platte = std::fs::read(&pfad).expect("lesen");
            assert_eq!(
                tresor::oeffnen_mit(&platte, &neu).expect("oeffnet"),
                EIGENWILLIG,
                "{name}"
            );
            assert!(tresor::oeffnen_mit(&platte, &alt).is_err());
            assert_eq!(namen(ordner.pfad()), ["secrets.txt"], "{name}");
            let rechte = std::fs::metadata(&pfad).expect("stat").permissions().mode();
            assert_eq!(rechte & 0o777, 0o600, "{name}");
        }
    }

    /// Ein gescheitertes Schreiben laesst die Datei Byte fuer Byte stehen, und
    /// zwar sowohl ein hereingereichter Fehler als auch der wirkliche
    /// Schreibweg in einem Ordner ohne Schreibrecht.
    #[test]
    fn ein_gescheitertes_schreiben_laesst_die_datei_stehen() {
        use std::os::unix::fs::PermissionsExt;
        let neu = kleiner_schluessel("0417", 2);
        let (ordner, pfad) = geheimdatei("umstellen-fehler", EIGENWILLIG);
        let ergebnis = Umschluss::bauen(&pfad, &Umstellquelle::Klartext, &neu)
            .expect("gebaut")
            .vollziehen(|_, _| Err(io::Error::other("voll")));
        assert!(
            matches!(ergebnis, Err(Umstellhindernis::NichtGeschrieben(ref grund)) if grund == "voll")
        );
        assert_eq!(std::fs::read(&pfad).expect("lesen"), EIGENWILLIG);

        std::fs::set_permissions(ordner.pfad(), std::fs::Permissions::from_mode(0o500))
            .expect("Rechte");
        let ergebnis = umstellen(&pfad, &Umstellquelle::Klartext, &neu);
        std::fs::set_permissions(ordner.pfad(), std::fs::Permissions::from_mode(0o700))
            .expect("Rechte zurueck");
        assert!(matches!(
            ergebnis,
            Err(Umstellhindernis::NichtGeschrieben(_))
        ));
        assert_eq!(std::fs::read(&pfad).expect("lesen"), EIGENWILLIG);
        assert_eq!(namen(ordner.pfad()), ["secrets.txt"]);
    }

    /// Aendert sich die Datei nach dem Lesen, wird nicht geschrieben: bei
    /// anderer Laenge, bei gleicher Laenge mit zurueckgestellter Zeit (dann
    /// sieht es allein der Inhalt), bei gleichem Inhalt mit neuer Zeit und wenn
    /// sie verschwunden ist.
    #[test]
    fn eine_aenderung_nach_dem_lesen_verhindert_das_schreiben() {
        let neu = kleiner_schluessel("0417", 2);
        let nie = |_: &Path, _: &Chiffrat| -> io::Result<()> { panic!("geschrieben") };
        let spaeter = std::time::SystemTime::now() + std::time::Duration::from_secs(5);
        let zeit_setzen = |pfad: &Path, zeit| {
            std::fs::File::options()
                .write(true)
                .open(pfad)
                .and_then(|datei| datei.set_modified(zeit))
                .expect("Zeit");
        };
        for fall in ["laenge", "inhalt", "zeit", "fort"] {
            let (_ordner, pfad) = geheimdatei(&format!("umstellen-fremd-{fall}"), b"## A\nx\n");
            let zeit = std::fs::metadata(&pfad)
                .and_then(|angaben| angaben.modified())
                .expect("Zeit");
            let umschluss =
                Umschluss::bauen(&pfad, &Umstellquelle::Klartext, &neu).expect("gebaut");
            match fall {
                "laenge" => std::fs::write(&pfad, b"## A\nlaenger\n").expect("schreiben"),
                "inhalt" => {
                    std::fs::write(&pfad, b"## A\ny\n").expect("schreiben");
                    zeit_setzen(&pfad, zeit);
                    assert!(
                        Stempel::von_pfad(&pfad)
                            .is_some_and(|jetzt| jetzt.gleicht(&umschluss.stempel)),
                        "der Stempel allein saehe diese Aenderung nicht"
                    );
                }
                "zeit" => zeit_setzen(&pfad, spaeter),
                _ => std::fs::remove_file(&pfad).expect("entfernen"),
            }
            let vorher = std::fs::read(&pfad).ok();
            let ergebnis = umschluss.vollziehen(nie);
            assert!(
                matches!(ergebnis, Err(Umstellhindernis::Veraendert)),
                "{fall}: {ergebnis:?}"
            );
            assert_eq!(std::fs::read(&pfad).ok(), vorher, "{fall}");
        }
    }

    /// Durch eine Verknuepfung wird das Ziel zum Chiffrat, und die Verknuepfung
    /// bleibt; das gilt auch fuer das gewoehnliche Sichern.
    #[test]
    fn eine_verknuepfung_bleibt_und_ihr_ziel_wird_chiffrat() {
        let neu = kleiner_schluessel("0417", 2);
        let ordner = Pruefordner::neu("umstellen-verknuepfung");
        let fern = ordner.pfad().join("fern");
        std::fs::create_dir(&fern).expect("Ordner");
        let ziel = fern.join("geheim.txt");
        std::fs::write(&ziel, EIGENWILLIG).expect("schreiben");
        let verweis = ordner.pfad().join("secrets.txt");
        std::os::unix::fs::symlink("fern/geheim.txt", &verweis).expect("Verknuepfung");
        let ist_verweis = |pfad: &Path| {
            std::fs::symlink_metadata(pfad)
                .expect("lstat")
                .file_type()
                .is_symlink()
        };

        let ergebnis = umstellen(&verweis, &Umstellquelle::Klartext, &neu).expect("umgestellt");
        assert_eq!(
            ergebnis.aufgeloest,
            std::fs::canonicalize(&ziel).expect("aufloesen")
        );
        assert!(ist_verweis(&verweis));
        assert_eq!(
            tresor::oeffnen_mit(&std::fs::read(&ziel).expect("lesen"), &neu).expect("oeffnet"),
            EIGENWILLIG
        );

        Chiffrat::verschliessen("## C\n", &neu)
            .expect("verschliessen")
            .schreiben(&verweis)
            .expect("schreiben");
        assert!(ist_verweis(&verweis));
        assert_eq!(
            tresor::oeffnen_mit(&std::fs::read(&ziel).expect("lesen"), &neu).expect("oeffnet"),
            b"## C\n"
        );
        assert_eq!(namen(&fern), ["geheim.txt"]);

        // Ohne Ziel: ein Fehler, und es entsteht nichts.
        std::fs::remove_file(&ziel).expect("entfernen");
        assert!(
            Chiffrat::verschliessen("## C\n", &neu)
                .expect("verschliessen")
                .schreiben(&verweis)
                .is_err()
        );
        assert!(ist_verweis(&verweis));
        assert!(matches!(
            umstellen(&verweis, &Umstellquelle::Klartext, &neu),
            Err(Umstellhindernis::OrdnerFehlt)
        ));
        assert!(namen(&fern).is_empty());
    }

    /// Was nicht umzustellen ist, bleibt stehen, jeder Grund mit seinem Wert.
    #[test]
    fn was_nicht_umzustellen_ist_bleibt_stehen() {
        let alt = kleiner_schluessel("1111", 1);
        let neu = kleiner_schluessel("0417", 2);
        let richtig = pin("1111");
        let falsch = pin("9999");
        let chiffrat = verschlossen(b"## A\n", &alt);
        let mut kaputter_kopf = chiffrat.clone();
        kaputter_kopf.truncate(tresor::KOPFLAENGE - 1);
        let mut kaputter_inhalt = chiffrat.clone();
        *kaputter_inhalt.last_mut().expect("Bytes") ^= 1;
        let kein_text = verschlossen(b"\xFF\xFE", &alt);
        let zu_gross = vec![b'a'; usize::try_from(datei::EDITORGRENZE).expect("passt") + 1];

        let pruefen = |name: &str, bytes: &[u8], quelle: &Umstellquelle<'_>| {
            let (ordner, pfad) = geheimdatei(&format!("umstellen-nein-{name}"), bytes);
            let hindernis = umstellen(&pfad, quelle, &neu).expect_err(name);
            assert!(std::fs::read(&pfad).expect("lesen") == bytes, "{name}");
            assert_eq!(namen(ordner.pfad()), ["secrets.txt"], "{name}");
            hindernis
        };
        for (name, bytes, quelle) in [
            ("falsche-pin", &chiffrat, Umstellquelle::Pin(&falsch)),
            (
                "fremder-schluessel",
                &chiffrat,
                Umstellquelle::Schluessel(&neu),
            ),
            ("inhalt", &kaputter_inhalt, Umstellquelle::Pin(&richtig)),
        ] {
            assert_eq!(
                pruefen(name, bytes, &quelle),
                Umstellhindernis::PasstNicht,
                "{name}"
            );
        }
        for (name, bytes, quelle) in [
            ("kopf", &kaputter_kopf, Umstellquelle::Pin(&richtig)),
            ("kein-text", &kein_text, Umstellquelle::Pin(&richtig)),
            (
                "klartext-kein-text",
                &vec![0xFF, b'a'],
                Umstellquelle::Klartext,
            ),
            ("zu-gross", &zu_gross, Umstellquelle::Klartext),
            (
                "klartext-statt-chiffrat",
                &b"## A\n".to_vec(),
                Umstellquelle::Pin(&richtig),
            ),
        ] {
            assert!(
                matches!(
                    pruefen(name, bytes, &quelle),
                    Umstellhindernis::NichtLesbar(_)
                ),
                "{name}"
            );
        }
        // Verschlossene Bytes werden nie ein zweites Mal verschlossen, und eine
        // leer gewordene Datei ist nicht mehr die, der zugestimmt wurde.
        for (name, bytes, quelle) in [
            (
                "schon-verschlossen",
                chiffrat.as_slice(),
                Umstellquelle::Klartext,
            ),
            ("leer", b"".as_slice(), Umstellquelle::Klartext),
            ("leer-pin", b"".as_slice(), Umstellquelle::Pin(&richtig)),
        ] {
            assert_eq!(
                pruefen(name, bytes, &quelle),
                Umstellhindernis::Veraendert,
                "{name}"
            );
        }
    }

    /// Eine Laufwerksgruppe: jede Datei bekommt ihr Ergebnis in der
    /// Reihenfolge der Liste, auch hinter einer gescheiterten; ein zweiter Lauf
    /// schreibt nichts mehr.
    #[test]
    fn umstellung_fahren_meldet_je_datei_ihr_ergebnis() {
        let alt = kleiner_schluessel("1111", 1);
        let alte_pin = pin("1111");
        let neu = kleiner_schluessel("0417", 2);
        let ordner = Pruefordner::neu("umstellung-fahren");
        let anlegen = |name: &str, bytes: Option<&[u8]>| {
            let unter = ordner.pfad().join(name);
            std::fs::create_dir(&unter).expect("Ordner");
            let pfad = unter.join("secrets.txt");
            if let Some(bytes) = bytes {
                std::fs::write(&pfad, bytes).expect("schreiben");
            }
            pfad
        };
        let verweis = ordner.pfad().join("verweis.txt");
        std::os::unix::fs::symlink("nirgends", &verweis).expect("Verknuepfung");
        let unter_neu = verschlossen(b"## N\n", &neu);
        let faelle: Vec<(PathBuf, Umstellergebnis)> = vec![
            (
                anlegen("a", Some(&verschlossen(b"## A\n", &alt))),
                Ok(Umstellerfolg::Umgestellt),
            ),
            (
                anlegen(
                    "fremd",
                    Some(&verschlossen(b"## F\n", &kleiner_schluessel("5555", 3))),
                ),
                Err(Umstellhindernis::PasstNicht),
            ),
            (anlegen("fehlt", None), Err(Umstellhindernis::Fehlt)),
            (
                ordner.pfad().join("kein-ordner/secrets.txt"),
                Err(Umstellhindernis::OrdnerFehlt),
            ),
            (verweis, Err(Umstellhindernis::OrdnerFehlt)),
            (anlegen("leer", Some(b"")), Ok(Umstellerfolg::SchonNeu)),
            (
                anlegen("neu", Some(&unter_neu)),
                Ok(Umstellerfolg::SchonNeu),
            ),
            // Dieselbe PIN unter einem anderen Salz.
            (
                anlegen(
                    "salz",
                    Some(&verschlossen(b"## S\n", &kleiner_schluessel("1111", 4))),
                ),
                Ok(Umstellerfolg::Umgestellt),
            ),
        ];
        let orte: Vec<PathBuf> = faelle.iter().map(|(ort, _)| ort.clone()).collect();

        let mut gemeldet = Vec::new();
        umstellung_fahren(&orte, &alt, &alte_pin, &neu, |ort, ergebnis| {
            gemeldet.push((ort.to_path_buf(), ergebnis));
        });
        assert_eq!(gemeldet, faelle);
        assert_eq!(std::fs::read(&orte[6]).expect("lesen"), unter_neu);
        assert!(std::fs::read(&orte[5]).expect("lesen").is_empty());

        let mut geschrieben = 0;
        let mut wieder = Vec::new();
        umstellung_fahren_ueber(
            &orte,
            &Umstellquelle::Pinwechsel {
                schluessel: &alt,
                pin: &alte_pin,
            },
            &neu,
            |_, _| {
                geschrieben += 1;
                Ok(())
            },
            |_, ergebnis| wieder.push(ergebnis),
        );
        assert_eq!(geschrieben, 0);
        assert_eq!(wieder[0], Ok(Umstellerfolg::SchonNeu));
        assert_eq!(wieder[7], Ok(Umstellerfolg::SchonNeu));
    }

    /// Bricht der Vorgang an irgendeiner Stelle ab, oeffnet jede von drei
    /// Dateien mit genau einer der zwei PINs, und ein zweiter Lauf bringt den
    /// Rest unter die neue. Der Abbruch ist hier eine Panik am Schreibweg: vor
    /// der Nachbardatei, zwischen ihr und dem `rename`, und nach ihm.
    #[test]
    fn nach_jedem_abbruch_oeffnet_jede_datei_mit_genau_einer_der_zwei_pins() {
        let alt = kleiner_schluessel("1111", 1);
        let neu = kleiner_schluessel("0417", 2);
        let alte_pin = pin("1111");
        for abbruch_bei in 0..3 {
            for stufe in 0..3 {
                let ordner = Pruefordner::neu(&format!("abbruch-{abbruch_bei}-{stufe}"));
                // Die dritte mit derselben PIN unter einem anderen Salz.
                let orte: Vec<PathBuf> = [1, 1, 7]
                    .iter()
                    .enumerate()
                    .map(|(nummer, salz)| {
                        let unter = ordner.pfad().join(nummer.to_string());
                        std::fs::create_dir(&unter).expect("Ordner");
                        let pfad = unter.join("secrets.txt");
                        let inhalt = format!("## {nummer}\n");
                        let bytes =
                            verschlossen(inhalt.as_bytes(), &kleiner_schluessel("1111", *salz));
                        std::fs::write(&pfad, bytes).expect("schreiben");
                        pfad
                    })
                    .collect();
                let quelle = Umstellquelle::Pinwechsel {
                    schluessel: &alt,
                    pin: &alte_pin,
                };
                let mut nummer = 0;
                let abgebrochen = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    umstellung_fahren_ueber(
                        &orte,
                        &quelle,
                        &neu,
                        |ziel, chiffrat| {
                            let jetzt = nummer == abbruch_bei;
                            nummer += 1;
                            assert!(!jetzt || stufe != 0, "Abbruch vor der Nachbardatei");
                            let nachbar = chiffrat.vorbereiten(ziel)?;
                            assert!(!jetzt || stufe != 1, "Abbruch vor dem Umbenennen");
                            nachbar.umbenennen()?;
                            assert!(!jetzt || stufe != 2, "Abbruch nach dem Umbenennen");
                            Ok(())
                        },
                        |_, _| {},
                    );
                }));
                assert!(abgebrochen.is_err());
                for (nummer, ort) in orte.iter().enumerate() {
                    let bytes = std::fs::read(ort).expect("lesen");
                    let mit_neu = tresor::oeffnen_mit(&bytes, &neu).is_ok();
                    let mit_alt = tresor::oeffnen(&bytes, &alte_pin).is_ok();
                    let umgestellt = nummer < abbruch_bei || (nummer == abbruch_bei && stufe == 2);
                    assert_eq!((mit_neu, mit_alt), (umgestellt, !umgestellt));
                }

                umstellung_fahren(&orte, &alt, &alte_pin, &neu, |ort, ergebnis| {
                    assert!(ergebnis.is_ok(), "{}: {ergebnis:?}", ort.display());
                });
                for (nummer, ort) in orte.iter().enumerate() {
                    assert_eq!(
                        tresor::oeffnen_mit(&std::fs::read(ort).expect("lesen"), &neu),
                        Ok(format!("## {nummer}\n").into_bytes())
                    );
                }
            }
        }
    }

    /// Zwei Faeden stellen dieselbe Datei zugleich um, jeder unter einer anderen
    /// Schreibweise ihres Pfads, die `canonicalize` nicht zusammenfuehrt, und ein
    /// dritter liest dazwischen. Er sieht immer eine ganze Datei unter genau
    /// einer der zwei PINs, beide Umstellungen gelingen, und keine
    /// Nachbardatei bleibt liegen.
    #[test]
    fn zwei_faeden_an_derselben_datei_hinterlassen_nie_eine_halbe() {
        use std::os::unix::fs::MetadataExt;
        use std::sync::Barrier;
        use std::sync::atomic::{AtomicBool, Ordering};
        let alt = kleiner_schluessel("1111", 1);
        let neu = kleiner_schluessel("0417", 2);
        let alte_pin = pin("1111");
        let klartext = [b"## A\n".as_slice(), &vec![b'y'; 200_000], b"\n"].concat();
        let chiffrat = verschlossen(&klartext, &alt);
        let ordner = Pruefordner::neu("umstellung-zwei-faeden");
        let wurzel = std::fs::canonicalize(ordner.pfad()).expect("aufgeloest");
        let eine = wurzel.join("secrets.txt");
        let andere =
            Path::new("/System/Volumes/Data").join(eine.strip_prefix("/").expect("absolut"));
        for _ in 0..25 {
            std::fs::write(&eine, &chiffrat).expect("schreiben");
            let inode = |pfad: &Path| std::fs::metadata(pfad).expect("stat").ino();
            assert_eq!(inode(&eine), inode(&andere));
            assert_eq!(std::fs::canonicalize(&andere).expect("aufgeloest"), andere);

            let start = Barrier::new(3);
            let fertig = AtomicBool::new(false);
            std::thread::scope(|faeden| {
                let schreiber = [&eine, &andere].map(|ort| {
                    faeden.spawn(|| {
                        let mut ergebnisse = Vec::new();
                        start.wait();
                        umstellung_fahren(
                            std::slice::from_ref(ort),
                            &alt,
                            &alte_pin,
                            &neu,
                            |_, ergebnis| ergebnisse.push(ergebnis),
                        );
                        ergebnisse
                    })
                });
                let leser = faeden.spawn(|| {
                    start.wait();
                    while !fertig.load(Ordering::Relaxed) {
                        let bytes = std::fs::read(&eine).expect("lesen");
                        assert!(
                            bytes == chiffrat || tresor::oeffnen_mit(&bytes, &neu).is_ok(),
                            "{} Bytes, die keine PIN oeffnet",
                            bytes.len()
                        );
                    }
                });
                let ergebnisse = schreiber.map(|faden| faden.join().expect("kein Absturz"));
                fertig.store(true, Ordering::Relaxed);
                leser.join().expect("jede gelesene Datei ist ganz");
                for ergebnis in ergebnisse {
                    assert!(matches!(ergebnis[..], [Ok(_)]), "{ergebnis:?}");
                }
            });
            assert!(
                tresor::oeffnen_mit(&std::fs::read(&eine).expect("lesen"), &neu)
                    .is_ok_and(|zurueck| zurueck == klartext)
            );
            assert_eq!(namen(&wurzel), ["secrets.txt"]);
        }
    }

    /// Hat ein anderer dieselbe Datei umgestellt, waehrend diese Umstellung sie
    /// in der Hand hatte, kommt sie einmal neu dran und gilt als umgestellt,
    /// statt als fremd geaendert im Blatt zu stehen.
    #[test]
    fn eine_unterdessen_umgestellte_datei_steht_nicht_als_rest_da() {
        let alt = kleiner_schluessel("1111", 1);
        let neu = kleiner_schluessel("0417", 2);
        let alte_pin = pin("1111");
        let quelle = Umstellquelle::Pinwechsel {
            schluessel: &alt,
            pin: &alte_pin,
        };
        let (_ordner, pfad) = geheimdatei("umstellung-nochmal", &verschlossen(b"## A\n", &alt));
        // Der andere ist zwischen Lesen und Schreiben fertig geworden.
        let umschluss = Umschluss::bauen(&pfad, &quelle, &neu).expect("gebaut");
        umstellen(&pfad, &quelle, &neu).expect("der andere");
        assert_eq!(
            umschluss
                .vollziehen(|ziel, chiffrat| chiffrat.schreiben(ziel))
                .map(|umgestellt| umgestellt.erfolg),
            Err(Umstellhindernis::Veraendert)
        );
        // Dieselbe Lage in der Umstellung selbst: der erste Versuch meldet es.
        let mut versuche = 0;
        let ergebnis = mit_zweitem_versuch(|| {
            versuche += 1;
            if versuche == 1 {
                return Err(Umstellhindernis::Veraendert);
            }
            umstellen(&pfad, &quelle, &neu).map(|umgestellt| umgestellt.erfolg)
        });
        assert_eq!((versuche, ergebnis), (2, Ok(Umstellerfolg::SchonNeu)));
        let mut versuche = 0;
        let ergebnis = mit_zweitem_versuch(|| {
            versuche += 1;
            Err(Umstellhindernis::Veraendert)
        });
        assert_eq!((versuche, ergebnis), (2, Err(Umstellhindernis::Veraendert)));
    }

    /// Das Schreiben der zweiten von drei Dateien scheitert, oder ein anderes
    /// Programm ist an ihr: sie bleibt Byte fuer Byte, und die dritte kommt
    /// trotzdem mit.
    #[test]
    fn eine_gescheiterte_datei_haelt_die_naechste_nicht_auf() {
        let alt = kleiner_schluessel("1111", 1);
        let neu = kleiner_schluessel("0417", 2);
        let alte_pin = pin("1111");
        let ordner = Pruefordner::neu("umstellung-zweite");
        let orte: Vec<PathBuf> = ["a", "b", "c"]
            .iter()
            .map(|name| ordner.pfad().join(name))
            .collect();
        for ort in &orte {
            std::fs::write(ort, verschlossen(b"## A\n", &alt)).expect("schreiben");
        }
        let vorher = std::fs::read(&orte[1]).expect("lesen");
        let mut gemeldet = Vec::new();
        umstellung_fahren_ueber(
            &orte,
            &Umstellquelle::Pinwechsel {
                schluessel: &alt,
                pin: &alte_pin,
            },
            &neu,
            |ziel, chiffrat| {
                if ziel.ends_with("b") {
                    return Err(io::Error::other("Platte voll"));
                }
                chiffrat.schreiben(ziel)
            },
            |_, ergebnis| gemeldet.push(ergebnis),
        );
        assert_eq!(
            gemeldet,
            [
                Ok(Umstellerfolg::Umgestellt),
                Err(Umstellhindernis::NichtGeschrieben("Platte voll".to_owned())),
                Ok(Umstellerfolg::Umgestellt),
            ]
        );
        assert_eq!(std::fs::read(&orte[1]).expect("lesen"), vorher);

        let quelle = Umstellquelle::Schluessel(&alt);
        let umschluss = Umschluss::bauen(&orte[1], &quelle, &neu).expect("gebaut");
        let fremd = verschlossen(b"## von aussen\n", &alt);
        std::fs::write(&orte[1], &fremd).expect("schreiben");
        assert_eq!(
            umschluss
                .vollziehen(|ziel, chiffrat| chiffrat.schreiben(ziel))
                .map(|umgestellt| umgestellt.erfolg),
            Err(Umstellhindernis::Veraendert)
        );
        assert_eq!(std::fs::read(&orte[1]).expect("lesen"), fremd);
    }

    /// Wann die Datei im Notizordner fehlt und wann sie nicht erreichbar ist.
    #[test]
    fn im_zweifel_ist_die_notizdatei_nicht_erreichbar() {
        use std::os::unix::fs::PermissionsExt;
        use std::os::unix::fs::symlink;
        let ordner = Pruefordner::neu("notizdatei-befund");
        let wurzel = ordner.pfad();
        let befund =
            |pfad: PathBuf| notizdatei_befund(Some(&Heimordner::ohne_aufloesung(pfad, None)));

        assert!(matches!(notizdatei_befund(None), Notizdateibefund::Fehlt));
        // Der Notizordner ist noch nicht angelegt, der Ordner darueber steht.
        assert!(matches!(
            befund(wurzel.join("neu")),
            Notizdateibefund::Fehlt
        ));
        // Auch der Ordner darueber fehlt: es kann ein Laufwerk sein.
        assert!(matches!(
            befund(wurzel.join("fort/notizen")),
            Notizdateibefund::NichtErreichbar
        ));

        let heim = wurzel.join("heim");
        std::fs::create_dir(&heim).expect("Ordner");
        assert!(matches!(befund(heim.clone()), Notizdateibefund::Fehlt));

        let datei = heim.join("secrets.txt");
        symlink(wurzel.join("fort/secrets.txt"), &datei).expect("Verknuepfung");
        assert!(matches!(
            befund(heim.clone()),
            Notizdateibefund::NichtErreichbar
        ));
        std::fs::remove_file(&datei).expect("entfernen");

        std::fs::create_dir(&datei).expect("Ordner am Namen");
        assert!(matches!(
            befund(heim.clone()),
            Notizdateibefund::NichtLesbar(_)
        ));
        std::fs::remove_dir(&datei).expect("entfernen");

        // Die ganze Datei, nicht allein der Kopf.
        let lang = verschlossen(&vec![b'a'; 100_000], &kleiner_schluessel("0417", 5));
        std::fs::write(&datei, &lang).expect("schreiben");
        match befund(heim.clone()) {
            Notizdateibefund::Gelesen(bytes) => assert!(*bytes == lang),
            anderer => panic!("{anderer:?}"),
        }

        std::fs::set_permissions(&heim, std::fs::Permissions::from_mode(0o000)).expect("Rechte");
        let gesperrt = befund(heim.clone());
        std::fs::set_permissions(&heim, std::fs::Permissions::from_mode(0o700)).expect("zurueck");
        assert!(matches!(gesperrt, Notizdateibefund::NichtLesbar(_)));

        // Der Notizordner als Verknuepfung ins Leere.
        let verweis = wurzel.join("verweis");
        symlink(wurzel.join("fort"), &verweis).expect("Verknuepfung");
        assert!(matches!(befund(verweis), Notizdateibefund::NichtErreichbar));
    }

    /// Ein Ordner unter einem Einhaengeort steht nur, wenn dort ein anderes
    /// Geraet liegt; der stehengebliebene leere Ordner zaehlt nicht, auch nicht
    /// ueber eine Verknuepfung.
    #[test]
    fn ein_leerer_einhaengepunkt_ist_kein_laufwerk() {
        let ordner = Pruefordner::neu("einhaengepunkt");
        let einhaengeort = ordner.pfad().join("Volumes");
        let punkt = einhaengeort.join("NAS");
        std::fs::create_dir_all(&punkt).expect("Ordner");
        let verweis = ordner.pfad().join("verweis");
        std::os::unix::fs::symlink(&punkt, &verweis).expect("Verknuepfung");

        assert!(!ordner_steht_neben(&punkt, &[&einhaengeort]));
        assert!(!ordner_steht_neben(&verweis, &[&einhaengeort]));
        assert!(!ordner_steht_neben(&einhaengeort, &[&einhaengeort]));
        assert!(ordner_steht_neben(ordner.pfad(), &[&einhaengeort]));
        assert!(ordner_steht_neben(&punkt, &[]));
        // `/dev` ist auf jedem macOS ein eigenes Geraet unter der Wurzel.
        assert!(ordner_steht_neben(Path::new("/dev"), &[Path::new("/")]));
        assert!(!ordner_steht(Path::new("/Volumes")));
    }

    /// Der Befund nennt Lage, Verweise, aufgeloesten Pfad und ob es die Datei
    /// im Notizordner ist; mit einem Pruefstueck bleibt sie ungelesen.
    #[test]
    fn der_befund_nennt_was_vor_dem_blatt_zu_wissen_ist() {
        let ordner = Pruefordner::neu("befund");
        let gemeinsamer = kleiner_schluessel("0417", 5);
        let heimpfad = ordner.pfad().join("heim");
        std::fs::create_dir(&heimpfad).expect("Ordner");
        let heim = Heimordner::ohne_aufloesung(heimpfad.clone(), None);
        let fremde = ordner.pfad().join("secrets.txt");
        std::fs::write(&fremde, "## A\n").expect("schreiben");

        let befund = befund_erheben(&fremde, None, Some(&heim)).expect("Befund");
        assert_eq!(befund.lage, Dateilage::Klartext);
        assert!(matches!(befund.bezug, Bezug::Keiner));
        assert_eq!(befund.verweise, 1);
        assert!(!befund.ist_notizdatei);

        std::fs::hard_link(&fremde, ordner.pfad().join("zweiter")).expect("harter Verweis");
        let eigene = heimpfad.join("secrets.txt");
        std::fs::write(&eigene, verschlossen(b"## N\n", &gemeinsamer)).expect("schreiben");
        let befund = befund_erheben(&fremde, None, Some(&heim)).expect("Befund");
        assert_eq!(befund.verweise, 2);
        assert!(matches!(befund.bezug, Bezug::Notizdatei(_)));

        let verweis = ordner.pfad().join("verweis");
        std::os::unix::fs::symlink(&eigene, &verweis).expect("Verknuepfung");
        let pruefstueck = Pruefstueck::aus_schluessel(&gemeinsamer).expect("Pruefstueck");
        let befund = befund_erheben(&eigene, Some(pruefstueck), Some(&heim)).expect("Befund");
        assert_eq!(befund.lage, Dateilage::Chiffrat);
        assert!(matches!(befund.bezug, Bezug::Pruefstueck(_)));
        assert!(befund.ist_notizdatei);
        let ueber_verweis = befund_erheben(&verweis, None, None).expect("Befund");
        assert_eq!(ueber_verweis.aufgeloest, befund.aufgeloest);
        assert!(!ueber_verweis.ist_notizdatei);

        // Solange es die Datei nicht gibt, fuehrt die unter dem frueheren Namen,
        // und gelesen wird sie allein.
        let fruehere = heimpfad.join(ALTER_GEHEIMNISNAME);
        std::fs::rename(&eigene, &fruehere).expect("umbenennen");
        let befund = befund_erheben(&fremde, None, Some(&heim)).expect("Befund");
        assert!(matches!(befund.bezug, Bezug::Notizdatei(_)));
        assert!(fruehere.exists() && !eigene.exists());

        // Klartext, der nicht in den Editor kaeme, weist schon der Befund ab.
        std::fs::write(&fremde, b"## A\n\xff\xfe").expect("schreiben");
        assert!(matches!(
            befund_erheben(&fremde, None, Some(&heim)),
            Err(Abweisung::NichtAlsTextLesbar { .. })
        ));
        let zu_gross = usize::try_from(datei::EDITORGRENZE).expect("passt") + 1;
        std::fs::write(&fremde, vec![b'a'; zu_gross]).expect("schreiben");
        assert!(befund_erheben(&fremde, None, Some(&heim)).is_err());

        assert!(befund_erheben(&ordner.pfad().join("fort"), None, None).is_err());
        assert!(befund_erheben(&heimpfad, None, None).is_err());
    }

    /// Eine leere Datei bekommt den gemeinsamen Schluessel und keinen neuen;
    /// ohne Bezug legt allein eine PIN einen fest, und ist der Bezug nicht zu
    /// erfahren, gar nichts.
    #[test]
    fn eine_leere_datei_bekommt_den_gemeinsamen_schluessel() {
        let (_ordner, pfad) = geheimdatei("bezug-leer", b"");
        let gemeinsamer = kleiner_schluessel("0417", 5);
        let bezug =
            Bezug::Pruefstueck(Pruefstueck::aus_schluessel(&gemeinsamer).expect("Pruefstueck"));
        let mit_pin = Oeffnungsmittel::Pin(pin("0417"));

        let lesung = geheimnisse_lesen_am_bezug(&pfad, &mit_pin, &bezug, false).expect("gelesen");
        assert_eq!(lesung.lage, Dateilage::Leer);
        match lesung.fall {
            Oeffnungsfall::Oeffnet {
                klartext,
                gemeinsamer: schluessel,
                umstellen_von,
            } => {
                assert!(klartext.is_empty() && umstellen_von.is_none());
                assert_eq!(schluessel, gemeinsamer);
            }
            anderer => panic!("{anderer:?}"),
        }
        let falsch = Oeffnungsmittel::Pin(pin("1111"));
        let lesung = geheimnisse_lesen_am_bezug(&pfad, &falsch, &bezug, false).expect("gelesen");
        assert!(!matches!(lesung.fall, Oeffnungsfall::Oeffnet { .. }));

        let lesung =
            geheimnisse_lesen_am_bezug(&pfad, &mit_pin, &Bezug::Keiner, false).expect("gelesen");
        assert!(matches!(lesung.fall, Oeffnungsfall::Oeffnet { .. }));
        let mit_schluessel = Oeffnungsmittel::Schluessel(gemeinsamer);
        let lesung = geheimnisse_lesen_am_bezug(&pfad, &mit_schluessel, &Bezug::Keiner, false)
            .expect("gelesen");
        assert!(!matches!(lesung.fall, Oeffnungsfall::Oeffnet { .. }));

        let unbestimmt = Bezug::bestimmen(None, || Notizdateibefund::NichtErreichbar);
        assert!(matches!(
            geheimnisse_lesen_am_bezug(&pfad, &mit_pin, &unbestimmt, false),
            Err(Bezugslesefehler::Bezug(Bezugsabweisung::Unbestimmt(_)))
        ));
        assert!(std::fs::read(&pfad).expect("lesen").is_empty());
    }
}
