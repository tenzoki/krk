//! Die Form der Eintraege in `tasks.txt` und im Klartext von `secrets.txt`, an
//! einer Stelle.
//!
//! Die Dateien stehen in einer Markdown-nahen Textform, die der Nutzer auch
//! ohne Sondereditor in jedem Textprogramm pflegen kann
//! (`260926-0007_*_in-welchem-format-stehen-notes-txt-und-tasks-txt.md`,
//! Moeglichkeit 1, mit den vier Regeln der Zweitlesung des Spec):
//!
//! - **Eine Aufgabe** ist eine Zeile `- [ ] <Text>`, erledigt `- [x] <Text>`.
//!   Gelesen wird grosszuegig ([`aufgabenzeile`]): `*` statt `-`, `[X]` statt
//!   `[x]` und eine Einrueckung davor gelten ebenso. Geschrieben wird eine
//!   Zeile allein dann neu, wenn eine Handlung sie beruehrt hat, und dann in der
//!   Grundform ([`aufgabe_in_grundform`]).
//! - **Ein Eintrag aus Themenzeile und Text** beginnt mit einer Themenzeile
//!   `## <Thema>` ([`ist_themenzeile`]); alles bis zur naechsten Themenzeile
//!   ist sein Text, auch Zeilen mit `#` und `###`. Leerzeilen an seinem Ende
//!   sind sein **Trenner** zum naechsten und nicht sein Text ([`Notiz`]).
//! - **Ein Geheimnis** im Klartext von `secrets.txt` ist ein solcher Eintrag,
//!   dessen Text mit bis zu vier **Feldzeilen** beginnt
//!   (`261016-0306_*_in-welcher-form-traegt-secrets-txt-sechs-felder-und-was-wird-aus-den-alten-eintraegen.md`,
//!   Moeglichkeit 1): `## <Name>`, darunter hoechstens je einmal `protocol:`,
//!   `address:`, `account:` und `password:`, alles danach sind die Notizen.
//!   Die Leseregel steht in [`geheimnisse`]; gelesen wird mit
//!   [`Notizen::lesen`], und die Handlungen dort rechnen ueber [`notizen`].
//!   **Ein Eintrag im frueheren Format ist ohne Umbau ein Geheimnis mit leeren
//!   Feldern**: das Thema ist der Name, der Text sind die Notizen. Er bekommt
//!   seine Grundform mit allen vier Feldzeilen erst, wenn eine Handlung eine
//!   seiner Zellen aendert, und Lesen und Schreiben ohne Handlung ergeben
//!   dieselben Bytes; beim Uebergang geht also nichts verloren, weil nichts
//!   geschrieben wird, das der Nutzer nicht beruehrt hat.
//! - **Eine Ueberschrift** in `tasks.txt` ist jede Zeile, deren erstes Zeichen
//!   `#` ist ([`ueberschriftzeile`]), gleich wie viele `#` folgen und ob ein
//!   Leerzeichen danach steht: `# Titel`, `## Backend` und `#notiz` sind es,
//!   ` # eingerueckt` ist es nicht. Sie ist **ein eigener Block und haengt nie
//!   an der Aufgabe darueber**, nach dem Entscheid des Nutzers vom 261202
//!   („wenn eine Zeile mit # beginnt, dann wollte sie fett gerendert werden
//!   (Header oder Comment Zeile)“, zum Defekt
//!   `261202-0609-verschieben-in-einer-fremden-tasks-txt-ordnet-unsichtbare-ueberschriften-und-unteraufgaben-um.md`).
//!   Die Tabelle zeigt sie als fette Zeile ohne Kaestchen, die Vorschau als
//!   fette Zeile; der Text ist die Zeile ohne die fuehrenden `#` und den
//!   Leerraum danach. Was die Handlungen mit ihr tun, steht unter „Handlungen“.
//!   In `secrets.txt` gilt diese Regel nicht: dort ist alles nach einer
//!   Themenzeile Text des Eintrags, auch `#` und `###`.
//! - **Eine fremde Zeile**, die keiner Eintragsform folgt, bleibt erhalten. In
//!   `tasks.txt` haengt sie am Block ueber ihr, einer Aufgabe oder einer
//!   Ueberschrift, und wandert mit ihm; nach einer Themenzeile ist alles Text
//!   des Eintrags. Was vor dem ersten Eintrag steht, ist der **Vorspann** und
//!   bleibt oben stehen. **Eine eingerueckte Aufgabe ist ein eigener Block**
//!   und kein Anhang ihrer Oberaufgabe: verschoben wird jede fuer sich.
//!
//! # Die Notizform ist die Form der Geheimnisse
//!
//! [`Notizen`], [`Notiz`] und das Modul [`notizen`] tragen ihren Namen aus der
//! Zeit, als `notes.txt` eine Eintragsdatei war. **Seit dem 261111 ist sie
//! gewoehnlicher Text, und die Form aus Themenzeile und Text hat allein einen
//! Nutzer, `secrets.txt`** (E4 des Plans
//! `261111-0852-plan-menue-navigation-und-notizordner-mit-minutes.md`, zweite
//! Klausel unter `## Stops when` des Spec
//! `261111-0809-spec-menue-navigation-und-notizordner-mit-minutes.md`): Tabelle
//! und Dateiformat der Geheimnisse brauchen keine `notes.txt`, wohl aber diese
//! Form. Die Namen sind geblieben, damit das Format der Geheimnisse und seine
//! Proben unberuehrt bleiben. Aus [`notizen`] ist gefallen, was allein die
//! Notiztabelle rief (das Hinzufuegen und das Aendern einer Notiz samt ihrer
//! Pruefung); geblieben ist, worueber [`geheimnisse`] rechnet.
//!
//! # Roh gehalten, roh zusammengesetzt
//!
//! [`Aufgaben::lesen`] und [`Notizen::lesen`] zerlegen einen Stand in Vorspann
//! und Bloecke, und jeder [`Block`] haelt seine Zeilen **so, wie sie in der
//! Datei stehen**, samt Zeilenumbruch. `schreiben` setzt sie unveraendert
//! zusammen. Lesen und Schreiben ergeben deshalb dieselben Bytes, gleich in
//! welcher grosszuegigen Schreibweise die Datei steht; eine Rueckuebersetzung
//! ueber eine Grundform gibt es auf diesem Weg nicht, und sie koennte deshalb
//! auch nichts verfaelschen.
//!
//! **Der fehlende Schlussumbruch gehoert dem Dateiende und nicht dem Block.**
//! Endet die Datei ohne `\n`, traegt die letzte Zeile keinen; wandert ihr Block
//! bei einer Handlung nach oben, bekommt er einen, und der neue letzte Block
//! verliert seinen. Eine Handlung aendert damit das Dateiende nicht.
//!
//! Kodierung und Zeilenende sind die Zusage des Editors: UTF-8 ohne
//! Bytefolgenmarke, Zeilenende `\n` (`text/datei.rs`, Modulkopf). Ein `\r` vor
//! dem Umbruch ist hier kein Trenner, sondern ein Zeichen der Zeile.
//!
//! # Handlungen
//!
//! Eine Handlung ist eine reine Funktion vom alten Stand auf einen
//! [`Neustand`]: sie rechnet, der Editor wendet an. Die fuenf an `tasks.txt`
//! stehen in [`aufgaben`], die vier am Klartext von `secrets.txt` in
//! [`geheimnisse`], dort neben der Suche eines Eintrags nach seinem Namen; was
//! sie an der Form aus Themenzeile und Text teilen, steht in [`notizen`].
//!
//! **Eine Handlung schreibt allein die Zeilen neu, die sie beruehrt**, und die
//! in der Grundform: Abhaken und Textaendern ersetzen die Kopfzeile ihres
//! Blocks, Hinzufuegen haengt einen Eintrag an, Loeschen nimmt eine
//! Aufgabenzeile oder einen ganzen Eintrag weg, Verschieben schreibt gar keine
//! Zeile neu. Jede andere Zeile bleibt Byte fuer Byte, und fuer das Dateiende
//! gilt die Regel aus dem vorigen Abschnitt.
//!
//! **Eine Ueberschrift ist ein Eintrag wie eine Aufgabe, ausser beim
//! Abhaken.** Sie zaehlt als Stelle mit, laesst sich im Text aendern, loeschen
//! und verschieben, und eine Aufgabe, die ueber sie hinweg wandert, wechselt
//! damit in den naechsten Abschnitt: aus `## Backend / a / b / ## Frontend / c`
//! wird mit „b nach unten“ `## Backend / a / ## Frontend / b / c`. Abhaken
//! liefert fuer sie `None`, also keinen Umbau; ein Kaestchen hat sie nicht.
//! Textaendern schreibt ihre Marke aus `#` und den Leerraum danach so, wie sie
//! dastanden ([`ueberschrift_mit_text`]), und allein den Text neu.
//!
//! **Keine Handlung liefert einen Neustand, der nichts aendert.** `None` heisst
//! bei jeder: es gibt nichts zu tun, weil der Eintrag fehlt, am Rand steht oder
//! schon den verlangten Text traegt. Der Editor legt fuer `None` keinen Umbau
//! und damit keine Handlung auf den Rueckgaengigstapel. Eine unzulaessige
//! Eingabe ist davon getrennt eine [`Abweisung`].

