//! Der Gang, auf dem eine `secrets.txt` in den Editor kommt, vom Befund bis zur
//! Uebergabe (Schritt 6 des Plans
//! `261215-1945-plan-jede-secrets-txt-hinter-einer-gemeinsamen-pin.md`).
//!
//! ```text
//!  Delegierter: Register lesen ──> Geheimnisgang::beginnen
//!        │
//!        ├── Auftrag ──> Arbeitsfaden: erledigen ──> Ergebnis ──> weiter ──┐
//!        │                                                                 │
//!        └── Schritt <─────────────────────────────────────────────────────┘
//!             Arbeiten │ Zustimmung │ PinErfragen │ Register │ Merken
//!             MerkerVerwerfen │ Melden │ Aufnehmen │ Verweisen │ Abweisen
//! ```
//!
//! **Hier steht, was folgt, und nicht, wie es geschieht**: kein AppKit, kein
//! Zugriff auf das Register und keiner auf den Merker. Ausgefuehrt wird jeder
//! [`Schritt`] beim Anwendungsdelegierten (`geheimnisschritt`), der als einziger
//! Register und Merker schreibt; an die Platte geht allein
//! [`Geheimnisgang::erledigen`], auf einem Arbeitsfaden. So laeuft in den Proben
//! dieselbe Entscheidung wie im Betrieb.
//!
//! # Was der Gang zusagt
//!
//! - **Das Pruefstueck steht im Register, bevor eine Datei unter seinen
//!   Schluessel kommt.** [`Schritt::Register`] traegt, was danach folgt, in sich,
//!   und der Ausfuehrende faengt damit erst nach dem Schreiben an. Scheitert es,
//!   schreibt der Gang keine Datei ([`Geheimnisgang::ohne_register`]).
//! - **Ein fremdes Pruefstueck gilt.** Der Schritt nennt, was im Register
//!   erwartet wird; steht inzwischen etwas anderes da, beginnt der Gang neu.
//! - **Gemerkt wird ein Schluessel allein aus einer eben geprueften Eingabe**,
//!   und erst, wenn sein Pruefstueck steht.
//! - **Solange ein Blatt steht, haelt der Gang keinen Klartext.** Nur
//!   [`Schritt::Aufnehmen`] traegt welchen, und davor steht kein Blatt. Eine
//!   Datei, die erst umzustellen ist, liest [`tresorweg::umstellen`] neu.
//! - **Wer Nein sagt oder eine falsche PIN eingibt, hat nichts geschrieben.**
//!
//! # Derselbe Gang vor einer Verbindung
//!
//! Der Klick auf eine Verbindung und „Verbinden…“ brauchen von der Datei des
//! Notizordners allein den Schluessel und holen ihn auf demselben Weg
//! ([`Gangzweck`], Schritt 8 des Plans). Der Schluessel steht in
//! [`Schritt::Aufnehmen`]; gelesen und geschrieben wird danach in `tresorweg`.
//! **Umgestellt wird auf diesen zwei Wegen nie**: eine Datei im Klartext und
//! eine unter einer anderen PIN verweisen auf F4 ([`Schritt::Verweisen`]),
//! damit das Nachziehen eine Stelle behaelt.
//!
//! **Der Klick ersetzt auch kein stehendes Pruefstueck.** Er liest allein, und
//! mit dem Ersetzen fragte danach jede andere `secrets.txt` nach ihrer frueheren
//! PIN. „Verbinden…“ und F4 aendern die Datei oder geben sie zum Aendern heraus;
//! dort fuehrt sie.
//!
//! # Ohne Register
//!
//! Ist es nicht zugaenglich, weiss KRK nicht, ob es eine gemeinsame PIN gibt.
//! Die `secrets.txt` des Notizordners oeffnet dann mit ihrer eigenen PIN ueber
//! [`tresorweg::geheimnisse_lesen`], aber **allein, wenn sie schon verschluesselt
//! ist**: an einer leeren entstuende eine zweite PIN. Jede andere wird mit dem
//! Grund abgewiesen.

use std::path::{Path, PathBuf};

use krk_core::heimordner::Heimordner;
use krk_core::heimordner::gemeinsam::{
    Abweisungsgrund, Bezug, Bezugsabweisung, Bezugshindernis, Blattform, Dateilage, Gemeinsamkeit,
    Oeffnungsfall, Pruefstueck,
};
use krk_core::heimordner::tresor::{self, Oeffnungsfehler, Oeffnungsmittel, Pin, Schluessel};
use krk_core::sprache::{Text, satz, text};
use krk_core::text::Abweisung;
use krk_core::text::datei::{self, Platzhalterregel};
use zeroize::Zeroizing;

use crate::editormodell::{Pinform, Stempel};
use crate::tresorweg::{
    self, Befund, Bezugslesefehler, Bezugslesung, Entsperrt, Gesperrt, Umgestellt, Umstellerfolg,
    Umstellhindernis, Umstellquelle, gesperrt,
};

/// Wofuer die `secrets.txt` gebraucht wird.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gangzweck {
    /// Sie soll in den Editor, an jedem Ort.
    Editor,
    /// Eine Verbindung liest ihren Eintrag aus der Datei des Notizordners.
    Klick,
    /// „Verbinden…“ haengt einen Eintrag an die Datei des Notizordners.
    Eintragen,
}

/// Was das Lesen des Registers ergeben hat.
#[derive(Debug, Clone)]
pub enum Registerlage {
    /// Gelesen, mit dem Pruefstueck, wenn eines dasteht.
    Gelesen(Option<Pruefstueck>),
    /// Nicht zugaenglich; der Satzteil dazu.
    Unzugaenglich(String),
}

/// Womit der bisherige Inhalt einer umzustellenden Datei zu gewinnen ist; die
/// besitzende Form von [`Umstellquelle`].
#[derive(Debug, Clone)]
pub enum Umstellweg {
    /// Sie liegt im Klartext da, und der Nutzer hat zugestimmt.
    Klartext,
    /// Sie liegt unter diesem Schluessel.
    Schluessel(Schluessel),
    /// Sie liegt unter dieser frueheren PIN.
    Pin(Pin),
}

impl Umstellweg {
    fn quelle(&self) -> Umstellquelle<'_> {
        match self {
            Self::Klartext => Umstellquelle::Klartext,
            Self::Schluessel(schluessel) => Umstellquelle::Schluessel(schluessel),
            Self::Pin(pin) => Umstellquelle::Pin(pin),
        }
    }

    /// Der Satz nach dem Umstellen.
    fn meldung(&self) -> Text {
        match self {
            Self::Klartext => Text::GeheimnisJetztVerschluesselt,
            Self::Schluessel(_) | Self::Pin(_) => Text::GeheimnisJetztGemeinsam,
        }
    }
}

/// Wofuer eine PIN erfragt wird; mit ihr wird daraus ein [`Geheimnisauftrag`].
#[derive(Debug, Clone)]
pub enum Pinfrage {
    /// Die Datei oeffnen.
    Oeffnen,
    /// Die Datei des Notizordners ohne Register oeffnen.
    OhneRegister,
    /// Die gemeinsame PIN erfahren, um die Datei dann umzustellen.
    Gemeinsame(Umstellweg),
    /// Die fruehere PIN der Datei erfahren; die gemeinsame ist bekannt.
    Fruehere {
        /// Der Schluessel, unter den die Datei kommt.
        gemeinsamer: Schluessel,
    },
}

/// Was auf dem Arbeitsfaden zu tun ist.
#[derive(Debug, Clone)]
pub enum Geheimnisauftrag {
    /// Den Befund erheben, mit dem Pruefstueck aus dem Register.
    Befund(Option<Pruefstueck>),
    /// Fragen, ob es die Datei des Notizordners ist und was in ihr steht.
    BefundOhneRegister,
    /// Die Datei mit diesem Mittel am Bezug oeffnen.
    Lesen(Oeffnungsmittel),
    /// Die gemeinsame PIN pruefen, ohne die Datei anzufassen.
    GemeinsameFragen {
        /// Die eben eingegebene PIN.
        pin: Pin,
        /// Was danach umzustellen ist.
        weg: Umstellweg,
    },
    /// Die Datei unter den gemeinsamen Schluessel bringen.
    Umstellen {
        /// Wie sie bisher liegt.
        weg: Umstellweg,
        /// Der Schluessel, dessen Pruefstueck im Register steht.
        gemeinsamer: Schluessel,
    },
    /// Die Datei des Notizordners mit ihrer eigenen PIN oeffnen.
    LesenOhneRegister(Oeffnungsmittel),
}

/// Was der Arbeitsfaden zurueckbringt.
#[derive(Debug)]
#[must_use = "traegt den Klartext oder die naechste Frage"]
pub enum Ergebnis {
    /// Zu [`Geheimnisauftrag::Befund`].
    Befund(Result<Box<Befund>, Abweisung>),
    /// Zu [`Geheimnisauftrag::BefundOhneRegister`]; `None` heisst, es ist nicht die Datei
    /// des Notizordners.
    BefundOhneRegister(Result<Option<Dateilage>, Abweisung>),
    /// Zu [`Geheimnisauftrag::Lesen`].
    Gelesen {
        /// Ob das Mittel eine eben eingegebene PIN war.
        eingegeben: bool,
        /// Der Stempel, **vor** dem Lesen genommen.
        stempel: Option<Stempel>,
        /// Die Entscheidung.
        lesung: Box<Result<Bezugslesung, Bezugslesefehler>>,
    },
    /// Zu [`Geheimnisauftrag::GemeinsameFragen`].
    Gemeinsam {
        /// Was danach umzustellen ist.
        weg: Umstellweg,
        /// Ob es die gemeinsame PIN war.
        antwort: Result<Gemeinsamkeit, Bezugsabweisung>,
    },
    /// Zu [`Geheimnisauftrag::Umstellen`].
    Umgestellt {
        /// Wie die Datei vorher lag.
        weg: Umstellweg,
        /// Der Schluessel, unter dem sie jetzt liegt.
        gemeinsamer: Schluessel,
        /// Der Ausgang.
        ausgang: Box<Result<Umgestellt, Umstellhindernis>>,
    },
    /// Zu [`Geheimnisauftrag::LesenOhneRegister`].
    GelesenOhneRegister {
        /// Der Stempel, **vor** dem Lesen genommen.
        stempel: Option<Stempel>,
        /// Ob das Mittel ein gemerkter Schluessel war.
        mit_schluessel: bool,
        /// Der Ausgang.
        ausgang: Box<Result<Entsperrt, Gesperrt>>,
    },
    /// Der Faden entstand nicht oder brach ab; der Grund.
    Gescheitert(String),
}

