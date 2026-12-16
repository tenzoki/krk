//! Atomares Schreiben: erst vollstaendig in eine Nachbardatei, dann
//! `rename(2)` auf das Ziel.
//!
//! `rename` innerhalb eines Dateisystems ist unteilbar. Wer die Zieldatei
//! liest, sieht deshalb entweder den alten Inhalt ganz oder den neuen ganz,
//! nie eine halb geschriebene Datei. Ein Absturz vor dem `rename` laesst die
//! alte Datei genau so stehen, wie sie war.
//!
//! **Der Vorgang ist in zwei Schritte geteilt, und das ist keine Bequemlichkeit
//! fuer die Pruefung.** [`vorbereiten`] endet genau in der Luecke zwischen
//! Schreiben und Umbenennen, [`Nachbardatei::umbenennen`] schliesst sie. Nur so
//! laesst sich die Zusage "ein Abbruch dazwischen laesst die alte Datei
//! unveraendert" an einem Prozess pruefen, der wirklich stirbt, statt an einem,
//! der die Luecke nur nachspielt. [`schreiben`] setzt beide Schritte zusammen
//! und ist der Weg, den der Alltag geht.
//!
//! # Geschrieben wird aus einem Leser und nicht aus einer Zeichenkette
//!
//! Bis zur Runde 9 nahmen beide Funktionen `&str`. Die Runde 9 hat den
//! Notizzettel gebracht, und mit ihm zwei Nutzlasten, die keine Zeichenkette
//! waren: eine Zetteldatei ohne gueltiges UTF-8 und eine ueber
//! `text::datei::EDITORGRENZE`, die aus ihrem offenen Deskriptor in Stuecken
//! ueber [`io::copy`] auf die Platte floss. Der Zettelweg ist mit der
//! krkhome-Arbeit gefallen; der Leser ist geblieben, und die erste der zwei
//! Nutzlasten mit ihm:
//!
//! - **Eine Ablagedatei, die kein gueltiges UTF-8 traegt.** Sie wird
//!   beiseitegelegt, also Byte fuer Byte kopiert; eine ungueltige Bytefolge ist
//!   definitionsgemaess kein `&str`, und ein Ersatzzeichen darin waere genau der
//!   Verlust, den das Beiseitelegen verhindern soll.
//!
//! **Eine obere Schranke fuer die Menge steht hier nicht und gehoert nicht
//! hierher.** Diese Datei schreibt, was ihr gereicht wird, bis die Quelle zu
//! Ende ist; wer begrenzen will, reicht einen `Take` herein und liest an dessen
//! `limit()` ab, ob die Quelle vorher zu Ende war. So macht es
//! `Zugang::beiseite_legen`, und dort steht auch der Grund.
//!
//! Wer eine Zeichenkette hat, uebergibt `&mut text.as_bytes()`; `&[u8]` ist
//! selbst ein Leser. Eine zweite Schreibfunktion neben dieser waere der zweite
//! Schreibweg, den der Datensatz vom 260812-1105 ausschliesst.
//!
//! # Die Rechte der Zieldatei ueberleben das Schreiben
//!
//! `rename` ersetzt die Datei, und alles, was am ersetzten Eintrag hing, haengt
//! danach am neuen. Bis zum 260905 hiess das: die Nachbardatei kam aus
//! `fs::File::create`, trug also `0666 & ~umask`, und dieser Modus stand nach
//! dem Umbenennen an der Stelle des Ziels. Eine Datei auf `600` war danach fuer
//! jeden Nutzer des Geraetes lesbar, und ein Script auf `755` lief nicht mehr
//! (`shared/issues/260904-1902_*_das-atomare-schreiben-weitet-die-rechte-einer-600-datei-auf-644.md`).
//!
//! [`vorbereiten`] uebertraegt deshalb die neun Rechtebits eines **bestehenden**
//! Ziels auf die Nachbardatei, und zwar **bevor** der Inhalt in sie flieszt. Die
//! Reihenfolge ist der Punkt: stuende die Uebertragung erst vor dem `rename`,
//! laege der Inhalt einer `600`-Datei fuer die Dauer des Schreibens unter `644`
//! neben ihr.
//!
//! **Was diese Datei nicht uebertraegt, uebertraegt niemand**, und das steht
//! hier, damit ein spaeterer Leser nicht danach sucht: Besitzer und Gruppe, die
//! erweiterten Attribute samt Finder-Marken, die Zugriffslisten, die
//! Dateiflags, das Anlagedatum und die harten Verweise auf denselben Inhalt
//! gehen mit dem ersetzten Eintrag verloren; die drei Sonderbits `setuid`,
//! `setgid` und `sticky` bleiben absichtlich aussen vor, siehe [`RECHTEMASKE`].
//! Das Aenderungsdatum steht danach auf jetzt, und das ist richtig: die Datei
//! **ist** gerade geaendert worden. Der Datensatz dazu ist
//! `shared/issues/260905-0406_*_das-atomare-schreiben-verliert-besitzer-attribute-und-zugriffslisten-der-ersetzten-datei.md`.
//!
//! # Zwei Namen fuer die Nachbardatei, weil nicht jeder Schreiber allein ist
//!
//! ```text
//!  vorbereiten, schreiben            <ziel>.neu             hoechstens ein Schreiber zugleich
//!  vorbereiten_je_vorgang,
//!  schreiben_je_vorgang,
//!  schreiben_in_fremdem_ordner       <ziel>.<16 hex>.neu    beliebig viele, jeder mit eigener Datei
//! ```
//!
//! **Der feste Name setzt voraus, dass an einem Ziel hoechstens einer
//! schreibt.** Sonst entfernt der zweite die Nachbardatei des ersten und legt
//! unter demselben Namen seine eigene an, und der erste benennt sie um, halb
//! geschrieben. Scheitert der zweite danach oder stirbt er, steht am Ziel eine
//! unvollstaendige Datei. Die Dateien des Ablageordners erfuellen die
//! Voraussetzung ueber [`super::sperre`].
//!
//! Wo keine Sperre steht und mehrere Schreiber moeglich sind, traegt jeder
//! Vorgang seinen eigenen Namen ([`vorbereiten_je_vorgang`]). **Umbenannt wird
//! dann allein, was der Vorgang selbst ganz geschrieben hat**, gleich ob der
//! andere ein Faden, ein zweiter Prozess oder ein anderer Rechner an derselben
//! Freigabe ist und unter welchem Pfad er die Datei kennt. Das gilt fuer jede
//! Datei ausserhalb des Ablageordners: `secrets.txt` (`tresorweg::Chiffrat` in
//! `krk-ui`), jede andere Datei, die der Editor oder die Quicknote sichert
//! (`text::datei::sichern`), und die Markdown-Ausgabe der Tastenbelegung.
//!
//! # Zwei Wege, weil ein Rest nicht ueberall gleich erkannt wird
//!
//! Ein Absturz laesst die Nachbardatei liegen, und ein spaeteres Schreiben
//! raeumt sie ab, sobald sie aelter als [`LIEGEZEIT`] ist. Wer schreibt, waehlt
//! den Weg danach, wem der Ordner gehoert:
//!
//! ```text
//!                                 schreiben_je_vorgang    schreiben_in_fremdem_ordner
//!  Rufer                          secrets.txt             jede andere Datei des Nutzers
//!  <ziel>.<16 hex>.neu            abgeraeumt              abgeraeumt
//!  <ziel>.neu (frueherer Name)    abgeraeumt              bleibt
//!  gelesen wird der Ordner        bei jedem Schreiben,    je Ziel hoechstens einmal in LIEGEZEIT,
//!                                 vor der Rueckkehr       auf einem eigenen Faden
//! ```
//!
//! **Der feste Name bleibt neben einer beliebigen Datei stehen**, weil
//! `notiz.txt.neu` ebenso gut eine Datei des Nutzers ist und sich am Namen nicht
//! entscheiden laesst, welche von beiden. Den Rest einer frueheren Fassung
//! entfernt dort der Nutzer. Neben `secrets.txt` kann er das Chiffrat einer
//! frueheren PIN sein, und dort faellt er weiter.
//!
//! **Der Ordner wird nebenher gelesen**, weil der Editor auf dem Hauptfaden
//! sichert: bei 100.000 Eintraegen kostete das Lesen auf dem internen
//! Datentraeger je Sichern rund 50 ms neben rund 5 ms fuer das Schreiben
//! (gemessen am 261216), und eine Freigabe antwortet langsamer.