use crate::sprache::{Text, text};

/// Die Zeilenmarke einer Themenzeile.
const THEMENMARKE: &str = "## ";

/// Die Grundform einer offenen Aufgabe, bis vor den Text.
pub const GRUNDFORM_OFFEN: &str = "- [ ] ";

/// Die Grundform einer erledigten Aufgabe, bis vor den Text.
pub const GRUNDFORM_ERLEDIGT: &str = "- [x] ";

/// Ob die Zeile einen Eintrag aus Themenzeile und Text eroeffnet: sie beginnt
/// mit `## `.
///
/// `## ` und nicht `# `, damit eine Zeile `# …` als Ueberschrift der ganzen
/// Datei frei bleibt und im Text eines Eintrags `#` und `###` stehen duerfen. Die Zeile
/// darf ihren Umbruch tragen; er aendert die Antwort nicht.
pub fn ist_themenzeile(zeile: &str) -> bool {
    zeile.starts_with(THEMENMARKE)
}

/// Eine als Aufgabe gelesene Zeile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Aufgabenzeile<'a> {
    /// Ob das Kaestchen `[x]` oder `[X]` traegt.
    pub erledigt: bool,
    /// Der Text nach dem Kaestchen, ohne den einen Trenner davor und ohne
    /// Zeilenumbruch.
    pub text: &'a str,
}

