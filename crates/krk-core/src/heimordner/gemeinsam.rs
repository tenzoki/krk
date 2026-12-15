//! Die gemeinsame PIN jeder `secrets.txt`: das Pruefstueck, an dem sie geprueft
//! wird, und die zwei Entscheidungen beim Oeffnen (Schritt 2 des Plans
//! `261215-1945-plan-jede-secrets-txt-hinter-einer-gemeinsamen-pin.md`,
//! `## Approach`, Frage 1).
//!
//! # Das Pruefstueck
//!
//! Ob eine PIN die gemeinsame ist, laesst sich allein an etwas pruefen, das mit
//! ihr verschlossen ist. KRK haelt dafuer in seiner Ablage ein
//! [`Pruefstueck`]: einen leeren Text, ueber [`tresor::verschliessen`] mit dem
//! gemeinsamen Schluessel verschlossen, im Format von `secrets.txt`
//! (`261215-1945-woran-prueft-krk-die-gemeinsame-pin-aller-secrets-txt.md`,
//! Moeglichkeit 1). Es verraet keinen Eintrag, aber an ihm lassen sich die
//! zehntausend PINs durchprobieren wie an jeder `secrets.txt` selbst; `Debug`
//! zeigt seine Bytes deshalb nicht.
//!
//! **Jede Datei traegt Salz und Parameter des Pruefstuecks**, also oeffnet ein
//! abgeleiteter Schluessel alle; die Nonce bleibt je Sicherung zufaellig. Das
//! Dateiformat aendert sich dadurch nicht.
//!
//! # Zwei Fragen nacheinander
//!
//! 1. **Woran wird geprueft?** [`Bezug::bestimmen`] antwortet aus Pruefstueck
//!    und Notizordnerdatei, [`Bezug::blattform`] sagt, was der Nutzer gefragt
//!    wird.
//! 2. **Was folgt aus der Eingabe?** [`Bezug::fragen`] sagt, ob sie die
//!    gemeinsame ist, und [`oeffnungsfall`] stellt daneben die Frage, ob sie
//!    diese Datei oeffnet.
//!
//! **Beim Festlegen ([`Blattform::Festlegen`]) gibt es nichts zu fragen**: der
//! Rufer leitet mit [`tresor::neuer_schluessel`] ab, schreibt das Pruefstueck
//! und geht mit [`Gemeinsamkeit::Ja`] in [`oeffnungsfall`]; die festgelegte PIN
//! ist die gemeinsame.
//!
//! **Eine Datei im Klartext stellt allein die erste Frage**: mit
//! [`Gemeinsamkeit::Ja`] hat der Rufer den Schluessel, mit dem er sie
//! verschliesst. [`oeffnungsfall`] oeffnet sie nie, sondern weist sie ab.
//!
//! # Rein
//!
//! Dieses Modul liest keine Datei und keine Uhr. Die Bytes kommen vom Rufer, und
//! der ruft auf einem Arbeitsfaden, weil eine PIN je Salz eine Ableitung kostet.
//! Zufall braucht allein [`Pruefstueck::aus_schluessel`], fuer die Nonce.

use zeroize::Zeroizing;

use super::tresor::{
    self, Geoeffnet, KOPFLAENGE, Kopf, Kopfschaden, Oeffnungsfehler, Oeffnungsmittel, Pin,
    Schluessel, Tresorfehler,
};

/// Die Laenge eines Pruefstuecks in Byte: der Kopf und die 16 Byte Pruefwert
/// von Poly1305 ueber einen leeren Text.
pub const PRUEFSTUECKLAENGE: usize = KOPFLAENGE + 16;

/// Ein leerer Text, verschlossen mit dem gemeinsamen Schluessel.
///
/// **Der Kopf ist beim Bau geprueft**, auch der eines Pruefstuecks aus der
/// Ablage: [`Pruefstueck::aus_hex`] geht durch [`Kopf::lesen`] und damit durch
/// dieselben Grenzen wie eine `secrets.txt`. Ein veraenderter Kopf, der eine
/// Ableitung ueber Terabytes verlangte, wird nie zu einem Wert dieses Typs.
#[derive(Clone, PartialEq, Eq)]
pub struct Pruefstueck(Vec<u8>);