use std::collections::HashMap;
use std::ffi::OsStr;
use std::fs;
use std::hash::{BuildHasher, Hasher, RandomState};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use crate::sprache::{Text, satz};

/// Die Endung, die die Nachbardatei vom Ziel unterscheidet.
pub const NACHBARENDUNG: &str = "neu";

/// Die Endung, unter der eine beschaedigte Datei zur Seite gelegt wird.
pub const BESCHAEDIGTENDUNG: &str = "beschaedigt";

/// Die Bits des Dateimodus, die diese Datei uebertraegt: die neun Rechtebits
/// und **nichts** darueber hinaus.
///
/// Ausserhalb der Maske liegen zwei Dinge, und sie bleiben aus zwei
/// verschiedenen Gruenden draussen.
///
/// - **Die Typbits.** `metadata().permissions().mode()` liefert das ganze
///   `st_mode`, also auch `S_IFREG`. `chmod(2)` laesst die Wirkung dieser Bits
///   ausdruecklich unspezifiziert; sie mitzureichen hiesse, sich auf etwas zu
///   verlassen, das keine Zusage ist.
/// - **Die Sonderbits `setuid`, `setgid` und `sticky`.** Sie bleiben bewusst
///   aussen vor. Die Nachbardatei gehoert dem schreibenden Nutzer, das
///   ersetzte Ziel muss ihm nicht gehoert haben; ein mitgetragenes `setuid`
///   uebertruege das Recht eines fremden Besitzers auf einen Inhalt, den dieser
///   Nutzer geschrieben hat. Verloren geht dabei nichts, was heute erhalten
///   bliebe: vor dem 260905 fielen alle zwoelf Bits.
pub const RECHTEMASKE: u32 = 0o777;

