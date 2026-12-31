//! Uebersetzt von einem Agenten am 261001, am 261014 Eintrag fuer Eintrag
//! gegen `de.rs` durchgesehen; in der laufenden Anwendung noch nicht.
//!
//! Die franzoesische Tabelle. Das Glossar und die Typografie stehen im Kopf
//! von [`super`]; die geschuetzten Leerzeichen stehen als `\u{a0}` (vor `:`
//! und innen an « ») und `\u{202f}` (vor `;`, `!`, `?`) ausgeschrieben,
//! damit sie im Quelltext zu sehen sind.

use super::super::{Text, Zahlwort};
use crate::tasten::belegung::{Kommando, Zugestellt};

/// Der franzoesische Eintrag zu einem Schluessel.
pub(in super::super) const fn text(schluessel: Text) -> &'static str {
    match schluessel {
        Text::WirkungsbereichDateifenster => "volet de fichiers",
        Text::WirkungsbereichLeiste => "barre des signets et des volumes",
        Text::WirkungsbereichDateibereiche => "volet de fichiers, Aperçu et Éditeur",
        Text::WirkungsbereichEditor => "Éditeur",
        Text::WirkungsbereichEditortext => "texte dans l’Éditeur",
        Text::WirkungsbereichEintraege => "entrées dans l’Éditeur",
        Text::WirkungsbereichEintragsdatei => "fichiers d’entrées dans l’Éditeur",
        Text::WirkungsbereichAufgaben => "tâches dans l’Éditeur",
        Text::WirkungsbereichGeheimnisse => "secrets dans l’Éditeur",
        Text::WirkungsbereichGeheimnistabelle => "tableau des secrets dans l’Éditeur",
        Text::WirkungsbereichQuicknote => "Quicknote dans l’Éditeur",
        Text::WirkungsbereichNotiztext => "Quicknote et comptes rendus dans l’Éditeur",
        Text::WirkungsbereichTabbereich => "volet de fichiers et Aperçu",
        Text::WirkungsbereichNavigator => "volet de fichiers, barre, Aperçu et zone Git",
        Text::WirkungsbereichVorschau => "Aperçu",
        Text::WirkungsbereichBildfolge => {
            "volet de fichiers, tant que l’Aperçu montre une série de photos"
        }
        Text::WirkungsbereichTrenntext => "tableaux d’un fichier CSV ou TSV dans l’Éditeur",
        Text::WirkungsbereichCsv => "tableaux d’un fichier CSV dans l’Éditeur",
        Text::WirkungsbereichUeberall => "partout",
        Text::OrtsmangelAbsolut => "est un chemin absolu",
        Text::OrtsmangelLeeresStueck => "contient un segment vide",
        Text::OrtsmangelPunktstueck => "contient un segment . ou ..",
        Text::OrtsmangelMehrerePlatzhalter => {
            "contient plus d’un joker * et donc un coût qui ne serait connu qu’au vu du contenu"
        }
        Text::NameLeer => "le nom est vide",
        Text::NameMitSchraegstrich => "un nom ne peut pas contenir de barre oblique",
        Text::NameMitNullbyte => "un nom ne peut pas contenir d’octet nul",
        Text::NamePunktname => "«\u{a0}.\u{a0}» et «\u{a0}..\u{a0}» ne sont pas des noms",
        Text::KollisionBestehender => "le nom est déjà pris",
        Text::KollisionDoppelt => "deux fois le même nouveau nom",
        Text::AblagegrundNichtLesbar => "est illisible",
        Text::AblagegrundBeschaedigt => "est endommagé",
        Text::AblagegrundNichtAnlegbar => "n’a pas pu être créé",
        Text::ErsatzAuslieferungszustand => "et est remplacé par la version livrée",
        Text::ErsatzNichts => "et rien ne le remplace",
        Text::PinKeineVierZiffern => "Le code PIN se compose de quatre chiffres exactement.",
        Text::AbweisungUmbruchImAufgabentext => {
            "Une tâche tient sur une ligne et ne contient pas de saut de ligne."
        }
        Text::AbweisungUmbruchImGeheimnisfeld => {
            "Le nom, le protocole, l’adresse, le compte et le mot de passe tiennent chacun sur une ligne et ne contiennent pas de saut de ligne."
        }
        Text::AbweisungKopfzeileInGeheimnisnotizen => {
            "Une ligne des notes ne peut pas commencer par «\u{a0}##\u{a0}», car c’est ainsi que commence l’entrée suivante."
        }
        Text::VerbindungProtokollUnbekannt => {
            "KRK ne connaît pas le protocole «\u{a0}{protokoll}\u{a0}». Protocoles connus\u{a0}: {bekannte}."
        }
        Text::VerbindungAdresseLeer => "L’adresse est vide.",
        Text::VerbindungAdresseMitSchema => {
            "L’adresse ne peut pas contenir «\u{a0}://\u{a0}», le schéma vient du protocole."
        }
        Text::FernRechnerLeer => "L’adresse ne nomme aucun hôte avant le port ou le chemin.",
        Text::FernRechnerUngueltig => {
            "«\u{a0}{rechner}\u{a0}» n’est pas un nom d’hôte\u{a0}: sont admis les lettres sans accent, les chiffres, «\u{a0}.\u{a0}», «\u{a0}-\u{a0}» et «\u{a0}_\u{a0}», sans «\u{a0}-\u{a0}» au début, ou une adresse IP\u{202f}; le compte a son propre champ."
        }
        Text::FernPortUngueltig => {
            "«\u{a0}{port}\u{a0}» n’est pas un port\u{202f}; seules les valeurs de 1 à 65535 sont admises."
        }
        Text::ZaehlzeileDateien => "Fichiers",
        Text::ZaehlzeileOrdner => "Dossiers",
        Text::ZaehlzeileVerknuepfungen => "Liens symboliques",
        Text::EinheitKilobyte => "ko",
        Text::EinheitMegabyte => "Mo",
        Text::EinheitGigabyte => "Go",
        Text::EinheitTerabyte => "To",
        Text::VorgangKeineRechte => "droits insuffisants",
        Text::VorgangGibtEsNichtMehr => "n’existe plus",
        Text::VorgangAmZielStehtEintrag => "une entrée existe déjà à la destination",
        Text::VorgangKeinPlatzAufDemDatentraeger => "plus d’espace libre sur le volume",
        Text::VorgangKeinArbeitsfaden => "aucun fil de travail libre\u{a0}: {grund}",
        Text::VorgangNeuerNameFehlt => "le nouveau nom manque",
        Text::VorgangZielordnerFehlt => "le dossier de destination manque",
        Text::VorgangPackenNichtQuelleFuerQuelle => {
            "la compression ne se fait pas source par source"
        }
        Text::VorgangPfadBenenntKeinenEintrag => "le chemin ne désigne aucune entrée",
        Text::VorgangQuelleUndZielDerselbeEintrag => {
            "la source et la destination sont la même entrée"
        }
        Text::VorgangZielLiegtInDerQuelle => "la destination se trouve dans la source",
        Text::VorgangZielNichtErsetzt => "la destination n’a pas pu être remplacée\u{a0}: {grund}",
        Text::VorgangNachAbbruchNichtWeggeraeumt => {
            "non supprimé après l’annulation\u{a0}: {grund}"
        }
        Text::VorgangOrdnerangabenNichtKopiert => {
            "contenu copié, mais pas les droits ni la date du dossier\u{a0}: {grund}"
        }
        Text::VorgangOrdnerSelbstBlieb => {
            "contenu déplacé, mais le dossier lui-même est resté\u{a0}: {grund}"
        }
        Text::VorgangNichtVollstaendigKopiert => "copie incomplète, resté dans la source",
        Text::VorgangQuelleSeitDemLesenVeraendert => "la source a changé depuis sa lecture",
        Text::VorgangKopiertAberInQuelleGeblieben => {
            "copié, mais resté dans la source\u{a0}: {grund}"
        }
        Text::VorgangErsatzUnvollstaendig => "copie incomplète, la destination reste inchangée",
        Text::VorgangErsatzUnterZwischennamen => {
            "la destination se trouve sous «\u{a0}{alt}\u{a0}», le remplacement sous «\u{a0}{name}\u{a0}»\u{a0}: {grund}"
        }
        Text::VorgangQuelleUnterZwischennamen => {
            "la destination n’a pas pu être remplacée, et l’entrée se trouve maintenant sous «\u{a0}{name}\u{a0}»\u{a0}: {grund}"
        }
        Text::VorgangAltesZielBlieb => {
            "remplacé\u{202f}; ce qui reste de l’ancienne destination se trouve sous «\u{a0}{name}\u{a0}»\u{a0}: {grund}"
        }
        Text::VorgangErsatzNichtWeggeraeumt => {
            "le remplacement n’a pas pu être supprimé\u{a0}: {grund}"
        }
        Text::VorgangHalbeDateiNichtWeggeraeumt => {
            "le fichier partiel n’a pas pu être supprimé\u{a0}: {grund}"
        }
        Text::VorgangQuelleIstTeilDesZiels => {
            "la source est la destination elle-même ou se trouve à l’intérieur\u{202f}; la destination reste inchangée"
        }
        Text::VorgangNetzlaufwerkNichtErsetzt => {
            "non remplacé, car le côté sur ce Mac se trouve sur un volume réseau\u{202f}; copiez d’abord, puis supprimez la source"
        }
        Text::VorgangZielVielleichtBeiseite => {
            "non remplacé\u{202f}; la destination se trouve sous son nom ou sous «\u{a0}{alt}\u{a0}»\u{a0}: {grund}"
        }
        Text::VorgangQuelleVielleichtUnterZwischennamen => {
            "la destination n’a pas pu être remplacée, et l’entrée se trouve sous son nom ou sous «\u{a0}{name}\u{a0}»\u{a0}: {grund}"
        }
        Text::VorgangKeinPapierkorb => {
            "aucune Corbeille n’est disponible\u{202f}; rien n’a été supprimé"
        }
        Text::VorgangKeineGewoehnlicheDatei => "pas un fichier ordinaire",
        Text::VorgangDateiangabenNichtKopiert => {
            "contenu copié, mais pas les droits ni la date du fichier\u{a0}: {grund}"
        }
        Text::VorgangFernGetrennt => "la connexion au serveur est coupée",
        Text::VorgangFernKeineVerknuepfung => "le serveur ne crée pas de lien symbolique",
        Text::VorgangFernOrdnerZuVieleNamen => {
            "le dossier sur le serveur contient plus de {zahl} noms et est laissé de côté"
        }
        Text::VorgangFernNameOhneUtf8 => {
            "le nom n’est pas en UTF-8 et ne peut pas être créé sur le serveur"
        }
        Text::VorgangZielNichtInPapierkorb => {
            "la destination n’a pas pu être mise à la Corbeille\u{a0}: {grund}"
        }
        Text::EntpackenEintragFuehrtHeraus => {
            "«\u{a0}{name}\u{a0}» sort du dossier de destination et est ignoré"
        }
        Text::EntpackenEintragMitGrund => "«\u{a0}{name}\u{a0}»\u{a0}: {grund}",
        Text::EntpackenAmZielStehtVerknuepfung => {
            "«\u{a0}{name}\u{a0}»\u{a0}: un lien symbolique existe déjà à la destination"
        }
        Text::EntpackenWegMitUnzulaessigemBestandteil => {
            "le chemin vers l’entrée contient un élément interdit"
        }
        Text::EntpackenWegDurchVerknuepfung => {
            "le chemin vers l’entrée traverse un lien symbolique qui sort du dossier de destination"
        }
        Text::EntpackenDateiStattOrdnerAufDemWeg => {
            "sur le chemin vers l’entrée se trouve un fichier là où il faudrait un dossier"
        }
        Text::EntpackenVerweiszielKeinText => "la cible du lien n’est pas un texte valide",
        Text::PackenArchivUnfertig => "l’archive est restée inachevée\u{a0}: {fehler}",
        Text::PackenKeinPlatzImArchiv => "pas de place dans l’archive\u{a0}: {fehler}",
        Text::PackenHalberEintragImArchiv => {
            "l’entrée à moitié écrite est restée dans l’archive\u{a0}: {fehler}"
        }
        Text::PackenNichtInsArchivGeschrieben => "non écrit dans l’archive\u{a0}: {fehler}",
        Text::ArchivUnveraendert => "l’archive est restée inchangée\u{a0}: {grund}",
        Text::ArchivUnveraendertNachAbbruch => "annulé\u{202f}; l’archive est restée inchangée",
        Text::ArchivVonAussenVeraendert => {
            "l’archive a été modifiée de l’extérieur pendant la modification"
        }
        Text::ArchivVerschluesseltNurLesbar => {
            "l’archive contient des entrées chiffrées et n’est pas modifiée"
        }
        Text::ArchivVerdecktNurLesbar => {
            "l’archive contient des entrées masquées dans la liste, par exemple deux du même nom, et n’est pas modifiée"
        }
        Text::ArchivNurLesbar => "cette archive est en lecture seule",
        Text::DatenbankNurLesbar => "cette base de données est en lecture seule",
        Text::SqliteKeineDatenbank => "le fichier n’est pas au format SQLite",
        Text::DatenbankWirdGeschrieben => "la base de données est en cours d’écriture",
        Text::SqliteNull => "NULL",
        Text::ArchivSchreibgeschuetzt => "le fichier de l’archive est protégé en écriture",
        Text::ArchivAbbruchNachDemErsetzen => {
            "l’annulation est arrivée après le remplacement\u{202f}; l’archive est modifiée"
        }
        Text::ArchivZipUngewoehnlicheForm => {
            "le zip contient des données avant sa première entrée ou est réparti en plusieurs parties"
        }
        Text::ArchivTarMitLuecken => {
            "le tar contient un fichier à trous (GNU sparse) et ne peut pas être réécrit"
        }
        Text::ArchivTarGroesseAusPax => {
            "le tar indique deux tailles différentes pour une entrée et ne peut pas être réécrit"
        }
        Text::ArchivTarHarteVerweise => "le tar contient des liens physiques et n’est pas modifié",
        Text::ArchivQuelleVeraendert => "la source a changé de taille pendant la lecture",
        Text::ArchivUmbauZuGross => "l’archive contient plus de {grenze} entrées",
        Text::ArchivEintragVerschluesselt => "l’entrée est chiffrée et ne peut pas être extraite",
        Text::ArchivVerfahrenUnbekannt => {
            "l’entrée est compressée avec {verfahren}, que KRK ne sait pas décompresser"
        }
        Text::ArchivHarterVerweis => "un lien physique de l’archive ne peut pas être extrait",
        Text::ArchivBeimLesenVeraendert => "l’archive a changé depuis la lecture de son sommaire",
        Text::ArchivEintragFehlt => "l’entrée ne se trouve plus à sa place dans l’archive",
        Text::DatenbankBeimLesenVeraendert => {
            "la base de données a changé depuis la lecture de ses tables"
        }
        Text::DatenbankEintragFehlt => {
            "la table ou la vue ne se trouve plus dans la base de données"
        }
        Text::StapelKeinStartwert => {
            "«\u{a0}{text}\u{a0}» n’est pas une valeur de départ pour la numérotation"
        }
        Text::StapelKeineStellenzahl => {
            "«\u{a0}{text}\u{a0}» n’est pas un nombre de chiffres entre 1 et {hoechste}"
        }
        Text::EditorKeinFreierDateizugriff => {
            "{pfad} ne peut pas être ouvert pour le moment\u{a0}: KRK n’a plus de descripteur de fichier libre ({grund})\u{202f}; réessayer après la fin de la recherche en cours"
        }
        Text::EditorNichtZuOeffnen => {
            "{pfad} ne peut pas être ouvert dans l’Éditeur\u{a0}: {grund}"
        }
        Text::EditorZuGross => {
            "{pfad} pèse {groesse} octets, trop pour l’Éditeur\u{202f}; la limite est de {grenze} octets"
        }
        Text::EditorKeineTextdatei => "{pfad} n’est pas un fichier texte et ne sera pas ouvert",
        Text::EditorOrdnerHatKeinenText => {
            "un dossier n’a pas de texte que l’Éditeur pourrait afficher"
        }
        Text::EditorKeineGewoehnlicheDatei => "ce n’est pas un fichier ordinaire",
        Text::LesenDatenschutzsperre => {
            "macOS bloque l’accès à «\u{a0}{name}\u{a0}». Autorisation\u{a0}: Réglages Système › Confidentialité et sécurité › Accès complet au disque › KRK, puis relancer KRK."
        }
        Text::LesenKeinVerzeichnis => "{pfad} n’est pas un dossier",
        Text::LesenPfadMitNullbyte => "{pfad} contient un octet nul",
        Text::AblageKeinGueltigesUtf8 => "séquence UTF-8 invalide",
        Text::AblageOhneOberstenSchluessel => {
            "le fichier ne contient aucune clé de premier niveau, et KRK ne l’écrit jamais ainsi"
        }
        Text::GeschuetztUnlesbar => {
            "le contenu n’a pas la forme dans laquelle KRK écrit ce fichier"
        }
        Text::GeschuetztPruefstueckBeschaedigt => {
            "Dans {datei}, l’élément qui permet à KRK de vérifier le code PIN commun est endommagé\u{202f}; KRK fait comme s’il n’existait pas."
        }
        Text::GeschuetztOrtKeinUtf8 => {
            "{pfad} n’est pas une séquence UTF-8 valide, et KRK ne retient pas cet emplacement. Après «\u{a0}Modifier le code PIN\u{a0}», le fichier s’ouvre toujours avec l’ancien code PIN."
        }
        Text::AblageKeinBenutzerverzeichnis => "le système n’indique aucun dossier de départ",
        Text::AtomarOhneDateinamen => "{pfad} ne porte aucun nom de fichier",
        Text::AtomarRechteNichtUebertragen => {
            "les droits {soll} de {pfad} n’ont pas pu être transférés\u{202f}; le fichier voisin est à {gesetzt}"
        }
        Text::ErsetzungOhneSicherung => "{datei} {beschreibung} {ersatz}\u{a0}: {einzelheit}",
        Text::ErsetzungGesichert => {
            "La version précédente se trouve sous {sicherung}\u{202f}; {datei} {beschreibung} {ersatz}\u{a0}: {einzelheit}"
        }
        Text::ErsetzungGekuerzt => {
            "La version précédente se trouve tronquée sous {sicherung}, seuls ses {grenze} premiers octets sont sauvegardés\u{202f}; {datei} {beschreibung} {ersatz}\u{a0}: {einzelheit}"
        }
        Text::ErsetzungSchonVorhanden => {
            "La version précédente se trouve depuis un démarrage antérieur sous {sicherung} et y reste\u{202f}; {datei} {beschreibung} {ersatz}\u{a0}: {einzelheit}"
        }
        Text::ErsetzungSicherungGescheitert => {
            "Le contenu n’a pas pu être mis de côté ({fehler})\u{202f}; {datei} {beschreibung} {ersatz}\u{a0}: {einzelheit}"
        }
        Text::EinstellungenVerweis => {
            "settings.toml est un lien symbolique, et KRK ne le remplace pas par un fichier\u{202f}; l’emplacement reste tel quel. À saisir à la main dans le fichier cible\u{a0}: {zeile}"
        }
        Text::EinstellungenBeschaedigt => {
            "settings.toml est d’abord à corriger à la main, KRK ne l’écrit pas ainsi\u{a0}: {befund}"
        }
        Text::EinstellungenNichtLesbar => {
            "settings.toml est illisible, KRK ne l’écrit pas\u{a0}: {befund}"
        }
        Text::EinstellungenIntern => {
            "settings.toml reste tel quel\u{a0}: le résultat aurait modifié plus que le dossier de notes ({befund})"
        }
        Text::EinstellungenNichtGeschrieben => {
            "settings.toml n’a pas pu être écrit et reste tel qu’il était\u{a0}: {befund}"
        }
        Text::EinstellungenKeineGewoehnlicheDatei => {
            "à sa place se trouve autre chose qu’un fichier ordinaire"
        }
        Text::EinstellungenNotizordnerKeinEinzelwert => {
            "notizordner n’apparaît pas comme valeur simple sur une ligne «\u{a0}notizordner = …\u{a0}»"
        }
        Text::EinstellungenNeuerWertFehlt => "la nouvelle valeur n’apparaît pas comme notizordner",
        Text::EinstellungenAndererWertGeaendert => "une autre valeur du fichier aurait changé",
        Text::WerksVerweis => {
            "{datei} est un lien symbolique, et KRK ne le remplace pas par un fichier\u{202f}; rien n’est réinitialisé."
        }
        Text::WerksKeineDatei => {
            "À la place de {datei} se trouve autre chose qu’un fichier ordinaire\u{202f}; rien n’est réinitialisé."
        }
        Text::WerksNichtLesbar => {
            "{datei} ne peut pas être interrogé ({befund})\u{202f}; rien n’est réinitialisé."
        }
        Text::WerksKeineOrtszeit => {
            "L’horloge de cet appareil ne donne aucun horodatage pour les sauvegardes\u{202f}; rien n’est réinitialisé."
        }
        Text::WerksKeinFreierName => {
            "Pour {datei}, il ne reste aucun nom de sauvegarde libre dans cette minute\u{202f}; rien n’est réinitialisé."
        }
        Text::WerksNichtBeiseitegelegt => {
            "{datei} n’a pas pu être mis de côté ({befund})\u{202f}; rien n’est réinitialisé."
        }
        Text::WerksNichtVorbereitet => {
            "La nouvelle version de {datei} n’a pas pu être écrite ({befund})\u{202f}; rien n’est réinitialisé."
        }
        Text::WerksEinstellungen => "{befund}. Rien n’est réinitialisé.",
        Text::WerksNichtZurueckgebaut => {
            "{hindernis} Une seconde copie du contenu inchangé est restée sous {pfade}."
        }
        Text::WerksZurueckgesetzt => "Réinitialisé aux réglages d’usine.",
        Text::WerksTeilweiseZurueckgesetzt => {
            "Réinitialisé aux réglages d’usine seulement en partie."
        }
        Text::WerksBeiseitegelegt => "Mis de côté\u{a0}: {pfade}.",
        Text::WerksStandNichtDa => "{datei} n’existait pas, rien n’a été mis de côté pour lui.",
        Text::WerksDateiNichtZurueckgesetzt => "{datei} n’est pas réinitialisé\u{a0}: {fehler}.",
        Text::NeuerungenStartzeile => {
            "Nouveau dans cette version\u{a0}: {teile}. Vos fichiers se trouvent sous {ordner}."
        }
        Text::NeuerungenDateiFehlt => {
            "Ce fichier n’est pas dans votre dossier de données\u{202f}; seul ce qui existe est comparé."
        }
        Text::NeuerungenDateiBeschaedigt => "Ce fichier est endommagé et n’est donc pas comparé.",
        Text::NeuerungenNeuInDieserFassung => "Nouveau dans cette version",
        Text::NeuerungenNurInIhrerDatei => "Seulement dans votre fichier",
        Text::NeuerungenZeileLeer => "{ueberschrift}\u{a0}: —",
        Text::NeuerungenZeile => "{ueberschrift}\u{a0}: {namen}",
        Text::NeuerungenKeineEigenenEintraege => {
            "{zeile} (ce fichier ne peut pas contenir d’entrées propres\u{202f}; KRK rejette une entrée inconnue comme endommagée)"
        }
        Text::NeuerungenPreisLeser => {
            "Un profil absent de votre fichier coûte le résumé de cet emplacement\u{a0}: l’Aperçu y montre les métadonnées."
        }
        Text::NeuerungenPreisEinstellungen => {
            "Une clé absente de votre fichier ne coûte que le bloc de commentaires explicatif\u{202f}; la valeur elle-même, KRK la prend dans la version livrée."
        }
        Text::NeuerungenPreisBelegung => {
            "Une fonction absente de votre fichier coûte ses raccourcis clavier livrés\u{202f}; elle reste accessible par le menu principal."
        }
        Text::NeuerungenSchlusssatz => {
            "Ce qui est affiché est l’état que KRK a lu en dernier. Ce avec quoi KRK travaille est fixé depuis le démarrage\u{a0}: un fichier modifié n’agit qu’au prochain démarrage."
        }
        Text::OrtKeinBenutzerverzeichnis => {
            "Le système n’indique aucun dossier de départ, il n’y a donc pas de dossier de notes"
        }
        Text::OrtLeer => {
            "Le dossier de notes dans settings.toml est vide\u{202f}; un emplacement valide commence par «\u{a0}~/\u{a0}» ou «\u{a0}/\u{a0}», par défaut «\u{a0}~/{ordnername}\u{a0}»"
        }
        Text::OrtNichtAbsolut => {
            "Le dossier de notes «\u{a0}{wert}\u{a0}» dans settings.toml ne commence ni par «\u{a0}~/\u{a0}» ni par «\u{a0}/\u{a0}»"
        }
        Text::OrtFremdesBenutzerverzeichnis => {
            "Le dossier de notes «\u{a0}{wert}\u{a0}» dans settings.toml désigne le dossier de départ d’un autre utilisateur\u{202f}; «\u{a0}~/\u{a0}» vaut pour le vôtre, sinon un chemin à partir de «\u{a0}/\u{a0}»"
        }
        Text::OrtKeinText => {
            "Le dossier de notes dans settings.toml n’est pas un texte mais {wert}\u{202f}; un emplacement valide est entre guillemets, par exemple {beispiel}"
        }
        Text::OrtImAblageordner => {
            "Le dossier de notes «\u{a0}{wert}\u{a0}» se trouve dans le dossier de données de KRK\u{202f}; un outil qui supprime KRK l’emporterait, il n’est donc pas retenu"
        }
        Text::OrtEinstellungenBeschaedigt => {
            "settings.toml {satzteil}, aucun dossier de notes ne s’applique donc, et F2 ne crée rien\u{a0}: corriger settings.toml et relancer KRK, ou, après la correction, choisir l’emplacement par «\u{a0}Home\u{a0}» → «\u{a0}Choisir l’emplacement…\u{a0}»"
        }
        Text::OrtEinstellungenUngelesen => {
            "KRK n’a pas pu lire settings.toml au démarrage ({ursache}), aucun dossier de notes ne s’applique donc, et F2 ne crée rien\u{a0}: relancer KRK"
        }
        Text::OrtWechsel => {
            "Le dossier de notes est maintenant «\u{a0}{neu}\u{a0}»\u{202f}; à l’ancien emplacement «\u{a0}{alt}\u{a0}», tout reste en place, et F2 mène au nouveau"
        }
        Text::OrtAbweisung => {
            "Fermer d’abord {datei} dans l’Éditeur\u{202f}; tant que l’Éditeur tient un fichier du dossier de notes, KRK ne choisit pas d’autre emplacement"
        }
        Text::OrtGewaehlt => "Le dossier de notes est maintenant «\u{a0}{neu}\u{a0}», et F2 y mène",
        Text::OrtSchonDerOrt => {
            "«\u{a0}{neu}\u{a0}» est déjà le dossier de notes\u{202f}; settings.toml reste tel quel"
        }
        Text::HeimKeinOrdner => {
            "{ordner} n’est pas un dossier\u{202f}; KRK n’y crée rien et n’y ouvre aucun onglet"
        }
        Text::HeimNichtErreichbar => "{ordner} est inaccessible\u{a0}: {grund}",
        Text::HeimNichtAnlegbar => "{name} ne peut pas être créé\u{a0}: {grund}",
        Text::HeimObererOrdnerFehlt => {
            "{ordner} ne peut pas être créé, car le dossier parent manque, par exemple un volume non monté\u{202f}; KRK ne crée rien"
        }
        Text::HeimUmbenannt => "{alt} s’appelle maintenant {neu}",
        Text::HeimUmbenennungBeideStehen => {
            "{neu} et {alt} existent tous deux dans {ort}\u{202f}; KRK n’en renomme aucun, et c’est {neu} qui compte"
        }
        Text::HeimUmbenennungAlterNameBleibt => {
            "{alt} s’appelle maintenant aussi {neu}, l’ancien nom ne peut pas être supprimé\u{a0}: {grund}"
        }
        Text::HeimNichtUmbenannt => {
            "{alt} ne peut pas être renommé en {neu} ({grund})\u{202f}; il reste inchangé, et {neu} n’est pas créé"
        }
        Text::Und => "et",
        Text::TresorKeinZufall => "Le système ne fournit aucune valeur aléatoire\u{a0}: {grund}",
        Text::TresorAbleitung => "La clé ne peut pas être dérivée\u{a0}: {grund}",
        Text::TresorVerschluesselung => "Le contenu ne peut pas être chiffré",
        Text::TresorPinFalschOderVeraendert => "Code PIN erroné ou fichier modifié",
        Text::TresorKopfBeschaedigt => "L’en-tête du fichier est endommagé\u{a0}: {grund}",
        Text::TresorKopfKennungFehlt => "l’identifiant au début manque",
        Text::TresorKopfAbgeschnitten => "le fichier est tronqué",
        Text::TresorKopfUnbekannteVersion => "version de format inconnue {version}",
        Text::TresorKopfUnbekannteAbleitung => "dérivation inconnue {ableitung}",
        Text::TresorKopfUngueltigeParameter => "les paramètres de la dérivation sont invalides",
        Text::ZusammenfassungKopf => "Nom\u{a0}: {name}\nChemin\u{a0}: {pfad}",
        Text::ZusammenfassungBlockzeile => "{beschriftung}\u{a0}:",
        Text::ZusammenfassungZeile => "{beschriftung}\u{a0}: {wert}",
        Text::ZusammenfassungPlatzhalter => "--",
        Text::WertUeberGrenze => "au moins {gezaehlt} (lecture interrompue à {grenze} entrées)",
        Text::Ja => "oui",
        Text::Nein => "non",
        Text::ProfilMeldung => "Profil «\u{a0}{profil}\u{a0}»\u{a0}: {grund}",
        Text::ProfilZeilenmeldung => {
            "Profil «\u{a0}{profil}\u{a0}», ligne «\u{a0}{beschriftung}\u{a0}»\u{a0}: {grund}"
        }
        Text::ProfilMehrereBausteine => "elle nomme {anzahl} briques ({namen}) au lieu d’une seule",
        Text::ProfilKeinBaustein => "elle ne nomme aucune des quatre briques ({namen})",
        Text::ProfilOhneErkennung => {
            "il ne nomme ni motif de chemin ni fichier repère et ne pourrait donc jamais correspondre"
        }
        Text::ProfilBildfolge => "la série de photos\u{a0}: {grund}",
        Text::ProfilPfadmuster => "le motif de chemin",
        Text::ProfilKennzeichendatei => "le fichier repère",
        Text::ProfilErkennungsmusterNichtUebersetzt => {
            "{was} {muster} ne peut pas être compilé\u{a0}: {grund}"
        }
        Text::ProfilMusterNichtUebersetzt => {
            "le motif {muster} ne peut pas être compilé\u{a0}: {grund}"
        }
        Text::ProfilFeldmusterFanggruppen => {
            "le motif de champ {muster} contient {gruppen} groupes de capture au lieu d’un seul"
        }
        Text::ProfilOrtsangabe => "l’indication d’emplacement {angabe} {mangel}",
        Text::ProfilOrtsangabeMitPlatzhalter => {
            "l’indication d’emplacement {angabe} contient un joker, et la brique «\u{a0}{baustein}\u{a0}» n’en accepte pas\u{a0}: elle lit des fichiers et a besoin de leur chemin, qu’un état de lecture fusionné ne porte pas"
        }
        Text::ProfilJuengsteNull => "juengste avec anzahl = 0 ne peut jamais montrer d’entrée",
        Text::GitKeinRepository => "Ce dossier ne se trouve dans aucun dépôt Git.",
        Text::GitAmFernenOrt => "Un dossier situé sur un serveur n’est pas interrogé par Git.",
        Text::GitImArchiv => "Un dossier situé dans une archive n’est pas interrogé par Git.",
        Text::GitOhneCommit => "pas encore de commit",
        Text::GitUnveraendert => "inchangé",
        Text::GitImOrdner => "{marken} dans ce dossier",
        Text::GitKopfAbgeloest => "{kurzhash} (détaché)",
        Text::TasteNameFehlt => "le nom de la touche manque",
        Text::TasteKeineZusatztaste => {
            "«\u{a0}{text}\u{a0}» n’est pas une touche de modification\u{202f}; sont admises {erlaubt}"
        }
        Text::TasteFnKeineZusatztaste => {
            "fn n’est pas une touche de modification d’un raccourci\u{202f}; KRK consulte les touches de fonction par leur code, et F3 avec fn enfoncée produit le même code qu’un F3 seul"
        }
        Text::TasteZusatztasteDoppelt => {
            "la touche de modification «\u{a0}{text}\u{a0}» apparaît deux fois"
        }
        Text::TasteReihenfolgeVerletzt => {
            "«\u{a0}{zusatztaste}\u{a0}» vient après «\u{a0}{hinter}\u{a0}»\u{202f}; l’ordre est {reihenfolge}"
        }
        Text::TasteUnbekannterName => {
            "«\u{a0}{text}\u{a0}» n’est pas un nom de touche de cette notation"
        }
        Text::FunktionsnameMitKennung => "«\u{a0}{name}\u{a0}» ({kennung})",
        Text::BelegungKonflikt => {
            "la combinaison {kombination} appartient déjà à la fonction {andere} et ne peut pas être attribuée en plus à la fonction {bewerber}"
        }
        Text::BelegungSchreibweise => {
            "la fonction {kennung} porte la combinaison «\u{a0}{text}\u{a0}»\u{a0}: {fehler}"
        }
        Text::BelegungUnbekannteFunktion => "KRK ne connaît aucune fonction nommée {kennung}",
        Text::BelegungFunktionDoppelt => "la fonction {kennung} figure deux fois",
        Text::MenueUeberKrk => "À propos de KRK",
        Text::MenueTastenbelegungAlsMarkdown => "Enregistrer les raccourcis clavier en Markdown",
        Text::FunktionsbereichAnwendung => "Application",
        Text::FunktionsbereichHome => "Home",
        Text::FunktionsbereichDateilisting => "Liste de fichiers",
        Text::FunktionsbereichNavigation => "Navigation",
        Text::FunktionsbereichDateioperationen => "Opération sur les fichiers",
        Text::FunktionsbereichTabs => "Onglets",
        Text::FunktionsbereichVorschau => "Aperçu",
        Text::FunktionsbereichLeisteUndFokus => "Barre",
        Text::FunktionsbereichEditor => "Éditeur",
        Text::FunktionsbereichGit => "Git",
        Text::FunktionsbereichTextbefehle => "Édition",
        Text::FunktionsbereichFenster => "Fenêtre",
        Text::KontextOeffnenMit => "Ouvrir avec",
        Text::KontextZippen => "Zip",
        Text::KontextEntpacken => "Unzip",
        Text::KontextDuplizieren => "Dupliquer…",
        Text::KontextAuswerfen => "Éjecter",
        Text::KontextImFinderOeffnen => "Ouvrir dans le Finder",
        Text::KontextImFinderAnzeigen => "Afficher dans le Finder",
        Text::BereichLesezeichen => "Signets",
        Text::BereichLinks => "Gauche",
        Text::BereichRechts => "Droite",
        Text::BereichVorschau => "Aperçu",
        Text::BereichEditor => "Éditeur",
        Text::BereichGit => "Git",
        Text::BereichLesezeichenLang => "la barre des signets et des volumes",
        Text::BereichLinksLang => "le volet de fichiers gauche",
        Text::BereichRechtsLang => "le volet de fichiers droit",
        Text::BereichVorschauLang => "la fenêtre d’Aperçu",
        Text::BereichEditorLang => "l’Éditeur intégré",
        Text::BereichGitLang => "la zone Git",
        Text::SpalteName => "Nom",
        Text::SpalteGroesse => "Taille",
        Text::SpalteDatum => "Date",
        Text::SpalteTyp => "Type",
        Text::SpalteMarke => "Marque",
        Text::SpalteAenderungsdatum => "Date de modification",
        Text::LeisteBereichUmschalten => "Afficher ou masquer {bereich}",
        Text::LeisteSpalteUmschalten => {
            "Afficher ou masquer la colonne «\u{a0}{spalte}\u{a0}» dans les deux listes de fichiers"
        }
        Text::LeisteTiefeHinweis => "Étendre le filtre en cours à la sous-arborescence",
        Text::LeisteInhaltHinweis => "Appliquer le filtre en cours aussi au contenu des fichiers",
        Text::LeisteFilter => "Filtre «\u{a0}{filtertext}\u{a0}»",
        Text::LeisteFilterHinweis => {
            "Le texte du filtre du volet de fichiers actif\u{202f}; il reste en place à chaque changement de dossier"
        }
        Text::LeisteUeberschriftLesezeichen => "Signets",
        Text::LeisteUeberschriftGeraete => "Volumes et emplacements",
        Text::LeisteLesezeichenFehlt => "{name} (absent)",
        Text::LeisteSinnbildTextstelle => "passage de texte",
        Text::TypOrdner => "dossier",
        Text::TypDatei => "fichier",
        Text::TypVerknuepfung => "lien symbolique",
        Text::EintragsspalteAufgabe => "Tâche",
        Text::EintragsspalteName => "Nom",
        Text::EintragsspalteProtokoll => "Protocole",
        Text::EintragsspalteAdresse => "Adresse",
        Text::EintragsspalteKonto => "Compte",
        Text::EintragsspaltePasswort => "Mot de passe",
        Text::EintragsspalteNotizen => "Notes",
        Text::BelegungReserviertEditor => "l’Éditeur",
        Text::BelegungZusatzReserviert => "(réservé pour {wofuer})",
        Text::BelegungZustellerMenue => "raccourci du menu",
        Text::BelegungZusatzZusteller => "({zusteller})",
        Text::BelegungKeineFunktionGewaehlt => "aucune fonction n’est sélectionnée",
        Text::BelegungSucheLeer => {
            "Le texte de recherche est vide\u{202f}; chaque caractère saisi lance la recherche."
        }
        Text::BelegungSucheTreffer => {
            "Recherche «\u{a0}{text}\u{a0}»\u{a0}: résultat {stelle} sur {anzahl}."
        }
        Text::BelegungSucheKeinTreffer => "Recherche «\u{a0}{text}\u{a0}»\u{a0}: aucun résultat.",
        Text::BelegungsansichtTitel => "Raccourcis clavier",
        Text::BelegungsansichtZuweisen => "Attribuer",
        Text::BelegungsansichtAuslieferungszustand => "Version livrée",
        Text::BelegungsansichtFertig => "Terminé",
        Text::BelegungsansichtTasteEingabe => "Retour",
        Text::BelegungsansichtErlaeuterung => {
            "Chaque caractère saisi cherche dans les deux colonnes et va au premier résultat\u{202f}; la touche Retour passe au suivant, la touche de retour arrière raccourcit le texte de recherche. Les flèches choisissent la fonction. {zuweisen} ({zuweisen_taste}) enregistre la prochaine combinaison pressée\u{202f}; esc annule la saisie. {zuruecksetzen} ({zuruecksetzen_taste}) réinitialise tout. {fertig} ({fertig_taste}) ou esc quitte la vue et enregistre les modifications."
        }
        Text::BelegungsansichtErstWaehlen => {
            "Sélectionner d’abord une fonction, puis appuyer sur Attribuer."
        }
        Text::BelegungsansichtAufnahme => {
            "Appuyer maintenant sur la combinaison voulue pour «\u{a0}{name}\u{a0}»\u{202f}; esc annule."
        }
        Text::BelegungsansichtZurueckgesetzt => {
            "Les raccourcis sont réinitialisés à la version livrée."
        }
        Text::BelegungsansichtAufnahmeAbgebrochen => {
            "La saisie est annulée\u{202f}; les raccourcis sont inchangés."
        }
        Text::BelegungsansichtKeineFunktion => {
            "Aucune fonction n’est sélectionnée\u{202f}; les raccourcis sont inchangés."
        }
        Text::BelegungsansichtZugewiesen => {
            "«\u{a0}{funktion}\u{a0}» est maintenant sur {kombination}."
        }
        Text::BelegungsansichtTasteOhneNamen => {
            "Cette touche n’a pas de nom dans la notation des combinaisons et ne peut pas être enregistrée\u{202f}; les raccourcis sont inchangés."
        }
        Text::BelegungsansichtSpalteFunktion => "Fonction",
        Text::BelegungsansichtSpalteBelegung => "Raccourci",
        Text::MarkdownUeberschrift => "# Raccourcis clavier de KRK",
        Text::MarkdownTabellenkopf => "| Fonction | Combinaisons | Agit dans |",
        Text::MarkdownNichtEingeordnet => "(non classé par KRK)",
        Text::MarkdownWirktTextfelderUndEditor => "champs de texte et Éditeur",
        Text::MarkdownGeschrieben => "Raccourcis clavier enregistrés\u{a0}: {pfad}",
        Text::MarkdownKeinBenutzerverzeichnis => {
            "les raccourcis clavier n’ont pas pu être enregistrés\u{a0}: le système ne nomme aucun dossier de départ"
        }
        Text::MarkdownOrdnerFehlt => {
            "les raccourcis clavier n’ont pas pu être enregistrés\u{a0}: le dossier de {pfad} est absent"
        }
        Text::MarkdownZugriffAbgelehnt => {
            "les raccourcis clavier n’ont pas pu être enregistrés\u{a0}: l’accès à {pfad} est refusé"
        }
        Text::MarkdownFehlgeschlagen => {
            "les raccourcis clavier n’ont pas pu être enregistrés dans {pfad}\u{a0}: {grund}"
        }
        Text::TabelleKeineDateiAufDatentraeger => {
            "la source ne fournit aucun fichier sur le volume"
        }
        Text::TabelleNichtZuOeffnen => "{pfad} ne peut pas être ouvert\u{a0}: {grund}",
        Text::TabelleZwischenablageLeer => "le presse-papiers est vide",
        Text::TabelleNichtAnBrowser => {
            "{adresse} n’a pas pu être transmis au navigateur du système"
        }
        Text::TabelleZwischenablageKeinZiel => {
            "le presse-papiers ne contient ni chemin absolu ni adresse web"
        }
        Text::TabelleNichtInDerListe => "{name} ne figure pas dans la liste",
        Text::FenstertitelQuicknote => "Quicknote",
        Text::StatuszeileFilterstand => {
            "Filtre «\u{a0}{filtertext}\u{a0}»\u{a0}: {gezeigt} sur {vorhanden} affichés{liest}{zu_gross}{nur_in_der_cloud}{ausgeblendet}"
        }
        Text::StatuszeileInhaltWirdGelesen => ", contenu en cours de lecture",
        Text::StatuszeileSeiteVon => "Page {aktuell} sur {gesamt}",
        Text::StatuszeileBildVon => "Image {aktuell} sur {gesamt}",
        Text::StatuszeileFolgeGekuerzt => "{grundsatz} (série tronquée {gruende})",
        Text::StatuszeileLinkesDateifenster => "volet de fichiers gauche",
        Text::StatuszeileRechtesDateifenster => "volet de fichiers droit",
        Text::StatuszeileMeldungMitSeite => "{seite}\u{a0}: {text}",
        Text::VorgangsartKopieren => "Copie",
        Text::VorgangsartVerschieben => "Déplacement",
        Text::VorgangsartInDenPapierkorb => "Mise à la Corbeille",
        Text::VorgangsartUmbenennen => "Renommage",
        Text::VorgangsartPacken => "Compression",
        Text::VorgangsartEntpacken => "Décompression",
        Text::VorgangsartDuplizieren => "Duplication",
        Text::VorgangsartEndgueltigLoeschen => "Suppression définitive",
        Text::VorgangsartAnlegen => "Création",
        Text::VorgangAbbruchhinweis => "Esc annule",
        Text::VorgangWirdVorbereitet => "{was} en préparation\u{a0}: {positionen} · {abbruch}",
        Text::VorgangZeile => {
            "{was}\u{a0}: {eintraege}, {menge}, {positionen} · {name} · {abbruch}"
        }
        Text::VorgangWirdAbgebrochen => {
            "{was} en cours d’annulation, l’opération se termine dans un instant…"
        }
        Text::VorgangSchonEiner => "une opération est déjà en cours\u{a0}: {was}",
        Text::VorgangUebertragen => "{eintraege}, {menge} ({positionen})",
        // `{uebertragen}` ist der Satz aus `VorgangUebertragen`, also Zahl,
        // Menge und Positionen zusammen; ein Mitwort dahinter muesste sich an
        // die Zahl der Eintraege angleichen, und die kennt dieser Eintrag
        // nicht. Das Mitwort steht deshalb davor, als Beschriftung mit
        // Doppelpunkt, und bleibt unveraenderlich.
        Text::VorgangAbgebrochen => "{was}\u{a0}: annulé, transféré\u{a0}: {uebertragen}",
        Text::VorgangFertig => "{was}\u{a0}: terminé, {uebertragen}",
        Text::UebersprungenZeile => "{name}\u{a0}: {grund}",
        Text::AnlegenFrageOrdner => "Quel nom donner au nouveau dossier\u{202f}?",
        Text::AnlegenFrageDatei => "Quel nom donner au nouveau fichier\u{202f}?",
        Text::AnlegenBestaetigen => "Créer",
        Text::ProtokollnameHinweis => {
            "La date, l’heure et .md sont ajoutées\u{a0}: AAMMJJ-HHMM-<nom>.md"
        }
        Text::DatumUnbestimmt => "La date du jour n’a pas pu être déterminée.",
        Text::AngelegtOrdner => "Dossier «\u{a0}{name}\u{a0}» créé",
        Text::AngelegtDatei => "Fichier «\u{a0}{name}\u{a0}» créé",
        Text::AnlegenKeineRechteOrdner => {
            "droits insuffisants pour créer ici le dossier «\u{a0}{name}\u{a0}»"
        }
        Text::AnlegenKeineRechteDatei => {
            "droits insuffisants pour créer ici le fichier «\u{a0}{name}\u{a0}»"
        }
        Text::AnlegenGescheitert => "«\u{a0}{name}\u{a0}» n’a pas pu être créé\u{a0}: {fehler}",
        Text::NameSchonVergeben => "une entrée nommée «\u{a0}{name}\u{a0}» existe déjà",
        Text::DuplikatFrage => "Quel nom donner au duplicata\u{202f}?",
        Text::DuplikatBestaetigen => "Dupliquer",
        Text::DuplikatMehrere => {
            "rien à dupliquer\u{a0}: plusieurs entrées sont marquées, et on ne duplique qu’un seul fichier"
        }
        Text::DuplikatNichtGewoehnlich => {
            "rien à dupliquer\u{a0}: «\u{a0}{name}\u{a0}» est {typ}, et on ne duplique qu’un fichier ordinaire"
        }
        Text::DuplikatTypOrdner => "un dossier",
        Text::DuplikatTypVerknuepfung => "un lien symbolique",
        Text::UmbenennenKeineRechte => {
            "droits insuffisants pour renommer ici en «\u{a0}{name}\u{a0}»"
        }
        Text::UmbenennenGescheitert => {
            "«\u{a0}{name}\u{a0}» n’a pas pu être attribué\u{a0}: {fehler}"
        }
        Text::OrdnerKeinOrdnerMehr => "{pfad} n’est plus un dossier",
        Text::OrdnerNichtMehrErreichbar => "{pfad} n’est plus accessible\u{a0}: {fehler}",
        Text::KeinTerminal => {
            "aucune application portant l’identifiant de bundle «\u{a0}{kennung}\u{a0}» n’est installée\u{202f}; settings.toml la nomme sous terminal, une modification ne prend effet qu’après un redémarrage"
        }
        Text::TerminalDateiFehlt => {
            "rien à modifier dans le Terminal\u{a0}: le fichier sous le curseur n’existe plus"
        }
        Text::TerminalIstOrdner => {
            "rien à modifier dans le Terminal\u{a0}: sous le curseur se trouve un dossier, et seul un fichier peut être modifié"
        }
        Text::TerminalPfadOhneUtf8 => {
            "rien à modifier dans le Terminal\u{a0}: le chemin du fichier n’est pas en UTF-8 valide"
        }
        Text::TerminalPfadNichtAbsolut => {
            "rien à modifier dans le Terminal\u{a0}: le chemin du fichier n’est pas absolu"
        }
        Text::TerminalSchreibrechtUnklar => {
            "impossible de déterminer si le fichier est modifiable\u{a0}: {grund}\u{202f}; rien n’est lancé"
        }
        Text::TerminalSkriptNichtAngelegt => {
            "impossible de créer le script pour le Terminal\u{a0}: {grund}"
        }
        Text::PfadKopiert => "Chemin copié\u{a0}: {pfad}",
        Text::PfadeKopiert => "{n} chemins copiés",
        Text::NichtsBetroffen => "rien {nennform}\u{a0}: rien de marqué ni de sélectionné",
        Text::NennformZuKopieren => "à copier",
        Text::NennformZuOeffnen => "à ouvrir",
        Text::NennformZuPacken => "à compresser",
        Text::NennformAnzuzeigen => "à afficher",
        Text::NennformZuDuplizieren => "à dupliquer",
        Text::NichtsZuTeilen => {
            "rien à partager\u{a0}: rien ici ne peut être transmis aux services de partage"
        }
        Text::KeinArchiv => "rien à décompresser\u{a0}: aucun fichier portant l’extension .zip ici",
        Text::MehrereArchive => {
            "rien à décompresser\u{a0}: plusieurs archives sont ici, et la sélection n’en désigne aucune"
        }
        Text::KeinFinder => {
            "le Finder n’est pas accessible\u{a0}: le système n’a nommé aucune application pour cela"
        }
        Text::NichtsAuszuwerfen => {
            "rien à éjecter\u{a0}: aucun volume monté parmi les éléments sélectionnés"
        }
        Text::AuswurfBeginnt => "éjection de {name}…",
        Text::AuswurfLaeuftSchon => "l’éjection de {name} est déjà en cours…",
        Text::AuswurfErfolgt => "{name} a été éjecté",
        Text::AuswurfGescheitert => "{name} n’a pas pu être éjecté\u{a0}: {fehler}",
        Text::AblageWeistTextAb => "le presse-papiers n’a pas accepté le texte",
        Text::AbgelegtEiner => "copié\u{a0}: {name}",
        Text::AbgelegtMehrere => "{n} entrées copiées",
        Text::AbgelegtAusgeschnitten => {
            "{kopiert} – c’est la destination qui déplace (Finder\u{a0}: opt+cmd+v)"
        }
        Text::AblageWeistVerweiseAb => "le presse-papiers n’a pas accepté les entrées",
        Text::EinfuegenKeinText => {
            "rien à coller\u{a0}: le presse-papiers ne contient pas de texte"
        }
        Text::EinfuegenMehrzeilig => "non collé\u{a0}: le texte comporte plusieurs lignes",
        Text::EinfuegenNichtsTragbar => {
            "rien à coller\u{a0}: le texte ne contient aucun caractère qu’un nom puisse porter"
        }
        Text::UebergebenEiner => "transmis au système\u{a0}: {name}",
        Text::UebergebenMehrere => "{n} entrées transmises au système",
        Text::NichtAngenommenEiner => "le système n’a pas accepté {name}",
        Text::NichtAngenommenMehrere => "le système n’a pas accepté {n} entrées sur {gesamt}",
        Text::UebergebenUndAbgelehnt => "{genommen}\u{202f}; {abgelehnt}",
        Text::KeineAnwendung => {
            "rien à ouvrir\u{a0}: le système ne nomme aucune application pour cette entrée"
        }
        Text::UebergebenAnEiner => "transmis à {anwendung}\u{a0}: {name}",
        Text::UebergebenAnMehrere => "{n} entrées transmises à {anwendung}",
        Text::NichtUebergebenAn => {
            "non transmis à {anwendung}\u{a0}: un chemin n’est pas en UTF-8 valide"
        }
        Text::BelegungsdateiZweiSchreiber => {
            "{datei} a deux rédacteurs\u{a0}: une modification à la main ne prend effet qu’au prochain démarrage, et la vue des raccourcis (F1) l’écrase en la quittant"
        }
        Text::BelegungsdateiFehltNoch => {
            "{datei} n’existe pas encore\u{a0}: il est créé dès que la vue des raccourcis (F1) est quittée avec une modification"
        }
        Text::BelegungsdateiOhneAblageordner => {
            "{datei} ne peut pas être affiché\u{a0}: KRK fonctionne sans dossier de données"
        }
        Text::Markierungsstand => "{n} marqués, dont {ordner}, {groesse}",
        Text::LoeschenEndgueltigAus => {
            "Cet emplacement n’a pas de Corbeille\u{a0}: les entrées supprimées ne peuvent pas être récupérées. Suppression depuis {ordner}."
        }
        Text::LoeschenEndgueltigUngewissAus => {
            "KRK n’a pas pu déterminer si cet emplacement a une Corbeille. Les entrées seront donc supprimées définitivement et ne pourront pas être récupérées. Suppression depuis {ordner}."
        }
        Text::WarngrundUnentscheidbar => "depuis une destination de nature inconnue",
        Text::WarngrundNetzlaufwerk => "depuis un volume réseau",
        Text::WarngrundCloudort => "depuis un dossier cloud",
        Text::WarngrundAusserhalbBenutzerordner => "hors du dossier de départ",
        Text::WarngrundImBenutzerordner => "directement dans le dossier de départ",
        Text::WarngrundArbeitsbaum => "depuis une arborescence de travail Git",
        Text::WarngrundGenauDieSchwelle => "avec 25 entrées au total",
        Text::WarngrundMehrAlsDieSchwelle => "avec plus de 25 entrées au total",
        Text::LoeschenGeraeumtAus => "Suppression depuis {ordner}.",
        Text::LoeschenAusserdem => "De plus\u{a0}: {gruende}.",
        Text::LoeschenDarunterOrdner => "Dont {ordner}, chacun avec tout son contenu.",
        Text::BlattSteht => "non exécuté\u{a0}: une feuille est ouverte sur la fenêtre",
        Text::PfadNichtAbsolut => "{pfad} n’est pas un chemin absolu",
        Text::PfadGibtEsNicht => "{pfad} n’existe pas\u{a0}: {fehler}",
        Text::PfadNichtLesbar => "{pfad} ne peut pas être lu\u{a0}: {fehler}",
        Text::PfadInKeinemOrdner => "{pfad} ne se trouve dans aucun dossier",
        Text::WerksSchaltflaeche => "Réinitialiser",
        Text::WerksNotizordnerBleibt => {
            "Le dossier de notes et tous les fichiers qu’il contient restent intacts."
        }
        Text::WerksFrage => {
            "Réinitialiser readers.toml, settings.toml et keymap.toml aux réglages d’usine\u{202f}?"
        }
        Text::WerksErlaeuterung => {
            "Chacun des trois fichiers présents dans le dossier de données est mis de côté par KRK sous son nom suivi d’un horodatage, par exemple readers.toml.AAMMJJ-HHMM, et aucun n’est supprimé. Ensuite, readers.toml et settings.toml sont tels que cette version de KRK les livre, sauf que settings.toml garde le dossier de notes réglé\u{202f}; keymap.toml est absent, et les raccourcis clavier livrés s’appliquent. {notizordner} KRK relit le nouvel état immédiatement."
        }
        Text::WerksEigeneZuweisungen => {
            "Toutes les attributions de touches personnelles de keymap.toml cessent ainsi de s’appliquer\u{202f}; elles ne subsistent ensuite que dans la sauvegarde."
        }
        Text::TabAusgefiltert => "{name} est filtré.",
        Text::TabNichtMehrDa => "{name} n’est plus là.",
        Text::TabNichtVollstaendigGelesen => {
            "{ordner} n’a pas pu être lu entièrement\u{a0}: {fehler}"
        }
        Text::PapierkorbKeinUtf8Pfad => "{pfad} n’est pas un chemin UTF-8 valide",
        Text::BlattSchliessen => "Fermer",
        Text::BlattAbbrechen => "Annuler",
        Text::BlattUmbenennen => "Renommer",
        Text::BlattFeldSuchenNach => "Rechercher\u{a0}:",
        Text::BlattFeldErsetzenDurch => "Remplacer par\u{a0}:",
        Text::KonfliktUeberspringen => "Ignorer",
        Text::KonfliktInDenPapierkorbUndErsetzen => "Mettre à la Corbeille et remplacer",
        Text::KonfliktEndgueltigLoeschenUndErsetzen => "Supprimer définitivement et remplacer",
        Text::KonfliktTastenhinweisEinZiel => {
            "Retour et Esc annulent, Cmd+Retour remplace, Opt+Retour renomme."
        }
        Text::KonfliktTastenhinweisMehrereZiele => {
            "Retour ignore, Cmd+Retour remplace, Opt+Retour renomme, Esc annule."
        }
        Text::KonfliktFrage => "«\u{a0}{name}\u{a0}» existe déjà à la destination",
        Text::KonfliktErlaeuterung => {
            "Source\u{a0}: {quelle}\nDestination\u{a0}: {ziel}\n\n{hinweis}"
        }
        Text::KonfliktFuerAlleWeiteren => "Appliquer à toutes les suivantes",
        Text::LoeschblattErlaeuterung => {
            "{erlaeuterung}\n\nRetour et Esc annulent. Cmd+Retour pour confirmer."
        }
        Text::NeuerungenBlattFrage => "Vos fichiers de données et ce que cette version apporte",
        Text::OrtwahlWaehlen => "Choisir",
        Text::OrtwahlFrage => "Où placer le dossier de notes\u{202f}?",
        Text::PinHinweis => {
            "Le code PIN empêche les programmes et les agents de lire le contenu. Il ne protège pas contre quelqu’un qui copie le fichier et l’attaque délibérément. Un code PIN oublié verrouille le contenu définitivement."
        }
        Text::GeheimnisFrageVerschluesseln => "Chiffrer et ouvrir «\u{a0}{name}\u{a0}»\u{202f}?",
        Text::GeheimnisVerschluesselnErlaeuterung => {
            "Le fichier est en clair. KRK n’ouvre un secrets.txt que chiffré, derrière l’unique code PIN valable pour chaque secrets.txt. Ensuite, les autres programmes ne peuvent plus lire son contenu. Les copies antérieures restent lisibles, par exemple dans Time Machine ou un historique Git. Si vous annulez, le fichier reste fermé et inchangé."
        }
        Text::GeheimnisVerschluesselnWeitereNamen => {
            "Le même fichier existe sous au moins un autre nom (lien physique)\u{202f}; l’ancien contenu y reste lisible."
        }
        Text::GeheimnisVerschluesselnKnopf => "Chiffrer",
        Text::GeheimnisJetztVerschluesselt => "{pfad} est maintenant chiffré",
        Text::GeheimnisJetztGemeinsam => "{pfad} s’ouvre maintenant avec le code PIN commun",
        Text::GeheimnisGemeinsamePinFalsch => {
            "ce n’est pas le code PIN commun\u{202f}; le fichier est inchangé"
        }
        Text::GeheimnisInhaltVeraendert => {
            "le code PIN est correct, mais le contenu du fichier a été modifié ou endommagé"
        }
        Text::GeheimnisInzwischenFort => "il n’est plus là",
        Text::GeheimnisInzwischenGeaendert => {
            "il vient d’être modifié de l’extérieur, et KRK ne l’a pas écrasé\u{202f}; veuillez l’ouvrir à nouveau"
        }
        Text::GeheimnisNichtVerschluesselt => {
            "il n’a pas pu être écrit sous forme chiffrée et reste inchangé ({grund})"
        }
        Text::GeheimnisVorgangAbgebrochen => "l’opération a été interrompue ({grund})",
        Text::GeheimnisMitEigenerPin => {
            "secrets.txt est ouvert avec son propre code PIN\u{202f}; les autres fichiers de secrets restent fermés\u{a0}: {grund}"
        }
        Text::GeheimnisNotizdateiNichtErreichbar => {
            "KRK ne peut pas vérifier le code PIN commun, car secrets.txt dans le dossier de notes n’est pas accessible pour le moment"
        }
        Text::GeheimnisNotizdateiNichtLesbar => {
            "KRK ne peut pas vérifier le code PIN commun, car secrets.txt dans le dossier de notes est illisible ({grund})"
        }
        Text::GeheimnisOhneAblageordner => {
            "KRK n’a pas de dossier pour ses propres fichiers et ne connaît donc pas le code PIN commun"
        }
        Text::GeheimnisAblageGesperrt => {
            "KRK n’accède pas à ses propres fichiers pour le moment et ne peut pas vérifier le code PIN commun ({fehler})"
        }
        Text::GeheimnisAblageNichtLesbar => {
            "KRK ne peut pas vérifier le code PIN commun, car protected.toml est illisible ({fehler})"
        }
        Text::GeheimnisAblageNichtGeschrieben => {
            "KRK n’a pas pu enregistrer le code PIN commun dans protected.toml et n’a donc rien modifié ({fehler})"
        }
        Text::GeheimnisOrtNichtGemerkt => {
            "KRK n’a pas pu enregistrer l’emplacement de {pfad}\u{a0}: {grund}"
        }
        Text::PinHinweisGemeinsam => "Ce code PIN unique vaut pour chaque secrets.txt. {hinweis}",
        Text::PinHinweisDateiMitEigener => {
            "Un code PIN commun vaut pour chaque secrets.txt. Saisissez-le\u{a0}: KRK chiffre ce fichier avec lui, puis l’ouvre. Un fichier qui avait jusqu’ici son propre code PIN ne s’ouvrira plus qu’avec le code commun."
        }
        Text::PinHinweisFruehere => {
            "Ce fichier est encore chiffré avec un autre code PIN. Saisissez celui avec lequel il a été ouvert en dernier. Ensuite, il s’ouvrira avec le code PIN commun, valable pour chaque secrets.txt."
        }
        Text::PinHinweisAendern => {
            "Le nouveau code PIN vaut pour chaque secrets.txt, et KRK y fait passer tous ceux qu’il connaît. Un fichier inaccessible pour le moment ou encore inconnu de KRK demandera une dernière fois l’ancien à sa prochaine ouverture. {hinweis}"
        }
        Text::PinFrageGemeinsame => "Saisir le code PIN commun",
        Text::PinFrageFruehere => "Saisir l’ancien code PIN de ce fichier",
        Text::PinRegisterNichtGeschrieben => "{grund}\u{202f}; {bleibt}",
        Text::PinErstNeuOeffnen => {
            "le code PIN commun a changé depuis l’ouverture ou KRK ne le connaît pas encore\u{202f}; fermez le fichier et ouvrez-le à nouveau"
        }
        Text::PinAbweichung => "Les deux saisies ne correspondent pas.",
        Text::PinFrageFestlegen => "Définir un nouveau code PIN pour les secrets",
        Text::PinFrageEingeben => "Saisir le code PIN des secrets",
        Text::PinFrageAendern => "Modifier le code PIN des secrets",
        Text::PinBestaetigenFestlegen => "Définir",
        Text::PinBestaetigenEingeben => "Ouvrir",
        Text::PinBestaetigenAendern => "Modifier",
        Text::PinFeldNeuePin => "Nouveau code PIN\u{a0}:",
        Text::PinFeldWiederholen => "Répéter\u{a0}:",
        Text::PinFeldPin => "Code PIN\u{a0}:",
        Text::PinFeldAltePin => "Ancien code PIN\u{a0}:",
        Text::StapelSpalteBisher => "Actuel",
        Text::StapelSpalteNeu => "Nouveau",
        Text::StapelSpalteHinweis => "Remarque",
        Text::StapelErlaeuterung => {
            "L’aperçu montre ce que ferait la commande. Le renommage n’a lieu qu’avec Retour\u{202f}; Esc annule. Les entrées accompagnées d’une remarque restent inchangées."
        }
        Text::StapelFeldNummerAb => "Numéro à partir de\u{a0}:",
        Text::StapelFeldStellen => "Chiffres\u{a0}:",
        Text::StapelZusammenfassungOhneKollisionen => {
            "{eintraege}, dont {umzubenennen} avec un nouveau nom"
        }
        Text::StapelZusammenfassungMitKollisionen => "{eintraege}\u{a0}: {umbenannt}, {stehend}",
        Text::SucheWeitersuchen => "Rechercher le suivant",
        Text::SucheErsetzen => "Remplacer",
        Text::SucheAlleErsetzen => "Tout remplacer",
        Text::SucheErlaeuterung => {
            "Retour cherche le suivant, Cmd+Retour remplace le résultat, Opt+Retour remplace tout, Esc annule."
        }
        Text::SucheFrage => "Que rechercher\u{202f}?",
        Text::UngesichertSichern => "Enregistrer",
        Text::UngesichertVerwerfen => "Ne pas enregistrer",
        Text::UngesichertFrage => "«\u{a0}{name}\u{a0}» a des modifications non enregistrées",
        Text::UngesichertErlaeuterung => {
            "{pfad}\n\nRetour enregistre, Cmd+Retour abandonne les modifications, Esc annule."
        }
        Text::FremdaenderungNeuLaden => "Recharger",
        Text::FremdaenderungUeberschreiben => "Écraser quand même",
        Text::FremdaenderungFrage => "«\u{a0}{name}\u{a0}» a été modifié en dehors de KRK",
        Text::FremdaenderungErlaeuterung => {
            "{pfad}\n\nRecharger abandonne les modifications de l’Éditeur, Écraser remplace la version sur le disque. Retour et Esc annulent, Opt+Retour recharge, Cmd+Retour écrase."
        }
        Text::ZeilennummerFrage => "À quelle ligne\u{202f}?",
        Text::ZeilennummerSpringe => "Aller",
        Text::PfadeingabeFrage => "Vers quel dossier\u{202f}?",
        Text::PfadeingabeGehe => "Aller",
        Text::HinweisOk => "OK",
        Text::EditorTrefferVon => "Résultat {nummer} sur {anzahl}",
        Text::EditorKeinTrefferFuer => "Aucun résultat pour «\u{a0}{text}\u{a0}»",
        Text::EditorKeinWeitererTrefferFuer => "Aucun autre résultat pour «\u{a0}{text}\u{a0}»",
        Text::PinBleibt => "le code PIN reste tel qu’il était",
        Text::PinNichtAbleitbarGrund => {
            "le nouveau code PIN ne peut pas être dérivé\u{a0}: {fehler}\u{202f}; {bleibt}"
        }
        Text::EditorKeineTextmarkeInGeheimnissen => {
            "pour secrets.txt, KRK ne crée aucun signet de texte\u{a0}: il écrirait une ligne des secrets en clair dans les signets"
        }
        Text::EditorOhnePin => "il est chiffré et ne s’ouvre qu’avec le code PIN",
        Text::EditorGeheimnisseZuGross => "il est trop volumineux pour l’Éditeur",
        Text::EditorGeheimnisseKeinDateizugriff => "KRK n’a plus de descripteur de fichier libre",
        Text::EditorGeheimnisseNichtLesbar => "il ne peut pas être lu",
        Text::EditorFremdGeaendertNichtUeberschrieben => {
            "{pfad} a été modifié en dehors de KRK et ne sera pas écrasé"
        }
        Text::EditorVerschluesseltKeinKlartext => {
            "{pfad} est chiffré et ne sera pas écrit en clair"
        }
        Text::EditorNichtGesichert => "{pfad} n’a pas pu être enregistré\u{a0}: {fehler}",
        Text::EditorFremdGeaendert => "{pfad} a été modifié en dehors de KRK",
        Text::PinKeineDatei => "l’Éditeur ne tient aucun fichier\u{202f}; {bleibt}",
        Text::PinNochNichtGesichert => {
            "{pfad} ne porte pas encore de code PIN enregistré\u{202f}; enregistrer d’abord, modifier ensuite"
        }
        Text::PinWirdSchonGeaendert => "le code PIN est déjà en cours de modification",
        Text::PinFremdGeaendert => "{pfad} a été modifié en dehors de KRK\u{202f}; {bleibt}",
        Text::PinNichtVerschluesselt => "{pfad} n’est pas chiffré\u{202f}; {bleibt}",
        Text::PinAlteStimmtNicht => "l’ancien code PIN est incorrect\u{202f}; {bleibt}",
        Text::PinNichtAbleitbar => "le nouveau code PIN n’a pas pu être dérivé\u{202f}; {bleibt}",
        Text::PinGrundBleibt => "{grund}\u{202f}; {bleibt}",
        Text::PinDateiGrundBleibt => "{pfad}\u{a0}: {grund}\u{202f}; {bleibt}",
        Text::PinNichtMehrOffen => "{pfad} n’est plus ouvert\u{202f}; {bleibt}",
        Text::PinNichtMehrEntsperrt => "{pfad} n’est plus déverrouillé\u{202f}; {bleibt}",
        Text::PinNichtLesbar => "{pfad} ne peut pas être lu\u{202f}; {bleibt}",
        Text::PinNichtAlsTextLesbar => "{pfad} n’est pas lisible comme texte\u{202f}; {bleibt}",
        Text::PinNichtGeschrieben => {
            "{pfad} n’a pas pu être écrit\u{a0}: {fehler}\u{202f}; {bleibt}"
        }
        Text::PinNichtZurueckgenommen => {
            "{pfad} n’a pas pu être écrit ({fehler}) et s’ouvre toujours avec l’ancien code PIN, qui n’est toutefois plus le code commun\u{202f}; fermez le fichier et ouvrez-le à nouveau, KRK réunira alors les deux"
        }
        Text::PinWartetAufTresorgang => {
            "KRK travaille en ce moment sur un secrets.txt\u{202f}; modifiez le code PIN dès que c’est terminé"
        }
        Text::PinUmstellungLaeuft => {
            "KRK fait encore passer des fichiers au nouveau code PIN et attend {pfad}\u{202f}; d’ici là, le code PIN ne peut pas être modifié à nouveau"
        }
        Text::PinUmstellungWartet => "{umgestellt}\u{202f}; KRK attend encore {pfade}",
        Text::PinNichtUmgestelltErlaeuterung => {
            "{liste}\n\nKRK n’a rien modifié dans ces fichiers."
        }
        Text::PinNichtUmgestelltNaechstesOeffnen => {
            "Pour chaque fichier chiffré, KRK demandera à la prochaine ouverture le code PIN avec lequel il a été ouvert en dernier, puis le fera passer au nouveau."
        }
        Text::PinNotizdateiNichtUmgestellt => {
            "Le fichier du dossier de notes en fait partie. Si KRK demande pour lui le code PIN commun, saisissez le nouveau\u{202f}; avec l’ancien, c’est celui-ci qui vaudrait de nouveau pour chaque secrets.txt."
        }
        Text::PinUmstellungOrdnerFehlt => {
            "le dossier ou le volume n’est pas accessible pour le moment"
        }
        Text::PinUmstellungUnverschluesselt => {
            "le fichier n’est pas chiffré\u{202f}; ouvrez-le avec F4 pour que KRK le chiffre"
        }
        Text::PinUmstellungVeraendert => "un autre programme vient de modifier le fichier",
        Text::PinUmstellungAnderePin => {
            "le fichier est chiffré avec un autre code PIN ou il est endommagé"
        }
        Text::GeheimnisPinWechselt => {
            "KRK est en train de modifier le code PIN\u{202f}; réessayez dans un instant avec {pfad}"
        }
        Text::GeheimnisInUmstellung => {
            "KRK est en train de faire passer {pfad} au nouveau code PIN\u{202f}; réessayez dans un instant"
        }
        Text::EditorMarkeFuehrtAufZeile => "le signet mène à la ligne {zeile}",
        Text::EditorZeilenZaehlenAbEins => {
            "les lignes se comptent à partir de 1\u{202f}; le curseur est au début du fichier"
        }
        Text::EditorKeineZeileMehr => {
            "le fichier n’a plus de ligne {zeile}\u{202f}; le curseur est à la fin du fichier"
        }
        Text::EditorMarkenstelleGeaendert => "le passage mémorisé a changé\u{202f}; {wohin}",
        Text::EditorGesichert => "{pfad} enregistré",
        Text::EditorKeineZeilennummer => "«\u{a0}{eingabe}\u{a0}» n’est pas un numéro de ligne",
        Text::EditorKeineSuche => "aucune recherche n’est en cours",
        Text::EditorKeinTrefferErsetzt => "aucun résultat remplacé",
        Text::EditorPinGeaendert => "le code PIN de {pfad} est modifié",
        Text::QuicknoteLeer => {
            "La Quicknote est vide\u{202f}; le presse-papiers reste tel qu’il était."
        }
        Text::QuicknoteNichtKopiert => {
            "La Quicknote n’a pas pu être copiée dans le presse-papiers\u{202f}; son texte reste en place."
        }
        Text::QuicknoteZuGross => {
            "Le texte est trop long pour la Quicknote\u{202f}; rien n’a été collé."
        }
        Text::ProtokolltextLeer => {
            "Le compte rendu est vide\u{202f}; le presse-papiers reste tel qu’il était."
        }
        Text::ProtokolltextNichtKopiert => {
            "Le compte rendu n’a pas pu être copié dans le presse-papiers."
        }
        Text::QuicknoteKeineTextmarken => "Dans la Quicknote, il n’y a pas de signets de texte.",
        Text::QuicknoteLeeren => "Vider",
        Text::QuicknoteKopieren => "Copier",
        Text::QuicknoteSinglestrip => "Singlestrip",
        Text::QuicknoteFormat => "Format",
        Text::QuicknoteSinglestripUnveraendert => "Singlestrip\u{a0}: rien à modifier.",
        Text::QuicknoteFormatUnveraendert => "Format\u{a0}: rien à modifier.",
        Text::QuicknoteOrdnerFehlt => {
            "La Quicknote n’est pas enregistrée\u{a0}: le dossier de notes {ort} n’existe pas. F2 le crée."
        }
        Text::QuicknoteKeinNotizordner => {
            "La Quicknote n’est pas enregistrée\u{a0}: il n’y a pas de dossier de notes."
        }
        Text::QuicknoteFremdGeaendert => {
            "quicknote.txt a été modifié en dehors de la Quicknote\u{202f}; la Quicknote ne l’enregistre plus jusqu’au prochain démarrage."
        }
        Text::QuicknoteNichtGelesen => {
            "quicknote.txt n’a pas pu être lu ({grund})\u{202f}; la Quicknote ne l’enregistre pas jusqu’au prochain démarrage."
        }
        Text::QuicknoteNichtGesichert => {
            "La Quicknote n’a pas pu être enregistrée\u{a0}: {fehler}."
        }
        Text::QuicknoteGrundZuGross => "il est trop volumineux pour la Quicknote",
        Text::QuicknoteGrundKeinText => "il n’est pas lisible comme texte",
        Text::QuicknoteGrundLesefehler => "le système signale une erreur de lecture",
        Text::EintragKeineAufgabentabelle => "l’Éditeur n’affiche pas de tableau des tâches",
        Text::EintragKeineGeheimnistabelle => "l’Éditeur n’affiche pas de tableau des secrets",
        Text::EintragKeineAufgabeGewaehlt => "aucune tâche n’est sélectionnée",
        Text::EintragKeinGeheimnisGewaehlt => "aucune entrée n’est sélectionnée",
        Text::EintragAufgabeHinzugefuegt => {
            "nouvelle tâche à la fin\u{202f}; return valide le texte"
        }
        Text::EintragGeheimnisHinzugefuegt => {
            "nouvelle entrée à la fin\u{202f}; tab change de cellule, cmd+return valide"
        }
        Text::EintragAufgabeBearbeitung => "return valide, esc abandonne",
        Text::EintragGeheimnisBearbeitung => {
            "cmd+return valide, tab change de cellule, return insère un saut de ligne dans le texte"
        }
        Text::EintragAufgabeUebernommen => "tâche validée",
        Text::EintragGeheimnisUebernommen => "entrée validée",
        Text::EintragAufgabeAbgehakt => "tâche cochée",
        Text::EintragGeheimnisOhneKaestchen => "une entrée n’a pas de case à cocher",
        Text::EintragUeberschriftOhneKaestchen => "un titre n’a pas de case à cocher",
        Text::EintragAufgabeWiederOffen => "tâche de nouveau ouverte",
        Text::EintragAufgabeVerschoben => "tâche déplacée",
        Text::EintragGeheimnisVerschoben => "entrée déplacée",
        Text::EintragAufgabeSchonOben => "la tâche est déjà en haut",
        Text::EintragGeheimnisSchonOben => "l’entrée est déjà en haut",
        Text::EintragAufgabeSchonUnten => "la tâche est déjà en bas",
        Text::EintragGeheimnisSchonUnten => "l’entrée est déjà en bas",
        Text::EintragAufgabeGeloescht => "tâche supprimée\u{202f}; cmd+z la rétablit",
        Text::EintragGeheimnisGeloescht => "entrée supprimée\u{202f}; cmd+z la rétablit",
        Text::EintragZelleBleibt => "la cellule reste en cours de modification",
        Text::EintragAufgabeMitEscUebernommen => "tâche validée\u{202f}; cmd+z annule",
        Text::EintragGeheimnisMitEscUebernommen => "entrée validée\u{202f}; cmd+z annule",
        Text::EintragKeineTrenntexttabelle => "l’Éditeur n’affiche pas de tableau de fichier CSV",
        Text::EintragKeineZeileGewaehlt => "aucune ligne n’est sélectionnée",
        Text::EintragZeileHinzugefuegt => {
            "nouvelle ligne à la fin\u{202f}; tab change de cellule, return valide"
        }
        Text::EintragZelleBearbeitung => {
            "return valide, tab change de cellule, opt+return insère un saut de ligne, esc abandonne"
        }
        Text::EintragZelleUebernommen => "cellule validée",
        Text::EintragZeileOhneKaestchen => "une ligne d’un fichier CSV n’a pas de case à cocher",
        Text::EintragZeileVerschoben => "ligne déplacée",
        Text::EintragZeileSchonOben => "la ligne est déjà en haut",
        Text::EintragZeileSchonUnten => "la ligne est déjà en bas",
        Text::EintragZeileGeloescht => "ligne supprimée\u{202f}; cmd+z la rétablit",
        Text::EintragZelleMitEscUebernommen => "cellule validée\u{202f}; cmd+z annule",
        Text::TrenntextTrennzeichen => "Séparateur\u{a0}: {trennzeichen} ({herkunft})",
        Text::TrennzeichenHerkunftEndung => "d’après l’extension",
        Text::TrennzeichenHerkunftSepZeile => "d’après la ligne sep=",
        Text::TrennzeichenHerkunftGleichmass => "d’après le nombre de champs au début du fichier",
        Text::TrennzeichenHerkunftVorgabe => "par défaut, aucune règle ne s’applique",
        Text::TrennzeichenHerkunftGewechselt => "changé",
        Text::TrenntextUnterminiert => {
            "À la ligne {zeile}, un guillemet ne se ferme pas avant la fin du fichier\u{202f}; le fichier reste en vue brute."
        }
        Text::TrenntextZuVieleSpalten => {
            "Le fichier compte {spalten} colonnes, le tableau en affiche au plus {hoechstens}\u{202f}; le fichier reste en vue brute."
        }
        Text::VorschauGeheimnishinweisArchiv => {
            "KRK n’affiche pas ici le contenu de secrets.txt. Copiez le fichier hors de \
             l’archive, puis ouvrez-le avec F4."
        }
        Text::VorschauGeheimnishinweis => {
            "KRK n’affiche pas ici le contenu de secrets.txt. F4 ouvre le fichier dans l’Éditeur avec le code PIN."
        }
        Text::VorschautabLeer => "Vide",
        Text::VorschautabZwischenablage => "Presse-papiers",
        Text::VorschauZwischenablageLeer => "Le presse-papiers est vide.",
        Text::VorschauBildZuGross => {
            "L’image du presse-papiers pèse {groesse} Mo. L’Aperçu affiche les images jusqu’à {grenze} Mo."
        }
        Text::VorschauJsonzeileUngueltig => "JSON non valide, affiché tel quel",
        Text::VorschauJsonzeilenGekuerzt => {
            "Tronqué\u{a0}: le fichier dépasse {grenze} Mo. Seules les lignes complètes de son début sont affichées."
        }
        Text::TrenntextKopfzeile => "{trennzeichen} · {zeilen} · {spalten}",
        Text::TrenntextKopfzeileGekuerzt => {
            "{trennzeichen} · {zeilen} · {spalten} · tronqué\u{a0}: le fichier dépasse {grenze} Mo, seules les lignes complètes de son début sont affichées."
        }
        Text::SqliteTabelleKopfzeile => "Table · {zeilen} · {spalten}",
        Text::SqliteTabelleKopfzeileGekuerzt => {
            "Table · {zeilen} · {spalten} · tronqué\u{a0}: la table donne plus de {grenze} Mo de texte, seules ses premières lignes complètes sont affichées."
        }
        Text::TrennzeichenKomma => "Virgule",
        Text::TrennzeichenSemikolon => "Point-virgule",
        Text::TrennzeichenTabulator => "Tabulation",
        Text::TrenntextSpalteEingefuegt => "colonne insérée\u{202f}; cmd+z l’annule",
        Text::TrenntextSpalteAngehaengt => "colonne ajoutée\u{202f}; cmd+z l’annule",
        Text::TrenntextLetzteSpalte => {
            "la sélection couvre toutes les colonnes, et un tableau en garde au moins une\u{202f}; rien n’est supprimé"
        }
        Text::TrenntextBereichEingefuegt => {
            "collé\u{a0}: {zeilen} × {spalten}\u{202f}; cmd+z l’annule"
        }
        Text::TrenntextAblageOhneText => {
            "le presse-papiers ne contient aucun texte pour le tableau"
        }
        Text::TrenntextNichtsGeaendert => "le tableau reste tel quel",
        Text::TrenntextTrennzeichenFest => "un fichier TSV sépare toujours par une tabulation",
        Text::TrenntextZuBreit => {
            "le tableau aurait alors {spalten} colonnes, il en affiche au plus {hoechstens}\u{202f}; rien n’est modifié"
        }
        Text::VorschauNichtLesbar => "{pfad} n’a pas pu être lu\u{a0}: {fehler}",
        Text::VorschauCloudLaedt => {
            "Se trouve uniquement dans le cloud et est en cours de chargement pour l’aperçu."
        }
        Text::VorschauCloudZuGross => {
            "Se trouve uniquement dans le cloud et, avec {groesse}, dépasse les {grenze} que l’aperçu charge."
        }
        Text::VorschauCloudNichtGeladen => {
            "Se trouve uniquement dans le cloud et n’a pas pu être chargé."
        }
        Text::VorschauLeertext => {
            "Aucun contenu. La sélection dans le volet de fichiers remplit cet onglet."
        }
        Text::VorschauBildNichtDarstellbar => "L’image du presse-papiers n’a pas pu être affichée.",
        Text::MetadatenName => "Nom\u{a0}: {name}",
        Text::MetadatenPfad => "Chemin\u{a0}: {pfad}",
        Text::MetadatenGroesse => "Taille\u{a0}: {groesse}",
        Text::MetadatenGeaendert => "Modifié\u{a0}: {datum}",
        Text::MetadatenRechte => "Droits\u{a0}: {rechte}",
        Text::MetadatenTyp => "Type\u{a0}: {typ}",
        Text::StartAblageordnerNichtGeoeffnet => {
            "le dossier de données n’a pas pu être ouvert, la session ne sera pas enregistrée\u{a0}: {fehler}"
        }
        Text::OrtUrsacheAblageordnerNichtGeoeffnet => {
            "le dossier de données n’a pas pu être ouvert\u{a0}: {fehler}"
        }
        Text::StartSchreibsperreNichtGenommen => {
            "le verrou d’écriture du dossier de données ne peut pas être pris, rien n’est chargé ni enregistré\u{a0}: {fehler}"
        }
        Text::OrtUrsacheSchreibsperreNichtGenommen => {
            "le verrou d’écriture du dossier de données n’a pas pu être pris\u{a0}: {fehler}"
        }
        Text::OrtUrsacheStartNochNichtGelesen => "le démarrage ne l’a pas encore lu",
        Text::LesezeichenZielFehlt => "«\u{a0}{name}\u{a0}» est absent\u{a0}: {pfad} n’existe plus",
        Text::LesezeichenGesperrt => {
            "les signets n’ont pas pu être modifiés, le verrou d’écriture du dossier de données ne peut pas être pris\u{a0}: {fehler}"
        }
        Text::LesezeichenVonAndererInstanzGeaendert => {
            "ce signet n’est plus tel quel dans la liste\u{202f}; une autre instance de KRK l’a modifié ou supprimé"
        }
        Text::LesezeichenNichtGesichert => {
            "les signets n’ont pas pu être enregistrés\u{a0}: {fehler}"
        }
        Text::LesezeichenNameFrage => "Quel nom donner au signet\u{202f}?",
        Text::LesezeichenAngelegt => "Signet «\u{a0}{name}\u{a0}» créé",
        Text::EditorHaeltKeineDatei => "l’Éditeur ne tient aucun fichier",
        Text::HinweisTastenabgriffTitel => "KRK ne peut pas lire les frappes de touches",
        Text::HinweisTastenabgriffText => {
            "L’interception du clavier n’a pas pu être mise en place. Sans elle, aucune touche ne déplace la sélection et aucun raccourci clavier n’agit. KRK se ferme plutôt que de continuer avec une fenêtre sans commande au clavier."
        }
        Text::OrdnerNichtBeobachtet => {
            "les dossiers ne peuvent pas être surveillés\u{202f}; les modifications extérieures n’apparaîtront qu’après un changement de dossier"
        }
        Text::KeineAngezeigteDatei => "aucun fichier affiché vers lequel aller",
        Text::BildfolgeNochInVorbereitung => "La série de photos se prépare encore.",
        Text::AngleichenFensterZuSchmal => {
            "la fenêtre est trop étroite\u{202f}; rien n’a été affiché ni réglé"
        }
        Text::AngleichenZeigtSchon => "l’autre volet de fichiers montre déjà ce dossier",
        Text::AngleichenEingeblendetZeigtSchon => {
            "l’autre volet de fichiers a été affiché et montre déjà ce dossier"
        }
        Text::NeuerungenOhneAblageordner => {
            "il n’y a pas de dossier de données, et donc pas de fichiers qui pourraient être en retard sur cette version"
        }
        Text::NeuerungenGesperrt => {
            "les nouveautés ne peuvent pas être consultées\u{a0}: le verrou d’écriture du dossier de données ne peut pas être pris ({fehler})"
        }
        Text::WerksOhneAblageordner => {
            "Il n’y a pas de dossier de données, et donc rien à réinitialiser."
        }
        Text::WerksGesperrt => {
            "Rien n’a été réinitialisé\u{a0}: le verrou d’écriture du dossier de données ne peut pas être pris ({fehler})."
        }
        Text::BelegungNichtGesichert => {
            "les raccourcis s’appliquent, mais n’ont pas pu être enregistrés\u{a0}: {fehler}"
        }
        Text::BelegungOhneAblageordner => {
            "les raccourcis s’appliquent, mais sans dossier de données ils ne sont pas enregistrés et seront perdus à la fermeture"
        }
        Text::BelegungGesperrt => {
            "les raccourcis s’appliquent, mais ne sont pas enregistrés\u{a0}: le verrou d’écriture du dossier de données ne peut pas être pris ({fehler})"
        }
        Text::OrtKeinUtf8 => {
            "L’emplacement choisi ne peut pas être écrit dans settings.toml\u{a0}: son chemin n’est pas en UTF-8 valide"
        }
        Text::OrtOhneAblageordner => {
            "Il n’y a pas de dossier de données, et donc pas de settings.toml où KRK pourrait écrire l’emplacement\u{202f}; le dossier de notes reste où il est"
        }
        Text::OrtGesperrt => {
            "L’emplacement ne peut pas être écrit dans settings.toml\u{a0}: le verrou d’écriture du dossier de données ne peut pas être pris ({fehler})\u{202f}; le dossier de notes reste où il est"
        }
        Text::LoeschblattSchaltflaeche => "Mettre à la Corbeille",
        Text::LoeschblattSchaltflaecheEndgueltig => "Supprimer définitivement",
        Text::NichtsAusgewaehlt => "rien n’est sélectionné",
        Text::FrageAbgebrochen => {
            "erreur interne : la question adressée au disque a été interrompue"
        }
        Text::WartetAufDiePlatte => "en attente du disque…",
        Text::StapelKeineRegel => {
            "rien à renommer\u{a0}: aucune règle n’a pu être construite à partir des champs"
        }
        Text::StapelJedeZeileMitHinweis => "rien à renommer\u{a0}: chaque ligne porte une remarque",
        Text::QuelleUndZielDerselbeOrdner => "la source et la destination sont le même dossier",
        Text::VorgangNichtGestartet => "l’opération n’a pas pu démarrer\u{a0}: {fehler}",
        Text::VorschauKeineDateiZumBearbeiten => "l’Aperçu ne montre aucun fichier à modifier",
        Text::QuicknoteFensterZuSchmal => "La fenêtre est trop étroite pour la Quicknote.",
        Text::SitzungNichtGesichert => "la session n’a pas pu être enregistrée\u{a0}: {fehler}",
        Text::WeitereInstanzOhneBuendel => {
            "KRK ne s’exécute pas depuis un bundle\u{202f}; une autre instance ne démarre que le KRK.app construit"
        }
        Text::AuswurfDateifensterZeigt => {
            "{name} a été éjecté\u{202f}; le volet de fichiers montre maintenant {ziel}"
        }
        Text::StartOhneSitzungsrecht => {
            "une autre instance de KRK est déjà en cours\u{202f}; les onglets et la disposition de cette fenêtre ne seront pas enregistrés"
        }
        Text::StartNeuerungenNichtVermerkt => {
            "impossible de noter que les nouveautés de cette version ont été signalées\u{202f}; le message reviendra au prochain démarrage\u{a0}: {fehler}"
        }
        Text::StartSitzungsrechtNichtAngefordert => {
            "le droit de session ne peut pas être demandé, la session ne sera pas enregistrée\u{a0}: {fehler}"
        }
        Text::StartLesezeichenNichtGeladen => {
            "les signets n’ont pas pu être chargés, le verrou d’écriture du dossier de données ne peut pas être pris\u{a0}: {fehler}"
        }
        Text::LeisteUeberschriftVerbindungen => "Connexions",
        Text::LeisteSinnbildVerbindung => "Connexion",
        Text::KontextVerbinden => "Se connecter…",
        Text::VerbindungGeheimnisseImKlartext => {
            "secrets.txt n’est pas chiffré dans le dossier de notes. Ouvrez-le une fois avec \
             F4 pour que KRK le chiffre, puis relancez la connexion."
        }
        Text::VerbindungGeheimnisseUnterAndererPin => {
            "secrets.txt, dans le dossier de notes, n’est pas encore protégé par le code PIN \
             commun. Ouvrez-le une fois avec F4, puis relancez la connexion."
        }
        Text::VerbindungKeinEintrag => "Aucune entrée «\u{a0}{name}\u{a0}» dans secrets.txt.",
        Text::VerbindungMehrdeutig => {
            "{zahl} entrées de secrets.txt s’appellent «\u{a0}{name}\u{a0}»\u{202f}; la connexion attend un nom unique."
        }
        Text::VerbindungLaeuftSchon => "Une connexion est déjà en cours.",
        Text::EditorWartetAufTresorgang => {
            "«\u{a0}Se connecter…\u{a0}» ou une connexion utilise secrets.txt en ce moment\u{202f}; patientez, puis ouvrez-le."
        }
        Text::VerbindungLaeuft => "Connexion à «\u{a0}{name}\u{a0}» …",
        Text::VerbindungEingehaengt => "«\u{a0}{name}\u{a0}» est connecté\u{a0}: {pfad}",
        Text::VerbindungSchonVerbunden => "«\u{a0}{name}\u{a0}» est déjà connecté.",
        Text::VerbindungUebergeben => "«\u{a0}{name}\u{a0}» a été transmis au système.",
        Text::VerbindungUebergabeAbgewiesen => "Le système n’a pas accepté «\u{a0}{name}\u{a0}».",
        Text::VerbindungAnmeldungAbgewiesen => {
            "L’identification auprès de «\u{a0}{name}\u{a0}» a été refusée."
        }
        Text::VerbindungNichtErreichbar => "«\u{a0}{name}\u{a0}» est injoignable.",
        Text::VerbindungFehlercode => {
            "Impossible de connecter «\u{a0}{name}\u{a0}» (erreur {code})."
        }
        Text::VerbindungUngueltigeUrl => {
            "L’adresse de «\u{a0}{name}\u{a0}» ne donne pas d’URL valide."
        }
        Text::VerbindungKeineAuswahl => {
            "Aucune connexion n’est sélectionnée dans la barre latérale."
        }
        Text::FernVerbindungAbgewiesen => {
            "Impossible de connecter «\u{a0}{name}\u{a0}»\u{a0}: {grund}"
        }
        Text::FernRechnerschluesselUnbekannt => {
            "La clé de l’hôte {rechner} est inconnue\u{202f}; «\u{a0}{name}\u{a0}» ne se connectera que lorsqu’elle figurera dans known_hosts."
        }
        Text::FernRechnerschluesselNichtGeholt => {
            "La clé de l’hôte {rechner} est inconnue et n’a pas pu être récupérée\u{202f}; «\u{a0}{name}\u{a0}» ne se connecte pas\u{a0}: {grund}"
        }
        Text::FernRechnerschluesselNichtEingetragen => {
            "Impossible d’ajouter les clés de «\u{a0}{name}\u{a0}» à {datei}\u{a0}: {grund}"
        }
        Text::RechnerschluesselFrage => "Hôte inconnu {rechner}, port {port}",
        Text::RechnerschluesselErlaeuterung => {
            "«\u{a0}{name}\u{a0}» se connecte à un hôte dont ssh ne connaît pas encore la clé. Comparez les empreintes avec celles que publie l’exploitant de l’hôte\u{a0}:\n\n{abdruecke}\n\n«\u{a0}Accepter\u{a0}» ajoute les clés à {datei} et établit la connexion. Retour et Esc annulent, Cmd+Retour accepte."
        }
        Text::RechnerschluesselAbdruck => "{typ}  {abdruck}",
        Text::RechnerschluesselAnnehmen => "Accepter",
        Text::FernStartordnerFehlt => {
            "«\u{a0}{name}\u{a0}» est connecté, mais {pfad} n’est pas un dossier\u{202f}; {heim} est affiché."
        }
        Text::AmFernenOrtNichtVerfuegbar => {
            "Ce n’est pas possible dans un dossier situé sur un serveur."
        }
        Text::ImArchivNichtVerfuegbar => "Ce n’est pas possible dans une archive.",
        Text::InDatenbankNichtVerfuegbar => "Ce n’est pas possible dans une base de données.",
        Text::ArchivAmFernenOrt => {
            "Une archive sur un serveur ne s’ouvre pas comme un dossier\u{202f}; copiez-la d’abord ici."
        }
        Text::ArchivImArchiv => {
            "Une archive dans une archive ne s’ouvre pas comme un dossier\u{202f}; copiez-la d’abord à l’extérieur."
        }
        Text::ArchivUngueltig => {
            "{datei} n’est pas une archive lisible au format {format}\u{a0}: {grund}"
        }
        Text::DatenbankUngueltig => {
            "{datei} n’est pas une base de données SQLite lisible\u{a0}: {grund}"
        }
        Text::ArchivKeineDatei => "{datei} n’est pas un fichier ordinaire.",
        Text::ArchivZuGross => "{datei} contient plus de {grenze} entrées et n’est pas affichée.",
        Text::ArchivOrdnerFehlt => {
            "Le dossier {ort} n’existe plus dans l’archive\u{202f}; affichage de {ziel}."
        }
        Text::ArchivDateiFehlt => "L’archive {datei} n’existe plus\u{202f}; affichage de {ordner}.",
        Text::ArchivAlleinLesbar => "Cette archive est en lecture seule.",
        Text::DatenbankAlleinLesbar => "Cette base de données est en lecture seule.",
        Text::FernVerbindungGetrennt => {
            "La connexion «\u{a0}{name}\u{a0}» est interrompue\u{202f}; un clic sur la connexion la rétablit."
        }
        Text::VerbindenErstSichern => {
            "secrets.txt a des modifications non enregistrées dans l’éditeur\u{202f}; enregistrez avant de vous connecter."
        }
        Text::VerbindenPinNochNichtGesichert => {
            "secrets.txt est ouvert dans l’éditeur avec un nouveau code PIN et n’a jamais été enregistré\u{202f}; enregistrez avant de vous connecter."
        }
        Text::VerbindenEditorLaedt => {
            "secrets.txt est encore en cours d’ouverture dans l’éditeur\u{202f}; attendez qu’il soit ouvert avant de vous connecter."
        }
        Text::VerbindenAngelegt => {
            "«\u{a0}{name}\u{a0}» figure dans secrets.txt et parmi les connexions."
        }
        Text::VerbindenOhneLesezeichen => {
            "«\u{a0}{name}\u{a0}» figure dans secrets.txt\u{202f}; le signet manque."
        }
        Text::VerbindungsmarkeKeineAuswahl => {
            "Aucune entrée n’est sélectionnée dans le tableau\u{202f}; le signet est créé pour l’entrée sélectionnée."
        }
        Text::VerbindungsmarkeNameLeer => {
            "L’entrée sélectionnée n’a pas de nom\u{202f}; un signet ne retrouve son entrée que par son nom."
        }
        Text::VerbindungsmarkeOhneProtokoll => {
            "«\u{a0}{name}\u{a0}» n’indique aucun protocole\u{202f}; sans protocole, KRK ne se connecte pas, et aucun signet n’est créé."
        }
        Text::VerbindungsmarkeProtokollUnbekannt => {
            "«\u{a0}{name}\u{a0}» indique le protocole «\u{a0}{protokoll}\u{a0}», que KRK ne connaît pas\u{202f}; aucun signet n’est créé. Protocoles connus\u{a0}: {bekannte}."
        }
        Text::VerbindungsmarkeMehrdeutig => {
            "{zahl} entrées de secrets.txt s’appellent «\u{a0}{name}\u{a0}»\u{202f}; un clic n’en trouverait aucune, et aucun signet n’est créé."
        }
        Text::VerbindungsmarkeSchonDa => {
            "Un signet sur «\u{a0}{name}\u{a0}» figure déjà parmi les connexions."
        }
        Text::VerbindungsmarkeErstSichern => {
            "secrets.txt n’est pas enregistré dans l’éditeur\u{202f}; enregistrez avant de créer le signet."
        }
        Text::VerbindungsmarkeEditorLaedt => {
            "secrets.txt est encore en cours d’ouverture dans l’éditeur\u{202f}; attendez qu’il soit ouvert avant de créer le signet."
        }
        Text::VerbindungsmarkeNurNotizordner => {
            "Les connexions se créent uniquement à partir du secrets.txt du dossier de notes\u{202f}; le fichier ouvert dans l’éditeur se trouve dans un autre dossier."
        }
        Text::VerbindungsmarkeAngelegt => "Signet «\u{a0}{name}\u{a0}» créé parmi les connexions.",
        Text::VerbindungAusEintragKeineAuswahl => {
            "Aucune entrée n’est sélectionnée dans le tableau\u{202f}; KRK se connecte à l’entrée sélectionnée."
        }
        Text::VerbindungAusEintragNameLeer => {
            "L’entrée sélectionnée n’a pas de nom\u{202f}; pour se connecter, KRK ne la retrouve que par son nom."
        }
        Text::VerbindungAusEintragOhneProtokoll => {
            "«\u{a0}{name}\u{a0}» n’indique aucun protocole\u{202f}; sans protocole, KRK ne se connecte pas."
        }
        Text::VerbindungAusEintragProtokollUnbekannt => {
            "«\u{a0}{name}\u{a0}» indique le protocole «\u{a0}{protokoll}\u{a0}», que KRK ne connaît pas. Protocoles connus\u{a0}: {bekannte}."
        }
        Text::VerbindenNameVergeben => "secrets.txt contient déjà une entrée «\u{a0}{name}\u{a0}».",
        Text::VerbindenNichtEingetragen => {
            "Impossible d’inscrire «\u{a0}{name}\u{a0}» dans secrets.txt\u{a0}: {grund}"
        }
        Text::VerbindenFrage => "Nouvelle connexion",
        Text::VerbindenHinweis => {
            "Les champs sont chiffrés dans secrets.txt. Seul le nom apparaît dans la barre latérale."
        }
        Text::VerbindenFeldName => "Nom\u{a0}:",
        Text::VerbindenFeldProtokoll => "Protocole\u{a0}:",
        Text::VerbindenFeldAdresse => "Adresse\u{a0}:",
        Text::VerbindenFeldKonto => "Compte\u{a0}:",
        Text::VerbindenFeldPasswort => "Mot de passe\u{a0}:",
        Text::VerbindenFeldNotizen => "Notes\u{a0}:",
        Text::VerbindenNameLeer => "Le nom est vide.",
        Text::VerbindenKeineUrl => {
            "Le protocole et l’adresse ne donnent pas d’URL valide, par exemple à cause d’une espace dans le nom de l’ordinateur."
        }
    }
}