/// Warum ein Text kein Pruefstueck ist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pruefstueckschaden {
    /// Nicht genau [`PRUEFSTUECKLAENGE`] Byte, also kein verschlossener leerer
    /// Text.
    FalscheLaenge,
    /// Ein Zeichen, das keine Hexziffer ist.
    KeinHex,
    /// Der Kopf laesst sich nicht lesen.
    Kopf(Kopfschaden),
}

impl Pruefstueck {
    /// Baut das Pruefstueck zu einem Schluessel. Leitet nicht ab.
    pub fn aus_schluessel(schluessel: &Schluessel) -> Result<Pruefstueck, Tresorfehler> {
        tresor::verschliessen(b"", schluessel).map(Pruefstueck)
    }

    /// Liest die Form der Ablage, Gross- und Kleinschreibung der Ziffern
    /// gleichgueltig.
    pub fn aus_hex(text: &str) -> Result<Pruefstueck, Pruefstueckschaden> {
        if text.len() != 2 * PRUEFSTUECKLAENGE {
            return Err(Pruefstueckschaden::FalscheLaenge);
        }
        let ziffer = |zeichen: u8| char::from(zeichen).to_digit(16);
        let bytes = text
            .as_bytes()
            .chunks_exact(2)
            .map(|paar| {
                let wert = ziffer(paar[0])? * 16 + ziffer(paar[1])?;
                u8::try_from(wert).ok()
            })
            .collect::<Option<Vec<u8>>>()
            .ok_or(Pruefstueckschaden::KeinHex)?;
        Kopf::lesen(&bytes).map_err(Pruefstueckschaden::Kopf)?;
        Ok(Pruefstueck(bytes))
    }

    /// Die Form der Ablage: zwei kleine Hexziffern je Byte.
    #[must_use]
    pub fn als_hex(&self) -> String {
        self.0.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    /// Ob `schluessel` der gemeinsame ist. Kostet keine Ableitung; so wird ein
    /// gemerkter Schluessel geprueft, bevor er gilt.
    #[must_use]
    pub fn oeffnet_mit(&self, schluessel: &Schluessel) -> bool {
        tresor::oeffnen_mit(&self.0, schluessel).is_ok()
    }

    /// Der gemeinsame Schluessel, wenn `pin` die gemeinsame ist; sonst
    /// [`Oeffnungsfehler::PinFalschOderVeraendert`]. Kostet eine Ableitung.
    pub fn schluessel_aus(&self, pin: &Pin) -> Result<Schluessel, Oeffnungsfehler> {
        tresor::oeffnen(&self.0, pin).map(|geoeffnet| geoeffnet.schluessel)
    }
}

impl std::fmt::Debug for Pruefstueck {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Pruefstueck(<{} Byte>)", self.0.len())
    }
}

/// Was eine `secrets.txt` ihrem Anfang nach ist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dateilage {
    /// Null Bytes.
    Leer,
    /// Die Kennung fehlt.
    Klartext,
    /// Die Kennung steht da, auch vor einem beschaedigten Kopf: eine
    /// beschaedigte Datei gilt nie als Klartext und wird deshalb nie ein
    /// zweites Mal verschlossen.
    Chiffrat,
}

impl Dateilage {
    /// Entscheidet aus den ersten [`KOPFLAENGE`] Bytes; mehr schaden nicht, und
    /// weniger nur, wenn die Datei nicht mehr hat.
    ///
    /// **Eine Datei aus ein bis fuenf Zeichen, mit denen die Kennung beginnt
    /// (`K` bis `KRKSE`), gilt als abgeschnittenes Chiffrat** und nicht als
    /// Klartext. Zu unterscheiden ist das nicht, und zu bleibt sie auf der
    /// sicheren Seite.
    #[must_use]
    pub fn aus_anfang(anfang: &[u8]) -> Dateilage {
        if anfang.is_empty() {
            return Dateilage::Leer;
        }
        match Kopf::lesen(anfang) {
            Err(Kopfschaden::FalscheKennung) => Dateilage::Klartext,
            Ok(_)
            | Err(
                Kopfschaden::Abgeschnitten
                | Kopfschaden::UnbekannteVersion(_)
                | Kopfschaden::UnbekannteAbleitung(_)
                | Kopfschaden::UngueltigeParameter,
            ) => Dateilage::Chiffrat,
        }
    }
}