impl Ergebnis {
    /// Der Ort einer eben umgestellten Datei.
    ///
    /// Er gehoert ins Register, **auch wenn der Gang inzwischen ueberholt ist**:
    /// die Datei liegt unter dem gemeinsamen Schluessel, gleich ob der Editor sie
    /// noch aufnimmt.
    #[must_use]
    pub fn umgestellter_ort(&self) -> Option<&Path> {
        match self {
            Self::Umgestellt { ausgang, .. } => ausgang
                .as_ref()
                .as_ref()
                .ok()
                .map(|umgestellt| umgestellt.aufgeloest.as_path()),
            Self::Befund(_)
            | Self::BefundOhneRegister(_)
            | Self::Gelesen { .. }
            | Self::Gemeinsam { .. }
            | Self::GelesenOhneRegister { .. }
            | Self::Gescheitert(_) => None,
        }
    }
}

/// Eine geoeffnete `secrets.txt` auf dem Weg in den Editor.
pub struct Geheimnisaufnahme {
    /// Der Pfad, wie ihn der Nutzer geoeffnet hat.
    pub pfad: PathBuf,
    /// Der Stand, getilgt beim Fallen.
    pub stand: Zeroizing<String>,
    /// Der Schluessel jeder Sicherung.
    pub schluessel: Schluessel,
    /// Ob auf der Platte ein Kopf steht; falsch allein an einer leeren Datei.
    pub kopf_auf_platte: bool,
    /// Ob es die Datei des Notizordners ist.
    pub notizdatei: bool,
    /// Der Stempel zum Stand.
    pub stempel: Option<Stempel>,
    /// Der aufgeloeste Pfad fuer das Register; `None` ohne Register.
    pub ort: Option<PathBuf>,
    /// Ein Satz, den der Nutzer danach liest.
    pub meldung: Option<String>,
}

impl std::fmt::Debug for Geheimnisaufnahme {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Geheimnisaufnahme")
            .field("pfad", &self.pfad)
            .field("stand", &format_args!("<{} Bytes>", self.stand.len()))
            .field("schluessel", &self.schluessel)
            .field("kopf_auf_platte", &self.kopf_auf_platte)
            .field("notizdatei", &self.notizdatei)
            .field("stempel", &self.stempel)
            .field("ort", &self.ort)
            .field("meldung", &self.meldung)
            .finish()
    }
}

/// Was der Anwendungsdelegierte als Naechstes tut.
#[derive(Debug)]
#[must_use = "ein fallengelassener Schritt beendet den Gang ohne ein Wort"]
pub enum Schritt {
    /// Den Auftrag auf einen Arbeitsfaden geben.
    Arbeiten(Geheimnisauftrag),
    /// Fragen, ob die Datei verschluesselt werden darf.
    Zustimmung {
        /// Die weiteren harten Verweise auf denselben Inhalt; unter ihnen bleibt
        /// er lesbar.
        weitere_namen: u64,
    },
    /// Das PIN-Blatt zeigen.
    PinErfragen {
        /// Seine Form.
        form: Pinform,
        /// Wofuer gefragt wird.
        frage: Pinfrage,
    },
    /// Das Pruefstueck setzen, **wenn das erwartete dasteht**, und dann
    /// weitergehen. Steht ein anderes da, beginnt der Gang neu.
    Register {
        /// Was im Register stehen muss, damit gesetzt wird.
        erwartet: Option<Pruefstueck>,
        /// Das neue Pruefstueck.
        neu: Pruefstueck,
        /// Was danach folgt.
        danach: Box<Schritt>,
    },
    /// Den Schluessel merken, dann weitergehen.
    Merken(Schluessel, Box<Schritt>),
    /// Den gemerkten Schluessel fallen lassen, dann weitergehen.
    MerkerVerwerfen(Box<Schritt>),
    /// Einen Satz in die Statuszeile setzen, dann weitergehen.
    Melden(String, Box<Schritt>),
    /// Die Datei in den Editor geben oder, vor einer Verbindung, ihren
    /// Schluessel verwenden.
    Aufnehmen(Box<Geheimnisaufnahme>),
    /// Nichts geschieht, und der Satz verweist auf F4; allein vor einer
    /// Verbindung.
    Verweisen(Text),
    /// Nichts oeffnet sich; der Grund geht in die Statuszeile.
    Abweisen(Abweisung),
}

/// Was der Gang ueber die Datei weiss.
#[derive(Debug, Clone)]
enum Kenntnis {
    /// Noch nichts.
    Keine,
    /// Den Befund, samt dem, woran die gemeinsame PIN geprueft wird.
    Befund(Box<Befund>),
    /// Das Register ist nicht zugaenglich; der Satzteil dazu.
    OhneRegister(String),
}

/// Ein Oeffnen einer `secrets.txt`; siehe den Modulkopf.
#[derive(Debug, Clone)]
pub struct Geheimnisgang {
    zweck: Gangzweck,
    pfad: PathBuf,
    heim: Option<Heimordner>,
    kenntnis: Kenntnis,
}

impl Geheimnisgang {
    /// Beginnt den Gang und nennt den ersten Auftrag.
    pub fn beginnen(
        zweck: Gangzweck,
        pfad: PathBuf,
        heim: Option<Heimordner>,
        register: Registerlage,
    ) -> (Self, Geheimnisauftrag) {
        let (kenntnis, auftrag) = match register {
            Registerlage::Gelesen(pruefstueck) => {
                (Kenntnis::Keine, Geheimnisauftrag::Befund(pruefstueck))
            }
            Registerlage::Unzugaenglich(grund) => (
                Kenntnis::OhneRegister(grund),
                Geheimnisauftrag::BefundOhneRegister,
            ),
        };
        (
            Self {
                zweck,
                pfad,
                heim,
                kenntnis,
            },
            auftrag,
        )
    }

    /// Die Datei, die geoeffnet wird.
    #[must_use]
    pub fn pfad(&self) -> &Path {
        &self.pfad
    }

    /// Ihr Pfad ohne Verknuepfungen, sobald der Befund ihn kennt.
    #[must_use]
    pub fn aufgeloest(&self) -> Option<&Path> {
        self.befund().map(|befund| befund.aufgeloest.as_path())
    }

    /// Ob der Notizordner noch der ist, mit dem der Gang begonnen hat.
    ///
    /// Verglichen wird die geschriebene Form: F2 erneuert die aufgeloeste, ohne
    /// dass der Ordner ein anderer wird.
    #[must_use]
    pub fn gilt_am(&self, heim: Option<&Heimordner>) -> bool {
        self.heim.as_ref().map(Heimordner::geschrieben) == heim.map(Heimordner::geschrieben)
    }

    /// Arbeitet einen Auftrag ab. **Laeuft auf einem Arbeitsfaden**: liest,
    /// leitet ab und schreibt allein in [`Geheimnisauftrag::Umstellen`].
    pub fn erledigen(&self, auftrag: Geheimnisauftrag) -> Ergebnis {
        let heim = self.heim.as_ref();
        match auftrag {
            Geheimnisauftrag::Befund(pruefstueck) => Ergebnis::Befund(
                tresorweg::befund_erheben(&self.pfad, pruefstueck, heim).map(Box::new),
            ),
            Geheimnisauftrag::BefundOhneRegister => {
                Ergebnis::BefundOhneRegister(self.lage_ohne_register())
            }
            Geheimnisauftrag::Lesen(mittel) => {
                let stempel = Stempel::von_pfad(&self.pfad);
                let lesung = match self.befund() {
                    Some(befund) => tresorweg::geheimnisse_lesen_am_bezug(
                        &self.pfad,
                        &mittel,
                        &befund.bezug,
                        befund.ist_notizdatei,
                    ),
                    None => Err(Bezugslesefehler::Bezug(Bezugsabweisung::ErstFestlegen)),
                };
                Ergebnis::Gelesen {
                    eingegeben: matches!(mittel, Oeffnungsmittel::Pin(_)),
                    stempel,
                    lesung: Box::new(lesung),
                }
            }
            Geheimnisauftrag::GemeinsameFragen { pin, weg } => Ergebnis::Gemeinsam {
                weg,
                antwort: match self.befund() {
                    Some(befund) => tresorweg::gemeinsamen_schluessel_fragen(
                        &befund.bezug,
                        &Oeffnungsmittel::Pin(pin),
                    ),
                    None => Err(Bezugsabweisung::ErstFestlegen),
                },
            },
            Geheimnisauftrag::Umstellen { weg, gemeinsamer } => {
                let ausgang = tresorweg::umstellen(&self.pfad, &weg.quelle(), &gemeinsamer);
                Ergebnis::Umgestellt {
                    weg,
                    gemeinsamer,
                    ausgang: Box::new(ausgang),
                }
            }
            Geheimnisauftrag::LesenOhneRegister(mittel) => {
                let stempel = Stempel::von_pfad(&self.pfad);
                Ergebnis::GelesenOhneRegister {
                    stempel,
                    mit_schluessel: matches!(mittel, Oeffnungsmittel::Schluessel(_)),
                    ausgang: Box::new(tresorweg::geheimnisse_lesen(&self.pfad, &mittel)),
                }
            }
        }
    }

    /// Was aus einem Ergebnis folgt. `gemerkt` ist der gemerkte Schluessel,
    /// wenn er jetzt noch gilt.
    pub fn weiter(&mut self, ergebnis: Ergebnis, gemerkt: Option<Schluessel>) -> Schritt {
        match ergebnis {
            Ergebnis::Befund(Ok(befund)) => {
                let schritt = self.nach_dem_befund(&befund, gemerkt);
                self.kenntnis = Kenntnis::Befund(befund);
                schritt
            }
            Ergebnis::Befund(Err(abweisung)) => Schritt::Abweisen(abweisung),
            Ergebnis::BefundOhneRegister(lage) => self.nach_der_lage_ohne_register(lage, gemerkt),
            Ergebnis::Gelesen {
                eingegeben,
                stempel,
                lesung,
            } => match *lesung {
                Ok(lesung) => self.nach_dem_lesen(lesung, eingegeben, stempel),
                Err(Bezugslesefehler::Datei(abweisung)) => Schritt::Abweisen(abweisung),
                Err(Bezugslesefehler::Bezug(abweisung)) => self.ohne_bezug(&abweisung),
            },
            Ergebnis::Gemeinsam { weg, antwort } => match antwort {
                Ok(Gemeinsamkeit::Ja(gemeinsamer)) => self.mit_dem_gemeinsamen(
                    &gemeinsamer.clone(),
                    true,
                    Schritt::Arbeiten(Geheimnisauftrag::Umstellen { weg, gemeinsamer }),
                ),
                Ok(Gemeinsamkeit::Nein) => {
                    self.abweisen(text(Text::GeheimnisGemeinsamePinFalsch).to_owned())
                }
                Err(abweisung) => self.ohne_bezug(&abweisung),
            },
            Ergebnis::Umgestellt {
                weg,
                gemeinsamer,
                ausgang,
            } => match *ausgang {
                Ok(umgestellt) => self.nach_dem_umstellen(&weg, gemeinsamer, umgestellt),
                Err(hindernis) => self.nicht_umgestellt(hindernis),
            },
            Ergebnis::GelesenOhneRegister {
                stempel,
                mit_schluessel,
                ausgang,
            } => self.nach_dem_lesen_ohne_register(*ausgang, mit_schluessel, stempel),
            Ergebnis::Gescheitert(grund) => self.abweisen(satz(
                Text::GeheimnisVorgangAbgebrochen,
                &[("grund", &grund)],
            )),
        }
    }