/// Der Pfad der Nachbardatei zu einem Ziel.
///
/// Der feste Name, fuer ein Ziel mit hoechstens einem Schreiber; den anderen
/// baut [`vorbereiten_je_vorgang`].
///
/// Der Name ist fest abgeleitet und traegt keine Laufnummer. Ein Absturz
/// hinterlaesst damit hoechstens eine einzige liegengebliebene Datei statt
/// einer wachsenden Reihe, und der naechste Schreibvorgang raeumt sie ab.
/// Gelesen wird sie von niemandem.
///
/// **Der Nachbar [`beiseitepfad`] traegt ebenfalls keine Laufnummer, aber aus
/// dem umgekehrten Grund**, und wer die beiden Begruendungen fuer dieselbe
/// Regel haelt, verwechselt sie beim naechsten Umbau: die Nachbardatei darf
/// ueberschrieben werden, weil niemand sie liest; die zur Seite gelegte Datei
/// darf es gerade nicht, weil sie genau dafuer dasteht.
pub fn nachbarpfad(ziel: &Path) -> io::Result<PathBuf> {
    mit_endung(ziel, NACHBARENDUNG)
}

/// Der Pfad, unter dem der Inhalt einer beschaedigten Datei liegen bleibt.
///
/// Der Name ist fest abgeleitet und traegt **keine Laufnummer**, und der Grund
/// ist der umgekehrte zu dem bei [`nachbarpfad`]: diese Datei wird gelesen, und
/// was sie wert macht, ist die **erste** zur Seite gelegte Fassung, nicht die
/// letzte. Eine Laufnummer legte eine wachsende Reihe in einem Ordner an, den
/// KRK selbst verwaltet und niemand aufraeumt; ein Ueberschreiben verschoebe
/// den Datenverlust um einen Start. So entschieden am 260812-1105
/// (`decisions/260812-1000_*_wie-heisst-die-zur-seite-gelegte-ablagedatei-und-was-geschieht-beim-zweiten-mal.md`,
/// Moeglichkeit 1). Wer hier hinschreibt, fragt deshalb vorher, ob schon etwas
/// dasteht.
///
/// Die Endung wird **angehaengt** und ersetzt nichts: aus `bookmarks.toml` wird
/// `bookmarks.toml.beschaedigt`. Ein vorangestelltes Praefix waere gefaehrlich,
/// und ein Ersetzen der Endung ergaebe `bookmarks.beschaedigt`, was den
/// urspruenglichen Namen nicht mehr nennt. [`super::Ablageort::datei`] fragt
/// nach [`super::Datei`] und liest damit keinen der abgeleiteten Namen als
/// Ablagedatei.
pub fn beiseitepfad(ziel: &Path) -> io::Result<PathBuf> {
    mit_endung(ziel, BESCHAEDIGTENDUNG)
}