/// Die Zeile als Aufgabe gelesen, oder `None`, wenn sie keine ist.
///
/// Grosszuegig: vor der Marke darf Einrueckung aus Leerzeichen und Tabulatoren
/// stehen, die Marke ist `-` oder `*`, danach folgt mindestens ein Leerzeichen
/// oder Tabulator, dann `[ ]`, `[x]` oder `[X]`. Nach dem Kaestchen endet die
/// Zeile, oder es folgt ein Leerzeichen und der Text. `- [ ]x` ist keine
/// Aufgabe, `- [ ]` eine mit leerem Text.
pub fn aufgabenzeile(zeile: &str) -> Option<Aufgabenzeile<'_>> {
    let zeile = zeile.strip_suffix('\n').unwrap_or(zeile);
    let rest = zeile.trim_start_matches([' ', '\t']);
    let rest = rest.strip_prefix(['-', '*'])?;
    let ohne_trenner = rest.trim_start_matches([' ', '\t']);
    if ohne_trenner.len() == rest.len() {
        return None;
    }
    let (erledigt, rest) = if let Some(rest) = ohne_trenner.strip_prefix("[ ]") {
        (false, rest)
    } else {
        let rest = ohne_trenner
            .strip_prefix("[x]")
            .or_else(|| ohne_trenner.strip_prefix("[X]"))?;
        (true, rest)
    };
    let text = if rest.is_empty() {
        rest
    } else {
        rest.strip_prefix(' ')?
    };
    Some(Aufgabenzeile { erledigt, text })
}

/// Eine als Ueberschrift gelesene Zeile von `tasks.txt`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ueberschriftzeile<'a> {
    /// Die fuehrenden `#` samt dem Leerraum danach, so wie sie dastehen.
    pub marke: &'a str,
    /// Der Text nach der Marke, ohne Zeilenumbruch.
    pub text: &'a str,
}

/// Die Zeile als Ueberschrift gelesen, oder `None`, wenn ihr erstes Zeichen
/// kein `#` ist.
///
/// Die Marke sind alle fuehrenden `#` und der Leerraum aus Leerzeichen und
/// Tabulatoren danach; der Text ist der Rest ohne Zeilenumbruch. Eine Zeile
/// `#` allein ist eine Ueberschrift mit leerem Text. Eine Aufgabenzeile ist
/// nie zugleich eine Ueberschrift, denn sie beginnt mit Leerraum, `-` oder `*`.
pub fn ueberschriftzeile(zeile: &str) -> Option<Ueberschriftzeile<'_>> {
    if !zeile.starts_with('#') {
        return None;
    }
    let zeile = zeile.strip_suffix('\n').unwrap_or(zeile);
    let ohne_rauten = zeile.trim_start_matches('#');
    let text = ohne_rauten.trim_start_matches([' ', '\t']);
    Some(Ueberschriftzeile {
        marke: &zeile[..zeile.len() - text.len()],
        text,
    })
}

/// Die Ueberschrift mit der Marke `marke` und dem Text `text`, ohne
/// Zeilenumbruch; die Form, in der Textaendern eine Ueberschrift schreibt.
///
/// Die Marke bleibt, wie sie dastand. Endet sie ohne Leerraum, kommt ein
/// Leerzeichen dazwischen, wenn der neue Text sonst nicht als dieser Text
/// zurueckgelesen wuerde (er beginnt mit `#`, Leerzeichen oder Tabulator) oder
/// wenn die alte Zeile keinen Text trug; aus `#notiz` wird so `#neu`, aus `#`
/// aber `# neu`. Ein leerer Text laesst allein die Rauten stehen.
pub fn ueberschrift_mit_text(marke: &str, alter_text: &str, text: &str) -> String {
    let rauten = marke.trim_end_matches([' ', '\t']);
    if text.is_empty() {
        return rauten.to_owned();
    }
    let trenner = &marke[rauten.len()..];
    let braucht_leerzeichen =
        trenner.is_empty() && (alter_text.is_empty() || text.starts_with(['#', ' ', '\t']));
    if braucht_leerzeichen {
        format!("{rauten} {text}")
    } else {
        format!("{marke}{text}")
    }
}

/// Die Kopfzeile eines Blocks von `tasks.txt`: eine Aufgabe oder eine
/// Ueberschrift.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kopfzeile<'a> {
    /// Eine Zeile `- [ ] …` in einer ihrer grosszuegigen Formen.
    Aufgabe(Aufgabenzeile<'a>),
    /// Eine Zeile, deren erstes Zeichen `#` ist.
    Ueberschrift(Ueberschriftzeile<'a>),
}

/// Die Zeile als Kopfzeile eines Blocks von `tasks.txt` gelesen, oder `None`,
/// wenn sie keinen Block eroeffnet, sondern am Block darueber haengt.
///
/// **Die eine Frage, an der die Zerlegung von `tasks.txt` haengt**: was hier
/// `Some` ist, eroeffnet in [`Aufgaben::lesen`] einen Block, und jede Handlung
/// in [`aufgaben`] liest dieselbe Kopfzeile ueber dieselbe Funktion.
pub fn kopfzeile(zeile: &str) -> Option<Kopfzeile<'_>> {
    if let Some(ueberschrift) = ueberschriftzeile(zeile) {
        return Some(Kopfzeile::Ueberschrift(ueberschrift));
    }
    aufgabenzeile(zeile).map(Kopfzeile::Aufgabe)
}

/// Eine Aufgabe in der Grundform, ohne Zeilenumbruch.
///
/// Das ist die Form, in der eine Handlung eine Zeile schreibt, die sie
/// beruehrt hat; jede andere Zeile bleibt roh.
pub fn aufgabe_in_grundform(erledigt: bool, text: &str) -> String {
    let marke = if erledigt {
        GRUNDFORM_ERLEDIGT
    } else {
        GRUNDFORM_OFFEN
    };
    format!("{marke}{text}")
}