/// Was der Rufer an `secrets.txt` im Notizordner vorgefunden hat.
///
/// `Debug` zeigt den Inhalt nicht, denn er kann Klartext sein.
#[derive(Clone, PartialEq, Eq)]
pub enum Notizdateibefund {
    /// Es gibt sie nicht. **Das gilt nur, wenn der Ordner ueber dem Notizordner
    /// steht** und, bei einem Pfad unter `/Volumes` oder `/net`, auch dessen
    /// Laufwerk; sonst ist es [`Self::NichtErreichbar`], ebenso bei einem
    /// Verweis ohne Ziel. Gilt gar kein Notizordner und kein Schutzort, ist es
    /// dieser Wert. Im Zweifel ist es der andere: an diesem haengt, dass eine
    /// PIN festgelegt werden darf.
    Fehlt,
    /// Ihr Ordner oder ihr Laufwerk ist gerade nicht da.
    NichtErreichbar,
    /// Sie steht da und laesst sich nicht lesen; der Grund des Systems.
    NichtLesbar(String),
    /// Ihr Inhalt, **ganz** und nicht allein der Kopf: ist sie der Bezug, wird
    /// die PIN an ihr geprueft, und der Pruefwert geht ueber die ganze Datei.
    Gelesen(Zeroizing<Vec<u8>>),
}

impl std::fmt::Debug for Notizdateibefund {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Fehlt => f.write_str("Fehlt"),
            Self::NichtErreichbar => f.write_str("NichtErreichbar"),
            Self::NichtLesbar(grund) => f.debug_tuple("NichtLesbar").field(grund).finish(),
            Self::Gelesen(bytes) => write!(f, "Gelesen(<{} Byte>)", bytes.len()),
        }
    }
}

/// Warum sich nicht sagen laesst, welche PIN die gemeinsame ist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Bezugshindernis {
    /// [`Notizdateibefund::NichtErreichbar`].
    NichtErreichbar,
    /// [`Notizdateibefund::NichtLesbar`], mit dem Grund des Systems.
    NichtLesbar(String),
    /// Sie traegt die Kennung, und ihr Kopf laesst sich nicht lesen.
    KopfBeschaedigt(Kopfschaden),
}

/// Die verschlossene `secrets.txt` des Notizordners als Bezug, mit geprueftem
/// Kopf. Sie entsteht allein in [`Bezug::bestimmen`].
#[derive(Clone, PartialEq, Eq)]
pub struct Notizchiffrat(Vec<u8>);

impl std::fmt::Debug for Notizchiffrat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Notizchiffrat(<{} Byte>)", self.0.len())
    }
}

/// Woran geprueft wird, ob eine PIN die gemeinsame ist.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use = "ohne Bezug ist nicht entschieden, ob eine PIN eingegeben oder festgelegt wird"]
pub enum Bezug {
    /// Das Pruefstueck aus der Ablage.
    Pruefstueck(Pruefstueck),
    /// Die Datei im Notizordner, solange kein Pruefstueck steht; ihr Schluessel
    /// wird der gemeinsame.
    Notizdatei(Notizchiffrat),
    /// Es gibt noch keine gemeinsame PIN.
    Keiner,
    /// Es kann eine geben, und sie ist gerade nicht zu erfahren. **Festgelegt
    /// wird dann nichts**, sonst gaebe es zwei.
    Unbestimmt(Bezugshindernis),
}

/// Was der Nutzer zu einem [`Bezug`] gefragt wird.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Blattform<'a> {
    /// Die gemeinsame PIN eingeben.
    Eingeben,
    /// Die gemeinsame PIN festlegen, zweimal.
    Festlegen,
    /// Kein Blatt, sondern eine Abweisung mit diesem Grund.
    Abweisen(&'a Bezugshindernis),
}

/// Ob die Eingabe die gemeinsame PIN oder der gemeinsame Schluessel ist.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use = "traegt den gemeinsamen Schluessel"]
pub enum Gemeinsamkeit {
    /// Ja; der gemeinsame Schluessel.
    Ja(Schluessel),
    /// Nein.
    Nein,
}

