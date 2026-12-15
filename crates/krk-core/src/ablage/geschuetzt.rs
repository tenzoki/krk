//! `protected.toml`: woran KRK die gemeinsame PIN jeder `secrets.txt` prueft,
//! und wo die Dateien liegen, die unter ihr stehen (Schritt 3 des Plans
//! `261215-1945-plan-jede-secrets-txt-hinter-einer-gemeinsamen-pin.md`,
//! `## Approach`, Frage 4).
//!
//! ```toml
//! pruefstueck = "4b524b534543…"
//! orte = ["/Users/…/krkhome/secrets.txt", "/Volumes/Stick/secrets.txt"]
//! ```
//!
//! # Geaendert wird nur in einem Durchgang
//!
//! [`aendern`] liest, aendert und schreibt unter dem [`Zugang`] des Rufers, und
//! die Methoden, die etwas aendern, gibt es allein an dem `&mut Geschuetzt`, das
//! es hereinreicht. Zwei Instanzen von KRK verlieren so keinen Eintrag der
//! anderen. **Wer eine Aenderung an eine Bedingung knuepft, prueft sie im selben
//! Aufruf**: ob noch kein Pruefstueck steht, sagt
//! [`Geschuetzt::pruefstueck`] an dem frisch gelesenen Wert und kein frueher
//! gelesener.
//!
//! **Beim Start wird die Datei nicht gelesen**, sondern erst, wenn eine
//! `secrets.txt` aufgeht; die Zusage L4 ueber den Start bleibt davon unberuehrt.
//! Geschrieben wird sie nie von einem Arbeitsfaden.
//!
//! # Was aus einer Datei wird, die ihren Bestand nicht hergibt
//!
//! - **Sie fehlt**: kein Pruefstueck und keine Orte, ohne Meldung.
//! - **Sie ist beschaedigt**: der Ladeweg der Ablage legt sie beiseite und
//!   meldet es; die Orte kommen beim Oeffnen der Dateien zurueck.
//! - **Nur das Pruefstueck ist beschaedigt**: es gilt als keines, mit Meldung.
//!   Die Orte bleiben, und sein Text bleibt in der Datei, bis ein neues gesetzt
//!   wird.
//! - **Sie steht da und laesst sich nicht lesen**: [`Registerhindernis`] und
//!   nicht der leere Bestand. Ein leerer hiesse, dass es noch keine gemeinsame
//!   PIN gibt; KRK liesse dann eine zweite festlegen und ersetzte die Datei.
//!
//! # Das Pruefstueck steht in keiner Meldung
//!
//! An ihm lassen sich die zehntausend PINs durchprobieren. `Debug` zeigt
//! deshalb allein, ob es dasteht, und der Ladeweg gibt fuer diese Datei die
//! Meldung des TOML-Lesers nicht weiter, denn die zeigt die Zeile, an der er
//! haengt.
//!
//! **Kein `deny_unknown_fields`**, wie bei [`super::merker`]: ein Feld aus einer
//! spaeteren Fassung von KRK kostet das Pruefstueck nicht. Wie dort geht ein
//! solches Feld beim naechsten Schreiben verloren.

use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::{Datei, Grund, Zugang};
use crate::heimordner::gemeinsam::Pruefstueck;
use crate::sprache::{Text, satz};

/// Der Inhalt von `protected.toml`.
///
/// Wie er gelesen und geaendert wird, sagt der Modulkopf.
#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Geschuetzt {
    /// Das Pruefstueck als Hex, wie es in der Datei steht. Der Text und nicht
    /// der gepruefte Wert, damit ein beschaedigter die Orte nicht mitnimmt.
    #[serde(skip_serializing_if = "Option::is_none")]
    pruefstueck: Option<String>,
    /// Die aufgeloesten Pfade, jeder einmal. Das Feld steht immer in der Datei:
    /// eine ohne obersten Schluessel gilt als beschaedigt.
    orte: Vec<String>,
}

impl Geschuetzt {
    /// Das Pruefstueck der gemeinsamen PIN; `None`, wenn keines dasteht oder das
    /// dastehende beschaedigt ist.
    #[must_use]
    pub fn pruefstueck(&self) -> Option<Pruefstueck> {
        Pruefstueck::aus_hex(self.pruefstueck.as_deref()?).ok()
    }

    /// Die Orte, in der Reihenfolge ihrer Aufnahme.
    pub fn orte(&self) -> impl Iterator<Item = &Path> {
        self.orte.iter().map(Path::new)
    }

    /// Nimmt den Ort einer Datei auf, die unter dem gemeinsamen Schluessel
    /// geoeffnet oder geschrieben ist; ein schon gemerkter bleibt, wo er steht.
    ///
    /// `datei` ist der **aufgeloeste** Pfad, denn verglichen wird sein Text. Sein
    /// Name muss nicht `secrets.txt` sein: eine Verknuepfung dieses Namens kann
    /// auf jeden zeigen.
    pub fn ort_aufnehmen(&mut self, datei: &Path) -> Result<(), OrtKeinUtf8> {
        let ort = datei
            .to_str()
            .ok_or_else(|| OrtKeinUtf8(datei.to_owned()))?;
        if !self.orte.iter().any(|gemerkt| gemerkt == ort) {
            self.orte.push(ort.to_owned());
        }
        Ok(())
    }