/// Ein Eintrag mit seinen Zeilen, roh und samt Umbruch.
///
/// Die erste Zeile ist die Kopfzeile: in `tasks.txt` die Aufgabenzeile oder
/// die Ueberschrift ([`kopfzeile`]), im Klartext von `secrets.txt` die
/// Themenzeile. Die uebrigen sind in `tasks.txt` die fremden Zeilen, die an
/// der Kopfzeile haengen, im Klartext von `secrets.txt` der Text des Eintrags.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block<'a> {
    zeilen: Vec<&'a str>,
}

impl<'a> Block<'a> {
    /// Die Kopfzeile, roh und samt Umbruch, wenn sie einen traegt.
    pub fn kopf(&self) -> &'a str {
        self.zeilen[0]
    }

    /// Die Zeilen nach der Kopfzeile, roh.
    pub fn anhang(&self) -> &[&'a str] {
        &self.zeilen[1..]
    }

    /// Alle Zeilen des Blocks, roh, die Kopfzeile zuerst.
    pub fn zeilen(&self) -> &[&'a str] {
        &self.zeilen
    }
}

/// Ein Stand in Vorspann und Bloecke zerlegt; die gemeinsame Mechanik von
/// [`Aufgaben`] und [`Notizen`], die sich allein in der Frage unterscheiden,
/// welche Zeile einen Block eroeffnet.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Zerlegung<'a> {
    vorspann: Vec<&'a str>,
    bloecke: Vec<Block<'a>>,
}

impl<'a> Zerlegung<'a> {
    fn lesen(stand: &'a str, eroeffnet: fn(&str) -> bool) -> Self {
        let mut vorspann = Vec::new();
        let mut bloecke: Vec<Block<'a>> = Vec::new();
        for zeile in stand.split_inclusive('\n') {
            if eroeffnet(zeile) {
                bloecke.push(Block {
                    zeilen: vec![zeile],
                });
            } else if let Some(letzter) = bloecke.last_mut() {
                letzter.zeilen.push(zeile);
            } else {
                vorspann.push(zeile);
            }
        }
        Self { vorspann, bloecke }
    }

    /// Die Zeilen unveraendert hintereinander.
    fn schreiben(&self) -> String {
        self.vorspann
            .iter()
            .chain(self.bloecke.iter().flat_map(|block| block.zeilen.iter()))
            .copied()
            .collect()
    }

    /// Die Bloecke in der genannten Reihenfolge, hinter dem Vorspann, mit dem
    /// Dateiende des urspruenglichen Standes.
    ///
    /// Jeder Block, der nicht zuletzt steht, endet auf `\n`; endete der alte
    /// Stand ohne, endet der neue ebenso ohne. Das ist die Regel „der fehlende
    /// Schlussumbruch gehoert dem Dateiende" aus dem Modulkopf.
    fn in_reihenfolge(&self, reihenfolge: &[usize], stand: &str) -> String {
        let mut text: String = self.vorspann.concat();
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        for &stelle in reihenfolge {
            text.push_str(&self.bloecke[stelle].zeilen.concat());
            if !text.ends_with('\n') {
                text.push('\n');
            }
        }
        dateiende_angleichen(&mut text, stand);
        text
    }

    /// Der Stand mit ersetzter oder entfernter Kopfzeile des Blocks an
    /// `stelle`; jede andere Zeile bleibt, wie sie war.
    ///
    /// `Some(zeile)` ersetzt die Kopfzeile durch `zeile`, ohne Umbruch
    /// uebergeben; sie bekommt den Umbruch, den die alte trug, so dass das
    /// Dateiende bleibt. `None` entfernt die Kopfzeile, und ihr Anhang haengt
    /// danach am Block darueber oder am Vorspann.
    fn mit_kopfzeile(&self, stelle: usize, zeile: Option<&str>, stand: &str) -> String {
        let mut text: String = self.vorspann.concat();
        for (nummer, block) in self.bloecke.iter().enumerate() {
            if nummer != stelle {
                text.push_str(&block.zeilen.concat());
                continue;
            }
            if let Some(zeile) = zeile {
                text.push_str(zeile);
                if block.kopf().ends_with('\n') {
                    text.push('\n');
                }
            }
            text.push_str(&block.anhang().concat());
        }
        dateiende_angleichen(&mut text, stand);
        text
    }

    /// Der Stand, in dem der Block an `stelle` durch `ersatz` ersetzt ist;
    /// `None` entfernt ihn ganz. Jeder andere Block und der Vorspann bleiben
    /// roh.
    ///
    /// `ersatz` endet auf `\n`; steht der Block zuletzt und endete der alte
    /// Stand ohne, nimmt [`dateiende_angleichen`] den Umbruch wieder weg.
    fn mit_block(&self, stelle: usize, ersatz: Option<&str>, stand: &str) -> String {
        let mut text: String = self.vorspann.concat();
        for (nummer, block) in self.bloecke.iter().enumerate() {
            if nummer != stelle {
                text.push_str(&block.zeilen.concat());
            } else if let Some(ersatz) = ersatz {
                text.push_str(ersatz);
            }
        }
        dateiende_angleichen(&mut text, stand);
        text
    }