/// Wie lange eine Nachbardatei mit eigenem Namen unberuehrt liegt, bevor sie als
/// liegengeblieben gilt.
///
/// Gesetzt und nicht gemessen: weit laenger, als ein Schreiben dauert. Irrt die
/// Grenze trotzdem, etwa an einer Freigabe, die eine Stunde haengt, scheitert
/// das Umbenennen jenes Vorgangs, und das Ziel bleibt, wie es ist.
pub const LIEGEZEIT: Duration = Duration::from_secs(60 * 60);

/// Wie viele Namen [`vorbereiten_je_vorgang`] versucht. Schon der zweite ist nur
/// noetig, wenn zwei Zufallszahlen von 64 Bit gleich sind; die Grenze steht, damit
/// ein Dateisystem, das jeden Namen fuer vergeben erklaert, nicht ewig haelt.
const NAMENSVERSUCHE: usize = 8;

/// Die Stellen der Kennung eines Vorgangs im Namen seiner Nachbardatei.
const KENNUNGSLAENGE: usize = 16;

/// Ab wie vielen Zeichen ein Zielname im eigenen Nachbarnamen gekuerzt wird.
/// Weit unter der Grenze jedes Dateisystems und weit ueber [`KENNUNGSLAENGE`].
const UNGEKUERZT: usize = 100;

/// Der Anfang eines eigenen Nachbarnamens: der Name des Ziels, ein langer um die
/// Zeichen gekuerzt, die die Kennung mit ihrem Punkt braucht.
///
/// Damit ist der eigene Name nie laenger als der feste, gleich ob ein
/// Dateisystem Zeichen oder Bytes zaehlt. Sonst liesse sich eine Datei nicht
/// mehr sichern, deren Name nahe an der Grenze liegt.
fn stamm(zielname: &OsStr) -> &OsStr {
    let Some(text) = zielname.to_str() else {
        return zielname;
    };
    if text.chars().count() <= UNGEKUERZT {
        return zielname;
    }
    let ende = text
        .char_indices()
        .nth_back(KENNUNGSLAENGE)
        .map_or(text.len(), |(stelle, _)| stelle);
    OsStr::new(&text[..ende])
}

/// Ein Nachbarname, den kein anderer Vorgang traegt: `<ziel>.<16 hex>.neu`, bei
/// einem langen Namen mit seinem [`stamm`].
///
/// Der Zufall kommt aus dem Anfangswert, den die Standardbibliothek fuer ihre
/// Hashtabellen vom System holt, die Prozessnummer geht mit ein. Verlangt ist
/// allein Verschiedenheit und kein Geheimnis; dass der Name wirklich frei ist,
/// entscheidet `O_EXCL` beim Anlegen.
fn nachbarpfad_je_vorgang(ziel: &Path) -> io::Result<PathBuf> {
    let mut zahl = RandomState::new().build_hasher();
    zahl.write_u32(std::process::id());
    let kennung = zahl.finish();
    let gekuerzt = ziel.file_name().map_or_else(
        || ziel.to_path_buf(),
        |name| ziel.with_file_name(stamm(name)),
    );
    mit_endung(&gekuerzt, &format!("{kennung:016x}.{NACHBARENDUNG}"))
}

/// Welche Namen neben einem Ziel als Rest gelten, siehe den Modulkopf.
#[derive(Clone, Copy)]
enum Reste {
    /// Allein `<ziel>.<16 hex>.neu`.
    Eigene,
    /// Daneben der feste Name `<ziel>.neu` aus frueheren Fassungen.
    EigeneUndFester,
}

/// Ob `name` der einer Nachbardatei von `zielname` ist.
fn ist_nachbarname(name: &OsStr, zielname: &OsStr, reste: Reste) -> bool {
    let mitte_nach = |anfang: &OsStr| {
        name.as_encoded_bytes()
            .strip_prefix(anfang.as_encoded_bytes())
            .and_then(|rest| rest.strip_suffix(NACHBARENDUNG.as_bytes()))
    };
    let fester = match reste {
        Reste::Eigene => false,
        Reste::EigeneUndFester => mitte_nach(zielname) == Some(b"."),
    };
    let eigener = match mitte_nach(stamm(zielname)) {
        Some([b'.', kennung @ .., b'.']) => {
            kennung.len() == KENNUNGSLAENGE
                && kennung
                    .iter()
                    .all(|zeichen| matches!(zeichen, b'0'..=b'9' | b'a'..=b'f'))
        }
        _ => false,
    };
    fester || eigener
}