    /// Der Nutzer hat dem Verschluesseln zugestimmt.
    pub fn zugestimmt(&self, gemerkt: Option<Schluessel>) -> Schritt {
        let Some(befund) = self.befund() else {
            return self.ohne_bezug(&Bezugsabweisung::ErstFestlegen);
        };
        self.mit_gemerktem(
            befund,
            gemerkt,
            |gemeinsamer| Geheimnisauftrag::Umstellen {
                weg: Umstellweg::Klartext,
                gemeinsamer,
            },
            Pinfrage::Gemeinsame(Umstellweg::Klartext),
        )
    }

    /// Der Auftrag zu einer eingegebenen PIN.
    #[must_use]
    pub fn mit_pin(frage: Pinfrage, pin: Pin) -> Geheimnisauftrag {
        match frage {
            Pinfrage::Oeffnen => Geheimnisauftrag::Lesen(Oeffnungsmittel::Pin(pin)),
            Pinfrage::OhneRegister => {
                Geheimnisauftrag::LesenOhneRegister(Oeffnungsmittel::Pin(pin))
            }
            Pinfrage::Gemeinsame(weg) => Geheimnisauftrag::GemeinsameFragen { pin, weg },
            Pinfrage::Fruehere { gemeinsamer } => Geheimnisauftrag::Umstellen {
                weg: Umstellweg::Pin(pin),
                gemeinsamer,
            },
        }
    }

    /// Was folgt, wenn sich das Register nicht schreiben laesst: **keine Datei
    /// kommt unter einen anderen Schluessel**. Die schon verschluesselte Datei
    /// des Notizordners geht trotzdem auf, denn mit ihr oeffnet sich allein, was
    /// schon dasteht.
    pub fn ohne_register(&self, danach: Schritt, grund: String) -> Schritt {
        let (gemerkt, kern) = match danach {
            Schritt::Merken(schluessel, danach) => (Some(schluessel), *danach),
            andere => (None, andere),
        };
        match kern {
            Schritt::Aufnehmen(mut aufnahme) if aufnahme.notizdatei && aufnahme.kopf_auf_platte => {
                aufnahme.ort = None;
                aufnahme.meldung = Some(mit_eigener_pin(&grund));
                let aufnehmen = Schritt::Aufnehmen(aufnahme);
                match gemerkt {
                    Some(schluessel) => Schritt::Merken(schluessel, Box::new(aufnehmen)),
                    None => aufnehmen,
                }
            }
            Schritt::Aufnehmen(_)
            | Schritt::Arbeiten(_)
            | Schritt::Zustimmung { .. }
            | Schritt::PinErfragen { .. }
            | Schritt::Register { .. }
            | Schritt::Merken(..)
            | Schritt::MerkerVerwerfen(_)
            | Schritt::Melden(..)
            | Schritt::Verweisen(_)
            | Schritt::Abweisen(_) => self.abweisen(grund),
        }
    }

    fn befund(&self) -> Option<&Befund> {
        match &self.kenntnis {
            Kenntnis::Befund(befund) => Some(befund),
            Kenntnis::Keine | Kenntnis::OhneRegister(_) => None,
        }
    }

    /// Die Abweisung im Wortlaut des Editors.
    fn abweisen(&self, grund: String) -> Schritt {
        Schritt::Abweisen(gesperrt(&self.pfad, grund))
    }

    fn lage_ohne_register(&self) -> Result<Option<Dateilage>, Abweisung> {
        let ist_notizdatei = self
            .heim
            .as_ref()
            .is_some_and(|heim| tresorweg::ist_notizdatei(heim, &self.pfad));
        if !ist_notizdatei {
            return Ok(None);
        }
        datei::anlesen(
            &self.pfad,
            tresor::KOPFLAENGE as u64,
            Platzhalterregel::Laden,
            &|| true,
        )
        .map(|anfang| Some(Dateilage::aus_anfang(&anfang)))
        .map_err(|hindernis| tresorweg::unlesbar(&self.pfad, hindernis))
    }

    fn nach_dem_befund(&self, befund: &Befund, gemerkt: Option<Schluessel>) -> Schritt {
        match (befund.lage, self.zweck) {
            (Dateilage::Klartext, Gangzweck::Editor) => match befund.bezug.blattform() {
                // Ohne Bezug gaebe es nach dem Ja nichts, wohin die Datei kaeme.
                Blattform::Abweisen(hindernis) => self.abweisen(bezugsgrund(hindernis)),
                Blattform::Eingeben | Blattform::Festlegen => Schritt::Zustimmung {
                    weitere_namen: befund.verweise.saturating_sub(1),
                },
            },
            (Dateilage::Klartext, Gangzweck::Klick | Gangzweck::Eintragen) => {
                Schritt::Verweisen(Text::VerbindungGeheimnisseImKlartext)
            }
            // Eben noch trug sie etwas, sonst waere der Klick schon beantwortet.
            // Eine PIN festzulegen, um nichts zu finden, waere die falsche Frage.
            (Dateilage::Leer, Gangzweck::Klick) => {
                self.abweisen(text(Text::GeheimnisInzwischenGeaendert).to_owned())
            }
            (Dateilage::Leer, Gangzweck::Editor | Gangzweck::Eintragen)
            | (Dateilage::Chiffrat, _) => self.mit_gemerktem(
                befund,
                gemerkt,
                |schluessel| Geheimnisauftrag::Lesen(Oeffnungsmittel::Schluessel(schluessel)),
                Pinfrage::Oeffnen,
            ),
        }
    }

    /// Mit dem gemerkten Schluessel, wenn er zum Pruefstueck gehoert, sonst ueber
    /// das PIN-Blatt. Einer, der nicht dazugehoert, faellt.
    fn mit_gemerktem(
        &self,
        befund: &Befund,
        gemerkt: Option<Schluessel>,
        auftrag: impl FnOnce(Schluessel) -> Geheimnisauftrag,
        frage: Pinfrage,
    ) -> Schritt {
        match (&befund.bezug, gemerkt) {
            (Bezug::Pruefstueck(pruefstueck), Some(schluessel)) => {
                if pruefstueck.oeffnet_mit(&schluessel) {
                    Schritt::Arbeiten(auftrag(schluessel))
                } else {
                    Schritt::MerkerVerwerfen(Box::new(self.pin_nach_bezug(befund, frage)))
                }
            }
            (
                Bezug::Pruefstueck(_) | Bezug::Notizdatei(_) | Bezug::Keiner | Bezug::Unbestimmt(_),
                _,
            ) => self.pin_nach_bezug(befund, frage),
        }
    }

    fn pin_nach_bezug(&self, befund: &Befund, frage: Pinfrage) -> Schritt {
        let form = match befund.bezug.blattform() {
            Blattform::Eingeben => Pinform::Eingeben,
            Blattform::Festlegen => Pinform::Festlegen,
            Blattform::Abweisen(hindernis) => return self.abweisen(bezugsgrund(hindernis)),
        };
        Schritt::PinErfragen { form, frage }
    }

    /// Der gemeinsame Schluessel ist bekannt: erst sein Pruefstueck, wenn noch
    /// keines steht, dann das Merken, dann `danach`.
    fn mit_dem_gemeinsamen(
        &self,
        gemeinsamer: &Schluessel,
        eingegeben: bool,
        danach: Schritt,
    ) -> Schritt {
        let danach = if eingegeben {
            Schritt::Merken(gemeinsamer.clone(), Box::new(danach))
        } else {
            danach
        };
        if self
            .befund()
            .is_some_and(|befund| !befund.bezug.pruefstueck_fehlt())
        {
            return danach;
        }
        self.eintragen(None, gemeinsamer, danach)
    }

    /// Die eingegebene PIN oeffnet nichts. **„Verbinden…“ fragt gleich noch
    /// einmal**, weil daran die Eingaben des Nutzers haengen; die zwei anderen
    /// Wege enden.
    fn falsche_pin(&self, abweisung: Abweisung, frage: Pinfrage) -> Schritt {
        match self.zweck {
            Gangzweck::Eintragen => Schritt::Melden(
                abweisung.meldung(),
                Box::new(Schritt::PinErfragen {
                    form: Pinform::Eingeben,
                    frage,
                }),
            ),
            Gangzweck::Editor | Gangzweck::Klick => Schritt::Abweisen(abweisung),
        }
    }

    /// `schritt` im Editor; vor einer Verbindung der Verweis auf F4, denn die
    /// Datei liegt nicht unter dem gemeinsamen Schluessel. Gemerkt und
    /// eingetragen wird dann nichts.
    fn nur_im_editor(&self, schritt: impl FnOnce() -> Schritt) -> Schritt {
        match self.zweck {
            Gangzweck::Editor => schritt(),
            Gangzweck::Klick | Gangzweck::Eintragen => {
                Schritt::Verweisen(Text::VerbindungGeheimnisseUnterAndererPin)
            }
        }
    }

    /// Der Schritt, der das Pruefstueck dieses Schluessels setzt.
    fn eintragen(
        &self,
        erwartet: Option<Pruefstueck>,
        gemeinsamer: &Schluessel,
        danach: Schritt,
    ) -> Schritt {
        match Pruefstueck::aus_schluessel(gemeinsamer) {
            Ok(neu) => Schritt::Register {
                erwartet,
                neu,
                danach: Box::new(danach),
            },
            Err(fehler) => self.abweisen(fehler.meldung()),
        }
    }