    /// Tauscht den Block an `index` mit seinem Nachbarn in `richtung`; die
    /// eine Mechanik hinter [`aufgaben::verschieben`] und
    /// [`notizen::verschieben`].
    fn verschoben(&self, index: usize, richtung: Richtung, stand: &str) -> Option<Neustand> {
        let anzahl = self.bloecke.len();
        if index >= anzahl {
            return None;
        }
        let ziel = match richtung {
            Richtung::Hoch => index.checked_sub(1)?,
            Richtung::Runter if index + 1 < anzahl => index + 1,
            Richtung::Runter => return None,
        };
        let mut reihenfolge: Vec<usize> = (0..anzahl).collect();
        reihenfolge.swap(index, ziel);
        Some(Neustand {
            text: self.in_reihenfolge(&reihenfolge, stand),
            auswahl: Some(ziel),
        })
    }
}

/// Die Auswahl nach dem Loeschen des Eintrags an `index` aus `anzahl`
/// Eintraegen: der nachrueckende, sonst der davor, sonst keiner.
fn auswahl_nach_loeschen(index: usize, anzahl: usize) -> Option<usize> {
    if index + 1 < anzahl {
        Some(index)
    } else {
        index.checked_sub(1)
    }
}

/// Nimmt dem neuen Text den Schlussumbruch, wenn der alte Stand ohne endete.
///
/// Das ist die eine Stelle, an der die Regel „der fehlende Schlussumbruch
/// gehoert dem Dateiende" aus dem Modulkopf durchgesetzt wird. Einen fehlenden
/// Umbruch ergaenzt sie nie: endete der alte Stand mit einem, endet jede
/// Zusammensetzung aus seinen Zeilen ohnehin mit einem.
fn dateiende_angleichen(text: &mut String, stand: &str) {
    if !stand.ends_with('\n') && text.ends_with('\n') {
        let _ = text.pop();
    }
}

/// Der Inhalt von `tasks.txt`, zerlegt in Vorspann und Aufgaben.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aufgaben<'a> {
    zerlegung: Zerlegung<'a>,
}

impl<'a> Aufgaben<'a> {
    /// Zerlegt einen Stand: jede Aufgabenzeile und jede Ueberschrift
    /// eroeffnet einen Block ([`kopfzeile`]), jede andere Zeile haengt am Block
    /// darueber oder, vor dem ersten, am Vorspann.
    pub fn lesen(stand: &'a str) -> Self {
        Self {
            zerlegung: Zerlegung::lesen(stand, |zeile| kopfzeile(zeile).is_some()),
        }
    }

    /// Die Zeilen vor dem ersten Block, roh.
    pub fn vorspann(&self) -> &[&'a str] {
        &self.zerlegung.vorspann
    }

    /// Die Aufgaben und Ueberschriften in der Reihenfolge der Datei.
    pub fn bloecke(&self) -> &[Block<'a>] {
        &self.zerlegung.bloecke
    }

    /// Der Stand, aus dem gelesen wurde, Byte fuer Byte.
    pub fn schreiben(&self) -> String {
        self.zerlegung.schreiben()
    }
}

/// Ein Stand aus Eintraegen mit Themenzeile und Text, zerlegt in Vorspann und
/// Eintraege; seit dem 261111 allein der Klartext von `secrets.txt`
/// (Modulkopf, „Die Notizform ist die Form der Geheimnisse“).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notizen<'a> {
    zerlegung: Zerlegung<'a>,
}

impl<'a> Notizen<'a> {
    /// Zerlegt einen Stand: jede Themenzeile eroeffnet einen Block, alles
    /// danach bis zur naechsten ist Text des Eintrags, alles davor Vorspann.
    pub fn lesen(stand: &'a str) -> Self {
        Self {
            zerlegung: Zerlegung::lesen(stand, ist_themenzeile),
        }
    }

    /// Die Zeilen vor der ersten Themenzeile, roh.
    pub fn vorspann(&self) -> &[&'a str] {
        &self.zerlegung.vorspann
    }

    /// Die Eintraege in der Reihenfolge der Datei.
    pub fn bloecke(&self) -> &[Block<'a>] {
        &self.zerlegung.bloecke
    }

    /// Der Stand, aus dem gelesen wurde, Byte fuer Byte.
    pub fn schreiben(&self) -> String {
        self.zerlegung.schreiben()
    }

    /// Der Eintrag an `index` mit Thema und Text, oder `None`, wenn es ihn
    /// nicht gibt.
    pub fn notiz(&self, index: usize) -> Option<Notiz<'a>> {
        let block = self.bloecke().get(index)?;
        let kopf = block.kopf();
        let thema = kopf.strip_suffix('\n').unwrap_or(kopf);
        let thema = thema.strip_prefix(THEMENMARKE)?;
        let (textzeilen, _) = text_und_trenner(block.anhang());
        let mut text = textzeilen.concat();
        if text.ends_with('\n') {
            let _ = text.pop();
        }
        Some(Notiz { thema, text })
    }
}

/// Ein Eintrag aus Thema und Text, ohne die Feldzeilen eines Geheimnisses zu
/// deuten.
///
/// **Der Text ist der Anhang der Themenzeile ohne seinen Trenner**: die
/// Leerzeilen am Ende des Blocks trennen den Eintrag vom naechsten und
/// gehoeren nicht in die Zelle, sonst zeigte jeder von Hand mit Abstand
/// geschriebene Eintrag eine leere Zeile am Ende. Der Schlussumbruch der letzten
/// Textzeile gehoert ebenso nicht dazu. Leerzeilen **im** Text, zwischen zwei
/// Absaetzen, sind Text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notiz<'a> {
    /// Das Thema, ohne `## ` davor und ohne Zeilenumbruch.
    pub thema: &'a str,
    /// Der Text, Zeilen durch `\n` getrennt, ohne Schlussumbruch.
    pub text: String,
}