/// Entfernt die Nachbardateien eines Ziels, die ein Absturz hinterlassen hat:
/// jede, die laenger als [`LIEGEZEIT`] niemand beschrieben hat.
///
/// **An der Zeit erkannt**, denn eine Nachbardatei sagt nicht, ob ihr Schreiber
/// noch lebt, und auf einer Freigabe kann er auf einem anderen Rechner sein.
/// Jeder Fehler faellt weg: ein liegender Rest kostet Platz, das Ziel steht schon
/// fertig da.
fn liegengebliebene_abraeumen(ziel: &Path, reste: Reste) {
    let (Some(ordner), Some(zielname)) = (ziel.parent(), ziel.file_name()) else {
        return;
    };
    let ordner = if ordner.as_os_str().is_empty() {
        Path::new(".")
    } else {
        ordner
    };
    let Ok(eintraege) = fs::read_dir(ordner) else {
        return;
    };
    for eintrag in eintraege.flatten() {
        if !ist_nachbarname(&eintrag.file_name(), zielname, reste) {
            continue;
        }
        // `DirEntry::metadata` folgt keiner Verknuepfung.
        let liegt = eintrag.metadata().is_ok_and(|angaben| {
            angaben.is_file()
                && angaben
                    .modified()
                    .ok()
                    .and_then(|zeit| zeit.elapsed().ok())
                    .is_some_and(|alter| alter > LIEGEZEIT)
        });
        if liegt {
            let _ = fs::remove_file(eintrag.path());
        }
    }
}

/// Neben welchen Zielen dieser Prozess wann zuletzt nach Resten gesehen hat.
static NACHGESEHEN: Mutex<Option<HashMap<PathBuf, Instant>>> = Mutex::new(None);

/// Ob neben `ziel` wieder nach Resten zu sehen ist, und merkt es vor.
///
/// Ein Rest ist erst nach [`LIEGEZEIT`] einer; oefter nachzusehen faende allein,
/// was seit dem letzten Mal alt geworden ist. Nach [`LIEGEZEIT`] faellt ein
/// Eintrag wieder heraus, und der Bestand waechst nicht ueber die Dateien einer
/// Stunde hinaus. Ein Rest, der beim ersten Nachsehen noch zu jung war, kommt so
/// auch in einem lange laufenden Prozess weg.
fn nachsehen_faellig(stand: &mut HashMap<PathBuf, Instant>, ziel: &Path, jetzt: Instant) -> bool {
    stand.retain(|_, zuletzt| jetzt.saturating_duration_since(*zuletzt) <= LIEGEZEIT);
    if stand.contains_key(ziel) {
        return false;
    }
    stand.insert(ziel.to_path_buf(), jetzt);
    true
}

/// [`liegengebliebene_abraeumen`] auf einem eigenen Faden, wenn es faellig ist,
/// allein fuer die eigenen Namen.
///
/// Niemand wartet auf den Faden. Endet der Prozess vorher oder laesst er sich
/// nicht starten, bleibt der Rest bis zu einem spaeteren Schreiben liegen.
fn nebenher_abraeumen(ziel: &Path) {
    let faellig = nachsehen_faellig(
        NACHGESEHEN
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get_or_insert_default(),
        ziel,
        Instant::now(),
    );
    if !faellig {
        return;
    }
    let ziel = ziel.to_path_buf();
    let _ = thread::Builder::new()
        .name("krk-abraeumen".to_owned())
        .spawn(move || liegengebliebene_abraeumen(&ziel, Reste::Eigene));
}

/// Haengt eine Endung an den Dateinamen eines Ziels.
///
/// Die eine Ableitung fuer alle Nachbarnamen. Zwei Kopien derselben vier
/// Zeilen waeren zwei Stellen, an denen der Umgang mit einem Pfad ohne
/// Dateinamen auseinanderlaufen koennte.
fn mit_endung(ziel: &Path, endung: &str) -> io::Result<PathBuf> {
    let Some(name) = ziel.file_name() else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            satz(Text::AtomarOhneDateinamen, &[("pfad", &ziel.display())]),
        ));
    };
    let mut nachbarname = name.to_os_string();
    nachbarname.push(".");
    nachbarname.push(endung);
    Ok(ziel.with_file_name(nachbarname))
}