/// Warum [`Bezug::fragen`] weder ja noch nein sagt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Bezugsabweisung {
    /// Es gibt noch keine gemeinsame PIN; sie ist festzulegen.
    ErstFestlegen,
    /// Der Bezug ist unbestimmt.
    Unbestimmt(Bezugshindernis),
    /// Das System versagte unter der Ableitung.
    System(Tresorfehler),
}

impl Bezug {
    /// Bestimmt den Bezug.
    ///
    /// | Pruefstueck | `secrets.txt` im Notizordner | Bezug |
    /// |---|---|---|
    /// | steht | beliebig | [`Bezug::Pruefstueck`] |
    /// | fehlt | Chiffrat mit gueltigem Kopf | [`Bezug::Notizdatei`] |
    /// | fehlt | fehlt, ist leer oder Klartext | [`Bezug::Keiner`] |
    /// | fehlt | nicht erreichbar, nicht lesbar, Kopf beschaedigt | [`Bezug::Unbestimmt`] |
    ///
    /// **`notizdatei` wird nur ohne Pruefstueck gerufen**: steht es, ist die
    /// Datei gleichgueltig, und ein haengendes Laufwerk unter dem Notizordner
    /// haelt das Oeffnen einer Datei anderswo nicht auf.
    pub fn bestimmen(
        pruefstueck: Option<Pruefstueck>,
        notizdatei: impl FnOnce() -> Notizdateibefund,
    ) -> Bezug {
        if let Some(pruefstueck) = pruefstueck {
            return Bezug::Pruefstueck(pruefstueck);
        }
        match notizdatei() {
            Notizdateibefund::Fehlt => Bezug::Keiner,
            Notizdateibefund::NichtErreichbar => {
                Bezug::Unbestimmt(Bezugshindernis::NichtErreichbar)
            }
            Notizdateibefund::NichtLesbar(grund) => {
                Bezug::Unbestimmt(Bezugshindernis::NichtLesbar(grund))
            }
            Notizdateibefund::Gelesen(mut bytes) => match Dateilage::aus_anfang(&bytes) {
                Dateilage::Leer | Dateilage::Klartext => Bezug::Keiner,
                Dateilage::Chiffrat => match Kopf::lesen(&bytes) {
                    Ok(_) => Bezug::Notizdatei(Notizchiffrat(std::mem::take(&mut *bytes))),
                    Err(schaden) => Bezug::Unbestimmt(Bezugshindernis::KopfBeschaedigt(schaden)),
                },
            },
        }
    }

    /// Was der Nutzer gefragt wird, solange kein gemerkter Schluessel gilt.
    #[must_use]
    pub fn blattform(&self) -> Blattform<'_> {
        match self {
            Bezug::Pruefstueck(_) | Bezug::Notizdatei(_) => Blattform::Eingeben,
            Bezug::Keiner => Blattform::Festlegen,
            Bezug::Unbestimmt(hindernis) => Blattform::Abweisen(hindernis),
        }
    }

    /// Ob nach einer Antwort [`Gemeinsamkeit::Ja`] erst noch ein Pruefstueck aus
    /// deren Schluessel in die Ablage gehoert.
    #[must_use]
    pub fn pruefstueck_fehlt(&self) -> bool {
        match self {
            Bezug::Pruefstueck(_) => false,
            Bezug::Notizdatei(_) | Bezug::Keiner | Bezug::Unbestimmt(_) => true,
        }
    }

    /// Ob das Mittel die gemeinsame PIN oder der gemeinsame Schluessel ist.
    ///
    /// **Ein gehaltener Schluessel gilt allein am Pruefstueck.** Steht keines,
    /// ist die Antwort an der Notizordnerdatei nein, ohne sie zu oeffnen: der
    /// gemerkte faellt dann, etwa nach dem Beiseitelegen der Registerdatei. Eine
    /// PIN kostet eine Ableitung, ein Schluessel keine.
    pub fn fragen(&self, mittel: &Oeffnungsmittel) -> Result<Gemeinsamkeit, Bezugsabweisung> {
        let geprueft = match (self, mittel) {
            (Bezug::Pruefstueck(pruefstueck), Oeffnungsmittel::Pin(pin)) => {
                pruefstueck.schluessel_aus(pin)
            }
            (Bezug::Pruefstueck(pruefstueck), Oeffnungsmittel::Schluessel(schluessel)) => {
                return Ok(if pruefstueck.oeffnet_mit(schluessel) {
                    Gemeinsamkeit::Ja(schluessel.clone())
                } else {
                    Gemeinsamkeit::Nein
                });
            }
            (Bezug::Notizdatei(datei), Oeffnungsmittel::Pin(pin)) => {
                tresor::oeffnen(&datei.0, pin).map(|geoeffnet| zerlegt(geoeffnet).1)
            }
            (Bezug::Notizdatei(_), Oeffnungsmittel::Schluessel(_)) => {
                return Ok(Gemeinsamkeit::Nein);
            }
            (Bezug::Keiner, Oeffnungsmittel::Pin(_) | Oeffnungsmittel::Schluessel(_)) => {
                return Err(Bezugsabweisung::ErstFestlegen);
            }
            (
                Bezug::Unbestimmt(hindernis),
                Oeffnungsmittel::Pin(_) | Oeffnungsmittel::Schluessel(_),
            ) => return Err(Bezugsabweisung::Unbestimmt(hindernis.clone())),
        };
        match geprueft {
            Ok(schluessel) => Ok(Gemeinsamkeit::Ja(schluessel)),
            Err(Oeffnungsfehler::PinFalschOderVeraendert) => Ok(Gemeinsamkeit::Nein),
            // Beide Bezuege tragen einen geprueften Kopf; kaeme der Fall doch,
            // ist der Bezug unbestimmt und keine PIN falsch.
            Err(Oeffnungsfehler::KopfBeschaedigt(schaden)) => Err(Bezugsabweisung::Unbestimmt(
                Bezugshindernis::KopfBeschaedigt(schaden),
            )),
            Err(Oeffnungsfehler::System(fehler)) => Err(Bezugsabweisung::System(fehler)),
        }
    }
}