/// Die Zeilen nach einer Themenzeile, geteilt in Textzeilen und Trenner: der
/// Trenner ist die laengste Folge von Leerzeilen (`\n` allein) am Ende.
fn text_und_trenner<'b, 'a>(anhang: &'b [&'a str]) -> (&'b [&'a str], &'b [&'a str]) {
    let trenner = anhang
        .iter()
        .rev()
        .take_while(|zeile| **zeile == "\n")
        .count();
    anhang.split_at(anhang.len() - trenner)
}

/// Das Ergebnis einer Handlung: der neue Text und der Eintrag, der danach
/// gewaehlt sein soll.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use = "ein Neustand ist die ganze Wirkung einer Handlung; fallengelassen ist sie nie geschehen"]
pub struct Neustand {
    /// Der ganze neue Inhalt der Datei.
    pub text: String,
    /// Die Stelle des Eintrags, der nach der Handlung gewaehlt ist, gezaehlt
    /// ueber die Bloecke ohne den Vorspann.
    pub auswahl: Option<usize>,
}

/// Wohin ein Eintrag wandert.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Richtung {
    /// Eine Stelle nach oben, zum Dateianfang hin.
    Hoch,
    /// Eine Stelle nach unten, zum Dateiende hin.
    Runter,
}

/// Warum eine Handlung eine Eingabe nicht annimmt.
///
/// Eine Abweisung laesst den Stand, wie er ist; der Editor laesst die Zelle in
/// Bearbeitung und schreibt [`Abweisung::meldung`] in die Statuszeile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Abweisung {
    /// Der Text einer Aufgabe traegt einen Zeilenumbruch. Eine Aufgabe ist eine
    /// Zeile; der Rest hinter dem Umbruch waere eine fremde Zeile oder eine
    /// zweite Aufgabe, und keins von beiden hat der Nutzer verlangt.
    UmbruchImAufgabentext,
    /// Name, Protokoll, Adresse, Konto oder Passwort eines Geheimnisses
    /// traegt einen Zeilenumbruch (`\n` oder `\r`). Jedes dieser fuenf Felder
    /// ist eine Zeile der Datei; was hinter dem Umbruch stuende, laese sich als
    /// Notiz oder als naechstes Feld zurueck.
    UmbruchImGeheimnisfeld,
    /// Eine Zeile in den Notizen eines Geheimnisses beginnt mit `## `
    /// ([`ist_themenzeile`]). In der Datei eroeffnete sie einen zweiten
    /// Eintrag und teilte den einen, den der Nutzer bearbeitet; abgewiesen und
    /// nicht umgeschrieben
    /// (`260926-0007_*_in-welchem-format-stehen-notes-txt-und-tasks-txt.md`).
    KopfzeileInGeheimnisnotizen,
}

impl Abweisung {
    /// Der Grund im Wortlaut der Statuszeile; der Wortlaut steht in der
    /// Sprachtabelle (`crate::sprache`), hier je Wert sein Schluessel.
    pub fn meldung(self) -> &'static str {
        match self {
            Self::UmbruchImAufgabentext => text(Text::AbweisungUmbruchImAufgabentext),
            Self::UmbruchImGeheimnisfeld => text(Text::AbweisungUmbruchImGeheimnisfeld),
            Self::KopfzeileInGeheimnisnotizen => text(Text::AbweisungKopfzeileInGeheimnisnotizen),
        }
    }
}

/// Die Handlungen an `tasks.txt`.
///
/// `index` zaehlt jeweils ueber die Bloecke ohne den Vorspann, Aufgaben und
/// Ueberschriften zusammen, wie [`Aufgaben::bloecke`] und
/// [`Neustand::auswahl`]; was eine Handlung an einer Ueberschrift tut, sagt
/// der Modulkopf unter „Handlungen“.
pub mod aufgaben {
    use super::{
        Abweisung, Aufgaben, Kopfzeile, Neustand, Richtung, aufgabe_in_grundform,
        auswahl_nach_loeschen, kopfzeile, ueberschrift_mit_text,
    };

    /// Weist einen Aufgabentext ab, der keine Zeile ist.
    fn text_pruefen(text: &str) -> Result<(), Abweisung> {
        if text.contains('\n') {
            Err(Abweisung::UmbruchImAufgabentext)
        } else {
            Ok(())
        }
    }

    /// Haengt eine offene Aufgabe mit `text` ans Ende der Datei; sie ist danach
    /// gewaehlt.
    ///
    /// Endet die Datei ohne Umbruch, bekommt ihre letzte Zeile einen, und die
    /// neue Aufgabe endet ohne: das Dateiende bleibt (Modulkopf). Eine leere
    /// Datei hat kein Dateiende zu wahren und bekommt die Zeile samt Umbruch,
    /// wie jede Zeile, die ein Textprogramm schreibt. Ein leerer Text ist
    /// zulaessig; der Editor legt so eine Aufgabe an, deren Text der Nutzer
    /// danach tippt.
    #[must_use = "der Neustand ist die ganze Wirkung; fallengelassen ist nichts hinzugefuegt"]
    pub fn hinzufuegen(stand: &str, text: &str) -> Result<Neustand, Abweisung> {
        text_pruefen(text)?;
        let anzahl = Aufgaben::lesen(stand).bloecke().len();
        let mut neu = String::with_capacity(stand.len() + text.len() + 8);
        neu.push_str(stand);
        let schluss = stand.is_empty() || stand.ends_with('\n');
        if !schluss {
            neu.push('\n');
        }
        neu.push_str(&aufgabe_in_grundform(false, text));
        if schluss {
            neu.push('\n');
        }
        Ok(Neustand {
            text: neu,
            auswahl: Some(anzahl),
        })
    }