/// Eine geschriebene, aber noch nicht umbenannte Nachbardatei.
///
/// Solange sie besteht, ist das Ziel unberuehrt. Wird sie fallengelassen,
/// statt umbenannt zu werden, raeumt sie sich ab. Ein Absturz fuehrt kein
/// `Drop` aus; dann bleibt die Nachbardatei liegen, und genau deshalb muss ihr
/// Name harmlos sein, siehe [`nachbarpfad`].
#[must_use = "ohne umbenennen() bleibt das Ziel unveraendert"]
#[derive(Debug)]
pub struct Nachbardatei {
    ziel: PathBuf,
    nachbar: PathBuf,
    abraeumen: bool,
}

impl Nachbardatei {
    /// Die Nachbardatei selbst.
    pub fn nachbarpfad(&self) -> &Path {
        &self.nachbar
    }

    /// Der zweite Schritt: das unteilbare Umbenennen auf das Ziel.
    ///
    /// Scheitert es, bleibt das Ziel unveraendert und die Nachbardatei wird
    /// abgeraeumt.
    pub fn umbenennen(mut self) -> io::Result<()> {
        fs::rename(&self.nachbar, &self.ziel)?;
        self.abraeumen = false;
        Ok(())
    }
}

impl Drop for Nachbardatei {
    fn drop(&mut self) {
        if self.abraeumen {
            let _ = fs::remove_file(&self.nachbar);
        }
    }
}

/// Die neun Rechtebits eines offenen Deskriptors.
fn rechte_am_deskriptor(datei: &fs::File) -> io::Result<u32> {
    use std::os::unix::fs::PermissionsExt;
    Ok(datei.metadata()?.permissions().mode() & RECHTEMASKE)
}

/// Setzt die Rechte eines bestehenden Ziels auf die Nachbardatei.
///
/// Gefragt wird ueber `metadata` und nicht ueber `symlink_metadata`, also nach
/// dem, worauf eine Verknuepfung zeigt. Dieselbe Wahl wie in
/// `text::datei::oeffnen`, und sie muss dieselbe sein: sonst laese der Editor
/// die eine Datei und erbte die Rechte der anderen.
///
/// **Gibt es das Ziel noch nicht, bleibt es bei den Vorgaberechten des
/// Prozesses**, also bei `0666 & ~umask` aus [`fs::File::create`]. Eine neu
/// angelegte Datei hat nichts zu erben, und eine Zahl an dieser Stelle waere
/// eine Vorgabe, die diese Datei sich selbst ausdaechte, statt die des Nutzers
/// zu nehmen.
///
/// # Ein Fehlschlag haelt das Schreiben an
///
/// Und zwar auch dann, wenn `set_permissions` selbst `Ok` meldet: gefragt wird
/// danach ein zweites Mal am Deskriptor, und stimmt der Modus dann nicht,
/// scheitert der ganze Vorgang. Ein Dateisystem, das `chmod` still
/// wegwirft, wuerde sonst genau den Defekt zurueckbringen, der hier behoben
/// ist — und dieses Projekt hat am 260904 einen stillen Fehlschlag beim
/// Sichern behoben und baut keinen zweiten ein.
///
/// **Der Preis ist benannt und bewusst getragen:** auf einem Dateisystem ohne
/// Rechteverwaltung scheitert das Sichern, statt die Datei mit fremden Rechten
/// hinzulegen. Der Nutzer verliert dabei nichts — die alte Datei steht
/// unveraendert, sein Stand steht im Editor —, er bekommt eine Meldung. Und
/// der Fall bleibt eng: gefragt wird nur, wenn der Modus wirklich abweicht.
/// Ein Dateisystem, das ohnehin fuer jede Datei denselben Modus meldet, kommt
/// hier nie vorbei.
fn rechte_uebernehmen(ziel: &Path, nachbar: &fs::File) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let soll = match fs::metadata(ziel) {
        Ok(angaben) => angaben.permissions().mode() & RECHTEMASKE,
        Err(fehler) if fehler.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(fehler) => return Err(fehler),
    };
    if rechte_am_deskriptor(nachbar)? == soll {
        return Ok(());
    }
    nachbar.set_permissions(fs::Permissions::from_mode(soll))?;
    let gesetzt = rechte_am_deskriptor(nachbar)?;
    if gesetzt != soll {
        return Err(io::Error::other(satz(
            Text::AtomarRechteNichtUebertragen,
            &[
                ("soll", &format_args!("{soll:o}")),
                ("pfad", &ziel.display()),
                ("gesetzt", &format_args!("{gesetzt:o}")),
            ],
        )));
    }
    Ok(())
}