/// Was beim Oeffnen einer `secrets.txt` folgt; entschieden in
/// [`oeffnungsfall`].
///
/// `Debug` zeigt den Klartext nicht, und er wird getilgt, wenn der Fall faellt.
/// Die zwei Faelle, die nachfragen, tragen keinen: solange ein Blatt steht,
/// haelt niemand den Inhalt, und gelesen wird danach neu.
#[must_use = "traegt den Klartext oder die naechste Frage; fallengelassen oeffnet sich nichts"]
pub enum Oeffnungsfall {
    /// Die Datei ist offen.
    Oeffnet {
        /// Ihr Inhalt; leer fuer eine leere Datei.
        klartext: Zeroizing<Vec<u8>>,
        /// Der gemeinsame Schluessel, mit dem jede Sicherung verschliesst.
        gemeinsamer: Schluessel,
        /// Der Schluessel, unter dem die Datei heute liegt, wenn es nicht der
        /// gemeinsame ist: sie ist gleich umzustellen. `None` heisst, es ist
        /// nichts umzustellen.
        umstellen_von: Option<Schluessel>,
    },
    /// Die Eingabe ist die gemeinsame, und die Datei liegt unter einer
    /// frueheren PIN: danach fragen, die Datei mit ihr ueber
    /// [`tresor::oeffnen`] oeffnen und auf `gemeinsamer` umstellen.
    FruehereErfragen {
        /// Der gemeinsame Schluessel.
        gemeinsamer: Schluessel,
    },
    /// Die Eingabe oeffnet die Datei und ist nicht die gemeinsame: nach der
    /// gemeinsamen fragen ([`Bezug::fragen`]) und umstellen.
    GemeinsameErfragen {
        /// Der Schluessel, unter dem die Datei heute liegt.
        umstellen_von: Schluessel,
    },
    /// Die Datei im Notizordner ist offen, unter einer PIN, die bis eben nicht
    /// die gemeinsame war: ihr Schluessel wird der gemeinsame, und der Rufer
    /// ersetzt das Pruefstueck.
    NotizordnerFuehrt {
        /// Ihr Inhalt.
        klartext: Zeroizing<Vec<u8>>,
        /// Ihr Schluessel, ab jetzt der gemeinsame.
        gemeinsamer: Schluessel,
    },
    /// Die Datei bleibt zu, und nichts wird geschrieben.
    Abgewiesen(Abweisungsgrund),
}