    fn nach_dem_lesen(
        &self,
        lesung: Bezugslesung,
        eingegeben: bool,
        stempel: Option<Stempel>,
    ) -> Schritt {
        let kopf_auf_platte = lesung.lage != Dateilage::Leer;
        match lesung.fall {
            Oeffnungsfall::Oeffnet {
                klartext,
                gemeinsamer,
                umstellen_von: None,
            } => match self.aufnahme(&klartext, gemeinsamer.clone(), kopf_auf_platte, stempel) {
                Ok(aufnehmen) => self.mit_dem_gemeinsamen(&gemeinsamer, eingegeben, aufnehmen),
                Err(abweisung) => Schritt::Abweisen(abweisung),
            },
            Oeffnungsfall::Oeffnet {
                gemeinsamer,
                umstellen_von: Some(bisher),
                ..
            } => self.nur_im_editor(|| {
                self.mit_dem_gemeinsamen(
                    &gemeinsamer.clone(),
                    eingegeben,
                    Schritt::Arbeiten(Geheimnisauftrag::Umstellen {
                        weg: Umstellweg::Schluessel(bisher),
                        gemeinsamer,
                    }),
                )
            }),
            Oeffnungsfall::FruehereErfragen { gemeinsamer } => self.nur_im_editor(|| {
                self.mit_dem_gemeinsamen(
                    &gemeinsamer.clone(),
                    eingegeben,
                    Schritt::PinErfragen {
                        form: Pinform::Fruehere,
                        frage: Pinfrage::Fruehere { gemeinsamer },
                    },
                )
            }),
            Oeffnungsfall::GemeinsameErfragen { umstellen_von } => {
                self.nur_im_editor(|| Schritt::PinErfragen {
                    form: Pinform::Gemeinsame,
                    frage: Pinfrage::Gemeinsame(Umstellweg::Schluessel(umstellen_von)),
                })
            }
            Oeffnungsfall::NotizordnerFuehrt { .. } if self.zweck == Gangzweck::Klick => {
                Schritt::Verweisen(Text::VerbindungGeheimnisseUnterAndererPin)
            }
            Oeffnungsfall::NotizordnerFuehrt {
                klartext,
                gemeinsamer,
            } => {
                let erwartet = self.befund().and_then(|befund| match &befund.bezug {
                    Bezug::Pruefstueck(pruefstueck) => Some(pruefstueck.clone()),
                    Bezug::Notizdatei(_) | Bezug::Keiner | Bezug::Unbestimmt(_) => None,
                });
                match self.aufnahme(&klartext, gemeinsamer.clone(), kopf_auf_platte, stempel) {
                    Ok(aufnehmen) => self.eintragen(
                        erwartet,
                        &gemeinsamer,
                        Schritt::Merken(gemeinsamer.clone(), Box::new(aufnehmen)),
                    ),
                    Err(abweisung) => Schritt::Abweisen(abweisung),
                }
            }
            Oeffnungsfall::Abgewiesen(Abweisungsgrund::SchluesselFaellt) => {
                Schritt::MerkerVerwerfen(Box::new(match self.befund() {
                    Some(befund) => self.pin_nach_bezug(befund, Pinfrage::Oeffnen),
                    None => self.abweisen(Oeffnungsfehler::PinFalschOderVeraendert.meldung()),
                }))
            }
            Oeffnungsfall::Abgewiesen(Abweisungsgrund::DateiVeraendert) => {
                self.abweisen(text(Text::GeheimnisInhaltVeraendert).to_owned())
            }
            Oeffnungsfall::Abgewiesen(Abweisungsgrund::Datei(fehler)) => {
                let abweisung = gesperrt(&self.pfad, fehler.meldung());
                match fehler {
                    Oeffnungsfehler::PinFalschOderVeraendert => {
                        self.falsche_pin(abweisung, Pinfrage::Oeffnen)
                    }
                    Oeffnungsfehler::KopfBeschaedigt(_) | Oeffnungsfehler::System(_) => {
                        Schritt::Abweisen(abweisung)
                    }
                }
            }
        }
    }

    /// Die Uebergabe an den Editor aus entschluesselten Bytes.
    fn aufnahme(
        &self,
        klartext: &[u8],
        schluessel: Schluessel,
        kopf_auf_platte: bool,
        stempel: Option<Stempel>,
    ) -> Result<Schritt, Abweisung> {
        let stand = tresorweg::stand_aus(&self.pfad, klartext)?;
        Ok(Schritt::Aufnehmen(Box::new(Geheimnisaufnahme {
            pfad: self.pfad.clone(),
            stand,
            schluessel,
            kopf_auf_platte,
            notizdatei: self.befund().is_some_and(|befund| befund.ist_notizdatei),
            stempel,
            ort: self.befund().map(|befund| befund.aufgeloest.clone()),
            meldung: None,
        })))
    }

    fn nach_dem_umstellen(
        &self,
        weg: &Umstellweg,
        gemeinsamer: Schluessel,
        umgestellt: Umgestellt,
    ) -> Schritt {
        let meldung = match umgestellt.erfolg {
            Umstellerfolg::Umgestellt => {
                Some(satz(weg.meldung(), &[("pfad", &self.pfad.display())]))
            }
            Umstellerfolg::SchonNeu => None,
        };
        Schritt::Aufnehmen(Box::new(Geheimnisaufnahme {
            pfad: self.pfad.clone(),
            stand: umgestellt.stand,
            schluessel: gemeinsamer,
            kopf_auf_platte: true,
            notizdatei: self.befund().is_some_and(|befund| befund.ist_notizdatei),
            stempel: umgestellt.stempel,
            ort: Some(umgestellt.aufgeloest),
            meldung,
        }))
    }

    fn nicht_umgestellt(&self, hindernis: Umstellhindernis) -> Schritt {
        let grund = match hindernis {
            Umstellhindernis::Fehlt | Umstellhindernis::OrdnerFehlt => {
                text(Text::GeheimnisInzwischenFort).to_owned()
            }
            // `Unverschluesselt` meldet allein ein Wechsel der PIN.
            Umstellhindernis::Veraendert | Umstellhindernis::Unverschluesselt => {
                text(Text::GeheimnisInzwischenGeaendert).to_owned()
            }
            Umstellhindernis::NichtLesbar(abweisung) => return Schritt::Abweisen(abweisung),
            Umstellhindernis::NichtGeschrieben(grund) => {
                satz(Text::GeheimnisNichtVerschluesselt, &[("grund", &grund)])
            }
            Umstellhindernis::PasstNicht => Oeffnungsfehler::PinFalschOderVeraendert.meldung(),
        };
        self.abweisen(grund)
    }

    fn ohne_bezug(&self, abweisung: &Bezugsabweisung) -> Schritt {
        self.abweisen(match abweisung {
            // Kommt nicht vor: mit einer PIN legt `gemeinsamen_schluessel_fragen`
            // fest, und ein Schluessel geht ohne Pruefstueck nie hinaus.
            Bezugsabweisung::ErstFestlegen => text(Text::EditorOhnePin).to_owned(),
            Bezugsabweisung::Unbestimmt(hindernis) => bezugsgrund(hindernis),
            Bezugsabweisung::System(fehler) => fehler.meldung(),
        })
    }

    fn nach_der_lage_ohne_register(
        &self,
        lage: Result<Option<Dateilage>, Abweisung>,
        gemerkt: Option<Schluessel>,
    ) -> Schritt {
        match lage {
            Err(abweisung) => Schritt::Abweisen(abweisung),
            Ok(Some(Dateilage::Chiffrat)) => match gemerkt {
                Some(schluessel) => Schritt::Arbeiten(Geheimnisauftrag::LesenOhneRegister(
                    Oeffnungsmittel::Schluessel(schluessel),
                )),
                None => PIN_OHNE_REGISTER,
            },
            Ok(Some(Dateilage::Leer | Dateilage::Klartext) | None) => {
                self.abweisen(self.registergrund().to_owned())
            }
        }
    }

    /// Warum das Register nicht zugaenglich ist.
    fn registergrund(&self) -> &str {
        match &self.kenntnis {
            Kenntnis::OhneRegister(grund) => grund,
            Kenntnis::Keine | Kenntnis::Befund(_) => "",
        }
    }

    fn nach_dem_lesen_ohne_register(
        &self,
        ausgang: Result<Entsperrt, Gesperrt>,
        mit_schluessel: bool,
        stempel: Option<Stempel>,
    ) -> Schritt {
        match ausgang {
            // Eine Datei, die erst seit dem Befund leer ist: hier entstuende
            // eine neue PIN, von der das Register nichts weiss.
            Ok(entsperrt) if !entsperrt.kopf_auf_platte => {
                self.abweisen(self.registergrund().to_owned())
            }
            Ok(entsperrt) => {
                let schluessel = entsperrt.schluessel.clone();
                let aufnehmen = Schritt::Aufnehmen(Box::new(Geheimnisaufnahme {
                    pfad: self.pfad.clone(),
                    stand: entsperrt.stand,
                    schluessel: entsperrt.schluessel,
                    kopf_auf_platte: true,
                    notizdatei: true,
                    stempel,
                    ort: None,
                    meldung: Some(mit_eigener_pin(self.registergrund())),
                }));
                if entsperrt.eingegeben {
                    Schritt::Merken(schluessel, Box::new(aufnehmen))
                } else {
                    aufnehmen
                }
            }
            Err(gesperrt) if gesperrt.mittel_abgewiesen && mit_schluessel => {
                Schritt::MerkerVerwerfen(Box::new(PIN_OHNE_REGISTER))
            }
            Err(gesperrt) if gesperrt.mittel_abgewiesen => {
                self.falsche_pin(gesperrt.abweisung, Pinfrage::OhneRegister)
            }
            Err(gesperrt) => Schritt::Abweisen(gesperrt.abweisung),
        }
    }
}

/// Die Frage nach der eigenen PIN der Datei im Notizordner.
const PIN_OHNE_REGISTER: Schritt = Schritt::PinErfragen {
    form: Pinform::Eingeben,
    frage: Pinfrage::OhneRegister,
};

/// Der Satz zu einer Datei, die offen ist, ohne dass die gemeinsame PIN geprueft
/// werden konnte.
fn mit_eigener_pin(grund: &str) -> String {
    satz(Text::GeheimnisMitEigenerPin, &[("grund", &grund)])
}