/// Der erste Schritt: den Inhalt vollstaendig in die Nachbardatei schreiben.
///
/// Nach der Rueckkehr stehen die Daten auf der Platte, das Ziel ist noch alt.
/// [`crate::verzeichnis::sys::auf_die_platte_bringen`] sorgt dafuer, dass das
/// Umbenennen nicht einen Namen auf einen noch nicht geschriebenen Inhalt
/// setzt, so weit das Dateisystem es zulaesst.
///
/// **`File::sync_all` steht hier nicht mehr, und das ist der Defekt vom
/// 261004.** Es ruft auf macOS allein `F_FULLFSYNC` und liess jedes Sichern
/// auf einem Dateisystem scheitern, das diesen Befehl nicht kennt, etwa einem
/// Cryptomator-Tresor, mit „Inappropriate ioctl for device“. Die Stufen und
/// welcher Fehler trotzdem anhaelt, stehen bei der gerufenen Funktion.
///
/// Die Quelle wird bis zu ihrem Ende gelesen, und eine eigene Obergrenze setzt
/// diese Funktion nicht; wer eine braucht, reicht einen begrenzten Leser
/// herein. Warum ein Leser und keine Zeichenkette, steht im Modulkopf.
///
/// # Drei Schritte in dieser Reihenfolge, und jeder aus einem Grund
///
/// 1. **Eine liegengebliebene Nachbardatei kommt weg**, statt ueberschrieben zu
///    werden. `fs::File::create` oeffnet zum Schreiben und scheitert an einer
///    Datei ohne Schreibrecht mit `EACCES`; ein Rest, den ein Absturz nach der
///    Rechteuebernahme eines `444`-Ziels hinterlaesst, sperrte sonst jedes
///    weitere Sichern dieser Datei, bis der Nutzer ihn von Hand entfernt. Der
///    Rueckgabewert faellt weg, weil der haeufigste Fall "es lag nichts da"
///    ist; scheitert das Abraeumen aus einem anderen Grund, meldet das
///    `create` in der Zeile darunter.
/// 2. **Die Rechte des Ziels gehen auf die Nachbardatei**, siehe
///    [`rechte_uebernehmen`].
/// 3. **Dann erst flieszt der Inhalt.** Die Rechtepruefung eines offenen
///    Deskriptors steht beim Oeffnen; ein `chmod` auf `400` dazwischen nimmt
///    dem schon offenen `datei` das Schreiben nicht.
pub fn vorbereiten(ziel: &Path, quelle: &mut impl Read) -> io::Result<Nachbardatei> {
    let nachbar = nachbarpfad(ziel)?;
    let _ = fs::remove_file(&nachbar);
    let datei = fs::File::create(&nachbar)?;
    fuellen(ziel, nachbar, datei, quelle)
}

/// Die Schritte 2 und 3 aus [`vorbereiten`], an einer eben angelegten
/// Nachbardatei.
fn fuellen(
    ziel: &Path,
    nachbar: PathBuf,
    mut datei: fs::File,
    quelle: &mut impl Read,
) -> io::Result<Nachbardatei> {
    // Ab hier haelt der Wert die Nachbardatei, und sein `Drop` raeumt sie ab.
    // Er steht vor den drei Schritten und nicht hinter ihnen, damit ein
    // Fehlschlag in ihnen keinen Rest hinterlaesst; `datei` bleibt dabei offen,
    // was auf einer bereits entfernten Datei nichts ausmacht.
    let angelegt = Nachbardatei {
        ziel: ziel.to_path_buf(),
        nachbar,
        abraeumen: true,
    };
    rechte_uebernehmen(ziel, &datei)?;
    io::copy(quelle, &mut datei)?;
    crate::verzeichnis::sys::auf_die_platte_bringen(&datei)?;
    drop(datei);
    Ok(angelegt)
}

/// Schreibt den Inhalt atomar auf das Ziel.
pub fn schreiben(ziel: &Path, quelle: &mut impl Read) -> io::Result<()> {
    vorbereiten(ziel, quelle)?.umbenennen()
}

