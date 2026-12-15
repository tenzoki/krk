//! Was „PIN ändern“ nach der gehaltenen Datei tut: jede andere bekannte
//! `secrets.txt` unter den neuen Schluessel bringen (Schritt 9 des Plans
//! `261215-1945-plan-jede-secrets-txt-hinter-einer-gemeinsamen-pin.md`).
//!
//! Wenn dieses Modul beginnt, steht das neue Pruefstueck im Register und die
//! gehaltene Datei liegt schon darunter. **Die neue PIN gilt also**, und jede
//! Datei, die hier nicht mitkommt, fragt beim naechsten Oeffnen nach der
//! frueheren (`crate::geheimnisgang`). Ein Abbruch an jeder Stelle hinterlaesst
//! damit Dateien, die genau mit der alten oder genau mit der neuen PIN
//! oeffnen: `tresorweg::umstellung_fahren` ersetzt jede fuer sich und atomar.
//!
//! ```text
//!  Pinumstellung::neu(Orte des Registers, Notizordner)
//!     └─ je Laufwerk ein Faden: gruppe_fahren ──> entschieden(…) je Datei
//!                                             ──> gruppe_geendet(…) ──> Bericht?
//!     └─ nach WARTEFRIST: frist_um() ──> Bericht?
//! ```
//!
//! # Welche Dateien es sind
//!
//! Alle Orte des Registers, gleich wie die Datei heisst: eine Verknuepfung
//! namens `secrets.txt` steht dort mit ihrem Ziel. **Dazu immer die Datei des
//! Notizordners**, auch wenn das Register sie nicht nennt. Sie fuehrt: bliebe
//! sie ungefragt unter der alten PIN, machte das naechste Oeffnen mit der alten
//! diese wieder zur gemeinsamen. Laesst gerade sie sich nicht umstellen, nennt
//! der Bericht sie mit einem eigenen Satz.
//!
//! **Gibt es den Notizordner gar nicht, ist nichts umzustellen**: der Ordner
//! darueber steht, und das Register nennt die Datei nicht. Nennt es sie, hat KRK
//! sie schon offen gehabt, und sie steht im Bericht; ebenso, wenn der Ordner auf
//! einem fehlenden Laufwerk liegt ([`tresorweg::ist_nicht_angelegt`]).
//!
//! # Ein Faden je Laufwerk
//!
//! Eine haengende Freigabe haelt allein die Dateien ihrer eigenen Gruppe auf
//! (`leistenmodell::plattengruppe`), und der Bericht ueber die uebrigen kommt
//! spaetestens nach [`WARTEFRIST`]. **Kein Ort liegt in zwei Gruppen**, damit
//! keine Datei zweimal gelesen und gezaehlt wird. Die Orte des Registers sind
//! aufgeloest, die Datei des Notizordners ist es womoeglich nicht, und deshalb
//! loest [`gruppe_fahren`] sie auf dem Faden auf und ueberlaesst sie der Gruppe,
//! die sie unter ihrem aufgeloesten Pfad fuehrt.
//!
//! **Verglichen werden Pfade, und darauf ruht keine Sicherheit**: dieselbe Datei
//! ueber zwei Einhaengepunkte sieht die Einteilung nicht, und zwei Faeden koennen
//! sie zugleich umstellen. Beide schreiben dann denselben Inhalt unter denselben
//! Schluessel, jeder in seine eigene Nachbardatei
//! ([`tresorweg::Chiffrat::schreiben`]), und der Bericht zaehlt sie womoeglich
//! zweimal.
//!
//! # Was dieses Modul nicht tut
//!
//! Es kennt kein AppKit, startet keinen Faden und schreibt kein Register. Das
//! tut der Anwendungsdelegierte; hier stehen Einteilung, Stand und Wortlaut.

use std::path::{Path, PathBuf};
use std::time::Duration;

use krk_core::heimordner::tresor::{Pin, Schluessel};
use krk_core::heimordner::{Heimordner, Sonderdatei};
use krk_core::sprache::{Text, Zahlwort, anzahl, satz, text};

use crate::kommandos::operationen::gekuerzte_liste;
use crate::leistenmodell::plattengruppe;
use crate::tresorweg::{self, Umstellerfolg, Umstellergebnis, Umstellhindernis};

/// Wie lange der Bericht auf das letzte Laufwerk wartet, bevor er kommt und
/// sagt, worauf noch gewartet wird.
///
/// Gesetzt und nicht gemessen: lang genug fuer mehrere Dateien mit eigenem Salz
/// (je eine Ableitung, rund eine halbe Sekunde), kurz genug, dass eine
/// Freigabe ohne Antwort nicht fuer ein Schweigen von KRK gehalten wird.
pub const WARTEFRIST: Duration = Duration::from_secs(5);