/// Warum [`oeffnungsfall`] abweist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Abweisungsgrund {
    /// Der gehaltene Schluessel gilt hier nicht: der Rufer verwirft ihn und
    /// fragt nach der PIN. Kein Satz fuer den Nutzer.
    SchluesselFaellt,
    /// Die Datei traegt Salz und Parameter des gemeinsamen Schluessels und
    /// oeffnet mit ihm nicht. An der PIN liegt es also nicht, und nach einer
    /// frueheren zu fragen hilft nicht.
    DateiVeraendert,
    /// Falsche PIN, beschaedigter Kopf oder ein Versagen des Systems; den Satz
    /// liefert [`Oeffnungsfehler::meldung`].
    Datei(Oeffnungsfehler),
}

impl std::fmt::Debug for Oeffnungsfall {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Oeffnet {
                klartext,
                gemeinsamer,
                umstellen_von,
            } => f
                .debug_struct("Oeffnet")
                .field("klartext", &format_args!("<{} Byte>", klartext.len()))
                .field("gemeinsamer", gemeinsamer)
                .field("umstellen_von", umstellen_von)
                .finish(),
            Self::FruehereErfragen { gemeinsamer } => f
                .debug_struct("FruehereErfragen")
                .field("gemeinsamer", gemeinsamer)
                .finish(),
            Self::GemeinsameErfragen { umstellen_von } => f
                .debug_struct("GemeinsameErfragen")
                .field("umstellen_von", umstellen_von)
                .finish(),
            Self::NotizordnerFuehrt {
                klartext,
                gemeinsamer,
            } => f
                .debug_struct("NotizordnerFuehrt")
                .field("klartext", &format_args!("<{} Byte>", klartext.len()))
                .field("gemeinsamer", gemeinsamer)
                .finish(),
            Self::Abgewiesen(grund) => f.debug_tuple("Abgewiesen").field(grund).finish(),
        }
    }
}

/// Was aus der Eingabe fuer diese Datei folgt.
///
/// | Eingabe ist die gemeinsame | oeffnet diese Datei | Folge |
/// |---|---|---|
/// | ja | ja | [`Oeffnungsfall::Oeffnet`] |
/// | ja | nein | [`Oeffnungsfall::FruehereErfragen`] |
/// | nein | ja | [`Oeffnungsfall::GemeinsameErfragen`], im Notizordner [`Oeffnungsfall::NotizordnerFuehrt`] |
/// | nein | nein | [`Oeffnungsfall::Abgewiesen`] |
///
/// Die erste Spalte kommt aus [`Bezug::fragen`] oder, beim Festlegen, als
/// [`Gemeinsamkeit::Ja`] mit dem neuen Schluessel. `datei` sind die ganzen
/// Bytes. `ist_notizdatei` sagt, ob es die Datei im Notizordner ist.
///
/// Neben den vier Zeilen stehen diese Regeln:
///
/// - **Eine leere Datei** bekommt den gemeinsamen Schluessel; eine andere PIN
///   wird abgewiesen, auch im Notizordner, denn eine leere Datei traegt keine,
///   mit der sie fuehren koennte.
/// - **Eine Datei im Klartext und ein beschaedigter Kopf** werden mit ihrem
///   [`Kopfschaden`] abgewiesen, ohne abzuleiten: keine PIN oeffnet sie, also
///   wird auch nach keiner gefragt.
/// - **Traegt die Datei Salz und Parameter des gemeinsamen Schluessels und
///   oeffnet nicht**, ist sie veraendert; eine fruehere PIN gibt es zu diesem
///   Salz nicht, weil jede Festlegung ein neues zieht.
/// - **Ein gehaltener Schluessel, der nicht der gemeinsame ist, faellt.** Der
///   gemeinsame faellt allein an der Datei im Notizordner, wenn er sie nicht
///   oeffnet: dann entscheidet die eingegebene PIN, ob sie fuehrt.
pub fn oeffnungsfall(
    gemeinsamkeit: Gemeinsamkeit,
    mittel: &Oeffnungsmittel,
    datei: &[u8],
    ist_notizdatei: bool,
) -> Oeffnungsfall {
    match gemeinsamkeit {
        Gemeinsamkeit::Ja(gemeinsamer) => {
            mit_dem_gemeinsamen(gemeinsamer, mittel, datei, ist_notizdatei)
        }
        Gemeinsamkeit::Nein => match mittel {
            Oeffnungsmittel::Schluessel(_) => {
                Oeffnungsfall::Abgewiesen(Abweisungsgrund::SchluesselFaellt)
            }
            Oeffnungsmittel::Pin(pin) => mit_fremder_pin(pin, datei, ist_notizdatei),
        },
    }
}