/// [`vorbereiten`] fuer ein Ziel, an dem mehrere zugleich schreiben koennen:
/// die Nachbardatei traegt einen eigenen Namen und wird **exklusiv** angelegt.
///
/// Damit entfernt und beschreibt niemand die Datei eines anderen Vorgangs, und
/// [`Nachbardatei::umbenennen`] bringt allein die eigene, ganz geschriebene an
/// das Ziel. Schreiben zwei, gilt der letzte, und jeder Stand dazwischen ist
/// einer der beiden, ganz. Warum der feste Name das nicht leistet, sagt der
/// Modulkopf.
///
/// **Entfernt wird hier nichts**: eine Datei, die ein Absturz hinterlassen hat,
/// steht unter ihrem eigenen Namen nicht im Weg. Abgeraeumt wird sie in
/// [`schreiben_je_vorgang`] und [`schreiben_in_fremdem_ordner`].
pub fn vorbereiten_je_vorgang(ziel: &Path, quelle: &mut impl Read) -> io::Result<Nachbardatei> {
    let mut versuch = 1;
    loop {
        let nachbar = nachbarpfad_je_vorgang(ziel)?;
        match fs::File::create_new(&nachbar) {
            Ok(datei) => return fuellen(ziel, nachbar, datei, quelle),
            Err(fehler)
                if fehler.kind() == io::ErrorKind::AlreadyExists && versuch < NAMENSVERSUCHE =>
            {
                versuch += 1;
            }
            Err(fehler) => return Err(fehler),
        }
    }
}

/// [`schreiben`] fuer ein Ziel, an dem mehrere zugleich schreiben koennen, siehe
/// [`vorbereiten_je_vorgang`].
///
/// Danach raeumt es ab, was ein Absturz neben dem Ziel hinterlassen hat, sobald
/// es aelter als [`LIEGEZEIT`] ist. Danach und nicht davor, weil der Rufer
/// womoeglich eben geprueft hat, dass das Ziel noch das gelesene ist.
///
/// **Der Weg fuer `secrets.txt`**: abgeraeumt wird vor der Rueckkehr und auch
/// unter dem frueheren festen Namen. Fuer jede andere Datei steht
/// [`schreiben_in_fremdem_ordner`]; den Unterschied sagt der Modulkopf.
pub fn schreiben_je_vorgang(ziel: &Path, quelle: &mut impl Read) -> io::Result<()> {
    vorbereiten_je_vorgang(ziel, quelle)?.umbenennen()?;
    liegengebliebene_abraeumen(ziel, Reste::EigeneUndFester);
    Ok(())
}

/// [`schreiben_je_vorgang`] fuer eine beliebige Datei des Nutzers in einem
/// beliebigen Ordner.
///
/// Geschrieben wird genauso. Das Abraeumen haelt den Rufer nicht auf
/// ([`nebenher_abraeumen`]) und laesst `<ziel>.neu` stehen; beide Gruende nennt
/// der Modulkopf.
pub fn schreiben_in_fremdem_ordner(ziel: &Path, quelle: &mut impl Read) -> io::Result<()> {
    vorbereiten_je_vorgang(ziel, quelle)?.umbenennen()?;
    nebenher_abraeumen(ziel);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nachgesehen wird je Ziel hoechstens einmal in [`LIEGEZEIT`], und danach
    /// wieder.
    #[test]
    fn nachgesehen_wird_je_ziel_einmal_in_der_liegezeit() {
        let mut stand = HashMap::new();
        let beginn = Instant::now();
        let (a, b) = (Path::new("/x/a.txt"), Path::new("/x/b.txt"));
        assert!(nachsehen_faellig(&mut stand, a, beginn));
        assert!(!nachsehen_faellig(&mut stand, a, beginn));
        assert!(nachsehen_faellig(&mut stand, b, beginn + LIEGEZEIT));
        assert!(!nachsehen_faellig(&mut stand, a, beginn + LIEGEZEIT));
        let spaeter = beginn + LIEGEZEIT + Duration::from_secs(1);
        assert!(nachsehen_faellig(&mut stand, a, spaeter));
        assert!(!nachsehen_faellig(&mut stand, b, spaeter));
        // Beide Vormerkungen sind abgelaufen, also bleibt allein die neue.
        assert!(nachsehen_faellig(&mut stand, a, spaeter + 2 * LIEGEZEIT));
        assert_eq!(stand.len(), 1);
    }
}