/// Die Schluessel einer Aenderung der PIN.
///
/// **Er reist zu den Faeden und faellt mit dem letzten.** Die Schluessel tilgen
/// sich in ihrem eigenen `Drop`, die PIN tilgt dieser hier.
#[derive(Debug, PartialEq, Eq)]
pub struct Pinschluessel {
    /// Der bisherige gemeinsame Schluessel.
    pub bisheriger: Schluessel,
    /// Die bisherige PIN, fuer eine Datei mit anderem Salz.
    pub bisherige_pin: Pin,
    /// Der Schluessel der neuen PIN.
    pub neuer: Schluessel,
}

impl Drop for Pinschluessel {
    fn drop(&mut self) {
        self.bisherige_pin.tilgen();
    }
}

/// Eine Datei, die nicht unter der neuen PIN liegt, samt der Zeile dazu.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Rest {
    zeile: String,
    ist_notizdatei: bool,
    /// Sie liegt im Klartext da. Nach einer PIN fragt KRK bei ihr dann nicht,
    /// sondern ob es sie verschluesseln darf.
    unverschluesselt: bool,
}

/// Was ueber eine Umstellung zu sagen ist.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use = "der Bericht ist die einzige Auskunft darueber, welche Datei die neue PIN nicht hat"]
pub struct Bericht {
    /// Wie viele Dateien unter der neuen PIN liegen, die gehaltene mitgezaehlt.
    umgestellt: u64,
    /// Die Dateien, die es nicht tun und noch in keinem Bericht standen.
    uebrig: Vec<Rest>,
    /// Je haengendem Laufwerk die Datei, auf die gewartet wird.
    wartet_auf: Vec<PathBuf>,
}

impl Bericht {
    /// Der Satz fuer die Statuszeile.
    #[must_use]
    pub fn satz(&self) -> String {
        let umgestellt = anzahl(Zahlwort::PinDateienUmgestellt, self.umgestellt, &[]);
        if self.wartet_auf.is_empty() {
            return umgestellt;
        }
        let pfade: Vec<String> = self
            .wartet_auf
            .iter()
            .map(|pfad| pfad.display().to_string())
            .collect();
        satz(
            Text::PinUmstellungWartet,
            &[("umgestellt", &umgestellt), ("pfade", &pfade.join(", "))],
        )
    }

    /// Kopfzeile und Text des Hinweisblattes; `None`, wenn nichts uebrig ist.
    ///
    /// Eine lange Liste ist gekuerzt wie jede andere, damit das Blatt auf den
    /// Schirm passt; verloren ist damit nichts, denn jede Datei meldet sich bei
    /// ihrem naechsten Oeffnen selbst. **Die Datei des Notizordners steht
    /// vorn**, weil von ihr abhaengt, welche PIN danach gilt.
    ///
    /// **Eine Frage nach der PIN kuendigt der Text allein fuer verschluesselte
    /// Dateien an**, und der Satz zur Datei des Notizordners ebenso.
    #[must_use]
    pub fn blatt(&self) -> Option<(String, String)> {
        if self.uebrig.is_empty() {
            return None;
        }
        let frage = anzahl(
            Zahlwort::PinDateienNichtUmgestellt,
            self.uebrig.len() as u64,
            &[],
        );
        let (notiz, andere): (Vec<&Rest>, Vec<&Rest>) =
            self.uebrig.iter().partition(|rest| rest.ist_notizdatei);
        let zeilen = notiz
            .iter()
            .chain(&andere)
            .map(|rest| rest.zeile.clone())
            .collect();
        let mut erlaeuterung = satz(
            Text::PinNichtUmgestelltErlaeuterung,
            &[("liste", &gekuerzte_liste(zeilen))],
        );
        if self.uebrig.iter().any(|rest| !rest.unverschluesselt) {
            erlaeuterung.push(' ');
            erlaeuterung.push_str(text(Text::PinNichtUmgestelltNaechstesOeffnen));
        }
        if notiz.iter().any(|rest| !rest.unverschluesselt) {
            erlaeuterung.push_str("\n\n");
            erlaeuterung.push_str(text(Text::PinNotizdateiNichtUmgestellt));
        }
        Some((frage, erlaeuterung))
    }
}

/// Die Dateien eines Laufwerks, in der Reihenfolge, in der ihr Faden sie faehrt.
#[derive(Debug)]
struct Gruppe {
    orte: Vec<PathBuf>,
    /// Was davon noch nicht entschieden ist; die erste ist die, auf die
    /// gewartet wird.
    offen: Vec<PathBuf>,
    /// Orte ohne Datei, obwohl ihr Ordner steht; sie fallen aus dem Register.
    fehlende: Vec<PathBuf>,
    laeuft: bool,
}