    /// Ersetzt den Text der Aufgabe an `index` und laesst ihren Erledigt-Zustand.
    ///
    /// Die Aufgabenzeile wird in der Grundform geschrieben, ihre fremden Zeilen
    /// und jede andere Zeile bleiben. Steht an `index` eine Ueberschrift,
    /// bleibt ihre Marke, und allein der Text wird neu geschrieben
    /// ([`ueberschrift_mit_text`]). `Ok(None)`, wenn es den Eintrag nicht
    /// gibt oder er den Text schon traegt: eine Zelle, die ohne Aenderung
    /// verlassen wird, schreibt ihre Zeile deshalb nicht in die Grundform um.
    #[must_use = "der Neustand ist die ganze Wirkung; fallengelassen ist nichts geaendert"]
    pub fn text_aendern(
        stand: &str,
        index: usize,
        text: &str,
    ) -> Result<Option<Neustand>, Abweisung> {
        text_pruefen(text)?;
        let aufgaben = Aufgaben::lesen(stand);
        let Some(alt) = gelesen(&aufgaben, index) else {
            return Ok(None);
        };
        let zeile = match alt {
            Kopfzeile::Aufgabe(aufgabe) if aufgabe.text != text => {
                aufgabe_in_grundform(aufgabe.erledigt, text)
            }
            Kopfzeile::Ueberschrift(ueberschrift) if ueberschrift.text != text => {
                ueberschrift_mit_text(ueberschrift.marke, ueberschrift.text, text)
            }
            Kopfzeile::Aufgabe(_) | Kopfzeile::Ueberschrift(_) => return Ok(None),
        };
        Ok(Some(Neustand {
            text: aufgaben.zerlegung.mit_kopfzeile(index, Some(&zeile), stand),
            auswahl: Some(index),
        }))
    }

    /// Hakt die Aufgabe an `index` ab oder oeffnet sie wieder.
    ///
    /// Geschrieben wird allein ihre Zeile, in der Grundform; die Aufgabe bleibt
    /// an ihrer Stelle. `None`, wenn es die Aufgabe nicht gibt oder an `index`
    /// eine Ueberschrift steht, die kein Kaestchen hat.
    #[must_use = "der Neustand ist die ganze Wirkung; fallengelassen ist nichts abgehakt"]
    pub fn abhaken(stand: &str, index: usize) -> Option<Neustand> {
        let aufgaben = Aufgaben::lesen(stand);
        let Kopfzeile::Aufgabe(alt) = gelesen(&aufgaben, index)? else {
            return None;
        };
        Some(Neustand {
            text: aufgaben.zerlegung.mit_kopfzeile(
                index,
                Some(&aufgabe_in_grundform(!alt.erledigt, alt.text)),
                stand,
            ),
            auswahl: Some(index),
        })
    }

    /// Entfernt die Aufgabenzeile oder Ueberschrift an `index`.
    ///
    /// **Allein die Kopfzeile**: ihre fremden Zeilen bleiben stehen und
    /// haengen danach an der Aufgabe darueber oder, war es die erste, am
    /// Vorspann. Was der Nutzer von Hand geschrieben hat, verschwindet so nicht
    /// mit einer Handlung, die ihm nur die Aufgabe zeigt. Gewaehlt ist danach
    /// die Aufgabe, die an die Stelle nachrueckt, sonst die davor; `None` als
    /// Auswahl, wenn keine bleibt. `None` insgesamt, wenn es die Aufgabe nicht
    /// gibt.
    #[must_use = "der Neustand ist die ganze Wirkung; fallengelassen ist nichts geloescht"]
    pub fn loeschen(stand: &str, index: usize) -> Option<Neustand> {
        let aufgaben = Aufgaben::lesen(stand);
        let anzahl = aufgaben.bloecke().len();
        if index >= anzahl {
            return None;
        }
        Some(Neustand {
            text: aufgaben.zerlegung.mit_kopfzeile(index, None, stand),
            auswahl: auswahl_nach_loeschen(index, anzahl),
        })
    }

    /// Die Kopfzeile des Blocks an `index`.
    ///
    /// `None` allein, wenn es den Block nicht gibt: jede Kopfzeile ist nach
    /// [`Aufgaben::lesen`] eine Aufgabe oder eine Ueberschrift, weil die
    /// Zerlegung dieselbe Frage stellt ([`kopfzeile`]).
    fn gelesen<'a>(aufgaben: &Aufgaben<'a>, index: usize) -> Option<Kopfzeile<'a>> {
        kopfzeile(aufgaben.bloecke().get(index)?.kopf())
    }

    /// Tauscht den Block an `index`, eine Aufgabe oder eine Ueberschrift, mit
    /// seinem Nachbarn in `richtung`.
    ///
    /// **Ein bewegter Block behaelt seine Bytes**, samt der fremden Zeilen, die
    /// an ihm haengen; nur die Reihenfolge aendert sich, und der Vorspann bleibt
    /// oben. Die einzige Ausnahme ist der Schlussumbruch, der dem Dateiende
    /// gehoert (Modulkopf). `None`, wenn es die Aufgabe nicht gibt oder sie in
    /// dieser Richtung schon am Rand steht.
    #[must_use = "der Neustand ist die ganze Wirkung; fallengelassen ist nichts verschoben"]
    pub fn verschieben(stand: &str, index: usize, richtung: Richtung) -> Option<Neustand> {
        Aufgaben::lesen(stand)
            .zerlegung
            .verschoben(index, richtung, stand)
    }
}