/// Einzahl und Mehrzahl zu einem franzoesischen Zahlwort.
pub(in super::super) const fn zahlwort(schluessel: Zahlwort) -> (&'static str, &'static str) {
    match schluessel {
        Zahlwort::Byte => ("{n} octet", "{n} octets"),
        Zahlwort::NeuerungenEintraegeIn => ("{n} entrée dans {datei}", "{n} entrées dans {datei}"),
        Zahlwort::MarkeGeaendert => ("{n} modifié", "{n} modifiés"),
        Zahlwort::MarkeVorgemerkt => ("{n} indexé", "{n} indexés"),
        Zahlwort::MarkeNeu => ("{n} nouveau", "{n} nouveaux"),
        Zahlwort::MarkeKonflikt => ("{n} en conflit", "{n} en conflit"),
        Zahlwort::MarkeUmbenannt => ("{n} renommé", "{n} renommés"),
        Zahlwort::MarkeUnbekannt => ("{n} inconnu", "{n} inconnus"),
        Zahlwort::StatuszeileDateienZuGross => (
            ", un fichier trop volumineux",
            ", {n} fichiers trop volumineux",
        ),
        Zahlwort::StatuszeileDateienNurInDerCloud => (
            ", un fichier uniquement dans le cloud",
            ", {n} fichiers uniquement dans le cloud",
        ),
        Zahlwort::StatuszeileMarkierungenAusgeblendet => {
            (", une marque masquée", ", {n} marques masquées")
        }
        Zahlwort::BildfolgeGrenzeFotos => ("après {n} photo", "après {n} photos"),
        Zahlwort::BildfolgeGrenzeOrdner => ("après {n} dossier", "après {n} dossiers"),
        Zahlwort::BildfolgeGrenzeEintraege => {
            ("à {n} entrée d’un dossier", "à {n} entrées d’un dossier")
        }
        Zahlwort::Eintraege => ("une entrée", "{n} entrées"),
        Zahlwort::AusgewaehltePositionen => {
            ("une position sélectionnée", "{n} positions sélectionnées")
        }
        Zahlwort::Ordner => ("un dossier", "{n} dossiers"),
        Zahlwort::VorgangUebersprungen => (", une entrée ignorée", ", {n} entrées ignorées"),
        Zahlwort::VorgangAusgelassen => (
            ", une entrée écartée comme destination de ce passage",
            ", {n} entrées écartées comme destination de ce passage",
        ),
        Zahlwort::UebersprungenFrage => {
            ("Une entrée a été ignorée", "{n} entrées ont été ignorées")
        }
        Zahlwort::EinfuegenDateiverweise => (
            "non collé\u{a0}: le presse-papiers contient {n} référence de fichier",
            "non collé\u{a0}: le presse-papiers contient {n} références de fichiers",
        ),
        Zahlwort::LoeschfrageEintraege => (
            "Mettre cette entrée {grund}à la Corbeille\u{202f}?",
            "Mettre ces {n} entrées {grund}à la Corbeille\u{202f}?",
        ),
        Zahlwort::LoeschfrageEndgueltig => (
            "Supprimer cette entrée {grund}définitivement\u{202f}?",
            "Supprimer ces {n} entrées {grund}définitivement\u{202f}?",
        ),
        Zahlwort::StartMeldungen => (
            "Il y a eu un message au démarrage",
            "Il y a eu {n} messages au démarrage",
        ),
        Zahlwort::StapelFrage => ("Renommer une entrée", "Renommer {n} entrées par lot"),
        Zahlwort::StapelEintraege => ("{n} entrée", "{n} entrées"),
        Zahlwort::StapelWerdenUmbenannt => ("{n} sera renommée", "{n} seront renommées"),
        Zahlwort::StapelBleibenStehen => ("{n} reste inchangée", "{n} restent inchangées"),
        Zahlwort::EditorTrefferErsetzt => ("un résultat remplacé", "{n} résultats remplacés"),
        Zahlwort::EditorZeilenHinterDerLetzten => (
            "le fichier a {n} ligne\u{202f}; le curseur est à la fin du fichier",
            "le fichier a {n} lignes\u{202f}; le curseur est à la fin du fichier",
        ),
        Zahlwort::QuicknoteKopiert => (
            "La Quicknote est dans le presse-papiers\u{a0}: {n} caractère.",
            "La Quicknote est dans le presse-papiers\u{a0}: {n} caractères.",
        ),
        Zahlwort::ProtokolltextKopiert => (
            "Le compte rendu est dans le presse-papiers\u{a0}: {n} caractère.",
            "Le compte rendu est dans le presse-papiers\u{a0}: {n} caractères.",
        ),
        Zahlwort::BildfolgeVorbereitet => (
            "La série de photos se prépare\u{a0}: {n} photo.",
            "La série de photos se prépare\u{a0}: {n} photos.",
        ),
        Zahlwort::AuswurfDateifensterUndVerdeckteTabs => (
            "{name} a été éjecté\u{202f}; le volet de fichiers et un onglet masqué montrent maintenant {ziel}",
            "{name} a été éjecté\u{202f}; le volet de fichiers et {n} onglets masqués montrent maintenant {ziel}",
        ),
        Zahlwort::AuswurfVerdeckteTabs => (
            "{name} a été éjecté\u{202f}; un onglet masqué montre maintenant {ziel}",
            "{name} a été éjecté\u{202f}; {n} onglets masqués montrent maintenant {ziel}",
        ),
        Zahlwort::GekuerztWeitere => ("… et {n} autre", "… et {n} autres"),
        Zahlwort::FernNamenUebersprungen => (
            "Un nom a été ignoré\u{a0}: il n’est pas en UTF-8 ou n’est pas un nom de fichier valide.",
            "{n} noms ont été ignorés\u{a0}: ils ne sont pas en UTF-8 ou ne sont pas des noms de fichier valides.",
        ),
        Zahlwort::ArchivNamenAusgelassen => (
            "Un nom de l’archive a été omis\u{a0}: il est dangereux ou en double.",
            "{n} noms de l’archive ont été omis\u{a0}: ils sont dangereux ou en double.",
        ),
        Zahlwort::TrenntextZeilen => ("une ligne", "{n} lignes"),
        Zahlwort::TrenntextSpalten => ("une colonne", "{n} colonnes"),
        Zahlwort::TrenntextZeilenEingefuegt => (
            "une ligne insérée\u{202f}; cmd+z l’annule",
            "{n} lignes insérées\u{202f}; cmd+z les annule",
        ),
        Zahlwort::TrenntextSpaltenGeloescht => (
            "une colonne supprimée\u{202f}; cmd+z la rétablit",
            "{n} colonnes supprimées\u{202f}; cmd+z les rétablit",
        ),
        Zahlwort::SqliteBlob => ("[BLOB, {n} octet]", "[BLOB, {n} octets]"),
        Zahlwort::SqliteZeilen => ("{n} ligne", "{n} lignes"),
        Zahlwort::SqliteZeilenVon => ("{gezeigt} sur une ligne", "{gezeigt} sur {n} lignes"),
        Zahlwort::PinDateienUmgestellt => (
            "le nouveau code PIN est en vigueur et protège un secrets.txt",
            "le nouveau code PIN est en vigueur et protège {n} fichiers de secrets",
        ),
        Zahlwort::PinDateienNichtUmgestellt => (
            "Un fichier de secrets n’a pas le nouveau code PIN",
            "{n} fichiers de secrets n’ont pas le nouveau code PIN",
        ),
    }
}