/// Was beim Ende eines Laufwerks zu tun ist.
#[derive(Debug, PartialEq, Eq)]
pub struct Gruppenende {
    /// Orte, die aus dem Register fallen: dort gibt es die Datei nicht mehr,
    /// und ihr Ordner steht ([`Umstellhindernis::Fehlt`]). Kein anderer Grund
    /// traegt einen Ort aus.
    pub auszutragen: Vec<PathBuf>,
    /// Der Bericht, wenn er jetzt faellig ist.
    pub bericht: Option<Bericht>,
}

/// Der Stand einer Umstellung, solange sie laeuft; gehalten auf dem Hauptfaden.
#[derive(Debug)]
pub struct Pinumstellung {
    gruppen: Vec<Gruppe>,
    heim: Option<Heimordner>,
    notizdatei: Option<PathBuf>,
    umgestellt: u64,
    uebrig: Vec<Rest>,
    frist_um: bool,
}

impl Pinumstellung {
    /// Teilt die Orte auf die Laufwerke auf; rein am Pfadtext.
    #[must_use]
    pub fn neu(register: &[PathBuf], heim: Option<&Heimordner>) -> Self {
        let notizdatei = heim.map(|heim| {
            heim.geschrieben()
                .join(Sonderdatei::Geheimnisse.dateiname())
        });
        let mut gruppen: Vec<(PathBuf, Vec<PathBuf>)> = Vec::new();
        for ort in notizdatei.iter().chain(register) {
            let name = plattengruppe(ort);
            let stelle = gruppen
                .iter()
                .position(|(gruppe, _)| *gruppe == name)
                .unwrap_or_else(|| {
                    gruppen.push((name, Vec::new()));
                    gruppen.len() - 1
                });
            if !gruppen[stelle].1.contains(ort) {
                gruppen[stelle].1.push(ort.clone());
            }
        }
        Self {
            gruppen: gruppen
                .into_iter()
                .map(|(_, orte)| Gruppe {
                    offen: orte.clone(),
                    orte,
                    fehlende: Vec::new(),
                    laeuft: true,
                })
                .collect(),
            heim: heim.cloned(),
            notizdatei,
            // Die gehaltene Datei, mit der die Aenderung begann.
            umgestellt: 1,
            uebrig: Vec::new(),
            frist_um: false,
        }
    }

    /// Je Laufwerk, was sein Faden faehrt; die Stelle ist der Name der Gruppe
    /// in [`Self::entschieden`] und [`Self::gruppe_geendet`].
    pub fn gruppen(&self) -> impl Iterator<Item = (usize, &[PathBuf])> {
        self.gruppen
            .iter()
            .enumerate()
            .map(|(stelle, gruppe)| (stelle, gruppe.orte.as_slice()))
    }

    /// Die Datei des Notizordners in ihrer geschriebenen Form.
    #[must_use]
    pub fn notizdatei(&self) -> Option<&Path> {
        self.notizdatei.as_deref()
    }

    /// Die Datei, auf die gerade gewartet wird; `None`, wenn kein Faden mehr
    /// laeuft.
    #[must_use]
    pub fn wartet_auf(&self) -> Option<&Path> {
        self.laufende().next().and_then(|gruppe| {
            gruppe
                .offen
                .first()
                .or(gruppe.orte.last())
                .map(PathBuf::as_path)
        })
    }

    /// Ob noch ein Faden laeuft.
    #[must_use]
    pub fn laeuft(&self) -> bool {
        self.laufende().next().is_some()
    }

    fn laufende(&self) -> impl Iterator<Item = &Gruppe> {
        self.gruppen.iter().filter(|gruppe| gruppe.laeuft)
    }

    /// Ob eine Datei noch umzustellen ist und deshalb niemand sonst an sie darf;
    /// verglichen wird der Pfadtext.
    #[must_use]
    pub fn in_arbeit(&self, pfad: &Path) -> bool {
        self.laufende()
            .any(|gruppe| gruppe.offen.iter().any(|ort| ort == pfad))
    }

    /// Dasselbe fuer die Datei des Notizordners, gleich wie ihr Pfad
    /// geschrieben ist.
    #[must_use]
    pub fn notizdatei_in_arbeit(&self) -> bool {
        self.laufende()
            .any(|gruppe| gruppe.offen.iter().any(|ort| self.ist_notizdatei(ort)))
    }

    /// Ob der Pfadtext die Datei des Notizordners nennt, in seiner geschriebenen
    /// oder seiner aufgeloesten Form.
    fn ist_notizdatei(&self, pfad: &Path) -> bool {
        self.heim
            .as_ref()
            .and_then(|heim| heim.sonderdatei(pfad))
            .is_some_and(|sonderdatei| sonderdatei == Sonderdatei::Geheimnisse)
    }