/// Was die Handlungen an `secrets.txt` an der Form aus Themenzeile und Text
/// teilen.
///
/// Bis zum 261111 standen hier die vier Handlungen an `notes.txt`. Geblieben
/// ist, worueber [`geheimnisse`] rechnet: die Themenzeile und die Textzeilen in
/// der Grundform, das Anhaengen, das Loeschen und das Verschieben. `index`
/// zaehlt jeweils ueber die Eintraege ohne den Vorspann, wie
/// [`Notizen::bloecke`] und [`Neustand::auswahl`].
pub mod notizen {
    use super::{Neustand, Notizen, Richtung, THEMENMARKE, auswahl_nach_loeschen};

    /// Die Themenzeile in der Grundform, samt Umbruch.
    pub(super) fn themenzeile(thema: &str) -> String {
        format!("{THEMENMARKE}{thema}\n")
    }

    /// Die Textzeilen eines Textes, samt Umbruch; ein leerer Text hat keine.
    pub(super) fn textzeilen(text: &str) -> String {
        if text.is_empty() {
            String::new()
        } else {
            format!("{text}\n")
        }
    }

    /// Haengt einen Eintrag mit `thema` und `text` ans Ende der Datei; er ist
    /// danach gewaehlt. `thema` traegt keinen Umbruch, `text` keine
    /// Themenzeile und keinen Schlussumbruch; das prueft der Rufer.
    ///
    /// Das Dateiende bleibt wie bei [`super::aufgaben::hinzufuegen`]: endet
    /// die Datei ohne Umbruch, bekommt ihre letzte Zeile einen, und der neue
    /// Eintrag endet ohne. Einen Trenner schreibt die Handlung nicht dazu.
    pub(super) fn angehaengt(stand: &str, thema: &str, text: &str) -> Neustand {
        let anzahl = Notizen::lesen(stand).bloecke().len();
        let mut neu = String::with_capacity(stand.len() + thema.len() + text.len() + 8);
        neu.push_str(stand);
        let schluss = stand.is_empty() || stand.ends_with('\n');
        if !schluss {
            neu.push('\n');
        }
        // Unmittelbar angehaengt und nicht ueber `themenzeile` und
        // `textzeilen`: deren Zwischenkopie fiele ungetilgt, und fuer ein
        // Geheimnis traegt `text` das Passwort. Die Kapazitaet oben reicht,
        // also zieht `neu` unterwegs nicht um.
        neu.push_str(THEMENMARKE);
        neu.push_str(thema);
        neu.push('\n');
        if !text.is_empty() {
            neu.push_str(text);
            neu.push('\n');
        }
        if !schluss {
            let _ = neu.pop();
        }
        Neustand {
            text: neu,
            auswahl: Some(anzahl),
        }
    }

    /// Entfernt den Eintrag an `index` ganz: Themenzeile, Text und Trenner.
    ///
    /// Anders als bei einer Aufgabe gibt es hier nichts Fremdes, das stehen
    /// bleiben muesste: alles nach einer Themenzeile ist Text dieses Eintrags,
    /// und die Tabelle hat ihn gezeigt. Gewaehlt ist danach der nachrueckende
    /// Eintrag, sonst der davor; `None` als Auswahl, wenn keiner bleibt. `None`
    /// insgesamt, wenn es den Eintrag nicht gibt.
    #[must_use = "der Neustand ist die ganze Wirkung; fallengelassen ist nichts geloescht"]
    pub fn loeschen(stand: &str, index: usize) -> Option<Neustand> {
        let notizen = Notizen::lesen(stand);
        let anzahl = notizen.bloecke().len();
        if index >= anzahl {
            return None;
        }
        Some(Neustand {
            text: notizen.zerlegung.mit_block(index, None, stand),
            auswahl: auswahl_nach_loeschen(index, anzahl),
        })
    }

    /// Tauscht den Eintrag an `index` mit seinem Nachbarn in `richtung`; jeder
    /// Block behaelt seine Bytes samt Trenner, der Vorspann bleibt oben, und
    /// das Dateiende bleibt (Modulkopf). `None`, wenn es den Eintrag nicht gibt
    /// oder er in dieser Richtung schon am Rand steht.
    #[must_use = "der Neustand ist die ganze Wirkung; fallengelassen ist nichts verschoben"]
    pub fn verschieben(stand: &str, index: usize, richtung: Richtung) -> Option<Neustand> {
        Notizen::lesen(stand)
            .zerlegung
            .verschoben(index, richtung, stand)
    }
}

// Die Form der Geheimnisse im Klartext von `secrets.txt`, ihre Handlungen und
// die Suche eines Eintrags nach seinem Namen; eine eigene Datei, damit ihre
// Aufzaehlungen in Spalte 0 stehen, wo die Probe ueber die `ALLE`-Listen sie
// liest. Die Doku steht im Kopf jener Datei.
pub mod geheimnisse;