/// Der franzoesische Name eines Kommandos: der Eintrag des Hauptmenues, der
/// Belegungsansicht und jeder Konfliktmeldung.
pub(in super::super) const fn kommandoname(schluessel: Kommando) -> &'static str {
    match schluessel {
        Kommando::AuswahlHoch => "Monter la sélection d’une entrée",
        Kommando::AuswahlRunter => "Descendre la sélection d’une entrée",
        Kommando::SeiteHoch => "Monter la sélection d’une page d’écran",
        Kommando::SeiteRunter => "Descendre la sélection d’une page d’écran",
        Kommando::Listenanfang => "Au début de la liste",
        Kommando::Listenende => "À la fin de la liste",
        Kommando::Oeffnen => "Entrer dans le dossier sélectionné",
        Kommando::OrdnerAufwaerts => "Vers le dossier parent",
        Kommando::OrtZurueck => "Emplacement précédent de l’onglet",
        Kommando::OrtVor => "Emplacement suivant de l’onglet",
        Kommando::OrdnerDerDatei => "Afficher le dossier du fichier affiché",
        Kommando::OrdnerAngleichen => "Placer l’autre volet de fichiers sur ce dossier",
        Kommando::Pfadeingabe => "Saisir un chemin et y aller",
        Kommando::MarkierungUmschalten => "Marquer l’entrée et passer à la suivante",
        Kommando::AlleMarkieren => "Marquer toutes les entrées",
        Kommando::MarkierungAufheben => "Supprimer toutes les marques",
        Kommando::MarkierungUmkehren => "Inverser les marques",
        Kommando::SortierungName => "Trier par nom",
        Kommando::SortierungGroesse => "Trier par taille",
        Kommando::SortierungDatum => "Trier par date de modification",
        Kommando::SortierungTyp => "Trier par type",
        Kommando::SortierrichtungUmkehren => "Inverser l’ordre de tri",
        Kommando::VersteckteUmschalten => "Afficher ou masquer les fichiers cachés",
        Kommando::SpalteGroesseUmschalten => "Afficher ou masquer la colonne Taille",
        Kommando::SpalteDatumUmschalten => "Afficher ou masquer la colonne Date de modification",
        Kommando::SpalteTypUmschalten => "Afficher ou masquer la colonne Type",
        Kommando::TiefeSucheUmschalten => "Activer ou désactiver la recherche en profondeur",
        Kommando::InhaltssucheUmschalten => "Activer ou désactiver la recherche dans le contenu",
        Kommando::ZwischenablageSpringen => "Aller au contenu du Presse-papiers",
        Kommando::ZwischenablageAnsehen => "Afficher le Presse-papiers",
        Kommando::TabNeu => "Ouvrir un nouvel onglet",
        Kommando::TabSchliessen => "Fermer l’onglet actif",
        Kommando::TabNaechster => "Onglet suivant",
        Kommando::TabVoriger => "Onglet précédent",
        Kommando::FensterWechseln => "Changer de volet de fichiers actif",
        Kommando::LeisteUmschalten => "Afficher ou masquer la barre des signets et des volumes",
        Kommando::ErstesFensterUmschalten => "Afficher ou masquer le volet de fichiers gauche",
        Kommando::ZweitesFensterUmschalten => "Afficher ou masquer le second volet de fichiers",
        Kommando::VorschauUmschalten => "Afficher ou masquer l’Aperçu",
        Kommando::FensterEinblenden => "Afficher la fenêtre",
        Kommando::FensterSchliessen => "Fermer la fenêtre",
        Kommando::BereichVerbreitern => "Élargir la zone active",
        Kommando::BereichVerschmaelern => "Rétrécir la zone active",
        Kommando::Kopieren => "Copier dans l’autre volet",
        Kommando::Verschieben => "Déplacer vers l’autre volet",
        Kommando::InPapierkorb => "Mettre à la Corbeille",
        Kommando::Abbrechen => "Annuler l’opération en cours",
        Kommando::OrdnerAnlegen => "Nouveau dossier",
        Kommando::DateiAnlegen => "Nouveau fichier vide",
        Kommando::UmbenennenStapel => "Renommer par lot",
        Kommando::Umbenennen => "Renommer",
        Kommando::TerminalOeffnen => "Ouvrir le dossier dans le Terminal",
        Kommando::ImTerminalBearbeiten => "Modifier dans le Terminal",
        Kommando::OrdnerpfadKopieren => "Copier le chemin du dossier affiché",
        Kommando::EintragspfadKopieren => "Copier le chemin de l’entrée",
        Kommando::MitStandardprogrammOeffnen => "Ouvrir avec l’application par défaut",
        Kommando::Teilen => "Partager",
        Kommando::LesezeichenAnlegen => "Ajouter un signet",
        Kommando::LesezeichenUmbenennen => "Renommer le signet",
        Kommando::LesezeichenLoeschen => "Supprimer le signet",
        Kommando::LesezeichenHoch => "Déplacer le signet vers le haut",
        Kommando::LesezeichenRunter => "Déplacer le signet vers le bas",
        Kommando::VerbindungHerstellen => "Établir la connexion",
        Kommando::VerbindungAusEintrag => "Établir la connexion depuis secrets.txt",
        Kommando::FokusLeiste => "Focus sur la barre des signets et des volumes",
        Kommando::FokusDateifenster => "Focus de retour sur le volet de fichiers",
        Kommando::FokusVorschau => "Focus sur l’Aperçu",
        Kommando::Bearbeiten => "Modifier",
        Kommando::EditorRundweg => "Vers l’Éditeur et retour",
        Kommando::FokusEditor => "Focus sur l’Éditeur",
        Kommando::EditorSchliessen => "Fermer l’Éditeur",
        Kommando::EditorUmschalten => "Afficher ou masquer l’Éditeur",
        Kommando::EditorAnsichtUmschalten => "Basculer entre vue brute et vue formatée",
        Kommando::EditorSichern => "Enregistrer",
        Kommando::EditorZeileSpringen => "Atteindre la ligne",
        Kommando::EditorSuchen => "Rechercher dans le texte",
        Kommando::EditorWeitersuchen => "Rechercher le suivant",
        Kommando::EditorRueckwaertsSuchen => "Rechercher le précédent",
        Kommando::EditorErsetzen => "Remplacer",
        Kommando::EditorAlleErsetzen => "Tout remplacer",
        Kommando::QuicknoteUmschalten => "Ouvrir ou fermer la Quicknote",
        Kommando::QuicknoteKopieren => "Copier la Quicknote et la fermer",
        Kommando::QuicknoteLeeren => "Vider la Quicknote",
        Kommando::QuicknoteSinglestrip => "Quicknote\u{a0}: commande sur une ligne (Singlestrip)",
        Kommando::QuicknoteFormat => "Quicknote\u{a0}: mettre en forme le texte (Format)",
        Kommando::EintragHinzufuegen => "Ajouter une entrée",
        Kommando::EintragBearbeiten => "Modifier l’entrée",
        Kommando::EintragHoch => "Entrée vers le haut",
        Kommando::EintragRunter => "Entrée vers le bas",
        Kommando::EintragLoeschen => "Supprimer l’entrée",
        Kommando::TrenntextZeileEinfuegen => "Insérer une ligne au-dessus",
        Kommando::TrenntextSpalteEinfuegen => "Insérer une colonne à gauche",
        Kommando::TrenntextSpalteAnhaengen => "Ajouter une colonne",
        Kommando::TrenntextSpalteLoeschen => "Supprimer les colonnes",
        Kommando::TrenntextTrennzeichenWechseln => "Changer de séparateur",
        Kommando::AufgabeAbhaken => "Cocher ou rouvrir la tâche",
        Kommando::PinAendern => "Modifier le code PIN",
        Kommando::BelegungAnsehen => "Afficher les raccourcis clavier",
        Kommando::BelegungsdateiAnsehen => "Ouvrir le fichier des raccourcis clavier",
        Kommando::Beenden => "Quitter KRK",
        Kommando::WeitereInstanz => "Lancer une autre instance",
        Kommando::Notizordner => "Ouvrir le dossier de notes",
        Kommando::ProtokollAnlegen => "Créer un compte rendu",
        Kommando::OrtWaehlen => "Choisir l’emplacement…",
        Kommando::VorschauVergroessern => "Agrandir l’Aperçu",
        Kommando::VorschauVerkleinern => "Réduire l’Aperçu",
        Kommando::VorschauAusgangsgroesse => "Aperçu à la taille d’origine",
        Kommando::GitBereichUmschalten => "Afficher ou masquer la zone Git",
        Kommando::FokusGit => "Focus sur la zone Git",
        Kommando::SpalteMarkeUmschalten => "Afficher ou masquer la colonne Marque",
        Kommando::NeuerungenZeigen => "Afficher les nouveautés",
        Kommando::Werkseinstellungen => "Réinitialiser aux réglages d’usine…",
        Kommando::BildVor => "Image suivante",
        Kommando::BildZurueck => "Image précédente",
        Kommando::ZumBild => "Aller à l’image affichée",
    }
}

/// Der franzoesische Name einer vom Hauptmenue zugestellten Funktion.
pub(in super::super) const fn zugestellt_name(schluessel: Zugestellt) -> &'static str {
    match schluessel {
        Zugestellt::FilterEinfuegen => "Coller dans le filtre",
        Zugestellt::TextAusschneiden => "Couper",
        Zugestellt::TextKopieren => "Copier",
        Zugestellt::TextEinfuegen => "Coller",
        Zugestellt::TextAllesAuswaehlen => "Tout sélectionner",
        Zugestellt::TextRueckgaengig => "Annuler",
        Zugestellt::TextWiederholen => "Rétablir",
    }
}