    /// Nimmt das Ergebnis einer Datei entgegen.
    pub fn entschieden(&mut self, stelle: usize, pfad: &Path, ergebnis: Umstellergebnis) {
        let Some(gruppe) = self.gruppen.get_mut(stelle) else {
            return;
        };
        let Some(offen) = gruppe.offen.iter().position(|ort| ort == pfad) else {
            return;
        };
        gruppe.offen.remove(offen);
        let grund = match ergebnis {
            Ok(Umstellerfolg::Umgestellt) => {
                self.umgestellt += 1;
                return;
            }
            // Die gehaltene Datei unter ihrem Ort im Register, ein zweiter Pfad
            // zu einer schon umgestellten, eine leere oder eine, deren
            // Notizordner es nicht gibt.
            Ok(Umstellerfolg::SchonNeu) => return,
            Err(Umstellhindernis::Fehlt) => {
                gruppe.fehlende.push(pfad.to_path_buf());
                return;
            }
            Err(Umstellhindernis::OrdnerFehlt) => text(Text::PinUmstellungOrdnerFehlt).to_owned(),
            Err(Umstellhindernis::Unverschluesselt) => {
                let grund = text(Text::PinUmstellungUnverschluesselt);
                self.uebriglassen(pfad, mit_grund(pfad, grund), true);
                return;
            }
            Err(Umstellhindernis::Veraendert) => text(Text::PinUmstellungVeraendert).to_owned(),
            Err(Umstellhindernis::PasstNicht) => text(Text::PinUmstellungAnderePin).to_owned(),
            Err(Umstellhindernis::NichtGeschrieben(grund)) => {
                satz(Text::GeheimnisNichtVerschluesselt, &[("grund", &grund)])
            }
            // Die Abweisung nennt den Pfad selbst.
            Err(Umstellhindernis::NichtLesbar(abweisung)) => {
                self.uebriglassen(pfad, abweisung.meldung(), false);
                return;
            }
        };
        self.uebriglassen(pfad, mit_grund(pfad, &grund), false);
    }

    fn uebriglassen(&mut self, pfad: &Path, zeile: String, unverschluesselt: bool) {
        self.uebrig.push(Rest {
            zeile,
            ist_notizdatei: self.ist_notizdatei(pfad),
            unverschluesselt,
        });
    }

    /// Der Faden eines Laufwerks ist zu Ende; `abbruch` traegt den Grund, wenn
    /// er nicht zustande kam oder abbrach. Was er nicht mehr entschieden hat,
    /// steht dann mit diesem Grund im Bericht.
    pub fn gruppe_geendet(&mut self, stelle: usize, abbruch: Option<&str>) -> Gruppenende {
        let mut auszutragen = Vec::new();
        if let Some(gruppe) = self.gruppen.get_mut(stelle) {
            gruppe.laeuft = false;
            auszutragen = std::mem::take(&mut gruppe.fehlende);
            let offene = std::mem::take(&mut gruppe.offen);
            let grund = satz(
                Text::GeheimnisVorgangAbgebrochen,
                &[("grund", &abbruch.unwrap_or_default())],
            );
            for pfad in offene {
                self.uebriglassen(&pfad, mit_grund(&pfad, &grund), false);
            }
        }
        let faellig = self.frist_um || !self.laeuft();
        Gruppenende {
            auszutragen,
            bericht: faellig.then(|| self.berichten()),
        }
    }

    /// [`WARTEFRIST`] ist um: laeuft noch ein Faden, kommt der Bericht ueber die
    /// fertigen jetzt, und danach nach jedem weiteren Laufwerk.
    pub fn frist_um(&mut self) -> Option<Bericht> {
        if !self.laeuft() {
            return None;
        }
        self.frist_um = true;
        Some(self.berichten())
    }

    fn berichten(&mut self) -> Bericht {
        Bericht {
            umgestellt: self.umgestellt,
            uebrig: std::mem::take(&mut self.uebrig),
            wartet_auf: self
                .laufende()
                .filter_map(|gruppe| gruppe.offen.first().cloned())
                .collect(),
        }
    }
}

/// Die Zeile des Blattes: der Pfad und der Grund.
fn mit_grund(pfad: &Path, grund: &str) -> String {
    satz(
        Text::UebersprungenZeile,
        &[("name", &pfad.display()), ("grund", &grund)],
    )
}