/// Die Zeilen 1 und 2 der Tabelle an [`oeffnungsfall`].
fn mit_dem_gemeinsamen(
    gemeinsamer: Schluessel,
    mittel: &Oeffnungsmittel,
    datei: &[u8],
    ist_notizdatei: bool,
) -> Oeffnungsfall {
    if datei.is_empty() {
        return Oeffnungsfall::Oeffnet {
            klartext: Zeroizing::new(Vec::new()),
            gemeinsamer,
            umstellen_von: None,
        };
    }
    let kopf = match Kopf::lesen(datei) {
        Ok(kopf) => kopf,
        Err(schaden) => {
            return Oeffnungsfall::Abgewiesen(Abweisungsgrund::Datei(
                Oeffnungsfehler::KopfBeschaedigt(schaden),
            ));
        }
    };
    let gleicher_schluessel = kopf.gehoert_zu(&gemeinsamer);
    let versuch = if gleicher_schluessel {
        tresor::oeffnen_mit(datei, &gemeinsamer).map(|klartext| (Zeroizing::new(klartext), None))
    } else {
        match mittel {
            Oeffnungsmittel::Pin(pin) => tresor::oeffnen(datei, pin).map(|geoeffnet| {
                let (klartext, schluessel) = zerlegt(geoeffnet);
                (klartext, Some(schluessel))
            }),
            // Ohne PIN laesst sich mit dem Salz der Datei nicht ableiten.
            Oeffnungsmittel::Schluessel(_) => Err(Oeffnungsfehler::PinFalschOderVeraendert),
        }
    };
    match versuch {
        Ok((klartext, umstellen_von)) => Oeffnungsfall::Oeffnet {
            klartext,
            gemeinsamer,
            umstellen_von,
        },
        Err(Oeffnungsfehler::PinFalschOderVeraendert) => {
            let schluessel_gehalten = match mittel {
                Oeffnungsmittel::Pin(_) => false,
                Oeffnungsmittel::Schluessel(_) => true,
            };
            if schluessel_gehalten && ist_notizdatei {
                Oeffnungsfall::Abgewiesen(Abweisungsgrund::SchluesselFaellt)
            } else if gleicher_schluessel {
                Oeffnungsfall::Abgewiesen(Abweisungsgrund::DateiVeraendert)
            } else {
                Oeffnungsfall::FruehereErfragen { gemeinsamer }
            }
        }
        Err(fehler @ (Oeffnungsfehler::KopfBeschaedigt(_) | Oeffnungsfehler::System(_))) => {
            Oeffnungsfall::Abgewiesen(Abweisungsgrund::Datei(fehler))
        }
    }
}

/// Die Zeilen 3 und 4 der Tabelle an [`oeffnungsfall`].
fn mit_fremder_pin(pin: &Pin, datei: &[u8], ist_notizdatei: bool) -> Oeffnungsfall {
    if datei.is_empty() {
        return Oeffnungsfall::Abgewiesen(Abweisungsgrund::Datei(
            Oeffnungsfehler::PinFalschOderVeraendert,
        ));
    }
    match tresor::oeffnen(datei, pin) {
        Ok(geoeffnet) => {
            let (klartext, schluessel) = zerlegt(geoeffnet);
            if ist_notizdatei {
                Oeffnungsfall::NotizordnerFuehrt {
                    klartext,
                    gemeinsamer: schluessel,
                }
            } else {
                Oeffnungsfall::GemeinsameErfragen {
                    umstellen_von: schluessel,
                }
            }
        }
        Err(fehler) => Oeffnungsfall::Abgewiesen(Abweisungsgrund::Datei(fehler)),
    }
}

/// Klartext und Schluessel einer geoeffneten Datei; der Klartext tilgt sich ab
/// hier beim Fallen, auch dort, wo ihn niemand braucht.
fn zerlegt(geoeffnet: Geoeffnet) -> (Zeroizing<Vec<u8>>, Schluessel) {
    (Zeroizing::new(geoeffnet.klartext), geoeffnet.schluessel)
}