    /// Vergisst diese Orte; einer, der nicht dasteht, stoert nicht.
    pub fn orte_austragen(&mut self, fehlende: &[PathBuf]) {
        self.orte
            .retain(|ort| !fehlende.iter().any(|fehlt| fehlt == Path::new(ort)));
    }

    /// Setzt das Pruefstueck, gleich was vorher dastand.
    pub fn pruefstueck_setzen(&mut self, neu: &Pruefstueck) {
        self.pruefstueck = Some(neu.als_hex());
    }

    /// Nimmt ein gesetztes Pruefstueck zurueck, wenn es noch das eigene ist.
    ///
    /// `erwartet` ist das, welches der Rufer gesetzt hat, `frueher` das davor;
    /// `None` heisst, dass keines dastand. `false` heisst, dass inzwischen ein
    /// anderes dasteht, etwa aus einer zweiten Instanz, und bleibt.
    #[must_use = "`false` heisst, dass ein fremdes Pruefstueck dasteht und gilt"]
    pub fn pruefstueck_zuruecksetzen(
        &mut self,
        erwartet: &Pruefstueck,
        frueher: Option<&Pruefstueck>,
    ) -> bool {
        if self.pruefstueck().as_ref() != Some(erwartet) {
            return false;
        }
        self.pruefstueck = frueher.map(Pruefstueck::als_hex);
        true
    }
}

impl std::fmt::Debug for Geschuetzt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let stand = match (&self.pruefstueck, self.pruefstueck()) {
            (None, _) => "keines",
            (Some(_), None) => "beschaedigt",
            (Some(_), Some(_)) => "steht",
        };
        f.debug_struct("Geschuetzt")
            .field("pruefstueck", &format_args!("<{stand}>"))
            .field("orte", &self.orte)
            .finish()
    }
}

/// Ein Ort, dessen Pfad kein UTF-8 ist und den TOML deshalb nicht tragen kann.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrtKeinUtf8(PathBuf);

impl OrtKeinUtf8 {
    /// Der Satz fuer den Nutzer.
    #[must_use]
    pub fn meldung(&self) -> String {
        satz(Text::GeschuetztOrtKeinUtf8, &[("pfad", &self.0.display())])
    }
}

/// Warum das Register nicht zugaenglich ist. In jedem Fall ist die Datei, was
/// sie vorher war.
///
/// Ein fehlender Ablageordner und eine nicht zu nehmende Schreibsperre stehen
/// nicht hier; die kennt der Rufer, bevor er einen [`Zugang`] hat.
#[derive(Debug)]
pub enum Registerhindernis {
    /// Die Datei steht da und laesst sich nicht lesen; der Grund des Systems.
    NichtLesbar(String),
    /// Das Schreiben ist gescheitert.
    NichtGeschrieben(io::Error),
}

/// Liest das Register.
///
/// Neben dem Wert steht der Satz fuer den Nutzer, wenn die Datei oder ihr
/// Pruefstueck beschaedigt ist.
pub fn laden(zugang: &Zugang<'_>) -> Result<(Geschuetzt, Option<String>), Registerhindernis> {
    let geladen = zugang.laden::<Geschuetzt>(Datei::Geschuetzt);
    if let Some(ersetzung) = &geladen.ersetzung {
        match &ersetzung.grund {
            Grund::NichtLesbar(befund) | Grund::NichtAnlegbar(befund) => {
                return Err(Registerhindernis::NichtLesbar(befund.clone()));
            }
            Grund::Beschaedigt(_) => {}
        }
    }
    let (wert, meldung) = geladen.mit_meldung();
    let beschaedigt = wert.pruefstueck.is_some() && wert.pruefstueck().is_none();
    let meldung = meldung.or_else(|| {
        beschaedigt.then(|| {
            satz(
                Text::GeschuetztPruefstueckBeschaedigt,
                &[("datei", &zugang.pfad(Datei::Geschuetzt).display())],
            )
        })
    });
    Ok((wert, meldung))
}

/// Liest das Register, reicht es `aenderung` herein und schreibt es, wenn es
/// danach ein anderes ist.
///
/// Zurueck kommen der Rueckgabewert von `aenderung` und der Satz aus [`laden`].
/// Laesst sich die Datei nicht lesen, laeuft `aenderung` nicht.
pub fn aendern<T>(
    zugang: &Zugang<'_>,
    aenderung: impl FnOnce(&mut Geschuetzt) -> T,
) -> Result<(T, Option<String>), Registerhindernis> {
    let (mut register, meldung) = laden(zugang)?;
    let vorher = register.clone();
    let ergebnis = aenderung(&mut register);
    if register != vorher {
        zugang
            .sichern(Datei::Geschuetzt, &register)
            .map_err(Registerhindernis::NichtGeschrieben)?;
    }
    Ok((ergebnis, meldung))
}