/// Stellt die Dateien eines Laufwerks nacheinander um. **Laeuft auf einem
/// Arbeitsfaden**: loest auf, liest, leitet bei anderem Salz ab und schreibt.
///
/// `alle` sind die Orte des Registers, gleich welcher Gruppe. An ihnen haengt
/// beides, was der Modulkopf ueber die Datei des Notizordners sagt: ob sie schon
/// unter ihrem aufgeloesten Pfad dabei ist, und ob sie ohne ihren Ordner
/// ueberhaupt eine Meldung wert ist.
pub fn gruppe_fahren(
    orte: &[PathBuf],
    notizdatei: Option<&Path>,
    alle: &[PathBuf],
    schluessel: &Pinschluessel,
    mut melden: impl FnMut(&Path, Umstellergebnis),
) {
    let mut eigene = Vec::with_capacity(orte.len());
    for ort in orte {
        let steht_schon_da = notizdatei == Some(ort.as_path())
            && std::fs::canonicalize(ort)
                .is_ok_and(|aufgeloest| aufgeloest != *ort && alle.contains(&aufgeloest));
        if steht_schon_da {
            melden(ort, Ok(Umstellerfolg::SchonNeu));
        } else {
            eigene.push(ort.clone());
        }
    }
    tresorweg::umstellung_fahren(
        &eigene,
        &schluessel.bisheriger,
        &schluessel.bisherige_pin,
        &schluessel.neuer,
        |ort, ergebnis| {
            let nie_dagewesen = ergebnis == Err(Umstellhindernis::OrdnerFehlt)
                && notizdatei == Some(ort)
                && !steht_im_register(ort, alle)
                && ort.parent().is_some_and(tresorweg::ist_nicht_angelegt);
            melden(
                ort,
                if nie_dagewesen {
                    Ok(Umstellerfolg::SchonNeu)
                } else {
                    ergebnis
                },
            );
        },
    );
}