/// Der Satzteil dazu, dass KRK die gemeinsame PIN nicht erfaehrt.
fn bezugsgrund(hindernis: &Bezugshindernis) -> String {
    let grund = match hindernis {
        Bezugshindernis::NichtErreichbar => {
            return text(Text::GeheimnisNotizdateiNichtErreichbar).to_owned();
        }
        Bezugshindernis::NichtLesbar(grund) => grund.clone(),
        Bezugshindernis::KopfBeschaedigt(schaden) => {
            Oeffnungsfehler::KopfBeschaedigt(*schaden).meldung()
        }
    };
    satz(Text::GeheimnisNotizdateiNichtLesbar, &[("grund", &grund)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pruefordner::Pruefordner;
    use krk_core::heimordner::tresor::{KENNUNG, Parameter, SALZLAENGE};
    use std::collections::VecDeque;

    const KLARTEXT: &str = "## Bank\npassword: rosebud-4711\n";

    fn pin(ziffern: &str) -> Pin {
        Pin::aus_eingabe(ziffern).expect("vier Ziffern")
    }

    /// Mit kleinen Parametern, damit eine Ableitung keine halbe Sekunde kostet.
    /// Allein eine neu festgelegte PIN leitet mit denen des Codes ab.
    fn schluessel(ziffern: &str, salz: u8) -> Schluessel {
        let klein = Parameter::neu(64, 1, 1).expect("gueltige Parameter");
        tresor::schluessel_ableiten(&pin(ziffern), &[salz; SALZLAENGE], klein).expect("Ableitung")
    }

    fn pruefstueck(schluessel: &Schluessel) -> Pruefstueck {
        Pruefstueck::aus_schluessel(schluessel).expect("Pruefstueck")
    }

    fn verschlossen(schluessel: &Schluessel) -> Vec<u8> {
        tresor::verschliessen(KLARTEXT.as_bytes(), schluessel).expect("verschliessen")
    }

    /// Ein Notizordner und eine `secrets.txt` ausserhalb davon.
    struct Ort {
        _ordner: Pruefordner,
        heim: Heimordner,
        notiz: PathBuf,
        fremd: PathBuf,
    }

    impl Ort {
        fn neu(name: &str) -> Self {
            let ordner = Pruefordner::neu(name);
            let heimpfad = ordner.pfad().join("notizen");
            std::fs::create_dir(&heimpfad).expect("Notizordner");
            Self {
                heim: Heimordner::ohne_aufloesung(heimpfad.clone(), None),
                notiz: heimpfad.join("secrets.txt"),
                fremd: ordner.pfad().join("Secrets.txt"),
                _ordner: ordner,
            }
        }
    }

    /// Die Antwort des Nutzers auf ein Blatt.
    enum Antwort {
        Ja,
        Nein,
        Pin(&'static str),
    }
    use Antwort::{Ja, Nein, Pin as P};

    /// Wie ein Gang endet.
    #[derive(Debug)]
    enum Ende {
        Offen(Box<Geheimnisaufnahme>),
        Abgewiesen(String),
        Verwiesen(Text),
        Abgebrochen,
    }

    impl Ende {
        fn offen(self) -> Geheimnisaufnahme {
            match self {
                Self::Offen(aufnahme) => *aufnahme,
                anderes => panic!("die Datei ging nicht auf: {anderes:?}"),
            }
        }

        fn abgewiesen(self) -> String {
            match self {
                Self::Abgewiesen(satz) => satz,
                anderes => panic!("erwartet war eine Abweisung: {anderes:?}"),
            }
        }
    }

    /// Der Ausfuehrende der Proben: dieselben Schritte wie beim
    /// Anwendungsdelegierten, ohne Faden und ohne Blatt. Das Protokoll haelt
    /// ihre Reihenfolge.
    #[derive(Default)]
    struct Lauf {
        register: Option<Pruefstueck>,
        /// Der Grund, aus dem sich das Register nicht lesen laesst.
        unlesbar: Option<&'static str>,
        /// Der Grund, aus dem es sich nicht schreiben laesst.
        schreibgeschuetzt: Option<&'static str>,
        /// Was eine andere Instanz vor dem ersten Schreiben hineinsetzt.
        dazwischen: Option<Pruefstueck>,
        merker: Option<Schluessel>,
        /// `None` heisst, die Datei soll in den Editor.
        zweck: Option<Gangzweck>,
        antworten: VecDeque<Antwort>,
        protokoll: Vec<String>,
    }

    impl Lauf {
        fn mit(antworten: impl IntoIterator<Item = Antwort>) -> Self {
            Self {
                antworten: antworten.into_iter().collect(),
                ..Self::default()
            }
        }

        fn register(mut self, schluessel: &Schluessel) -> Self {
            self.register = Some(pruefstueck(schluessel));
            self
        }

        fn zweck(mut self, zweck: Gangzweck) -> Self {
            self.zweck = Some(zweck);
            self
        }

        fn merker(mut self, schluessel: &Schluessel) -> Self {
            self.merker = Some(schluessel.clone());
            self
        }

        fn beginnen(&self, pfad: &Path, heim: &Heimordner) -> (Geheimnisgang, Schritt) {
            let register = match self.unlesbar {
                Some(grund) => Registerlage::Unzugaenglich(grund.to_owned()),
                None => Registerlage::Gelesen(self.register.clone()),
            };
            let zweck = self.zweck.unwrap_or(Gangzweck::Editor);
            let (gang, auftrag) =
                Geheimnisgang::beginnen(zweck, pfad.to_path_buf(), Some(heim.clone()), register);
            (gang, Schritt::Arbeiten(auftrag))
        }

        fn fahren(&mut self, pfad: &Path, heim: &Heimordner) -> Ende {
            let (mut gang, mut schritt) = self.beginnen(pfad, heim);
            loop {
                schritt = match schritt {
                    Schritt::Arbeiten(auftrag) => {
                        if let Geheimnisauftrag::Umstellen { gemeinsamer, .. } = &auftrag {
                            assert!(
                                self.register
                                    .as_ref()
                                    .is_some_and(|stand| stand.oeffnet_mit(gemeinsamer)),
                                "umgestellt wird allein unter einen Schluessel des Registers"
                            );
                            self.protokoll.push("umstellen".to_owned());
                        }
                        let ergebnis = gang.erledigen(auftrag);
                        gang.weiter(ergebnis, self.merker.clone())
                    }
                    Schritt::Zustimmung { weitere_namen } => {
                        self.protokoll.push(format!("ja? {weitere_namen}"));
                        match self.antworten.pop_front() {
                            Some(Ja) => gang.zugestimmt(self.merker.clone()),
                            Some(Nein) => return Ende::Abgebrochen,
                            Some(P(_)) | None => panic!("das Blatt fragt nach ja oder nein"),
                        }
                    }
                    Schritt::PinErfragen { form, frage } => {
                        self.protokoll.push(format!("{form:?}"));
                        match self.antworten.pop_front() {
                            Some(P(ziffern)) => {
                                Schritt::Arbeiten(Geheimnisgang::mit_pin(frage, pin(ziffern)))
                            }
                            Some(Nein) => return Ende::Abgebrochen,
                            Some(Ja) | None => panic!("unerwartetes Blatt {form:?}"),
                        }
                    }
                    Schritt::Register {
                        erwartet,
                        neu,
                        danach,
                    } => {
                        if let Some(fremdes) = self.dazwischen.take() {
                            self.register = Some(fremdes);
                        }
                        if let Some(grund) = self.schreibgeschuetzt {
                            gang.ohne_register(*danach, grund.to_owned())
                        } else if self.register == erwartet {
                            self.protokoll.push("register".to_owned());
                            self.register = Some(neu);
                            *danach
                        } else {
                            self.protokoll.push("neubeginn".to_owned());
                            let (neuer, schritt) = self.beginnen(pfad, heim);
                            gang = neuer;
                            schritt
                        }
                    }
                    Schritt::Merken(schluessel, danach) => {
                        self.protokoll.push("merken".to_owned());
                        self.merker = Some(schluessel);
                        *danach
                    }
                    Schritt::MerkerVerwerfen(danach) => {
                        self.protokoll.push("verwerfen".to_owned());
                        self.merker = None;
                        *danach
                    }
                    Schritt::Melden(satz, danach) => {
                        assert!(!satz.is_empty());
                        self.protokoll.push("melden".to_owned());
                        *danach
                    }
                    Schritt::Aufnehmen(aufnahme) => return Ende::Offen(aufnahme),
                    Schritt::Verweisen(verweis) => return Ende::Verwiesen(verweis),
                    Schritt::Abweisen(abweisung) => return Ende::Abgewiesen(abweisung.meldung()),
                };
            }
        }

        /// Nach dem Gang ist jede vorgesehene Antwort verbraucht.
        fn protokoll(&self) -> Vec<&str> {
            assert!(self.antworten.is_empty(), "ein Blatt ging nicht auf");
            self.protokoll.iter().map(String::as_str).collect()
        }
    }

    fn lesen(pfad: &Path) -> Vec<u8> {
        std::fs::read(pfad).expect("lesen")
    }

    /// Die Datei liegt unter `schluessel` und traegt den Klartext von vorher.
    fn liegt_unter(pfad: &Path, schluessel: &Schluessel) {
        let bytes = lesen(pfad);
        assert!(bytes.starts_with(&KENNUNG));
        assert_eq!(
            tresor::oeffnen_mit(&bytes, schluessel).expect("der gemeinsame Schluessel oeffnet"),
            KLARTEXT.as_bytes()
        );
    }

    /// Klartext mit Ja: erst die Rueckfrage, dann die gemeinsame PIN, dann das
    /// Umstellen. Danach liegt die Datei unter dem gemeinsamen Schluessel, und
    /// die Aufnahme traegt Stand, Stempel und Ort.
    #[test]
    fn klartext_fragt_zurueck_und_geht_unter_die_gemeinsame_pin() {
        let ort = Ort::neu("gang-klartext");
        std::fs::write(&ort.fremd, KLARTEXT).expect("schreiben");
        let gemeinsamer = schluessel("0417", 5);
        let mut lauf = Lauf::mit([Ja, P("0417")]).register(&gemeinsamer);
        let aufnahme = lauf.fahren(&ort.fremd, &ort.heim).offen();
        assert_eq!(
            lauf.protokoll(),
            ["ja? 0", "Eingeben", "merken", "umstellen"]
        );
        liegt_unter(&ort.fremd, &gemeinsamer);
        assert_eq!(aufnahme.stand.as_str(), KLARTEXT);
        assert_eq!(aufnahme.pfad, ort.fremd);
        assert_eq!(aufnahme.schluessel, gemeinsamer);
        assert!(aufnahme.kopf_auf_platte && !aufnahme.notizdatei);
        assert!(aufnahme.stempel == Stempel::von_pfad(&ort.fremd));
        assert_eq!(
            aufnahme.ort.as_deref(),
            Some(&*std::fs::canonicalize(&ort.fremd).expect("aufgeloest"))
        );
        let meldung = aufnahme.meldung.as_deref().expect("ein Satz dazu");
        assert!(meldung.contains("ist jetzt verschlüsselt"), "{meldung}");
        assert!(
            !format!("{aufnahme:?}").contains("rosebud"),
            "Debug zeigt keinen Klartext"
        );
    }

    /// Nein, ein abgebrochenes PIN-Blatt und eine falsche PIN lassen die Datei
    /// Byte fuer Byte, wie sie ist, und merken nichts.
    #[test]
    fn nein_und_eine_falsche_pin_lassen_den_klartext_unveraendert() {
        let ort = Ort::neu("gang-nein");
        std::fs::write(&ort.fremd, KLARTEXT).expect("schreiben");
        let vorher = Stempel::von_pfad(&ort.fremd);
        let gemeinsamer = schluessel("0417", 5);
        for (antworten, abgewiesen) in [
            (vec![Nein], false),
            (vec![Ja, Nein], false),
            (vec![Ja, P("1111")], true),
        ] {
            let mut lauf = Lauf::mit(antworten).register(&gemeinsamer);
            match (lauf.fahren(&ort.fremd, &ort.heim), abgewiesen) {
                (Ende::Abgebrochen, false) => {}
                (Ende::Abgewiesen(satz), true) => {
                    assert!(satz.contains("nicht die gemeinsame PIN"), "{satz}");
                }
                (ende, _) => panic!("{ende:?}"),
            }
            assert!(!lauf.protokoll().contains(&"umstellen"));
            assert_eq!(lauf.merker, None);
            assert_eq!(lesen(&ort.fremd), KLARTEXT.as_bytes());
            assert!(Stempel::von_pfad(&ort.fremd) == vorher);
        }
    }

    /// Mit einem gueltigen gemerkten Schluessel bleibt die Rueckfrage, und das
    /// PIN-Blatt entfaellt. Gemerkt wird dabei nichts neu, die Frist verlaengert
    /// sich also nicht.
    #[test]
    fn der_gemerkte_schluessel_erspart_die_pin_aber_nicht_die_rueckfrage() {
        let ort = Ort::neu("gang-merker");
        std::fs::write(&ort.fremd, KLARTEXT).expect("schreiben");
        let gemeinsamer = schluessel("0417", 5);
        let mut lauf = Lauf::mit([Ja]).register(&gemeinsamer).merker(&gemeinsamer);
        let _ = lauf.fahren(&ort.fremd, &ort.heim).offen();
        assert_eq!(lauf.protokoll(), ["ja? 0", "umstellen"]);

        // Jetzt ist sie ein Chiffrat und geht ohne jedes Blatt auf.
        let mut lauf = Lauf::mit([]).register(&gemeinsamer).merker(&gemeinsamer);
        let aufnahme = lauf.fahren(&ort.fremd, &ort.heim).offen();
        assert!(lauf.protokoll().is_empty());
        assert_eq!(aufnahme.stand.as_str(), KLARTEXT);
        assert_eq!(aufnahme.meldung, None);
    }

    /// Ein gemerkter Schluessel, der nicht der gemeinsame ist, faellt vor dem
    /// Blatt, gleich ob die Datei verschluesselt ist oder im Klartext liegt.
    #[test]
    fn ein_fremder_gemerkter_schluessel_faellt_vor_dem_blatt() {
        let ort = Ort::neu("gang-merker-fremd");
        let gemeinsamer = schluessel("0417", 5);
        let alter = schluessel("2468", 6);
        std::fs::write(&ort.fremd, verschlossen(&gemeinsamer)).expect("schreiben");
        let mut lauf = Lauf::mit([P("0417")]).register(&gemeinsamer).merker(&alter);
        let _ = lauf.fahren(&ort.fremd, &ort.heim).offen();
        assert_eq!(lauf.protokoll(), ["verwerfen", "Eingeben", "merken"]);
        assert_eq!(lauf.merker, Some(gemeinsamer.clone()));

        std::fs::write(&ort.fremd, KLARTEXT).expect("schreiben");
        let mut lauf = Lauf::mit([Ja, Nein]).register(&gemeinsamer).merker(&alter);
        assert!(matches!(
            lauf.fahren(&ort.fremd, &ort.heim),
            Ende::Abgebrochen
        ));
        assert_eq!(lauf.protokoll(), ["ja? 0", "verwerfen", "Eingeben"]);
    }

    /// Ohne Pruefstueck gilt die PIN der Datei im Notizordner, auch fuer eine
    /// andere Datei, und ihr Pruefstueck steht, bevor jene umgestellt wird. Vor
    /// dem ersten F2 ist es die Datei unter dem frueheren Namen; sie wird allein
    /// gelesen.
    #[test]
    fn ohne_pruefstueck_fuehrt_die_datei_des_notizordners_auch_unter_ihrem_alten_namen() {
        for name in ["secrets.txt", ".secrets.txt"] {
            let ort = Ort::neu("gang-bezug");
            let eigener = schluessel("0417", 5);
            let bezug = ort.notiz.with_file_name(name);
            std::fs::write(&bezug, verschlossen(&eigener)).expect("schreiben");
            let vorher = lesen(&bezug);
            std::fs::write(&ort.fremd, KLARTEXT).expect("schreiben");
            let mut lauf = Lauf::mit([Ja, P("0417")]);
            let _ = lauf.fahren(&ort.fremd, &ort.heim).offen();
            assert_eq!(
                lauf.protokoll(),
                ["ja? 0", "Eingeben", "register", "merken", "umstellen"],
                "{name}"
            );
            liegt_unter(&ort.fremd, &eigener);
            assert_eq!(lesen(&bezug), vorher, "{name}");

            // Die falsche PIN schreibt weder Register noch Datei.
            std::fs::write(&ort.fremd, KLARTEXT).expect("schreiben");
            let mut lauf = Lauf::mit([Ja, P("1111")]);
            let _ = lauf.fahren(&ort.fremd, &ort.heim).abgewiesen();
            assert!(lauf.register.is_none());
            assert_eq!(lesen(&ort.fremd), KLARTEXT.as_bytes());
        }
    }

    /// Gibt es noch keine PIN, legt das Blatt eine fest, und sie steht im
    /// Register, bevor die Datei darunter kommt. Das gilt auch, wenn im
    /// Notizordner Klartext liegt.
    #[test]
    fn ohne_bezug_wird_die_gemeinsame_pin_festgelegt() {
        let ort = Ort::neu("gang-festlegen");
        std::fs::write(&ort.notiz, KLARTEXT).expect("schreiben");
        std::fs::write(&ort.fremd, KLARTEXT).expect("schreiben");
        let mut lauf = Lauf::mit([Ja, P("2468")]);
        let aufnahme = lauf.fahren(&ort.fremd, &ort.heim).offen();
        assert_eq!(
            lauf.protokoll(),
            ["ja? 0", "Festlegen", "register", "merken", "umstellen"]
        );
        assert_eq!(aufnahme.schluessel.parameter(), Parameter::DES_CODES);
        liegt_unter(&ort.fremd, &aufnahme.schluessel);
        assert!(
            lauf.register
                .as_ref()
                .is_some_and(|stand| stand.oeffnet_mit(&aufnahme.schluessel))
        );
        assert_eq!(
            lesen(&ort.notiz),
            KLARTEXT.as_bytes(),
            "nicht angefasst, nur gelesen"
        );
    }

    /// Ist die Datei des Notizordners beschaedigt, weiss KRK nicht, welche PIN
    /// gilt, und fragt gar nicht erst, auch nicht nach dem Verschluesseln.
    #[test]
    fn ein_unbestimmter_bezug_weist_vor_jedem_blatt_ab() {
        let ort = Ort::neu("gang-unbestimmt");
        std::fs::write(&ort.notiz, KENNUNG).expect("nur die Kennung");
        for inhalt in [KLARTEXT.as_bytes(), b""] {
            std::fs::write(&ort.fremd, inhalt).expect("schreiben");
            let mut lauf = Lauf::mit([]);
            let satz = lauf.fahren(&ort.fremd, &ort.heim).abgewiesen();
            assert!(satz.contains("gemeinsame PIN nicht prüfen"), "{satz}");
            assert!(lauf.protokoll().is_empty());
            assert_eq!(lesen(&ort.fremd), inhalt);
        }
    }

    /// Eine leere Datei bekommt die gemeinsame PIN und bleibt leer bis zum
    /// ersten Sichern; die falsche oeffnet sie nicht.
    #[test]
    fn eine_leere_datei_verlangt_die_gemeinsame_pin() {
        let ort = Ort::neu("gang-leer");
        std::fs::write(&ort.fremd, b"").expect("schreiben");
        let gemeinsamer = schluessel("0417", 5);
        let mut lauf = Lauf::mit([P("0417")]).register(&gemeinsamer);
        let aufnahme = lauf.fahren(&ort.fremd, &ort.heim).offen();
        assert!(aufnahme.stand.is_empty() && !aufnahme.kopf_auf_platte);
        assert_eq!(aufnahme.schluessel, gemeinsamer);
        assert_eq!(lauf.protokoll(), ["Eingeben", "merken"]);

        let mut lauf = Lauf::mit([P("1111")]).register(&gemeinsamer);
        let _ = lauf.fahren(&ort.fremd, &ort.heim).abgewiesen();
        assert!(lesen(&ort.fremd).is_empty());
    }

    /// Die zweite Tabelle, Zeile fuer Zeile: gemeinsame PIN ja oder nein, Datei
    /// geht damit auf ja oder nein.
    #[test]
    fn jede_zeile_der_tabelle_fuehrt_die_datei_unter_die_gemeinsame_pin_oder_weist_ab() {
        let ort = Ort::neu("gang-tabelle");
        let gemeinsamer = schluessel("0417", 5);
        let faelle: [(Schluessel, Vec<Antwort>, &[&str], bool); 6] = [
            // Ja und ja, derselbe Schluessel: allein oeffnen.
            (
                gemeinsamer.clone(),
                vec![P("0417")],
                &["Eingeben", "merken"],
                true,
            ),
            // Ja und ja, ein anderes Salz: gleich nachziehen.
            (
                schluessel("0417", 9),
                vec![P("0417")],
                &["Eingeben", "merken", "umstellen"],
                true,
            ),
            // Ja und nein: nach der frueheren PIN fragen.
            (
                schluessel("2468", 7),
                vec![P("0417"), P("2468")],
                &["Eingeben", "merken", "Fruehere", "umstellen"],
                true,
            ),
            // Nein und ja: nach der gemeinsamen fragen.
            (
                schluessel("2468", 7),
                vec![P("2468"), P("0417")],
                &["Eingeben", "Gemeinsame", "merken", "umstellen"],
                true,
            ),
            // Nein und nein.
            (schluessel("2468", 7), vec![P("1111")], &["Eingeben"], false),
            // Die fruehere PIN stimmt nicht.
            (
                schluessel("2468", 7),
                vec![P("0417"), P("1111")],
                &["Eingeben", "merken", "Fruehere", "umstellen"],
                false,
            ),
        ];
        for (nummer, (liegt, antworten, schritte, oeffnet)) in faelle.into_iter().enumerate() {
            std::fs::write(&ort.fremd, verschlossen(&liegt)).expect("schreiben");
            let vorher = lesen(&ort.fremd);
            let mut lauf = Lauf::mit(antworten).register(&gemeinsamer);
            let ende = lauf.fahren(&ort.fremd, &ort.heim);
            assert_eq!(lauf.protokoll(), schritte, "Fall {nummer}");
            assert!(
                lauf.register
                    .as_ref()
                    .is_some_and(|stand| stand.oeffnet_mit(&gemeinsamer)),
                "Fall {nummer}: ein stehendes Pruefstueck bleibt"
            );
            if oeffnet {
                assert_eq!(ende.offen().stand.as_str(), KLARTEXT, "Fall {nummer}");
                liegt_unter(&ort.fremd, &gemeinsamer);
            } else {
                let _ = ende.abgewiesen();
                assert_eq!(lesen(&ort.fremd), vorher, "Fall {nummer}");
            }
        }
    }

    /// Oeffnet die eingegebene PIN die Datei des Notizordners und nicht das
    /// Pruefstueck, fuehrt der Notizordner: sein Schluessel ersetzt das
    /// Pruefstueck, und die Datei bleibt unangetastet.
    #[test]
    fn der_notizordner_fuehrt_und_ersetzt_als_einziger_ein_stehendes_pruefstueck() {
        let ort = Ort::neu("gang-fuehrt");
        let eigener = schluessel("2468", 7);
        std::fs::write(&ort.notiz, verschlossen(&eigener)).expect("schreiben");
        let vorher = lesen(&ort.notiz);
        let mut lauf = Lauf::mit([P("2468")]).register(&schluessel("0417", 5));
        let aufnahme = lauf.fahren(&ort.notiz, &ort.heim).offen();
        assert!(aufnahme.notizdatei);
        assert_eq!(lauf.protokoll(), ["Eingeben", "register", "merken"]);
        assert!(lauf.register.expect("steht").oeffnet_mit(&eigener));
        assert_eq!(lesen(&ort.notiz), vorher);
    }

    /// Steht beim Schreiben inzwischen ein fremdes Pruefstueck im Register, gilt
    /// es, und der Gang beginnt neu. Keine zweite PIN kommt auf die Platte.
    #[test]
    fn ein_fremdes_pruefstueck_gilt_und_der_gang_beginnt_neu() {
        let ort = Ort::neu("gang-fremd");
        std::fs::write(&ort.fremd, KLARTEXT).expect("schreiben");
        let fremder = schluessel("0417", 5);
        let mut lauf = Lauf::mit([Ja, P("2468"), Ja, P("0417")]);
        lauf.dazwischen = Some(pruefstueck(&fremder));
        let _ = lauf.fahren(&ort.fremd, &ort.heim).offen();
        assert_eq!(
            lauf.protokoll(),
            [
                "ja? 0",
                "Festlegen",
                "neubeginn",
                "ja? 0",
                "Eingeben",
                "merken",
                "umstellen"
            ]
        );
        liegt_unter(&ort.fremd, &fremder);
    }

    /// Laesst sich das Register nicht schreiben, bleibt jede Datei unveraendert
    /// und zu. Die schon verschluesselte des Notizordners geht auf, mit dem Satz
    /// dazu, und ihr Schluessel wird gemerkt.
    #[test]
    fn ohne_geschriebenes_register_wird_keine_datei_geschrieben() {
        let ort = Ort::neu("gang-schreibgeschuetzt");
        let eigener = schluessel("0417", 5);
        std::fs::write(&ort.notiz, verschlossen(&eigener)).expect("schreiben");
        std::fs::write(&ort.fremd, KLARTEXT).expect("schreiben");
        let vorher = lesen(&ort.notiz);

        let mut lauf = Lauf::mit([Ja, P("0417")]);
        lauf.schreibgeschuetzt = Some("Platte voll");
        let satz = lauf.fahren(&ort.fremd, &ort.heim).abgewiesen();
        assert!(satz.contains("Platte voll"), "{satz}");
        assert_eq!(lauf.protokoll(), ["ja? 0", "Eingeben"]);
        assert_eq!(lauf.merker, None);
        assert_eq!(lesen(&ort.fremd), KLARTEXT.as_bytes());

        let mut lauf = Lauf::mit([P("0417")]);
        lauf.schreibgeschuetzt = Some("Platte voll");
        let aufnahme = lauf.fahren(&ort.notiz, &ort.heim).offen();
        assert_eq!(aufnahme.ort, None);
        assert!(
            aufnahme
                .meldung
                .is_some_and(|satz| satz.contains("Platte voll"))
        );
        assert_eq!(lauf.protokoll(), ["Eingeben", "merken"]);
        assert_eq!(lesen(&ort.notiz), vorher);
    }

    /// Laesst sich das Register nicht lesen, geht allein die verschluesselte
    /// Datei des Notizordners auf, samt Merker. Jede andere, und die eigene leer
    /// oder im Klartext, wird mit dem Grund abgewiesen: hier entstuende sonst
    /// eine zweite PIN.
    #[test]
    fn ohne_lesbares_register_oeffnet_allein_die_verschluesselte_notizdatei() {
        let ort = Ort::neu("gang-unlesbar");
        let eigener = schluessel("0417", 5);
        let ohne = |antworten: Vec<Antwort>| {
            let mut lauf = Lauf::mit(antworten);
            lauf.unlesbar = Some("kein Zugang");
            lauf
        };
        for (pfad, inhalt) in [
            (&ort.notiz, KLARTEXT.as_bytes().to_vec()),
            (&ort.notiz, Vec::new()),
            (&ort.fremd, KLARTEXT.as_bytes().to_vec()),
            (&ort.fremd, Vec::new()),
            (&ort.fremd, verschlossen(&eigener)),
        ] {
            std::fs::write(pfad, &inhalt).expect("schreiben");
            let mut lauf = ohne(vec![]);
            let satz = lauf.fahren(pfad, &ort.heim).abgewiesen();
            assert!(satz.contains("kein Zugang"), "{satz}");
            assert!(lauf.protokoll().is_empty());
            assert_eq!(&lesen(pfad), &inhalt);
        }

        std::fs::write(&ort.notiz, verschlossen(&eigener)).expect("schreiben");
        let mut lauf = ohne(vec![P("0417")]);
        let aufnahme = lauf.fahren(&ort.notiz, &ort.heim).offen();
        assert!(aufnahme.notizdatei && aufnahme.ort.is_none());
        assert!(
            aufnahme
                .meldung
                .is_some_and(|satz| satz.contains("kein Zugang"))
        );
        assert_eq!(lauf.protokoll(), ["Eingeben", "merken"]);

        let mut lauf = ohne(vec![]).merker(&eigener);
        let _ = lauf.fahren(&ort.notiz, &ort.heim).offen();
        assert!(lauf.protokoll().is_empty());

        let mut lauf = ohne(vec![P("0417")]).merker(&schluessel("2468", 7));
        let _ = lauf.fahren(&ort.notiz, &ort.heim).offen();
        assert_eq!(lauf.protokoll(), ["verwerfen", "Eingeben", "merken"]);

        let mut lauf = ohne(vec![P("1111")]);
        let _ = lauf.fahren(&ort.notiz, &ort.heim).abgewiesen();
        assert_eq!(lauf.merker, None);
    }

    /// Ein veraenderter Inhalt unter dem gemeinsamen Schluessel bekommt seinen
    /// eigenen Satz und nicht den ueber eine falsche PIN.
    #[test]
    fn eine_veraenderte_datei_sagt_dass_die_pin_stimmt() {
        let ort = Ort::neu("gang-veraendert");
        let gemeinsamer = schluessel("0417", 5);
        let mut bytes = verschlossen(&gemeinsamer);
        *bytes.last_mut().expect("nicht leer") ^= 1;
        std::fs::write(&ort.fremd, &bytes).expect("schreiben");
        let mut lauf = Lauf::mit([P("0417")]).register(&gemeinsamer);
        let satz = lauf.fahren(&ort.fremd, &ort.heim).abgewiesen();
        assert!(satz.contains("die PIN stimmt"), "{satz}");
        assert_eq!(lesen(&ort.fremd), bytes);
    }

    /// Ein zweiter Name desselben Inhalts steht in der Rueckfrage.
    #[test]
    fn die_rueckfrage_nennt_weitere_namen() {
        let ort = Ort::neu("gang-verweise");
        std::fs::write(&ort.fremd, KLARTEXT).expect("schreiben");
        std::fs::hard_link(&ort.fremd, ort.fremd.with_file_name("zweiter")).expect("Verweis");
        let mut lauf = Lauf::mit([Nein]).register(&schluessel("0417", 5));
        assert!(matches!(
            lauf.fahren(&ort.fremd, &ort.heim),
            Ende::Abgebrochen
        ));
        assert_eq!(lauf.protokoll(), ["ja? 1"]);
    }

    /// Auch ein ueberholter Gang nennt den Ort einer Datei, die er schon
    /// umgestellt hat; jedes andere Ergebnis nennt keinen.
    #[test]
    fn ein_umgestellter_ort_bleibt_dem_register_auch_aus_einem_ueberholten_gang() {
        let ort = Ort::neu("gang-ueberholt");
        std::fs::write(&ort.fremd, KLARTEXT).expect("schreiben");
        let gemeinsamer = schluessel("0417", 5);
        let (gang, befund) = Geheimnisgang::beginnen(
            Gangzweck::Editor,
            ort.fremd.clone(),
            Some(ort.heim.clone()),
            Registerlage::Gelesen(Some(pruefstueck(&gemeinsamer))),
        );
        assert_eq!(gang.erledigen(befund).umgestellter_ort(), None);
        let umstellen = || Geheimnisauftrag::Umstellen {
            weg: Umstellweg::Klartext,
            gemeinsamer: gemeinsamer.clone(),
        };
        let aufgeloest = std::fs::canonicalize(&ort.fremd).expect("aufgeloest");
        assert_eq!(
            gang.erledigen(umstellen()).umgestellter_ort(),
            Some(&*aufgeloest)
        );
        std::fs::remove_file(&ort.fremd).expect("loeschen");
        assert_eq!(gang.erledigen(umstellen()).umgestellter_ort(), None);
        assert!(
            !ort.fremd.exists(),
            "eine fehlende Datei entsteht nicht neu"
        );
    }

    /// Der Gang gilt, solange der Notizordner derselbe ist.
    #[test]
    fn ein_gewechselter_notizordner_ueberholt_den_gang() {
        let ort = Ort::neu("gang-heim");
        let (gang, _) = Geheimnisgang::beginnen(
            Gangzweck::Editor,
            ort.fremd.clone(),
            Some(ort.heim.clone()),
            Registerlage::Gelesen(None),
        );
        assert!(gang.gilt_am(Some(&ort.heim)));
        assert!(!gang.gilt_am(None));
        let anderer = Heimordner::ohne_aufloesung(ort.fremd.with_file_name("anderer"), None);
        assert!(!gang.gilt_am(Some(&anderer)));
    }

    // -- vor einer Verbindung -------------------------------------------------

    use crate::tresorweg::{Anhaengausgang, Verbindungsentwurf, anhaengen};

    const VERBINDUNGEN: [Gangzweck; 2] = [Gangzweck::Klick, Gangzweck::Eintragen];

    fn nas() -> Verbindungsentwurf {
        Verbindungsentwurf {
            name: "NAS".to_owned(),
            protokoll: "smb".to_owned(),
            adresse: "nas.local/daten".to_owned(),
            ..Verbindungsentwurf::default()
        }
    }

    /// **Steht ein Pruefstueck, entsteht kein neues Salz**: an einer leeren Datei
    /// verlangt „Verbinden…“ die gemeinsame PIN oder nimmt den gemerkten
    /// Schluessel, und das erste Chiffrat traegt Salz und Parameter des
    /// Pruefstuecks.
    #[test]
    fn verbinden_an_einer_leeren_datei_nimmt_den_gemeinsamen_schluessel() {
        let ort = Ort::neu("gang-verbinden-leer");
        let gemeinsamer = schluessel("0417", 5);
        for mit_merker in [false, true] {
            std::fs::write(&ort.notiz, b"").expect("schreiben");
            let mut lauf = if mit_merker {
                Lauf::mit([]).merker(&gemeinsamer)
            } else {
                Lauf::mit([P("0417")])
            }
            .register(&gemeinsamer)
            .zweck(Gangzweck::Eintragen);
            let aufnahme = lauf.fahren(&ort.notiz, &ort.heim).offen();
            let erwartet: &[&str] = if mit_merker {
                &[]
            } else {
                &["Eingeben", "merken"]
            };
            assert_eq!(lauf.protokoll(), erwartet);
            assert_eq!(aufnahme.schluessel, gemeinsamer);
            assert!(aufnahme.ort.is_some());
            assert!(
                lesen(&ort.notiz).is_empty(),
                "bis zum Eintrag bleibt sie leer"
            );

            let ausgang = anhaengen(&ort.notiz, &nas().entwurf(), &aufnahme.schluessel, true);
            assert!(matches!(ausgang, Anhaengausgang::Angehaengt), "{ausgang:?}");
            let kopf = tresor::Kopf::lesen(&lesen(&ort.notiz)).expect("ein Kopf");
            assert!(kopf.gehoert_zu(&gemeinsamer));
        }
    }

    /// Gibt es noch keine PIN, legt „Verbinden…“ sie fest, und sie steht im
    /// Register, bevor der Schluessel herausgeht. Laesst sich das Register nicht
    /// schreiben oder nicht lesen, geht keiner heraus.
    #[test]
    fn verbinden_legt_allein_mit_geschriebenem_register_fest() {
        let ort = Ort::neu("gang-verbinden-festlegen");
        std::fs::write(&ort.notiz, b"").expect("schreiben");
        let mut lauf = Lauf::mit([P("2468")]).zweck(Gangzweck::Eintragen);
        let aufnahme = lauf.fahren(&ort.notiz, &ort.heim).offen();
        assert_eq!(lauf.protokoll(), ["Festlegen", "register", "merken"]);
        assert!(
            lauf.register
                .expect("steht")
                .oeffnet_mit(&aufnahme.schluessel)
        );

        let mut lauf = Lauf::mit([P("2468")]).zweck(Gangzweck::Eintragen);
        lauf.schreibgeschuetzt = Some("Platte voll");
        let satz = lauf.fahren(&ort.notiz, &ort.heim).abgewiesen();
        assert!(satz.contains("Platte voll"), "{satz}");
        assert_eq!(lauf.merker, None);

        let mut lauf = Lauf::mit([]).zweck(Gangzweck::Eintragen);
        lauf.unlesbar = Some("kein Zugang");
        let satz = lauf.fahren(&ort.notiz, &ort.heim).abgewiesen();
        assert!(satz.contains("kein Zugang"), "{satz}");
        assert!(lesen(&ort.notiz).is_empty());
    }

    /// Steht beim Festlegen inzwischen ein fremdes Pruefstueck da, gilt es: der
    /// Gang beginnt neu und fragt danach.
    #[test]
    fn verbinden_ueberschreibt_kein_fremdes_pruefstueck() {
        let ort = Ort::neu("gang-verbinden-fremd");
        std::fs::write(&ort.notiz, b"").expect("schreiben");
        let fremder = schluessel("0417", 5);
        let mut lauf = Lauf::mit([P("2468"), P("0417")]).zweck(Gangzweck::Eintragen);
        lauf.dazwischen = Some(pruefstueck(&fremder));
        let aufnahme = lauf.fahren(&ort.notiz, &ort.heim).offen();
        assert_eq!(
            lauf.protokoll(),
            ["Festlegen", "neubeginn", "Eingeben", "merken"]
        );
        assert_eq!(aufnahme.schluessel, fremder);
        assert!(lauf.register.expect("steht").oeffnet_mit(&fremder));
    }

    /// Klartext, eine fruehere PIN und dieselbe PIN mit einem anderen Salz
    /// verweisen auf F4. Register, Merker und Datei bleiben, wie sie sind.
    #[test]
    fn eine_verbindung_verweist_auf_f4_statt_umzustellen() {
        let ort = Ort::neu("gang-verbinden-verweis");
        let gemeinsamer = schluessel("0417", 5);
        let andere_pin = Text::VerbindungGeheimnisseUnterAndererPin;
        // Inhalt, ob nach der PIN gefragt wird, und der Verweis.
        let faelle: [(Vec<u8>, bool, Text); 3] = [
            (
                KLARTEXT.as_bytes().to_vec(),
                false,
                Text::VerbindungGeheimnisseImKlartext,
            ),
            (verschlossen(&schluessel("2468", 7)), true, andere_pin),
            (verschlossen(&schluessel("0417", 9)), true, andere_pin),
        ];
        for (inhalt, fragt, erwartet) in faelle {
            std::fs::write(&ort.notiz, &inhalt).expect("schreiben");
            let stempel = Stempel::von_pfad(&ort.notiz);
            for zweck in VERBINDUNGEN {
                let mut lauf = Lauf::mit(fragt.then_some(P("0417")))
                    .register(&gemeinsamer)
                    .zweck(zweck);
                let ende = lauf.fahren(&ort.notiz, &ort.heim);
                assert!(
                    matches!(ende, Ende::Verwiesen(verweis) if verweis == erwartet),
                    "{zweck:?}: {ende:?}"
                );
                let schritte: &[&str] = if fragt { &["Eingeben"] } else { &[] };
                assert_eq!(lauf.protokoll(), schritte, "{zweck:?}");
                assert_eq!(lauf.merker, None);
                assert_eq!(lesen(&ort.notiz), inhalt);
                assert!(Stempel::von_pfad(&ort.notiz) == stempel);
            }
        }
        for verweis in [Text::VerbindungGeheimnisseImKlartext, andere_pin] {
            assert!(text(verweis).contains("F4"));
        }
    }

    /// Traegt die Datei des Notizordners eine andere PIN als die gemeinsame, und
    /// wird sie eingegeben: „Verbinden…“ laesst sie fuehren, der Klick ersetzt
    /// nichts und verweist.
    #[test]
    fn allein_der_klick_laesst_die_datei_des_notizordners_nicht_fuehren() {
        let ort = Ort::neu("gang-verbinden-fuehrt");
        let gemeinsamer = schluessel("0417", 5);
        let eigener = schluessel("2468", 7);
        std::fs::write(&ort.notiz, verschlossen(&eigener)).expect("schreiben");
        let mut lauf = Lauf::mit([P("2468")])
            .register(&gemeinsamer)
            .zweck(Gangzweck::Klick);
        assert!(matches!(
            lauf.fahren(&ort.notiz, &ort.heim),
            Ende::Verwiesen(Text::VerbindungGeheimnisseUnterAndererPin)
        ));
        assert_eq!(lauf.protokoll(), ["Eingeben"]);
        assert!(lauf.register.expect("steht").oeffnet_mit(&gemeinsamer));

        let mut lauf = Lauf::mit([P("2468")])
            .register(&gemeinsamer)
            .zweck(Gangzweck::Eintragen);
        let aufnahme = lauf.fahren(&ort.notiz, &ort.heim).offen();
        assert_eq!(lauf.protokoll(), ["Eingeben", "register", "merken"]);
        assert_eq!(aufnahme.schluessel, eigener);
        assert!(lauf.register.expect("steht").oeffnet_mit(&eigener));
    }

    /// Ohne Pruefstueck wird der Schluessel der Datei der gemeinsame, auch auf
    /// einen Klick hin; die Datei selbst fasst er nicht an. Ein gemerkter, der
    /// nicht zum Pruefstueck gehoert, faellt.
    #[test]
    fn der_klick_prueft_den_merker_am_pruefstueck_und_traegt_ein_fehlendes_ein() {
        let ort = Ort::neu("gang-klick");
        let eigener = schluessel("0417", 5);
        let bytes = verschlossen(&eigener);
        std::fs::write(&ort.notiz, &bytes).expect("schreiben");
        let mut lauf = Lauf::mit([P("0417")]).zweck(Gangzweck::Klick);
        let _ = lauf.fahren(&ort.notiz, &ort.heim).offen();
        assert_eq!(lauf.protokoll(), ["Eingeben", "register", "merken"]);
        assert_eq!(lauf.merker, Some(eigener.clone()));

        let mut lauf = Lauf::mit([])
            .register(&eigener)
            .merker(&eigener)
            .zweck(Gangzweck::Klick);
        let _ = lauf.fahren(&ort.notiz, &ort.heim).offen();
        assert!(lauf.protokoll().is_empty());

        let mut lauf = Lauf::mit([P("0417")])
            .register(&eigener)
            .merker(&schluessel("2468", 7))
            .zweck(Gangzweck::Klick);
        let _ = lauf.fahren(&ort.notiz, &ort.heim).offen();
        assert_eq!(lauf.protokoll(), ["verwerfen", "Eingeben", "merken"]);
        assert_eq!(lesen(&ort.notiz), bytes);
    }

    /// Ohne zugaengliches Register geht die verschluesselte Datei fuer beide Wege
    /// auf, und `ort` sagt, dass ihr eigener Schluessel gilt. Eine falsche PIN
    /// beendet den Klick; „Verbinden…“ fragt noch einmal, mit und ohne Register.
    #[test]
    fn eine_falsche_pin_kostet_bei_verbinden_keine_eingabe() {
        let ort = Ort::neu("gang-verbinden-falsch");
        let eigener = schluessel("0417", 5);
        std::fs::write(&ort.notiz, verschlossen(&eigener)).expect("schreiben");
        for mit_register in [false, true] {
            let einrichten = |antworten: Vec<Antwort>, zweck| {
                let mut lauf = Lauf::mit(antworten).register(&eigener).zweck(zweck);
                lauf.unlesbar = (!mit_register).then_some("kein Zugang");
                lauf
            };
            let mut lauf = einrichten(vec![P("1111")], Gangzweck::Klick);
            let _ = lauf.fahren(&ort.notiz, &ort.heim).abgewiesen();
            assert_eq!(lauf.protokoll(), ["Eingeben"]);

            let mut lauf = einrichten(vec![P("1111"), P("0417")], Gangzweck::Eintragen);
            let aufnahme = lauf.fahren(&ort.notiz, &ort.heim).offen();
            assert_eq!(
                lauf.protokoll(),
                ["Eingeben", "melden", "Eingeben", "merken"]
            );
            assert_eq!(aufnahme.ort.is_some(), mit_register);
            assert_eq!(aufnahme.schluessel, eigener);
        }
    }
}