/// Ob das Register die Datei des Notizordners fuehrt, waehrend der Ordner fehlt.
///
/// Das Register traegt aufgeloeste Pfade, und der Ordner selbst laesst sich nicht
/// mehr aufloesen; der Ordner darueber steht noch und sagt, wie er dort hiesse.
fn steht_im_register(notizdatei: &Path, register: &[PathBuf]) -> bool {
    let aufgeloest = || {
        let ordner = notizdatei.parent()?;
        let darueber = std::fs::canonicalize(ordner.parent()?).ok()?;
        Some(
            darueber
                .join(ordner.file_name()?)
                .join(notizdatei.file_name()?),
        )
    };
    register.iter().any(|ort| ort == notizdatei)
        || aufgeloest().is_some_and(|aufgeloest| register.contains(&aufgeloest))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pruefordner::Pruefordner;
    use krk_core::heimordner::tresor::{self, Parameter, SALZLAENGE};

    fn pin(ziffern: &str) -> Pin {
        Pin::aus_eingabe(ziffern).expect("vier Ziffern")
    }

    /// Mit kleinen Parametern, damit eine Ableitung keine halbe Sekunde kostet.
    fn schluessel(ziffern: &str, salz: u8) -> Schluessel {
        let klein = Parameter::neu(64, 1, 1).expect("gueltige Parameter");
        tresor::schluessel_ableiten(&pin(ziffern), &[salz; SALZLAENGE], klein).expect("Ableitung")
    }

    fn wechsel() -> Pinschluessel {
        Pinschluessel {
            bisheriger: schluessel("1111", 1),
            bisherige_pin: pin("1111"),
            neuer: schluessel("0417", 2),
        }
    }

    fn ablegen(pfad: &Path, schluessel: &Schluessel) {
        std::fs::create_dir_all(pfad.parent().expect("Ordner")).expect("Ordner");
        let bytes = tresor::verschliessen(b"## A\nx\n", schluessel).expect("verschliessen");
        std::fs::write(pfad, bytes).expect("schreiben");
    }

    fn oeffnet(pfad: &Path, schluessel: &Schluessel) -> bool {
        tresor::oeffnen_mit(&std::fs::read(pfad).expect("lesen"), schluessel).is_ok()
    }

    /// Faehrt eine Gruppe ohne Faden und gibt ihr Ende zurueck.
    fn fahren(umstellung: &mut Pinumstellung, alle: &[PathBuf], stelle: usize) -> Gruppenende {
        let orte = umstellung
            .gruppen()
            .nth(stelle)
            .map(|(_, orte)| orte.to_vec())
            .expect("die Gruppe");
        let notizdatei = umstellung.notizdatei().map(Path::to_path_buf);
        gruppe_fahren(
            &orte,
            notizdatei.as_deref(),
            alle,
            &wechsel(),
            |pfad, ergebnis| umstellung.entschieden(stelle, pfad, ergebnis),
        );
        umstellung.gruppe_geendet(stelle, None)
    }

    /// Die Datei des Notizordners kommt mit, obwohl das Register sie nicht
    /// nennt, ebenso ein Ort mit anderem Dateinamen; die gehaltene Datei zaehlt
    /// der Bericht einmal und stellt sie nicht ein zweites Mal um.
    #[test]
    fn jede_bekannte_datei_kommt_unter_die_neue_pin() {
        let ordner = Pruefordner::neu("pinumstellung-alle");
        let wurzel = std::fs::canonicalize(ordner.pfad()).expect("aufgeloest");
        let neu = schluessel("0417", 2);
        let heim = Heimordner::ohne_aufloesung(wurzel.join("notizen"), None);
        let notiz = wurzel.join("notizen/secrets.txt");
        let gehalten = wurzel.join("gehalten/secrets.txt");
        let anders = wurzel.join("ziel/tresor.bin");
        ablegen(&notiz, &schluessel("1111", 1));
        ablegen(&anders, &schluessel("1111", 9));
        ablegen(&gehalten, &neu);
        let bytes = std::fs::read(&gehalten).expect("lesen");
        let orte = [gehalten.clone(), anders.clone()];

        let mut umstellung = Pinumstellung::neu(&orte, Some(&heim));
        assert!(umstellung.notizdatei_in_arbeit() && umstellung.in_arbeit(&anders));
        assert_eq!(umstellung.wartet_auf(), Some(notiz.as_path()));
        let ende = fahren(&mut umstellung, &orte, 0);
        assert!(!umstellung.laeuft() && !umstellung.in_arbeit(&anders));
        assert!(ende.auszutragen.is_empty());
        let bericht = ende.bericht.expect("alles ist entschieden");
        assert_eq!(
            bericht.satz(),
            "die neue PIN gilt, und 3 Geheimnisdateien liegen darunter"
        );
        assert_eq!(bericht.blatt(), None);
        assert!(oeffnet(&notiz, &neu) && oeffnet(&anders, &neu));
        assert_eq!(std::fs::read(&gehalten).expect("lesen"), bytes);
    }

    /// Ausgetragen wird allein ein Ort ohne Datei in einem stehenden Ordner;
    /// jeder andere Grund laesst ihn stehen und steht im Blatt.
    #[test]
    fn ausgetragen_wird_allein_was_bei_stehendem_ordner_fehlt() {
        let ordner = Pruefordner::neu("pinumstellung-austragen");
        let wurzel = std::fs::canonicalize(ordner.pfad()).expect("aufgeloest");
        let fehlt = wurzel.join("secrets.txt");
        let ordner_fehlt = wurzel.join("fort/secrets.txt");
        let fremd = wurzel.join("fremd/secrets.txt");
        ablegen(&fremd, &schluessel("9999", 3));
        let orte = [fehlt.clone(), ordner_fehlt.clone(), fremd.clone()];
        let mut umstellung = Pinumstellung::neu(&orte, None);
        let ende = fahren(&mut umstellung, &orte, 0);
        assert_eq!(ende.auszutragen, [fehlt]);
        let bericht = ende.bericht.expect("alles ist entschieden");
        assert_eq!(
            bericht.satz(),
            "die neue PIN gilt, und eine secrets.txt liegt darunter"
        );
        let (frage, text) = bericht.blatt().expect("zwei bleiben uebrig");
        assert_eq!(frage, "2 Geheimnisdateien liegen nicht unter der neuen PIN");
        for zeile in [
            format!(
                "{}: der Ordner oder das Laufwerk ist gerade nicht erreichbar",
                ordner_fehlt.display()
            ),
            format!(
                "{}: die Datei liegt unter einer anderen PIN oder ist beschädigt",
                fremd.display()
            ),
        ] {
            assert!(text.contains(&zeile), "{text}");
        }
        assert!(!text.contains("Notizordners"), "{text}");
    }

    /// Einen Notizordner, den es nicht gibt, nennt das Blatt nicht, solange der
    /// Ordner darueber steht und das Register die Datei nicht fuehrt. Fehlt auch
    /// der Ordner darueber, ist es vielleicht ein Laufwerk, und die Datei bleibt
    /// gemeldet; ebenso, wenn das Register sie kennt, gleich unter welchem Pfad.
    #[test]
    fn ein_nie_angelegter_notizordner_ist_kein_rest() {
        let ordner = Pruefordner::neu("pinumstellung-ohne-notizordner");
        let wurzel = std::fs::canonicalize(ordner.pfad()).expect("aufgeloest");
        let verweis = wurzel.join("verweis");
        std::os::unix::fs::symlink(&wurzel, &verweis).expect("Verknuepfung");
        let blatt = |notizordner: PathBuf, register: &[PathBuf]| {
            let heim = Heimordner::ohne_aufloesung(notizordner, None);
            let mut umstellung = Pinumstellung::neu(register, Some(&heim));
            let mut texte = Vec::new();
            for stelle in 0..umstellung.gruppen().count() {
                let ende = fahren(&mut umstellung, register, stelle);
                assert!(ende.auszutragen.is_empty());
                texte.extend(ende.bericht.and_then(|bericht| bericht.blatt()));
            }
            texte
        };
        let gehalten = wurzel.join("gehalten/secrets.txt");
        ablegen(&gehalten, &schluessel("0417", 2));
        let gehalten = [gehalten];

        assert_eq!(blatt(wurzel.join("krkhome"), &gehalten), []);
        assert_eq!(blatt(verweis.join("krkhome"), &gehalten), []);

        for (notizordner, register) in [
            (wurzel.join("fort/krkhome"), vec![]),
            (PathBuf::from("/Volumes/krk-probe-fort"), vec![]),
            (PathBuf::from("/Volumes/krk-probe-fort/krkhome"), vec![]),
            (
                wurzel.join("krkhome"),
                vec![wurzel.join("krkhome/secrets.txt")],
            ),
            (
                verweis.join("krkhome"),
                vec![wurzel.join("krkhome/secrets.txt")],
            ),
        ] {
            let texte = blatt(notizordner.clone(), &register);
            assert!(
                texte.iter().any(|(_, text)| {
                    text.contains(&format!(
                        "{}/secrets.txt: der Ordner oder das Laufwerk ist gerade nicht erreichbar",
                        notizordner.display()
                    )) && text.contains("Datei des Notizordners")
                }),
                "{}: {texte:?}",
                notizordner.display()
            );
        }
    }

    /// Eine `secrets.txt` im Klartext heisst nicht beschaedigt, und das Blatt
    /// kuendigt fuer sie keine Frage nach einer PIN an, auch nicht fuer die des
    /// Notizordners. Eine verschluesselte daneben behaelt ihren Satz, und was
    /// weder das eine noch Text ist, bleibt beschaedigt.
    #[test]
    fn klartext_an_einem_bekannten_ort_hat_einen_eigenen_grund() {
        let ordner = Pruefordner::neu("pinumstellung-klartext");
        let wurzel = std::fs::canonicalize(ordner.pfad()).expect("aufgeloest");
        let heim = Heimordner::ohne_aufloesung(wurzel.join("notizen"), None);
        let notiz = wurzel.join("notizen/secrets.txt");
        let klartext = wurzel.join("klar/secrets.txt");
        for pfad in [&notiz, &klartext] {
            std::fs::create_dir_all(pfad.parent().expect("Ordner")).expect("Ordner");
            std::fs::write(pfad, "## A\npassword: x\n").expect("schreiben");
        }
        let blatt = |register: &[PathBuf]| {
            let mut umstellung = Pinumstellung::neu(register, Some(&heim));
            fahren(&mut umstellung, register, 0)
                .bericht
                .and_then(|bericht| bericht.blatt())
                .expect("das Blatt")
                .1
        };
        let register = [klartext.clone()];
        let text = blatt(&register);
        for pfad in [&notiz, &klartext] {
            let zeile = format!(
                "{}: die Datei ist nicht verschlüsselt; öffne sie mit F4, damit KRK sie verschlüsselt",
                pfad.display()
            );
            assert!(text.contains(&zeile), "{text}");
            assert_eq!(std::fs::read(pfad).expect("lesen"), b"## A\npassword: x\n");
        }
        assert!(
            !text.contains("PIN") && !text.contains("beschädigt"),
            "{text}"
        );

        let fremd = wurzel.join("fremd/secrets.txt");
        ablegen(&fremd, &schluessel("9999", 3));
        let text = blatt(&[klartext.clone(), fremd]);
        assert!(text.contains("Bei jeder verschlüsselten Datei"), "{text}");
        assert!(!text.contains("Datei des Notizordners"), "{text}");

        std::fs::write(&klartext, b"kein Text \xFF\xFE").expect("schreiben");
        let text = blatt(&register);
        assert!(text.contains("beschädigt"), "{text}");
    }

    /// Ein Laufwerk, das nie antwortet, haelt den Bericht ueber die uebrigen
    /// nicht auf: er kommt nach der Frist und nennt die Datei, auf die gewartet
    /// wird. Danach meldet sich jedes weitere Laufwerk von selbst, und keine
    /// Datei steht zweimal in einem Blatt.
    #[test]
    fn ein_haengendes_laufwerk_haelt_die_meldung_der_uebrigen_nicht_auf() {
        let ordner = Pruefordner::neu("pinumstellung-haengt");
        let wurzel = std::fs::canonicalize(ordner.pfad()).expect("aufgeloest");
        let hier = wurzel.join("hier/secrets.txt");
        let fremd = wurzel.join("fremd/secrets.txt");
        ablegen(&hier, &schluessel("1111", 1));
        ablegen(&fremd, &schluessel("9999", 3));
        let haengt = PathBuf::from("/Volumes/krk-probe-haengt/secrets.txt");
        let spaet = PathBuf::from("/Volumes/krk-probe-spaet/secrets.txt");
        let orte = [hier.clone(), haengt.clone(), fremd.clone(), spaet.clone()];
        let mut umstellung = Pinumstellung::neu(&orte, None);
        assert_eq!(umstellung.gruppen().count(), 3);

        let ende = fahren(&mut umstellung, &orte, 0);
        assert_eq!(ende.bericht, None, "vor der Frist wartet der Bericht");
        assert!(oeffnet(&hier, &schluessel("0417", 2)));
        assert!(!umstellung.in_arbeit(&hier), "die fertige ist frei");
        assert!(umstellung.in_arbeit(&haengt));

        let bericht = umstellung.frist_um().expect("ein Faden laeuft noch");
        assert_eq!(
            bericht.satz(),
            format!(
                "die neue PIN gilt, und 2 Geheimnisdateien liegen darunter; KRK wartet noch auf {}, {}",
                haengt.display(),
                spaet.display()
            )
        );
        assert!(
            bericht
                .blatt()
                .is_some_and(|(_, text)| text.contains("fremd"))
        );

        umstellung.entschieden(2, &spaet, Ok(Umstellerfolg::Umgestellt));
        let bericht = umstellung
            .gruppe_geendet(2, None)
            .bericht
            .expect("nach der Frist meldet sich jedes Laufwerk");
        assert!(bericht.satz().contains("3 Geheimnisdateien"));
        assert!(!bericht.satz().contains("spaet"));
        assert_eq!(bericht.blatt(), None, "keine Datei steht zweimal da");
        assert!(umstellung.laeuft());
        assert_eq!(umstellung.wartet_auf(), Some(haengt.as_path()));
    }

    /// Faellt ein Faden aus, stehen seine offenen Dateien mit dem Grund im
    /// Blatt, die des Notizordners vorn und mit ihrem Zusatz; eine lange Liste
    /// ist gekuerzt. Nach dem Ende ist keine Frist mehr um.
    #[test]
    fn was_ein_ausgefallener_faden_offen_laesst_steht_im_blatt() {
        let heim = Heimordner::ohne_aufloesung(PathBuf::from("/Volumes/krk-x/notizen"), None);
        let orte: Vec<PathBuf> = (0..40)
            .map(|nummer| PathBuf::from(format!("/Volumes/krk-x/{nummer}/secrets.txt")))
            .collect();
        let mut umstellung = Pinumstellung::neu(&orte, Some(&heim));
        let (frage, text) = umstellung
            .gruppe_geendet(0, Some("kein Faden"))
            .bericht
            .and_then(|bericht| bericht.blatt())
            .expect("alle sind uebrig");
        assert_eq!(
            frage,
            "41 Geheimnisdateien liegen nicht unter der neuen PIN"
        );
        assert!(text.starts_with(
            "/Volumes/krk-x/notizen/secrets.txt: der Vorgang ist abgebrochen (kein Faden)\n"
        ));
        assert!(text.contains("Datei des Notizordners"), "{text}");
        assert!(text.lines().count() < 20, "das Blatt passt auf den Schirm");
        assert_eq!(umstellung.frist_um(), None);
    }

    /// Fuehrt das Register die Datei des Notizordners unter ihrem aufgeloesten
    /// Pfad, faehrt sie allein der Faden, der diesen traegt; der andere ruehrt
    /// sie nicht an.
    #[test]
    fn keine_datei_liegt_auf_zwei_faeden() {
        let ordner = Pruefordner::neu("pinumstellung-verweis");
        let wurzel = std::fs::canonicalize(ordner.pfad()).expect("aufgeloest");
        let ziel = wurzel.join("ziel/secrets.txt");
        ablegen(&ziel, &schluessel("1111", 1));
        let verweis = wurzel.join("notizen");
        std::os::unix::fs::symlink(wurzel.join("ziel"), &verweis).expect("Verknuepfung");
        let notiz = verweis.join("secrets.txt");
        let alle = [ziel.clone()];
        let mut gemeldet = Vec::new();
        gruppe_fahren(
            std::slice::from_ref(&notiz),
            Some(&notiz),
            &alle,
            &wechsel(),
            |pfad, ergebnis| gemeldet.push((pfad.to_path_buf(), ergebnis)),
        );
        assert_eq!(gemeldet, [(notiz.clone(), Ok(Umstellerfolg::SchonNeu))]);
        assert!(oeffnet(&ziel, &schluessel("1111", 1)), "unberuehrt");

        // Kennt das Register sie nicht, kommt sie unter ihrem Verweis mit.
        gruppe_fahren(
            std::slice::from_ref(&notiz),
            Some(&notiz),
            &[],
            &wechsel(),
            |_, ergebnis| assert_eq!(ergebnis, Ok(Umstellerfolg::Umgestellt)),
        );
        assert!(oeffnet(&ziel, &schluessel("0417", 2)));
    }

    /// Die alte PIN faellt getilgt mit dem letzten Halter.
    #[test]
    fn die_alte_pin_wird_beim_fallen_getilgt() {
        let code = include_str!("pinumstellung.rs");
        let rumpf = code
            .split_once(concat!("impl Drop for ", "Pinschluessel {"))
            .and_then(|(_, rest)| rest.split_once("\n}\n"))
            .map(|(rumpf, _)| rumpf)
            .expect("der Drop steht im Code");
        assert!(rumpf.contains(concat!("self.bisherige_pin.", "tilgen();")));
    }
}
