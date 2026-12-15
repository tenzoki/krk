//! Die Textflaeche des eingebauten Editors: eine `NSTextView` in einer
//! `NSScrollView`, angebunden an das Modell aus [`crate::editormodell`]
//! (C1 bis C6).
//!
//! ```text
//! ┌──────────────────────────────┐
//! │ • lies.md                    │  der Kopf: Dateiname und Abweichungszeichen
//! ├──────────────────────────────┤
//! │ NSScrollView                 │  der fuenfte Bereich der Fensterzeile
//! │  ┌────┬─────────────────────┐│
//! │  │ 12 │ NSTextView          ││  editierbar, ein Textspeicher
//! │  └────┴─────────────────────┘│  links die Nummernspalte aus C10
//! └──────────────────────────────┘
//! ```
//!
//! # Der Kreis, den diese Datei schliesst
//!
//! ```text
//!   F4 ──> datei_oeffnen(Pfad, Herkunft) ──> Editormodell::oeffnen ──┐
//!                                                    │ Arbeitsfaden  │
//!   Einzugstakt (1/60 s) ──> Editormodell::einziehen <───────────────┘
//!            │
//!            ├─ Geoeffnet ──> stand_einsetzen ──> NSTextView
//!            └─ jeder Ausgang ──> melden(Ausgang, Herkunft) ──> Anwendungsdelegierter
//!                                                 │ Zurueckgehalten: Blatt
//!   zurueckgehaltenes_uebernehmen  <───────────────┤ (sichern / verwerfen)
//!   zurueckgehaltenes_fallenlassen <───────────────┘ (abbrechen)
//!
//!   opt+cmd+e ──> Blatt ──> schliessen ──> stand_einsetzen, kopf_nachziehen
//!   cmd+e (im Editor) ─┘ derselbe Weg, und die Vorschau kommt danach zurueck
//!
//!   Tippen ──> textDidChange: ──> Editormodell::bearbeiten ──> kopf_nachziehen
//!                                          │ gewandelt
//!                                          └> flaeche_richten ──> NSTextView
//!
//!   cmd+s ──> sichern ──> Editormodell::sichern ──┬─ gelungen ─> kopf_nachziehen
//!                                                 └─ jeder Ausgang ─> nach oben
//! ```
//!
//! **Die Herkunft reist in der Kette und liegt nicht daneben.**
//! [`Oeffnungsherkunft`] ist ein Pflichtargument von
//! [`Editorbereich::datei_oeffnen`] und kommt mit jedem Ausgang durch den
//! [`Ausgangsmelder`] zurueck. Wer den Editor eine Datei aufnehmen laesst, sagt
//! damit, wer sie verlangt hat — ein Aufruf, der es nicht sagt, uebersetzt
//! nicht, und zwar von jeder Stelle des Programms aus und nicht nur aus dem
//! Anwendungsdelegierten. Bis zum 260810 stand die Angabe als Feld beim
//! Delegierten und war allein dort erzwungen; die beiden Datensaetze dazu sind
//! `issues/260810-0418_*_ein-f4-waehrend-der-wiederherstellung-erbt-die-marke-aus-sitzung.md`
//! und
//! `issues/260810-1028_*_die-herkunft-eines-oeffnens-ist-im-delegierten-erzwungen-und-nicht-am-editorbereich.md`.
//!
//! **Der untere Pfeil ist der Rueckweg, und ohne ihn ist das Modell blind.**
//! Bis S26 hatte [`Editormodell::bearbeiten`] keinen Aufrufer: das Getippte
//! stand allein in der `NSTextView`, `hat_ungesicherten_stand` blieb `false`,
//! und ein Sichern schriebe den Plattenstand zurueck und meldete Erfolg
//! (`issues/260809-2148_*_s25-sichern-schriebe-den-plattenstand-weil-die-rueckschreibung-erst-s26-baut.md`).
//! `textDidChange:` ist die eine Stelle, die AppKit dafuer vorsieht.
//!
//! **Und diese eine Stelle deckt Rueckgaengig und Wiederherstellen nur auf
//! TextKit 1.** Gemessen am 260810 auf macOS 15.7.7 (Build 24G720), dreimal
//! reproduziert: eine `NSTextView` auf TextKit 2 aendert bei einem `undo` ihren
//! Text, **ohne** `textDidChange:` zu verschicken; auf TextKit 1 verschickt sie
//! genau eines, mit dem schon zurueckgenommenen Text. Einziger Unterschied ist der
//! Zugriff auf `layoutManager`, und der laesst AppKit auf den aelteren
//! `NSLayoutManager` zurueckfallen. KRKs Flaeche ist deshalb TextKit 1, und das
//! ist seit dem 260810-1243 **Absicht mit ihrem Grund**: [`textflaeche_bauen`]
//! fasst den Verwalter eigens an, und
//! `die_gebaute_flaeche_steht_auf_textkit_1`
//! haelt den Bau an, wenn jemand den Rueckfall wegnimmt. Vorher entstand er als
//! Nebenwirkung von `textmerkmale::zuruecksetzen` und von
//! [`super::nummernspalte`], die den Verwalter aus einem anderen Grund
//! anfassen, und ein Nachziehen der
//! Nummernspalte auf `NSTextLayoutManager` haette bei gruenem Bau und gruenen
//! Proben ein `cmd+s` hinterlassen, das den zurueckgenommenen Text sichert
//! (`issues/260810-1243_*_dass-ein-cmd-z-ueberhaupt-im-modell-ankommt-haengt-an-textkit-1-und-das-steht-nirgends-als-tragend.md`).
//! **Dass `undo` auf TextKit 1 ein `textDidChange:` verschickt, ist gemessen und
//! nicht von Apple zugesagt**; was hier verlangt ist, ist die benannte
//! Abhaengigkeit und nicht ihre Beseitigung.
//!
//! **`setString:` loest den Rueckweg nicht aus.** Eine `NSTextView` meldet ihrem
//! Delegierten allein die Aenderungen des Nutzers; ein programmatisch gesetzter
//! Text laeuft an `didChangeText` vorbei. Darauf ruht, dass eine frisch
//! geoeffnete Datei nicht sofort als geaendert gilt — sichtbar wird ein Bruch
//! dieser Annahme sofort, naemlich als Abweichungszeichen am Kopf einer eben
//! geoeffneten Datei.
//!
//! **Die Nummernspalte ist nicht hier gebaut, sondern eingehaengt.**
//! [`super::nummernspalte`] haelt sie, und die Vorschau haengt dieselbe Klasse
//! ein; C10 sagt eine Anzeige fuer beide Flaechen zu und nicht zwei aehnliche.
//! Im Editor steht sie immer: der Spec laesst sie nicht abschalten.
//!
//! # Zwei Flaechen fuer eine Formatansicht
//!
//! **Jede `tasks.txt`, an jedem Ort, zeigt die Formatansicht als Tabelle**, und
//! ebenso `secrets.txt` im erkannten Notizordner
//! ([`super::eintragsansicht`]), deckungsgleich mit der Rolle der Textflaeche;
//! jede andere Datei und jede Datei in der Rohansicht zeigt die Textflaeche.
//! Welche der beiden zu sehen ist, folgt aus der [`Editorform`], die
//! [`editorform`] aus Ansicht und Dateityp ableitet, und gewechselt wird an
//! einer Stelle, [`Editorbereich::flaeche_waehlen`], und nur bei einem Wechsel
//! von Datei oder Ansicht:
//!
//! ```text
//!   Oeffnen, Schliessen, ctrl+cmd+e ──> flaeche_waehlen ──> tauschschritte
//!                                                         └> tausch_ausfuehren
//!   Umbau, cmd+z, Tippen ──> stand_erneuern / text_zurueckschreiben
//!                                     └> tabelle_nachziehen (nur die Zeilen)
//! ```
//!
//! **Vor dem Text einer Protokolldatei steht ueber der Textflaeche eine
//! Schaltflaechenreihe** (Kopieren, Singlestrip, Format; `super::knopfzeile`).
//! Sie ist keine vierte Flaeche, sondern ein Streifen, den die Rolle der
//! Textflaeche ihr abgibt, und nachgefuehrt wird sie an derselben einen
//! Stelle, in [`Editorbereich::flaeche_waehlen`], vor der Frage nach dem
//! Tausch ([`Editorbereich::protokollknoepfe_nachfuehren`]).
//!
//! **Die Tabelle ist eine Sicht und kein zweiter Stand.** Eine Tabellenhandlung
//! rechnet der Kern aus dem alten Stand in einen neuen, und
//! [`Editorbereich::umbau_anwenden`] schreibt ihn auf dem Weg des Ersetzens ein:
//! ein Stand, ein Verwalter, ein Stapel. Nimmt ein `cmd+z` mit der Tabelle als
//! Ersthelfer eine Tipp-Handlung der ausgeblendeten Textflaeche zurueck, kommt
//! das ueber `textDidChange:` und [`Editorbereich::text_zurueckschreiben`] an,
//! und die Tabelle zieht von dort nach. Der Plan dazu ist
//! `260926-0050_*_plan-f2-oeffnet-krkhome-mit-notizen-aufgaben-geheimnissen.md`
//! im Arbeitspaket `260925-2356-f2-oeffnet-krkhome-statt-notizfenster`,
//! Schritt 3.2a, mit der Zweitlesung
//! `shared/consultations/260926-0107-zweitlesung-plan-f2-krkhome.md`.
//!
//! **Was hier steht und was im Modell.** Welche Datei der Editor haelt, ihr
//! Stand, ob er von der Datei abweicht, die Ansichtswahl, der Dateityp und der
//! Suchlauf wohnen in [`Editormodell`] und damit ausserhalb von `appkit/`.
//! Diese Datei setzt den gehaltenen Stand in die Textflaeche um und rechnet
//! ihn nicht nach. Derselbe Schnitt wie [`super::vorschau`] neben
//! [`crate::vorschaumodell`] und [`super::tabelle`] neben [`crate::tabs`].
//!
//! **Die Textflaeche geht als Objekt nach aussen, nicht als Klasse.**
//! [`Editorbereich::textflaeche`] ist die eine Zugriffsfunktion darauf, und sie
//! beantwortet die Naemlichkeitsfrage des Fokusvorbehalts: der Ereignisabgriff
//! reicht jeden Tastendruck an AppKit weiter, sobald der Ersthelfer eine
//! `NSTextView` **ist**, und diese eine ist die Ausnahme davon. Gefragt wird
//! nach der Naemlichkeit und nicht nach der Art, denn der Feldeditor eines
//! Textfeldes ist ebenfalls eine `NSTextView`, und eine Frage nach der Art
//! trennte die beiden nicht. Der Vergleich selbst steht beim
//! Anwendungsdelegierten, der die Flaeche haelt; `super::ereignisse` kennt den
//! Editor nicht.
//!
//! **Ein Textspeicher und kein zweiter Textbestand.** Die `NSTextView` bringt
//! ihren `NSTextStorage`, ihren `NSLayoutManager` und ihren `NSTextContainer`
//! selbst mit; KRK baut keinen davon von Hand und haelt daneben keine zweite
//! Zeichenkette. Der Stand steht im Modell, die Darstellung in der Flaeche, und
//! [`Editorbereich::stand_einsetzen`] ist die eine Stelle, die den Text der
//! Flaeche ersetzt — und damit auch die eine, die den Rueckgaengigverlauf
//! regelt. Beides gehoert zusammen: `setString:` schreibt an der
//! Rueckgaengigverwaltung vorbei (gemessen, siehe [`Verlauf`]), und ein
//! stehengebliebener Stapel zeigte danach auf einen Text, den die Flaeche nicht
//! mehr traegt. Beim Dateiwechsel war das sogar der Text einer **anderen**
//! Datei.
//!
//! **Was danach im Stapel steht, sagt der Anlass und nicht die Schreibstelle.**
//! [`Verlauf`] ist der Wert, in dem der Aufrufer es sagt, und die Aufzaehlung
//! seiner drei Anlaesse steht dort. Ein Dateiwechsel laesst den Verlauf fallen,
//! ein Ersetzen aus S37 traegt ihn als eine Handlung weiter, und das Nachrichten
//! der Flaeche nach einem eingefuegten `\r\n` traegt genau eine Handlung und
//! laesst alles davor fallen — warum es nicht mehr sein kann, steht an
//! [`Editorbereich::flaeche_richten`], und es ist eine Eigenschaft der Sache und
//! nicht der Sorgfalt.
//!
//! **Eine Handlung im Stapel haelt den geaenderten Bereich und nicht die Datei.**
//! Der Stapel eines `NSUndoManager` hat keine Tiefengrenze; eine Handlung, die den
//! ganzen Stand abschreibt, macht den gehaltenen Speicher deshalb zum Produkt aus
//! Dateigroesse und Zahl der Handlungen. [`Umkehrpunkt`] traegt statt dessen
//! Stelle, entfernte Zeichen und Zahl der eingefuegten Bytes; die Zahlen und der
//! Grund gegen `setLevelsOfUndo` stehen dort.
//!
//! **Und der Stapel als Ganzes traegt ein Budget in Bytes.** Ein einzelner
//! Bereich ist klein, solange die geaenderten Stellen beieinander liegen; deckt er
//! die ganze Datei, hilft die Darstellung nicht mehr, und ein wiederholter Befehl
//! legt je Ruf eine Dateigroesse ab
//! (`issues/260810-1314_*_ein-wiederholtes-sammelersetzen-legt-je-ruf-einen-bereich-in-dateigroesse-in-den-stapel.md`).
//! [`STAPELBUDGET`] deckelt die Summe, [`Stapellast`] zaehlt sie mit, und
//! ueberschritten wird sie nicht: der Umbau, der darueber hinausginge, geht als
//! [`Verlauf::TraegtNurDiese`] durch die eine Schreibstelle und steht danach
//! allein im Stapel. **Das Tippen ist davon nicht beruehrt**, und der Grund ist
//! nicht Sorgfalt, sondern der Zaehler: er zaehlt allein die Handlungen, die
//! [`Editorbereich::umkehrung_anmelden`] anmeldet, und das Tippen meldet dort
//! keine an.
//!
//! **Ein Rueckgaengig bildet den Suchlauf neu.** `Editormodell::bearbeiten`
//! beendet ihn, weil die Byteversaetze der Treffer nach einer Aenderung ungueltig
//! sind; nach einem zurueckgenommenen Ersetzen ist der Text aber der von vorher,
//! also ist die Trefferliste ausrechenbar. [`Editorbereich::umkehren`] rechnet sie
//! ueber denselben Weg nach, den `cmd+f` geht, und der Nutzer bezahlt ein `cmd+z`
//! nicht mehr mit seiner laufenden Suche
//! (`issues/260810-1244_*_ein-cmd-z-nach-einem-ersetzen-loescht-den-suchlauf-den-das-ersetzen-eigens-aufgebaut-hat.md`).
//!
//! **Der Kopf ist die zweite Anzeige neben der Statuszeile, und er ist eine
//! andere Art von Aussage.** Die Statuszeile traegt Antworten auf Befehle; der
//! Kopf traegt einen Zustand, naemlich welche Datei der Editor haelt und ob ihr
//! Stand von der Platte abweicht. Das zweite Abnahmekriterium von C4 verlangt
//! ausdruecklich, dass der Nutzer den ungesicherten Stand **ohne** Hinsehen auf
//! die Statuszeile bemerkt; eine Meldung dort waere die falsche Form, weil sie
//! mit dem naechsten Befehl verschwaende. Eine zweite Meldeflaeche entsteht
//! damit nicht: der Kopf beantwortet keine Frage und meldet kein Ereignis.
//!
//! **Was der Editor zu melden hat, geht als Wert nach oben und nicht als
//! fertige Zeile an eine Flaeche.** [`Editormeldung`] benennt es; wohin es
//! geht, weiss diese Datei nicht. Der Anwendungsdelegierte nimmt den Wert und
//! stellt ihn in die **eine** Meldeflaeche des Fensters aus C1 der Runde 1, auf
//! ihren obersten Rang. Eine zweite Meldeflaeche neben ihr entsteht
//! nicht: die Uebergabe an diese Runde sagt das zu, und C1 wiederholt es unter
//! "Der Editor bekommt keine eigene Meldezeile".
//!
//! **Reiner Text.** `setRichText(false)` und die neun abgeschalteten
//! Einstellungen halten fest, was der Nutzer tippt: eine Zeichenkette, die beim
//! Sichern Zeichen fuer Zeichen wieder in der Datei steht. Eine typografische
//! Ersetzung von Anfuehrungszeichen oder Bindestrichen aendert Programmtext
//! still, und die Zusage aus C4 lautet, dass der gesicherte Stand der getippte
//! ist.
//!
//! **Sieben davon sind Automatiken, die achte und die neunte sind die
//! Schreibwerkzeuge** — der Unterschied ist, wer sie auslaest, und der Abschnitt
//! „Die Schreibwerkzeuge aus macOS 15" weiter unten fuehrt ihn aus.
//!
//! **Die sieben zerfallen in drei Gruppen, und jede folgende war ueber der
//! vorigen uebersehen.** Vier greifen beim **Tippen**: Anfuehrungszeichen,
//! Bindestriche, Textersetzung, Rechtschreibkorrektur. Die fuenfte,
//! `smartInsertDeleteEnabled`, greift beim **Einfuegen und Ausschneiden** — sie
//! setzt ein Leerzeichen vor oder hinter ein eingefuegtes Wort und nimmt beim
//! Ausschneiden ein ueberzaehliges fort; sie blieb an, weil die Aufzaehlung
//! nach den vier tippenden aufhoerte
//! (`issues/260809-1650_*_die-fuenfte-textveraendernde-automatik-smart-insert-delete-bleibt-an.md`).
//! Die sechste und die siebte, `inlinePredictionType` (macOS 14) und
//! `mathExpressionCompletionType` (macOS 15), blieben an, weil die Aufzaehlung
//! **und die Probe darunter** nach der Namensform `set…Enabled:` fragten und
//! diese beiden `set…Type:` heissen
//! (`issues/260810-0416_*_zwei-weitere-textveraendernde-automatiken-stehen-an-und-die-probe-sieht-sie-nicht.md`).
//! In Prosa ist jede der sieben gemeint; in Programmtext ist jede eine
//! Aenderung, die niemand getippt hat. Die Vorgabewerte sind **gemessen** an
//! der Flaeche, die [`textflaeche_bauen`] liefert, nicht der Dokumentation
//! entnommen.
//!
//! **Zu einer Einstellung fuehren mehrere Tueren, und es sind drei Sorten.**
//! Die Vererbungskette von `NSTextView` traegt sechsunddreissig Selektoren der
//! sechs Namensformen aus `FORMEN` — auf macOS 15.7.7, dem Geraet, auf dem
//! gemessen wurde; jede Zahl in diesem Abschnitt ist von dort. `EINSTELLUNGEN`
//! unter `mod tests` ordnet jeden einzeln ein, und die Probe darunter haelt fest,
//! dass keiner fehlt. Drei Sorten Tuer stehen darunter:
//!
//! - **Die zehn Paare.** Zehn der `set…Type:` haben je einen `set…Enabled:`
//!   daneben, und die beiden legen einander um: `automaticQuoteSubstitutionEnabled`
//!   auf `NO` setzt `smartQuotesType` auf `No`, und umgekehrt. Gemessen, je Paar
//!   einzeln und in beiden Richtungen, von der Probe
//!   `jede_zweite_tuer_und_ihre_erste_legen_einander_um` an einer eigens
//!   gebauten Flaeche — nicht mehr von einem Programm, das der Baum nicht
//!   fuehrt (`issues/260810-0748_*_die-kopplung-der-zehn-paare-traegt-den-commit-und-ist-im-baum-durch-nichts-gehalten.md`).
//! - **Die eine Sammeltuer.** `setEnabledTextCheckingTypes:` ist eine
//!   Bitmaske ueber mehrere Automatiken auf einmal. Setzt man sie an KRKs
//!   Flaeche auf den Werkswert zurueck, kommen **vier** der sieben
//!   abgeschalteten wieder an — Anfuehrungszeichen, Bindestriche,
//!   Textersetzung, Rechtschreibkorrektur — und die Grammatikpruefung geht
//!   dabei aus. Deshalb steht sie in `EINSTELLUNGEN` als eigene Antwort
//!   `SammeltuerZu` und nicht als eine der zehn Paare
//!   (`issues/260810-0746_*_es-gibt-eine-dritte-tuer-und-sie-liegt-ausserhalb-aller-drei-namensformen.md`).
//!   **Gesetzt wird sie nicht**: sie waere eine zweite Stelle mit einer Meinung
//!   darueber, was abgeschaltet ist, und die einzelnen Zeilen sind die erste.
//! - **Die Tuer ohne Zwilling.** Ohne jede zweite Tuer stehen die sechste und
//!   die siebte oben sowie die vier Schreibwerkzeug-Einstellungen weiter unten.
//!   Bei den letzteren ist auch das **gemessen** und nicht angenommen:
//!   `setWritingToolsBehavior(None)` laesst die drei uebrigen unberuehrt stehen,
//!   sie legen einander also nicht um.
//!
//! **Zwei Tueren zu einer Einstellung sind nicht derselbe Speicher**, und die
//! schwaechere Aussage ist die gemessene: jede legt die andere um, und die
//! erste kann `Default` weder herstellen noch anzeigen. `NSTextInputTraitType`
//! hat drei Werte, der Wahrheitswert zwei. Wer die zweite Tuer auf `Default`
//! stellt und den Wahrheitswert der ersten liest, bekommt eine Systemvorgabe,
//! die je Einstellung anders ausfaellt — an acht Paaren `YES`, an
//! `linkDetectionType` und `dataDetectionType` `NO`; und wer diesen gelesenen
//! Wahrheitswert unveraendert zurueckschreibt, steht danach auf `Yes` oder `No`
//! und nie wieder auf `Default`. Beides misst
//! `die_erste_tuer_kann_default_weder_herstellen_noch_anzeigen`
//! (`issues/260810-0750_*_derselbe-speicher-ist-eine-stufe-staerker-als-die-messung-hergibt.md`).
//! Fuer den Schluss, dass zehn Paare keine zehn eigenen Zeilen brauchen,
//! genuegt die schwaechere Aussage: `NO` an der ersten Tuer nagelt die zweite
//! auf `No` fest, und das ist an allen zehn gemessen.
//!
//! **Dass es bei neun bleibt, haelt ein Stolperdraht aus zwei Quellen fest,
//! und nur eine der beiden ist geschlossen.**
//! `keine_unbekannte_einstellung_steht_an_der_textflaeche` zaehlt zur Laufzeit
//! auf, was diese Fassung von macOS traegt, und verlangt, dass jeder Fund in
//! `EINSTELLUNGEN` unter `mod tests` eine Antwort hat. Die Aufzaehlung kommt aus
//! zwei Quellen, die einander die Luecken deckeln:
//!
//! - **Das Protokoll `NSTextInputTraits` — der sachliche Schnitt, und er
//!   braucht keine Namensform.** Wer Mitglied dieses Protokolls ist, ist eine
//!   Texteingabe-Einstellung, gleich wie der Selektor endet. Vierzehn
//!   Pflichtmerkmale fuehrt es auf diesem Geraet, und `protocol_copyPropertyList`
//!   liefert sie vollstaendig. Diese Quelle ist der Grund, aus dem
//!   `allowedWritingToolsResultOptions` nicht mehr durchfaellt
//!   (`issues/260810-0745_*_der-stolperdraht-sieht-drei-der-vier-schreibwerkzeug-einstellungen-nicht.md`).
//!   Sie laeuft ueber `objc2::ffi` und damit ueber rohes FFI; das ist in diesem
//!   Teilbaum zulaessig, denn `super`s `mod.rs` traegt die eine Ausnahme von
//!   `#![deny(unsafe_code)]` und Lint-Regeln schlagen in die eingebetteten
//!   Module durch. Die Gegenbehauptung in der Nachricht zu `d9fc2c8` ist falsch
//!   und mit ihr der Schluss, der Schnitt sei unerreichbar
//!   (`issues/260810-0749_*_die-begruendung-unsafe-verbiete-den-sachlichen-schnitt-ist-falsch.md`).
//! - **Die sechs Namensformen ueber der ganzen Vererbungskette — die
//!   Heuristik.** Sie faengt die sechzehn, die `NSTextView` neben den vierzehn
//!   des Protokolls fuehrt: zwoelf `set…Enabled:`, die Sammeltuer, die
//!   Inhaltsart und die beiden Schreibwerkzeug-Einstellungen, die das Protokoll
//!   nicht kennt. Vierzehn und sechzehn sind die dreissig, die an `NSTextView`
//!   selbst stehen; sechs weitere bringt die Kette. Die Kette
//!   laeuft von `NSTextView` bis `NSObject` und nicht nur ueber die Klasse
//!   selbst: `class_copyMethodList` liefert die ererbten Methoden **nicht**, und
//!   `NSView` und `NSResponder` tragen zusammen sechs Selektoren dieser Formen
//!   (`issues/260810-0751_*_die-aufzaehlung-sieht-nur-die-klasse-selbst-und-nicht-ihre-oberklassen.md`).
//!
//! Drei Grenzen bleiben, und keine davon ist zu schliessen:
//!
//! - **Die Proben messen das Geraet, auf dem sie laufen, und nicht das
//!   Zielsystem.** Das Buendel zielt auf macOS 15 und wird bis macOS 26
//!   unterstuetzt; die Aufzaehlung kommt aus der Laufzeit von `cargo test`. Eine
//!   Einstellung, die Apple in macOS 26 dazulegt, faellt erst dem auf, der auf
//!   macOS 26 prueft. Zur Uebersetzungszeit ist das nicht zu erzwingen: Rust
//!   sieht die Kopfdateien des SDK nicht, und `objc2` bildet keine
//!   Verfuegbarkeitsgrenze ab, sondern schaltet die beiden neuen Setzer ueber
//!   ein Cargo-Merkmal.
//! - **Die Namensform ist nicht der Schnitt, den die Sache verlangt** — fuer die
//!   zweite Quelle. "Alles, was den Textspeicher anfassen kann" ist an einem
//!   Selektornamen nicht entscheidbar, und die zehn Paare oben zeigen es von der
//!   anderen Seite: da sind zwei Namen eine Sache. Sechs Formen sind ein
//!   breiterer Stolperdraht als drei und kein Vollstaendigkeitsbeweis. Die erste
//!   Quelle hat diese Grenze nicht; sie hat statt ihrer die eigene, dass
//!   `protocol_copyPropertyList` die Pflichtmerkmale liefert und ein
//!   nachtraeglich als `@optional` erklaertes Merkmal nicht. Genau darin deckeln
//!   sich die beiden: was aus dem Protokoll faellt, faengt die Kette, solange
//!   die Form bekannt ist, und umgekehrt.
//! - **Nur eine Richtung haelt den Bau an.** Was die Laufzeit traegt und
//!   `EINSTELLUNGEN` nicht kennt, ist der gefaehrliche Fall und wird eine
//!   Zusicherung, die die Namen nennt. Was `EINSTELLUNGEN` kennt und die
//!   Laufzeit nicht mehr traegt, ist der harmlose — eine Einstellung, die es
//!   nicht gibt, aendert keine Zeichen — und wird ein Hinweis. Eine gruene Reihe
//!   auf einem unterstuetzten System faerbt er nicht rot
//!   (`issues/260810-0417_*_die-laufzeitprobe-bindet-den-bau-an-die-macos-version-des-pruefenden-geraets.md`).
//!   Der Hinweis geht **nicht** ueber `eprintln!`: `libtest` faengt die
//!   Standardausgabe eines Tests ab und gibt sie nur bei einem Fehlschlag oder
//!   unter `--nocapture` aus, und dieser Zweig laeuft genau dann, wenn der Test
//!   nicht fehlschlaegt. Er geht deshalb ueber [`std::io::stderr`] unmittelbar
//!   an den Fehlerkanal des Prozesses, an dem die Abfangvorrichtung nicht
//!   haengt — gemessen, nicht der Dokumentation entnommen
//!   (`issues/260810-0747_*_der-hinweis-der-gegenrichtung-wird-von-libtest-verschluckt-und-erreicht-niemanden.md`).
//!
//! **Und die neun Zeilen selbst haelt eine Probe.** Die Zeilen stehen seit der
//! Runde 9 in [`super::textautomatik::automatiken_abschalten`], das
//! [`textflaeche_bauen`] ruft; die Probe baut die Flaeche, liest jede der neun
//! zurueck und vergleicht sie mit einer frisch gebauten `NSTextView`: an KRKs
//! Flaeche steht jede aus, an der frischen jede anders. Was daran Nutzerarbeit bleibt, ist die Wirkung im
//! laufenden Buendel — dass getippte Anfuehrungszeichen als getippte in der
//! Datei stehen —, nicht mehr die Frage, ob die Zeilen stehen und greifen.
//!
//! # Die Schreibwerkzeuge aus macOS 15
//!
//! **Sie sind ausgeschlossen, und das war eine Lesart und keine Codefrage.** Sie
//! schreiben markierten Text um, und das Korrekturlesen wirkt ueber eine ganze
//! Datei; danach steht in `NSTextView::string` nicht mehr das Getippte, und ueber
//! `Editormodell::stand` geht es beim Sichern in die Datei. Von den sieben
//! Automatiken unterscheiden sie sich **in der Art und nicht im Grad**: die sieben
//! greifen ohne Zutun, die Schreibwerkzeuge auf einen ausdruecklichen Aufruf aus
//! dem Kontextmenue. Genau dieser Unterschied entschied die Frage nicht, sondern
//! stellte sie.
//!
//! Entschieden hat sie der Nutzer am 260810 gegen die Schreibwerkzeuge
//! (`decisions/260810-0959_*_schliesst-c4-die-schreibwerkzeuge-aus.md`): ein
//! Editor fuer Code und Text darf Text nicht stillschweigend umschreiben lassen,
//! und der Gegenstand entscheidet — ein Umschreiben von Programmtext in
//! fluessigere Prosa ist in keiner Lesart von C4 gemeint. Die Faehigkeit ist damit
//! nicht verloren; sie steht in jedem anderen Textfeld des Systems.
//!
//! **Es sind vier Einstellungen und nicht eine**
//! (`issues/260810-0745_*_der-stolperdraht-sieht-drei-der-vier-schreibwerkzeug-einstellungen-nicht.md`),
//! und sie zerfallen in zwei Paare. Alle vier Werkswerte sind an der Flaeche aus
//! [`textflaeche_bauen`] **gemessen** und nicht der Dokumentation entnommen.
//!
//! - **Zwei tragen einen Aus-Wert und je eine Zeile.** `writingToolsBehavior`
//!   steht ab Werk auf `Default` und ueberlaesst dem System die Wahl; `None`
//!   (`-1`, nicht `1`) ist die Absage. `allowsWritingToolsAffordance` — das
//!   Sinnbild, mit dem sich die Werkzeuge selbst anbieten — steht ab Werk **an**.
//!   Sie geht ueber [`super::textautomatik::setzen_falls_vorhanden`] und nicht
//!   ueber einen Aufruf, weil das SDK sie erst ab macOS 15.4 und nur an
//!   `NSTextField` fuehrt.
//! - **Zwei tragen keinen und bekommen keine Zeile.**
//!   `allowedWritingToolsResultOptions` und `writingToolsAllowedInputOptions` sind
//!   Bitmasken, deren Null `…ResultDefault` heisst — "das System waehlt" — und
//!   nicht "nichts". Einen Wert, der nichts zulaesst, fuehrt die Aufzaehlung
//!   nicht, und beide stehen ab Werk schon auf Null. Eine Zeile waere ein Aufruf
//!   ohne Wirkung. In `EINSTELLUNGEN` stehen sie deshalb als
//!   `Gegenstandslos` — sie beschreiben, **was** eine Faehigkeit duerfte, die
//!   nicht laeuft. Dass sie dabei keine zweiten Tueren sind, ist gemessen: das
//!   Abschalten des Verhaltens laesst beide unberuehrt.
//!
//! **Die Formatansicht aus C3 widerspricht dem nicht, und der Grund ist nicht,
//! wo ihre Merkmale liegen.** Sie setzt Farbe und Unterstreichung als
//! voruebergehende Merkmale des Layoutverwalters und die Markdown-Auszeichnung
//! als Merkmale des Textspeichers; warum sie geteilt werden muss, steht im
//! Modulkopf von [`crate::hervorhebung`]. In die Datei geraet weder das eine
//! noch das andere, weil der Sicherungsweg
//! [`Editormodell::stand`](crate::editormodell::Editormodell::stand) schreibt
//! und der aus `NSTextView::string` kommt — den **Zeichen** der Flaeche. Kein
//! Merkmal wird auf diesem Weg auch nur gelesen.
//!
//! # Ab welchem macOS die angesprochenen Klassen stehen
//!
//! `NSScrollView`, `NSTextView`, `NSTextContainer`,
//! `NSTextField`, `NSFont`, `NSColor`, `NSTimer` und `NSUndoManager` stehen seit
//! macOS 10.0 zur
//! Verfuegung, seit C1 der Runde 6 ebenso `NSMenu` und `NSEvent`, die der
//! Menuehaken entgegennimmt. Das Buendel zielt auf 15.0
//! (`.cargo/config.toml`). Keine von ihnen ist nach macOS 15 hinzugekommen,
//! und deshalb braucht keine der Beruehrungen in dieser Datei eine
//! Verfuegbarkeitspruefung zur Laufzeit. `NSFont` und `NSColor` fehlten in
//! dieser Aufzaehlung, obwohl Kopf und Grundschrift sie ansprechen; beide sind
//! am SDK nachgelesen und tragen dort keine Angabe (`NSFont.h:24`,
//! `NSColor.h:77`).
//!
//! **`NSLayoutManager` steht nicht in dieser Aufzaehlung, sondern seit macOS
//! 10.7** (`NSLayoutManager.h:65`, am SDK gelesen). Bis zum 260812 fuehrte
//! dieser Kopf ihn ohne eigene Angabe und damit als 10.0; der Datensatz dazu
//! ist `shared/issues/260812-1558_*_zwei-modulkoepfe-nennen-fuer-nslayoutmanager-macos-10-0-das-sdk-sagt-10-7.md`.
//! Die Zahl ist folgenlos fuer das Buendel und trotzdem zu berichtigen: die
//! Angabe ist die einzige Gegenmassnahme dieses Projekts gegen den Absturz, den
//! `objc2` nicht abfaengt, und eine falsche wird geglaubt.
//!
//! **`NSTextStorage` und `NSMutableParagraphStyle` fasst diese Datei seit dem
//! Umzug der Merkmalsumsetzung nicht mehr an, und seit dem 260812 ebenso wenig
//! `NSAppearance` samt den beiden Erscheinungsnamen**; ihre Angaben stehen im
//! Kopf von [`super::textmerkmale`], wo seither auch die Wahl der Farbtafel
//! wohnt. Den Layoutverwalter fragt diese Datei weiter, an zwei
//! Stellen: dem Zugriff in [`textflaeche_bauen`], der den Rueckfall auf
//! TextKit 1 herstellt, und der Probe, die diesen Rueckfall festhaelt. Die
//! Meldung ueber den Wechsel des Erscheinungsbildes nimmt sie ebenfalls weiter
//! entgegen: `viewDidChangeEffectiveAppearance` steht seit macOS 10.14
//! (`NSView.h:378`).
//!
//! **Eine Beruehrung an einem Protokoll ist juenger als ihre Klasse und liegt
//! weit unter dem Zielsystem**: die Delegiertenmethode
//! `textView:menu:forEvent:atIndex:` steht seit macOS 10.5
//! (`NSTextView.h:628`). Der Rest des Menueweges — `NSMenu` selbst und das
//! Zurueckgeben eines Menues — traegt im Kopf des Systems keine Angabe und
//! steht damit seit 10.0.
//!
//! Sieben **Methoden** sind juenger als ihre Klasse, und **sechs von ihnen
//! liegen auf oder unter dem Zielsystem** und brauchen deshalb keine Pruefung:
//! `setInlinePredictionType:` steht seit macOS 14,
//! `setMathExpressionCompletionType:` und `setWritingToolsBehavior:` seit macOS
//! 15, `NSTextView.textLayoutManager` seit macOS 12 — die fragt allein
//! die Probe, die den Rueckfall auf TextKit 1 festhaelt, und
//! `NSTextLayoutManager` selbst wird nirgends benannt —, und
//! `registerUndoWithTarget:handler:` seit macOS 10.11
//! (`NSUndoManager.h:161`). Die letzte fehlte in dieser Aufzaehlung bis zum
//! 260826, obwohl `Editorbereich::umkehrung_anmelden` und zwei Proben sie
//! rufen
//! (`issues/260826-1327_*_der-untergrenzen-abschnitt-von-editor-rs-nennt-nsundomanager-nicht-und-registerundowithtarget-handler-steht-seit-10-11.md`).
//! `NSTextContainer.size` steht ebenfalls seit macOS 10.11
//! (`NSTextContainer.h:119-121`, am 260826 gelesen) und ist die einzige der
//! sieben, die **statt** einer aelteren angesprochen wird:
//! [`Editorbereich::umbruch_setzen`] rief bis dahin `setContainerSize:`, das
//! derselbe Kopf des Systems seit 10.11 als weich abgekuendigt fuehrt und mit
//! „Use -size instead" beantwortet
//! (`issues/260826-1327_*_umbruch-setzen-ruft-setcontainersize-das-seit-10-11-weich-abgekuendigt-ist.md`).
//!
//! **Die siebte liegt darueber und ist die einzige gehuetete Beruehrung dieser
//! Datei.** `setAllowsWritingToolsAffordance:` fuehrt das SDK erst ab macOS 15.4
//! und nur an `NSTextField`; die Laufzeit von 15.7.7 antwortet an `NSTextView`
//! darauf, aber undokumentiert. Sie geht deshalb ueber
//! [`super::textautomatik::setzen_falls_vorhanden`], das `respondsToSelector:`
//! **vorher** fragt. Wer
//! eine Methode aus macOS 15.1 oder spaeter anfasst, nimmt diesen einen Weg und
//! baut keine Versionsabfrage daneben.
//!
//! **Die Proben unter `mod tests` sprechen daneben nichts an, was eine
//! Verfuegbarkeitsfrage stellt.** Sie fragen die Laufzeit nach Namen: die Klasse
//! ueber `AnyClass::get`, das Protokoll `NSTextInputTraits` ueber
//! `AnyProtocol::get`, die Werte ueber `valueForKey:` und `setValue:forKey:` aus
//! `NSObject` (macOS 10.0). Ein Name, den diese Fassung von macOS nicht fuehrt,
//! ist deshalb kein Absturz, sondern ein Fund der Probe — und darin liegt ihr
//! Zweck. Eine Zahl fuer die Untergrenze von `NSTextInputTraits` steht hier
//! bewusst nicht: sie wird nirgends gebunden, sondern nachgefragt.
//!
//! **Zwei Beruehrungen der Proben sind gebunden und nicht nachgefragt**, und
//! beide liegen weit unter dem Zielsystem: `enabledTextCheckingTypes` steht seit
//! macOS 10.6 (`NSTextView.h:466`) und
//! `registerUndoWithTarget:handler:` seit 10.11, wie oben.
//!
//! **Was die `use`-Zeilen daneben hereinholen, und warum keines davon die
//! Untergrenze dieser Datei anhebt:** `MainThreadMarker` ist ein Rust-Typ der
//! Kiste und hat kein macOS-Alter; das Makro `ns_string!` baut die
//! Zeichenkette beim Uebersetzen und hat keines; `NSObjectProtocol` ist der
//! Kistenname des Protokolls `NSObject` (`objc/NSObject.h`, ohne eigene
//! Angabe); `NSPoint`, `NSRect` und `NSSize` sind C-Strukturen
//! (`NSGeometry.h:23`, `:33` und `:28`); `NSRange` ist eine C-Struktur
//! (`NSRange.h:12`), `NSTimeInterval` ein `double` (`NSDate.h:14`) und
//! `NSUInteger` ein Ganzzahltyp (`objc/NSObjCRuntime.h:14`); die Klassen
//! `NSString` (`NSString.h:103`), `NSDate` (`NSDate.h:18`), `NSNotification`
//! (`NSNotification.h:15`), `NSRunLoop` (`NSRunLoop.h:16`) und `NSView`
//! (`NSView.h:81`) tragen keine
//! eigene Angabe; die Protokolle `NSTextDelegate` (`NSText.h:200`) und
//! `NSTextViewDelegate` (`NSTextView.h:576`) ebenso; die Aufzaehlung
//! `NSTextAlignment` (`NSText.h:47`) traegt `API_AVAILABLE(macos(10.0))`,
//! `NSAutoresizingMaskOptions` (`NSView.h:33`) schliesst mit blossem `};`; die
//! Konstante `NSDefaultRunLoopMode` (`NSRunLoop.h:13`) traegt keine Angabe,
//! `NSRunLoopCommonModes` (`:14`) steht seit 10.5; alle uebrigen tragen im SDK
//! keine eigene Verfuegbarkeitsangabe und stehen damit seit 10.0.
//!
//! **Der Flaechentausch fragt das Fenster**, ohne einen Namen dafuer
//! hereinzuholen: `window` an der Ansicht, `firstResponder` und
//! `makeFirstResponder:` am `NSWindow`, `isDescendantOf:` und `setHidden:` an der
//! `NSView`. `NSWindow` und `NSResponder` stehen seit macOS 10.0, und keine
//! der fuenf Methoden traegt im SDK eine eigene Angabe.
//!
//! **Die Schaltflaechenreihe des Protokolls holt keinen Namen herein**: die
//! Klasse `Knopfzeile` ist KRKs eigene (`super::knopfzeile`, deren Kopf ihre
//! Beruehrungen nennt), und der Editor legt sie ueber `bounds`, `setFrame:`,
//! `addSubview:` und `setHidden:` an der `NSView`, alle ohne eigene Angabe im
//! SDK und damit seit macOS 10.0. Die Probe dazu nennt `NSButton` (seit
//! 10.0) ausgeschrieben und ruft daran `performClick:`, ebenfalls ohne Angabe.
//!
//! **Vier Namen kommen erst im Pruefmodul dieser Datei herein**, ueber eine
//! eingerueckte `use`-Zeile, und stehen deshalb hier und nicht oben:
//! `NSResponder` (`NSResponder.h:21`, ohne eigene Angabe; die Proben des
//! Flaechentauschs ueberschreiben an einer Unterklasse `undoManager`,
//! `NSResponder.h:309`, ebenfalls ohne Angabe),
//! `NSNumber` (`NSValue.h:42`, ohne eigene Angabe), die Aufzaehlung
//! `NSTextInputTraitType` (`NSTextCheckingClient.h:22`, schliesst mit blossem
//! `};`) und `NSWritingToolsBehavior` (`:28`, `API_AVAILABLE(macos(15.0))` —
//! auf dem Zielsystem und nicht darueber). Die Probe
//! `jeder_frameworkimport_steht_namentlich_im_untergrenzen_abschnitt`
//! (`krk-core/tests/baum.rs`) sieht eine eingerueckte `use`-Zeile **nicht**;
//! diese vier stehen hier, weil ein Mensch sie nachgetragen hat, und nicht,
//! weil ein Prueflauf sie eingefordert haette.

use std::cell::{Cell, OnceCell, RefCell};
use std::path::{Path, PathBuf};
use std::ptr::NonNull;
use std::rc::Rc;
use std::time::{Duration, Instant};

use block2::RcBlock;
use dispatch2::MainThreadBound;
use objc2::rc::{Retained, Weak};
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2::{DefinedClass, MainThreadOnly, Message, define_class, msg_send, sel};
use objc2_app_kit::{
    NSAutoresizingMaskOptions, NSColor, NSEvent, NSFont, NSMenu, NSResponder, NSScrollView,
    NSTextAlignment, NSTextDelegate, NSTextField, NSTextView, NSTextViewDelegate, NSView,
};
use objc2_foundation::{
    MainThreadMarker, NSNotification, NSObject, NSObjectProtocol, NSPoint, NSRange, NSRect,
    NSRunLoop, NSRunLoopCommonModes, NSSize, NSString, NSTimeInterval, NSTimer, NSUInteger,
    NSUndoManager, ns_string,
};

#[cfg(test)]
use objc2::rc::autoreleasepool;
#[cfg(test)]
use objc2_foundation::{NSDate, NSDefaultRunLoopMode};

use krk_core::heimordner::eintraege::geheimnisse::{self, Geheimnisentwurf};
use krk_core::heimordner::eintraege::{
    self, Aufgaben, Block, Neustand, Notizen, Richtung, aufgaben,
};
use krk_core::heimordner::schluesselmerker::Schluesselmerker;
use krk_core::heimordner::tresor::{Oeffnungsmittel, Pin, Schluessel};
use krk_core::heimordner::{self, Sonderdatei, Umbenennung};
use krk_core::sprache::{Text, Zahlwort, anzahl, satz, text};
use krk_core::tasten::Kommando;
use krk_core::text::datei::Lesehindernis;
use krk_core::text::{
    Abweisung, Fund, Markensprung, Treffer, Zeilenindex, Zeilenlage, datei, glaetten, marke,
};
use krk_core::trenntext::{self, Dialekt, Herkunft, Satzindex, Trenntextstand, Zellbereich};

use crate::editormodell::{
    Ansicht, Dateityp, Editormodell, Geheimnisweg, Ladeausgang, Pinwechselausgang,
    Schreibgangsperre, Sicherungsausgang, Suchlauf, geheimnisweg,
};
use crate::heimgriff::{self, Heimgriff};
use crate::hervorhebung::{
    Abholung, Darstellungsart, Einfaerbungsstand, Einfaerbungsvorgang, Formatierung, Tafel,
};
use crate::kommandos::zulaessigkeit::{self, Editorform};
use crate::quicknote::{QUICKNOTEGRENZE, Rueckkehr};
use crate::quicknotesicherung::{
    Sicherung, Sicherungsmeldung, Sicherungsstand, Unlesbar, Vormerkung,
};
use crate::tresorweg;

use super::bereichsleiste::Kommandomelder;
use super::blaetter::suche::Suchwahl;
use super::eintragsansicht::{
    self, Eintragsansicht, Eintragsart, Trenntextsicht, Zeilen, Zelle, Zellenwege,
};
use super::knopfzeile::{KNOPFZEILE, Knopfzeile, PROTOKOLLKNOEPFE};
use super::koordinaten;
use super::nebenfaden::{self, PLATTENFRAGE};
use super::nummernspalte::{self, Nummernspalte};
use super::quicknote::Quicknote;
use super::statuszeile;
use super::teilen;
use super::textautomatik;
use super::textmerkmale;
use crate::plattenwarte::Plattenbefehl;

/// Welche der zwei Umformungen der Quicknote: Singlestrip
/// (`krk_core::text::glaetten::befehl`) oder Format
/// (`krk_core::text::glaetten::fliesstext`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Umformung {
    Singlestrip,
    Format,
}

/// Was der Editor dem Nutzer zu sagen hat (C1, C2, C6).
///
/// **Ein Wert und keine Zeichenkette am Meldeort.** Jede Meldung des Editors
/// ist die Antwort auf einen Tastenbefehl, und jede geht denselben einen Weg
/// nach oben; der Wortlaut steht deshalb hier an einer Stelle und nicht bei
/// jedem Befehl, der ihn ausloest. Wer eine weitere Meldung braucht, setzt
/// eine Variante dazu und bekommt vom Uebersetzer die fehlende Zeile in
/// [`Self::text`] angezeigt.
///
/// **Die Aufzaehlung ist vollstaendig und hat keinen Auffangzweig**, wie die
/// drei uebrigen dieser Art im Programm. **Seit S39 ist jeder Ausloeser
/// gebaut**; bis dahin stand hier, erst zwei der sechs seien es, und die Tafel
/// darunter widersprach dem Satz schon vor der Berichtigung
/// (`issues/260826-1327_*_der-kopf-von-editormeldung-sagt-zwei-von-sechs-ausloesern-seien-gebaut-die-tafel-darunter-fuehrt-sieben-als-gebaut.md`).
/// Die Ausloeser, in der Reihenfolge, in der sie gebaut wurden:
///
/// ```text
///  Abweisung beim Oeffnen        krk_core::text::datei::oeffnen (S10)
///  Markenstelle geaendert        krk_core::text::marke (S12)
///  gelungenes Sichern            krk_core::text::datei::sichern (S9)
///  gescheitertes Sichern         dieselbe Stelle (S25)
///  Zeilennummer ausserhalb       krk_core::text::zeilen (S35)
///  Stand der Suche               crate::editormodell::Suchlauf (S36)
///  Zahl der ersetzten Treffer    krk_core::text::suche (S37)
///  Abweisung einer Zelle         krk_core::heimordner::eintraege (3.2b der krkhome-Arbeit)
///  Antwort einer Tabellenhandlung  Editorbereich::handlung_ausfuehren (dieselbe)
///  Ausgang von „PIN ändern"      crate::editormodell::Pinwechselausgang (5.5 derselben)
///  Ausgang des Kopierens         crate::quicknote::kopieren (Schritt 3 der Quicknote)
///  Grenze der Quicknote          crate::quicknote::aenderung_passt (Schritt 4 derselben)
///  Singlestrip und Format        crate::appkit::editor::umgeformt (Schritt 7 der Sicherung)
///  Sicherung der Quicknote       crate::quicknotesicherung::Sicherungsmeldung (dieselbe)
/// ```
///
/// **Die Tafel zaehlt Ausloeser, die Aufzaehlung darunter zaehlt Varianten, und
/// die zwei Zahlen sind nicht dieselbe**: ein Ausloeser wie die Zeilennummer
/// traegt drei Varianten. Eine Zahl steht fuer keine von beiden hier; gezaehlt
/// werden die Varianten mit
/// `awk '/^pub enum Editormeldung/,/^}/' crates/krk-ui/src/appkit/editor.rs`.
///
/// **Das gelungene Sichern meldet sich, obwohl der Kopf es schon zeigt.** Die
/// beiden sagen Verschiedenes: der Kopf traegt den Zustand, naemlich dass nichts
/// mehr abweicht, und die Statuszeile die Antwort auf den Tastendruck, naemlich
/// dass eben geschrieben wurde. Wer `cmd+s` an einer unveraenderten Datei
/// drueckt, sieht am Kopf nichts geschehen und braucht trotzdem eine Antwort;
/// kommentarlos nichts zu tun ist in keinem Fall zulaessig.
///
/// **Kommentarlos nichts zu tun ist in keinem Fall zulaessig**; das steht so im
/// zehnten Abnahmekriterium von C2 und im achten von C6, und dieser Wert ist
/// die Form, in der ein Befehl seinen Grund abgibt.
///
/// **Seit S39 hat jeder Wert seinen Ausloeser, und keine Ausnahme steht mehr an
/// dieser Aufzaehlung.** S22 brachte den ersten: F4 weist eine Datei ab und gibt
/// den Grund ueber [`Self::Abgewiesen`] nach oben. Die beiden Zeilen
/// `#[allow(dead_code)]`, die danach noch an [`Self::MarkenstelleGeaendert`] und
/// [`Self::markenstelle`] standen, sind mit dem Sprung auf eine Textmarke
/// gefallen; ihr Ausloeser war nie F4, und die Ankuendigung aus S21, S22 loese
/// beide ab, war fuer die Haelfte richtig.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use = "eine Editormeldung ist die ganze Antwort des Befehls; fallengelassen tut er kommentarlos nichts, und genau das verbieten C2.10 und C6.8"]
pub enum Editormeldung {
    /// Der Editor nimmt die Datei nicht an (C2).
    ///
    /// Die drei Gruende bleiben unterschieden, weil das zehnte
    /// Abnahmekriterium von C2 es verlangt und weil der Datensatz
    /// `decisions/260807-2147_*_welche-dateien-oeffnet-der-editor-ueberhaupt.md`
    /// es ausdruecklich fordert. Unterschieden werden sie in
    /// [`Abweisung::meldung`] und hier nicht ein zweites Mal.
    Abgewiesen(Abweisung),
    /// Die Textmarke ist gesprungen, aber ihre gemerkte Stelle war fort (C6).
    ///
    /// Der gemerkte Zeileninhalt stand weder auf der gemerkten Nummer noch in
    /// den `krk_core::text::marke::NAHFENSTER` Zeilen darum. Die Marke fuehrt
    /// **trotzdem** an die gemerkte Nummer; gemeldet wird, dass die Stelle
    /// sich geaendert hat, statt kommentarlos irgendwohin zu fuehren.
    ///
    /// **Ein Wert fuer beide Auskuenfte des Sprungs**, und das ist die Antwort
    /// auf `issues/260809-1631_*_ein-markensprung-kann-zwei-meldungen-zugleich-haben-und-die-zeile-traegt-eine.md`.
    /// Die Begruendung steht an [`Self::markenstelle`].
    MarkenstelleGeaendert {
        /// Die gemerkte Zeilennummer, ab 1 gezaehlt, an die die Marke gefuehrt
        /// hat.
        zeile: u32,
        /// Wo jene Nummer im heutigen Text liegt.
        ///
        /// Sie sagt, **wohin** die Schreibmarke gekommen ist: auf die Zeile
        /// selbst, an den Dateianfang oder an das Dateiende. Der Satz nennt
        /// beides in einem Zug.
        lage: Zeilenlage,
    },
    /// Der Stand steht in der Datei (C4).
    Gesichert {
        /// Die geschriebene Datei. Der volle Pfad, wie bei jeder anderen
        /// Meldung ueber eine Datei; der Kopf des Editorbereichs nennt daneben
        /// den blossen Namen.
        pfad: PathBuf,
    },
    /// Es wurde nicht geschrieben, und der Stand des Editors steht unveraendert
    /// da (C4).
    ///
    /// **Der Satz kommt fertig aus dem Modell** und wird hier nicht ein zweites
    /// Mal gebaut: [`crate::editormodell::Sicherungsausgang::Gescheitert`]
    /// traegt ihn, weil dort entschieden wird, woran es lag — am Schreiben
    /// selbst oder an einer Datei, die sich von aussen geaendert hat.
    SichernGescheitert {
        /// Der Grund, wie das Modell ihn formuliert hat.
        grund: String,
    },
    /// Was im Blatt des Zeilensprungs stand, ist keine Zeilennummer (C5).
    ///
    /// Der Sprung unterbleibt dann, und die Schreibmarke bleibt stehen. Die
    /// leere Eingabe kommt hier **nicht** an: sie ist die Abwesenheit einer
    /// Eingabe und wird wie ein Abbruch behandelt, wie bei der Pfadeingabe aus
    /// C2 der Runde 1.
    KeineZeilennummer {
        /// Was der Nutzer geschrieben hat, ohne umschliessende Leerzeichen.
        eingabe: String,
    },
    /// Die gewuenschte Zeilennummer war 0 (C5).
    ///
    /// Zeilennummern zaehlen ab 1, und die 0 ist deshalb keine Zeile. Der
    /// Sprung fuehrt trotzdem irgendwohin, naemlich an den Textanfang; die
    /// Regel steht in `krk_core::text::zeilen` und wird hier nicht nachgebaut.
    ZeileVorDerErsten,
    /// Die gewuenschte Zeilennummer lag ueber der Zeilenzahl (C5).
    ///
    /// Der Sprung fuehrt an das Dateiende, und C5 verlangt, dass der Grund
    /// gemeldet wird, statt kommentarlos nichts zu tun.
    ZeileHinterDerLetzten {
        /// Wie viele Zeilen die Datei hat, die leere letzte mitgezaehlt.
        zeilenzahl: usize,
    },
    /// Wie viele Treffer die Datei enthaelt und der wievielte angesteuert ist
    /// (C5).
    ///
    /// **Der Satz kommt fertig aus dem Modell**, wie bei
    /// [`Self::SichernGescheitert`]: `crate::editormodell::Suchlauf::meldung`
    /// baut ihn, weil dort steht, wie viele Treffer es gibt und welcher gerade
    /// ansteht. Er traegt zugleich die erfolglose Suche, die C5 ebenfalls
    /// gemeldet haben will; ein zweiter Wert dafuer waere eine zweite Stelle
    /// mit einer Meinung darueber, was ein Treffer ist.
    Suchstand {
        /// Der Satz, wie das Modell ihn formuliert hat.
        satz: String,
    },
    /// Es laeuft keine Suche, an der ein Befehl ansetzen koennte (C5).
    ///
    /// Der Ausgang von `cmd+g`, `ctrl+cmd+g`, `shift+cmd+r` und `ctrl+cmd+r`
    /// ohne ein vorangegangenes `cmd+f`. Kommentarlos nichts zu tun ist in
    /// keinem Fall zulaessig.
    KeineSuche,
    /// So viele Treffer sind in einem Zug ersetzt worden (C5).
    Ersetzt {
        /// Die Zahl der ersetzten Treffer; 0, wenn keiner gefunden wurde.
        zahl: usize,
    },
    /// Eine Zelle der Eintragstabelle nimmt den getippten Text nicht an (C6
    /// des Arbeitspakets `260925-2356-f2-oeffnet-krkhome-statt-notizfenster`).
    ///
    /// Die Zelle bleibt in Bearbeitung und der Stand, wie er ist. Der Satz
    /// steht in `krk_core::heimordner::eintraege::Abweisung::meldung` und wird
    /// hier nicht ein zweites Mal gebaut, wie bei [`Self::Abgewiesen`].
    EintragAbgewiesen(eintraege::Abweisung),
    /// Die Antwort einer Handlung an der Eintragstabelle (C6 und C5 desselben
    /// Arbeitspakets), mit der Art der Tabelle, weil der Satz eine Aufgabe,
    /// einen Eintrag der Geheimnisse oder eine Zeile nennt.
    Eintrag(Eintragsart, Eintragsantwort),
    /// Die PIN der Datei ist geaendert, und ab jetzt oeffnet sie allein die
    /// neue (C7.15, Schritt 5.5 der krkhome-Arbeit).
    PinGeaendert {
        /// Die Datei, deren PIN geaendert ist.
        pfad: PathBuf,
    },
    /// „PIN ändern" ist unterblieben, und die alte PIN gilt weiter; der Satz
    /// kommt fertig aus dem Modell, wie bei [`Self::SichernGescheitert`].
    PinNichtGeaendert {
        /// Der Grund, wie das Modell ihn formuliert hat.
        grund: String,
    },
    /// Der ganze Text der Quicknote liegt in der Zwischenablage, ihr Puffer
    /// ist geleert und sie geschlossen (Q2 des Spec der Quicknote).
    QuicknoteKopiert {
        /// Wie viele Zeichen kopiert sind.
        zeichen: usize,
    },
    /// Der Puffer der Quicknote war leer; die Zwischenablage bleibt, wie sie
    /// war (A12).
    QuicknoteLeer,
    /// Singlestrip oder Format haben am Text der Quicknote nichts geaendert
    /// (Entscheidung 12 des Plans
    /// `261031-1034-plan-quicknote-sichert-sich-als-scratch-txt-und-traegt-strip-und-format.md`).
    QuicknoteUnveraendert(Umformung),
    /// Die Zwischenablage hat den Text der Quicknote nicht angenommen; er
    /// bleibt stehen.
    QuicknoteNichtKopiert,
    /// Eine Aenderung haette den Puffer der Quicknote ueber ihre Grenze
    /// gebracht und ist unterblieben (Q3 des Spec der Quicknote).
    QuicknoteZuGross,
    /// Der ganze Text einer Protokolldatei liegt in der Zwischenablage; Datei
    /// und Editor bleiben, wie sie sind (E7 des Plans
    /// `261111-2248-plan-protokolldatei-traegt-kopieren-singlestrip-format.md`).
    ProtokolltextKopiert {
        /// Wie viele Zeichen kopiert sind.
        zeichen: usize,
    },
    /// Die Protokolldatei war leer; die Zwischenablage bleibt, wie sie war.
    ProtokolltextLeer,
    /// Die Zwischenablage hat den Text der Protokolldatei nicht angenommen.
    ProtokolltextNichtKopiert,
    /// Die Sicherung der Quicknote findet den Notizordner nicht und schreibt
    /// nichts, bis er steht (Entscheidung 2 des Plans der Sicherung); `ort`
    /// ist der Notizordner, wie die Statuszeile ihn nennt, `None` ohne
    /// Heimordner.
    QuicknoteOrdnerFehlt { ort: Option<String> },
    /// `quicknote.txt` wurde ausserhalb der Quicknote geaendert; die Sicherung
    /// ist bis zum naechsten Start gesperrt (Entscheidung 6 desselben Plans).
    QuicknoteFremdGeaendert,
    /// `quicknote.txt` liess sich nicht lesen; die Sicherung ist bis zum
    /// naechsten Start gesperrt (Entscheidung 7 desselben Plans).
    QuicknoteNichtGelesen(Unlesbar),
    /// Das Schreiben von `quicknote.txt` ist gescheitert; `fehler` vom System.
    QuicknoteNichtGesichert { fehler: String },
    /// Was aus einer Quicknote-Datei unter ihrem frueheren Namen geworden ist
    /// (E3 des Plans
    /// `261111-0852-plan-menue-navigation-und-notizordner-mit-minutes.md`);
    /// kommt hoechstens einmal je Programmlauf, vor dem gelesenen Inhalt.
    /// `ort` ist der Notizordner, wie die Statuszeile ihn nennt.
    QuicknoteUebernahme { ausgang: Umbenennung, ort: String },
    /// Eine CSV- oder TSV-Datei ist geoeffnet, und so liest der Editor sie:
    /// das Trennzeichen und woher die Wahl kommt (E2 des Plans der
    /// CSV-Tabelle).
    Trennzeichen(Dialekt),
    /// Die Tabelle einer CSV laesst sich nicht zeigen, und der Editor zeigt
    /// die Datei in der Rohansicht (E3, E9); `ctrl+cmd+e` versucht es neu.
    TabellenformVerweigert(Verweigerung),
    /// Was eine Handlung allein an der Tabelle einer CSV bewirkt hat
    /// (Schritte 4 und 5 des Plans der CSV-Tabelle).
    Trenntext(Trenntextantwort),
}

/// Was eine Handlung allein an der Tabelle einer CSV dem Nutzer sagt: das
/// Einfuegen eines Bereichs, die Zeilen- und Spaltenbefehle, das Trennzeichen.
///
/// Ein Wert je Antwort und keine Zeichenkette beim Rufer, wie
/// [`Eintragsantwort`]; die Saetze stehen in [`Self::text`], vollstaendig
/// und ohne Auffangzweig.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trenntextantwort {
    /// So viele leere Zeilen stehen ueber der Auswahl.
    ZeilenEingefuegt(usize),
    /// Eine leere Spalte steht links der Auswahl.
    SpalteEingefuegt,
    /// Eine leere Spalte steht hinter der letzten.
    SpalteAngehaengt,
    /// So viele Spalten sind fort.
    SpaltenGeloescht(usize),
    /// Die Auswahl umfasst jede Spalte, und eine Tabelle behaelt mindestens
    /// eine; geloescht ist nichts.
    LetzteSpalte,
    /// Ein Block aus der Zwischenablage steht ab der Auswahl.
    BereichEingefuegt {
        /// Wie viele Zeilen er umfasst.
        zeilen: usize,
        /// Wie viele Spalten er umfasst.
        spalten: usize,
    },
    /// Die Zwischenablage traegt keinen Text, den die Tabelle einsetzen
    /// koennte.
    AblageOhneText,
    /// Die Handlung haette nichts geaendert, und es gibt keinen Umbau.
    NichtsGeaendert,
    /// Eine TSV-Datei trennt fest mit dem Tabulator, und ihr Trennzeichen
    /// wechselt nicht (E1, E2).
    TrennzeichenFest,
    /// Die Handlung truege die Tabelle ueber `trenntext::HOECHSTENS_SPALTEN`
    /// Spalten hinaus, und sie unterbleibt (E9).
    ZuBreit(usize),
}

impl Trenntextantwort {
    /// Der Satz fuer die Statuszeile.
    #[must_use]
    pub fn text(self) -> String {
        let zahl = |n: usize| u64::try_from(n).unwrap_or(u64::MAX);
        match self {
            Self::ZeilenEingefuegt(n) => anzahl(Zahlwort::TrenntextZeilenEingefuegt, zahl(n), &[]),
            Self::SpalteEingefuegt => text(Text::TrenntextSpalteEingefuegt).to_owned(),
            Self::SpalteAngehaengt => text(Text::TrenntextSpalteAngehaengt).to_owned(),
            Self::SpaltenGeloescht(n) => anzahl(Zahlwort::TrenntextSpaltenGeloescht, zahl(n), &[]),
            Self::LetzteSpalte => text(Text::TrenntextLetzteSpalte).to_owned(),
            Self::BereichEingefuegt { zeilen, spalten } => satz(
                Text::TrenntextBereichEingefuegt,
                &[
                    (
                        "zeilen",
                        &anzahl(Zahlwort::TrenntextZeilen, zahl(zeilen), &[]),
                    ),
                    (
                        "spalten",
                        &anzahl(Zahlwort::TrenntextSpalten, zahl(spalten), &[]),
                    ),
                ],
            ),
            Self::AblageOhneText => text(Text::TrenntextAblageOhneText).to_owned(),
            Self::NichtsGeaendert => text(Text::TrenntextNichtsGeaendert).to_owned(),
            Self::TrennzeichenFest => text(Text::TrenntextTrennzeichenFest).to_owned(),
            Self::ZuBreit(spalten) => satz(
                Text::TrenntextZuBreit,
                &[
                    ("spalten", &spalten),
                    ("hoechstens", &trenntext::HOECHSTENS_SPALTEN),
                ],
            ),
        }
    }
}

impl Editormeldung {
    /// Die Meldung des Markensprungs, falls er eine hat (C6).
    ///
    /// **Die Fallunterscheidung ueber den Fund steht hier und nicht beim
    /// Aufrufer.** Ein getroffener und ein verschobener Sprung melden nichts,
    /// weil beide an der richtigen Stelle landen; allein der dritte Fall
    /// meldet. Ein vierter Fund haelt den Bau an und erzwingt die Antwort auf
    /// die Frage, ob er zu melden ist.
    ///
    /// **Beide Auskuenfte des Sprungs gehen in einen Satz**, und keine
    /// Vorrangregel entscheidet zwischen ihnen. Das ist die Antwort auf
    /// `issues/260809-1631_*_ein-markensprung-kann-zwei-meldungen-zugleich-haben-und-die-zeile-traegt-eine.md`,
    /// und sie folgt aus dem Verhaeltnis der beiden: `Markensprung` traegt den
    /// Fund und die Lage der angesteuerten Nummer, und die beiden sind **nicht
    /// unabhaengig**. `krk_core::text::marke::wiederfinden` liefert
    /// [`Fund::Getroffen`] und [`Fund::Verschoben`] nur fuer eine Nummer, deren
    /// Zeile es gibt — `Zeilenindex::inhalt_der_zeile` beantwortet jede andere
    /// mit `None`. Eine von [`Zeilenlage::Getroffen`] verschiedene Lage kommt
    /// deshalb allein mit [`Fund::NichtGefunden`] vor.
    ///
    /// Daraus folgt der Zuschnitt: die erste Auskunft entscheidet **ob**
    /// gemeldet wird, die zweite **wohin** die Schreibmarke gekommen ist. Ein
    /// Vorrang zwischen zwei Saetzen waere falsch, denn er taete so, als koennte
    /// jede der beiden Auskuenfte fuer sich stehen; die zweite tut es nicht.
    /// Ein zusammengesetzter Fall neben den beiden einfachen waere ein dritter
    /// Wert fuer denselben Sachverhalt.
    ///
    /// Die drei Saetze stehen in [`Self::text`]; die Fallunterscheidung ueber
    /// die Lage ist dort vollstaendig und ohne Auffangzweig.
    #[must_use]
    pub fn markenstelle(sprung: &Markensprung) -> Option<Self> {
        match sprung.fund {
            Fund::Getroffen | Fund::Verschoben => None,
            Fund::NichtGefunden => Some(Self::MarkenstelleGeaendert {
                zeile: sprung.zeile,
                lage: sprung.sprung.lage,
            }),
        }
    }

    /// Der Satz, der dem Nutzer gezeigt wird.
    ///
    /// Vollstaendig und ohne Auffangzweig: eine neue Variante haelt den Bau an
    /// und erzwingt ihren Satz, statt still einen fremden zu bekommen.
    #[must_use]
    pub fn text(&self) -> String {
        match self {
            Self::Abgewiesen(abweisung) => abweisung.meldung(),
            // Ein Satzanfang fuer alle drei, weil alle drei dasselbe zuerst zu
            // sagen haben; die Lage sagt danach, wohin die Schreibmarke gekommen
            // ist. Vollstaendig und ohne Auffangzweig, wie die Fallunterscheidung
            // im Zeilensprung darunter.
            Self::MarkenstelleGeaendert { zeile, lage } => {
                let wohin = match lage {
                    Zeilenlage::Getroffen => {
                        satz(Text::EditorMarkeFuehrtAufZeile, &[("zeile", zeile)])
                    }
                    Zeilenlage::VorDerErsten => text(Text::EditorZeilenZaehlenAbEins).to_owned(),
                    Zeilenlage::HinterDerLetzten => {
                        satz(Text::EditorKeineZeileMehr, &[("zeile", zeile)])
                    }
                };
                satz(Text::EditorMarkenstelleGeaendert, &[("wohin", &wohin)])
            }
            Self::Gesichert { pfad } => satz(Text::EditorGesichert, &[("pfad", &pfad.display())]),
            Self::SichernGescheitert { grund } => grund.clone(),
            Self::KeineZeilennummer { eingabe } => {
                satz(Text::EditorKeineZeilennummer, &[("eingabe", eingabe)])
            }
            Self::ZeileVorDerErsten => text(Text::EditorZeilenZaehlenAbEins).to_owned(),
            Self::ZeileHinterDerLetzten { zeilenzahl } => anzahl(
                Zahlwort::EditorZeilenHinterDerLetzten,
                u64::try_from(*zeilenzahl).unwrap_or(u64::MAX),
                &[],
            ),
            Self::Suchstand { satz } => satz.clone(),
            Self::KeineSuche => text(Text::EditorKeineSuche).to_owned(),
            // Die Null ist ein eigener Satz, die Formen ab 1 ein Zahlwort;
            // der Unterschied ist die Zahlform und nicht die Sache.
            Self::Ersetzt { zahl: 0 } => text(Text::EditorKeinTrefferErsetzt).to_owned(),
            Self::Ersetzt { zahl } => anzahl(
                Zahlwort::EditorTrefferErsetzt,
                u64::try_from(*zahl).unwrap_or(u64::MAX),
                &[],
            ),
            Self::EintragAbgewiesen(abweisung) => abweisung.meldung().to_owned(),
            Self::Eintrag(art, antwort) => antwort.text(*art).to_owned(),
            Self::PinGeaendert { pfad } => {
                satz(Text::EditorPinGeaendert, &[("pfad", &pfad.display())])
            }
            Self::PinNichtGeaendert { grund } => grund.clone(),
            Self::QuicknoteKopiert { zeichen } => anzahl(
                Zahlwort::QuicknoteKopiert,
                u64::try_from(*zeichen).unwrap_or(u64::MAX),
                &[],
            ),
            Self::QuicknoteLeer => text(Text::QuicknoteLeer).to_owned(),
            Self::QuicknoteUnveraendert(Umformung::Singlestrip) => {
                text(Text::QuicknoteSinglestripUnveraendert).to_owned()
            }
            Self::QuicknoteUnveraendert(Umformung::Format) => {
                text(Text::QuicknoteFormatUnveraendert).to_owned()
            }
            Self::QuicknoteNichtKopiert => text(Text::QuicknoteNichtKopiert).to_owned(),
            Self::QuicknoteZuGross => text(Text::QuicknoteZuGross).to_owned(),
            Self::ProtokolltextKopiert { zeichen } => anzahl(
                Zahlwort::ProtokolltextKopiert,
                u64::try_from(*zeichen).unwrap_or(u64::MAX),
                &[],
            ),
            Self::ProtokolltextLeer => text(Text::ProtokolltextLeer).to_owned(),
            Self::ProtokolltextNichtKopiert => text(Text::ProtokolltextNichtKopiert).to_owned(),
            Self::QuicknoteOrdnerFehlt { ort: Some(ort) } => {
                satz(Text::QuicknoteOrdnerFehlt, &[("ort", ort)])
            }
            Self::QuicknoteOrdnerFehlt { ort: None } => {
                text(Text::QuicknoteKeinNotizordner).to_owned()
            }
            Self::QuicknoteFremdGeaendert => text(Text::QuicknoteFremdGeaendert).to_owned(),
            Self::QuicknoteNichtGelesen(grund) => satz(
                Text::QuicknoteNichtGelesen,
                &[("grund", &text(grund_der_unlesbarkeit(*grund)))],
            ),
            Self::QuicknoteNichtGesichert { fehler } => {
                satz(Text::QuicknoteNichtGesichert, &[("fehler", fehler)])
            }
            // Die zwei Dateinamen stehen im Kern und nicht in dieser Kiste.
            Self::QuicknoteUebernahme { ausgang, ort } => {
                heimordner::quicknote_uebernahmemeldung(ausgang, ort)
            }
            Self::Trennzeichen(dialekt) => satz(
                Text::TrenntextTrennzeichen,
                &[
                    (
                        "trennzeichen",
                        &crate::trenntextvorschau::trennzeichenname(dialekt.trennzeichen),
                    ),
                    ("herkunft", &herkunftsname(dialekt.herkunft)),
                ],
            ),
            Self::TabellenformVerweigert(Verweigerung::Unterminiert { zeile }) => {
                satz(Text::TrenntextUnterminiert, &[("zeile", zeile)])
            }
            Self::TabellenformVerweigert(Verweigerung::ZuVieleSpalten { spalten }) => satz(
                Text::TrenntextZuVieleSpalten,
                &[
                    ("spalten", spalten),
                    ("hoechstens", &trenntext::HOECHSTENS_SPALTEN),
                ],
            ),
            Self::Trenntext(antwort) => antwort.text(),
        }
    }
}

/// Woher die Wahl des Trennzeichens kommt, in der geltenden Sprache;
/// vollstaendig ueber [`Herkunft`] und ohne Auffangzweig.
#[must_use]
fn herkunftsname(herkunft: Herkunft) -> &'static str {
    text(match herkunft {
        Herkunft::Endung => Text::TrennzeichenHerkunftEndung,
        Herkunft::SepZeile => Text::TrennzeichenHerkunftSepZeile,
        Herkunft::Gleichmass => Text::TrennzeichenHerkunftGleichmass,
        Herkunft::Vorgabe => Text::TrennzeichenHerkunftVorgabe,
        Herkunft::Gewechselt => Text::TrennzeichenHerkunftGewechselt,
    })
}

/// Warum der Editor eine CSV- oder TSV-Datei nicht als Tabelle zeigt (E3,
/// E9 des Plans der CSV-Tabelle).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verweigerung {
    /// Ein Anfuehrungszeichen schliesst bis zum Dateiende nicht; der Rest der
    /// Datei waere eine einzige Zelle.
    Unterminiert {
        /// Die Zeile der Datei, ab 1 gezaehlt, in deren Satz es oeffnet.
        zeile: usize,
    },
    /// Die Datei traegt mehr Spalten, als die Tabelle zeigt
    /// (`trenntext::HOECHSTENS_SPALTEN`).
    ZuVieleSpalten {
        /// Wie viele Spalten sie traegt.
        spalten: usize,
    },
}

/// Ob der Editor diesen Index als Tabelle zeigt, oder warum nicht (E3, E9).
///
/// **Rein und ohne Fenster pruefbar.** Das unterminierte Anfuehrungszeichen
/// geht vor: eine Datei, die eins traegt, liest sich ohnehin falsch, und ihre
/// Spaltenzahl sagt dann nichts. Die Zeile ist die Nummer des Satzes ab 1,
/// wie die Nummernspalte sie zeigt; ein Vorspann aus `sep=` zaehlt nicht mit.
#[must_use]
fn tabellenform_verweigert(index: &Satzindex) -> Option<Verweigerung> {
    if let Some(satz) = index.unterminiert() {
        return Some(Verweigerung::Unterminiert { zeile: satz + 1 });
    }
    (index.spaltenzahl() > trenntext::HOECHSTENS_SPALTEN).then(|| Verweigerung::ZuVieleSpalten {
        spalten: index.spaltenzahl(),
    })
}

/// Was der Editor ueber die gehaltene CSV- oder TSV-Datei weiss.
struct Trenntextlage {
    /// Wie die Datei zu lesen ist; gesetzt, wenn sie eintrifft (E2), und
    /// neu gesetzt allein von [`Self::trennzeichen_weiter`].
    dialekt: Dialekt,
    /// Die zuletzt gebildete Sicht, falls es eine gibt. Sie gehoert zu dem
    /// Stand, dessen Abschrift sie traegt, und zu keinem anderen.
    sicht: Option<Trenntextsicht>,
    /// Ob sich diese Datei in der Formatansicht nicht als Tabelle zeigen
    /// laesst (E3, E9) und deshalb als Text steht.
    ///
    /// **Ein Feld der Datei und keine Wahl der Ansicht**: bis zum 261019
    /// stellte der Rueckfall die Ansicht des Modells auf Roh, und weil die
    /// Ansicht nach C3 ueber jeden Dateiwechsel stehen bleibt, sah jede
    /// folgende Markdown- oder Eintragsdatei danach Rohtext
    /// (`261019-0037-eine-csv-die-keine-tabelle-ergibt-schaltet-die-ansicht-fuer-jede-folgende-datei-auf-roh.md`).
    /// Gesetzt allein in [`Editorbereich::tabellenform_pruefen`], geloescht mit
    /// jeder neuen Lage, mit dem Ansichtswechsel und mit „Trennzeichen
    /// wechseln“, die beide neu pruefen. **Der Ansichtswechsel stellt dabei
    /// die Ansicht nicht um**, solange das Feld steht: `ctrl+cmd+e` versucht
    /// nach einer Berichtigung im Text die Tabelle erneut, wie es `HowTo.md`
    /// zusagt.
    verweigert: bool,
}

impl Trenntextlage {
    /// Wechselt das Trennzeichen reihum (E2, Befehl „Trennzeichen wechseln“)
    /// und nennt den neuen Dialekt.
    ///
    /// **Die Deutung wechselt und kein Byte**: der Stand bleibt, wie er ist,
    /// allein die Sicht faellt, weil sie im alten Dialekt zerlegt ist, und
    /// entsteht beim naechsten Nachzug neu. Eine `.tsv` erreicht diese Stelle
    /// nicht; die Zulaessigkeit graut den Befehl dort aus, und
    /// `Editorbereich::trennzeichen_wechseln` fragt vorher.
    fn trennzeichen_weiter(&mut self) -> Dialekt {
        self.dialekt = self.dialekt.gewechselt();
        self.sicht = None;
        self.verweigert = false;
        self.dialekt
    }
}

/// Der Dialekt einer eben eingetroffenen CSV- oder TSV-Datei (E2).
///
/// **Ein Neuladen derselben Datei behaelt ein gewechseltes Trennzeichen**:
/// der Wechsel gilt nach E2 fuer die geoeffnete Datei, und ein Neuladen nach
/// einer Aenderung von aussen ist dieselbe geoeffnete Datei. Bis zum 261019
/// waehlte KRK dabei still wieder nach der Regel
/// (`261019-0037-ein-neuladen-derselben-csv-nimmt-das-gewechselte-trennzeichen-still-zurueck.md`).
/// Jede andere Lage — eine andere Datei, ein nicht gewechselter Dialekt —
/// waehlt nach der Regel des Kerns. Rein und ohne Fenster pruefbar.
#[must_use]
fn dialekt_beim_eintreffen(
    art: trenntext::Art,
    stand: &str,
    dieselbe_datei: bool,
    bisher: Option<Dialekt>,
) -> Dialekt {
    match bisher {
        Some(dialekt) if dieselbe_datei && dialekt.herkunft == trenntext::Herkunft::Gewechselt => {
            dialekt
        }
        _ => trenntext::dialekt_erkennen(art, stand),
    }
}

#[cfg(test)]
thread_local! {
    /// Wie oft auf diesem Faden zerlegt wurde, fuer die Probe
    /// `der_index_entsteht_nur_bei_gezeigter_tabelle`.
    static ZERLEGUNGEN: Cell<usize> = const { Cell::new(0) };
}

/// **Die eine Stelle, an der der Editor einen Stand zerlegt** (E9); die
/// Probe zaehlt hier mit.
#[must_use]
fn zerlegen(stand: &str, dialekt: &Dialekt) -> Satzindex {
    #[cfg(test)]
    ZERLEGUNGEN.with(|zahl| zahl.set(zahl.get() + 1));
    trenntext::indexieren(stand, dialekt)
}

/// Die Sicht auf `stand`: die gebildete, wenn sie zu ihm gehoert, sonst eine
/// neu zerlegte mit der naechsten Generation (E9).
///
/// **Rein bis auf den Zaehler der Generation und ohne Fenster pruefbar.**
/// Verglichen wird der Text und nicht ein Zeiger, weil die Sicht eine
/// Abschrift traegt; zwei verschieden lange Texte trennt der Vergleich ohne
/// einen Durchlauf.
fn trenntextsicht_fuer(
    stand: &str,
    lage: &mut Trenntextlage,
    generation: &Cell<u64>,
) -> Trenntextsicht {
    if let Some(sicht) = &lage.sicht
        && sicht.text() == stand
    {
        return sicht.clone();
    }
    let index = zerlegen(stand, &lage.dialekt);
    generation.set(generation.get() + 1);
    let sicht = Trenntextsicht::neu(Rc::from(stand), Rc::new(index), generation.get());
    lage.sicht = Some(sicht.clone());
    sicht
}

/// Die Sicht, die der Nachzug der Tabelle zeigt: **allein in der Form
/// Trenntext**, also nur, wenn die Tabelle zu sehen ist (E9). In der
/// Rohansicht wird beim Tippen nichts zerlegt; die Sicht gilt dann als
/// veraltet und entsteht beim naechsten Wechsel in die Tabelle oder bei der
/// naechsten Handlung neu.
fn sicht_zum_nachzug(
    form: Editorform,
    stand: &str,
    lage: &mut Trenntextlage,
    generation: &Cell<u64>,
) -> Option<Trenntextsicht> {
    (form == Editorform::Trenntext).then(|| trenntextsicht_fuer(stand, lage, generation))
}

/// Ein Stand der Tabelle einer CSV als Neustand: der Text, und als Auswahl
/// die erste Zeile des Bereichs danach, falls er eine hat.
///
/// **Die Spalten des Bereichs fallen hier und gehen nicht verloren**: der
/// Neustand traegt eine Zeile, weil `umbau_anwenden` fuer jede Art eine
/// Zeile waehlt, und wer den ganzen Bereich meint, setzt ihn danach ueber
/// `Eintragsansicht::bereich_setzen` ([`Editorbereich::trenntext_umbauen`]).
fn als_neustand(stand: Trenntextstand) -> Neustand {
    Neustand {
        auswahl: (!stand.auswahl.zeilen.is_empty()).then_some(stand.auswahl.zeilen.start),
        text: stand.text,
    }
}

/// Was eine Handlung an der Tabelle einer CSV bewirkt und was sie dem Nutzer
/// sagt (E13 des Plans der CSV-Tabelle); das Gegenstueck zu
/// [`handlung_rechnen`] fuer diese eine Art.
///
/// **Rein und ohne Fenster pruefbar**, und jede Rechnung steht im Kern
/// (`krk_core::trenntext`), der allein die Bytes der beruehrten Saetze
/// ersetzt. `auswahl` ist die Rechteckauswahl der Tabelle (E10): Loeschen
/// und Verschieben wirken auf ihre Zeilen als Block (E13), und ein Bereich,
/// der hinter der letzten Zeile beginnt, zaehlt wie keiner. **Ein
/// unterminiertes Anfuehrungszeichen haelt jede Handlung an**, mit dem Grund,
/// aus dem auch die Tabelle nicht steht: ein angehaengter Satz laege sonst im
/// offenen Feld.
///
/// Der Stand danach traegt den Bereich, den der Kern nennt, und nicht allein
/// eine Zeile; [`als_neustand`] macht daraus den Neustand des Umbaus.
fn trenntext_handlung_rechnen(
    stand: &str,
    index: &Satzindex,
    handlung: Handlung,
    auswahl: Option<&Zellbereich>,
) -> (Editormeldung, Option<Trenntextstand>) {
    use Eintragsantwort as A;
    let antwort = |antwort| Editormeldung::Eintrag(Eintragsart::Trenntext, antwort);
    if let Some(satz) = index.unterminiert() {
        return (
            Editormeldung::TabellenformVerweigert(Verweigerung::Unterminiert { zeile: satz + 1 }),
            None,
        );
    }
    let gewaehlt = auswahl.filter(|auswahl| auswahl.zeilen.start < index.zeilenzahl());
    let ohne_auswahl = (antwort(A::KeinEintragGewaehlt), None);
    match handlung {
        Handlung::Hinzufuegen => match trenntext::zeile_anhaengen(stand, index) {
            Some(neu) => (antwort(A::Hinzugefuegt), Some(neu)),
            None => (antwort(A::KeineTabelle), None),
        },
        Handlung::Bearbeiten => match gewaehlt {
            Some(_) => (antwort(A::BearbeitungBegonnen), None),
            None => ohne_auswahl,
        },
        Handlung::Verschieben(richtung) => {
            let Some(auswahl) = gewaehlt else {
                return ohne_auswahl;
            };
            match trenntext::zeilen_verschieben(stand, index, auswahl, richtung) {
                Some(neu) => (antwort(A::Verschoben), Some(neu)),
                None => match richtung {
                    Richtung::Hoch => (antwort(A::SchonOben), None),
                    Richtung::Runter => (antwort(A::SchonUnten), None),
                },
            }
        }
        Handlung::Loeschen => {
            match gewaehlt.and_then(|auswahl| trenntext::zeilen_loeschen(stand, index, auswahl)) {
                Some(neu) => (antwort(A::Geloescht), Some(neu)),
                None => ohne_auswahl,
            }
        }
        Handlung::Abhaken => (antwort(A::Abgehakt), None),
    }
}

/// Eine Handlung allein an der Tabelle einer CSV, neben den Eintragsbefehlen
/// (E12 und E14 des Plans der CSV-Tabelle).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tabellenhandlung {
    /// So viele leere Zeilen ueber der Auswahl, wie sie Zeilen umfasst.
    ZeilenDarueber,
    /// Eine leere Spalte links der Auswahl.
    SpalteLinks,
    /// Eine leere Spalte hinter der letzten.
    SpalteAnhaengen,
    /// Die Spalten der Auswahl fort.
    SpaltenLoeschen,
    /// Ein TSV-Text aus der Zwischenablage als Block ab der oberen linken
    /// Zelle der Auswahl.
    Einfuegen(String),
}

/// Was eine Handlung allein an der Tabelle einer CSV bewirkt und was sie dem
/// Nutzer sagt; das Gegenstueck zu [`trenntext_handlung_rechnen`] fuer die
/// Befehle aus E14 und das Einfuegen aus E12.
///
/// **Rein und ohne Fenster pruefbar**, und jede Rechnung steht im Kern, der
/// allein die Bytes der beruehrten Saetze ersetzt. Ohne Auswahl, also in
/// einer Tabelle ohne Zeilen, gilt die Zelle A1. Ein unterminiertes
/// Anfuehrungszeichen haelt jede Handlung an wie dort; eine Handlung, nach der
/// die Tabelle mehr Spalten truege, als sie zeigt, unterbleibt (E9). Das
/// Einfuegen ist **eine** Handlung, auch wenn es Zeilen anhaengt und Saetze
/// auffuellt, und damit ein `cmd+z`.
fn tabellenhandlung_rechnen(
    stand: &str,
    index: &Satzindex,
    handlung: &Tabellenhandlung,
    auswahl: Option<&Zellbereich>,
) -> (Editormeldung, Option<Trenntextstand>) {
    use Trenntextantwort as T;
    if let Some(satz) = index.unterminiert() {
        return (
            Editormeldung::TabellenformVerweigert(Verweigerung::Unterminiert { zeile: satz + 1 }),
            None,
        );
    }
    let antwort = |antwort| Editormeldung::Trenntext(antwort);
    let auswahl = auswahl.cloned().unwrap_or_else(|| Zellbereich::zelle(0, 0));
    let spaltenzahl = index.spaltenzahl();
    let zu_breit = |spalten: usize| {
        (spalten > trenntext::HOECHSTENS_SPALTEN).then_some((antwort(T::ZuBreit(spalten)), None))
    };
    let unveraendert = (antwort(T::NichtsGeaendert), None);
    match handlung {
        Tabellenhandlung::ZeilenDarueber => {
            match trenntext::zeilen_einfuegen(stand, index, &auswahl) {
                Some(neu) => (
                    antwort(T::ZeilenEingefuegt(neu.auswahl.zeilen.len())),
                    Some(neu),
                ),
                None => unveraendert,
            }
        }
        Tabellenhandlung::SpalteLinks | Tabellenhandlung::SpalteAnhaengen => {
            if let Some(abgewiesen) = zu_breit(spaltenzahl + 1) {
                return abgewiesen;
            }
            let (an, gelungen) = if *handlung == Tabellenhandlung::SpalteLinks {
                (auswahl.spalten.start.min(spaltenzahl), T::SpalteEingefuegt)
            } else {
                (spaltenzahl, T::SpalteAngehaengt)
            };
            match trenntext::spalte_einfuegen(stand, index, an, &auswahl) {
                Some(neu) => (antwort(gelungen), Some(neu)),
                None => unveraendert,
            }
        }
        Tabellenhandlung::SpaltenLoeschen => {
            match trenntext::spalten_loeschen(stand, index, &auswahl) {
                Ok(Some(neu)) => (
                    antwort(T::SpaltenGeloescht(
                        auswahl.spalten.end.min(spaltenzahl)
                            - auswahl.spalten.start.min(spaltenzahl),
                    )),
                    Some(neu),
                ),
                Ok(None) => unveraendert,
                Err(trenntext::LetzteSpalte) => (antwort(T::LetzteSpalte), None),
            }
        }
        Tabellenhandlung::Einfuegen(text) => {
            let block = trenntext::tsv_lesen(text);
            let breite = block.iter().map(Vec::len).max().unwrap_or(0);
            if block.is_empty() || breite == 0 {
                return (antwort(T::AblageOhneText), None);
            }
            let zeile = auswahl.zeilen.start.min(index.zeilenzahl());
            let spalte = auswahl.spalten.start;
            if let Some(abgewiesen) = zu_breit(spaltenzahl.max(spalte + breite)) {
                return abgewiesen;
            }
            match trenntext::bereich_einsetzen(stand, index, zeile, spalte, &block) {
                Some(neu) => (
                    antwort(T::BereichEingefuegt {
                        zeilen: block.len(),
                        spalten: breite,
                    }),
                    Some(neu),
                ),
                None => unveraendert,
            }
        }
    }
}

/// Was der Text einer Zelle der Tabelle einer CSV am Stand aendert (E5, E7,
/// E16): der Kern ersetzt allein das Feld der Zelle und fuellt hinter dem
/// letzten Feld mit Trennzeichen auf; `None`, wenn nichts geaendert ist.
///
/// **Jeder Text ist erlaubt**: die Pruefung weist in dieser Form nichts ab,
/// und der Kern setzt Anfuehrungszeichen, wo der Wert sie braucht. Gewaehlt
/// ist danach die Zeile der Zelle.
#[must_use]
fn trenntext_zellenrechnung(
    stand: &str,
    index: &Satzindex,
    zelle: Zelle,
    text: &str,
) -> Option<Neustand> {
    trenntext::zelle_setzen(stand, index, zelle.stelle, zelle.spalte, text).map(als_neustand)
}

/// Was eine Handlung an der Eintragstabelle dem Nutzer sagt (C6, C5).
///
/// **Jede Handlung antwortet**, auch die gelungene, aus demselben Grund, aus
/// dem [`Editormeldung::Gesichert`] sich meldet: kommentarlos nichts zu tun ist
/// nicht zulaessig, und eine Handlung, die nichts tun kann, sagt warum. Ein Wert
/// je Antwort und keine Zeichenkette beim Rufer; die Saetze stehen in
/// [`Self::text`], je [`Eintragsart`], vollstaendig und ohne Auffangzweig.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Eintragsantwort {
    /// Der Editor zeigt keine Aufgabentabelle; die Handlung hat keinen
    /// Gegenstand.
    ///
    /// **Seit Schritt 3.3 nur noch ein Rueckfall.** Die Zulaessigkeit haelt
    /// jeden der sechs Befehle vorher an, wenn die Form nicht passt, und graut
    /// seinen Menueeintrag aus; ueber einen Befehl kommt diese Antwort nicht
    /// mehr an. Sie bleibt, weil `handlung_ausfuehren` die Form trotzdem fragt
    /// und eine Antwort braucht, falls ein kuenftiger Rufer an der Regel
    /// vorbeigeht.
    KeineTabelle,
    /// Die Handlung braucht eine gewaehlte Aufgabe, und es ist keine gewaehlt.
    KeinEintragGewaehlt,
    /// Eine leere Aufgabe steht am Ende, und ihre Zelle ist in Bearbeitung.
    Hinzugefuegt,
    /// Die Zelle der gewaehlten Aufgabe ist in Bearbeitung.
    BearbeitungBegonnen,
    /// Die laufende Zelle ist uebernommen.
    Uebernommen,
    /// Die Aufgabe ist abgehakt.
    Abgehakt,
    /// Die Aufgabe ist wieder offen.
    WiederOffen,
    /// Gewaehlt ist eine Ueberschrift der Aufgabentabelle, und eine
    /// Ueberschrift hat kein Kaestchen; abgehakt ist nichts.
    UeberschriftOhneKaestchen,
    /// Die Aufgabe hat mit ihrer Nachbarin getauscht.
    Verschoben,
    /// Die Aufgabe steht schon zuoberst.
    SchonOben,
    /// Die Aufgabe steht schon zuunterst.
    SchonUnten,
    /// Die Aufgabenzeile ist fort; ihre fremden Zeilen bleiben.
    Geloescht,
    /// AppKit hat das Ende der Zelle abgelehnt, ohne dass die Pruefung einen
    /// Grund genannt haette.
    ZelleBleibt,
    /// `esc` hat eine geaenderte Zelle uebernommen und nicht verworfen, und
    /// `cmd+z` nimmt die Uebernahme zurueck (C5, Moeglichkeit 2 von
    /// `260926-0115_*_was-tut-esc-in-einer-geaenderten-zelle-der-eintragstabellen.md`).
    MitEscUebernommen,
}

impl Eintragsantwort {
    /// Der Satz fuer die Statuszeile, in der Tabelle dieser Art.
    ///
    /// `Abgehakt` und `WiederOffen` gibt es in der Geheimnistabelle nicht, die
    /// Zulaessigkeit laesst das Abhaken dort nicht durch; ihre Saetze nennen
    /// den Eintrag trotzdem, damit die Tafel vollstaendig bleibt und nichts
    /// Falsches sagt.
    #[must_use]
    pub fn text(self, art: Eintragsart) -> &'static str {
        /// Die Spalte der Tafel unten: eine je Familie von Saetzen.
        #[derive(Clone, Copy)]
        enum Satzfamilie {
            A,
            G,
            Z,
        }
        use Satzfamilie::{A, G, Z};
        // Die Familie der Geheimnistabelle war bis zum 261111 die der
        // Notiztabelle, mit der sie die Saetze teilte. Seit die Notiztabelle
        // gefallen ist, gehoert sie allein den Geheimnissen und spricht vom
        // Eintrag statt von der Notiz (E4 des Plans
        // `261111-0852-plan-menue-navigation-und-notizordner-mit-minutes.md`).
        // Vollstaendig und ohne Auffangzweig.
        let art = match art {
            Eintragsart::Aufgaben => A,
            Eintragsart::Geheimnisse => G,
            // Die Tabelle einer CSV spricht von Zeilen und Zellen (Schritt 3
            // des Plans der CSV-Tabelle).
            Eintragsart::Trenntext => Z,
        };
        let schluessel = match (self, art) {
            (Self::KeineTabelle, A) => Text::EintragKeineAufgabentabelle,
            (Self::KeineTabelle, Z) => Text::EintragKeineTrenntexttabelle,
            (Self::KeinEintragGewaehlt, Z) => Text::EintragKeineZeileGewaehlt,
            (Self::Hinzugefuegt, Z) => Text::EintragZeileHinzugefuegt,
            (Self::BearbeitungBegonnen, Z) => Text::EintragZelleBearbeitung,
            (Self::Uebernommen, Z) => Text::EintragZelleUebernommen,
            (Self::Abgehakt | Self::WiederOffen | Self::UeberschriftOhneKaestchen, Z) => {
                Text::EintragZeileOhneKaestchen
            }
            (Self::Verschoben, Z) => Text::EintragZeileVerschoben,
            (Self::SchonOben, Z) => Text::EintragZeileSchonOben,
            (Self::SchonUnten, Z) => Text::EintragZeileSchonUnten,
            (Self::Geloescht, Z) => Text::EintragZeileGeloescht,
            (Self::MitEscUebernommen, Z) => Text::EintragZelleMitEscUebernommen,
            (Self::KeineTabelle, G) => Text::EintragKeineGeheimnistabelle,
            (Self::KeinEintragGewaehlt, A) => Text::EintragKeineAufgabeGewaehlt,
            (Self::KeinEintragGewaehlt, G) => Text::EintragKeinGeheimnisGewaehlt,
            (Self::Hinzugefuegt, A) => Text::EintragAufgabeHinzugefuegt,
            (Self::Hinzugefuegt, G) => Text::EintragGeheimnisHinzugefuegt,
            (Self::BearbeitungBegonnen, A) => Text::EintragAufgabeBearbeitung,
            (Self::BearbeitungBegonnen, G) => Text::EintragGeheimnisBearbeitung,
            (Self::Uebernommen, A) => Text::EintragAufgabeUebernommen,
            (Self::Uebernommen, G) => Text::EintragGeheimnisUebernommen,
            (Self::Abgehakt, A) => Text::EintragAufgabeAbgehakt,
            (Self::Abgehakt | Self::WiederOffen | Self::UeberschriftOhneKaestchen, G) => {
                Text::EintragGeheimnisOhneKaestchen
            }
            (Self::UeberschriftOhneKaestchen, A) => Text::EintragUeberschriftOhneKaestchen,
            (Self::WiederOffen, A) => Text::EintragAufgabeWiederOffen,
            (Self::Verschoben, A) => Text::EintragAufgabeVerschoben,
            (Self::Verschoben, G) => Text::EintragGeheimnisVerschoben,
            (Self::SchonOben, A) => Text::EintragAufgabeSchonOben,
            (Self::SchonOben, G) => Text::EintragGeheimnisSchonOben,
            (Self::SchonUnten, A) => Text::EintragAufgabeSchonUnten,
            (Self::SchonUnten, G) => Text::EintragGeheimnisSchonUnten,
            (Self::Geloescht, A) => Text::EintragAufgabeGeloescht,
            (Self::Geloescht, G) => Text::EintragGeheimnisGeloescht,
            (Self::ZelleBleibt, A | G | Z) => Text::EintragZelleBleibt,
            (Self::MitEscUebernommen, A) => Text::EintragAufgabeMitEscUebernommen,
            (Self::MitEscUebernommen, G) => Text::EintragGeheimnisMitEscUebernommen,
        };
        text(schluessel)
    }
}

/// Wie der Versuch ausgegangen ist, eine laufende Zelle zu uebernehmen (C6.7).
///
/// Der Ausgang von [`Editorbereich::zelle_uebernehmen`], der einen
/// Eintrittsstelle fuer KRKs eigene Wege. **Wer `Abgewiesen` bekommt, laesst
/// seinen Anlass unterbleiben**: die Zelle steht weiter in Bearbeitung und
/// traegt Text, der nicht im Stand steht, und ein Sichern, Schliessen oder
/// Wechseln danach naehme ihn nicht mit.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use = "ein abgewiesener Ausgang verlangt, dass der Anlass unterbleibt"]
pub enum Zellenausgang {
    /// Es wurde keine Zelle bearbeitet.
    KeineZelle,
    /// Die Zelle ist zu Ende; ein geaenderter Text steht als Umbau im Stand.
    Uebernommen,
    /// Die Zelle bleibt in Bearbeitung, aus dem genannten Grund.
    Abgewiesen(Editormeldung),
}

/// Eine Handlung an der Eintragstabelle, wie [`Editorbereich::handlung_ausfuehren`]
/// sie ausfuehrt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Handlung {
    /// Eine leere Aufgabe ans Ende, danach ihre Zelle in Bearbeitung.
    Hinzufuegen,
    /// Die Zelle der gewaehlten Aufgabe in Bearbeitung.
    Bearbeiten,
    /// Die gewaehlte Aufgabe eine Stelle weiter.
    Verschieben(Richtung),
    /// Die gewaehlte Aufgabenzeile fort.
    Loeschen,
    /// Die gewaehlte Aufgabe abhaken oder wieder oeffnen.
    Abhaken,
}

/// Was eine Handlung am Stand bewirkt und was sie dem Nutzer sagt (C6, C5).
///
/// **Rein und ohne Fenster pruefbar**: die Rechnung steht im Kern
/// (`krk_core::heimordner::eintraege::aufgaben` und `notizen`), und hier wird
/// allein entschieden, welche Handlung des Kerns gilt und welche Antwort daraus
/// wird. `zeile` ist der Eintrag, auf den sie wirkt; eine Stelle hinter dem
/// letzten zaehlt wie keine. Ein `None` als Neustand heisst: kein Umbau, auch
/// nicht ein leerer, und damit keine Handlung im Rueckgaengigstapel.
///
/// **Die Geheimnistabelle kennt kein Abhaken**: die Zulaessigkeit haelt den
/// Befehl dort an, und kommt er trotzdem an, antwortet er wie in der
/// Textflaeche, ohne Umbau. `zeile` ist die Stelle im Stand und nie die Zeile
/// auf dem Schirm; die Umrechnung steht in der Tabelle.
fn handlung_rechnen(
    stand: &str,
    art: Eintragsart,
    handlung: Handlung,
    zeile: Option<usize>,
) -> (Editormeldung, Option<Neustand>) {
    use Eintragsantwort as A;
    let antwort = |antwort| Editormeldung::Eintrag(art, antwort);
    let anzahl = match art {
        Eintragsart::Aufgaben => Aufgaben::lesen(stand).bloecke().len(),
        Eintragsart::Geheimnisse => Notizen::lesen(stand).bloecke().len(),
        // Die Tabelle einer CSV rechnet ueber `trenntext_handlung_rechnen`,
        // das den Index der Datei braucht und das der Rufer statt dieser
        // Funktion waehlt. Ein Rufer, der trotzdem hier ankommt, bekommt die
        // Antwort ohne Tabelle und keinen Umbau.
        Eintragsart::Trenntext => return (antwort(A::KeineTabelle), None),
    };
    let gewaehlt = zeile.filter(|stelle| *stelle < anzahl);
    let ohne_auswahl = (antwort(A::KeinEintragGewaehlt), None);
    match handlung {
        Handlung::Hinzufuegen => {
            let neu = match art {
                Eintragsart::Aufgaben => aufgaben::hinzufuegen(stand, ""),
                // Ein leerer Eintrag in der Grundform, mit allen vier
                // Feldzeilen (Entscheidung 1 des Plans der sechs Felder).
                Eintragsart::Geheimnisse => {
                    geheimnisse::hinzufuegen(stand, &Geheimnisentwurf::default())
                }
                // Oben beantwortet, wie in jedem Zweig darunter.
                Eintragsart::Trenntext => return (antwort(A::KeineTabelle), None),
            };
            match neu {
                Ok(neustand) => (antwort(A::Hinzugefuegt), Some(neustand)),
                Err(abweisung) => (Editormeldung::EintragAbgewiesen(abweisung), None),
            }
        }
        Handlung::Bearbeiten => match gewaehlt {
            Some(_) => (antwort(A::BearbeitungBegonnen), None),
            None => ohne_auswahl,
        },
        Handlung::Verschieben(richtung) => {
            let Some(stelle) = gewaehlt else {
                return ohne_auswahl;
            };
            let verschoben = match art {
                Eintragsart::Aufgaben => aufgaben::verschieben(stand, stelle, richtung),
                Eintragsart::Geheimnisse => geheimnisse::verschieben(stand, stelle, richtung),
                // Oben beantwortet; die Zeile steht, damit die Unterscheidung
                // vollstaendig bleibt.
                Eintragsart::Trenntext => None,
            };
            match verschoben {
                Some(neustand) => (antwort(A::Verschoben), Some(neustand)),
                None => match richtung {
                    Richtung::Hoch => (antwort(A::SchonOben), None),
                    Richtung::Runter => (antwort(A::SchonUnten), None),
                },
            }
        }
        Handlung::Loeschen => {
            let geloescht = gewaehlt.and_then(|stelle| match art {
                Eintragsart::Aufgaben => aufgaben::loeschen(stand, stelle),
                Eintragsart::Geheimnisse => geheimnisse::loeschen(stand, stelle),
                Eintragsart::Trenntext => None,
            });
            match geloescht {
                Some(neustand) => (antwort(A::Geloescht), Some(neustand)),
                None => ohne_auswahl,
            }
        }
        Handlung::Abhaken if art != Eintragsart::Aufgaben => (
            Editormeldung::Eintrag(Eintragsart::Aufgaben, A::KeineTabelle),
            None,
        ),
        Handlung::Abhaken => {
            let Some(stelle) = gewaehlt else {
                return ohne_auswahl;
            };
            // Eine Ueberschrift hat kein Kaestchen, und der Kern rechnet fuer
            // sie keinen Umbau (Modulkopf von `heimordner::eintraege`,
            // „Handlungen“); gesagt wird es trotzdem, weil jede Handlung
            // antwortet.
            let Some(neustand) = aufgaben::abhaken(stand, stelle) else {
                return (antwort(A::UeberschriftOhneKaestchen), None);
            };
            let erledigt = eintragsansicht::aufgabenzeilen(&neustand.text)
                .get(stelle)
                .is_some_and(|eintrag| eintrag.erledigt);
            let geschehen = if erledigt {
                A::Abgehakt
            } else {
                A::WiederOffen
            };
            (antwort(geschehen), Some(neustand))
        }
    }
}

/// Der Stand, den ein `cmd+z` wiederherstellt (C5).
///
/// **Die Zeichen und die Auswahl gehoeren zusammen.** Ein Rueckgaengig, das den
/// Text wiederherstellt und die Schreibmarke am Dateianfang liegen laesst, ist
/// die halbe Handlung: derselbe Grund, aus dem
/// [`Editorbereich::flaeche_richten`] die Schreibmarke mitrechnet, statt sie
/// wandern zu lassen.
///
/// # Der Punkt traegt den geaenderten Bereich und nicht den ganzen Stand
///
/// Bis zum 260810-1241 stand hier der **ganze** Stand vor dem Umbau als
/// `String`, und der Stapel des `NSUndoManager` hat keine Tiefengrenze. Damit
/// war der gehaltene Speicher das Produkt aus Dateigroesse und Zahl der
/// Handlungen: an der Editorgrenze von 16 MB und den hundert Ersetzungen, die C5
/// mit „der wievielte gerade angesteuert ist" selbst anbietet, rund 1,6 GB, frei
/// erst mit dem naechsten Dateiwechsel
/// (`issues/260810-1241_*_der-rueckgaengigstapel-haelt-je-eigener-handlung-eine-ganze-abschrift-und-ist-unbegrenzt.md`).
///
/// **Die Abschrift war nicht unvermeidlich, und deshalb steht hier keine
/// Tiefengrenze, sondern eine andere Darstellung.** Ein Umbau des Textes ist der
/// Austausch **eines** Bereichs: `entfernt` an der Stelle `anfang` gegen
/// `eingefuegt` Bytes. Alles davor und alles danach ist in beiden Staenden
/// dasselbe und braucht nicht aufgehoben zu werden. Gemessen an einem Stand von
/// 16 MB mit einer Ersetzung darin:
///
/// ```text
///   Darstellung                 je Handlung      100 Handlungen
///   ganzer Stand (bis 1241)     16 777 219 B     1 677 721 900 B
///   geaenderter Bereich         3 B              300 B
/// ```
///
/// Die Zahlen stehen nicht hier, weil sie hier geglaubt werden sollen, sondern
/// weil
/// `ein_umkehrpunkt_traegt_den_geaenderten_bereich_und_nicht_den_ganzen_stand`
/// sie an derselben Grenze nachrechnet und den Bau anhaelt, wenn eine spaetere
/// Fassung wieder den ganzen Stand aufhebt.
///
/// **`setLevelsOfUndo` steht bewusst nirgends.** Eine Tiefengrenze gaebe es nur
/// fuer den ganzen Verwalter, und der traegt nach der Anmeldung in
/// [`Editorbereich::umkehrung_anmelden`] die Handlungen der Flaeche mit — also
/// das Tippen. Sie zu begrenzen aendert eine Zusage, die weder C4 noch C5 macht.
/// Und sie faengt den Preis nicht, um den es geht: eine Grenze in **Handlungen**
/// laesst hundert Handlungen von je einer Dateigroesse zu, also genau die
/// 1,6 GB, die `260810-1241` gefunden hat.
///
/// **Was der Bereich nicht deckelt, deckelt das Budget.** Der Bereich ist klein,
/// solange die geaenderten Stellen beieinander liegen; deckt er die ganze Datei —
/// ein Sammelersetzen, dessen Ersatztext den Suchtext enthaelt —, ist er so lang
/// wie sie. Die Summe ueber alle angemeldeten Handlungen deckelt deshalb
/// [`STAPELBUDGET`], gezaehlt von [`Stapellast`] und angewandt in
/// [`Editorbereich::verlauf_fuer_umbau`].
///
/// **Was der Umbau nicht abschafft, ist die voruebergehende Abschrift.** Wer
/// einen Punkt bildet, hat beide Staende gleichzeitig zu halten, und einer von
/// beiden kommt bei drei der vier Anlaesse als Kopie aus dem Modell. Sie faellt
/// am Ende des Blocks, in dem sie entstand, und geht deshalb in keinen Stapel
/// ein; der Preis ist ein `memcpy` je Handlung neben den beiden Durchgaengen, die
/// `krk_core::text::suche` fuer dieselbe Handlung ohnehin faehrt.
struct Umkehrpunkt {
    /// Der Byteversatz **im Stand nach dem Umbau**, ab dem sich die beiden
    /// Staende unterscheiden. Eine Zeichengrenze, siehe
    /// [`gemeinsamer_anfang`].
    anfang: usize,
    /// Die Zeichen, die der Stand **vor** dem Umbau ab [`Self::anfang`] trug. In
    /// gehaltener Form, weil sie aus dem Modell kommen.
    entfernt: String,
    /// Wie viele Bytes der Stand **nach** dem Umbau ab [`Self::anfang`] traegt.
    /// Sie treten fuer [`Self::entfernt`] zurueck.
    eingefuegt: usize,
    /// Die Auswahl der Flaeche vor dem Umbau, in AppKits Koordinate.
    auswahl: NSRange,
}

impl Umkehrpunkt {
    /// Der Punkt, der `nachher` wieder zu `vorher` macht.
    ///
    /// **Ein Bereich und nicht mehrere.** Ein Sammelersetzen aendert viele
    /// Stellen; dieser Punkt fasst sie in **einen** Bereich von der ersten bis
    /// zur letzten zusammen. Das ist mehr als das Notwendige und trotzdem
    /// richtig: die Wiederherstellung ist zeichengleich, und die Zahl der
    /// Bereiche zu fuehren hiesse, die Regeln des Ersetzens hier ein zweites Mal
    /// zu tragen. Was ein Ersetzen geaendert hat, weiss `krk_core::text::suche`
    /// und nicht diese Datei.
    ///
    /// Die beiden Staende werden geliehen und nicht genommen: der Punkt haelt
    /// danach allein den Unterschied.
    #[must_use]
    fn zwischen(vorher: &str, nachher: &str, auswahl: NSRange) -> Self {
        let anfang = gemeinsamer_anfang(vorher, nachher);
        let schwanz = gemeinsamer_schwanz(vorher, nachher, anfang);
        Self {
            anfang,
            entfernt: vorher[anfang..vorher.len() - schwanz].to_owned(),
            eingefuegt: nachher.len() - schwanz - anfang,
            auswahl,
        }
    }

    /// Der Stand, der aus `stand` entsteht, wenn dieser Punkt darauf wirkt.
    ///
    /// **Der Guertel ist der Schnitt auf eine Zeichengrenze**, und er steht hier
    /// aus demselben Grund wie der in [`Editorbereich::auswahl_setzen`]: die
    /// beiden Versaetze sind gegen genau den Stand gebildet, der hier
    /// hereinkommt, und passen deshalb. Ein Versatz, der es doch nicht taete,
    /// waere in Rust keine falsche Anzeige, sondern eine Panik mitten in der
    /// Ereignisbehandlung. Dass er passt, haelt die Zusicherung fest; dass er
    /// notfalls nicht abstuerzt, der Schnitt.
    #[must_use]
    fn angewandt_auf(&self, stand: &str) -> String {
        let anfang = bis_zur_zeichengrenze(stand, self.anfang);
        let bis = bis_zur_zeichengrenze(stand, self.anfang + self.eingefuegt);
        debug_assert!(
            anfang == self.anfang && bis == self.anfang + self.eingefuegt,
            "der Umkehrpunkt gehoert zu einem anderen Stand als dem, auf den er wirkt"
        );
        let mut neu = String::with_capacity(stand.len() - (bis - anfang) + self.entfernt.len());
        neu.push_str(&stand[..anfang]);
        neu.push_str(&self.entfernt);
        neu.push_str(&stand[bis..]);
        neu
    }

    /// Wie viele Bytes dieser Punkt im Stapel haelt.
    ///
    /// Die drei `usize` und der `NSRange` daneben sind eine feste Groesse und
    /// haengen nicht an der Datei; gezaehlt wird deshalb, was am Halde haengt.
    ///
    /// **Zwei Leser und dieselbe Zahl.** [`Stapellast`] fuehrt die Summe
    /// gegen [`STAPELBUDGET`], und die Messung aus
    /// `issues/260810-1241_*_der-rueckgaengigstapel-haelt-je-eigener-handlung-eine-ganze-abschrift-und-ist-unbegrenzt.md`
    /// liest sie einzeln. Eine zweite Rechnung neben dieser gaebe es nicht
    /// umsonst: die Zahl, die der Zaehler fuehrt, waere dann eine andere als die,
    /// die die Probe nachrechnet.
    #[must_use]
    fn getragene_bytes(&self) -> usize {
        self.entfernt.len()
    }
}

/// Wie viele Bytes die angemeldeten Rueckgaengig-Handlungen zusammen halten
/// duerfen.
///
/// # Die Zahl ist geliehen und nicht erfunden
///
/// Es ist `krk_core::text::datei::EDITORGRENZE`, also die Dateigrenze des Editors
/// aus C2. Die Begruendung ist ein Verhaeltnis und keine Vorliebe: der Editor
/// nimmt eine Datei bis zu dieser Groesse an und haelt sie danach zweimal, im
/// Modell und in der Textflaeche. Ein Verlauf, der mehr haelt als die groesste
/// Datei, die der Editor ueberhaupt oeffnet, kostet mehr als der Gegenstand, um
/// den es geht. Eine Zahl daneben — 8 MB, 64 MB — waere eine zweite Meinung
/// darueber, was dieser Editor an Text an sich heranlaesst, und die erste steht in
/// `datei`.
///
/// **Was daraus folgt, in Zahlen.** Wie viele Sammelersetzen ueber den **ganzen**
/// Text nebeneinander im Stapel stehen, ist das Budget geteilt durch die
/// Dateigroesse:
///
/// ```text
///   Datei    nebeneinander im Stapel   im Stapel
///   16 MB    eines, dann geraeumt      ≤ 16 MB + eines   gemessen
///    1 MB    16                        ≤ 16 MB + eines   dieselbe Teilung
///  256 kB    64                        ≤ 16 MB + eines   dieselbe Teilung
/// ```
///
/// Gemessen ist die erste Zeile, an der Editorgrenze und mit den Staenden, die
/// `ctrl+cmd+r` herstellt:
/// `der_stapel_haelt_hoechstens_das_budget_und_die_letzte_handlung`.
/// Die beiden darunter sind dieselbe Teilung und keine zweite Messung.
///
/// Die obere Schranke ist damit `STAPELBUDGET` **plus eine Handlung** und nicht
/// `STAPELBUDGET`: die Handlung, die das Budget sprengt, wird nicht abgewiesen,
/// sondern raeumt vor sich auf. Ein Ersetzen, das nicht ruecknehmbar waere, wuerde
/// C5 widersprechen; ein Verlauf, der davor faellt, widerspricht ihm nicht.
///
/// **Das Tippen bleibt unbegrenzt.** Der Zaehler zaehlt allein, was
/// [`Editorbereich::umkehrung_anmelden`] anmeldet, und das sind die vier Anlaesse
/// aus [`Verlauf`] — nicht die Handlungen, die die `NSTextView` fuer jeden
/// Anschlag selbst anmeldet. Deren Tiefe beschraenkt kein Abnahmekriterium, und
/// dieses Budget beschraenkt sie auch nicht.
const STAPELBUDGET: usize = datei::EDITORGRENZE as usize;

/// Beide Mac-Architekturen sind 64-bittig, und die Umrechnung oben ist deshalb
/// verlustfrei. Die Zusicherung faengt den Tag, an dem eine dritte dazukommt,
/// beim Bauen und nicht im Betrieb — dieselbe Form wie
/// `assert!(EDITORGRENZE > 1024 * 1024)` in `krk_core::text::datei`.
const _: () = assert!(STAPELBUDGET as u64 == datei::EDITORGRENZE);

/// Die Bytes, die eine angemeldete Handlung im Stapel haelt, solange sie darin
/// steht.
///
/// # Warum das Zaehlen an der Handlung haengt und nicht am Anmelden
///
/// Ein `NSUndoManager` sagt nicht, wann er eine Handlung fallen laesst, und er
/// laesst sie auf vier Wegen fallen: sie wird ausgefuehrt, der
/// Wiederherstellungsstapel wird von einer neuen Anmeldung geraeumt, `removeAllActions`
/// raeumt beide, oder das Objekt selbst geht fort. Ein Zaehler, der beim Anmelden
/// hochgeht und den Rest raet, waere an allen vier Wegen falsch — und dabei nicht
/// vorsichtig falsch, sondern in der Richtung, in der er dem Nutzer den Verlauf
/// nimmt, den er noch haette haben koennen.
///
/// **Deshalb zaehlt der Wert selbst.** Diese Huelle wohnt im Block, den
/// [`Editorbereich::umkehrung_anmelden`] anmeldet; hebt der Verwalter den Block
/// auf, faellt sie mit ihm, und `Drop` traegt die Bytes ab. Der Zaehler stimmt
/// damit auf jedem der vier Wege, ohne dass einer von ihnen hier genannt werden
/// muesste.
///
/// # Die Freigabe des Blocks ist seit dem 260907 gemessen
///
/// Dass der Verwalter den Block festhaelt und ihn mit der Handlung wieder
/// freigibt, ist die Regel von Objective-C fuer einen Block, den ein Objekt
/// aufbewahrt. Sie stand hier bis zum 260907 als **ungemessene** Annahme, mit
/// der Begruendung, eine Messung braeuchte einen `NSUndoManager` und damit einen
/// `MainThreadMarker`, ueber den eine offene Nutzerentscheidung stehe. Die
/// Begruendung trug nicht mehr: `verwalter_ohne_fenster` im Pruefmodul liefert
/// diesen Verwalter seit dem 260810, und die Messung hat eine Probe gekostet und
/// kein neues Pruefziel
/// (`issues/260826-1327_*_die-freigabe-des-rueckgaengig-blocks-ist-mit-verwalter-ohne-fenster-messbar-und-die-begruendung-fuer-ungemessen-traegt-nicht-mehr.md`).
/// Gemessen wird sie von
/// `tests::der_verwalter_gibt_den_block_auf_allen_vier_wegen_frei`, einen Weg je
/// Block, und alle vier halten.
///
/// **Der Freigabeverbund ist dabei die Bedingung und nicht ein Nebenumstand.**
/// Ohne einen offenen `autoreleasepool` um die Handlung faellt der Zaehler auf
/// **keinem** der vier Wege: der Verbund haelt den Block bis zu seinem Ende. Der
/// Editor bekommt seinen Verbund von der Ereignisschleife der Anwendung, je
/// Ereignis einen; die Probe muss ihn selbst aufmachen.
///
/// **Die Schranke haengt an der Annahme nicht.** Traefe sie nicht zu, ginge der
/// Zaehler nur hoch und nie herunter; das Budget griffe dann bei **jedem**
/// Umbau, und der Stapel hielte statt „Budget plus eine Handlung" genau eine
/// Handlung. Was eine falsche Annahme kostet, ist also die Tiefe des Verlaufs und
/// nicht die Schranke. Der Preis stuende in derselben Richtung wie der Fall
/// darunter.
///
/// **Genauigkeit im Augenblick leistet die Huelle trotzdem nicht.** Der Block
/// faellt mit dem Freigabeverbund und nicht mit der Handlung, also einen
/// Ereignisumlauf spaeter, und der Zaehler steht bis dahin zu hoch. Die Richtung
/// ist die vorsichtige: geraeumt wird dann eher als noetig, nie spaeter.
/// [`Editorbereich::umkehren`] fragt den Zaehler ohnehin nicht — ein `cmd+z`
/// raeumt keinen Verlauf.
struct Stapellast {
    /// Der Punkt, dessen Bytes gezaehlt sind.
    punkt: Umkehrpunkt,
    /// Der Zaehler des Editorbereichs, geteilt mit allen anderen Handlungen im
    /// Stapel. Er ueberlebt den Editorbereich, weil eine Handlung es kann.
    zaehler: Rc<Cell<usize>>,
}

impl Stapellast {
    /// Traegt die Bytes des Punktes an und uebernimmt ihn.
    fn angemeldet(punkt: Umkehrpunkt, zaehler: &Rc<Cell<usize>>) -> Self {
        zaehler.set(zaehler.get() + punkt.getragene_bytes());
        Self {
            punkt,
            zaehler: Rc::clone(zaehler),
        }
    }
}

impl Drop for Stapellast {
    /// **Der Guertel ist die Saettigung und nicht die Rechnung**, wie an
    /// [`Umkehrpunkt::angewandt_auf`]: abgetragen wird genau, was
    /// [`Self::angemeldet`] an demselben Punkt angetragen hat, und `entfernt`
    /// aendert sich dazwischen nicht. Ein Unterlauf ist damit ausgeschlossen; dass
    /// er es ist, haelt die Zusicherung fest, und dass ein `Drop` notfalls nicht
    /// mitten im Abbau in Panik geraet, die Saettigung.
    fn drop(&mut self) {
        let bytes = self.punkt.getragene_bytes();
        debug_assert!(
            self.zaehler.get() >= bytes,
            "der Zaehler traegt weniger als diese Handlung angemeldet hat"
        );
        self.zaehler.set(self.zaehler.get().saturating_sub(bytes));
    }
}

/// Die Regel des Budgets: passt der Punkt neben `gehalten`, tritt er dazu; passt
/// er nicht, tritt er an die Stelle des ganzen Verlaufs.
///
/// **Sie steht als Funktion und nicht als Methode**, weil sie vom Editorbereich
/// nichts braucht als eine Zahl. Damit ist sie ohne Fenster pruefbar, und
/// [`Editorbereich::verlauf_fuer_umbau`] reicht ihr allein den Zaehler herein —
/// dieselbe Aufteilung wie bei [`kopfzeile`], die entscheidet, was im Kopf steht,
/// ohne den Kopf zu kennen.
///
/// Der Vergleich ist `>` und nicht `>=`: ein Punkt, der das Budget genau
/// ausfuellt, passt hinein.
#[must_use]
fn verlauf_fuer_umbau(punkt: Umkehrpunkt, gehalten: usize) -> Verlauf {
    if gehalten + punkt.getragene_bytes() > STAPELBUDGET {
        Verlauf::TraegtNurDiese(punkt)
    } else {
        Verlauf::Traegt(punkt)
    }
}

/// Der erste Byteversatz, an dem sich zwei Texte unterscheiden, auf eine
/// Zeichengrenze abgerundet.
///
/// **Die Grenze wird in beiden Texten verlangt und nicht nur in einem.** Vor der
/// ersten Abweichung sind die Bytes gleich, also ist dort auch die Grenze
/// dieselbe; **an** ihr kann der eine Text eine Zeichengrenze tragen und der
/// andere ein Folgebyte. Ein Schnitt dort waere eine Panik beim Zerschneiden,
/// und die Abrundung endet spaetestens bei 0, weil dort jeder Text eine Grenze
/// hat.
#[must_use]
fn gemeinsamer_anfang(vorher: &str, nachher: &str) -> usize {
    let mut anfang = gleich_von_vorn(vorher.as_bytes(), nachher.as_bytes());
    while anfang > 0 && !(vorher.is_char_boundary(anfang) && nachher.is_char_boundary(anfang)) {
        anfang -= 1;
    }
    anfang
}

/// Wie viele Bytes am Ende zweier Texte uebereinstimmen, ohne hinter `ab`
/// zurueckzugreifen und auf eine Zeichengrenze abgerundet.
///
/// `ab` ist der gemeinsame Anfang aus [`gemeinsamer_anfang`]; ohne diese Schranke
/// koennten sich Anfang und Schwanz ueberlappen und der herausgeschnittene
/// Bereich haette eine negative Laenge.
#[must_use]
fn gemeinsamer_schwanz(vorher: &str, nachher: &str, ab: usize) -> usize {
    let mut schwanz = gleich_von_hinten(&vorher.as_bytes()[ab..], &nachher.as_bytes()[ab..]);
    while schwanz > 0
        && !(vorher.is_char_boundary(vorher.len() - schwanz)
            && nachher.is_char_boundary(nachher.len() - schwanz))
    {
        schwanz -= 1;
    }
    schwanz
}

/// Wie viele Bytes am Anfang von `links` und `rechts` gleich sind.
///
/// **Blockweise und dann Byte fuer Byte**: ein Vergleich zweier Bloecke ist
/// ein `memcmp`, und an der Editorgrenze von 16 MB kostete der Durchgang
/// Byte fuer Byte gemessene 15 ms je Umbau
/// (`261019-0037-die-zelluebernahme-an-16-mib-ist-ohne-setstring-gemessen-und-die-100-ms-grenze-des-plans-ist-nicht-entschieden.md`).
/// Dasselbe Ergebnis wie der Durchgang, nur schneller.
#[must_use]
fn gleich_von_vorn(links: &[u8], rechts: &[u8]) -> usize {
    const BLOCK: usize = 4096;
    let laenge = links.len().min(rechts.len());
    let mut gleich = 0;
    while gleich + BLOCK <= laenge
        && links[gleich..gleich + BLOCK] == rechts[gleich..gleich + BLOCK]
    {
        gleich += BLOCK;
    }
    gleich
        + links[gleich..laenge]
            .iter()
            .zip(&rechts[gleich..laenge])
            .take_while(|(l, r)| l == r)
            .count()
}

/// Wie viele Bytes am Ende von `links` und `rechts` gleich sind; das
/// Gegenstueck zu [`gleich_von_vorn`].
#[must_use]
fn gleich_von_hinten(links: &[u8], rechts: &[u8]) -> usize {
    const BLOCK: usize = 4096;
    let laenge = links.len().min(rechts.len());
    let ende_l = links.len();
    let ende_r = rechts.len();
    let mut gleich = 0;
    while gleich + BLOCK <= laenge
        && links[ende_l - gleich - BLOCK..ende_l - gleich]
            == rechts[ende_r - gleich - BLOCK..ende_r - gleich]
    {
        gleich += BLOCK;
    }
    gleich
        + links[..ende_l - gleich]
            .iter()
            .rev()
            .zip(rechts[..ende_r - gleich].iter().rev())
            .take_while(|(l, r)| l == r)
            .count()
}

/// Der naechste Byteversatz bei oder vor `versatz`, an dem `text` ein Zeichen
/// beginnt.
///
/// `is_char_boundary(0)` ist an jedem Text wahr, also endet die Schleife.
#[must_use]
fn bis_zur_zeichengrenze(text: &str, versatz: usize) -> usize {
    let mut versatz = versatz.min(text.len());
    while !text.is_char_boundary(versatz) {
        versatz -= 1;
    }
    versatz
}

/// Was aus dem Rueckgaengigverlauf wird, wenn der Text der Flaeche ersetzt wird.
///
/// **`setString:` schreibt an der Rueckgaengigverwaltung vorbei** — gemessen am
/// 260810 auf macOS 15.7.7 (Build 24G720): eine `NSTextView` mit `allowsUndo`
/// meldet nach einem `setString:` keine Handlung an, `canUndo` bleibt `false`.
/// Damit hat jeder Weg, der den Text der Flaeche ersetzt, die Frage zu
/// beantworten, was danach im Stapel steht, und **kann sie nicht offenlassen**:
/// ein stehengebliebener Stapel zeigte auf einen Text, den die Flaeche nicht
/// mehr traegt, und ein `cmd+z` darauf wirkte gegen falsche Stellen
/// (`issues/260809-1727_*_ein-dateiwechsel-laesst-den-rueckgaengigstapel-der-vorigen-datei-stehen.md`).
///
/// **Den Anlass kennt allein der Aufrufer**, und deshalb kommt die Antwort als
/// Wert herein, statt in [`Editorbereich::stand_einsetzen`] geraten zu werden.
/// Das ist die Behebung von
/// `issues/260810-0303_*_ein-ersetzen-und-ein-eingefuegtes-crlf-verlieren-den-rueckgaengigverlauf.md`:
/// bis dahin leerte die eine Schreibstelle den Stapel bei jedem Anlass, weil
/// sie keinen von ihnen unterscheiden konnte.
///
/// ```text
///   Anlass                     Verlauf danach
///   Dateiwechsel, Schliessen ─> Faellt        der Verlauf gehoerte einer
///                                             anderen Datei
///   Ersetzen (S37)           ─> Traegt        der Nutzer nimmt das Ersetzen
///                                             zurueck, und was davor liegt
///                                             bleibt zuruecknehmbar
///   Ersetzen ueber dem       ─> TraegtNurDiese  der Bereich allein ist so gross
///   Stapelbudget                              wie das Budget; was davor liegt
///                                             kann nicht bleiben, siehe
///                                             `STAPELBUDGET`
///   CRLF-Richten             ─> TraegtNurDiese  der Nutzer nimmt das Einfuegen
///                                             zurueck; was davor liegt kann
///                                             nicht bleiben, siehe unten
/// ```
///
/// Die Aufzaehlung ist vollstaendig und hat keinen Auffangzweig, wie die
/// uebrigen dieser Art im Programm: ein fuenfter Anlass haelt den Bau an und
/// erzwingt die Antwort.
///
/// **Vier Anlaesse und drei Antworten, und der Schnitt liegt richtig.** Das
/// Ersetzen steht zweimal darin, weil es zwei verschiedene Fragen beantwortet:
/// dass der Nutzer es zuruecknehmen kann, und was der Verlauf davor kostet. Die
/// erste beantwortet C5, die zweite das Budget, und
/// [`Editorbereich::verlauf_fuer_umbau`] ist die eine Stelle, die zwischen den
/// beiden Antworten waehlt.
///
/// # Warum es drei Antworten sind und nicht zwei
///
/// Bis zum 260810-1044 gab es die dritte nicht, und das CRLF-Richten nahm die
/// erste: ein `cmd+z` unmittelbar nach einem eingefuegten `\r\n` tat nichts
/// (`issues/260810-1044_*_ein-eingefuegtes-crlf-bleibt-nicht-ruecknehmbar-und-der-grund-liegt-am-eingang-der-flaeche.md`).
/// [`Verlauf::Traegt`] konnte es nicht sein, und der Grund steht an
/// [`Editorbereich::flaeche_richten`]: die Handlung, die die Flaeche fuer das
/// Einfuegen selbst angemeldet hat, zeigt auf einen Bereich, der um die Zahl der
/// weggefallenen `\r` zu lang ist. Bliebe sie stehen, loeschte ein zweites
/// `cmd+z` Zeichen hinter dem Eingefuegten mit.
///
/// **Der Stapel laesst kein einzelnes Herausnehmen zu**, und deshalb wird er
/// geleert und die eine gueltige Handlung danach neu angemeldet. Der Preis ist
/// benannt: der Verlauf **vor** dem Einfuegen faellt mit. Er fiel vorher auch,
/// nur ohne Gegenwert; was hinzukommt, ist das Einfuegen selbst.
enum Verlauf {
    /// Der Verlauf faellt: er zeigte auf einen Text, den die Flaeche nach dem
    /// Schreiben nicht mehr traegt.
    Faellt,
    /// Der Verlauf traegt den Umbau als eine Handlung, und der genannte
    /// Umkehrpunkt ist der Stand, den sie wiederherstellt.
    Traegt(Umkehrpunkt),
    /// Der Verlauf faellt, und die genannte Handlung ist danach die einzige, die
    /// darin steht.
    TraegtNurDiese(Umkehrpunkt),
}

/// Was [`Editorbereich::stand_einsetzen`] an der Textflaeche ersetzt: den
/// ganzen Text oder allein den Bereich, in dem sich der Stand geaendert hat.
///
/// **Der Bereich ist der Weg der Umbauten und ihres Rueckgaengig**
/// ([`Editorbereich::umbau_anwenden`], [`Editorbereich::umkehren`]): vor ihnen
/// traegt die Flaeche Zeichen fuer Zeichen den Stand des Modells, und der
/// [`Umkehrpunkt`] kennt die eine Stelle, an der der neue Stand abweicht. Bis
/// zum 261019 schrieb jede Zellaenderung einer CSV den ganzen Stand ueber
/// `setString:` in die verborgene Flaeche, an der Editorgrenze also 16 MB je
/// Zelle
/// (`261019-0037-die-zelluebernahme-an-16-mib-ist-ohne-setstring-gemessen-und-die-100-ms-grenze-des-plans-ist-nicht-entschieden.md`).
/// Jeder andere Anlass schreibt weiter den ganzen Stand.
enum Einsatz {
    /// Der ganze Stand ueber `setString:`.
    Ganz,
    /// Allein `bereich` der Flaeche (in AppKits Koordinate, gegen den Text vor
    /// dem Umbau) wird durch `ersatz` ersetzt.
    Bereich {
        /// Der Bereich in UTF-16-Einheiten.
        bereich: NSRange,
        /// Die Zeichen, die dort danach stehen.
        ersatz: String,
    },
}

impl Einsatz {
    /// Der Bereich, den der Umbau zu `nachher` an einer Flaeche aendert, die
    /// den Stand davor traegt; `punkt` ist der Umkehrpunkt, der `nachher`
    /// wieder zum Stand davor macht.
    ///
    /// Rein und ohne Fenster pruefbar; gezaehlt wird ueber
    /// [`koordinaten::einheiten`], ein Durchgang ueber die Bytes bis zur Stelle.
    #[must_use]
    fn aus_umkehrpunkt(punkt: &Umkehrpunkt, nachher: &str) -> Self {
        let anfang = bis_zur_zeichengrenze(nachher, punkt.anfang);
        let ende = bis_zur_zeichengrenze(nachher, punkt.anfang + punkt.eingefuegt);
        Self::Bereich {
            bereich: NSRange::new(
                koordinaten::einheiten(&nachher[..anfang]),
                koordinaten::einheiten(&punkt.entfernt),
            ),
            ersatz: nachher[anfang..ende].to_owned(),
        }
    }
}

/// Ob `bereich` in einen Text von `laenge` UTF-16-Einheiten passt: die eine
/// Pruefung vor dem Teilersatz in [`Editorbereich::stand_einsetzen`].
///
/// Sie haelt allein die Grenzen, damit AppKit keine Ausnahme wirft, und sagt
/// nichts darueber, ob der Text der erwartete ist; das steht dort.
fn bereich_passt(bereich: NSRange, laenge: usize) -> bool {
    bereich
        .location
        .checked_add(bereich.length)
        .is_some_and(|ende| ende <= laenge)
}

/// Die Groesse, mit der die Flaeche entsteht, bevor die Aufteilung sie auslegt.
///
/// Die Breite ist die Anfangsbreite des Bereichs aus
/// [`crate::fenstermodell::Bereich::anfangsbreite`]; sie gilt nur bis zum
/// ersten Auslegen und ist danach ohne Bedeutung.
const AUFBAUGROESSE: NSSize = NSSize::new(460.0, 400.0);

/// Der Takt, in dem der Hauptfaden die Meldung des Arbeitsfadens abholt.
///
/// Dieselbe Zahl wie der Einzugstakt der Vorschau und des Dateifensters, aus
/// demselben Grund: haeufiger zu fragen braechte nichts, weil nicht oefter
/// gezeichnet wird.
const LADETAKT: NSTimeInterval = 1.0 / 60.0;

/// Wie lange nach der letzten Aenderung die Quicknote gesichert wird
/// (Entscheidung 4a des Plans der Sicherung).
const QUICKNOTE_RUHE: Duration = Duration::from_secs(1);

/// Wie lange das Beenden hoechstens auf die letzte Sicherung der Quicknote
/// wartet (Entscheidung 4c desselben Plans); ein haengender Notizordner haelt
/// das Beenden nicht laenger auf.
const QUICKNOTE_ABSCHLUSS: Duration = Duration::from_secs(2);

/// Warum `quicknote.txt` sich nicht lesen liess, als Schluessel der
/// Sprachtabelle; vollstaendig und ohne Auffangzweig (Entscheidung 7 des Plans
/// der Sicherung).
///
/// `Platzhalter` und `Abgebrochen` erreicht das Lesen unter
/// `Platzhalterregel::Laden` und ohne Abbruchfrage nicht; sie stehen beim
/// Lesefehler, damit ein spaeter erreichbarer Grund einen Satz hat.
fn grund_der_unlesbarkeit(grund: Unlesbar) -> Text {
    match grund {
        Unlesbar::Hindernis(Lesehindernis::ZuGross) => Text::QuicknoteGrundZuGross,
        Unlesbar::Hindernis(Lesehindernis::KeineDatei) => Text::EditorKeineGewoehnlicheDatei,
        Unlesbar::Hindernis(Lesehindernis::Deskriptormangel) => {
            Text::EditorGeheimnisseKeinDateizugriff
        }
        Unlesbar::Hindernis(
            Lesehindernis::Fehler | Lesehindernis::Platzhalter | Lesehindernis::Abgebrochen,
        ) => Text::QuicknoteGrundLesefehler,
        Unlesbar::KeinText => Text::QuicknoteGrundKeinText,
    }
}

/// Was Singlestrip oder Format aus `vorher` machen; `None`, wenn die Umformung
/// nichts aendert (Entscheidung 12 des Plans der Sicherung). Rein und ohne
/// AppKit, damit die Regel „unveraendert heisst keine Handlung" ohne Flaeche
/// pruefbar ist.
fn umgeformt(art: Umformung, vorher: &str) -> Option<String> {
    let nachher = match art {
        Umformung::Singlestrip => glaetten::befehl(vorher),
        Umformung::Format => glaetten::fliesstext(vorher),
    };
    (nachher != vorher).then_some(nachher)
}

/// Was Singlestrip oder Format aus dem Stand einer Protokolldatei machen: der
/// ganze neue Stand und der Bereich des Ergebnisses darin.
#[derive(Debug, PartialEq, Eq)]
struct Protokollumbau {
    /// Der ganze neue Stand der Datei.
    text: String,
    /// Wo das Ergebnis der Umformung im neuen Stand beginnt, als Byteversatz.
    anfang: usize,
    /// Wo es endet, als Byteversatz.
    ende: usize,
}

/// Singlestrip oder Format am Stand einer Protokolldatei (E6 des Plans
/// `261111-2248-plan-protokolldatei-traegt-kopieren-singlestrip-format.md`):
/// an der Auswahl der Textflaeche, bei leerer Auswahl am ganzen Stand, ueber
/// dasselbe [`umgeformt`] wie in der Quicknote. `None`, wenn die Umformung
/// nichts aendert.
///
/// # Zeilenenden
///
/// Der Stand einer CSV oder TSV traegt die Zeilenenden ihrer Datei selbst
/// (`Zeilenenden::WieGelesen` in `krk_core::text::datei`), und die Umformung
/// steht auch vor ihrer Rohansicht. `glaetten` liest jedes `\r\n` und jedes
/// einzelne `\r` als `\n` und antwortet allein mit `\n`; verglichen und
/// geschrieben wird hier deshalb in drei ueberschneidungsfreien Schritten, die
/// jeden Ausschnitt abdecken:
///
/// 1. **Der Schnitt trennt kein `\r\n`.** Faellt ein Ende des Ausschnitts
///    zwischen `\r` und `\n`, rueckt es so, dass das Paar ganz ausserhalb
///    steht: der Anfang hinter das `\n`, das Ende vor das `\r`.
/// 2. **Verglichen wird ohne Ruecksicht auf die Form der Zeilenenden.**
///    Unterscheidet sich das Ergebnis vom Ausschnitt allein darin, dass
///    `\r\n` und `\r` als `\n` stehen, ist nichts zu aendern, und die
///    Antwort ist `None`: der Ausschnitt bleibt Byte fuer Byte, auch mit
///    gemischten Zeilenenden und einem einzelnen `\r`.
/// 3. **Aendert sich mehr, bekommt das Ergebnis eine einzige Form**, die von
///    [`krk_core::text::zeilenende::des_textes`]: `\r\n`, wenn das erste `\n` des
///    Ausschnitts hinter einem `\r` steht, in jedem anderen Fall `\n`.
///    Gemischte Zeilenenden im Ausschnitt kommen dann einheitlich zurueck,
///    und ein einzelnes `\r` darin als Zeilenende dieser Form; welche Zeile
///    des Ergebnisses zu welcher des Ausschnitts gehoert, sagt `glaetten`
///    nicht, weil es Zeilen verbindet.
///
/// Ein Stand in gehaltener Form traegt kein `\r`, und die drei Schritte
/// aendern an ihm nichts; die Quicknote geht nicht hier durch.
///
/// **`auswahl` zaehlt UTF-16-Einheiten, der Stand Bytes**, und der Schnitt
/// geht deshalb ueber [`koordinaten::in_bytes`]: beide Enden liegen danach auf
/// einer Zeichengrenze, auch hinter einem Zeichen ausserhalb der BMP, und ein
/// Bereich hinter dem Textende endet am Textende, sodass eine Flaeche, die in
/// einem Augenblick nicht den Stand des Modells traegt, den Text nicht
/// verdirbt. Rein und ohne Flaeche, damit genau diese Rechnung pruefbar ist.
fn protokoll_umgeformt(art: Umformung, stand: &str, auswahl: NSRange) -> Option<Protokollumbau> {
    let (anfang, ende) = if auswahl.length == 0 {
        (0, stand.len())
    } else {
        (
            koordinaten::in_bytes(stand, auswahl.location),
            koordinaten::in_bytes(stand, auswahl.location.saturating_add(auswahl.length)),
        )
    };
    let (anfang, ende) = ohne_geteiltes_zeilenende(stand, anfang, ende);
    let ausschnitt = &stand[anfang..ende];
    let nachher = if ausschnitt.contains('\r') {
        let gelesen = ausschnitt.replace("\r\n", "\n").replace('\r', "\n");
        let nachher = umgeformt(art, &gelesen)?;
        match krk_core::text::zeilenende::des_textes(ausschnitt) {
            "\n" => nachher,
            form => nachher.replace('\n', form),
        }
    } else {
        umgeformt(art, ausschnitt)?
    };
    let mut text = String::with_capacity(stand.len() - (ende - anfang) + nachher.len());
    text.push_str(&stand[..anfang]);
    text.push_str(&nachher);
    text.push_str(&stand[ende..]);
    Some(Protokollumbau {
        text,
        anfang,
        ende: anfang + nachher.len(),
    })
}

/// Schritt 1 der Zeilenenden in [`protokoll_umgeformt`]: die Enden eines
/// Ausschnitts so, dass keines zwischen `\r` und `\n` faellt. Der Anfang
/// rueckt hinter das `\n`, das Ende vor das `\r`; das Paar steht danach
/// ganz ausserhalb des Ausschnitts und bleibt, wie es ist.
fn ohne_geteiltes_zeilenende(stand: &str, anfang: usize, ende: usize) -> (usize, usize) {
    let bytes = stand.as_bytes();
    let geteilt = |stelle: usize| {
        stelle > 0 && bytes.get(stelle - 1) == Some(&b'\r') && bytes.get(stelle) == Some(&b'\n')
    };
    let anfang = if anfang < ende && geteilt(anfang) {
        anfang + 1
    } else {
        anfang
    };
    let ende = if anfang < ende && geteilt(ende) {
        ende - 1
    } else {
        ende
    };
    (anfang, ende)
}

/// Die Sicherung der Quicknote samt dem Ort, den ihre Meldungen nennen.
///
/// **Beide gelten ab dem ersten F10 fuer den ganzen Prozess** (Entscheidung 8
/// des Plans der Sicherung): „Ort waehlen…" wechselt den Notizordner fuer F2
/// sofort, die Quicknote sichert bis zum naechsten Start weiter am alten Ort.
struct Quicknoteablage {
    sicherung: Sicherung,
    /// Der Notizordner, wie die Statuszeile ihn nennt; `None` ohne Heimordner.
    ort: Option<String>,
}

/// Das Zeichen, das einen ungesicherten Stand am Kopf anzeigt (C4).
///
/// **Vor dem Namen und nicht dahinter.** Der Kopf ist so breit wie der
/// Editorbereich, und der laesst sich bis auf 320 Punkte schmal ziehen; ein
/// langer Dateiname wird dann rechts gekuerzt, und ein Zeichen am Ende ginge
/// mit. Vorn steht es an einer festen Stelle und bleibt in jeder Breite
/// sichtbar.
const ABWEICHUNGSZEICHEN: &str = "•";

/// Was der Kopf bei offener Quicknote nennt: derselbe Eintrag wie der
/// Fenstertitel, weil es dasselbe Wort ist.
fn quicknotekopf() -> &'static str {
    text(Text::FenstertitelQuicknote)
}

/// Was der Text einer Zelle am Stand aendert; die Rechnung des Kerns.
///
/// **Rein und ohne Fenster pruefbar.** In der Aufgabentabelle ist es der Text
/// der Aufgabe. In der Geheimnistabelle ist es das
/// Feld der Spalte, und der Eintrag geht in die Grundform. Die Zelle nennt eine Stelle im Stand
/// und keine Zeile des Schirms. `Ok(None)`: kein
/// Umbau, weil nichts geaendert ist, es den Eintrag nicht gibt oder der Editor
/// keine Tabelle zeigt.
fn zellenrechnung(
    form: Editorform,
    stand: &str,
    zelle: Zelle,
    text: &str,
) -> Result<Option<Neustand>, eintraege::Abweisung> {
    match form {
        Editorform::Text | Editorform::Quicknote => Ok(None),
        // Die Tabelle einer CSV rechnet ueber `trenntext_zellenrechnung`, das
        // den Index der Datei braucht und das `Editorbereich::zelle_rechnen`
        // statt dieser Funktion waehlt; hier kommt sie allein ohne Index an.
        Editorform::Trenntext => Ok(None),
        Editorform::Aufgaben => aufgaben::text_aendern(stand, zelle.stelle, text),
        // Die Geheimnisse rechnen je Spalte ueber `geheimnisse::aendern`,
        // das den beruehrten Eintrag in die Grundform bringt und jeden
        // anderen Byte fuer Byte laesst (Entscheidungen 1, 2 und 18 des Plans
        // der sechs Felder).
        Editorform::Geheimnisse => match eintragsansicht::feld_der_spalte(zelle.spalte) {
            Some(feld) => geheimnisse::aendern(stand, zelle.stelle, feld, text),
            None => Ok(None),
        },
    }
}

/// Nach welcher Form sich `esc` in einer Zelle dieser Form und dieser Spalte
/// richtet.
///
/// **Rein und ohne Fenster pruefbar.** Jede Form richtet sich nach sich
/// selbst, bis auf zwei: eine einzeilige Zelle richtet sich nach der
/// Aufgabenzelle, die verwirft, und eine Zelle mit Absaetzen bleibt bei
/// [`Editorform::Geheimnisse`] und uebernimmt, weil ein Verwerfen ohne
/// Meldung mehrere Absaetze verloere.
///
/// **Die Geheimnistabelle unterscheidet nach Spalte** (Entscheidung 18
/// des Plans der sechs Felder): Name, Protokoll, Adresse, Konto und Passwort
/// sind einzeilig und verwerfen, die Notizen tragen
/// Absaetze und uebernehmen. Ohne laufende Zelle gilt die
/// Notizenzelle; `zelle_uebernehmen` findet dann keine und tut nichts.
#[must_use]
fn esc_regel(form: Editorform, spalte: Option<usize>) -> Editorform {
    match form {
        Editorform::Geheimnisse
            if spalte.is_some()
                && spalte != eintragsansicht::mehrzeilige_spalte(Eintragsart::Geheimnisse) =>
        {
            Editorform::Aufgaben
        }
        // Eine Zelle einer CSV ist einzeilig und verwirft wie die
        // Aufgabenzelle (E16 des Plans der CSV-Tabelle).
        Editorform::Trenntext => Editorform::Aufgaben,
        Editorform::Text
        | Editorform::Aufgaben
        | Editorform::Geheimnisse
        | Editorform::Quicknote => form,
    }
}

/// Welche der drei Flaechen des Editors zu sehen ist.
///
/// **Drei Flaechen, eine Ansicht.** Alle liegen deckungsgleich unter dem
/// Kopf; die Textflaeche zeigt jede Datei in der Rohansicht und fast jede in
/// der Formatansicht, die [`Eintragsansicht`] zeigt `tasks.txt` und
/// `secrets.txt` im erkannten `~/krkhome/` in der Formatansicht, und die
/// [`Quicknote`] zeigt ihren Puffer, solange sie offen ist. Welche es ist,
/// folgt aus der [`Editorform`] ueber [`flaeche_der_form`], und gewechselt wird
/// allein in [`Editorbereich::flaeche_waehlen`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Flaeche {
    /// Die `NSTextView` in ihrer Rolle.
    Textflaeche,
    /// Die Tabelle der Eintragsansicht in ihrer Rolle.
    Tabelle,
    /// Die Textflaeche der Quicknote in ihrer Rolle.
    Quicknote,
}

/// Ein Schritt des Flaechentauschs, in der Reihenfolge, in der er geschieht.
///
/// **Die Reihenfolge ist die ganze Aussage**, und sie steht deshalb als Wert
/// und nicht als drei Zeilen in einer Funktion: [`tauschschritte`] legt sie
/// fest und ist ohne Fenster pruefbar, [`Editorbereich::flaeche_waehlen`]
/// fuehrt sie aus und fuegt nichts hinzu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tauschschritt {
    /// Die Flaeche wird sichtbar.
    Einblenden(Flaeche),
    /// Der Ersthelfer geht auf die Flaeche ueber.
    Ersthelfer(Flaeche),
    /// Die Flaeche wird ausgeblendet.
    Ausblenden(Flaeche),
}

/// Die Form, die der Editor bei dieser Ansicht und diesem Dateityp zeigt.
///
/// **Die eine Stelle, an der das entschieden wird**, und vollstaendig ohne
/// Auffangzweig: ein neuer Dateityp und eine neue Sonderdatei halten hier den
/// Bau an. `notes.txt` ist seit dem 261111 keine Sonderdatei mehr und kommt
/// hier als [`Dateityp::Sonstiges`] an, also in beiden Ansichten als Text.
///
/// **`secrets.txt` hat seit Schritt 5.4b ihre eigene Form**,
/// [`Editorform::Geheimnisse`], ein eigener Wert, weil der Befehl „PIN
/// ändern" aus Schritt 5.5 allein in ihr wirkt. Seit dem 261016 zeigt sie die
/// Geheimnistabelle mit sechs Spalten ([`eintragsart_der_form`]).
#[must_use]
fn editorform(ansicht: Ansicht, typ: Dateityp) -> Editorform {
    match (ansicht, typ) {
        (
            Ansicht::Roh,
            Dateityp::Markdown
            | Dateityp::Sonstiges
            | Dateityp::Eintraege(Sonderdatei::Aufgaben | Sonderdatei::Geheimnisse),
        )
        | (Ansicht::Format, Dateityp::Markdown | Dateityp::Sonstiges) => Editorform::Text,
        (Ansicht::Format, Dateityp::Eintraege(Sonderdatei::Aufgaben)) => Editorform::Aufgaben,
        (Ansicht::Format, Dateityp::Eintraege(Sonderdatei::Geheimnisse)) => Editorform::Geheimnisse,
    }
}

/// Was [`Editorbereich::datei_oeffnen`] mit einem Pfad tut (Schritt 5.4b der
/// krkhome-Arbeit).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Oeffnungsweg {
    /// Der gewoehnliche Ladeauftrag ohne PIN.
    Laden,
    /// `secrets.txt` auf einen Befehl hin: erst das PIN-Blatt, kein
    /// Ladeauftrag.
    PinErfragen,
    /// `secrets.txt` aus der Sitzung: nichts, kein Ladeauftrag und kein
    /// Blatt.
    Unterlassen,
}

/// Der Weg eines Oeffnens, aus Herkunft, Sonderdatei und der Frage, ob der
/// Editor die Datei schon haelt.
///
/// **Rein und ohne Fenster pruefbar**, weil sich ein ganzer Editorbereich in
/// keiner Probe bauen laesst (siehe die Proben zum Umbauweg). Vollstaendig
/// ueber die Sonderdatei und ohne Auffangzweig: eine weitere Sonderdatei haelt
/// hier den Bau an und bekommt ihren Weg bewusst.
///
/// **Die schon gehaltene `secrets.txt` laedt ohne PIN**, und das heisst: sie
/// nimmt im Modell die Abkuerzung `SchonOffen`. Die PIN gilt, solange die
/// Datei offen ist (C7), und ein zweites F4 fragt deshalb nicht noch einmal.
#[must_use]
fn oeffnungsweg(
    herkunft: Oeffnungsherkunft,
    sonderdatei: Option<Sonderdatei>,
    haelt_bereits: bool,
) -> Oeffnungsweg {
    match sonderdatei {
        None | Some(Sonderdatei::Aufgaben) => Oeffnungsweg::Laden,
        Some(Sonderdatei::Geheimnisse) if haelt_bereits => Oeffnungsweg::Laden,
        Some(Sonderdatei::Geheimnisse) => {
            if herkunft.ist_aus_sitzung() {
                Oeffnungsweg::Unterlassen
            } else {
                Oeffnungsweg::PinErfragen
            }
        }
    }
}

/// Woran die Antwort auf die Groesse von `secrets.txt` ihre Frage wiedererkennt:
/// beim Fragen festgehalten und bei der Antwort gegen den Stand von dann
/// gehalten.
///
/// **Sie gilt, solange der Editor beim Stand der Frage ist:** seitdem wurde nichts
/// geoeffnet oder neu geladen, und er haelt dieselbe Datei in derselben
/// Betriebsart. Sonst waere die Datei inzwischen gewechselt, und das Blatt oder
/// der Ladeauftrag zoege den Editor von ihr weg.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Oeffnungsstand {
    /// Die Nummer des juengsten Oeffnens.
    nummer: u64,
    /// Die gehaltene Datei.
    gehalten: Option<PathBuf>,
    /// Ob die Quicknote offen ist.
    quicknote: bool,
}

/// Sagt, ob die Antwort auf die Groesse noch gilt ([`Oeffnungsstand`]). Rein und
/// ohne Systemaufruf.
fn geheimnisgroesse_gilt(gefragt: &Oeffnungsstand, jetzt: &Oeffnungsstand) -> bool {
    gefragt == jetzt
}

/// Die zwei Rahmen unter dem Kopf, wenn der Editor Text zeigt: zuerst der der
/// Rolle um die Textflaeche, dann der der Schaltflaechenreihe des Protokolls
/// (Schritt 6 des Plans
/// `261111-2248-plan-protokolldatei-traegt-kopieren-singlestrip-format.md`).
///
/// `flaeche` ist der Rahmen unter dem Kopf, in dem die drei Flaechen
/// deckungsgleich liegen. **Mit Reihe** gibt die Textrolle oben
/// [`KNOPFZEILE`] an Hoehe ab, und die Reihe liegt genau darueber, unter dem
/// Kopf; **ohne Reihe** fuellt die Textrolle die Flaeche. Der Rahmen der Reihe
/// ist in beiden Faellen derselbe Streifen am oberen Rand: ausgeblendet liegt
/// sie dort, wo sie beim naechsten Einblenden stehen soll.
///
/// Rein und ohne AppKit-Aufruf; die Ansicht ist nicht gespiegelt, `y` waechst
/// also nach oben. Eine Flaeche, die niedriger ist als die Reihe, laesst der
/// Textrolle die Hoehe null und keine negative.
#[must_use]
fn protokollrahmen(flaeche: NSRect, mit_reihe: bool) -> (NSRect, NSRect) {
    let texthoehe = (flaeche.size.height - KNOPFZEILE).max(0.0);
    let reihe = NSRect::new(
        NSPoint::new(flaeche.origin.x, flaeche.origin.y + texthoehe),
        NSSize::new(flaeche.size.width, KNOPFZEILE),
    );
    let textrolle = if mit_reihe {
        NSRect::new(flaeche.origin, NSSize::new(flaeche.size.width, texthoehe))
    } else {
        flaeche
    };
    (textrolle, reihe)
}

/// Die Flaeche, die eine Form zeigt.
#[must_use]
fn flaeche_der_form(form: Editorform) -> Flaeche {
    match form {
        Editorform::Text => Flaeche::Textflaeche,
        Editorform::Aufgaben | Editorform::Geheimnisse | Editorform::Trenntext => Flaeche::Tabelle,
        Editorform::Quicknote => Flaeche::Quicknote,
    }
}

/// Die Art der Eintragstabelle, die eine Form zeigt; `None` fuer die
/// Textflaeche. Die Geheimnisse haben seit dem 261016 ihre eigene Art mit
/// sechs Spalten (Plan der sechs Felder, Schritt 4).
#[must_use]
fn eintragsart_der_form(form: Editorform) -> Option<Eintragsart> {
    match form {
        Editorform::Text | Editorform::Quicknote => None,
        Editorform::Aufgaben => Some(Eintragsart::Aufgaben),
        Editorform::Geheimnisse => Some(Eintragsart::Geheimnisse),
        Editorform::Trenntext => Some(Eintragsart::Trenntext),
    }
}

/// Die Art der Eintraege, die dieser Dateityp fuehrt; `None` fuer jede Datei,
/// die keine Eintragsdatei ist.
///
/// Gefragt von der Rohansicht, die keine Tabellenform hat und ihre Art deshalb
/// nicht ueber [`eintragsart_der_form`] bekommt. Vollstaendig ueber Dateityp
/// und Sonderdatei und ohne Auffangzweig. Dass beide Zuordnungen dieselbe Art
/// nennen, haelt die Probe
/// `rohansicht_und_tabelle_nennen_dieselbe_eintragsart`.
fn eintragsart_des_typs(typ: Dateityp) -> Option<Eintragsart> {
    match typ {
        Dateityp::Markdown | Dateityp::Sonstiges => None,
        Dateityp::Eintraege(Sonderdatei::Aufgaben) => Some(Eintragsart::Aufgaben),
        Dateityp::Eintraege(Sonderdatei::Geheimnisse) => Some(Eintragsart::Geheimnisse),
    }
}

/// Die Art der Eintraege, die diese Datei fuehrt: die ihres Typs, oder fuer
/// eine CSV- oder TSV-Datei [`Eintragsart::Trenntext`] (E13 des Plans der
/// CSV-Tabelle); `None` fuer jede andere Datei.
///
/// **Neben [`eintragsart_des_typs`] und nicht darin**, weil die Art Trenntext
/// kein Wert von [`Dateityp`] ist (Feld `trenntext` des
/// [`crate::editormodell::Editormodell`]). Gefragt von der Rohansicht und von
/// `Lage::eintragsdatei`, damit „Eintrag hinzufügen“ in der Rohansicht einer
/// CSV eine leere Zeile anhaengt.
fn eintragsart_der_datei(typ: Dateityp, trenntext: Option<trenntext::Art>) -> Option<Eintragsart> {
    match trenntext {
        Some(_) => Some(Eintragsart::Trenntext),
        None => eintragsart_des_typs(typ),
    }
}

/// Die Form, die der Editor bei dieser Ansicht, diesem Dateityp und dieser
/// Art Trenntext zeigt: eine CSV- oder TSV-Datei zeigt in der Formatansicht
/// ihre Tabelle (Schritt 3 des Plans der CSV-Tabelle), jede andere Datei die
/// Form aus [`editorform`].
///
/// **Rein, wie [`editorform`]**, und die eine Stelle, an der die Art
/// Trenntext zur Form wird; [`Editorbereich::form`] fragt hier.
///
/// **`verweigert` sagt, dass sich diese Datei nicht als Tabelle zeigen
/// laesst** (Feld gleichen Namens an [`Trenntextlage`]): dann steht sie in
/// der Formatansicht als Text, und die Ansicht selbst bleibt die Wahl des
/// Nutzers fuer jede folgende Datei.
#[must_use]
fn editorform_der_datei(
    ansicht: Ansicht,
    typ: Dateityp,
    trenntext: Option<trenntext::Art>,
    verweigert: bool,
) -> Editorform {
    match (ansicht, trenntext) {
        (Ansicht::Format, Some(_)) if verweigert => editorform(Ansicht::Roh, typ),
        (Ansicht::Format, Some(_)) => Editorform::Trenntext,
        (Ansicht::Format | Ansicht::Roh, None) | (Ansicht::Roh, Some(_)) => {
            editorform(ansicht, typ)
        }
    }
}

/// Die Ansicht, in der die Textflaeche dargestellt wird: die gewaehlte, oder
/// die Rohansicht fuer eine CSV, die sich nicht als Tabelle zeigen laesst.
#[must_use]
fn dargestellte_ansicht(ansicht: Ansicht, verweigert: bool) -> Ansicht {
    if verweigert { Ansicht::Roh } else { ansicht }
}

/// Wo die Schreibmarke steht, nachdem die Rohansicht einen leeren Eintrag
/// angehaengt hat: am Ende der Kopfzeile des letzten Eintrags, vor ihrem
/// Umbruch, als Stelle in Bytes.
///
/// Die Kopfzeile ist, was die Tabelle nach dem Anlegen als erste Zelle
/// oeffnet: der Aufgabentext hinter dem Kaestchen, der Name eines Geheimnisses.
/// Wo sie liegt, sagt der Leser des Kerns und keine
/// zweite Fassung der Grammatik hier; der letzte Block reicht bis ans
/// Dateiende, also beginnt er dort, wo seine Zeilen vom Ende her anfangen.
/// Ohne einen Eintrag steht die Marke am Dateiende.
fn schreibstelle_im_letzten_eintrag(art: Eintragsart, stand: &str) -> usize {
    let stelle = |bloecke: &[Block<'_>]| {
        bloecke.last().map_or(stand.len(), |block| {
            let laenge: usize = block.zeilen().iter().map(|zeile| zeile.len()).sum();
            stand.len() - laenge + block.kopf().trim_end_matches('\n').len()
        })
    };
    match art {
        Eintragsart::Aufgaben => stelle(Aufgaben::lesen(stand).bloecke()),
        Eintragsart::Geheimnisse => stelle(Notizen::lesen(stand).bloecke()),
        // Eine Zeile einer CSV hat keine Kopfzeile: die Marke steht am Anfang
        // der angehaengten Zeile, die mit dem Zeilenende des Standes endet
        // (E7, E13 des Plans der CSV-Tabelle).
        Eintragsart::Trenntext => stand
            .strip_suffix('\n')
            .unwrap_or(stand)
            .rfind('\n')
            .map_or(0, |umbruch| umbruch + 1),
    }
}

/// Die Schritte, die von der gezeigten zur gewuenschten Flaeche fuehren.
///
/// **Gleiche Flaechen, keine Schritte.** Damit ruft ein Ansichtswechsel oder
/// ein Dateiwechsel, der die Flaeche nicht aendert, weder `setHidden:` noch
/// `makeFirstResponder:`.
///
/// **Sonst: erst einblenden, dann den Ersthelfer uebergeben, dann ausblenden.**
/// Eine ausgeblendete Ansicht, die den Ersthelfer haelt, laesst AppKit den Rang
/// neu vergeben, und dabei laeuft `makeFirstResponder:` ein zweites Mal durch
/// die Ueberschreibung in [`super::fenster`] und ihren Melder — dieselbe Falle,
/// vor der `CLAUDE.md` am Nachzug der Fokusanzeige warnt. Uebergeben wird nur,
/// wenn die alte Flaeche den Rang haelt: steht der Fokus anderswo, bleibt er
/// dort, und ein Tausch holt ihn nicht in den Editor.
///
/// Uebergeben wird an eine **sichtbare** Flaeche; deshalb steht das Einblenden
/// vor der Uebergabe und nicht danach.
#[must_use]
fn tauschschritte(
    gezeigt: Flaeche,
    gewuenscht: Flaeche,
    alte_haelt_ersthelfer: bool,
) -> Vec<Tauschschritt> {
    if gezeigt == gewuenscht {
        return Vec::new();
    }
    let mut schritte = vec![Tauschschritt::Einblenden(gewuenscht)];
    if alte_haelt_ersthelfer {
        schritte.push(Tauschschritt::Ersthelfer(gewuenscht));
    }
    schritte.push(Tauschschritt::Ausblenden(gezeigt));
    schritte
}

/// Fuehrt die Schritte des Tauschs in ihrer Reihenfolge aus.
///
/// `rolle` nennt die Ansicht, die eine Flaeche ein- und ausblendet;
/// `uebergeben` gibt ihr den Ersthelfer. **Eine freie Funktion und kein Teil
/// von [`Editorbereich::flaeche_waehlen`]**, damit die Proben sie ohne
/// Editorbereich fahren koennen: dessen Aufbau schreibt mit `setString:` in eine
/// `NSTextView`, und das endet auf dem Faden von `libtest` mit `SIGSEGV`
/// (gemessen am 260926, siehe die Proben am Fuss dieser Datei). Die Rollen und
/// der Ersthelfer lassen sich dort bauen und befragen, ein Fenster nicht.
fn tausch_ausfuehren<'a>(
    schritte: &[Tauschschritt],
    rolle: impl Fn(Flaeche) -> &'a NSView,
    mut uebergeben: impl FnMut(Flaeche),
) {
    for schritt in schritte {
        match *schritt {
            Tauschschritt::Einblenden(flaeche) => rolle(flaeche).setHidden(false),
            Tauschschritt::Ersthelfer(flaeche) => uebergeben(flaeche),
            Tauschschritt::Ausblenden(flaeche) => rolle(flaeche).setHidden(true),
        }
    }
}

define_class!(
    /// Die Ansicht, in der Kopf und Textflaeche haengen — und die Stelle, an
    /// der KRK den Wechsel des Erscheinungsbildes bemerkt (S34).
    ///
    /// **Sie traegt genau eine Aufgabe ueber die einer `NSView` hinaus.**
    /// `viewDidChangeEffectiveAppearance` ist die eine Stelle, die AppKit fuer
    /// die Frage "hat das System auf Dunkel umgestellt" vorsieht, und sie ist
    /// eine Methode einer Ansicht. Der [`Editorbereich`] ist keine Ansicht,
    /// sondern ein `NSObject`, also braucht die Meldung eine Ansicht, die sie
    /// annimmt und weiterreicht.
    ///
    /// Die Rueckverbindung ist **schwach**, sonst schloesse sich der Ring
    /// Editorbereich → Ansicht → Rueckverweis → Editorbereich. Dieselbe Form
    /// wie der Rueckruf der Tableiste in [`super::vorschau`].
    // SAFETY:
    // - Die Oberklasse NSView stellt keine Bedingungen an Unterklassen.
    // - Die Klasse implementiert `Drop` nicht.
    #[unsafe(super = NSView)]
    #[thread_kind = MainThreadOnly]
    #[ivars = RefCell<Option<Weak<Editorbereich>>>]
    pub struct Editorsicht;

    // SAFETY: `NSObjectProtocol` stellt keine Bedingungen.
    unsafe impl NSObjectProtocol for Editorsicht {}

    impl Editorsicht {
        /// Das System hat auf Hell oder Dunkel umgestellt (S34).
        // SAFETY: Die Signatur entspricht der von NSView.
        #[unsafe(method(viewDidChangeEffectiveAppearance))]
        fn erscheinung_gewechselt(&self) {
            // SAFETY: Die Oberklasse beantwortet dieselbe Nachricht ohne
            // Argument und ohne Rueckgabe. Sie zuerst, weil AppKit hinter
            // dieser Methode die Erscheinung der Unteransichten nachzieht und
            // KRK danach eine bereits umgestellte Flaeche vorfindet.
            let _: () = unsafe { msg_send![super(self), viewDidChangeEffectiveAppearance] };
            let editor = self.ivars().borrow().as_ref().and_then(Weak::load);
            if let Some(editor) = editor {
                editor.erscheinung_nachziehen();
            }
        }
    }
);

impl Editorsicht {
    /// Eine Ansicht mit dem genannten Rahmen, noch ohne Rueckverweis.
    fn neu(mtm: MainThreadMarker, rahmen: NSRect) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(RefCell::new(None));
        // SAFETY: `initWithFrame:` von NSView hat die hier angenommene
        // Signatur.
        unsafe { msg_send![super(this), initWithFrame: rahmen] }
    }

    /// Traegt den Rueckverweis nach, sobald es den Editorbereich gibt.
    fn ziel_setzen(&self, editor: &Editorbereich) {
        *self.ivars().borrow_mut() = Some(Weak::from_retained(&editor.retain()));
    }
}

/// Wer verlangt hat, dass der Editor eine Datei aufnimmt (C2, C7).
///
/// **Zwei Werte, ueberschneidungsfrei und vollstaendig.** Entweder ein Befehl
/// des Nutzers hat geoeffnet, oder die Wiederherstellung der Sitzung beim Start;
/// einen dritten Anlass gibt es nicht, und ein neuer haelt an jeder Stelle den
/// Bau an, die die beiden Werte unterscheidet.
///
/// **Er ist ein Pflichtargument und kein Kennzeichen daneben.** Jedes Oeffnen
/// geht durch [`Editorbereich::datei_oeffnen`], das diesen Wert entgegennimmt,
/// und ein Aufruf, der ihn nicht nennt, uebersetzt nicht — gleich von welcher
/// Stelle des Programms aus. Zwei Datensaetze stehen dahinter, und der zweite
/// hat den ersten zu Ende gebaut:
/// `issues/260810-0418_*_ein-f4-waehrend-der-wiederherstellung-erbt-die-marke-aus-sitzung.md`
/// (die Herkunft lag als `Cell` neben der Kette, wurde allein von der
/// Wiederherstellung gesetzt und erst beim Ladeausgang verbraucht, und ein
/// Oeffnen in dieser Spanne erbte sie) und
/// `issues/260810-1028_*_die-herkunft-eines-oeffnens-ist-im-delegierten-erzwungen-und-nicht-am-editorbereich.md`
/// (die Erzwingung endete an der Grenze des Anwendungsdelegierten).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Oeffnungsherkunft {
    /// Ein Befehl des Nutzers: `f4`, `cmd+e` aus der Dateiliste oder aus der
    /// Vorschau, oder der Sprung auf eine Textmarke aus C6.
    Befehl,
    /// Die Datei, die `session.toml` gemerkt hat, beim Start (C7).
    Sitzung,
}

impl Oeffnungsherkunft {
    /// Ob die Wiederherstellung der Sitzung geoeffnet hat und nicht ein Befehl
    /// des Nutzers.
    ///
    /// **Die eine Stelle, die die beiden Werte unterscheidet**, und sie tut es
    /// mit einer vollstaendigen Fallunterscheidung ohne Auffangzweig: ein dritter
    /// Anlass haelt hier den Bau an, statt still den Zweig des Befehls zu
    /// bekommen. Ein Vergleich mit `==` an der Aufrufstelle taete das nicht, und
    /// die Zusage im Kopf dieser Aufzaehlung haengt daran.
    #[allow(
        clippy::match_like_matches_macro,
        reason = "`matches!` prueft die Vollstaendigkeit nicht, und genau die ist hier der Zweck"
    )]
    #[must_use]
    pub fn ist_aus_sitzung(self) -> bool {
        match self {
            Oeffnungsherkunft::Sitzung => true,
            Oeffnungsherkunft::Befehl => false,
        }
    }
}

/// Die Senke, an die jeder [`Ladeausgang`] samt seiner [`Oeffnungsherkunft`]
/// geht.
///
/// Ein eigener Name, weil der Typ an drei Stellen steht — Feld, Setzer und
/// Aufrufstelle — und ausgeschrieben an jeder von ihnen dieselbe Zeile waere.
///
/// **Die Herkunft kommt hier zurueck und wird nicht beim Empfaenger gemerkt.**
/// Ein Feld beim Anwendungsdelegierten, das auf seinen Verbrauch am naechsten
/// Ausgang wartet, war genau die Bauart aus `260810-0418`; ein zweites Argument
/// kann kein Ausgang verlieren und kein zweiter ueberschreiben.
pub type Ausgangsmelder = Box<dyn Fn(Ladeausgang, Oeffnungsherkunft)>;

/// Die Senke fuer Meldungen des Editors, die aus AppKit heraus entstehen und
/// keinen Befehl haben, der sie weitergaebe (siehe
/// [`EditorIvars::meldungsmelder`]).
pub type Meldungsmelder = Box<dyn Fn(Editormeldung)>;

/// Die Senke fuer einen Schluessel aus einer eben geprueften Eingabe (siehe
/// [`EditorIvars::schluesselmelder`]).
pub type Schluesselmelder = Box<dyn Fn(Schluessel)>;

/// Was der Editorbereich haelt.
pub struct EditorIvars {
    /// Die Ansicht, die in die Aufteilung gehaengt wird: Kopf und Bildlauf
    /// darin.
    ///
    /// Eine [`Editorsicht`] und keine blosse `NSView`, weil an ihr die eine
    /// Meldung haengt, mit der AppKit den Wechsel des Erscheinungsbildes
    /// anzeigt (S34).
    bereich: Retained<Editorsicht>,
    /// Der Kopf mit dem Dateinamen und dem Abweichungszeichen (C4).
    kopf: Retained<NSTextField>,
    /// Die Textflaeche selbst, editierbar und mit einem Textspeicher.
    ///
    /// Die Bildlaufansicht um sie herum steht daneben in [`Self::textrolle`],
    /// seit der Flaechentausch sie ein- und ausblendet. Die aelteren Wege —
    /// S33, um nach einem Ansichtswechsel die Nummernspalte neu zeichnen zu
    /// lassen, und der Umbruch — fragen weiter `enclosingScrollView` und
    /// bekommen dasselbe Objekt.
    text: Retained<NSTextView>,
    /// Die Rolle um die Textflaeche, die [`Editorbereich::flaeche_waehlen`]
    /// ein- und ausblendet.
    textrolle: Retained<NSScrollView>,
    /// Die Tabelle fuer `tasks.txt` in der Formatansicht, deckungsgleich mit
    /// der Rolle der Textflaeche und ausgeblendet, solange die Textflaeche zu
    /// sehen ist.
    eintraege: Retained<Eintragsansicht>,
    /// Welche der beiden Flaechen gerade zu sehen ist.
    ///
    /// Geschrieben allein von [`Editorbereich::flaeche_waehlen`]; gelesen von
    /// dort und von [`Editorbereich::fokusziel`]. Die gewuenschte Flaeche
    /// folgt aus dem Modell, die gezeigte steht hier, und der Vergleich der
    /// beiden ist die Frage, ob getauscht wird.
    gezeigt: Cell<Flaeche>,
    /// Der Stand des Editors, ohne AppKit.
    modell: RefCell<Editormodell>,
    /// Der Zeitgeber, der die Meldung des Arbeitsfadens abholt.
    ///
    /// Er haelt das Objekt als Ziel fest, und das Objekt haelt ihn; der Ring
    /// bricht mit `invalidate`, wie beim Einzugstakt der Vorschau.
    takt: RefCell<Option<Retained<NSTimer>>>,
    /// Die Senke, an die jeder [`Ladeausgang`] geht.
    ///
    /// Sie haelt den Anwendungsdelegierten **schwach**; die Begruendung steht
    /// an [`Editorbereich::melder_setzen`]. `None` heisst: der Aufbau ist noch
    /// nicht so weit, und dann gibt es auch niemanden, der etwas anfinge.
    melden: RefCell<Option<Ausgangsmelder>>,
    /// Wer das **zuletzt begonnene** Oeffnen verlangt hat (C2, C7).
    ///
    /// **Warum "das zuletzt begonnene" genau die richtige Auskunft ist.**
    /// Gelesen wird seit S24 auf einem Arbeitsfaden, und zwischen dem Beginn des
    /// Oeffnens und seinem Ausgang laeuft die Ereignisschleife. Hoechstens das
    /// zuletzt begonnene Oeffnen liefert trotzdem einen Ausgang:
    /// [`Editormodell::oeffnen`] ersetzt den laufenden Ladevorgang, sein
    /// Empfaenger faellt, und das `send` des ueberholten Fadens scheitert still.
    /// Geschrieben wird das Feld von **jedem** [`Editorbereich::datei_oeffnen`],
    /// also von jedem Oeffnen, und gelesen von [`Editorbereich::melden`], also
    /// von jedem Ausgang.
    ///
    /// **Auch die zurueckgehaltene Datei aus C4 gehoert zum zuletzt begonnenen
    /// Oeffnen**, und deshalb braucht sie keine zweite Angabe daneben. Solange
    /// das Blatt aus C4 steht, kommt kein weiterer Oeffnungsbefehl durch:
    /// [`crate::kommandos::zulaessigkeit::zulaessig`] laesst bei stehendem Blatt
    /// vier Kommandos durch — `Abbrechen` ueber
    /// [`crate::kommandos::operationen::waehrend_blatt_erlaubt`] und `Beenden`,
    /// `FensterSchliessen` und `FensterEinblenden` ueber
    /// [`crate::kommandos::zulaessigkeit::immer_erreichbar`] —, und keines der
    /// vier oeffnet eine Datei. Ein zweites Feld fuer die zurueckgehaltene
    /// Datei unterschiede damit etwas, das nicht auseinanderlaufen kann.
    ///
    /// Bis zum 260818 stand hier „jedes Kommando ausser dem Abbruch". Der
    /// Schluss hielt und haelt, die Begruendung war zu eng
    /// (`issues/260817-1302_*_zwei-weitere-stellen-tragen-die-verkuerzte-blattsperre-*.md`).
    ///
    /// **Der Aufbau setzt [`Oeffnungsherkunft::Befehl`], und niemand liest ihn.**
    /// Alle drei Aufrufer von [`Editorbereich::melden`] setzen einen Wert voraus,
    /// den es nur nach einem `datei_oeffnen` gibt: dieses selbst schreibt vor dem
    /// Melden, [`Editorbereich::ladeausgang_einziehen`] laeuft allein zu einem
    /// gestarteten Ladevorgang, und
    /// [`Editorbereich::zurueckgehaltenes_uebernehmen`] kehrt ohne
    /// zurueckgehaltene Datei um.
    herkunft: Cell<Oeffnungsherkunft>,
    /// Die Nummer des juengsten Oeffnens ([`Oeffnungsstand`]).
    oeffnungsnummer: Cell<u64>,
    /// Der geteilte Griff der Erkennung des Notizordners, derselbe, den das
    /// Modell haelt.
    ///
    /// [`Editorbereich::datei_oeffnen`] fragt ihn, bevor es einen Ladeauftrag
    /// erteilt: `secrets.txt` im erkannten Ordner geht erst ueber das
    /// PIN-Blatt (Schritt 5.4b der krkhome-Arbeit). Ein Griff und keine
    /// Abschrift, aus demselben Grund wie im Modell.
    heim: Heimgriff,
    /// Der Schluesselmerker des Prozesses, derselbe `Rc`, den der
    /// Anwendungsdelegierte haelt (Entscheidung 4 des Plans der sechs
    /// Felder).
    ///
    /// **Hier allein gelesen**, ueber `tresorweg::gemerkter_schluessel` in
    /// [`Editorbereich::datei_oeffnen`]: gilt ein gemerkter Schluessel und ist
    /// `secrets.txt` nicht leer, oeffnet sie ohne PIN-Blatt. Geschrieben wird
    /// er beim Anwendungsdelegierten; ein Schluessel aus einer Eingabe geht
    /// ueber [`Self::schluesselmelder`] dorthin.
    merker: Rc<RefCell<Schluesselmerker>>,
    /// Die Senke fuer einen Schluessel aus einer eben geprueften Eingabe:
    /// Oeffnen mit PIN, Festlegen, „PIN ändern" (Entscheidung 3 des Plans
    /// der sechs Felder). Sie fuehrt zu `Anwendungsdelegierter::schluessel_merken`
    /// und haelt den Delegierten **schwach**; `None`, solange der Aufbau nicht
    /// so weit ist.
    schluesselmelder: RefCell<Option<Schluesselmelder>>,
    /// Das laufende Einfaerben, falls eines laeuft (C3).
    ///
    /// Hoechstens eines. Der Editor haelt hoechstens eine Datei und zeigt
    /// hoechstens eine Ansicht; ein zweiter Lauf daneben faerbte denselben Text
    /// ein zweites Mal ein. Fallengelassen wird der Vorgang beim Wechsel in die
    /// Rohansicht und beim Schliessen: sein Empfaenger faellt mit, und das
    /// `send` des ueberholten Fadens scheitert still.
    einfaerbung: RefCell<Option<Einfaerbungsvorgang>>,
    /// Der aufgehobene Stand des letzten fertigen Einfaerbungslaufs (C3).
    ///
    /// **Er ist die Vorlage, aus der der naechste Lauf fortschreibt**, und ohne
    /// ihn kostete jeder Anschlag einen vollen Durchgang: 0,3 MB/s, gemessen,
    /// also 4,5 s bei 1,5 MB. Wie das Fortschreiben rechnet und was es an
    /// Speicher kostet, steht an
    /// [`crate::hervorhebung::Einfaerbungsstand`].
    ///
    /// **Er wohnt hier und nicht im Vorgang**, weil er den Vorgang ueberleben
    /// muss: der Vorgang endet mit seiner Lieferung, die Vorlage gilt bis zur
    /// naechsten. Waehrend ein Lauf laeuft, steht hier `None` — die Vorlage ist
    /// dann im Arbeitsfaden und kommt mit dem Ergebnis zurueck. Ein zweiter
    /// Halter daneben waere eine zweite Wahrheit darueber, welcher Text
    /// aufgehoben ist.
    ///
    /// Fallengelassen wird sie, wo es nichts mehr fortzuschreiben gibt: beim
    /// Wechsel in die Rohansicht und ohne gehaltene Datei. Ein Wechsel der
    /// Farbtafel oder der Sprache braucht das **nicht** —
    /// [`crate::hervorhebung::fortschreiben`] erkennt es am Schluessel und
    /// rechnet von vorn.
    einfaerbungsstand: RefCell<Option<Einfaerbungsstand>>,
    /// Ob der laufende Lauf ueberholt ist und nach seiner Rueckkehr sofort ein
    /// neuer zu starten ist (C3).
    ///
    /// **Das ist die ganze Zusammenfassung schneller Anfragen.** Wer tippt,
    /// stellt je Anschlag eine Anfrage; laeuft schon eine, wird nicht eine
    /// zweite gestartet, sondern diese Marke gesetzt. Damit lebt zu jedem
    /// Zeitpunkt hoechstens ein Faden, und der letzte Stand wird genau einmal
    /// eingefaerbt, statt jeder Zwischenstand einmal.
    ///
    /// Sie traegt beide Anlaesse: einen geaenderten Text und eine gewechselte
    /// Farbtafel. Beide verlangen dasselbe, naemlich einen neuen Lauf, und eine
    /// zweite Marke daneben unterschiede etwas, das dieselbe Antwort hat.
    einfaerbung_erneut: Cell<bool>,
    /// Welche der beiden Farbtafeln gerade gilt (S34).
    tafel: Cell<Tafel>,
    /// Der Ersatztext, den der Nutzer zuletzt im Blatt aus S36 eingetragen hat
    /// (C5).
    ///
    /// **Er steht hier und nicht im Modell**, und zwar aus demselben Grund, aus
    /// dem der Suchtext dort steht: `crate::editormodell::Suchlauf` haelt, was
    /// die Rechnung braucht, und `krk_core::text::suche` bekommt den Ersatztext
    /// als Parameter herein. Was der Nutzer in ein Eingabefeld geschrieben hat,
    /// ist dagegen eine Angabe der Oberflaeche: sie ueberlebt einen beendeten
    /// Suchlauf, weil das naechste `cmd+f` sie als Startwert wieder anbietet.
    ///
    /// Leer heisst: der Ersatz ist die leere Zeichenkette, also loescht das
    /// Ersetzen den Treffer. Das ist eine gueltige Absicht und kein
    /// Sonderfall; "es wurde noch nichts eingetragen" und "es wurde
    /// ausdruecklich nichts eingetragen" verlangen dieselbe Handlung, und ein
    /// `Option` daneben unterschiede etwas, das dieselbe Antwort hat.
    ersatz: RefCell<String>,
    /// Wie viele Bytes die angemeldeten Rueckgaengig-Handlungen zusammen halten.
    ///
    /// **Ein `Rc` und kein `Cell` fuer sich**, weil die Zaehlung nicht hier
    /// wohnt, sondern in den Handlungen: jede haelt eine [`Stapellast`], die
    /// beim Anmelden antraegt und in ihrem `Drop` abtraegt. Eine Handlung kann
    /// den Editorbereich ueberleben — der Verwalter haelt sie, der Bereich haelt
    /// den Verwalter nicht —, und deshalb gehoert der Zaehler beiden.
    ///
    /// Wer ihn liest, ist [`Editorbereich::verlauf_fuer_umbau`], und was er
    /// daraus macht, steht an [`STAPELBUDGET`]. Geschrieben wird er allein von
    /// [`Stapellast`]; eine zweite schreibende Stelle waere eine zweite Wahrheit
    /// darueber, was im Stapel steht.
    stapelbytes: Rc<Cell<usize>>,
    /// Die Senke fuer Meldungen, die nicht als Antwort auf einen Befehl
    /// entstehen, sondern aus AppKit heraus: eine abgewiesene Zelle nach einem
    /// Klick daneben, ein Klick ins Ankreuzfeld (C6).
    ///
    /// Sie haelt den Anwendungsdelegierten **schwach**, wie [`Self::melden`];
    /// `None`, solange der Aufbau nicht so weit ist.
    meldungsmelder: RefCell<Option<Meldungsmelder>>,
    /// Der Grund, aus dem die Pruefung die zuletzt gefragte Zelle abgewiesen
    /// hat.
    ///
    /// Geleert von [`Editorbereich::zelle_uebernehmen`] vor dem Wechsel des
    /// Ersthelfers und gelesen gleich danach: AppKit meldet eine abgelehnte
    /// Uebergabe als blosses `false`, und der Grund steht allein hier. Kein
    /// Zustand ueber die Zelle, sondern der Rueckweg einer Antwort aus einem
    /// Rueckruf.
    zellenabweisung: Cell<Option<eintraege::Abweisung>>,
    /// Ob die zuletzt beendete Zelle einen Umbau festgeschrieben hat.
    ///
    /// Dieselbe Bauart wie [`Self::zellenabweisung`]: geleert von
    /// [`Editorbereich::zelle_uebernehmen`], gesetzt von
    /// `zelle_festschreiben` und gelesen allein von
    /// [`Editorbereich::zelle_abbrechen`], das nur einer geaenderten Notizenzelle
    /// sagt, dass `esc` uebernommen hat (C5). AppKit meldet das Ende einer
    /// Zelle ohne Auskunft darueber, ob sich etwas geaendert hat.
    zelle_umgebaut: Cell<bool>,
    /// Die Senke fuer ein Kommando, das aus einer Flaeche dieses Bereichs
    /// kommt: heute der Klick auf eine Schaltflaeche der Quicknote, bis zum
    /// 261111 daneben der Klick auf den Kopf „Datum" der Termintabelle.
    ///
    /// Sie haelt den Anwendungsdelegierten **schwach**, wie [`Self::melden`];
    /// `None`, solange der Aufbau nicht so weit ist. Derselbe Zuschnitt wie
    /// der Melder der Bereichsleiste: der Klick wird ein Kommando und geht
    /// durch dieselbe Zulaessigkeit wie die Taste.
    kommandomelder: RefCell<Option<Kommandomelder>>,
    /// Die Flaeche der Quicknote, gebaut beim ersten F10 und nicht beim Start
    /// (Entscheidung 11 des Plans
    /// `260927-0110_*_plan-f10-oeffnet-quicknote-mit-fluechtigem-puffer.md`).
    ///
    /// Gebaut wird allein in [`Editorbereich::quicknote`]; wer nur fragt, etwa
    /// [`Editorbereich::ist_quicknote_flaeche`], nimmt `get` und baut nie.
    quicknote: OnceCell<Retained<Quicknote>>,
    /// Die Schaltflaechenreihe vor dem Text einer Protokolldatei (Kopieren,
    /// Singlestrip, Format), gebaut beim ersten Bedarf und nicht beim Start
    /// (E8 des Plans
    /// `261111-2248-plan-protokolldatei-traegt-kopieren-singlestrip-format.md`).
    ///
    /// Gebaut wird allein in [`Editorbereich::protokollknoepfe`]; ein- und
    /// ausgeblendet allein in [`Editorbereich::protokollknoepfe_nachfuehren`].
    /// **Die Zelle haelt die Reihe so lange wie der Bereich ihre Ansicht**:
    /// `NSControl` haelt sein Ziel schwach, und ohne diesen Halter zeigte das
    /// Ziel der Schaltflaechen ins Leere.
    protokollknoepfe: OnceCell<Retained<Knopfzeile>>,
    /// Die Rueckkehr der offenen Quicknote; `Some` heisst offen, `None` zu.
    ///
    /// **Das eine Kennzeichen „offen"**, und es gibt kein zweites daneben
    /// (Modulkopf von [`crate::quicknote`]). Gesetzt allein von
    /// [`Editorbereich::quicknote_zeigen`], genommen allein von
    /// [`Editorbereich::quicknote_verlassen`].
    quicknote_rueckkehr: Cell<Option<Rueckkehr>>,
    /// Die Sicherung der Quicknote in `quicknote.txt`, gestartet beim Bau der
    /// Flaeche in [`Editorbereich::quicknote`]; leer, solange die Quicknote nie
    /// offen war oder der Faden nicht starten konnte.
    quicknote_ablage: OnceCell<Quicknoteablage>,
    /// Wann die naechste Sicherung der Quicknote faellig ist und ob ihr Text
    /// ungesichert ist; die Regeln stehen in [`Vormerkung`], hier wird sie
    /// allein gehalten und mit den Ereignissen des Bereichs beschickt.
    quicknote_vormerkung: Cell<Vormerkung>,
    /// Was der Editor ueber die gehaltene CSV- oder TSV-Datei weiss: ihr
    /// Dialekt und die zuletzt gebildete Sicht (Schritt 3 des Plans der
    /// CSV-Tabelle); `None` fuer jede andere Datei.
    ///
    /// Gesetzt allein in [`Editorbereich::trenntext_vorbereiten`], wenn eine
    /// Datei eintrifft, und dort auch geleert; der Dialekt gilt fuer die
    /// geoeffnete Datei und wird nicht gemerkt (E2).
    trenntext: RefCell<Option<Trenntextlage>>,
    /// Die Generation der zuletzt gebildeten Sicht, je neuem Index eins
    /// weiter; [`Eintragsansicht::zeilen_zeigen`] erkennt an ihr einen neuen
    /// Stand ([`Trenntextsicht`]).
    trenntextgeneration: Cell<u64>,
    /// Der Pfad der CSV- oder TSV-Datei, deren Tabelle zuletzt eingerichtet
    /// wurde; `None`, solange der Editor keine haelt. Gelesen allein von
    /// [`Editorbereich::trenntext_vorbereiten`]: eine andere Datei beginnt mit
    /// Anfangsbreiten und bei A1, ein Neuladen derselben behaelt beides.
    trenntextpfad: RefCell<Option<PathBuf>>,
}

define_class!(
    /// Der Editorbereich (C1 bis C6).
    // SAFETY:
    // - Die Oberklasse NSObject stellt keine Bedingungen an Unterklassen.
    // - Die Klasse implementiert `Drop` nicht.
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    #[ivars = EditorIvars]
    pub struct Editorbereich;

    // SAFETY: `NSObjectProtocol` stellt keine Bedingungen.
    unsafe impl NSObjectProtocol for Editorbereich {}

    // SAFETY: `NSTextDelegate` stellt keine Bedingungen. Die Textflaeche haelt
    // ihren Delegierten schwach ("This is a weak property",
    // `objc2-app-kit-0.3.2/src/generated/NSTextView.rs:1258-1263`), und der
    // Editorbereich haelt die Flaeche stark; ein Ring entsteht deshalb nicht,
    // und der Delegierte lebt so lange wie die Flaeche.
    unsafe impl NSTextDelegate for Editorbereich {
        /// Der Nutzer hat getippt, eingefuegt oder geloescht (C4).
        ///
        /// **Der Rueckweg aus der Flaeche ins Modell**, und die eine Stelle,
        /// die ihn geht; siehe den Modulkopf.
        // SAFETY: Die Signatur entspricht der des Protokolls.
        #[unsafe(method(textDidChange:))]
        fn text_geaendert(&self, _meldung: &NSNotification) {
            self.text_zurueckschreiben();
        }
    }

    // SAFETY: `NSTextViewDelegate` stellt keine Bedingungen. Er steht hier,
    // weil `NSTextView::setDelegate:` genau diesen Protokolltyp verlangt; die
    // Aenderungsmeldung `textDidChange:` kommt aus dem Obertyp
    // `NSTextDelegate`, der Menuehaken darunter aus diesem Protokoll selbst.
    unsafe impl NSTextViewDelegate for Editorbereich {
        /// Haengt den Teilen-Eintrag in das Kontextmenue der Textflaeche
        /// (C1 der Runde 6, sechstes Kriterium).
        ///
        /// **KRKs Eintrag tritt neben das, was AppKit gibt, und nimmt nichts
        /// weg.** Dieser Haken bekommt das fertig gebaute Menue der
        /// `NSTextView` — Ausschneiden, Kopieren, Rechtschreibung, die
        /// Schreibwerkzeuge — und gibt es **ergaenzt** zurueck. Deshalb geht
        /// der Editor diesen Weg und nicht den ueber `setMenu:`, den die
        /// Dateiliste nimmt: eine Tabelle bringt kein eigenes Menue mit, eine
        /// Textflaeche schon, und ein gesetztes Menue traete an dessen Stelle.
        /// Die beiden Anschlussarten stehen im Kopf von [`super::teilen`]
        /// nebeneinander.
        ///
        /// Geteilt wird die Datei, die der Editor haelt. Sie ist die
        /// angezeigte, denn das Menue geht nur dort auf, wo der Nutzer
        /// hinklickt, und geklickt hat er in den sichtbaren Editor; eine
        /// Abfrage der Sichtbarkeit ueber [`crate::angezeigtedatei::welche`]
        /// beantwortete hier eine Frage, die der Klick schon beantwortet hat.
        /// Haelt der Editor keine Datei, geschieht nichts und das Menue bleibt,
        /// wie AppKit es gebaut hat.
        // SAFETY: Die Signatur entspricht der des Protokolls
        // (`NSTextView.h:628`).
        #[unsafe(method_id(textView:menu:forEvent:atIndex:))]
        fn kontextmenue(
            &self,
            _flaeche: &NSTextView,
            menue: &NSMenu,
            _ereignis: &NSEvent,
            _stelle: NSUInteger,
        ) -> Option<Retained<NSMenu>> {
            // Der Editor haelt immer eine Datei und nie einen Ordner; die
            // Adresse entsteht damit ohne Frage an die Platte.
            let pfad = self.pfad();
            let adressen = pfad.as_deref().map(|pfad| (pfad, false));
            teilen::eintrag_anfuegen(menue, adressen.as_slice(), self.mtm());
            Some(menue.retain())
        }
    }

    impl Editorbereich {
        /// Der Rueckruf des Zeitgebers.
        // SAFETY: Die Signatur passt zu der, die NSTimer aufruft.
        #[unsafe(method(ladenEinziehen:))]
        fn laden_einziehen(&self, _zeitgeber: &NSTimer) {
            self.einziehen();
        }
    }
);

impl Editorbereich {
    /// Baut Kopf und Textflaeche mit einem Modell, das noch keine Datei haelt.
    ///
    /// `heim` ist der eine geteilte Griff des Anwendungsdelegierten; das
    /// Modell fragt ihn, wenn es eine gelesene Datei uebernimmt, und ordnet
    /// `secrets.txt` im erkannten Notizordner damit als
    /// [`crate::editormodell::Dateityp::Eintraege`] ein; jede `tasks.txt` ist
    /// das an jedem Ort, auch ohne Notizordner.
    ///
    /// `merker` ist der Schluesselmerker des Prozesses, ebenfalls geteilt;
    /// der Editorbereich liest ihn allein ([`EditorIvars::merker`]).
    pub fn bauen(
        mtm: MainThreadMarker,
        heim: Heimgriff,
        merker: Rc<RefCell<Schluesselmerker>>,
    ) -> Retained<Self> {
        let bereich = Editorsicht::neu(mtm, NSRect::new(NSPoint::ZERO, AUFBAUGROESSE));
        bereich.setAutoresizingMask(
            NSAutoresizingMaskOptions::ViewWidthSizable
                | NSAutoresizingMaskOptions::ViewHeightSizable,
        );

        // Der Bildlauf fuellt alles unter dem Kopf und waechst mit; der Kopf
        // klebt oben und waechst nur in der Breite. Dieselbe Aufteilung wie
        // Tableiste und Inhaltsflaeche in `super::vorschau`.
        let flaechenrahmen = NSRect::new(
            NSPoint::ZERO,
            NSSize::new(
                AUFBAUGROESSE.width,
                AUFBAUGROESSE.height - statuszeile::HOEHE,
            ),
        );
        let (rolle, text) = textflaeche_bauen(mtm, flaechenrahmen);
        bereich.addSubview(&rolle);
        // Die Tabelle liegt deckungsgleich darueber und entsteht ausgeblendet;
        // welche der beiden zu sehen ist, entscheidet `flaeche_waehlen`.
        let eintraege = Eintragsansicht::bauen(mtm, flaechenrahmen);
        bereich.addSubview(eintraege.rolle());

        let kopf = kopf_bauen(mtm);
        kopf.setFrame(NSRect::new(
            NSPoint::new(
                statuszeile::EINZUG,
                AUFBAUGROESSE.height - statuszeile::HOEHE,
            ),
            NSSize::new(
                AUFBAUGROESSE.width - statuszeile::EINZUG,
                statuszeile::HOEHE,
            ),
        ));
        bereich.addSubview(&kopf);

        let tafel = textmerkmale::tafel_der_erscheinung(&bereich);
        let this = Self::alloc(mtm).set_ivars(EditorIvars {
            bereich,
            kopf,
            text,
            textrolle: rolle,
            eintraege,
            gezeigt: Cell::new(Flaeche::Textflaeche),
            modell: RefCell::new(Editormodell::neu(heim.clone())),
            heim,
            merker,
            schluesselmelder: RefCell::new(None),
            takt: RefCell::new(None),
            melden: RefCell::new(None),
            herkunft: Cell::new(Oeffnungsherkunft::Befehl),
            oeffnungsnummer: Cell::new(0),
            einfaerbung: RefCell::new(None),
            einfaerbungsstand: RefCell::new(None),
            einfaerbung_erneut: Cell::new(false),
            tafel: Cell::new(tafel),
            ersatz: RefCell::new(String::new()),
            stapelbytes: Rc::new(Cell::new(0)),
            meldungsmelder: RefCell::new(None),
            zellenabweisung: Cell::new(None),
            zelle_umgebaut: Cell::new(false),
            kommandomelder: RefCell::new(None),
            quicknote: OnceCell::new(),
            protokollknoepfe: OnceCell::new(),
            quicknote_rueckkehr: Cell::new(None),
            quicknote_ablage: OnceCell::new(),
            quicknote_vormerkung: Cell::new(Vormerkung::default()),
            trenntext: RefCell::new(None),
            trenntextgeneration: Cell::new(0),
            trenntextpfad: RefCell::new(None),
        });
        // SAFETY: `init` von NSObject hat die hier angenommene Signatur.
        let this: Retained<Self> = unsafe { msg_send![super(this), init] };

        // Der Rueckweg aus der Flaeche ins Modell (C4). Er steht hier und nicht
        // in `textflaeche_bauen`, weil es das Objekt erst ab dieser Zeile gibt.
        this.ivars()
            .text
            .setDelegate(Some(ProtocolObject::from_ref(&*this)));
        // Derselbe Grund an der Ansicht: der Wechsel des Erscheinungsbildes
        // laeuft ueber sie hierher, und "hierher" gibt es erst ab dieser Zeile.
        this.ivars().bereich.ziel_setzen(&this);
        // Die Wege aus der Tabelle, aus demselben Grund erst hier. Jeder
        // haelt den Editorbereich schwach; die Begruendung steht an
        // `Zellenwege`.
        let (pruefer, schreiber, haker, anleger, einfueger) = (
            Weak::from_retained(&this),
            Weak::from_retained(&this),
            Weak::from_retained(&this),
            Weak::from_retained(&this),
            Weak::from_retained(&this),
        );
        this.ivars().eintraege.wege_setzen(Zellenwege {
            pruefen: Box::new(move |zelle, text| {
                pruefer
                    .load()
                    .is_none_or(|editor| editor.zelle_pruefen(zelle, text))
            }),
            festschreiben: Box::new(move |zelle, text| {
                if let Some(editor) = schreiber.load() {
                    editor.zelle_festschreiben(zelle, text);
                }
            }),
            abhaken: Box::new(move |stelle| {
                if let Some(editor) = haker.load() {
                    editor.kasten_abhaken(stelle);
                }
            }),
            // Der Doppelklick ins Leere ist dieselbe Handlung wie der Befehl
            // „Eintrag hinzufuegen", und seine Antwort geht wie die des
            // Ankreuzfeldes an die Senke, weil kein Befehl sie weitergibt.
            anlegen: Box::new(move || {
                if let Some(editor) = anleger.load() {
                    let meldung = editor.eintrag_hinzufuegen();
                    editor.meldung_melden(meldung);
                }
            }),
            // `cmd+v` in der Tabelle einer CSV: eine Handlung wie jede andere,
            // und ihre Antwort geht an die Senke, weil kein Befehl sie
            // weitergibt (E12 des Plans der CSV-Tabelle).
            einfuegen: Box::new(move |text| {
                if let Some(editor) = einfueger.load() {
                    let meldung = editor
                        .tabellenhandlung_ausfuehren(&Tabellenhandlung::Einfuegen(text.to_owned()));
                    editor.meldung_melden(meldung);
                }
            }),
        });

        // Die Flaeche zeigt von der ersten Zeichnung an den Stand des Modells
        // und nicht irgendeinen. Beim Aufbau ist er leer, weil der Editor keine
        // Datei haelt; der Ruf steht trotzdem hier, damit es genau einen Weg
        // vom Modell in die Flaeche gibt und keinen Anfangszustand daneben. Der
        // Kopf und die Ansicht folgen derselben Regel, und `stand_erneuern`
        // haelt die drei in ihrer Reihenfolge zusammen.
        //
        // `Faellt` ist hier ohne Wirkung und trotzdem die richtige Antwort: die
        // Flaeche haengt noch in keinem Fenster, hat also keinen Verwalter, und
        // es gibt keinen Umbau, den ein `cmd+z` zuruecknehmen koennte.
        this.stand_erneuern(Verlauf::Faellt, Einsatz::Ganz);
        this
    }

    /// Die Ansicht, die in die Aufteilung gehaengt wird.
    ///
    /// Der ganze Bereich mit Kopf und Bildlauf, nicht die Bildlaufansicht
    /// allein: die Fokusabfrage aus S43 fragt nach dem Enthaltensein in dieser
    /// Ansicht, und die Textflaeche liegt darin.
    pub fn sicht(&self) -> &NSView {
        &self.ivars().bereich
    }

    /// Traegt die Senke ein, die jeden [`Ladeausgang`] bekommt.
    ///
    /// Gerufen vom Aufbau der Oberflaeche, mit einem Rueckruf, der den
    /// Anwendungsdelegierten **schwach** haelt: sonst schloesse sich der Ring
    /// Delegierter → Editorbereich → Rueckruf → Delegierter. Derselbe Zuschnitt
    /// wie `Hauptfenster::melder_setzen` und die uebrigen Melder dieses
    /// Projekts.
    ///
    /// **Warum der Ausgang ueberhaupt einen Rueckweg braucht.** Seit S24 liest
    /// der Editor auf einem Arbeitsfaden; wann eine Datei steht oder abgewiesen
    /// ist, weiss der Befehl, der sie angefordert hat, zu seiner eigenen Zeit
    /// nicht mehr. Der eine Ausgangstyp geht deshalb nicht mehr als Rueckgabe
    /// an den Aufrufer, sondern durch diese Senke — und zwar **jeder** Ausgang,
    /// auch der sofort feststehende [`Ladeausgang::SchonOffen`], damit es eine
    /// Behandlung gibt und nicht zwei.
    pub fn melder_setzen(&self, melden: Ausgangsmelder) {
        *self.ivars().melden.borrow_mut() = Some(melden);
    }

    /// Die Textflaeche, an der die Naemlichkeitsfrage des Fokusvorbehalts
    /// haengt.
    ///
    /// Sie geht allein zum Vergleichen nach aussen: der Anwendungsdelegierte
    /// haelt sie gegen den Ersthelfer des Fensters, so wie er es fuer die Liste
    /// der Leiste und die Inhaltsflaeche der Vorschau seit der Runde 1 tut.
    /// Wer sie zum Schreiben braucht, geht ueber das Modell und
    /// [`Self::stand_einsetzen`].
    pub fn textflaeche(&self) -> &NSTextView {
        &self.ivars().text
    }

    /// Die Eintragsansicht, fuer den Fensterdelegierten: sie beantwortet dort
    /// `windowWillReturnFieldEditor:toObject:` fuer ihre Zellen
    /// ([`Eintragsansicht::feldeditor_fuer`]). Zu nichts sonst geht sie nach
    /// aussen; was an ihr geschieht, geht durch diesen Bereich.
    pub fn eintragsansicht(&self) -> &Eintragsansicht {
        &self.ivars().eintraege
    }

    /// Die Ansicht, die den Eingabefokus bekommt, wenn er in den Editor geht:
    /// die Textflaeche oder die Tabelle, je nachdem, welche zu sehen ist.
    ///
    /// Der Anwendungsdelegierte fragt danach, wenn er den Fokus in den Editor
    /// setzt; eine ausgeblendete Flaeche bekaeme den Rang sonst und gaebe ihn
    /// sofort wieder ab (siehe [`tauschschritte`]).
    pub fn fokusziel(&self) -> &NSView {
        self.ansicht_der_flaeche(self.ivars().gezeigt.get())
    }

    /// Was der Editor gerade zeigt (Plan des Arbeitspakets
    /// `260925-2356-f2-oeffnet-krkhome-statt-notizfenster`, Schritt 3.2a).
    ///
    /// Aus dem Modell abgeleitet und nicht aus der gezeigten Flaeche gelesen:
    /// die Form ist die Frage, welche Befehle hier wirken (seit Schritt 3.3
    /// liest `Anwendungsdelegierter::lage` sie in die Zulaessigkeit), und
    /// die Antwort darauf haengt an Ansicht und Datei und nicht daran, ob der
    /// Tausch schon gelaufen ist. [`Self::flaeche_waehlen`] haelt die beiden
    /// nach jedem Wechsel beieinander.
    ///
    /// **Die Quicknote geht vor.** Solange der Bereich ihre Rueckkehr haelt,
    /// ist die Form [`Editorform::Quicknote`], gleich welche Datei darunter
    /// liegt; Ansicht und Dateityp fragt die Form erst danach.
    #[must_use]
    pub fn form(&self) -> Editorform {
        if self.quicknote_offen() {
            return Editorform::Quicknote;
        }
        let modell = self.ivars().modell.borrow();
        editorform_der_datei(
            modell.ansicht(),
            modell.typ(),
            modell.trenntext(),
            self.tabellenform_verweigert(),
        )
    }

    /// Ob die gehaltene CSV sich nicht als Tabelle zeigen laesst; das Feld
    /// `verweigert` ihrer [`Trenntextlage`], fuer jede andere Datei `false`.
    fn tabellenform_verweigert(&self) -> bool {
        self.ivars()
            .trenntext
            .borrow()
            .as_ref()
            .is_some_and(|lage| lage.verweigert)
    }

    /// Die Ansicht, in der die Textflaeche dargestellt wird
    /// ([`dargestellte_ansicht`]).
    fn dargestellte_ansicht(&self) -> Ansicht {
        let gewaehlt = self.ivars().modell.borrow().ansicht();
        dargestellte_ansicht(gewaehlt, self.tabellenform_verweigert())
    }

    // ------------------------------------------------------------------
    // Die Quicknote (Plan `260927-0110_*_plan-f10-oeffnet-quicknote-mit-fluechtigem-puffer.md`,
    // Sicherung, Singlestrip und Format nach `261031-1034-plan-quicknote-sichert-sich-als-scratch-txt-und-traegt-strip-und-format.md`)
    // ------------------------------------------------------------------

    /// Ob die Quicknote offen ist, also ob der Bereich ihre Rueckkehr haelt.
    #[must_use]
    pub fn quicknote_offen(&self) -> bool {
        self.ivars().quicknote_rueckkehr.get().is_some()
    }

    /// Die Rueckkehr der offenen Quicknote, ohne sie zu verlassen; `None`,
    /// wenn keine offen ist.
    ///
    /// Gelesen von `Anwendungsdelegierter::sitzung_bauen`, das damit die
    /// Sichtbarkeit schreibt, die das Schliessen herstellen wuerde.
    #[must_use]
    pub fn quicknote_rueckkehr(&self) -> Option<Rueckkehr> {
        self.ivars().quicknote_rueckkehr.get()
    }

    /// Ob dieser Ersthelfer die Textflaeche der Quicknote ist.
    ///
    /// Ueber `isEqual`, wie jede eigene Textflaeche beim
    /// Anwendungsdelegierten, und **ohne zu bauen**: eine Quicknote, die noch
    /// nie offen war, hat keine Flaeche, und die Frage antwortet `false`.
    #[must_use]
    pub fn ist_quicknote_flaeche(&self, ersthelfer: &NSResponder) -> bool {
        self.ivars()
            .quicknote
            .get()
            .is_some_and(|quicknote| ersthelfer.isEqual(Some(quicknote.textflaeche())))
    }

    /// Die Flaeche der Quicknote; beim ersten Ruf gebaut, und mit ihr startet
    /// die Sicherung (Entscheidung 3 des Plans der Sicherung).
    ///
    /// Deckungsgleich mit der Rolle der Textflaeche und als Unteransicht des
    /// Bereichs, ausgeblendet; zu sehen ist sie erst nach
    /// [`Self::flaeche_waehlen`]. **Die Sicherung startet nach dem Bau und
    /// nicht in ihm**, damit eine Meldung beim Start nicht in eine Zelle
    /// zurueckfuehrt, die noch initialisiert wird.
    fn quicknote(&self) -> &Quicknote {
        if let Some(quicknote) = self.ivars().quicknote.get() {
            return quicknote;
        }
        let gebaut = self.quicknote_bauen();
        let quicknote = self.ivars().quicknote.get_or_init(|| gebaut);
        self.quicknote_sicherung_starten(quicknote);
        quicknote
    }

    /// Baut die Flaeche der Quicknote mit ihren drei Meldern, **nicht
    /// bearbeitbar**, bis die Sicherung den Inhalt von `quicknote.txt` geliefert
    /// hat.
    ///
    /// **Ihr Rahmen ist der Flaechenrahmen und nicht der der Textrolle**
    /// ([`Self::flaechenrahmen`]): vor dem Text einer Protokolldatei hat die
    /// Textrolle [`KNOPFZEILE`] an Hoehe abgegeben, und eine Quicknote, die
    /// beim ersten F10 ueber einem Protokoll entsteht, waere sonst um eine
    /// Reihe zu niedrig.
    fn quicknote_bauen(&self) -> Retained<Quicknote> {
        {
            let quicknote = Quicknote::bauen(self.mtm(), self.flaechenrahmen());
            self.ivars().bereich.addSubview(quicknote.rolle());
            // Ein Klick auf eine Schaltflaeche geht als Kommando durch den
            // einen Kommandomelder dieses Bereichs; schwach, aus dem Grund an
            // `Zellenwege`.
            let schwach = Weak::from_retained(&self.retain());
            quicknote.knopfmelder_setzen(Box::new(move |kommando| {
                if let Some(editor) = schwach.load() {
                    editor.kommando_melden(kommando);
                }
            }));
            // Eine abgewiesene Aenderung hat keinen Befehl, der ihre Antwort
            // weitergaebe; sie geht an die Senke der Meldungen.
            let schwach = Weak::from_retained(&self.retain());
            quicknote.grenzmelder_setzen(Box::new(move || {
                if let Some(editor) = schwach.load() {
                    editor.meldung_melden(Editormeldung::QuicknoteZuGross);
                }
            }));
            // Jede Aenderung merkt eine Sicherung vor (Entscheidung 4a).
            let schwach = Weak::from_retained(&self.retain());
            quicknote.aenderungsmelder_setzen(Box::new(move || {
                if let Some(editor) = schwach.load() {
                    editor.quicknote_vormerken();
                }
            }));
            quicknote.bearbeitbar_setzen(false);
            quicknote
        }
    }

    /// Startet die Sicherung fuer `quicknote.txt` im geltenden Notizordner und
    /// gibt ihr den Auftrag „Lesen"; die Antwort holt der Takt ab
    /// ([`Self::quicknote_sicherung_einziehen`]).
    ///
    /// **Kein Systemaufruf**: beide Pfade sind ein `join` an den geschriebenen
    /// Ort, und ob Ordner und Datei stehen, fragt der Faden; er uebernimmt auch
    /// eine Datei unter dem frueheren Namen, vor seinem ersten Lesen. Startet
    /// der Faden
    /// nicht, bleibt die Quicknote fluechtig wie vor der Sicherung, wird
    /// bearbeitbar und sagt es.
    fn quicknote_sicherung_starten(&self, quicknote: &Quicknote) {
        let heim = heimgriff::lesen(&self.ivars().heim);
        let pfad = heim.as_ref().map(|heim| heim.quicknotedatei());
        let frueher = heim.as_ref().map(|heim| heim.alte_quicknotedatei());
        let ort = heim.as_ref().map(|heim| heim.anzeigename().to_owned());
        match Sicherung::starten(pfad, frueher, QUICKNOTEGRENZE) {
            Ok(sicherung) => {
                // `let _ =`: die Zelle ist leer, denn dieser Weg laeuft allein
                // nach dem ersten Bau der Flaeche.
                let _ = self
                    .ivars()
                    .quicknote_ablage
                    .set(Quicknoteablage { sicherung, ort });
                self.takt_starten();
            }
            Err(fehler) => {
                quicknote.bearbeitbar_setzen(true);
                self.meldung_melden(Editormeldung::QuicknoteNichtGesichert {
                    fehler: fehler.to_string(),
                });
            }
        }
    }

    /// Merkt eine Sicherung der Quicknote eine Sekunde spaeter vor und startet
    /// den Takt; gerufen vom Aenderungsmelder der Flaeche (Entscheidung 4a).
    ///
    /// **Nichts wird vorgemerkt, solange die Sicherung keine Auftraege nimmt**:
    /// vor der Antwort auf das Lesen und nach einer Sperre
    /// ([`Vormerkung::geaendert`]).
    fn quicknote_vormerken(&self) {
        let Some(ablage) = self.ivars().quicknote_ablage.get() else {
            return;
        };
        let mut vormerkung = self.ivars().quicknote_vormerkung.get();
        vormerkung.geaendert(&ablage.sicherung, Instant::now(), QUICKNOTE_RUHE);
        self.ivars().quicknote_vormerkung.set(vormerkung);
        if vormerkung.wartet() {
            self.takt_starten();
        }
    }

    /// Gibt den ganzen Text sofort als Schreibauftrag, solange er ungesichert
    /// ist, auch ohne laufende Vormerkung und nach `OrdnerFehlt` oder
    /// `Gescheitert` (Entscheidung 4b; [`Vormerkung::sofort`]).
    fn quicknote_sichern(&self) {
        let (Some(ablage), Some(quicknote)) = (
            self.ivars().quicknote_ablage.get(),
            self.ivars().quicknote.get(),
        ) else {
            return;
        };
        let mut vormerkung = self.ivars().quicknote_vormerkung.get();
        vormerkung.sofort(&ablage.sicherung, || quicknote.text());
        self.ivars().quicknote_vormerkung.set(vormerkung);
        if ablage.sicherung.unterwegs() {
            self.takt_starten();
        }
    }

    /// Der vierte Teil von [`Self::einziehen`]: eine faellige Sicherung geben,
    /// die Meldungen der Sicherung abholen, den gelesenen Inhalt einsetzen und
    /// die Flaeche freigeben.
    ///
    /// Jede Meldung geht an die Senke, so wie sie kommt: der Faden meldet je
    /// Uebergang einmal und nicht je Auftrag (Modulkopf von
    /// [`crate::quicknotesicherung`]).
    fn quicknote_sicherung_einziehen(&self) {
        let Some(ablage) = self.ivars().quicknote_ablage.get() else {
            return;
        };
        if let Some(quicknote) = self.ivars().quicknote.get() {
            let mut vormerkung = self.ivars().quicknote_vormerkung.get();
            vormerkung.am_takt(&ablage.sicherung, Instant::now(), || quicknote.text());
            self.ivars().quicknote_vormerkung.set(vormerkung);
        }
        let vorher = ablage.sicherung.stand();
        for meldung in ablage.sicherung.einziehen() {
            let anzeige = match meldung {
                Sicherungsmeldung::Gelesen(text) => {
                    if let Some(quicknote) = self.ivars().quicknote.get() {
                        quicknote.einsetzen_ohne_rueckgaengig(&text);
                    }
                    None
                }
                Sicherungsmeldung::Fehlt | Sicherungsmeldung::Gesichert => None,
                Sicherungsmeldung::NichtGelesen(grund) => {
                    Some(Editormeldung::QuicknoteNichtGelesen(grund))
                }
                Sicherungsmeldung::OrdnerFehlt => Some(Editormeldung::QuicknoteOrdnerFehlt {
                    ort: ablage.ort.clone(),
                }),
                Sicherungsmeldung::FremdGeaendert => Some(Editormeldung::QuicknoteFremdGeaendert),
                Sicherungsmeldung::Gescheitert(fehler) => {
                    Some(Editormeldung::QuicknoteNichtGesichert { fehler })
                }
                // Ohne Notizordner gibt es keine Uebernahme, also steht der
                // Ort immer; der leere Name ist allein die Form des Typs.
                Sicherungsmeldung::Uebernahme(ausgang) => {
                    Some(Editormeldung::QuicknoteUebernahme {
                        ausgang,
                        ort: ablage.ort.clone().unwrap_or_default(),
                    })
                }
            };
            if let Some(anzeige) = anzeige {
                self.meldung_melden(anzeige);
            }
        }
        // Erst nach der Senke gelesen, damit eine Aenderung, die sie ausloeste,
        // nicht ueberschrieben wird.
        let mut vormerkung = self.ivars().quicknote_vormerkung.get();
        vormerkung.nach_dem_einziehen(&ablage.sicherung);
        self.ivars().quicknote_vormerkung.set(vormerkung);
        // Freigegeben wird mit dem ersten Stand nach dem Lesen, auch wenn der
        // Faden ohne Antwort gefallen ist und die Sicherung sich gesperrt hat.
        if vorher == Sicherungsstand::Ungelesen
            && ablage.sicherung.stand() != Sicherungsstand::Ungelesen
            && let Some(quicknote) = self.ivars().quicknote.get()
        {
            quicknote.bearbeitbar_setzen(true);
        }
    }

    /// Ob die Sicherung der Quicknote den Takt noch braucht: eine Antwort auf
    /// das Lesen steht aus, eine Sicherung ist faellig oder unterwegs.
    fn quicknote_sicherung_laeuft(&self) -> bool {
        self.ivars().quicknote_ablage.get().is_some_and(|ablage| {
            self.ivars().quicknote_vormerkung.get().wartet()
                || ablage.sicherung.unterwegs()
                || ablage.sicherung.stand() == Sicherungsstand::Ungelesen
        })
    }

    /// Gibt beim Beenden die letzte Sicherung und wartet hoechstens
    /// [`QUICKNOTE_ABSCHLUSS`] auf den Faden (Entscheidung 4c).
    ///
    /// **Die eine Stelle der Quicknote, die auf dem Hauptfaden wartet**, und
    /// die benannte Ausnahme der Probe
    /// `die_quicknote_stellt_auf_dem_hauptfaden_keinen_systemaufruf`.
    pub fn quicknote_abschliessen(&self) {
        self.quicknote_sichern();
        if let Some(ablage) = self.ivars().quicknote_ablage.get() {
            // `let _ =`: beim Beenden gibt es keine Statuszeile mehr, und ein
            // Faden, der nicht rechtzeitig quittiert, haelt es nicht auf.
            let _ = ablage.sicherung.abschliessen(QUICKNOTE_ABSCHLUSS);
        }
    }

    /// Der ganze Text der Quicknote; leer, solange sie nie offen war.
    #[must_use]
    pub fn quicknote_text(&self) -> String {
        self.ivars()
            .quicknote
            .get()
            .map_or_else(String::new, |quicknote| quicknote.text())
    }

    /// Singlestrip oder Format am Text der Quicknote (Entscheidung 12 des Plans
    /// `261031-1034-plan-quicknote-sichert-sich-als-scratch-txt-und-traegt-strip-und-format.md`):
    /// an der Auswahl, sonst am ganzen Text, als eine Handlung, die `cmd+z`
    /// zuruecknimmt, und danach ist das Ergebnis ausgewaehlt.
    ///
    /// Antwortet mit der Meldung „nichts zu aendern", wenn die Umformung den
    /// Text gleich laesst; dann bleibt der Puffer unberuehrt und der
    /// Rueckgaengigstapel ohne leeren Eintrag. **Nach einer Ersetzung
    /// antwortet sie `None`**: das Ergebnis steht ausgewaehlt in der Flaeche,
    /// und eine Ersetzung, die die Grenze abweist, hat ihre Meldung schon
    /// ueber den Grenzmelder gegeben.
    #[must_use = "die Meldung „nichts zu aendern“ gehoert in die Statuszeile"]
    pub fn quicknote_umformen(&self, art: Umformung) -> Option<Editormeldung> {
        let quicknote = self.ivars().quicknote.get()?;
        let (bereich, vorher) = quicknote.auswahl_oder_alles();
        let Some(nachher) = umgeformt(art, &vorher) else {
            return Some(Editormeldung::QuicknoteUnveraendert(art));
        };
        // `let _ =`: abgewiesen hat die Grenze, deren Melder es sagt, oder die
        // Flaeche vor dem Einlesen, an der noch nichts zu aendern ist.
        let _ = quicknote.ersetzen(bereich, &nachher);
        None
    }

    /// Der Rahmen unter dem Kopf, in dem Textrolle, Tabelle und Quicknote
    /// deckungsgleich liegen, gerechnet aus den Grenzen des Bereichs.
    ///
    /// Aus den Grenzen und nicht aus dem Rahmen einer der Flaechen gelesen,
    /// weil die Textrolle vor einer Protokolldatei niedriger ist als die
    /// Flaeche ([`protokollrahmen`]). Dieselbe Rechnung wie beim Bau in
    /// [`Self::bauen`], dort an der Aufbaugroesse.
    fn flaechenrahmen(&self) -> NSRect {
        let grenzen = self.ivars().bereich.bounds();
        NSRect::new(
            grenzen.origin,
            NSSize::new(
                grenzen.size.width,
                (grenzen.size.height - statuszeile::HOEHE).max(0.0),
            ),
        )
    }

    /// Die Schaltflaechenreihe des Protokolls; beim ersten Ruf gebaut und in
    /// den Bereich gehaengt (E8 des Plans der Protokollknoepfe).
    ///
    /// **Die eine Stelle im Editor, die eine [`Knopfzeile`] baut**; die
    /// Quicknote baut ihre eigene in `super::quicknote`. Das Fokusziel ist die
    /// Textflaeche der Datei, auf die die drei Kommandos wirken, und der
    /// Klick geht als Kommando durch den einen Kommandomelder dieses
    /// Bereichs, schwach gehalten wie bei der Quicknote. Gerufen allein aus
    /// [`Self::protokollknoepfe_nachfuehren`], das sie danach legt und zeigt;
    /// wer nur fragt, nimmt `get` und baut nie.
    fn protokollknoepfe(&self) -> &Knopfzeile {
        if let Some(reihe) = self.ivars().protokollknoepfe.get() {
            return reihe;
        }
        let (_, rahmen) = protokollrahmen(self.flaechenrahmen(), true);
        let gebaut = Knopfzeile::bauen(
            self.mtm(),
            PROTOKOLLKNOEPFE,
            &self.ivars().text,
            rahmen.origin,
            rahmen.size.width,
        );
        let schwach = Weak::from_retained(&self.retain());
        gebaut.melder_setzen(Box::new(move |kommando| {
            if let Some(editor) = schwach.load() {
                editor.kommando_melden(kommando);
            }
        }));
        self.ivars().bereich.addSubview(gebaut.ansicht());
        self.ivars().protokollknoepfe.get_or_init(|| gebaut)
    }

    /// Fuehrt die Schaltflaechenreihe des Protokolls dem nach, was der Editor
    /// zeigt (Schritt 6 des Plans der Protokollknoepfe).
    ///
    /// Zeigt der Editor den Text einer Protokolldatei
    /// ([`zulaessigkeit::protokolltext`], dieselbe Regel, an der die Geltung
    /// der drei Befehle haengt, E4), steht die Reihe oben unter dem Kopf, und
    /// die Textrolle gibt ihr [`KNOPFZEILE`] an Hoehe ab; sonst ist sie
    /// ausgeblendet, und die Textrolle fuellt die Flaeche. Die zwei Rahmen
    /// rechnet [`protokollrahmen`].
    ///
    /// **Gerufen allein aus [`Self::flaeche_waehlen`], und dort vor der Frage,
    /// ob die Flaeche wechselt**: ein Protokoll und eine andere Textdatei
    /// zeigen dieselbe Flaeche, und der Wechsel zwischen ihnen ist kein
    /// Tausch. `flaeche_waehlen` laeuft nach jedem gelungenen Laden, nach dem
    /// Schliessen, nach dem Ansichtswechsel und beim Zeigen und Verlassen der
    /// Quicknote, also an jeder Stelle, an der sich Form oder Datei aendern.
    ///
    /// Solange nie ein Protokoll gezeigt wurde, gibt es keine Reihe, und
    /// dieser Weg fasst nichts an (E8). Danach setzt jeder Ruf beide Rahmen
    /// und die Sichtbarkeit, auch wenn sich nichts geaendert hat; den
    /// Ersthelfer beruehrt er nie, denn die Schaltflaechen nehmen den Rang
    /// nicht an.
    fn protokollknoepfe_nachfuehren(&self) {
        let zeigen = zulaessigkeit::protokolltext(self.form(), self.haelt_protokolldatei());
        let reihe = if zeigen {
            self.protokollknoepfe()
        } else if let Some(reihe) = self.ivars().protokollknoepfe.get() {
            reihe
        } else {
            return;
        };
        let (textrahmen, reihenrahmen) = protokollrahmen(self.flaechenrahmen(), zeigen);
        self.ivars().textrolle.setFrame(textrahmen);
        reihe.ansicht().setFrame(reihenrahmen);
        reihe.ansicht().setHidden(!zeigen);
    }

    /// Ob der Editor eine Protokolldatei haelt, also eine Datei unmittelbar in
    /// `minutes/` des Notizordners, gleich in welcher Ansicht.
    ///
    /// Gelesen am Kennzeichen des Modells, das seit dem Laden feststeht
    /// ([`Editormodell::protokolldatei`]); die Frage stellt keinen
    /// Systemaufruf.
    #[must_use]
    pub fn haelt_protokolldatei(&self) -> bool {
        self.ivars().modell.borrow().protokolldatei()
    }

    /// Singlestrip oder Format am Text einer Protokolldatei (E6 des Plans
    /// `261111-2248-plan-protokolldatei-traegt-kopieren-singlestrip-format.md`):
    /// an der Auswahl der Textflaeche, sonst am ganzen Stand, als eine
    /// Handlung, die `cmd+z` zuruecknimmt, und danach ist das Ergebnis
    /// ausgewaehlt. Gesichert wird wie bei jeder Datei erst mit `cmd+s`.
    ///
    /// **Geschrieben wird ueber [`Self::umbau_anwenden`] und keinen zweiten
    /// Weg**: gerechnet wird in [`protokoll_umgeformt`], und der Neustand geht
    /// durch denselben Umkehrpunkt und dieselbe Schreibstelle wie jeder Umbau
    /// des Standes. Antwortet wie [`Self::quicknote_umformen`]: „nichts zu
    /// aendern", wenn die Umformung den Text gleich laesst, und `None` nach
    /// einem Umbau.
    ///
    /// **[`Self::zelle_uebernehmen`] ruft dieser Weg nicht**, aus dem Grund an
    /// [`Self::eintrag_im_text_hinzufuegen`]: er wirkt allein in der Textform,
    /// dort ist die Tabelle ausgeblendet, und eine ausgeblendete Tabelle haelt
    /// keine laufende Zelle.
    ///
    /// Zeigt der Editor nicht den Text einer Protokolldatei, geschieht nichts;
    /// die Zulaessigkeit laesst den Befehl dann gar nicht erst durch. Gefragt
    /// wird die eine Regel [`zulaessigkeit::protokolltext`], dieselbe, die
    /// die Zulaessigkeit fuer `Wirkungsbereich::Notiztext` fragt (E4 des
    /// Plans).
    #[must_use = "die Meldung „nichts zu aendern“ gehoert in die Statuszeile"]
    pub fn protokoll_umformen(&self, art: Umformung) -> Option<Editormeldung> {
        if !zulaessigkeit::protokolltext(self.form(), self.haelt_protokolldatei()) {
            return None;
        }
        let auswahl = self.ivars().text.selectedRange();
        let umbau = protokoll_umgeformt(art, self.ivars().modell.borrow().stand(), auswahl);
        let Some(Protokollumbau { text, anfang, ende }) = umbau else {
            return Some(Editormeldung::QuicknoteUnveraendert(art));
        };
        self.umbau_anwenden(Neustand {
            text,
            auswahl: None,
        });
        // Gegen den Stand geklemmt, den das Modell danach haelt: greift die
        // Wandlung in die gehaltene Form zu, kann er kuerzer sein.
        let laenge = self.ivars().modell.borrow().stand().len();
        self.stelle_zeigen(anfang.min(laenge), ende.min(laenge));
        None
    }

    /// Der ganze Text der Protokolldatei, wie der Editor ihn haelt, auch der
    /// ungesicherte; `None`, wenn der Editor nicht den Text einer
    /// Protokolldatei zeigt.
    ///
    /// Gelesen wird der Stand des Modells und nicht die Auswahl der Flaeche:
    /// „Kopieren“ nimmt im Protokoll wie in der Quicknote den ganzen Text (E7
    /// des Plans
    /// `261111-2248-plan-protokolldatei-traegt-kopieren-singlestrip-format.md`).
    /// Die Bedingung ist die eine Regel [`zulaessigkeit::protokolltext`], an
    /// der auch [`Self::protokoll_umformen`] und die Zulaessigkeit der drei
    /// Befehle haengen (E4 des Plans).
    #[must_use]
    pub fn protokolltext(&self) -> Option<String> {
        if !zulaessigkeit::protokolltext(self.form(), self.haelt_protokolldatei()) {
            return None;
        }
        Some(self.ivars().modell.borrow().stand().to_owned())
    }

    /// Singlestrip oder Format an dem Notiztext, den der Editor zeigt: an der
    /// Quicknote, solange sie offen ist, sonst am Text der Protokolldatei.
    ///
    /// **Die eine Wahl zwischen den zwei Orten**, gefragt vom
    /// Anwendungsdelegierten; die offene Quicknote geht vor, weil sie die
    /// Datei darunter verdeckt und der Befehl dem gilt, was der Nutzer sieht.
    #[must_use = "die Meldung „nichts zu aendern“ gehoert in die Statuszeile"]
    pub fn notiztext_umformen(&self, art: Umformung) -> Option<Editormeldung> {
        if self.quicknote_offen() {
            self.quicknote_umformen(art)
        } else {
            self.protokoll_umformen(art)
        }
    }

    /// Leert den Puffer der Quicknote als zuruecknehmbare Handlung (A13).
    pub fn quicknote_leeren(&self) {
        if let Some(quicknote) = self.ivars().quicknote.get() {
            quicknote.leeren();
        }
    }

    /// Leert den Puffer nach einem gelungenen Kopieren, ohne Rueckgaengig
    /// (Entscheidung 10 des Plans der Quicknote).
    pub fn quicknote_nach_kopie_leeren(&self) {
        if let Some(quicknote) = self.ivars().quicknote.get() {
            quicknote.nach_kopie_leeren();
        }
    }

    /// Zeigt die Quicknote und merkt die Rueckkehr (Q1 des Spec).
    ///
    /// **Ist sie schon offen, aendert sich nichts**, auch die Rueckkehr
    /// nicht: sie gehoert dem ersten F10. **Zuerst die laufende Zelle**, wie
    /// bei jedem Weg, der die Flaeche wechselt; eine abgewiesene Zelle ergibt
    /// `Err` und laesst alles, wie es war. Dann die Rueckkehr, dann der Tausch
    /// ueber [`Self::flaeche_waehlen`], dann der Kopf.
    #[must_use = "eine abgewiesene Zelle haelt F10 an, und ihre Meldung gehoert in die Statuszeile"]
    pub fn quicknote_zeigen(&self, rueckkehr: Rueckkehr) -> Result<(), Editormeldung> {
        if self.quicknote_offen() {
            return Ok(());
        }
        if let Zellenausgang::Abgewiesen(meldung) = self.zelle_uebernehmen() {
            return Err(meldung);
        }
        let _ = self.quicknote();
        self.ivars().quicknote_rueckkehr.set(Some(rueckkehr));
        self.flaeche_waehlen();
        self.kopf_nachziehen();
        Ok(())
    }

    /// Verlaesst die Quicknote und gibt ihre Rueckkehr heraus; `None`, wenn
    /// sie nicht offen war.
    ///
    /// **Die eine Stelle, die die Flaeche der Quicknote wieder gegen die der
    /// Datei tauscht.** Den Rand und den Fokus stellt sie nicht zurueck; das
    /// tut der Rufer mit der Rueckkehr, oder er laesst es, weil sein Befehl
    /// beides selbst setzt. Ihr Puffer bleibt stehen.
    #[must_use = "die Rueckkehr sagt, was am Rand und beim Fokus zurueckzustellen ist"]
    pub fn quicknote_verlassen(&self) -> Option<Rueckkehr> {
        let rueckkehr = self.ivars().quicknote_rueckkehr.take()?;
        // Ein ungesicherter Text geht sofort (Entscheidung 4b des Plans der
        // Sicherung), auf jedem Weg hinaus.
        self.quicknote_sichern();
        self.flaeche_waehlen();
        self.kopf_nachziehen();
        Some(rueckkehr)
    }

    /// Schreibt den Neustand einer Tabellenhandlung ein, als eine
    /// ruecknehmbare Handlung (C6).
    ///
    /// **Derselbe Weg wie [`Self::treffer_ersetzen`] und kein zweiter**:
    /// Abschrift des alten Standes, [`Editormodell::bearbeiten`],
    /// [`Umkehrpunkt::zwischen`], [`Self::verlauf_fuer_umbau`] gegen das
    /// [`STAPELBUDGET`], [`Self::stand_erneuern`]. Die Handlung landet damit im
    /// Verwalter, in dem die Textflaeche ihr Tippen fuehrt, und ein `cmd+z` mit
    /// der Tabelle als Ersthelfer nimmt sie zurueck, weil die Tabelle ueber die
    /// Antwortkette denselben Verwalter findet. Abweichungsmarke, Sichern und
    /// die Rueckfrage beim Schliessen sehen den neuen Stand, weil er im Modell
    /// steht und nirgends sonst.
    ///
    /// **Die Flaechen bleiben, wie sie sind.** Ein Umbau aendert weder Ansicht
    /// noch Datei, also ruft er [`Self::flaeche_waehlen`] nicht; die Tabelle
    /// zieht ihre Zeilen ueber [`Self::stand_erneuern`] nach, und danach steht
    /// die Auswahl, die der Kern genannt hat.
    ///
    /// Die Antwort von [`Editormodell::bearbeiten`] faellt: der Umkehrpunkt
    /// entsteht gegen den Stand, den das Modell danach haelt, und passt deshalb
    /// auch dann, wenn die Wandlung in die gehaltene Form zugegriffen hat.
    ///
    /// **Eine Abschrift des alten Standes entsteht allein, wenn die Wandlung
    /// zugreift** ([`Editormodell::wandelt`]); sonst entsteht der Umkehrpunkt
    /// vor dem Ruf an [`Editormodell::bearbeiten`] gegen den neuen Text, den das
    /// Modell danach unveraendert haelt. In die Flaeche geht allein der
    /// geaenderte Bereich ([`Einsatz::aus_umkehrpunkt`]).
    pub fn umbau_anwenden(&self, neustand: Neustand) {
        let Neustand { text, auswahl } = neustand;
        let schreibmarke = self.ivars().text.selectedRange();
        let (punkt, einsatz) = {
            let mut modell = self.ivars().modell.borrow_mut();
            let punkt = if modell.wandelt(&text) {
                let vorher = modell.stand().to_owned();
                let _ = modell.bearbeiten(text);
                Umkehrpunkt::zwischen(&vorher, modell.stand(), schreibmarke)
            } else {
                let punkt = Umkehrpunkt::zwischen(modell.stand(), &text, schreibmarke);
                let _ = modell.bearbeiten(text);
                punkt
            };
            let einsatz = Einsatz::aus_umkehrpunkt(&punkt, modell.stand());
            (punkt, einsatz)
        };
        let verlauf = self.verlauf_fuer_umbau(punkt);
        self.stand_erneuern(verlauf, einsatz);
        self.ivars().eintraege.auswahl_setzen(auswahl);
    }

    // ------------------------------------------------------------------
    // Die Zellen der Eintragstabelle (C6.7)
    // ------------------------------------------------------------------

    /// Traegt die Senke fuer Meldungen ein, die aus AppKit heraus entstehen
    /// (siehe [`EditorIvars::meldungsmelder`]).
    pub fn meldungsmelder_setzen(&self, melden: Meldungsmelder) {
        *self.ivars().meldungsmelder.borrow_mut() = Some(melden);
    }

    /// Traegt die Senke fuer Schluessel aus einer geprueften Eingabe ein
    /// (siehe [`EditorIvars::schluesselmelder`]).
    pub fn schluesselmelder_setzen(&self, melden: Schluesselmelder) {
        *self.ivars().schluesselmelder.borrow_mut() = Some(melden);
    }

    /// Reicht einen Schluessel aus einer eben geprueften Eingabe weiter, falls
    /// das Modell einen haelt (Entscheidung 3 des Plans der sechs Felder).
    ///
    /// **Gerufen nach jedem Einzug, der einen bringen kann**: nach dem Laden,
    /// nach der Antwort auf die Nachfrage aus C4 und nach dem Wechsel der
    /// PIN. Die Ausleihe des Modells endet, bevor der Melder laeuft.
    fn schluessel_weiterreichen(&self) {
        let schluessel = self
            .ivars()
            .modell
            .borrow_mut()
            .eingegebenen_schluessel_nehmen();
        let Some(schluessel) = schluessel else {
            return;
        };
        let melden = self.ivars().schluesselmelder.borrow();
        if let Some(melden) = melden.as_ref() {
            melden(schluessel);
        }
    }

    /// Gibt eine Meldung an die Senke, falls jemand zuhoert.
    fn meldung_melden(&self, meldung: Editormeldung) {
        let melden = self.ivars().meldungsmelder.borrow();
        if let Some(melden) = melden.as_ref() {
            melden(meldung);
        }
    }

    /// Traegt die Senke fuer Kommandos aus der Tabelle ein (siehe
    /// [`EditorIvars::kommandomelder`]).
    pub fn kommandomelder_setzen(&self, melden: Kommandomelder) {
        *self.ivars().kommandomelder.borrow_mut() = Some(melden);
    }

    /// Gibt ein Kommando an die Senke, falls jemand zuhoert.
    ///
    /// Die Ausleihe endet vor dem Ruf nicht, und das ist ohne Folgen: die
    /// Senke fuehrt das Kommando beim Anwendungsdelegierten aus, und keiner
    /// seiner Wege traegt eine zweite Senke ein.
    fn kommando_melden(&self, kommando: Kommando) {
        let melden = self.ivars().kommandomelder.borrow();
        if let Some(melden) = melden.as_ref() {
            melden(kommando);
        }
    }

    /// Ob dieser Ersthelfer der Feldeditor einer Zelle der Eintragstabelle ist.
    ///
    /// Der Anwendungsdelegierte fragt danach in `ist_eigene_textflaeche` und im
    /// Rang der Zelle in `abbrechen`. Beantwortet wird die Frage in
    /// [`Eintragsansicht::laufende_zelle`], im Augenblick der Frage und ohne
    /// gemerkten Zustand.
    #[must_use]
    pub fn bearbeitet_zelle(&self, ersthelfer: &NSResponder) -> bool {
        self.ivars().eintraege.laufende_zelle(ersthelfer).is_some()
    }

    /// Ob im Fenster des Editors gerade eine Zelle bearbeitet wird.
    ///
    /// Von aussen fragt der Anwendungsdelegierte danach, bevor er einen
    /// Tastenbefehl ausfuehrt: ein Anschlag ohne `cmd` gehoert dem Text der
    /// laufenden Zelle (`crate::kommandos::zellentaste`).
    #[must_use]
    pub fn zelle_laeuft(&self) -> bool {
        self.ivars()
            .bereich
            .window()
            .and_then(|fenster| fenster.firstResponder())
            .is_some_and(|ersthelfer| self.bearbeitet_zelle(&ersthelfer))
    }

    /// **Die eine Eintrittsstelle fuer KRKs eigene Wege**, eine laufende Zelle
    /// zu uebernehmen (C6.7).
    ///
    /// Laeuft eine, nimmt die Tabelle den Ersthelfer, und AppKit ruft dabei die
    /// zwei Delegiertenmethoden, durch die auch ein Klick daneben und `tab`
    /// gehen: die Pruefung ueber [`Self::zelle_pruefen`] und das Festschreiben
    /// ueber [`Self::zelle_festschreiben`]. Einen zweiten Weg der Uebernahme
    /// gibt es damit nicht, nur einen zweiten Anlass.
    ///
    /// **Jeder Weg, der den Stand liest oder die Flaeche wechselt, ruft sie als
    /// erste Handlung**: [`Self::sichern`], [`Self::datei_oeffnen`],
    /// [`Self::ansicht_umschalten`], [`Self::handlung_ausfuehren`] und beim
    /// Anwendungsdelegierten `editor_stand_befragen`, die Frage vor dem
    /// Schliessen und dem Beenden. Dazu seit Schritt 4.3
    /// [`Self::zelle_abbrechen`], das eine Notizenzelle mit `esc` uebernimmt,
    /// und seit Schritt 5.5 [`Self::pin_aendern`] vor dem PIN-Blatt,
    /// seit dem 261017 [`Self::verbindungsname`] vor `cmd+d`
    /// in der Tabelle von `secrets.txt`. Die Liste haelt die Probe
    /// `die_zellenuebernahme_hat_genau_diese_rufer`.
    pub fn zelle_uebernehmen(&self) -> Zellenausgang {
        let Some(fenster) = self.ivars().bereich.window() else {
            return Zellenausgang::KeineZelle;
        };
        if !self.zelle_laeuft() {
            return Zellenausgang::KeineZelle;
        }
        self.ivars().zellenabweisung.set(None);
        self.ivars().zelle_umgebaut.set(false);
        if self.ivars().eintraege.bearbeitung_beenden(&fenster) {
            return Zellenausgang::Uebernommen;
        }
        let meldung = match self.ivars().zellenabweisung.take() {
            Some(abweisung) => Editormeldung::EintragAbgewiesen(abweisung),
            None => Editormeldung::Eintrag(
                eintragsart_der_form(self.form()).unwrap_or(Eintragsart::Aufgaben),
                Eintragsantwort::ZelleBleibt,
            ),
        };
        Zellenausgang::Abgewiesen(meldung)
    }

    /// `esc` in einer Zelle: der Rang der Zelle in `abbrechen` beim
    /// Anwendungsdelegierten (C6.7).
    ///
    /// **Die eine Stelle der Regel aus
    /// `260926-0115_*_was-tut-esc-in-einer-geaenderten-zelle-der-eintragstabellen.md`**
    /// (Moeglichkeit 2): die Aufgabenzelle verwirft und zeigt danach den
    /// abgeleiteten Text. **Die Notizenzelle der Geheimnisse uebernimmt** (C5),
    /// ueber [`Self::zelle_uebernehmen`] und damit ueber dieselben zwei
    /// Delegiertenwege wie jedes andere Ende: eine geaenderte Zelle wird eine
    /// Handlung, die `cmd+z` zuruecknimmt, und die Statuszeile sagt es; eine
    /// unveraenderte endet ohne Umbau und ohne Meldung; eine abgewiesene bleibt
    /// offen, und ihren Grund hat die Pruefung schon gemeldet. Verworfen wird
    /// dort nicht, weil eine Notizenzelle mehrere Absaetze tragen kann, die ein
    /// Verwerfen ohne Meldung verloere. Die Tabelle der Geheimnisse folgt
    /// seit dem 261016 je Spalte einer der beiden Regeln, nach [`esc_regel`]
    /// (Entscheidung 18 des Plans der sechs Felder): die fuenf einzeiligen
    /// Spalten verwerfen, die Notizen uebernehmen.
    pub fn zelle_abbrechen(&self) {
        let form = self.form();
        let art = eintragsart_der_form(form).unwrap_or(Eintragsart::Geheimnisse);
        match esc_regel(form, self.laufende_spalte()) {
            Editorform::Aufgaben => self.zelle_verwerfen(),
            Editorform::Geheimnisse => {
                if self.zelle_uebernehmen() == Zellenausgang::Uebernommen
                    && self.ivars().zelle_umgebaut.get()
                {
                    self.meldung_melden(Editormeldung::Eintrag(
                        art,
                        Eintragsantwort::MitEscUebernommen,
                    ));
                }
            }
            // Ohne Tabelle laeuft keine Zelle; der Rang in `abbrechen` fragt
            // vorher danach.
            Editorform::Text => {}
            // Die Quicknote zeigt keine Tabelle, also laeuft darin keine
            // Zelle; aus demselben Grund wie bei der Textflaeche.
            Editorform::Quicknote => {}
            // `esc_regel` nennt fuer die Tabelle einer CSV die Regel der
            // Aufgaben und diese Form nie.
            Editorform::Trenntext => {}
        }
    }

    /// Die Spalte der laufenden Zelle, falls eine laeuft.
    fn laufende_spalte(&self) -> Option<usize> {
        let ersthelfer = self.ivars().bereich.window()?.firstResponder()?;
        self.ivars()
            .eintraege
            .laufende_zelle(&ersthelfer)
            .map(|zelle| zelle.spalte)
    }

    /// Beendet eine laufende Zelle verwerfend; ohne laufende Zelle geschieht
    /// nichts, und der Fokus bleibt, wo er ist.
    fn zelle_verwerfen(&self) {
        if !self.zelle_laeuft() {
            return;
        }
        if let Some(fenster) = self.ivars().bereich.window() {
            self.ivars().eintraege.bearbeitung_verwerfen(&fenster);
        }
    }

    /// Die Pruefung der Zelle, fuer `control:textShouldEndEditing:`.
    ///
    /// Eine Abweisung meldet sich selbst in der Statuszeile — ein Klick daneben
    /// hat keinen Befehl, der sie weitergaebe — und legt ihren Grund fuer
    /// [`Self::zelle_uebernehmen`] bereit.
    fn zelle_pruefen(&self, zelle: Zelle, text: &str) -> bool {
        match self.zelle_rechnen(zelle, text) {
            Ok(_) => true,
            Err(abweisung) => {
                self.ivars().zellenabweisung.set(Some(abweisung));
                self.meldung_melden(Editormeldung::EintragAbgewiesen(abweisung));
                false
            }
        }
    }

    /// Das Festschreiben der Zelle, fuer `controlTextDidEndEditing:`.
    ///
    /// Ein unveraenderter Text ergibt keinen Umbau. **Die Abweisung ist hier
    /// nicht ausgeschlossen**, obwohl die Pruefung vorher gefragt hat: AppKit
    /// beendet eine Zelle auch ohne zu fragen, bei `reloadData` etwa (gemessen
    /// am 260816 an der Umbenennung in [`super::tabelle`]). Der Text faellt
    /// dann, und das sagt die Statuszeile, statt ihn still zu verlieren.
    fn zelle_festschreiben(&self, zelle: Zelle, text: &str) {
        match self.zelle_rechnen(zelle, text) {
            Ok(Some(neustand)) => {
                self.ivars().zelle_umgebaut.set(true);
                self.umbau_anwenden(neustand);
            }
            Ok(None) => {}
            Err(abweisung) => self.meldung_melden(Editormeldung::EintragAbgewiesen(abweisung)),
        }
    }

    /// Was der Text dieser Zelle am Stand aendert, nach [`zellenrechnung`].
    fn zelle_rechnen(
        &self,
        zelle: Zelle,
        text: &str,
    ) -> Result<Option<Neustand>, eintraege::Abweisung> {
        let form = self.form();
        if form == Editorform::Trenntext {
            let Some(sicht) = self.trenntextsicht() else {
                return Ok(None);
            };
            return Ok(trenntext_zellenrechnung(
                sicht.text(),
                sicht.index(),
                zelle,
                text,
            ));
        }
        zellenrechnung(form, self.ivars().modell.borrow().stand(), zelle, text)
    }

    /// Das Ankreuzfeld einer Zeile: dieselbe Handlung wie
    /// [`Self::aufgabe_abhaken`], an der Stelle des Kaestchens statt an der
    /// gewaehlten. Die Antwort geht an die Senke, weil kein Befehl sie
    /// weitergibt.
    fn kasten_abhaken(&self, stelle: usize) {
        let meldung = self.handlung_ausfuehren(Handlung::Abhaken, Some(stelle));
        self.meldung_melden(meldung);
    }

    /// Ein leerer Eintrag ans Ende, seine erste Zelle danach in Bearbeitung
    /// (C6, C5); in der Rohansicht einer Eintragsdatei derselbe Eintrag als
    /// Text, die Schreibmarke danach in seiner Kopfzeile (Nutzerauftrag vom
    /// 261005).
    ///
    /// Verzweigt wird ueber die Form, vollstaendig und ohne Auffangzweig. Die
    /// Quicknote erreicht diese Stelle im Betrieb nicht, weil die
    /// Zulaessigkeit sie abweist; sie geht den Tabellenweg, der dann „keine
    /// Tabelle“ antwortet.
    pub fn eintrag_hinzufuegen(&self) -> Editormeldung {
        match self.form() {
            Editorform::Text => self.eintrag_im_text_hinzufuegen(),
            Editorform::Aufgaben
            | Editorform::Geheimnisse
            | Editorform::Trenntext
            | Editorform::Quicknote => self.handlung_ausfuehren(Handlung::Hinzufuegen, None),
        }
    }

    /// Ob der Editor eine Eintragsdatei haelt (`tasks.txt` an jedem Ort,
    /// `secrets.txt` im Notizordner), gleich in welcher Ansicht; der Wert von
    /// `Lage::eintragsdatei`.
    ///
    /// Gelesen am Dateityp des Modells, der seit dem Laden feststeht; die
    /// Frage stellt keinen Systemaufruf.
    #[must_use]
    pub fn haelt_eintragsdatei(&self) -> bool {
        let modell = self.ivars().modell.borrow();
        eintragsart_der_datei(modell.typ(), modell.trenntext()).is_some()
    }

    /// Haengt in der Rohansicht einer Eintragsdatei den leeren Eintrag an, den
    /// die Tabelle anlegte, und stellt die Schreibmarke in seine Kopfzeile.
    ///
    /// **Dieselbe Rechnung und derselbe Weg in den Verwalter wie in der
    /// Tabelle**: [`handlung_rechnen`] ruft die Funktionen des Kerns, und
    /// [`Self::umbau_anwenden`] schreibt den Neustand als eine Handlung ein,
    /// die `cmd+z` zuruecknimmt. Die Grammatik der Datei steht damit weiter
    /// allein im Kern. Was hier dazukommt, ist die Schreibmarke: die Rohansicht
    /// hat keine Zelle, die sich oeffnen liesse.
    ///
    /// **[`Self::zelle_uebernehmen`] ruft dieser Weg nicht**: in der Textform
    /// ist die Tabelle ausgeblendet, und eine ausgeblendete Tabelle haelt
    /// keine laufende Zelle ([`Self::flaeche_waehlen`] nimmt ihr den
    /// Ersthelfer vor dem Ausblenden).
    ///
    /// Haelt der Editor keine Eintragsdatei, antwortet der Weg „keine
    /// Tabelle“ wie der Tabellenweg; die Zulaessigkeit laesst den Befehl dann
    /// gar nicht erst durch.
    fn eintrag_im_text_hinzufuegen(&self) -> Editormeldung {
        let art = {
            let modell = self.ivars().modell.borrow();
            eintragsart_der_datei(modell.typ(), modell.trenntext())
        };
        let Some(art) = art else {
            return Editormeldung::Eintrag(Eintragsart::Aufgaben, Eintragsantwort::KeineTabelle);
        };
        // Die Rohansicht einer CSV haengt eine leere Zeile an, ueber denselben
        // Kern wie die Tabelle; der Index entsteht dafuer neu, weil beim
        // Tippen in der Rohansicht keiner nachgezogen wird (E9).
        let (meldung, neustand) = if art == Eintragsart::Trenntext {
            let (meldung, stand) = self.trenntext_handlung(Handlung::Hinzufuegen, None);
            (meldung, stand.map(als_neustand))
        } else {
            handlung_rechnen(
                self.ivars().modell.borrow().stand(),
                art,
                Handlung::Hinzufuegen,
                None,
            )
        };
        if let Some(neustand) = neustand {
            self.umbau_anwenden(neustand);
            let stelle = {
                let modell = self.ivars().modell.borrow();
                schreibstelle_im_letzten_eintrag(art, modell.stand())
            };
            self.stelle_zeigen(stelle, stelle);
        }
        meldung
    }

    /// Uebernimmt eine laufende Zelle, oder setzt die erste Zelle der
    /// gewaehlten Zeile in Bearbeitung (C6, C5).
    pub fn eintrag_bearbeiten(&self) -> Editormeldung {
        self.handlung_ausfuehren(Handlung::Bearbeiten, None)
    }

    /// Der gewaehlte Eintrag eine Stelle nach oben (C6, C5).
    pub fn eintrag_hoch(&self) -> Editormeldung {
        self.handlung_ausfuehren(Handlung::Verschieben(Richtung::Hoch), None)
    }

    /// Der gewaehlte Eintrag eine Stelle nach unten (C6, C5).
    pub fn eintrag_runter(&self) -> Editormeldung {
        self.handlung_ausfuehren(Handlung::Verschieben(Richtung::Runter), None)
    }

    /// Der gewaehlte Eintrag fort: die Aufgabenzeile, oder der ganze Eintrag
    /// der Geheimnisse (C6, C5).
    pub fn eintrag_loeschen(&self) -> Editormeldung {
        self.handlung_ausfuehren(Handlung::Loeschen, None)
    }

    /// Die gewaehlte Aufgabe abhaken oder wieder oeffnen (C6).
    pub fn aufgabe_abhaken(&self) -> Editormeldung {
        self.handlung_ausfuehren(Handlung::Abhaken, None)
    }

    /// **Der eine Helfer, durch den jede Tabellenhandlung geht** (C6, C5).
    ///
    /// Zuerst die laufende Zelle: eine abgewiesene haelt die Handlung an,
    /// denn sie rechnete sonst auf einem Stand ohne den getippten Text. Dann
    /// die Form und mit ihr die Art der Tabelle, dann die Rechnung ueber
    /// [`handlung_rechnen`], dann der Umbau
    /// ueber [`Self::umbau_anwenden`] und damit ueber den einen Weg in den
    /// Verwalter. `stelle` nennt den Eintrag, `None` heisst den gewaehlten.
    ///
    /// **`Bearbeiten` bei laufender Zelle uebernimmt sie und beginnt keine
    /// neue**: so beendet `cmd+return` eine Zelle, und ein zweites `cmd+return`
    /// oeffnet sie wieder.
    fn handlung_ausfuehren(&self, handlung: Handlung, stelle: Option<usize>) -> Editormeldung {
        let zelle = self.zelle_uebernehmen();
        if let Zellenausgang::Abgewiesen(meldung) = zelle {
            return meldung;
        }
        let Some(art) = eintragsart_der_form(self.form()) else {
            return Editormeldung::Eintrag(Eintragsart::Aufgaben, Eintragsantwort::KeineTabelle);
        };
        if handlung == Handlung::Bearbeiten && zelle == Zellenausgang::Uebernommen {
            return Editormeldung::Eintrag(art, Eintragsantwort::Uebernommen);
        }
        // Die Tabelle einer CSV rechnet auf ihrer Rechteckauswahl und nicht
        // auf einer Stelle (E10, E13): Loeschen und Verschieben nehmen deren
        // Zeilen, Bearbeiten oeffnet ihre obere linke Zelle, und die Auswahl
        // danach ist der Bereich, den der Kern nennt.
        if art == Eintragsart::Trenntext {
            let auswahl = self.ivars().eintraege.gewaehlter_bereich();
            let (meldung, stand) = self.trenntext_handlung(handlung, auswahl.as_ref());
            let zu_bearbeiten = match handlung {
                Handlung::Hinzufuegen => stand.as_ref().map(|stand| &stand.auswahl),
                Handlung::Bearbeiten => auswahl.as_ref().filter(|_| {
                    meldung == Editormeldung::Eintrag(art, Eintragsantwort::BearbeitungBegonnen)
                }),
                Handlung::Verschieben(_) | Handlung::Loeschen | Handlung::Abhaken => None,
            }
            .map(|bereich| Zelle {
                stelle: bereich.zeilen.start,
                spalte: bereich.spalten.start,
            });
            if let Some(stand) = stand {
                self.trenntext_umbauen(stand);
            }
            if let Some(zelle) = zu_bearbeiten {
                let _ = self.ivars().eintraege.zelle_beginnen(zelle);
            }
            return meldung;
        }
        let stelle = stelle.or_else(|| self.ivars().eintraege.gewaehlte_stelle());
        let (meldung, neustand) =
            handlung_rechnen(self.ivars().modell.borrow().stand(), art, handlung, stelle);
        let auswahl = neustand.as_ref().and_then(|neustand| neustand.auswahl);
        if let Some(neustand) = neustand {
            self.umbau_anwenden(neustand);
        }
        let zu_bearbeiten = match handlung {
            Handlung::Hinzufuegen => auswahl,
            Handlung::Bearbeiten => stelle.filter(|_| {
                meldung == Editormeldung::Eintrag(art, Eintragsantwort::BearbeitungBegonnen)
            }),
            Handlung::Verschieben(_) | Handlung::Loeschen | Handlung::Abhaken => None,
        };
        if let Some(stelle) = zu_bearbeiten {
            let _ = self.ivars().eintraege.bearbeitung_beginnen(stelle);
        }
        meldung
    }

    /// Zeigt die Flaeche, die zur Form des Editors gehoert, und uebergibt den
    /// Ersthelfer, wenn die bisherige ihn haelt.
    ///
    /// **Gerufen allein bei einem Wechsel von Datei oder Ansicht**: nach einem
    /// gelungenen Oeffnen ([`Self::ladeausgang_einziehen`],
    /// [`Self::zurueckgehaltenes_uebernehmen`]), nach dem Aufgeben der Datei
    /// ([`Self::schliessen`]) und nach [`Self::ansicht_umschalten`]. **Nie aus
    /// [`Self::stand_erneuern`]**, das bei jedem Umbau und jedem `cmd+z` laeuft,
    /// also auch mitten in einem Rueckgaengig-Block; ein `makeFirstResponder:`
    /// von dort landete mitten in einem anderen. Eine Quelltextprobe haelt
    /// die Ruempfe von `stand_erneuern`, `text_zurueckschreiben`,
    /// `umbau_anwenden`, `darstellung_nachziehen` und `tabelle_nachziehen`
    /// frei von beiden Aufrufen.
    ///
    /// **Das Schliessen steht dabei, obwohl es keine Datei laedt**: es wechselt
    /// den Dateityp auf den einer leeren Flaeche, und ohne den Ruf bliebe eine
    /// Tabelle ohne Datei stehen, deren Form das Modell schon als Text meldet.
    ///
    /// Welche Schritte in welcher Reihenfolge, sagt [`tauschschritte`]; hier
    /// steht allein ihre Ausfuehrung. Die gezeigte Flaeche wird **vor** den
    /// Schritten umgestellt, damit [`Self::fokusziel`] schon die neue nennt,
    /// wenn die Uebergabe des Ersthelfers den Melder des Hauptfensters ausloest
    /// und der Anwendungsdelegierte nachfragt.
    ///
    /// **Lehnt AppKit die Uebergabe ab**, wird trotzdem ausgeblendet: eine
    /// `NSTextView` und eine `NSTableView` geben den Rang ohne Rueckfrage ab,
    /// solange keine Zelle bearbeitet wird, und eine laufende Zelle haben die
    /// Rufer vorher beendet — [`Self::ansicht_umschalten`] und
    /// [`Self::datei_oeffnen`] uebernehmend ueber [`Self::zelle_uebernehmen`],
    /// [`Self::schliessen`] verwerfend. Eine abgewiesene Zelle haelt die ersten
    /// beiden an, bevor es hierher kommt.
    ///
    /// **Die Schaltflaechenreihe des Protokolls wird hier nachgefuehrt, vor
    /// der Frage nach dem Tausch** ([`Self::protokollknoepfe_nachfuehren`]):
    /// ob sie steht, haengt an Form und Datei, und beide wechseln allein an
    /// den Stellen, die hierher fuehren. Ein Wechsel zwischen einem Protokoll
    /// und einer anderen Textdatei tauscht keine Flaeche und kaeme hinter der
    /// leeren Schrittliste nicht mehr an.
    fn flaeche_waehlen(&self) {
        self.protokollknoepfe_nachfuehren();
        let schritte = self.tausch_planen();
        if schritte.is_empty() {
            return;
        }
        self.ivars().gezeigt.set(flaeche_der_form(self.form()));
        let fenster = self.ivars().bereich.window();
        tausch_ausfuehren(
            &schritte,
            |flaeche| self.flaechenrolle(flaeche),
            |flaeche| {
                if let Some(fenster) = fenster.as_deref() {
                    // Die Antwort faellt; warum, steht im Doc-Kommentar unter
                    // „Lehnt AppKit die Uebergabe ab".
                    let _ = fenster.makeFirstResponder(Some(self.ansicht_der_flaeche(flaeche)));
                }
            },
        );
    }

    /// Die Schritte, die [`Self::flaeche_waehlen`] jetzt ausfuehren wuerde.
    ///
    /// Stimmen gezeigte und gewuenschte Flaeche ueberein, ist die Antwort die
    /// leere Liste, und das Fenster wird gar nicht erst gefragt; so ist es nach
    /// jedem Tausch, und ein zweiter Ruf tut nichts. Sonst entscheidet allein,
    /// ob der Ersthelfer in der Rolle der alten Flaeche liegt, und die
    /// Reihenfolge legt [`tauschschritte`] fest.
    fn tausch_planen(&self) -> Vec<Tauschschritt> {
        let gezeigt = self.ivars().gezeigt.get();
        let gewuenscht = flaeche_der_form(self.form());
        if gezeigt == gewuenscht {
            return Vec::new();
        }
        let alte = self.flaechenrolle(gezeigt);
        let haelt = self
            .ivars()
            .bereich
            .window()
            .and_then(|fenster| fenster.firstResponder())
            .is_some_and(|ersthelfer| {
                ersthelfer
                    .downcast_ref::<NSView>()
                    .is_some_and(|ansicht| ansicht.isDescendantOf(alte))
            });
        tauschschritte(gezeigt, gewuenscht, haelt)
    }

    /// Die Rolle, die eine Flaeche traegt: sie wird ein- und ausgeblendet.
    fn flaechenrolle(&self, flaeche: Flaeche) -> &NSView {
        match flaeche {
            Flaeche::Textflaeche => &self.ivars().textrolle,
            Flaeche::Tabelle => self.ivars().eintraege.rolle(),
            Flaeche::Quicknote => self.quicknote().rolle(),
        }
    }

    /// Die Ansicht einer Flaeche, die den Ersthelfer nimmt.
    fn ansicht_der_flaeche(&self, flaeche: Flaeche) -> &NSView {
        match flaeche {
            Flaeche::Textflaeche => &self.ivars().text,
            Flaeche::Tabelle => self.ivars().eintraege.tabelle(),
            Flaeche::Quicknote => self.quicknote().textflaeche(),
        }
    }

    /// Leitet die Zeilen der Tabelle aus dem gehaltenen Stand neu ab.
    ///
    /// Gerufen nach jeder Aenderung des Standes: aus [`Self::stand_erneuern`]
    /// und aus [`Self::text_zurueckschreiben`]. Das zweite ist der Weg, auf dem
    /// ein `cmd+z` einer Tipp-Handlung ankommt — die Textflaeche nimmt es
    /// zurueck, auch wenn sie ausgeblendet ist, und meldet es ueber
    /// `textDidChange:` —, und ohne diesen Ruf zeigte die Tabelle danach den
    /// Stand vor dem Rueckgaengig. Fuer jede andere Datei als `tasks.txt` und
    /// `secrets.txt` kommt die leere Aufgabenliste an, und
    /// [`Eintragsansicht::zeilen_zeigen`] tut dann nichts, solange die Tabelle
    /// schon Aufgaben zeigt.
    fn tabelle_nachziehen(&self) {
        // Eine CSV- oder TSV-Datei: ihre Sicht allein bei gezeigter Tabelle,
        // sonst nichts, auch keine leere Aufgabenliste; die Tabelle ist dann
        // ausgeblendet und zieht beim naechsten Wechsel in sie nach (E9).
        if self.ivars().modell.borrow().trenntext().is_some() {
            if let Some(sicht) = self.trenntextsicht_zum_nachzug() {
                self.ivars().eintraege.zeilen_zeigen(sicht);
            }
            return;
        }
        let zeilen = {
            let modell = self.ivars().modell.borrow();
            match modell.typ() {
                Dateityp::Eintraege(Sonderdatei::Aufgaben) => {
                    Zeilen::Aufgaben(eintragsansicht::aufgabenzeilen(modell.stand()))
                }
                Dateityp::Eintraege(Sonderdatei::Geheimnisse) => {
                    Zeilen::Geheimnisse(eintragsansicht::geheimniszeilen(modell.stand()))
                }
                Dateityp::Markdown | Dateityp::Sonstiges => Zeilen::Aufgaben(Vec::new()),
            }
        };
        self.ivars().eintraege.zeilen_zeigen(zeilen);
    }

    /// Nimmt eine eben eingetroffene Datei als CSV oder TSV auf, falls sie
    /// eine ist (Schritt 3 des Plans der CSV-Tabelle), und sagt, was die
    /// Statuszeile darueber meldet.
    ///
    /// **Gerufen allein, wenn eine Datei eintrifft**, vor dem Einsetzen ihres
    /// Standes: aus [`Self::ladeausgang_einziehen`] und
    /// [`Self::zurueckgehaltenes_uebernehmen`]. Der Dialekt entsteht hier nach
    /// der Regel des Kerns und gilt fuer diese Datei (E2); laesst sie sich
    /// nicht als Tabelle zeigen, steht die Ansicht danach auf Roh
    /// ([`Self::tabellenform_pruefen`]) und die Antwort nennt den Grund, sonst
    /// das Trennzeichen. Fuer jede andere Datei faellt die Lage, und die
    /// Antwort ist `None`.
    #[must_use = "die Antwort ist der Satz der Statuszeile ueber die geoeffnete CSV"]
    fn trenntext_vorbereiten(&self) -> Option<Editormeldung> {
        let pfad = self.ivars().modell.borrow().pfad().map(Path::to_path_buf);
        let dieselbe_datei = *self.ivars().trenntextpfad.borrow() == pfad;
        let bisher = self
            .ivars()
            .trenntext
            .borrow()
            .as_ref()
            .map(|lage| lage.dialekt);
        let dialekt = {
            let modell = self.ivars().modell.borrow();
            modell
                .trenntext()
                .map(|art| dialekt_beim_eintreffen(art, modell.stand(), dieselbe_datei, bisher))
        };
        let Some(dialekt) = dialekt else {
            *self.ivars().trenntext.borrow_mut() = None;
            *self.ivars().trenntextpfad.borrow_mut() = None;
            return None;
        };
        // Eine andere Datei ist eine neue, auch wenn die Tabelle eben eine
        // andere CSV zeigte: ihre Spalten entstehen mit Anfangsbreiten, und die
        // Auswahl beginnt bei A1. Ein Neuladen derselben Datei behaelt beides,
        // und ein gewechseltes Trennzeichen dazu (`dialekt_beim_eintreffen`).
        if !dieselbe_datei {
            self.ivars().eintraege.neue_datei();
            *self.ivars().trenntextpfad.borrow_mut() = pfad;
        }
        *self.ivars().trenntext.borrow_mut() = Some(Trenntextlage {
            dialekt,
            sicht: None,
            verweigert: false,
        });
        Some(
            self.tabellenform_pruefen()
                .unwrap_or(Editormeldung::Trennzeichen(dialekt)),
        )
    }

    /// Zeigt die gehaltene CSV als Text, wenn der Editor ihre Tabelle zeigen
    /// soll und sie sich nicht zeigen laesst, und nennt den Grund (E3, E9); in
    /// jeder anderen Lage tut sie nichts.
    ///
    /// **Die Ansicht des Modells bleibt dabei stehen**: gesetzt wird allein
    /// das Feld `verweigert` der [`Trenntextlage`], das zur Datei gehoert, und
    /// [`editorform_der_datei`] macht daraus die Textform. Die naechste Datei
    /// steht wieder in der Ansicht, die der Nutzer gewaehlt hat.
    ///
    /// Gerufen, wenn eine Datei eintrifft, und nach dem Ansichtswechsel, also
    /// in beiden Faellen, bevor Darstellung und Flaeche nachziehen. Die
    /// gebildete Sicht bleibt fuer den Nachzug danach stehen und wird nicht ein
    /// zweites Mal zerlegt.
    fn tabellenform_pruefen(&self) -> Option<Editormeldung> {
        if self.form() != Editorform::Trenntext {
            return None;
        }
        let verweigerung = tabellenform_verweigert(self.trenntextsicht()?.index())?;
        if let Some(lage) = self.ivars().trenntext.borrow_mut().as_mut() {
            lage.verweigert = true;
        }
        Some(Editormeldung::TabellenformVerweigert(verweigerung))
    }

    /// Die Sicht auf den gehaltenen Stand einer CSV- oder TSV-Datei, gebildet
    /// oder aus dem Zwischenspeicher ([`trenntextsicht_fuer`]); `None` fuer
    /// jede andere Datei.
    ///
    /// **Ohne Rueckfrage an die Form**: die Handlungen und die Zellen fragen
    /// hier, auch die Rohansicht beim Anhaengen einer Zeile. Der Nachzug der
    /// Tabelle fragt dagegen ueber [`sicht_zum_nachzug`], damit beim Tippen
    /// in der Rohansicht nichts zerlegt wird.
    fn trenntextsicht(&self) -> Option<Trenntextsicht> {
        let modell = self.ivars().modell.borrow();
        let mut lage = self.ivars().trenntext.borrow_mut();
        lage.as_mut().map(|lage| {
            trenntextsicht_fuer(modell.stand(), lage, &self.ivars().trenntextgeneration)
        })
    }

    /// Die Sicht, die der Nachzug der Tabelle zeigt, nach
    /// [`sicht_zum_nachzug`]: allein bei gezeigter Tabelle einer CSV (E9).
    ///
    /// Eine eigene Methode, damit [`Self::tabelle_nachziehen`] nichts
    /// schreibend leiht; geschrieben wird hier allein der Zwischenspeicher der
    /// Sicht und nie der Stand.
    fn trenntextsicht_zum_nachzug(&self) -> Option<Trenntextsicht> {
        let form = self.form();
        let modell = self.ivars().modell.borrow();
        let mut lage = self.ivars().trenntext.borrow_mut();
        lage.as_mut().and_then(|lage| {
            sicht_zum_nachzug(
                form,
                modell.stand(),
                lage,
                &self.ivars().trenntextgeneration,
            )
        })
    }

    /// Rechnet eine Handlung an der Tabelle einer CSV auf ihrem Index
    /// ([`trenntext_handlung_rechnen`]); ohne Index antwortet sie wie eine
    /// Handlung ohne Tabelle.
    fn trenntext_handlung(
        &self,
        handlung: Handlung,
        auswahl: Option<&Zellbereich>,
    ) -> (Editormeldung, Option<Trenntextstand>) {
        match self.trenntextsicht() {
            Some(sicht) => {
                trenntext_handlung_rechnen(sicht.text(), sicht.index(), handlung, auswahl)
            }
            None => (
                Editormeldung::Eintrag(Eintragsart::Trenntext, Eintragsantwort::KeineTabelle),
                None,
            ),
        }
    }

    /// Schreibt einen Stand der Tabelle einer CSV ein und waehlt danach den
    /// Bereich, den der Kern nennt (E10).
    ///
    /// **Ueber [`Self::umbau_anwenden`]**, den einen Weg in den Verwalter, und
    /// damit eine Handlung, die ein `cmd+z` ganz zuruecknimmt; der Neustand
    /// traegt die erste Zeile des Bereichs ([`als_neustand`]), und das Rechteck
    /// setzt die Ansicht danach.
    fn trenntext_umbauen(&self, stand: Trenntextstand) {
        let bereich = stand.auswahl.clone();
        self.umbau_anwenden(als_neustand(stand));
        self.ivars().eintraege.bereich_setzen(&bereich);
    }

    /// **Der eine Helfer, durch den jede Handlung allein an der Tabelle einer
    /// CSV geht**: die Befehle aus E14 und das Einfuegen aus E12.
    ///
    /// Zuerst die laufende Zelle, wie in [`Self::handlung_ausfuehren`]: eine
    /// abgewiesene haelt die Handlung an. Dann die Form, dann die Rechnung
    /// ueber [`tabellenhandlung_rechnen`] auf der Rechteckauswahl, dann der
    /// Umbau ueber [`Self::trenntext_umbauen`].
    pub fn tabellenhandlung_ausfuehren(&self, handlung: &Tabellenhandlung) -> Editormeldung {
        if let Zellenausgang::Abgewiesen(meldung) = self.zelle_uebernehmen() {
            return meldung;
        }
        let keine_tabelle =
            Editormeldung::Eintrag(Eintragsart::Trenntext, Eintragsantwort::KeineTabelle);
        if self.form() != Editorform::Trenntext {
            return keine_tabelle;
        }
        let Some(sicht) = self.trenntextsicht() else {
            return keine_tabelle;
        };
        let auswahl = self.ivars().eintraege.gewaehlter_bereich();
        let (meldung, stand) =
            tabellenhandlung_rechnen(sicht.text(), sicht.index(), handlung, auswahl.as_ref());
        if let Some(stand) = stand {
            self.trenntext_umbauen(stand);
        }
        meldung
    }

    /// „Trennzeichen wechseln“ (E2, E14): die gehaltene `.csv` wird reihum mit
    /// Komma, Semikolon und Tabulator gelesen, **ohne dass ein Byte sich
    /// aendert**, und die Statuszeile nennt das neue Trennzeichen.
    ///
    /// Zuerst die laufende Zelle, wie bei jeder Tabellenhandlung. Der Wechsel
    /// gilt fuer die geoeffnete Datei und wird nicht gemerkt; die naechste
    /// Datei waehlt ihr Trennzeichen wieder nach der Regel des Kerns. Die
    /// Spalten meinen danach anderes und entstehen mit Anfangsbreiten neu.
    /// Laesst sich die Datei im neuen Dialekt nicht als Tabelle zeigen, steht
    /// sie danach in der Rohansicht, und die Antwort nennt den Grund, wie beim
    /// Ansichtswechsel. Eine `.tsv` trennt fest mit dem Tabulator (E1); die
    /// Zulaessigkeit graut den Befehl dort aus, und kommt er doch an, sagt er
    /// das.
    pub fn trennzeichen_wechseln(&self) -> Editormeldung {
        if let Zellenausgang::Abgewiesen(meldung) = self.zelle_uebernehmen() {
            return meldung;
        }
        let art = self.ivars().modell.borrow().trenntext();
        match art {
            Some(trenntext::Art::Csv) => {}
            Some(trenntext::Art::Tsv) => {
                return Editormeldung::Trenntext(Trenntextantwort::TrennzeichenFest);
            }
            None => {
                return Editormeldung::Eintrag(
                    Eintragsart::Trenntext,
                    Eintragsantwort::KeineTabelle,
                );
            }
        }
        let dialekt = self
            .ivars()
            .trenntext
            .borrow_mut()
            .as_mut()
            .map(Trenntextlage::trennzeichen_weiter);
        let Some(dialekt) = dialekt else {
            return Editormeldung::Eintrag(Eintragsart::Trenntext, Eintragsantwort::KeineTabelle);
        };
        self.ivars().eintraege.neue_datei();
        let verweigert = self.tabellenform_pruefen();
        self.darstellung_nachziehen();
        self.tabelle_nachziehen();
        self.flaeche_waehlen();
        verweigert.unwrap_or(Editormeldung::Trennzeichen(dialekt))
    }

    /// Die dritte Station des Faengers im Ereignisabgriff: ein Pfeil oder
    /// `return` an der Tabelle einer CSV, die gerade der Ersthelfer ist (E10,
    /// E16); `true`, wenn er hier beantwortet ist.
    ///
    /// **Gefragt wird die Naemlichkeit des Ersthelfers**, wie bei den eigenen
    /// Textflaechen: ist er die Tabelle selbst, laeuft keine Zelle (deren
    /// Feldeditor waere der Ersthelfer), kein Blatt steht davor (dessen Panel
    /// waere das Schluesselfenster), und der Fokus steht im Editor. In jeder
    /// anderen Lage und Form geht der Tastendruck in den Nachschlag wie
    /// bisher.
    #[must_use = "true heisst, der Tastendruck ist verbraucht"]
    pub fn tabellentaste_fangen(
        &self,
        ersthelfer: &NSResponder,
        taste: eintragsansicht::Tabellentaste,
    ) -> bool {
        let tabelle: &NSResponder = self.ivars().eintraege.tabelle();
        if self.form() != Editorform::Trenntext || !std::ptr::eq(ersthelfer, tabelle) {
            return false;
        }
        self.ivars().eintraege.tabellentaste_ausfuehren(taste);
        true
    }

    /// Ob die gehaltene Datei eine `.csv` ist, deren Trennzeichen sich
    /// wechseln laesst; der Wert von `Lage::csv`.
    ///
    /// Gelesen an der Art, die das Modell beim Laden aus dem Namen genommen
    /// hat; die Frage stellt keinen Systemaufruf.
    #[must_use]
    pub fn haelt_csv(&self) -> bool {
        self.ivars().modell.borrow().trenntext() == Some(trenntext::Art::Csv)
    }

    /// Ob der Editor eine Datei haelt (C1, C2).
    ///
    /// Der Fokusbefehl aus C1 fragt danach: einen ausgeblendeten Editor ohne
    /// Datei holt er nicht hervor. Die Frage geht an das Modell und wird hier
    /// nicht aus der Textflaeche beantwortet — ein leerer Text ist keine
    /// fehlende Datei.
    #[must_use]
    pub fn haelt_datei(&self) -> bool {
        self.ivars().modell.borrow().haelt_datei()
    }

    /// Ob der Editor Aenderungen haelt, die nicht in der Datei stehen (C4).
    ///
    /// Die Frage der drei Anlaesse aus C4: der Anwendungsdelegierte stellt sie,
    /// bevor er einen Anlass ausfuehrt, der den Stand verloere. Sie geht an das
    /// Modell und wird hier nicht aus der Textflaeche beantwortet.
    #[must_use]
    pub fn hat_ungesicherten_stand(&self) -> bool {
        self.ivars().modell.borrow().hat_ungesicherten_stand()
    }

    /// Die Datei, die der Editor haelt, falls er eine haelt (C11).
    ///
    /// Der Fenstertitel fragt danach: steht der Fokus im Editor, zeigt der
    /// Titel den vollen Pfad dieser Datei, auch dann, wenn das aktive
    /// Dateifenster einen anderen Ordner zeigt. Die Frage geht wie
    /// [`Self::haelt_datei`] an das Modell und wird hier nicht ein zweites Mal
    /// beantwortet.
    ///
    /// Der Pfad wird abgeschrieben und nicht ausgeliehen: die Ausleihe des
    /// Modells endet mit dieser Zeile, und der Aufrufer traegt den Wert durch
    /// AppKit-Aufrufe, die hierher zuruecklaufen koennen.
    #[must_use]
    pub fn pfad(&self) -> Option<PathBuf> {
        self.ivars().modell.borrow().pfad().map(Path::to_path_buf)
    }

    /// Die Datei, die der Editor **zeigt**; `None` bei offener Quicknote,
    /// sonst [`Self::pfad`] (Entscheidung 9 des Plans der Quicknote).
    ///
    /// Teilen und „Ordner der Datei zeigen" fragen hiernach und sehen damit
    /// nicht durch die Quicknote auf die Datei darunter. [`Self::pfad`] bleibt
    /// die gehaltene Datei und bedient weiter Sitzung, Dateisystemwache und
    /// Nachfrage.
    #[must_use]
    pub fn angezeigter_pfad(&self) -> Option<PathBuf> {
        if self.quicknote_offen() {
            return None;
        }
        self.pfad()
    }

    /// Der Satz ueber eine fremde Aenderung, einmal je Aenderung (C4).
    ///
    /// **Verglichen wird im Modell und hier nicht ein zweites Mal.** Diese
    /// Funktion reicht die Frage hinein und den Satz heraus; wann er kommt und
    /// warum nur einmal, steht an [`Editormodell::fremdaenderung_melden`].
    ///
    /// Die Flaeche wird dabei nicht angefasst. Was der Nutzer getippt hat,
    /// bleibt stehen: C4 sagt zu, ihn zu **unterrichten**, und nicht, ihm seinen
    /// Stand wegzunehmen.
    #[must_use = "die Meldung ueber die Fremdaenderung geht nur ueber diese Antwort nach oben"]
    pub fn fremdaenderung_melden(&self) -> Option<String> {
        self.ivars().modell.borrow_mut().fremdaenderung_melden()
    }

    /// Nimmt die genannte Datei auf und zeigt ihren Stand (C2).
    ///
    /// **Der eine Weg, auf dem eine Datei in den Editor kommt.** Beide
    /// Einstiege aus C2 gehen ueber ihn und legen damit dieselbe Pruefung an,
    /// wie es das neunte Abnahmekriterium von C2 verlangt; der Sprung auf eine
    /// Textmarke aus C6 kommt spaeter dazu.
    ///
    /// **Sie kehrt sofort zurueck und nennt keinen Ausgang.** Gelesen und
    /// geprueft wird auf dem Arbeitsfaden des Modells, und die Antwort holt
    /// [`Self::einziehen`] ab; wer wissen will, wie es ausgegangen ist, haengt
    /// sich ueber [`Self::melder_setzen`] ein. Steht der Ausgang schon fest,
    /// weil der Editor die Datei bereits haelt, geht er durch dieselbe Senke,
    /// nur eben sofort.
    ///
    /// **Was der Nutzer davon sieht:** F4 auf eine grosse Datei blendet den
    /// Editor nicht sogleich ein, sondern erst, wenn sie gelesen ist. Das ist
    /// die Reihenfolge, die das elfte Abnahmekriterium von C2 verlangt — erst
    /// die Pruefung, dann die Flaeche —, und sie bleibt mit dem Arbeitsfaden
    /// erhalten, weil auch die Pruefung dort laeuft. Der Gegenwert steht in
    /// S24: waehrend des Lesens bleiben die beiden Dateifenster bedienbar.
    ///
    /// Entschieden wird nichts hier: die Pruefung steht in
    /// `krk_core::text::datei::oeffnen` und ist ueber [`Editormodell::oeffnen`]
    /// erreichbar. Bei [`Ladeausgang::Abgewiesen`] bleibt der bisherige Stand
    /// vollstaendig stehen, und der Grund geht als Wert nach oben; wohin er
    /// dort kommt, weiss diese Datei nicht (siehe den Modulkopf).
    ///
    /// **Die Herkunft ist Pflicht und kommt mit dem Ausgang zurueck.** Wer
    /// oeffnet, sagt, ob ein Befehl des Nutzers oder die Wiederherstellung der
    /// Sitzung es verlangt hat; der Wert geht unveraendert durch den
    /// [`Ausgangsmelder`] an den Empfaenger des Ausgangs. Damit gibt es keinen
    /// Weg in den Editor, der die Angabe schuldig bleibt — auch keinen von
    /// ausserhalb des Anwendungsdelegierten, und das ist der Unterschied zum
    /// Stand vom 260810-1028. Wo sie bis zum Ausgang liegt und warum das keine
    /// Marke neben der Kette ist, steht an [`EditorIvars::herkunft`].
    ///
    /// # `secrets.txt` geht erst ueber das PIN-Blatt
    ///
    /// **Hier und nicht beim Anwendungsdelegierten**, weil diese Funktion die
    /// eine ist, durch die jedes Oeffnen geht (Schritt 5.4b der
    /// krkhome-Arbeit, C7.10): nach der Zelle und vor dem Ladeauftrag fragt sie
    /// die Erkennung nach der Sonderdatei, und [`oeffnungsweg`] entscheidet.
    /// Auf einen Befehl hin meldet sie den PIN-Bedarf als
    /// [`Ladeausgang::PinVerlangt`], in der Form, die die Dateigroesse
    /// verlangt, und erteilt keinen Ladeauftrag; die PIN kommt ueber
    /// [`Self::geheimnisse_oeffnen`] zurueck. Aus der Sitzung geschieht
    /// nichts, und kein Blatt geht auf: die Sitzung nennt die Datei nie, und
    /// eine aeltere, die es tut, filtert schon der Delegierte (Schritt 5.3).
    ///
    /// **Die Erkennung ist die genaue**
    /// (`krk_core::heimordner::Heimordner::sonderdatei_genau`): fuer eine Datei
    /// namens `secrets.txt` fragt sie ueber die zwei Pfadformen hinaus Geraet
    /// und Inode, damit auch eine dritte Schreibweise des Heimordners ueber das
    /// Blatt geht und nie ohne PIN in den Editor kommt.
    ///
    /// **Die Groesse ist ein `stat(2)` auf dem Faden**
    /// ([`Self::geheimnisgroesse_fragen_lassen`]), einer je Oeffnen dieser einen
    /// Datei und keiner fuer jede andere. Gelesen wird damit nichts; entschieden
    /// wird allein die Form des Blattes, und das Modell entscheidet beim Lesen
    /// noch einmal an den gelesenen Bytes. **Die genaue Erkennung darueber steht
    /// weiter auf dem Hauptfaden**, und fuer eine dritte Schreibweise ist sie ein
    /// `stat(2)` dort, wie beim Sichern; das ist ein benannter Rest in
    /// `.claude/rules/coding-was-man-nicht-sieht.md`.
    pub fn datei_oeffnen(&self, pfad: &Path, herkunft: Oeffnungsherkunft) {
        // Jedes Oeffnen ueberholt eine Frage, die noch nach der Groesse laeuft.
        self.oeffnung_ueberholen();
        // Erst die laufende Zelle, dann der Wechsel: ein Oeffnen nach einer
        // abgewiesenen Zelle naehme ihr den getippten Text. Die Herkunft wird
        // trotzdem vor dem Melden gesetzt, weil `melden` sie liest.
        let zelle = self.zelle_uebernehmen();
        self.ivars().herkunft.set(herkunft);
        if let Zellenausgang::Abgewiesen(meldung) = zelle {
            self.melden(Ladeausgang::ZelleAbgewiesen(meldung.text()));
            return;
        }
        // Eine Datei kommt herein, also zeigt der Editor sie und nicht die
        // Quicknote (Schritt 6 des Plans der Quicknote). `let _ =`: Rand und
        // Fokus stellt hier niemand zurueck, weil der Befehl, der oeffnet, den
        // Fokus selbst setzt und der Rand ohnehin den Editor zeigt.
        let _ = self.quicknote_verlassen();
        // Die genaue Frage, damit `secrets.txt` auch unter einer dritten
        // Schreibweise ueber das Blatt geht; ein `stat(2)` allein fuer diesen
        // Namen, siehe `Heimordner::sonderdatei_genau`.
        let sonderdatei =
            heimgriff::lesen(&self.ivars().heim).and_then(|heim| heim.sonderdatei_genau(pfad));
        let haelt_bereits = self.ivars().modell.borrow().haelt_bereits(pfad);
        match oeffnungsweg(herkunft, sonderdatei, haelt_bereits) {
            Oeffnungsweg::Laden => {}
            Oeffnungsweg::Unterlassen => return,
            Oeffnungsweg::PinErfragen => {
                // Der letzte Befehl des Nutzers gilt dieser Datei; ein Lesen,
                // das noch laeuft, gehoert niemandem mehr und kaeme sonst
                // hinter dem Blatt an.
                self.ivars().modell.borrow_mut().laden_aufgeben();
                self.geheimnisgroesse_fragen_lassen(pfad);
                return;
            }
        }
        // Fuer jede andere Datei der gewoehnliche Weg, und fuer die schon
        // gehaltene `secrets.txt` die Abkuerzung `SchonOffen`, denn ihr Schluessel
        // gilt, solange die Datei offen ist.
        self.ladeauftrag_erteilen(pfad, None);
    }

    /// Erteilt den einen Ladeauftrag eines Oeffnens und startet den Takt, falls
    /// gelesen wird.
    fn ladeauftrag_erteilen(&self, pfad: &Path, mittel: Option<Oeffnungsmittel>) {
        let sofort = self.ivars().modell.borrow_mut().oeffnen(pfad, mittel);
        match sofort {
            Some(ausgang) => self.melden(ausgang),
            None => self.takt_starten(),
        }
    }

    /// Ueberholt eine Frage nach der Groesse von `secrets.txt`, die noch laeuft.
    fn oeffnung_ueberholen(&self) {
        let nummer = &self.ivars().oeffnungsnummer;
        nummer.set(nummer.get() + 1);
        // Damit faellt auch der Satz, dass sie auf die Platte wartet, wenn keine
        // neue Frage folgt.
        nebenfaden::nachsehen_lassen(self.mtm());
    }

    /// Der Stand, gegen den die Antwort auf die Groesse gilt ([`Oeffnungsstand`]).
    /// Fragt allein das Modell.
    fn oeffnungsstand(&self) -> Oeffnungsstand {
        Oeffnungsstand {
            nummer: self.ivars().oeffnungsnummer.get(),
            gehalten: self.ivars().modell.borrow().pfad().map(Path::to_path_buf),
            quicknote: self.quicknote_offen(),
        }
    }

    /// Fragt auf dem Faden [`PLATTENFRAGE`] nach der Groesse von `secrets.txt`;
    /// die Antwort zieht [`Self::geheimnisgroesse_einziehen`] ein (Defekt
    /// `261104-2000-geraeteaufzaehlung-f2-und-secrets-fragen-die-platte-weiter-auf-dem-hauptfaden.md`).
    ///
    /// Die Datei kann auf einer Freigabe liegen, seit sich der Notizordner dorthin
    /// legen laesst. Ohne Antwort oeffnet sich nichts, nach einer Frist sagt die
    /// Statuszeile, dass gewartet wird ([`crate::plattenwarte`]), und auch ein
    /// weiteres F4 auf sie startet einen weiteren Faden; **eine Obergrenze dafuer
    /// gibt es nicht**. Der Nutzer arbeitet solange mit dem weiter, was der Editor
    /// haelt.
    ///
    /// **Ohne Faden oder nach einer Panik gilt die Groesse als unbekannt**, wie
    /// nach einem gescheiterten `stat(2)`; das Blatt und das Modell entscheiden
    /// damit wie bisher ([`geheimnisweg`]).
    fn geheimnisgroesse_fragen_lassen(&self, pfad: &Path) {
        let gefragt = pfad.to_path_buf();
        let rueckweg = MainThreadBound::new(
            (
                Weak::from_retained(&self.retain()),
                pfad.to_path_buf(),
                self.oeffnungsstand(),
            ),
            self.mtm(),
        );
        let fuer_die_geltung = (Weak::from_retained(&self.retain()), self.oeffnungsstand());
        nebenfaden::befehl_fragen_lassen(
            self.mtm(),
            Plattenbefehl::Geheimnis,
            move |_mtm| {
                let (editor, gefragt) = &fuer_die_geltung;
                editor
                    .load()
                    .is_some_and(|editor| geheimnisgroesse_gilt(gefragt, &editor.oeffnungsstand()))
            },
            PLATTENFRAGE,
            move || std::fs::metadata(&gefragt).ok().map(|daten| daten.len()),
            |_fehler| None,
            move |mtm, groesse| {
                let (editor, pfad, stand) = rueckweg.get(mtm);
                if let Some(editor) = editor.load() {
                    editor.geheimnisgroesse_einziehen(pfad, stand, groesse);
                }
            },
        );
    }

    /// Nimmt die Groesse von `secrets.txt` auf dem Hauptfaden entgegen und
    /// entscheidet, was [`Self::datei_oeffnen`] im Zweig des PIN-Bedarfs tut.
    ///
    /// **Eine ueberholte Antwort faellt ohne ein Wort** ([`Oeffnungsstand`]): der
    /// letzte Befehl des Nutzers gilt inzwischen etwas anderem. Ein Ladeauftrag
    /// und ein Blatt entstehen dann nicht. **Bleibt der Stand gleich, geht das
    /// Blatt auch spaet noch auf**, wenn der Nutzer im Dateifenster weitergegangen
    /// ist und dort nichts getan hat, was der Editor sieht; ob dann schon ein
    /// anderes Blatt steht, fragt `pin_erfragen` im Delegierten.
    fn geheimnisgroesse_einziehen(
        &self,
        pfad: &Path,
        gefragt: &Oeffnungsstand,
        groesse: Option<u64>,
    ) {
        if !geheimnisgroesse_gilt(gefragt, &self.oeffnungsstand()) {
            return;
        }
        // Ein gemerkter Schluessel oeffnet ohne Blatt, ausser an einer
        // leeren Datei (Entscheidungen 3 und 6 des Plans der sechs
        // Felder); gefragt wird er erst hier, damit ein Oeffnen ohne
        // `secrets.txt` den Merker nicht beruehrt.
        let gemerkt = tresorweg::gemerkter_schluessel(&self.ivars().merker);
        match geheimnisweg(groesse, gemerkt) {
            Geheimnisweg::PinErfragen(form) => {
                self.melden(Ladeausgang::PinVerlangt {
                    pfad: pfad.to_path_buf(),
                    form,
                });
            }
            Geheimnisweg::Mittel(gemerkt) => self.ladeauftrag_erteilen(pfad, Some(gemerkt)),
        }
    }

    /// Oeffnet `secrets.txt` mit der PIN aus dem Blatt (Schritt 5.4b der
    /// krkhome-Arbeit).
    ///
    /// **Der Rueckweg des PIN-Blattes und nichts daneben.** Derselbe Ladeauftrag
    /// und derselbe Takt wie bei [`Self::datei_oeffnen`]; das Modell liest und
    /// leitet auf dem Arbeitsfaden ab, und der Ausgang geht durch dieselbe
    /// Senke. Eine falsche PIN kommt als [`Ladeausgang::Abgewiesen`] mit dem
    /// einen Satz fuer PIN und veraenderte Datei an, und das Blatt geht nicht
    /// wieder auf: der Nutzer oeffnet neu, wie der Spec es beschreibt.
    ///
    /// **Die Herkunft ist hier immer ein Befehl**: eine PIN gibt es nur aus
    /// dem Blatt, und das Blatt nur auf einen Befehl hin. Gesetzt wird sie
    /// trotzdem ausdruecklich, damit kein dazwischenliegendes Oeffnen seine
    /// Herkunft an diesen Ausgang vererbt.
    ///
    /// Eine laufende Zelle gibt es hier nicht mehr: [`Self::datei_oeffnen`]
    /// hat sie vor der Frage nach der PIN uebernommen, und solange das Blatt
    /// steht, bearbeitet niemand eine.
    pub fn geheimnisse_oeffnen(&self, pfad: &Path, pin: Pin) {
        self.oeffnung_ueberholen();
        self.ivars().herkunft.set(Oeffnungsherkunft::Befehl);
        let sofort = self
            .ivars()
            .modell
            .borrow_mut()
            .oeffnen(pfad, Some(Oeffnungsmittel::Pin(pin)));
        match sofort {
            Some(ausgang) => self.melden(ausgang),
            None => self.takt_starten(),
        }
    }

    /// Warum ein Schreibgang neben dem Editor jetzt nicht an `secrets.txt`
    /// schreiben darf; die Antwort steht bei
    /// [`Editormodell::schreibgang_gesperrt`].
    #[must_use]
    pub fn schreibgang_gesperrt(&self) -> Option<Schreibgangsperre> {
        self.ivars().modell.borrow().schreibgang_gesperrt()
    }

    /// Ob sich die PIN der gehaltenen Datei aendern laesst (Schritt 5.4b,
    /// gelesen seit 5.5 von der Zulaessigkeit); die Antwort steht bei
    /// [`Editormodell::pin_aenderbar`].
    #[must_use]
    pub fn pin_aenderbar(&self) -> bool {
        self.ivars().modell.borrow().pin_aenderbar()
    }

    /// „PIN ändern", vor dem Blatt (C7.15, Schritt 5.5 der krkhome-Arbeit).
    ///
    /// **Als erstes die laufende Zelle**, wie vor jedem anderen Weg, der den
    /// Stand liest: ihr getippter Text steht bis dahin allein im Feldeditor,
    /// und das Blatt nimmt dem Fenster den Ersthelfer. Eine abgewiesene Zelle
    /// haelt den Befehl an, mit ihrer Meldung. Dann fragt das Modell, ob sich
    /// die PIN jetzt aendern liesse ([`Editormodell::pin_aenderung_pruefen`]),
    /// damit der Nutzer nicht drei PINs tippt, um dann zu erfahren, dass sich
    /// die Datei aussen geaendert hat. `Ok` heisst: das Blatt darf aufgehen.
    #[must_use = "ein Err traegt den Grund, aus dem kein Blatt aufgeht"]
    pub fn pin_aendern(&self) -> Result<(), Editormeldung> {
        if let Zellenausgang::Abgewiesen(meldung) = self.zelle_uebernehmen() {
            return Err(meldung);
        }
        self.ivars()
            .modell
            .borrow()
            .pin_aenderung_pruefen()
            .map_err(|grund| Editormeldung::PinNichtGeaendert { grund })
    }

    /// „PIN ändern", nach dem Blatt: beginnt den Wechsel mit alter und neuer
    /// PIN (Schritt 5.5).
    ///
    /// Das Modell vergleicht die alte PIN und startet die Ableitung auf ihrem
    /// Faden; der Einzugstakt holt den Ausgang ab, wie beim Laden, und gibt
    /// ihn ueber die Meldungssenke weiter ([`Self::pinwechsel_einziehen`]).
    /// `Some` traegt den Grund, aus dem der Wechsel gar nicht erst begonnen
    /// hat; `None` heisst, er laeuft, und seine Antwort kommt.
    #[must_use = "ein Some traegt den Grund, aus dem die PIN bleibt"]
    pub fn pin_wechsel_starten(&self, alte: Pin, neue: Pin) -> Option<Editormeldung> {
        let begonnen = self.ivars().modell.borrow_mut().pin_aendern(alte, neue);
        match begonnen {
            Ok(()) => {
                self.takt_starten();
                None
            }
            Err(grund) => Some(Editormeldung::PinNichtGeaendert { grund }),
        }
    }

    /// Warum an der gehaltenen Datei keine Textmarke entsteht (C7.8 der
    /// krkhome-Arbeit); die Regel steht bei
    /// [`Editormodell::textmarke_verweigert`].
    ///
    /// **Die offene Quicknote geht vor** (Entscheidung 8 des Plans der
    /// Quicknote): sie hat keine Datei, auf die sich eine Marke bezoege, und
    /// die Datei darunter ist nicht zu sehen. Gefragt wird sie vor dem Modell,
    /// damit keine Zeile der unsichtbaren Datei nach `bookmarks.toml` geht.
    /// Diese Stelle bleibt damit die eine Sperre vor dem Lesen einer Zeile,
    /// jetzt mit zwei Gruenden.
    #[must_use]
    pub fn textmarke_verweigert(&self) -> Option<&'static str> {
        if self.quicknote_offen() {
            return Some(text(Text::QuicknoteKeineTextmarken));
        }
        self.ivars().modell.borrow().textmarke_verweigert()
    }

    /// Der Name, unter dem `cmd+d` ein Lesezeichen der Gruppe „Verbindungen“
    /// anlegt, oder der Satz, warum keines entsteht; `None`, wenn der Editor
    /// nicht die Tabelle von `secrets.txt` zeigt (261017).
    ///
    /// **Nur die Tabelle**: in der Rohansicht derselben Datei ist die Form
    /// [`Editorform::Text`], und dort bleibt es bei der Sperre
    /// [`Self::textmarke_verweigert`]; in der Quicknote ebenso. **Nur die
    /// Datei des Notizordners** ([`Self::haelt_notizgeheimnisse`]): der Klick
    /// auf ein Lesezeichen liest sie und keine andere; in der Tabelle jeder
    /// anderen `secrets.txt` kommt ein Satz, und die laufende Zelle bleibt, wie
    /// sie ist. **Dann die
    /// laufende Zelle** ([`Self::zelle_uebernehmen`]): ihr getippter Text steht
    /// bis dahin allein im Feldeditor, und eine abgewiesene haelt den Befehl
    /// mit ihrem Grund an. **Dann der gesicherte Stand**: ein Klick auf das
    /// Lesezeichen liest `secrets.txt` von der Platte, und ein Name, der dort
    /// noch nicht steht, faende er nicht; die Antwort steht bei
    /// [`Editormodell::schreibgang_gesperrt`], derselben Frage, die
    /// „Verbinden…“ stellt, mit einem Satz, der das Lesezeichen nennt. **Dann
    /// die gewaehlte Stelle**, in Stellen gezaehlt
    /// ([`Eintragsansicht::gewaehlte_stelle`]), und die Regel ueber den
    /// Eintrag selbst im Kern
    /// ([`geheimnisse::verbindungsname`]), die allein den Namen herausgibt.
    #[must_use = "ein Err traegt den Grund, aus dem kein Lesezeichen entsteht"]
    pub fn verbindungsname(&self) -> Option<Result<String, String>> {
        if self.form() != Editorform::Geheimnisse {
            return None;
        }
        if !self.haelt_notizgeheimnisse() {
            return Some(Err(text(Text::VerbindungsmarkeNurNotizordner).to_owned()));
        }
        if let Zellenausgang::Abgewiesen(meldung) = self.zelle_uebernehmen() {
            return Some(Err(meldung.text()));
        }
        // Die Ausleihe endet vor der Frage an die Tabelle, wie ueberall in
        // dieser Datei vor einem Ruf in AppKit.
        let gesperrt = self.ivars().modell.borrow().schreibgang_gesperrt();
        if let Some(sperre) = gesperrt {
            let grund = match sperre {
                Schreibgangsperre::Ungesichert | Schreibgangsperre::OhneKopf => {
                    Text::VerbindungsmarkeErstSichern
                }
                Schreibgangsperre::Laedt => Text::VerbindungsmarkeEditorLaedt,
            };
            return Some(Err(text(grund).to_owned()));
        }
        let Some(stelle) = self.ivars().eintraege.gewaehlte_stelle() else {
            return Some(Err(text(Text::VerbindungsmarkeKeineAuswahl).to_owned()));
        };
        let modell = self.ivars().modell.borrow();
        Some(
            geheimnisse::verbindungsname(modell.stand(), stelle)
                .map_err(|hindernis| hindernis.meldung()),
        )
    }

    /// Ob der Editor `secrets.txt` haelt; die Regel steht bei
    /// [`Editormodell::haelt_geheimnisse`].
    ///
    /// **Ein gerade geliehenes Modell zaehlt als geheim.** Gefragt wird aus
    /// dem Tastenabgriff, und eine Antwort, die dort an einer laufenden
    /// Leihe abstuerzte oder im Zweifel „nicht geheim" sagte, waere die
    /// schlechtere von zwei moeglichen Irrungen.
    #[must_use]
    pub fn haelt_geheimnisse(&self) -> bool {
        self.ivars()
            .modell
            .try_borrow()
            .map_or(true, |modell| modell.haelt_geheimnisse())
    }

    /// Ob der Editor die `secrets.txt` des Notizordners haelt; die Regel steht
    /// bei [`Editormodell::haelt_notizgeheimnisse`].
    ///
    /// Allein fuer den Verbindungsweg und den Wechsel des Notizordners. Beide
    /// sind Befehle und fragen nie waehrend einer Leihe des Modells, anders
    /// als der Tastenabgriff hinter [`Self::haelt_geheimnisse`].
    #[must_use]
    pub fn haelt_notizgeheimnisse(&self) -> bool {
        self.ivars().modell.borrow().haelt_notizgeheimnisse()
    }

    /// Schreibt den gehaltenen Stand in die Datei (C4).
    ///
    /// **Geschrieben wird im Modell und hier nicht ein zweites Mal.** Diese
    /// Funktion reicht den Befehl hinein und den Ausgang heraus; die
    /// Sicherungsform, die Stempelpruefung und der atomare Schreibweg stehen in
    /// [`Editormodell::sichern`] und darunter in `krk_core::text::datei`.
    ///
    /// **Was sie beitraegt, ist der Kopf.** Nach einem gelungenen Sichern
    /// meldet das Modell keine Abweichung mehr, und ohne diesen Ruf truege der
    /// Kopf sein Zeichen weiter, obwohl nichts mehr abweicht. Nach einem
    /// gescheiterten bleibt der Kopf, wie er ist, weil auch die Abweichung
    /// bleibt.
    ///
    /// **Der Stand kommt nicht aus der Textflaeche.** Er steht im Modell, weil
    /// `textDidChange:` ihn bei jeder Aenderung dorthin zurueckschreibt (siehe
    /// den Modulkopf). Ihn hier ein zweites Mal aus der Flaeche zu holen waere
    /// der zweite Rueckweg, und der eine bestehende waere damit nicht mehr die
    /// Wahrheit ueber den Stand des Editors.
    ///
    /// Die Ausleihe des Modells endet vor dem Ruf an den Kopf, wie ueberall in
    /// dieser Datei.
    #[must_use = "ein gescheitertes Sichern meldet sich nur ueber diesen Ausgang; fallengelassen glaubt der Nutzer, die Datei stehe auf der Platte"]
    pub fn sichern(&self) -> Sicherungsausgang {
        // Erst die laufende Zelle: ihr getippter Text steht bis dahin allein im
        // Feldeditor und nicht im Stand (C6.7).
        if let Zellenausgang::Abgewiesen(meldung) = self.zelle_uebernehmen() {
            return Sicherungsausgang::ZelleAbgewiesen(meldung.text());
        }
        let ausgang = self.ivars().modell.borrow_mut().sichern();
        if matches!(ausgang, Sicherungsausgang::Gesichert(_)) {
            self.kopf_nachziehen();
        }
        ausgang
    }

    /// Schreibt den gehaltenen Stand ueber eine Datei, die sich von aussen
    /// geaendert hat (C4, Nutzerentscheid vom 261004).
    ///
    /// **Der eine Rueckweg der Antwort „Trotzdem überschreiben“** und sonst
    /// derselbe Zuschnitt wie [`Self::sichern`]: zuerst die laufende Zelle,
    /// dann das Modell ([`Editormodell::ueberschreiben`]), dann der Kopf. Eine
    /// Zelle laeuft hier in aller Regel nicht mehr, denn das Sichern davor hat
    /// sie uebernommen, und solange das Blatt stand, bearbeitete niemand eine;
    /// die Uebernahme steht trotzdem zuerst, weil dieser Weg den Stand liest
    /// (`die_zellenuebernahme_hat_genau_diese_rufer`).
    #[must_use = "ein gescheitertes Ueberschreiben meldet sich nur ueber diesen Ausgang"]
    pub fn ueberschreiben(&self) -> Sicherungsausgang {
        if let Zellenausgang::Abgewiesen(meldung) = self.zelle_uebernehmen() {
            return Sicherungsausgang::ZelleAbgewiesen(meldung.text());
        }
        let ausgang = self.ivars().modell.borrow_mut().ueberschreiben();
        if matches!(ausgang, Sicherungsausgang::Gesichert(_)) {
            self.kopf_nachziehen();
        }
        ausgang
    }

    /// Verwirft den gehaltenen Stand und laedt die Fassung der Platte (C4,
    /// Nutzerentscheid vom 261004).
    ///
    /// **Der eine Rueckweg der Antwort „Neu laden“.** Gelesen wird ueber
    /// [`Editormodell::neu_laden`], also hinter derselben Sperre fuer
    /// `secrets.txt` wie jedes Oeffnen und mit der gehaltenen PIN; der Ausgang
    /// geht durch dieselbe Senke wie jedes Oeffnen ([`Self::melden`]), und bei
    /// [`Ladeausgang::Geoeffnet`] traegt [`Self::einziehen`] den neuen Stand in
    /// die Flaeche. Eine Abweisung laesst den Stand und seine Abweichung
    /// stehen, und ihr Grund geht in die Statuszeile. Die Herkunft ist ein
    /// Befehl, wie bei [`Self::geheimnisse_oeffnen`].
    ///
    /// **Die laufende Zelle wird nicht uebernommen**: ihr Text ist Teil des
    /// Standes, den der Nutzer eben verworfen hat.
    pub fn neu_laden(&self) {
        self.oeffnung_ueberholen();
        self.ivars().herkunft.set(Oeffnungsherkunft::Befehl);
        let sofort = self.ivars().modell.borrow_mut().neu_laden();
        match sofort {
            Some(ausgang) => self.melden(ausgang),
            None => {
                if self.ivars().modell.borrow().laedt_noch() {
                    self.takt_starten();
                }
            }
        }
    }

    /// Nimmt die zurueckgehaltene Datei jetzt auf (C4).
    ///
    /// Der Weg zurueck aus der Nachfrage, wenn der Nutzer mit "sichern" oder
    /// "verwerfen" geantwortet hat. Was danach zu tun ist, ist genau das, was
    /// [`Self::einziehen`] fuer [`Ladeausgang::Geoeffnet`] tut, und deshalb
    /// steht es hier in derselben Form: Stand in die Flaeche, Kopf nachziehen,
    /// Ausgang durch dieselbe Senke. Eine zweite Behandlung desselben Wertes
    /// entsteht damit nicht — der Anwendungsdelegierte sieht `Geoeffnet` und
    /// holt Fokus und Titel nach, ohne diesen Weg vom gewoehnlichen zu
    /// unterscheiden.
    ///
    /// Wartete nichts, geschieht nichts. Der Fall ist im Ablauf nicht
    /// erreichbar, weil allein der Rueckruf der Nachfrage hierher fuehrt;
    /// stillschweigend nichts zu tun ist trotzdem richtig, denn es gibt keine
    /// Datei, ueber die etwas zu melden waere.
    pub fn zurueckgehaltenes_uebernehmen(&self) {
        let ausgang = self
            .ivars()
            .modell
            .borrow_mut()
            .zurueckgehaltenes_uebernehmen();
        let Some(ausgang) = ausgang else {
            return;
        };
        let mut trenntext = None;
        if ausgang == Ladeausgang::Geoeffnet {
            // Wie in `ladeausgang_einziehen`: der Dialekt der Datei vor dem
            // Einsetzen.
            trenntext = self.trenntext_vorbereiten();
            // Ein Dateiwechsel: der Verlauf gehoerte der vorigen Datei.
            self.stand_erneuern(Verlauf::Faellt, Einsatz::Ganz);
            self.flaeche_waehlen();
        }
        self.schluessel_weiterreichen();
        self.melden(ausgang);
        if let Some(meldung) = trenntext {
            self.meldung_melden(meldung);
        }
    }

    /// Laesst die zurueckgehaltene Datei fallen (C4).
    ///
    /// Der Weg zurueck aus der Nachfrage, wenn der Nutzer abgebrochen hat oder
    /// das Sichern gescheitert ist. Die Flaeche wird dabei nicht angefasst: sie
    /// traegt unveraendert den Stand, den der Nutzer behalten wollte.
    pub fn zurueckgehaltenes_fallenlassen(&self) {
        self.ivars()
            .modell
            .borrow_mut()
            .zurueckgehaltenes_fallenlassen();
    }

    /// Gibt die gehaltene Datei auf und leert die Flaeche (C1, C4).
    ///
    /// Gerufen, wenn der Editor geschlossen wird — nach der Nachfrage aus C4,
    /// die dem Anwendungsdelegierten gehoert. Der Stand faellt im Modell, und
    /// die beiden Anzeigen ziehen ueber dieselben zwei Stellen nach wie nach
    /// jedem anderen Wechsel des Gehaltenen.
    pub fn schliessen(&self) {
        // Eine noch laufende Zelle endet verwerfend: gerufen wird erst nach der
        // Frage, die sie schon uebernommen hat, also bleibt hier nur ein Rest
        // zu verwerfen. Ohne diese Zeile beendete der Flaechentausch darunter
        // die Zelle uebernehmend, auf einem Stand, den es nicht mehr gibt.
        self.zelle_verwerfen();
        self.ivars().modell.borrow_mut().schliessen();
        // Ohne Datei gibt es keinen Dialekt und keine Sicht.
        *self.ivars().trenntext.borrow_mut() = None;
        *self.ivars().trenntextpfad.borrow_mut() = None;
        // Die Datei ist aufgegeben, und mit ihr ihr Verlauf. Die dritte der
        // drei Zeilen, die `stand_erneuern` zusammenhaelt, taugt hier
        // besonders: ohne Datei gibt es keine Sprache und nichts einzufaerben,
        // und `darstellung_nachziehen` raeumt die gesetzten Merkmale ab und
        // laesst einen laufenden Einfaerbungsfaden fallen.
        self.stand_erneuern(Verlauf::Faellt, Einsatz::Ganz);
        self.flaeche_waehlen();
    }

    /// Holt die Meldung des Arbeitsfadens ab (C2).
    ///
    /// **Der Vergleich nennt [`Ladeausgang::Geoeffnet`] namentlich und darf
    /// nicht auf "nicht abgewiesen" gelockert werden.** Das ist die Haelfte der
    /// Behebung vom 260809, die in dieser Datei steht: bei
    /// [`Ladeausgang::SchonOffen`] hat das Modell nicht gelesen, und die Flaeche
    /// traegt das, was der Nutzer getippt und noch nicht gesichert hat; ein Ruf
    /// von [`Self::stand_einsetzen`] schriebe den Plattenstand darueber, und
    /// genau so ging die Aenderung des Nutzers verloren
    /// (`issues/260809-2029_*_eine-ungesicherte-aenderung-ist-fort-wenn-die-vorschau-dieselbe-datei-zeigt.md`).
    /// Dass jener Ausgang seit S24 gar nicht mehr hier ankommt, weil das Modell
    /// ihn entscheidet, bevor ein Faden startet, macht die Namensnennung nicht
    /// ueberfluessig: sie ist die Stelle, an der ein spaeter dazukommender
    /// Ausgang auffaellt, statt still mitzulaufen.
    ///
    /// **Der Takt endet, sobald nichts mehr laeuft**, und zwar auf beiden
    /// Wegen: nach einer eingetroffenen Meldung und nach einem Faden, der ohne
    /// Meldung gefallen ist. Der zweite Fall hinterlaesst allein die Zeile auf
    /// der Standardfehlerausgabe, die `Ladevorgang::starten` schreibt; dasselbe
    /// gilt seit der Runde 1 fuer die Vorschau.
    ///
    /// **Ein Takt fuer zwei Arbeitsfaeden.** Seit S33 laeuft neben dem Lesen das
    /// Einfaerben auf einem eigenen Faden, und beide werden hier abgeholt. Ein
    /// zweiter Zeitgeber daneben fragte im selben Sechzigstel dieselbe
    /// Laufschleife ein zweites Mal; er braechte kein Bild frueher, weil in
    /// einem Bild nur einmal gezeichnet wird.
    fn einziehen(&self) {
        self.ladeausgang_einziehen();
        self.einfaerbung_einziehen();
        self.pinwechsel_einziehen();
        self.quicknote_sicherung_einziehen();
        let faeden_ruhen = {
            let modell = self.ivars().modell.borrow();
            !modell.laedt_noch() && !modell.pin_wechselt()
        } && !self.quicknote_sicherung_laeuft();
        if faeden_ruhen && self.ivars().einfaerbung.borrow().is_none() {
            self.takt_beenden();
        }
    }

    /// Holt den Ausgang eines Wechsels der PIN ab (Schritt 5.5) und gibt ihn
    /// an die Meldungssenke.
    ///
    /// **Der dritte Faden am selben Takt**, neben dem Lesen und dem
    /// Einfaerben, und aus demselben Grund kein eigener Zeitgeber. Die
    /// Flaeche wird nicht angefasst: der Stand des Editors bleibt, wie er ist,
    /// umgeschluesselt wird allein die Datei.
    fn pinwechsel_einziehen(&self) {
        let ausgang = self.ivars().modell.borrow_mut().pinwechsel_einziehen();
        // Der neue Schluessel ersetzt den gemerkten, bevor die Meldung geht.
        self.schluessel_weiterreichen();
        let meldung = match ausgang {
            None => return,
            Some(Pinwechselausgang::Geaendert(pfad)) => Editormeldung::PinGeaendert { pfad },
            Some(Pinwechselausgang::Gescheitert(grund)) => {
                Editormeldung::PinNichtGeaendert { grund }
            }
        };
        self.meldung_melden(meldung);
    }

    /// Holt die Meldung des Lesefadens ab (C2).
    fn ladeausgang_einziehen(&self) {
        let eingetroffen = self.ivars().modell.borrow_mut().einziehen();
        let Some(ausgang) = eingetroffen else {
            return;
        };
        let mut trenntext = None;
        if ausgang == Ladeausgang::Geoeffnet {
            // Eine CSV bringt ihren Dialekt mit, und eine, die sich nicht als
            // Tabelle zeigen laesst, stellt die Ansicht vorher auf Roh; beides
            // vor dem Einsetzen, damit Darstellung und Flaeche schon die
            // richtige Form sehen.
            trenntext = self.trenntext_vorbereiten();
            // Die neue Datei kann eine andere Besetzung der Formatansicht
            // verlangen als die vorige: Schrift, Umbruch und Einfaerbung
            // haengen am Dateityp und an der Sprache, die die Kiste kennt.
            // `Faellt`, weil der Verlauf auf den Text der vorigen Datei zeigte.
            // Die Flaeche danach: die neue Datei kann eine andere verlangen.
            self.stand_erneuern(Verlauf::Faellt, Einsatz::Ganz);
            self.flaeche_waehlen();
        }
        self.schluessel_weiterreichen();
        self.melden(ausgang);
        // Nach dem Ausgang, damit der Satz ueber das Trennzeichen der letzte
        // in der Statuszeile ist.
        if let Some(meldung) = trenntext {
            self.meldung_melden(meldung);
        }
    }

    /// Gibt den Ausgang samt seiner Herkunft an die Senke weiter, falls jemand
    /// zuhoert.
    ///
    /// Die Ausleihe steht waehrend des Rufs, wie bei `Hauptfenster::melden`.
    /// Sie ist lesend, und der einzige schreibende Zugriff auf dieselbe Zelle
    /// ist [`Self::melder_setzen`] beim Aufbau; ein Ruf, der ueber AppKit
    /// hierher zuruecklaeuft, nimmt eine zweite Leseausleihe und keine
    /// schreibende.
    ///
    /// **Die Herkunft wird hier gelesen und nicht verbraucht.** Sie gehoert dem
    /// zuletzt begonnenen Oeffnen und gilt bis zum naechsten; der Grund und die
    /// drei Aufrufer dieser Funktion stehen an [`EditorIvars::herkunft`].
    fn melden(&self, ausgang: Ladeausgang) {
        // Ein Ausgang kann die gehaltene Datei geaendert haben, und daran haengt,
        // ob die Frage nach der Groesse von `secrets.txt` noch gilt.
        nebenfaden::nachsehen_lassen(self.mtm());
        let herkunft = self.ivars().herkunft.get();
        let melden = self.ivars().melden.borrow();
        if let Some(melden) = melden.as_ref() {
            melden(ausgang, herkunft);
        }
    }

    /// Haengt den Zeitgeber in die Laufschleife, falls er noch nicht laeuft.
    fn takt_starten(&self) {
        if self.ivars().takt.borrow().is_some() {
            return;
        }
        // SAFETY: `self` ist das Ziel und beantwortet `ladenEinziehen:` mit der
        // erwarteten Signatur. Der Zeitgeber wird unten in die Laufschleife
        // gehaengt; `NSRunLoopCommonModes` ist ein Fremdsymbol von Foundation.
        // Dieselbe Form wie der Einzugstakt der Vorschau.
        let zeitgeber = unsafe {
            let zeitgeber = NSTimer::timerWithTimeInterval_target_selector_userInfo_repeats(
                LADETAKT,
                self,
                sel!(ladenEinziehen:),
                None,
                true,
            );
            NSRunLoop::currentRunLoop().addTimer_forMode(&zeitgeber, NSRunLoopCommonModes);
            zeitgeber
        };
        *self.ivars().takt.borrow_mut() = Some(zeitgeber);
    }

    /// Nimmt den Zeitgeber aus der Laufschleife und loest den Ring auf.
    fn takt_beenden(&self) {
        if let Some(zeitgeber) = self.ivars().takt.borrow_mut().take() {
            zeitgeber.invalidate();
        }
    }

    /// Schreibt zurueck, was der Nutzer in die Flaeche getippt hat (C4).
    ///
    /// **Der Rueckweg**, und die eine Stelle, an der der Stand der Flaeche zum
    /// Stand des Modells wird. Er nimmt den ganzen Text und nicht die geaenderte
    /// Stelle; der Grund und der Preis stehen an [`Editormodell::bearbeiten`],
    /// das ihn dabei durch `krk_core::text::datei::in_gehaltene_form` fuehrt.
    /// Eine `NSTextView` bewahrt eingefuegten Text zeichengetreu auf, also
    /// kommt ein `\r\n` aus einer Windows-Quelle hier an und darf nicht weiter.
    ///
    /// **Hat die Wandlung zugegriffen, wird die Flaeche nachgezogen.** Sie
    /// behielte sonst ihre `\r`, waehrend der Stand sie nicht mehr traegt, und
    /// von der eingefuegten Stelle an zeigte dieselbe Zahl in den beiden Texten
    /// auf Verschiedenes; [`Self::flaeche_richten`] fuehrt aus, was daran
    /// haengt. Der gewoehnliche Anschlag kommt an dieser Zeile vorbei, weil
    /// [`Editormodell::bearbeiten`] dann `false` liefert.
    ///
    /// **Die Abschrift des alten Standes entsteht vor der Wandlung, und nur dann,
    /// wenn sie bevorsteht.** Der Umkehrpunkt braucht den Stand, den das Modell
    /// **vor** dem Einfuegen hielt; danach ist der fort, und `260810-1044` fuehrte
    /// genau das als den Grund, aus dem ein eingefuegtes `\r\n` nicht
    /// zuruecknehmbar war. Gefragt wird mit [`Editormodell::wandelt`],
    /// derselben Bedingung, an der [`Editormodell::bearbeiten`] seine Wandlung
    /// entscheidet (fuer eine CSV oder TSV nie, ihr Stand traegt die
    /// Zeilenenden der Datei), und die
    /// Abschrift entsteht deshalb **nicht** je Tastendruck, sondern nur auf dem
    /// Weg, der die Flaeche ohnehin neu beschreibt. Das ist der Unterschied zu der
    /// Kette, die `260810-0424` als zu teuer fuehrt.
    ///
    /// **Der Punkt selbst entsteht danach und haelt die Abschrift nicht.** Er
    /// braucht beide Staende, um den geaenderten Bereich zu finden, und faengt
    /// deshalb den Augenblick ab, in dem beide vorliegen: der alte als Abschrift,
    /// der neue im Modell. Die Abschrift faellt mit dem Block, der Bereich geht in
    /// den Stapel. Warum nicht der ganze Stand, steht an [`Umkehrpunkt`].
    ///
    /// **Was der zusaetzliche Durchlauf kostet, ist gemessen** (260810, dieses
    /// Geraet, `--release`): 0,017 ms bei 229 kB, 0,13 ms bei 1,8 MB, 1,8 ms bei
    /// 19 MB. Daneben stehen 0,98 / 7,6 / 88 ms fuer das Umschreiben des Textes
    /// aus UTF-16, das jedem Ruf hierher vorausgeht; der Aufpreis liegt bei zwei
    /// Prozent.
    ///
    /// # Der ganze Anschlag kostet, und der Preis ist angenommen
    ///
    /// Gemessen in derselben Reihe, je Anschlag und auf dem Hauptfaden:
    ///
    /// ```text
    ///        Byte   Summe je Anschlag   davon in `string().to_string()`
    ///     229 029             1,02 ms                            96 %
    ///   1 832 232             7,87 ms                            97 %
    ///  19 467 465            91,96 ms                            96 %
    /// ```
    ///
    /// **Der Preis liegt in der ersten Zeile dieser Funktion und nicht in der
    /// Wandlung.** Bei 229 kB ist eine Millisekunde je Anschlag nicht zu
    /// bemerken, bei 1,8 MB bleiben 7,9 ms unter einer Bildlaenge von 16,7 ms,
    /// und an der Editorgrenze von 16 MB stehen rund 75 ms je Anschlag, also
    /// gute vier Bildlaengen: **von einigen Megabyte an stockt das Tippen
    /// sichtbar.**
    ///
    /// **Angenommen, nicht verschwiegen.** Billiger wird es nur mit dem
    /// geaenderten Bereich, den `NSTextStorage` mit jeder Aenderung meldet
    /// (`editedRange`, `changeInLength`), und der verlangt einen Stand, der sich
    /// fortschreibt, statt neu gelesen zu werden — also eine Aenderung an
    /// [`Editormodell::bearbeiten`] und an der einen Normalisierungsstelle in
    /// `krk_core::text::datei`. Der Rueckweg aus der Flaeche haette dann einen
    /// zweiten Eingang und eine zweite Wahrheit darueber, was der gehaltene
    /// Stand ist; genau das schliesst der Modulkopf von
    /// [`crate::editormodell`] aus. Ein billigeres Umschreiben an dieser Stelle
    /// gibt es nicht: `to_string` geht ueber `UTF8String`, und jeder schnellere
    /// Zugriff auf die Zeichen braucht `unsafe`, das in dieser Kiste allein
    /// [`super`] traegt. Der Datensatz mit den vollen Zahlen ist
    /// `issues/260809-2322_*_der-ganze-stand-geht-je-tastendruck-durch-bearbeiten.md`.
    ///
    /// **Der Kopf wird nur beim Uebergang nachgezogen.** Die Abweichungsmarke
    /// geht von falsch nach wahr und bleibt dort bis zum naechsten Sichern; sie
    /// bei jedem Anschlag neu in ein `NSTextField` zu schreiben hiesse, je
    /// Tastendruck ein Auslegen anzustossen, das nichts aendert.
    ///
    /// Die Ausleihe des Modells endet vor dem Ruf an den Kopf, wie ueberall in
    /// dieser Datei.
    fn text_zurueckschreiben(&self) {
        let stand = self.ivars().text.string().to_string();
        let auswahl = self.ivars().text.selectedRange();
        let (war_abweichend, umkehrpunkt) = {
            let mut modell = self.ivars().modell.borrow_mut();
            let vorher = modell.hat_ungesicherten_stand();
            // Die Abschrift entsteht allein auf dem Wandlungsweg und faellt am
            // Ende dieses Blocks; in den Stapel geht nur der Unterschied, den
            // `Umkehrpunkt::zwischen` daraus bildet.
            let alter_stand = modell.wandelt(&stand).then(|| modell.stand().to_owned());
            let gewandelt = modell.bearbeiten(stand);
            debug_assert_eq!(
                gewandelt,
                alter_stand.is_some(),
                "die Frage vor der Wandlung und ihr Ausgang muessen dieselbe sein"
            );
            let umkehrpunkt = alter_stand
                .map(|alter_stand| Umkehrpunkt::zwischen(&alter_stand, modell.stand(), auswahl));
            (vorher, umkehrpunkt)
        };
        if let Some(punkt) = umkehrpunkt {
            self.flaeche_richten(punkt);
        }
        if !war_abweichend {
            self.kopf_nachziehen();
        }
        // Die Einfaerbung gehoert zu dem Stand, aus dem sie gebildet wurde. Wer
        // ein Anfuehrungszeichen tippt, macht aus dem Rest der Datei eine
        // Zeichenkette, und ohne diesen Ruf bliebe die alte Farbe stehen. Die
        // Anfrage kostet nichts, solange schon eine laeuft; siehe
        // [`Self::einfaerbung_anfordern`].
        self.einfaerbung_anfordern();
        // Die Tabelle zeigt denselben Stand; siehe `tabelle_nachziehen`.
        self.tabelle_nachziehen();
    }

    /// Schreibt Dateiname und Abweichungszeichen in den Kopf (C4).
    ///
    /// **Die eine Stelle, die den Kopf beschreibt.** Sie wird gerufen, wo sich
    /// eine der beiden Angaben aendern kann: beim Uebergang in den
    /// ungesicherten Stand, nach einem gelungenen Sichern, und ueber
    /// [`Self::stand_erneuern`] bei jedem Wechsel des Gehaltenen — dem Aufbau,
    /// dem gelungenen Oeffnen, dem Schliessen, dem Umkehren, dem Richten der
    /// Zeilenenden und dem Ersetzen.
    ///
    /// **Eine Zaehlung steht hier nicht.** Sie sprach von fuenf Anlaessen und
    /// uebersah den Zweig ueber [`Self::stand_erneuern`], der mit S37 drei
    /// weitere hereingebracht hat
    /// (`issues/260826-1327_*_stand-erneuern-nennt-drei-rufer-der-baum-traegt-sechs-und-bauen-und-schliessen-wiederholen-seinen-rumpf.md`);
    /// `grep -n 'kopf_nachziehen(' crates/krk-ui/src/appkit/editor.rs` nennt die
    /// unmittelbaren Rufer.
    ///
    /// Was dort steht, entscheidet [`kopfzeile`] ohne AppKit und ist deshalb
    /// ohne Fenster pruefbar.
    fn kopf_nachziehen(&self) {
        // Bei offener Quicknote nennt der Kopf sie und nicht die Datei
        // darunter; er ist die Titelzeile, die Q1 des Spec verlangt.
        let zeile = if self.quicknote_offen() {
            quicknotekopf().to_owned()
        } else {
            let modell = self.ivars().modell.borrow();
            kopfzeile(modell.pfad(), modell.hat_ungesicherten_stand())
        };
        self.ivars()
            .kopf
            .setStringValue(&NSString::from_str(&zeile));
    }

    /// Schreibt den gehaltenen Stand in die Textflaeche.
    ///
    /// **Die eine Stelle, die den Text der Flaeche ersetzt.** Ein
    /// Ansichtswechsel geht nicht ueber sie, sondern ueber die
    /// voruebergehenden Merkmale des Layoutverwalters; deshalb kann er nichts
    /// verlieren.
    ///
    /// Die Ausleihe des Modells endet, bevor der Aufruf in das Textsystem
    /// faellt. `NSString::from_str` steht noch darin, und das ist kein Bruch
    /// der Regel: es kopiert Bytes und ruft nichts zurueck, waehrend
    /// `setString:` den Layoutverwalter, die Delegierten und damit
    /// moeglicherweise KRK selbst erreicht. Den Stand stattdessen zu klonen
    /// hiesse, eine Datei von 16 MB zweimal zu kopieren statt einmal.
    ///
    /// **Und die eine Stelle, die den Rueckgaengigverlauf regelt.** `setString:`
    /// schreibt an der Rueckgaengigverwaltung vorbei, und deshalb hat jeder Ruf
    /// hierher zu sagen, was danach im Stapel steht; was die drei Anlaesse
    /// verlangen und warum, steht an [`Verlauf`]. Bis zum 260810 stand hier eine
    /// Antwort fuer alle drei — der Stapel wurde immer geleert —, und das kostete
    /// dem Nutzer den Verlauf an zwei Anlaessen, an denen die Datei dieselbe
    /// blieb
    /// (`issues/260810-0303_*_ein-ersetzen-und-ein-eingefuegtes-crlf-verlieren-den-rueckgaengigverlauf.md`).
    ///
    /// **Die Anmeldung geht dem Schreiben voraus.** Der Verwalter soll die
    /// Handlung auch dann tragen, wenn `setString:` unten am Text nichts mehr
    /// aendert; und der Umkehrpunkt kommt ohnehin vom Aufrufer, der ihn vor der
    /// Aenderung des Modells genommen hat.
    ///
    /// **Bei [`Verlauf::TraegtNurDiese`] wird zuerst geleert und dann
    /// angemeldet**, und die Reihenfolge ist die ganze Aussage dieses Wertes: was
    /// vorher im Stapel stand, zeigt auf einen Text, den es nicht mehr gibt, und
    /// die eine Handlung, die danach darin steht, ist die gueltige. Dass eine
    /// Anmeldung nach `removeAllActions` stehen bleibt und wirkt, ist
    /// **gemessen** und nicht angenommen:
    /// `eine_anmeldung_nach_dem_leeren_steht_im_stapel`.
    ///
    /// Die beiden aelteren Anlaesse behalten ihre Reihenfolge Zeile fuer Zeile:
    /// [`Verlauf::Faellt`] leert **nach** dem Schreiben, [`Verlauf::Traegt`]
    /// meldet **vor** ihm an und leert nicht.
    ///
    /// **[`Einsatz::Bereich`] ersetzt allein den geaenderten Bereich** ueber
    /// `replaceCharactersInRange:withString:` am Textspeicher, der wie
    /// `setString:` an der Rueckgaengigverwaltung und an `textDidChange:`
    /// vorbeischreibt.
    ///
    /// **Die Vorbedingung ist eine Invariante und keine Pruefung: die Flaeche
    /// traegt vor dem Umbau Zeichen fuer Zeichen den Stand des Modells, gegen
    /// den der Bereich gebildet ist.** Gehalten wird sie von den Wegen, die die
    /// Flaeche und den Stand aneinander binden: jedes Tippen schreibt ueber
    /// `textDidChange:` und [`Self::text_zurueckschreiben`] synchron in das
    /// Modell zurueck; jede andere Aenderung der Flaeche geht durch diese
    /// Funktion; und jeder Umbau ruft vorher [`Self::zelle_uebernehmen`],
    /// sodass keine laufende Zelle Text haelt, der nicht im Stand steht.
    /// Rufer mit einem Bereich sind [`Self::umbau_anwenden`] und
    /// [`Self::umkehren`].
    ///
    /// **Geprueft wird davon allein, dass der Bereich in den Text der Flaeche
    /// passt** ([`bereich_passt`]), und das verhindert die Objective-C-Ausnahme
    /// eines Bereichs hinter dem Textende, die in Rust nicht zu fangen ist; dann
    /// und ohne Textspeicher wird der ganze Stand geschrieben. **Ob die Flaeche
    /// den erwarteten Stand traegt, sagt diese Pruefung nicht**: eine
    /// abweichende Flaeche, in die der Bereich passt, bekaeme ihn ersetzt, und
    /// der Text darin waere falsch. Eine Pruefung der Zeichen kostete an der
    /// Editorgrenze so viel wie das `setString:`, das der Teilersatz einspart,
    /// und steht deshalb nicht hier; der Vergleich der Laengen danach ist ein
    /// `debug_assert_eq!` und fehlt im Profil `release`
    /// (`261019-1122-der-teilersatz-an-der-textflaeche-prueft-allein-die-laenge-und-der-doc-kommentar-sagt-mehr.md`).
    fn stand_einsetzen(&self, verlauf: Verlauf, einsatz: Einsatz) {
        let leeren_danach = match verlauf {
            Verlauf::Faellt => true,
            Verlauf::Traegt(punkt) => {
                self.umkehrung_anmelden(punkt);
                false
            }
            Verlauf::TraegtNurDiese(punkt) => {
                rueckgaengigstapel_leeren(self.ivars().text.undoManager().as_deref());
                self.umkehrung_anmelden(punkt);
                false
            }
        };
        let flaeche = &self.ivars().text;
        let ersetzt = match einsatz {
            Einsatz::Bereich { bereich, ersatz }
                if bereich_passt(bereich, flaeche.string().length()) =>
            {
                // SAFETY: Den Textspeicher bringt die Flaeche selbst mit; er
                // wird hier allein in einem Bereich beschrieben, der innerhalb
                // seines Textes liegt (die Bedingung darueber). Dass der Text
                // der Stand ist, gegen den der Bereich gebildet ist, haelt die
                // Invariante aus dem Doc-Kommentar und nicht diese Bedingung.
                match unsafe { flaeche.textStorage() } {
                    Some(speicher) => {
                        speicher.replaceCharactersInRange_withString(
                            bereich,
                            &NSString::from_str(&ersatz),
                        );
                        true
                    }
                    None => false,
                }
            }
            Einsatz::Bereich { .. } | Einsatz::Ganz => false,
        };
        if !ersetzt {
            let stand = {
                let modell = self.ivars().modell.borrow();
                NSString::from_str(modell.stand())
            };
            flaeche.setString(&stand);
        }
        debug_assert_eq!(
            flaeche.string().length(),
            koordinaten::einheiten(self.ivars().modell.borrow().stand()),
            "die Flaeche traegt nach dem Einsetzen den Stand des Modells"
        );
        if leeren_danach {
            rueckgaengigstapel_leeren(self.ivars().text.undoManager().as_deref());
        }
    }

    /// Meldet beim Rueckgaengigverwalter der Flaeche eine Handlung an, die den
    /// genannten Umkehrpunkt wiederherstellt (C5).
    ///
    /// **Die Handlung geht in denselben Verwalter, in dem die Flaeche ihr
    /// Tippen fuehrt**, und das ist die Voraussetzung dafuer, dass beides
    /// nebeneinander bestehen kann: [`Self::umkehren`] stellt genau die Zeichen
    /// wieder her, die die Flaeche vor dem Umbau trug, und damit passen die
    /// aelteren Handlungen der Flaeche wieder auf den Text, gegen den sie
    /// aufgezeichnet wurden. Ein zweiter, eigener Verwalter neben dem der
    /// Flaeche truege den Umbau in einen anderen Stapel als das Tippen, und ein
    /// `cmd+z` nahme die beiden dann in der falschen Reihenfolge zurueck.
    ///
    /// **`None` ist kein Fehler.** `NSResponder::undoManager` findet den
    /// Verwalter erst, wenn die Flaeche in einem Fenster steht; vor dem
    /// Einhaengen gibt es keinen, und dann gibt es auch keinen Verlauf, in dem
    /// eine Handlung stehen koennte. Die Anlaesse dieser Funktion — die beiden
    /// Ersetzen aus S37 — kommen lange danach.
    ///
    /// **Der Verwalter haelt das Ziel nicht fest** ("this does not strongly
    /// retain target", `objc2-foundation-0.3.2/src/generated/NSUndoManager.rs`),
    /// und der Block haelt den Editorbereich deshalb **schwach**: stark
    /// geschlossen liefe der Ring Flaeche → Verwalter → Block → Editorbereich →
    /// Flaeche. Ist der Bereich fort, tut die Handlung nichts.
    ///
    /// **Die Bytes des Punktes werden hier angetragen und nicht hier abgetragen.**
    /// Angemeldet wird eine [`Stapellast`], und sie traegt ab, wenn der Verwalter
    /// den Block aufhebt; warum das Zaehlen an der Handlung haengt und nicht an
    /// dieser Zeile, steht dort. Ohne Verwalter geht der Punkt in der Zeile
    /// darueber verloren, und dann ist auch nichts zu zaehlen.
    fn umkehrung_anmelden(&self, punkt: Umkehrpunkt) {
        let Some(verwalter) = self.ivars().text.undoManager() else {
            return;
        };
        let selbst = Weak::from_retained(&self.retain());
        let last = Stapellast::angemeldet(punkt, &self.ivars().stapelbytes);
        let handlung = RcBlock::new(move |_ziel: NonNull<AnyObject>| {
            if let Some(editor) = selbst.load() {
                editor.umkehren(&last.punkt);
            }
        });
        // SAFETY: `self` ist ein Objective-C-Objekt und wird vom Verwalter nur
        // als Kennung gehalten und an den Block zurueckgereicht, nicht
        // angesprochen; der Block nimmt es nicht, sondern laedt seinen eigenen
        // schwachen Verweis.
        unsafe { verwalter.registerUndoWithTarget_handler(self, &handlung) };
    }

    /// Was aus dem Verlauf wird, wenn dieser Punkt in den Stapel geht: der Punkt
    /// tritt dazu, oder er tritt an die Stelle des ganzen Verlaufs.
    ///
    /// **Die eine Stelle, die das Budget anwendet.** Beide Ersetzungsbefehle aus
    /// C5 gehen durch sie, und was sie entscheidet, steht an [`STAPELBUDGET`]:
    /// passt der Punkt neben das, was schon im Stapel steht, traegt der Verlauf
    /// ihn zusaetzlich; passt er nicht, steht er danach allein darin. Der Nutzer
    /// merkt das erste an nichts und das zweite daran, dass ein zweites `cmd+z`
    /// nichts mehr tut.
    ///
    /// **Der gewoehnliche Weg ist der erste**, und das ist keine Hoffnung,
    /// sondern die Rechnung: ein einzelnes `shift+cmd+r` haelt so viele Bytes wie
    /// der ersetzte Treffer lang ist, also drei fuer ein `foo`. Bis das Budget
    /// von 16 MB voll ist, braucht es Millionen davon. Getroffen wird der zweite
    /// Weg von einem Sammelersetzen, dessen Bereich die ganze Datei deckt — genau
    /// der Fall aus
    /// `issues/260810-1314_*_ein-wiederholtes-sammelersetzen-legt-je-ruf-einen-bereich-in-dateigroesse-in-den-stapel.md`.
    ///
    /// **Ein `cmd+z` fragt hier nicht.** [`Self::umkehren`] meldet seinen Gegenweg
    /// als [`Verlauf::Traegt`] an und geht an dieser Stelle vorbei, weil ein
    /// Rueckgaengig keinen Verlauf raeumen darf: es nimmt eine Handlung vom
    /// Stapel und legt eine von derselben Groesse auf den anderen, die Summe
    /// bleibt also, wo sie war. Ein Budget, das auch dort zugriffe, koennte einen
    /// Nutzer, der `cmd+z` und `shift+cmd+z` gegeneinander laufen laesst, um
    /// seinen Verlauf bringen.
    ///
    /// Gerechnet wird in [`verlauf_fuer_umbau`], damit die Regel ohne Fenster
    /// pruefbar ist; hier steht allein, woher der Zaehler kommt.
    fn verlauf_fuer_umbau(&self, punkt: Umkehrpunkt) -> Verlauf {
        verlauf_fuer_umbau(punkt, self.ivars().stapelbytes.get())
    }

    /// Stellt einen Umkehrpunkt her und meldet den Gegenweg an (C5).
    ///
    /// **Der Gegenweg zuerst.** Waehrend eines Rueckgaengig legt
    /// `NSUndoManager` jede Anmeldung auf den Wiederherstellungsstapel; die
    /// Reihenfolge hier ist deshalb die, die `cmd+z` und `shift+cmd+z`
    /// gegeneinander laufen laesst. Genommen wird er vor dem Ruf an
    /// [`Editormodell::bearbeiten`], weil das Modell danach den anderen Stand
    /// haelt.
    ///
    /// **Der Stand kommt aus dem Modell und ist deshalb in gehaltener Form.** Der
    /// wiederhergestellte Stand entsteht aus dem gehaltenen und dem Bereich, den
    /// der Punkt traegt, und beide sind gehalten; [`Editormodell::bearbeiten`]
    /// wandelt daran nichts und meldet keine Nachrichtung der Flaeche. Die
    /// Zusicherung haelt das fest, statt den Wert still fallenzulassen.
    ///
    /// # Der Suchlauf wird neu gebildet und nicht mitgeschleppt
    ///
    /// [`Editormodell::bearbeiten`] beendet den Suchlauf, und das ist beim Tippen
    /// richtig: dort sind die Byteversaetze der Treffer nach der Aenderung
    /// ungueltig. Beide Ersetzungswege bauen ihn deshalb eigens neu auf, damit
    /// `cmd+g` und `shift+cmd+r` weiterlaufen — und ein `cmd+z` warf ihn bis zum
    /// 260810-1244 wieder fort. Der Nutzer bezahlte eine zurueckgenommene
    /// Ersetzung mit seiner laufenden Suche, und das zweite `shift+cmd+r`
    /// antwortete `Editormeldung::KeineSuche`
    /// (`issues/260810-1244_*_ein-cmd-z-nach-einem-ersetzen-loescht-den-suchlauf-den-das-ersetzen-eigens-aufgebaut-hat.md`).
    ///
    /// **Genau hier ist die Trefferliste ausrechenbar**, denn der Text ist der von
    /// vorher. Gerechnet wird sie ueber
    /// [`Editormodell::suche_starten`](crate::editormodell::Editormodell::suche_starten)
    /// — denselben Weg, den `cmd+f` und die beiden Ersetzungswege gehen — und ab
    /// derselben Stelle, an die dieser Ruf die Schreibmarke setzt. Damit steuert
    /// der wiederhergestellte Suchlauf den Treffer an, an dem der Nutzer steht.
    ///
    /// **`bearbeiten` bleibt dabei, wie es ist.** Es kann Tippen und Rueckgaengig
    /// nicht unterscheiden; den Anlass kennt allein der Aufrufer, genau wie bei
    /// [`Verlauf`].
    fn umkehren(&self, punkt: &Umkehrpunkt) {
        let auswahl = self.ivars().text.selectedRange();
        let (gegenweg, einsatz) = {
            let mut modell = self.ivars().modell.borrow_mut();
            let wiederhergestellt = punkt.angewandt_auf(modell.stand());
            let gegenweg = Umkehrpunkt::zwischen(modell.stand(), &wiederhergestellt, auswahl);
            let gesucht = modell.suchlauf().map(|lauf| lauf.gesucht().to_owned());
            let gewandelt = modell.bearbeiten(wiederhergestellt);
            debug_assert!(
                !gewandelt,
                "der Stand kam aus dem Modell und traegt keine Zeichen, die die Wandlung anfasst"
            );
            if let Some(gesucht) = gesucht {
                let ab_versatz = koordinaten::in_bytes(modell.stand(), punkt.auswahl.location);
                let _ = modell.suche_starten(&gesucht, ab_versatz);
            }
            let einsatz = Einsatz::aus_umkehrpunkt(&gegenweg, modell.stand());
            (gegenweg, einsatz)
        };
        self.stand_erneuern(Verlauf::Traegt(gegenweg), einsatz);
        self.auswahl_setzen(punkt.auswahl);
    }

    /// Setzt die Auswahl der Flaeche, auf die Laenge des heutigen Textes
    /// beschnitten, und blaettert sie ins Bild.
    ///
    /// **Der Schnitt ist der Guertel und nicht die Rechnung.** Der Bereich
    /// kommt aus einem [`Umkehrpunkt`] und ist gegen genau den Text
    /// aufgezeichnet, den die Zeile darueber wiederhergestellt hat; er passt
    /// also. Ein `NSRange` hinter dem Text beantwortet AppKit mit einer
    /// Objective-C-Ausnahme, und die ist in Rust nicht zu fangen und beendet das
    /// Programm — derselbe Grund, aus dem
    /// [`super::textmerkmale::anwenden`] die Laenge vorweg prueft.
    fn auswahl_setzen(&self, auswahl: NSRange) {
        let laenge = self.ivars().text.string().length();
        let anfang = auswahl.location.min(laenge);
        let bereich = NSRange::new(anfang, auswahl.length.min(laenge - anfang));
        self.ivars().text.setSelectedRange(bereich);
        self.ivars().text.scrollRangeToVisible(bereich);
    }

    /// Traegt einen von aussen gewechselten Stand in die Flaeche und zieht die
    /// beiden Anzeigen nach.
    ///
    /// **Die drei Schritte, die zusammengehoeren**, und die eine Stelle, an der
    /// sie stehen: der Text, der Kopf, die Darstellung. Ohne diese Funktion
    /// waere jeder Aufrufer eine Stelle mit derselben Reihenfolge und der
    /// ersten Gelegenheit, sie verschieden zu schreiben — und genau das ist
    /// zweimal geschehen: [`Self::bauen`] und [`Self::schliessen`] schrieben
    /// die drei Zeilen bis zum 260826 von Hand hin, waehrend der Doc-Kommentar
    /// hier von drei Aufrufern sprach und der Baum sechs trug
    /// (`issues/260826-1327_*_stand-erneuern-nennt-drei-rufer-der-baum-traegt-sechs-und-bauen-und-schliessen-wiederholen-seinen-rumpf.md`).
    ///
    /// **Wer ruft, sagt es an sich selbst**, und eine Zahl steht hier deshalb
    /// nicht: `grep -n 'stand_erneuern(' crates/krk-ui/src/appkit/editor.rs`
    /// nennt die Zeilen.
    ///
    /// **Sie gilt nicht fuer den Nutzer, der tippt.** Dessen Weg ist der
    /// umgekehrte: die Flaeche traegt den Stand schon, und
    /// [`Self::text_zurueckschreiben`] holt ihn ab. `setString:` von hier aus
    /// setzte ihm die Schreibmarke an den Anfang und leerte den
    /// Rueckgaengigstapel bei jedem Anschlag.
    ///
    /// Was aus dem Rueckgaengigverlauf wird, entscheidet der Aufrufer; die
    /// Antwort geht unveraendert an [`Self::stand_einsetzen`] weiter, und
    /// welchen Anlass welche Antwort verlangt, steht an [`Verlauf`].
    ///
    /// **Mit [`Einsatz::Bereich`] zieht sie die Darstellung allein nach, wenn
    /// die Textflaeche zu sehen ist.** Hinter einer Tabelle stuende sonst je
    /// Zellaenderung die Grundschrift und jedes Merkmal des ganzen Textes neu;
    /// beim Wechsel in die Textflaeche zieht ein Ansichts- oder Dateiwechsel die
    /// Darstellung ohnehin nach ([`Self::ansicht_umschalten`],
    /// [`Self::trennzeichen_wechseln`], das Oeffnen ueber [`Einsatz::Ganz`]).
    fn stand_erneuern(&self, verlauf: Verlauf, einsatz: Einsatz) {
        let ganz = matches!(einsatz, Einsatz::Ganz);
        self.stand_einsetzen(verlauf, einsatz);
        self.kopf_nachziehen();
        if ganz || flaeche_der_form(self.form()) == Flaeche::Textflaeche {
            self.darstellung_nachziehen();
        }
        self.tabelle_nachziehen();
    }

    /// Bringt die Textflaeche auf den gehaltenen Stand, nachdem die Wandlung in
    /// die gehaltene Form beide auseinandergebracht hat.
    ///
    /// **Der Anlass ist einer**, und [`Self::text_zurueckschreiben`] ist die
    /// einzige Stelle, die ihn kennt: der Nutzer hat Text eingefuegt, den eine
    /// `NSTextView` zeichengetreu aufbewahrt, `krk_core::text::datei` hat ihn
    /// auf dem Weg in den Stand gewandelt, und die Flaeche traegt seither
    /// Zeichen, die der Stand nicht traegt. Von der eingefuegten Stelle an
    /// zeigte danach jede Stelle in den beiden Texten auf Verschiedenes, und
    /// die vier Wege durch [`super::koordinaten`] — Zeilensprung, Suche,
    /// Markensprung und die Auskunft ueber die Schreibmarkenzeile — rechneten
    /// gegen den falschen Text. Der Defekt ist
    /// `issues/260810-0215_*_der-stand-und-der-text-der-flaeche-laufen-nach-einem-eingefuegten-crlf-auseinander.md`.
    ///
    /// # Zwei Wege standen zur Wahl, und dieser haelt die Zusage ohne zweite
    ///
    /// Der andere waere gewesen, das `\r` am Eingang der Flaeche abzufangen,
    /// ueber `textView:shouldChangeTextInRanges:replacementStrings:`. Er ist
    /// nicht genommen, weil er die Regeln der Wandlung ein zweites Mal tragen
    /// muesste und dabei **nicht dieselben** waeren: die Bytefolgenmarke faellt
    /// nach ihrer Stelle im ganzen Text, ein eingefuegtes Stueck kennt seine
    /// Stelle aber nur beim Einfuegen. Ein Loeschen, das eine Marke aus der
    /// Mitte an den Anfang rueckt, ginge an so einem Eingangsfilter vorbei und
    /// braechte die beiden erneut auseinander. Diese Stelle hier vergleicht
    /// stattdessen das Ergebnis und kommt deshalb ohne eine einzige Regel der
    /// Wandlung aus.
    ///
    /// # Warum hier eine Handlung steht und der Verlauf davor trotzdem faellt
    ///
    /// Seit dem 260810-1044 ist das Einfuegen zuruecknehmbar: der Umbau geht als
    /// [`Verlauf::TraegtNurDiese`] durch die eine Schreibstelle und meldet dort
    /// eine Handlung an, die den Stand **vor** dem Einfuegen wiederherstellt. Der
    /// Umkehrpunkt entsteht in [`Self::text_zurueckschreiben`] und nur auf diesem
    /// Weg; der Preis steht dort.
    ///
    /// **Der Verlauf davor kann trotzdem nicht bleiben**, und das ist eine
    /// Eigenschaft der Sache und nicht der Sorgfalt. Die Handlung, die die
    /// Flaeche fuer das Einfuegen selbst angemeldet hat, zeigt auf einen Bereich,
    /// der um die Zahl der weggefallenen `\r` zu lang ist; bliebe sie stehen,
    /// loeschte ein zweites `cmd+z` Zeichen hinter dem Eingefuegten mit. Ein
    /// `NSUndoManager` laesst keine einzelne Handlung herausnehmen, also faellt
    /// der Stapel und die eine gueltige Handlung wird danach neu angemeldet.
    /// **Was der Nutzer davon merkt:** das erste `cmd+z` nimmt das Einfuegen
    /// zurueck, ein zweites tut nichts. Vor dem 260810-1044 tat schon das erste
    /// nichts (`issues/260810-1044_*_ein-eingefuegtes-crlf-bleibt-nicht-ruecknehmbar-und-der-grund-liegt-am-eingang-der-flaeche.md`),
    /// und der Verlauf davor fiel ebenso.
    ///
    /// **Der Eingangsfilter bleibt ungenommen**, aus den Gruenden zwei Abschnitte
    /// weiter oben. Er waere der Weg, den Verlauf davor mitzuretten, und kostete
    /// die Wandlungsregeln ein zweites Mal.
    ///
    /// **Die Schreibmarke bleibt, wo sie stand.** Sie waere sonst nach jedem
    /// Einfuegen aus einer Windows-Quelle am Dateianfang, also genau in dem
    /// Augenblick, in dem der Nutzer weiterschreiben will. Wohin sie wandert,
    /// rechnet `krk_core::text::datei::versatz_nach_der_wandlung` und nicht
    /// diese Zeile; gezeigt wird sie ueber [`Self::stelle_zeigen`], denselben
    /// Weg, den Zeilensprung und Suche gehen.
    fn flaeche_richten(&self, punkt: Umkehrpunkt) {
        // Die Flaeche traegt in dieser Zeile noch den ungewandelten Text; das
        // Umschreiben aus UTF-16 kostet einen zweiten Durchlauf und faellt
        // allein auf diesen Weg, nicht auf jeden Tastendruck.
        let vorher = self.ivars().text.string().to_string();
        let schreibmarke = koordinaten::in_bytes(&vorher, self.schreibmarke_in_utf16());
        let versatz = {
            let modell = self.ivars().modell.borrow();
            datei::versatz_nach_der_wandlung(&vorher, schreibmarke, modell.stand())
        };
        self.stand_erneuern(Verlauf::TraegtNurDiese(punkt), Einsatz::Ganz);
        self.stelle_zeigen(versatz, versatz);
    }

    // ------------------------------------------------------------------
    // Der Zeilensprung, die Suche und das Ersetzen (C5)
    // ------------------------------------------------------------------

    /// Die Zeile, in der die Schreibmarke steht: Nummer ab 1 und ihr Inhalt
    /// (C6).
    ///
    /// **Sie steht hier und nicht beim Aufrufer**, weil hier der gehaltene
    /// Stand und die Textflaeche beieinander liegen und die Umrechnung zwischen
    /// den beiden Koordinaten genau einmal vorkommen soll; der Defekt
    /// `issues/260810-0036_*_dem-editor-fehlt-die-auskunft-ueber-die-zeile-der-schreibmarke.md`
    /// fuehrt den Grund im Einzelnen. Gerechnet wird in
    /// [`super::koordinaten`] und in `krk_core::text::zeilen`.
    ///
    /// Vier Eigenschaften, die der Aufrufer sich merken darf:
    ///
    /// - **`None`, wenn der Editor keine Datei haelt.** Ohne Datei gibt es
    ///   keine Stelle, die eine Marke bezeichnen koennte.
    /// - **Eine Zeile und kein Bereich.** Ist mehrzeilig ausgewaehlt, gilt die
    ///   Zeile am **Anfang** der Auswahl. `selectedRange` nennt allein den
    ///   kleineren Versatz, und in welche Richtung der Nutzer gezogen hat, geht
    ///   daraus nicht hervor; der Anfang ist damit der einzige Versatz, den
    ///   AppKit verlaesslich liefert.
    /// - **Der Inhalt kommt aus dem gehaltenen Stand und nicht von der
    ///   Platte.** Dieselbe Regel, die das neunte Abnahmekriterium von C5 der
    ///   Suche gibt: der Editor merkt sich, was er zeigt.
    /// - **Der Inhalt ist die Zeile ohne ihren Umbruch**, so wie
    ///   `Zeilenindex::inhalt_der_zeile` sie liefert;
    ///   `krk_core::text::marke::wiederfinden` vergleicht spaeter gegen genau
    ///   diese Form.
    ///
    /// Der Aufrufer steht seit S38: `cmd+d` mit dem Fokus im Editor baut sein
    /// `krk_core::ablage::Ziel::Textstelle` aus dieser Auskunft und aus
    /// [`Self::pfad`].
    #[must_use]
    pub fn schreibmarkenzeile(&self) -> Option<(u32, String)> {
        let stelle = self.schreibmarke_in_utf16();
        let modell = self.ivars().modell.borrow();
        if !modell.haelt_datei() {
            return None;
        }
        let stand = modell.stand();
        let versatz = koordinaten::in_bytes(stand, stelle);
        let index = Zeilenindex::neu(stand);
        let nummer = index.zeile_am_versatz(versatz);
        let inhalt = index.inhalt_der_zeile(stand, nummer)?.to_owned();
        // Eine Datei von hoechstens 16 MB hat hoechstens 16 Millionen Zeilen;
        // der Rueckfall ist unerreichbar und steht da, weil ein `as` die Zahl
        // still verdrehte.
        Some((u32::try_from(nummer).unwrap_or(u32::MAX), inhalt))
    }

    /// Wo die Schreibmarke in AppKits Koordinate steht.
    ///
    /// Der Anfang der Auswahl, und der Grund dafuer steht an
    /// [`Self::schreibmarkenzeile`].
    ///
    /// # Die Annahme, auf der die Umrechnung ruht
    ///
    /// Die Stelle zaehlt in den **Zeichen der Flaeche**, und umgerechnet wird
    /// sie gegen den **gehaltenen Stand**. Beide sind Zeichen fuer Zeichen
    /// dieselben, und vier Wege halten sie so: `stand_einsetzen` schreibt den
    /// Stand in die Flaeche, `text_zurueckschreiben` holt ihn zurueck,
    /// [`Self::flaeche_richten`] richtet die Flaeche nach, wenn die Wandlung in
    /// die gehaltene Form dabei zugegriffen hat, und der Ansichtswechsel aus C3
    /// fasst den Textspeicher gar nicht an.
    ///
    /// **Der vierte Weg ist der juengste**, und ohne ihn brach die Annahme: wer
    /// Text mit `\r\n` aus einer Windows-Quelle einfuegte, hatte danach in der
    /// Flaeche zwei Zeichen, wo der Stand eines trug, und jede Stelle hinter der
    /// eingefuegten war um die Zahl der `\r` verschoben. Behoben mit
    /// `issues/260810-0215_*_der-stand-und-der-text-der-flaeche-laufen-nach-einem-eingefuegten-crlf-auseinander.md`.
    fn schreibmarke_in_utf16(&self) -> usize {
        self.ivars().text.selectedRange().location
    }

    /// Waehlt den Byteversatzbereich in der Flaeche aus und blaettert ihn ins
    /// Bild.
    ///
    /// **Die eine Stelle, die eine Stelle des Standes in der Flaeche sichtbar
    /// macht.** Der Zeilensprung reicht denselben Versatz zweimal herein und
    /// bekommt damit eine Schreibmarke ohne Ausdehnung; die Suche reicht Anfang
    /// und Ende eines Treffers herein und bekommt ihn ausgewaehlt.
    ///
    /// Die Nummernspalte wird danach neu gezeichnet: der Sprung kann den
    /// sichtbaren Ausschnitt verschoben haben, und die Spalte bemerkt das zwar
    /// an der Klemme, aber nicht, wenn der Ausschnitt schon stimmte und allein
    /// die Auswahl gewandert ist. Der Ruf kostet ein Bild und ist der Vermerk
    /// aus S46.
    fn stelle_zeigen(&self, anfang: usize, ende: usize) {
        let umgerechnet = {
            let modell = self.ivars().modell.borrow();
            koordinaten::in_utf16(modell.stand(), &[anfang, ende])
        };
        let [von, bis] = umgerechnet[..] else {
            return;
        };
        let bereich = NSRange::new(von, bis.saturating_sub(von));
        self.ivars().text.setSelectedRange(bereich);
        self.ivars().text.scrollRangeToVisible(bereich);
        self.nummernspalte_nachziehen();
    }

    /// `cmd+j`: setzt die Schreibmarke an den Anfang der genannten Zeile (C5).
    ///
    /// **Gerechnet wird in `krk_core::text::zeilen` und hier nicht ein zweites
    /// Mal.** Insbesondere die Regel fuer eine Nummer ueber der Zeilenzahl: der
    /// Sprung fuehrt an das Dateiende und meldet den Grund. Sie steht dort
    /// einmal, weil die Textmarke aus C6 dieselbe braucht.
    ///
    /// **Die leere Eingabe meldet nichts und springt nicht.** Sie ist die
    /// Abwesenheit einer Eingabe und kein Fehler, wie der Abbruch des Blattes;
    /// dieselbe Wahl trifft die Pfadeingabe aus C2 der Runde 1. Alles Uebrige,
    /// was keine Zahl ist, bekommt seinen Satz.
    ///
    /// `None` heisst: es gibt nichts zu melden, weil der Sprung eine Zeile
    /// getroffen hat oder gar nicht stattfand.
    #[must_use = "eine Zeilennummer ausserhalb der Datei meldet sich nur ueber diese Antwort; fallengelassen tut der Befehl kommentarlos nichts"]
    pub fn zeile_anspringen(&self, eingabe: &str) -> Option<Editormeldung> {
        let eingabe = eingabe.trim();
        if eingabe.is_empty() {
            return None;
        }
        let Ok(nummer) = eingabe.parse::<usize>() else {
            return Some(Editormeldung::KeineZeilennummer {
                eingabe: eingabe.to_owned(),
            });
        };

        let (sprung, zeilenzahl) = {
            let modell = self.ivars().modell.borrow();
            let index = Zeilenindex::neu(modell.stand());
            (index.anfang_der_zeile(nummer), index.zeilenzahl())
        };
        self.stelle_zeigen(sprung.versatz, sprung.versatz);

        // Vollstaendig und ohne Auffangzweig: eine vierte Lage haelt den Bau an
        // und erzwingt die Antwort auf die Frage, ob sie zu melden ist.
        match sprung.lage {
            Zeilenlage::Getroffen => None,
            Zeilenlage::VorDerErsten => Some(Editormeldung::ZeileVorDerErsten),
            Zeilenlage::HinterDerLetzten => {
                Some(Editormeldung::ZeileHinterDerLetzten { zeilenzahl })
            }
        }
    }

    /// Setzt die Schreibmarke auf die gemerkte Stelle einer Textmarke (C6).
    ///
    /// **Wohin gesprungen wird, entscheidet `krk_core::text::marke` und nicht
    /// diese Zeile.** Dort steht die Regel: erst die gemerkte Nummer, dann der
    /// Vergleich des gemerkten Inhalts, bei Abweichung die Suche im Fenster von
    /// `marke::NAHFENSTER` Zeilen, und bleibt sie ohne Treffer, fuehrt die Marke
    /// **trotzdem** an die gemerkte Nummer. Ein zweiter Rechenweg entsteht hier
    /// nicht, und die Regel fuer eine Nummer ueber der Zeilenzahl kommt
    /// ebenfalls von dort — sie ist dieselbe, die der Zeilensprung aus C5
    /// darueber benutzt.
    ///
    /// **Gesucht wird im gehaltenen Stand und nicht in der Datei auf der
    /// Platte**, wie bei der Suche aus C5: der Editor prueft gegen das, was er
    /// zeigt.
    ///
    /// **Der Aufrufer ist `crate::appkit::anwendung` nach einem gelungenen
    /// Ladevorgang**, also erst dann, wenn die Datei der Marke im Editor steht.
    /// Vor dem Sprung wird sie deshalb hier weder geoeffnet noch geprueft; das
    /// hat `krk_core::text::datei::oeffnen` auf dem einen Weg schon getan, den
    /// [`Self::datei_oeffnen`] fuehrt.
    ///
    /// `None` heisst: es gibt nichts zu melden, weil der Sprung die gemerkte
    /// Stelle wiedergefunden hat.
    #[must_use = "der Sprung meldet ueber diese Antwort, was er gefunden hat; fallengelassen bleibt der Nutzer ohne Auskunft"]
    pub fn marke_anspringen(&self, zeile: u32, zeileninhalt: &str) -> Option<Editormeldung> {
        let sprung = {
            let modell = self.ivars().modell.borrow();
            marke::wiederfinden(modell.stand(), zeile, zeileninhalt)
        };
        // Ohne Ausdehnung, wie beim Zeilensprung: eine Marke bezeichnet eine
        // Stelle und keinen Bereich.
        self.stelle_zeigen(sprung.sprung.versatz, sprung.sprung.versatz);
        Editormeldung::markenstelle(&sprung)
    }

    /// Der Suchtext des laufenden Suchlaufs und der zuletzt eingetragene
    /// Ersatztext (C5).
    ///
    /// Die beiden Startwerte des Blattes aus S36. Der Suchtext kommt aus dem
    /// Modell, weil dort steht, wonach gesucht wird; laeuft keine Suche, ist er
    /// leer.
    #[must_use]
    pub fn suchtexte(&self) -> (String, String) {
        let gesucht = self
            .ivars()
            .modell
            .borrow()
            .suchlauf()
            .map(|lauf| lauf.gesucht().to_owned())
            .unwrap_or_default();
        (gesucht, self.ivars().ersatz.borrow().clone())
    }

    /// `cmd+f`: beginnt eine Suche im gehaltenen Stand (C5).
    ///
    /// **Gesucht wird ueber den gehaltenen Stand und nicht ueber die Datei auf
    /// der Platte.** Das neunte Abnahmekriterium von C5 verlangt es, und es
    /// faellt von selbst an: `krk_core::text::suche` nimmt eine Zeichenkette
    /// entgegen und keinen Pfad.
    ///
    /// **Gesucht wird im Text der Datei und nicht in seiner Darstellung**, und
    /// deshalb wirkt die Suche in beiden Ansichten aus C3 gleich. Auch das
    /// faellt von selbst an: die Einfaerbung nach S33 liegt in den
    /// voruebergehenden Merkmalen des Layoutverwalters und fasst den
    /// Textspeicher nicht an.
    ///
    /// Angesteuert wird der erste Treffer ab der Schreibmarke; hinter dem
    /// letzten laeuft die Suche um. Die Regel steht in `krk_core::text::suche`.
    #[must_use = "der Stand der Suche steht allein in dieser Antwort; fallengelassen tut der Befehl kommentarlos nichts"]
    pub fn suche_beginnen(&self, gesucht: &str, ersatz: &str) -> Editormeldung {
        let stelle = self.schreibmarke_in_utf16();
        let treffer = {
            let mut modell = self.ivars().modell.borrow_mut();
            let ab_versatz = koordinaten::in_bytes(modell.stand(), stelle);
            modell.suche_starten(gesucht, ab_versatz)
        };
        *self.ivars().ersatz.borrow_mut() = ersatz.to_owned();
        self.treffer_zeigen(treffer);
        self.suchmeldung()
    }

    /// Fuehrt aus, was der Nutzer im Suchblatt gewaehlt hat (C5).
    ///
    /// **Kein dritter Suchweg, sondern die vorhandenen in der Reihenfolge, die
    /// das Blatt verlangt.** Die beiden Texte werden zuerst uebernommen, dann
    /// geht jede Wahl durch denselben Befehl wie ihre Taste: `cmd+g`
    /// ([`Self::weitersuchen`]), `shift+cmd+r` ([`Self::treffer_ersetzen`]) und
    /// `ctrl+cmd+r` ([`Self::alle_treffer_ersetzen`]). Rueckgaengigstapel,
    /// Budget und Abweichungsmarke haengen damit an denselben Stellen wie
    /// bisher, und das Sammelersetzen bleibt ein einziger Schritt fuer `cmd+z`.
    ///
    /// **Ob weitergesucht oder neu gesucht wird, entscheidet
    /// [`Self::steht_auf_treffer`].** Steht der angesteuerte Treffer desselben
    /// Suchtexts noch ausgewaehlt, geht "Weitersuchen" zum naechsten und
    /// "Ersetzen" ersetzt ihn. Sonst — neuer Suchtext, keine laufende Suche oder
    /// eine Schreibmarke, die der Nutzer inzwischen versetzt hat — beginnt die
    /// Suche ab der Schreibmarke wie bisher, und "Ersetzen" ersetzt den Treffer,
    /// den sie ansteuert. Ohne diese Frage fande ein zweites "Weitersuchen" mit
    /// unveraendertem Text denselben Treffer wieder, denn die Schreibmarke steht
    /// an seinem Anfang.
    ///
    /// Der Ersatztext wird in jedem Fall uebernommen, auch wenn nicht neu
    /// gesucht wird: der Nutzer kann ihn im Blatt geaendert haben, und die
    /// Tastenbefehle danach setzen ihn ein.
    #[must_use = "der Stand der Suche steht allein in dieser Antwort; fallengelassen tut der Befehl kommentarlos nichts"]
    pub fn suchblatt_beantworten(
        &self,
        wahl: Suchwahl,
        gesucht: &str,
        ersatz: &str,
    ) -> Editormeldung {
        let steht = self.steht_auf_treffer(gesucht);
        *self.ivars().ersatz.borrow_mut() = ersatz.to_owned();
        match wahl {
            Suchwahl::Weitersuchen if steht => self.weitersuchen(),
            Suchwahl::Weitersuchen => self.suche_beginnen(gesucht, ersatz),
            Suchwahl::Ersetzen => {
                if !steht {
                    // Die Meldung der begonnenen Suche geht in der des
                    // Ersetzens auf; ohne Treffer sagt jene dasselbe.
                    let _ = self.suche_beginnen(gesucht, ersatz);
                }
                self.treffer_ersetzen()
            }
            Suchwahl::AlleErsetzen => {
                // Neu gesucht wird immer: das Sammelersetzen haengt nicht an
                // der Schreibmarke, aber an einem Suchlauf mit diesem Text.
                let _ = self.suche_beginnen(gesucht, ersatz);
                self.alle_treffer_ersetzen()
            }
        }
    }

    /// Ob in der Flaeche genau der angesteuerte Treffer eines Suchlaufs ueber
    /// `gesucht` ausgewaehlt ist.
    ///
    /// Die Frage hinter [`Self::suchblatt_beantworten`]. Verglichen wird in
    /// UTF-16 an der Auswahl der Flaeche, weil der Nutzer die Schreibmarke dort
    /// und nicht im Modell versetzt.
    fn steht_auf_treffer(&self, gesucht: &str) -> bool {
        let bereich = {
            let modell = self.ivars().modell.borrow();
            let Some(treffer) = modell
                .suchlauf()
                .filter(|lauf| lauf.gesucht() == gesucht)
                .and_then(Suchlauf::angesteuert)
            else {
                return false;
            };
            koordinaten::in_utf16(modell.stand(), &[treffer.anfang, treffer.ende])
        };
        let [von, bis] = bereich[..] else {
            return false;
        };
        let auswahl = self.ivars().text.selectedRange();
        auswahl.location == von && auswahl.length == bis.saturating_sub(von)
    }

    /// `cmd+g`: steuert den naechsten Treffer an (C5).
    #[must_use = "der Stand der Suche steht allein in dieser Antwort; fallengelassen tut der Befehl kommentarlos nichts"]
    pub fn weitersuchen(&self) -> Editormeldung {
        self.weiter_mit(Editormodell::weitersuchen)
    }

    /// `ctrl+cmd+g`: steuert den vorigen Treffer an (C5).
    #[must_use = "der Stand der Suche steht allein in dieser Antwort; fallengelassen tut der Befehl kommentarlos nichts"]
    pub fn rueckwaerts_suchen(&self) -> Editormeldung {
        self.weiter_mit(Editormodell::rueckwaerts_suchen)
    }

    /// Die gemeinsame Haelfte der beiden Befehle darueber.
    ///
    /// Sie unterscheiden sich allein in dem Schritt, den sie im Modell tun; der
    /// Umlauf steckt in `krk_core::text::suche` und nicht hier. Derselbe
    /// Zuschnitt wie `Editormodell::weiter_mit` eine Ebene tiefer.
    ///
    /// Ohne Treffer bleibt die Schreibmarke stehen, wie das fuenfte
    /// Abnahmekriterium von C5 es verlangt: [`Self::treffer_zeigen`] fasst die
    /// Flaeche dann nicht an.
    fn weiter_mit(&self, schritt: fn(&mut Editormodell) -> Option<Treffer>) -> Editormeldung {
        let treffer = schritt(&mut self.ivars().modell.borrow_mut());
        self.treffer_zeigen(treffer);
        self.suchmeldung()
    }

    /// `shift+cmd+r`: ersetzt den angesteuerten Treffer und rueckt vor (C5).
    ///
    /// **Ein Ersetzen ist eine ungesicherte Aenderung im Sinne von C4 und
    /// schreibt nicht von sich aus in die Datei.** Das achte Abnahmekriterium
    /// von C5 verlangt es, und es faellt von selbst an: `Editormodell` setzt
    /// die Abweichungsmarke und ruft nicht `sichern`.
    ///
    /// **Der Ersatztext geht durch `krk_core::text::datei::in_gehaltene_form`,
    /// und zwar vor dem Ersetzen.** Das tut `Editormodell` in
    /// `ersetzung_vorbereiten`; hier steht keine zweite Wandlung daneben. Der
    /// Grund, aus dem die Reihenfolge zaehlt, steht im Modulkopf von
    /// `crate::editormodell`: eine Wandlung danach verschoebe jeden Byteversatz
    /// hinter der ersetzten Stelle.
    ///
    /// **Steht kein Treffer an, wird nichts angefasst.** Der Stand geht dann
    /// nicht durch [`Self::stand_erneuern`], und der Rueckgaengigstapel bleibt
    /// stehen; gemeldet wird, warum nichts geschah.
    ///
    /// **Ein `cmd+z` nimmt das Ersetzen zurueck**, seit dem 260810: der Umbau
    /// geht als [`Verlauf::Traegt`] durch die eine Schreibstelle und meldet dort
    /// eine Handlung an, statt den Verlauf zu leeren
    /// (`issues/260810-0303_*_ein-ersetzen-und-ein-eingefuegtes-crlf-verlieren-den-rueckgaengigverlauf.md`).
    /// Die Abschrift des alten Standes entsteht **vor** dem Ruf ins Modell; danach
    /// haelt das Modell den neuen Stand, und es gaebe nichts mehr abzuschreiben.
    /// Der Umkehrpunkt selbst entsteht **danach**, weil er beide Staende braucht,
    /// und haelt allein den ersetzten Bereich; siehe [`Umkehrpunkt`]. Was daran
    /// Nutzerarbeit bleibt, ist die Wirkung im laufenden Buendel — dass ein
    /// `cmd+z` nach einem Ersetzen den vorigen Stand samt Schreibmarke **und den
    /// Suchlauf** zeigt und ein zweites den Anschlag davor —, nicht mehr die
    /// Frage, ob die Handlung angemeldet wird.
    #[must_use = "die Zahl der ersetzten Treffer steht allein in dieser Antwort; fallengelassen tut der Befehl kommentarlos nichts"]
    pub fn treffer_ersetzen(&self) -> Editormeldung {
        let steht_an = self
            .ivars()
            .modell
            .borrow()
            .suchlauf()
            .and_then(Suchlauf::angesteuert)
            .is_some();
        if !steht_an {
            return self.suchmeldung();
        }

        let ersatz = self.ivars().ersatz.borrow().clone();
        let auswahl = self.ivars().text.selectedRange();
        let (treffer, punkt) = {
            let mut modell = self.ivars().modell.borrow_mut();
            // Die Abschrift steht vor der Aenderung und faellt am Ende dieses
            // Blocks; in den Stapel geht allein der ersetzte Bereich, und der ist
            // so lang wie der eine Treffer. Siehe [`Umkehrpunkt`].
            let vorher = modell.stand().to_owned();
            let treffer = modell.treffer_ersetzen(&ersatz);
            let punkt = Umkehrpunkt::zwischen(&vorher, modell.stand(), auswahl);
            (treffer, punkt)
        };
        let verlauf = self.verlauf_fuer_umbau(punkt);
        self.stand_erneuern(verlauf, Einsatz::Ganz);
        self.treffer_zeigen(treffer);
        self.suchmeldung()
    }

    /// `ctrl+cmd+r`: ersetzt alle Treffer in einem Zug und nennt ihre Zahl
    /// (C5).
    ///
    /// Danach steht kein Treffer mehr an; der Suchlauf bleibt mit seinem
    /// Suchtext stehen, damit `cmd+f` ihn wieder anbietet. Ohne laufende Suche
    /// geschieht nichts.
    ///
    /// **Ein `cmd+z` nimmt das Sammelersetzen in einem Zug zurueck**, denselben
    /// Weg wie das einzelne darueber. Hier wiegt es am schwersten: der Befehl
    /// aendert eine ganze Datei auf einen Tastendruck, und genau dort erwartet
    /// ein Nutzer, es zuruecknehmen zu koennen.
    ///
    /// **Ohne Treffer wird nichts abgeschrieben.** Die Trefferzahl steht im
    /// Suchlauf und ist damit vor der Aenderung bekannt; bis zum 260810-1241
    /// entstand die Abschrift trotzdem, und ein `ctrl+cmd+r` auf einen Suchlauf
    /// ohne Treffer kopierte an einer Datei von 16 MB 16 MB und warf sie fort. Die
    /// Zahl im Suchlauf ist keine zweite Wahrheit ueber die Treffer, sondern die
    /// erste: `Editormodell` bildet die Liste nach jeder Aenderung im **neuen**
    /// Stand neu oder beendet den Lauf.
    ///
    /// # Der Fall, in dem ein Bereich so gross ist wie die Datei
    ///
    /// **Der geaenderte Bereich hilft hier nicht immer.** Enthaelt der Ersatztext
    /// den Suchtext, findet der naechste Ruf wieder Treffer, und der Bereich
    /// zwischen dem ersten und dem letzten deckt beinahe die ganze Datei. Wer `a`
    /// durch `aa` ersetzt und den Befehl wiederholt, legt je Ruf eine
    /// Dateigroesse ab
    /// (`issues/260810-1314_*_ein-wiederholtes-sammelersetzen-legt-je-ruf-einen-bereich-in-dateigroesse-in-den-stapel.md`).
    ///
    /// **Der Bereich bleibt trotzdem einer und wird keine Liste.** Eine Liste der
    /// einzelnen Stellen waere in der Groesse des **Ersetzten** statt in der des
    /// Bereichs, und das klingt kleiner, als es an diesem Fall ist: sie kostet je
    /// Stelle einen Versatz. Gerechnet an derselben Datei von 16 MB, Suchtext `a`,
    /// Ersatztext `aa`:
    ///
    /// ```text
    ///   Abstand der Treffer   Treffer     ein Bereich   eine Liste (8 B je Stelle)
    ///           16 Bytes      1 048 576      16,0 MB       8,0 MB
    ///            8 Bytes      2 097 152      16,0 MB      16,0 MB
    ///            4 Bytes      4 194 304      16,0 MB      32,0 MB
    /// ```
    ///
    /// Der Umschlag liegt bei einem Treffer je acht Bytes, und darunter ist die
    /// Liste teurer als der Bereich. Die Liste ist dabei in ihrer guenstigsten
    /// Form gerechnet — nur die Versaetze, Such- und Ersatztext einmal daneben —,
    /// und nicht in der, die ein `Vec<Umkehrpunkt>` haette. Sie loeste den Fall also nicht, sondern
    /// verschoebe ihn — und sie kostete dabei, was die Stellen von
    /// `krk_core::text::suche` bis hierher zu tragen kostet, also eine zweite
    /// Wahrheit darueber, was ein Ersetzen geaendert hat. Siehe [`Umkehrpunkt`].
    ///
    /// **Gedeckelt ist der Fall an der Summe und nicht am einzelnen Bereich**,
    /// ueber [`Self::verlauf_fuer_umbau`] und [`STAPELBUDGET`]: der zweite Ruf
    /// raeumt, was der erste hinterlassen hat, und der Stapel haelt danach eine
    /// Dateigroesse statt so vieler, wie der Nutzer Rufe abgibt. Was der Nutzer
    /// davon merkt: das erste `cmd+z` nimmt das letzte Sammelersetzen zurueck, ein
    /// zweites tut nichts.
    #[must_use = "die Zahl der ersetzten Treffer steht allein in dieser Antwort; fallengelassen tut der Befehl kommentarlos nichts"]
    pub fn alle_treffer_ersetzen(&self) -> Editormeldung {
        let Some(anstehend) = self.ivars().modell.borrow().suchlauf().map(Suchlauf::zahl) else {
            return Editormeldung::KeineSuche;
        };
        if anstehend == 0 {
            return Editormeldung::Ersetzt { zahl: 0 };
        }

        let ersatz = self.ivars().ersatz.borrow().clone();
        let auswahl = self.ivars().text.selectedRange();
        let (zahl, punkt) = {
            let mut modell = self.ivars().modell.borrow_mut();
            // Die Abschrift steht vor der Aenderung und faellt am Ende dieses
            // Blocks; in den Stapel geht der Bereich vom ersten bis zum letzten
            // ersetzten Treffer. Siehe [`Umkehrpunkt`].
            let vorher = modell.stand().to_owned();
            let zahl = modell.alle_treffer_ersetzen(&ersatz);
            let punkt = Umkehrpunkt::zwischen(&vorher, modell.stand(), auswahl);
            (zahl, punkt)
        };
        // Ohne Treffer hat sich der Stand nicht bewegt, und die Flaeche neu zu
        // beschreiben kostete den Rueckgaengigverlauf fuer nichts. Erreichbar ist
        // der Zweig nach der Abfrage oben nicht mehr: `Suchlauf::zahl` und
        // `suche::alle_ersetzen` zaehlen mit **derselben** Funktion
        // (`suche::alle`) im **selben** Stand, also ist `zahl` gleich
        // `anstehend`. Er bleibt stehen, weil sein Preis eine angemeldete
        // Handlung ohne Wirkung waere, und die nimmt der Nutzer mit einem `cmd+z`
        // ins Leere hin.
        if zahl > 0 {
            let verlauf = self.verlauf_fuer_umbau(punkt);
            self.stand_erneuern(verlauf, Einsatz::Ganz);
        }
        Editormeldung::Ersetzt { zahl }
    }

    /// Waehlt den angesteuerten Treffer in der Flaeche aus, falls es einen
    /// gibt.
    ///
    /// Ohne Treffer geschieht nichts, und die Schreibmarke bleibt stehen; das
    /// fuenfte Abnahmekriterium von C5 verlangt genau das.
    fn treffer_zeigen(&self, treffer: Option<Treffer>) {
        if let Some(treffer) = treffer {
            self.stelle_zeigen(treffer.anfang, treffer.ende);
        }
    }

    /// Der Satz ueber den laufenden Suchlauf (C5).
    ///
    /// **Gebaut wird er im Modell**, weil dort steht, wie viele Treffer es gibt
    /// und der wievielte ansteht; diese Funktion waehlt allein zwischen "es
    /// laeuft eine Suche" und "es laeuft keine".
    fn suchmeldung(&self) -> Editormeldung {
        match self.ivars().modell.borrow().suchlauf() {
            Some(lauf) => Editormeldung::Suchstand {
                satz: lauf.meldung(),
            },
            None => Editormeldung::KeineSuche,
        }
    }

    // ------------------------------------------------------------------
    // Die beiden Ansichten (C3)
    // ------------------------------------------------------------------

    /// Wechselt zwischen Rohansicht und Formatansicht (C3).
    ///
    /// **Der ganze Wechsel ist ein Ruf ins Modell und ein Nachziehen der
    /// Darstellung.** Der Textspeicher wird dabei nicht angefasst, und deshalb
    /// kann der Wechsel nichts verlieren: es gibt keinen zweiten Textbestand, in
    /// den etwas verlorengehen koennte, und
    /// [`Editormodell::ansicht_umschalten`] fasst weder den Stand noch die
    /// Abweichungsmarke an. Das zehnte Abnahmekriterium von C3 ist damit eine
    /// Eigenschaft der Bauart und keine Zusage der Sorgfalt.
    ///
    /// **Die Schreibmarke bleibt, wo sie ist**, und zwar ohne eigenen Bau: sie
    /// haengt an Zeichenstellen des Textspeichers, und der bleibt Zeichen fuer
    /// Zeichen derselbe. Das elfte Abnahmekriterium von C3 faellt daraus an.
    ///
    /// **Eine laufende Zelle wird zuerst uebernommen** (C6.7), denn der Wechsel
    /// blendet die Tabelle aus, und ihr getippter Text stuende sonst in einem
    /// Feldeditor, den niemand mehr sieht. Wird sie abgewiesen, unterbleibt der
    /// Wechsel, und die Antwort ist der Grund; sonst ist sie `None`, weil der
    /// Wechsel sichtbar genug ist.
    #[must_use = "eine abgewiesene Zelle haelt den Wechsel an, und der Grund gehoert in die Statuszeile"]
    pub fn ansicht_umschalten(&self) -> Option<Editormeldung> {
        if let Zellenausgang::Abgewiesen(meldung) = self.zelle_uebernehmen() {
            return Some(meldung);
        }
        // `let _ =`: die Antwort ist die neue Ansicht, und die liest
        // `darstellung_nachziehen` gleich darunter selbst aus dem Modell. Ein
        // zweiter Weg dorthin waere die Gelegenheit, beide auseinanderlaufen zu
        // lassen.
        // Steht eine CSV als Text, weil sie keine Tabelle ergab, versucht der
        // Wechsel die Tabelle erneut, statt die Ansicht umzustellen: der
        // Nutzer sieht schon den Text, und die Ansicht bleibt seine Wahl fuer
        // jede folgende Datei. Sonst wechselt die Ansicht.
        let erneut = self
            .ivars()
            .trenntext
            .borrow_mut()
            .as_mut()
            .is_some_and(|lage| std::mem::replace(&mut lage.verweigert, false));
        if !erneut {
            let _ = self.ivars().modell.borrow_mut().ansicht_umschalten();
        }
        // Eine CSV, die sich nicht als Tabelle zeigen laesst, steht als Text,
        // und der Grund geht als Antwort nach oben (E3, E9).
        let verweigert = self.tabellenform_pruefen();
        self.darstellung_nachziehen();
        // Die Tabelle einer CSV ist in der Rohansicht nicht nachgezogen
        // worden (E9); sie entsteht hier aus dem Stand, den das Tippen dort
        // hinterlassen hat. Fuer jede andere Datei laedt der Nachzug nichts
        // neu, weil ihre Zeilen schon stehen.
        self.tabelle_nachziehen();
        self.flaeche_waehlen();
        verweigert
    }

    /// Setzt Grundschrift, Umbruch und Merkmale auf die gewaehlte Ansicht (C3).
    ///
    /// **Die eine Stelle, an der die Darstellung entsteht.** Ihre Aufrufer sind
    /// der Ansichtswechsel und, ueber [`Self::stand_erneuern`], jeder Wechsel
    /// des Gehaltenen: der Aufbau, ein gelungenes Oeffnen, das Schliessen, das
    /// Umkehren, das Richten der Zeilenenden und das Ersetzen. Alle stellen
    /// dieselbe Frage — welche Ansicht, welche Datei —, und eine zweite Stelle
    /// daneben waere die erste Gelegenheit, sie verschieden zu beantworten.
    ///
    /// **Eine Zahl steht hier nicht.** Sie sprach von vier Aufrufern und zaehlte
    /// den Zweig ueber [`Self::stand_erneuern`] als einen mit
    /// (`issues/260826-1327_*_stand-erneuern-nennt-drei-rufer-der-baum-traegt-sechs-und-bauen-und-schliessen-wiederholen-seinen-rumpf.md`);
    /// `grep -n 'darstellung_nachziehen(' crates/krk-ui/src/appkit/editor.rs`
    /// nennt die unmittelbaren Rufer.
    ///
    /// Die drei Sachen, die sich aendern, stehen in `### Frage 7` des Plans: die
    /// Schrift, der Umbruch und die Merkmale. Sie werden hier in dieser
    /// Reihenfolge gesetzt, und die Reihenfolge zaehlt: `setFont:` und
    /// `setTextColor:` einer `NSTextView` schreiben ueber den **ganzen**
    /// Textspeicher, also muessen sie vor den Auszeichnungen stehen, die
    /// einzelne Stellen davon ueberschreiben.
    ///
    /// **Die Einfaerbung kommt nicht von hier, sondern spaeter.** Sie laeuft auf
    /// einem Arbeitsfaden (0,3 MB/s, gemessen; siehe `crate::hervorhebung`), und
    /// diese Funktion fordert sie nur an. Bis sie eintrifft, steht der Text in
    /// der Grundfarbe da — dieselbe Spanne, die schon beim Lesen einer grossen
    /// Datei vergeht, und aus demselben Grund.
    fn darstellung_nachziehen(&self) {
        let ansicht = self.dargestellte_ansicht();
        let art = {
            let modell = self.ivars().modell.borrow();
            crate::hervorhebung::art(modell.pfad(), modell.typ())
        };

        self.grundschrift_setzen(ansicht, art);
        self.umbruch_setzen(ansicht == Ansicht::Format);
        textmerkmale::zuruecksetzen(&self.ivars().text, ansicht, art);

        match ansicht {
            Ansicht::Format => self.einfaerbung_anfordern(),
            // Die Rohansicht zeigt die Zeichen ohne Einfaerbung; ein laufender
            // Faden hat nichts mehr abzuliefern und faellt mit seinem
            // Empfaenger.
            Ansicht::Roh => {
                *self.ivars().einfaerbung.borrow_mut() = None;
                *self.ivars().einfaerbungsstand.borrow_mut() = None;
                self.ivars().einfaerbung_erneut.set(false);
            }
        }

        self.nummernspalte_nachziehen();
    }

    /// Setzt die Grundschrift der Flaeche und damit auch die des naechsten
    /// Anschlags (C3).
    ///
    /// **Eine Regel und keine drei.** Fest geschrieben wird, was Zeichen fuer
    /// Zeichen gelesen wird: die Rohansicht immer, und die Formatansicht bei
    /// Code. Alles Uebrige — einfacher Text und Markdown — bekommt die
    /// Systemschrift mit dem Lesezuschlag aus [`super::textmerkmale`]. Das ist
    /// die "lesbare Schriftgroesse", die C3 fuer einfachen Text zusagt, und
    /// zugleich die Grundschrift, ueber der die Markdown-Ueberschriften ihre
    /// Stufen haben.
    ///
    /// `setFont:` schreibt ueber den ganzen Textspeicher **und** setzt die
    /// Merkmale des naechsten Anschlags. Beides ist gewollt: ohne das zweite
    /// truege ein neu getipptes Zeichen die Schrift der vorigen Ansicht.
    /// Gesetzt wird ueber [`textmerkmale::grund_vorgeben`], das zur Schrift den
    /// Grundabsatz als Vorgabe legt; sonst tabbte getippter Text in einer leer
    /// geoeffneten Datei auf die 28-Punkt-Stopps des Systems.
    fn grundschrift_setzen(&self, ansicht: Ansicht, art: Darstellungsart) {
        textmerkmale::grund_vorgeben(&self.ivars().text, ansicht, art);
        // Die Systemfarbe und nicht die der Tafel: sie loest sich in Hell wie in
        // Dunkel gegen den Grund der Flaeche auf, und der Grund bleibt nach S34
        // die Systemfarbe. Aus der Tafel kommen allein die Vordergrundfarben
        // der Wortarten, und die setzt die Einfaerbung darueber.
        self.ivars().text.setTextColor(Some(&NSColor::textColor()));
    }

    /// Schaltet den Umbruch am Fensterrand ein oder aus (C3).
    ///
    /// Die Rohansicht zeigt die Zeichen der Datei, also auch ihre Zeilenlaengen:
    /// ohne Umbruch und mit einem waagerechten Schieber. Die Formatansicht
    /// bricht am Fensterrand um, wie C3 es fuer einfachen Text ausdruecklich
    /// zusagt und wie es fuer die beiden anderen Besetzungen ebenso gilt.
    ///
    /// **Der Rahmen der Flaeche wird beim Einschalten zurueckgesetzt.** In der
    /// Rohansicht waechst sie mit der laengsten Zeile; bliebe sie so breit,
    /// laege der Umbruchrand ausserhalb des Sichtbaren, und der Umbruch griffe
    /// erst beim naechsten Auslegen aus einem anderen Anlass.
    fn umbruch_setzen(&self, umbruch: bool) {
        let text = &self.ivars().text;
        let Some(rolle) = text.enclosingScrollView() else {
            return;
        };
        let breite = rolle.contentSize().width;
        rolle.setHasHorizontalScroller(!umbruch);
        text.setHorizontallyResizable(!umbruch);
        // SAFETY: Der Behaelter wird von der Flaeche selbst mitgebracht und hier
        // nur eingestellt; kein fremdes Objekt wird gehalten.
        if let Some(behaelter) = unsafe { text.textContainer() } {
            behaelter.setWidthTracksTextView(umbruch);
            // `setSize:` und nicht `setContainerSize:`: der Kopf des Systems
            // fuehrt jeden Namen auf „containerSize" seit 10.11 als weich
            // abgekuendigt und verweist auf `-size`
            // (`NSTextContainer.h`, am 260826 gelesen). Die Bedeutung ist
            // dieselbe; die amtliche Abkuendigung kaeme ohne Warnung des
            // Uebersetzers, weil `objc2` keine Verfuegbarkeitsangaben fuehrt.
            behaelter.setSize(if umbruch {
                NSSize::new(breite, f64::MAX)
            } else {
                NSSize::new(f64::MAX, f64::MAX)
            });
        }
        if umbruch {
            let hoehe = text.frame().size.height;
            text.setFrameSize(NSSize::new(breite, hoehe));
        }
    }

    /// Fordert eine Einfaerbung des gehaltenen Standes an (C3).
    ///
    /// **Hoechstens ein Faden zur Zeit.** Laeuft schon einer, wird kein zweiter
    /// gestartet, sondern nur vermerkt, dass sein Ergebnis ueberholt sein wird;
    /// er wird dann nach seiner Rueckkehr sofort wiederholt. Damit kostet ein
    /// Tastendruck waehrend eines laufenden Laufs nichts, und der Nutzer bekommt
    /// die Einfaerbung des letzten Standes statt der jedes Zwischenstandes.
    ///
    /// **Die Rohansicht fordert nie an**, und die Abfrage steht hier und nicht
    /// bei den drei Aufrufern. Sie zeigt die Zeichen der Datei ohne
    /// Einfaerbung; eine Anfrage von dort brachte eine Lieferung zurueck, und
    /// [`Self::formatierung_anwenden`] faerbte die Rohansicht ein. Der Weg ist
    /// erreichbar, seit [`Self::text_zurueckschreiben`] bei jedem Anschlag
    /// anfordert — dort wird nicht nach der Ansicht gefragt, sondern gemeldet,
    /// dass sich der Text geaendert hat.
    ///
    /// Ohne gehaltene Datei geschieht ebenso nichts: es gibt keinen Pfad, an dem
    /// die Kiste eine Sprache erkennen koennte, und nichts einzufaerben. Der
    /// aufgehobene Stand faellt dann mit, weil er zu einer Datei gehoerte, die
    /// der Editor nicht mehr haelt.
    ///
    /// **Der aufgehobene Stand wandert in den Lauf hinein.** Er ist die Vorlage,
    /// aus der [`crate::hervorhebung::fortschreiben`] den unveraenderten Anfang
    /// und den unveraenderten Schwanz uebernimmt; ohne ihn kostete jeder
    /// Anschlag einen vollen Durchgang. Wo er zwischen zwei Laeufen wohnt und
    /// wann er faellt, steht an [`EditorIvars::einfaerbungsstand`].
    ///
    /// # Die Uebergabe an den Faden ist eine zweite Abschrift, und der Preis ist
    /// angenommen
    ///
    /// `modell.stand().to_owned()` unten ist eine zweite vollstaendige Abschrift
    /// des Standes, bis 16 MB, und sie steht auf dem Hauptfaden. Die erste ist
    /// das Umschreiben aus UTF-16 am Kopf von [`Self::text_zurueckschreiben`],
    /// das 96 % des Anschlags traegt und dort mit Zahlen steht
    /// (`issues/260809-2322_*_der-ganze-stand-geht-je-tastendruck-durch-bearbeiten.md`).
    /// Diese zweite ist **nicht** gemessen; sie ist ein `memcpy` und keine
    /// Umschreibung, liegt also unterhalb der ersten, und wie weit darunter,
    /// sagt keine Reihe dieses Baums.
    ///
    /// **Der Satz „kostet nichts, solange schon eine laeuft" gilt der Anfrage
    /// und nicht der Abschrift.** Laeuft schon ein Faden, kehrt diese Funktion
    /// vor der Abschrift zurueck. Nur der Anschlag, der einen Lauf **startet**,
    /// zahlt sie — bei einem Nutzer, der schneller tippt als der Einfaerbungslauf
    /// zurueckkehrt, also nicht jeder.
    ///
    /// **Billiger ginge es nur mit einem `Arc<str>` fuer den gehaltenen Stand**,
    /// und das ist eine Aenderung am [`Editormodell`], die derselbe Datensatz
    /// als zu teuer fuehrt: der Rueckweg aus der Flaeche bekaeme einen zweiten
    /// Eingang und eine zweite Wahrheit darueber, was der gehaltene Stand ist.
    /// Gemeldet war der fehlende Satz als
    /// `issues/260826-1327_*_die-anfrage-der-einfaerbung-schreibt-je-anschlag-den-ganzen-stand-ein-zweites-mal-ab.md`.
    fn einfaerbung_anfordern(&self) {
        if self.ivars().einfaerbung.borrow().is_some() {
            self.ivars().einfaerbung_erneut.set(true);
            return;
        }
        let angaben = {
            let modell = self.ivars().modell.borrow();
            // Eine CSV- oder TSV-Datei zeigt die Textflaeche allein in der
            // Rohansicht, also nie eingefaerbt; in der Formatansicht steht
            // die Tabelle davor. Eingefaerbt wuerde sonst je Tabellenhandlung
            // die ganze Datei, fuer eine ausgeblendete Flaeche.
            if !modell.haelt_datei()
                || modell.ansicht() != Ansicht::Format
                || modell.trenntext().is_some()
            {
                None
            } else {
                Some((
                    modell.stand().to_owned(),
                    modell.pfad().map(Path::to_path_buf),
                    modell.typ(),
                ))
            }
        };
        let Some((stand, pfad, typ)) = angaben else {
            if !self.ivars().modell.borrow().haelt_datei() {
                *self.ivars().einfaerbungsstand.borrow_mut() = None;
            }
            return;
        };
        let vorlage = self.ivars().einfaerbungsstand.borrow_mut().take();
        let vorgang =
            Einfaerbungsvorgang::starten(vorlage, stand, pfad, typ, self.ivars().tafel.get());
        *self.ivars().einfaerbung.borrow_mut() = Some(vorgang);
        self.ivars().einfaerbung_erneut.set(false);
        self.takt_starten();
    }

    /// Holt die Meldung des Einfaerbungsfadens ab (C3).
    ///
    /// **Ein ueberholtes Ergebnis wird nicht angewendet, sondern fallengelassen
    /// und sofort neu angefordert.** Es waere nicht nur veraltet: seine Bereiche
    /// zeigten in einen Text, der inzwischen kuerzer sein kann, und ein
    /// `NSRange` hinter dem Text beantwortet AppKit mit einer
    /// Objective-C-Ausnahme. Die ist in Rust nicht zu fangen und beendet das
    /// Programm.
    ///
    /// **Fallen laesst es allein seine Formatierung, nicht seinen aufgehobenen
    /// Stand.** Der Stand beschreibt einen Text, der wirklich gerechnet worden
    /// ist, und ist damit auch fuer den ueberholten Fall die richtige Vorlage:
    /// der naechste Lauf schreibt von ihm auf den heutigen Text fort. Ihn
    /// zusammen mit der Formatierung wegzuwerfen kostete jeden zweiten Anschlag
    /// einen vollen Durchgang.
    ///
    /// **Angewendet wird aus einer eigenen Bindung und nicht aus der Zelle
    /// heraus.** [`Self::formatierung_anwenden`] ruft in das Textsystem, und ein
    /// Weg von dort hierher zurueck nahme eine zweite Ausleihe derselben Zelle;
    /// dieselbe Regel wie bei jeder anderen Ausleihe in dieser Datei.
    fn einfaerbung_einziehen(&self) {
        let abholung = {
            let vorgang = self.ivars().einfaerbung.borrow();
            match vorgang.as_ref() {
                Some(vorgang) => vorgang.abholen(),
                None => return,
            }
        };
        match abholung {
            Abholung::Laeuft => {}
            // Der Faden ist ohne Meldung gefallen; darauf zu warten hat keinen
            // Sinn mehr. Derselbe Zweig und derselbe Grund wie beim Lesevorgang.
            // Der Faden ist mit der Vorlage gefallen; der naechste Lauf rechnet
            // deshalb von vorn.
            Abholung::Weggefallen => {
                *self.ivars().einfaerbung.borrow_mut() = None;
                self.ivars().einfaerbung_erneut.set(false);
            }
            Abholung::Fertig(stand) => {
                *self.ivars().einfaerbung.borrow_mut() = None;
                let stand = *stand;
                let ueberholt = self.ivars().einfaerbung_erneut.replace(false);
                if !ueberholt {
                    self.formatierung_anwenden(stand.formatierung());
                }
                *self.ivars().einfaerbungsstand.borrow_mut() = Some(stand);
                if ueberholt {
                    self.einfaerbung_anfordern();
                }
            }
        }
    }

    /// Traegt eine fertige Formatierung in die Flaeche (C3).
    ///
    /// **Drei Schritte und kein vierter.** Die Umsetzung selbst wohnt in
    /// [`super::textmerkmale`], weil Editor und Vorschau dieselbe brauchen und
    /// zwei davon zwei Wahrheiten waeren; hier steht allein, was diese Flaeche
    /// beisteuert. Erst die beiden Angaben aus dem Modell, und die Ausleihe
    /// endet **vor** dem Ruf: die Umsetzung ruft in das Textsystem, und ein
    /// gehaltener `RefCell`-Ausleihschein waere die erste Gelegenheit fuer einen
    /// Programmabbruch, wenn AppKit auf dem Weg zurueckmeldet.
    ///
    /// **Nachgezogen wird nur, wenn gesetzt wurde.** Die Auszeichnungen aendern
    /// die Zeilenkaesten, und die Nummern stuenden sonst neben dem zuletzt
    /// gezeichneten Umbruch. Hat der Guertel in
    /// [`super::textmerkmale::anwenden`] die Lieferung abgewiesen, ist an der
    /// Flaeche nichts geschehen und nichts nachzuziehen.
    fn formatierung_anwenden(&self, formatierung: &Formatierung) {
        let ansicht = self.dargestellte_ansicht();
        let art = {
            let modell = self.ivars().modell.borrow();
            crate::hervorhebung::art(modell.pfad(), modell.typ())
        };
        if textmerkmale::anwenden(&self.ivars().text, formatierung, art, ansicht) {
            self.nummernspalte_nachziehen();
        }
    }

    /// Zieht die Farbtafel auf das gewechselte Erscheinungsbild nach (S34).
    ///
    /// Gerufen von [`Editorsicht`], der einen Stelle, an der AppKit den Wechsel
    /// meldet. Hat sich die Tafel nicht geaendert, geschieht nichts: die Meldung
    /// kommt auch bei Wechseln, die Hell und Dunkel nicht betreffen, und ein
    /// Einfaerbungslauf ueber eine Datei von 16 MB ist kein Preis fuer nichts.
    ///
    /// Ob ueberhaupt einzufaerben ist, fragt
    /// [`Self::einfaerbung_anfordern`] und nicht diese Stelle; die Antwort
    /// steht dort einmal.
    fn erscheinung_nachziehen(&self) {
        let neue = textmerkmale::tafel_der_erscheinung(&self.ivars().bereich);
        if neue == self.ivars().tafel.get() {
            return;
        }
        self.ivars().tafel.set(neue);
        self.einfaerbung_anfordern();
    }

    /// Laesst die Nummernspalte neu zeichnen.
    ///
    /// Umbruch und Schrift aendern die Zeilenkaesten des Layoutverwalters, ohne
    /// dass der Textspeicher eine Meldung verschickt, an der die Spalte es
    /// bemerken koennte; ohne diesen Ruf zeigte die Formatansicht die Nummern
    /// des zuletzt gezeichneten Umbruchs, und das fuenfte Abnahmekriterium von
    /// C10 waere gebrochen. Der Vermerk stammt aus S46.
    fn nummernspalte_nachziehen(&self) {
        if let Some(rolle) = self.ivars().text.enclosingScrollView() {
            nummernspalte::spalte_neu_zeichnen(&rolle);
        }
    }
}

/// Was am Kopf des Editorbereichs steht (C4).
///
/// **Eine reine Funktion, damit die Anzeige des ungesicherten Standes ohne
/// Fenster abzunehmen ist.** Sie bekommt die beiden Angaben und gibt die Zeile;
/// woher die Angaben kommen und wohin die Zeile geht, steht in
/// [`Editorbereich::kopf_nachziehen`].
///
/// **Der Name und nicht der Pfad.** Der volle Pfad steht seit S48 im
/// Fenstertitel, solange der Fokus im Editor steht; ihn hier zu wiederholen
/// braechte zwei Anzeigen derselben Angabe und liesse in einem schmalen Editor
/// den Namen als erstes wegfallen. Ein Pfad ohne letzten Bestandteil ist auf
/// dem Mac kein Ziel des Editors; kaeme trotzdem einer, steht er ganz da, statt
/// dass der Kopf leer bliebe.
///
/// Ohne Datei bleibt der Kopf leer: der Editor zeigt dann nichts, was einen
/// Namen haette, und ein Platzhalter waere ein Wort ueber ein Nichts.
#[must_use]
fn kopfzeile(pfad: Option<&Path>, ungesichert: bool) -> String {
    let Some(pfad) = pfad else {
        return String::new();
    };
    let name = pfad.file_name().map_or_else(
        || pfad.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    );
    if ungesichert {
        format!("{ABWEICHUNGSZEICHEN} {name}")
    } else {
        name
    }
}

/// Baut den Kopf: eine einzeilige Beschriftung ueber der Textflaeche.
///
/// **Dieselben beiden Masse wie die Statuszeile der Dateifenster**, Hoehe und
/// Einzug, und aus demselben Grund: es ist dieselbe Form, naemlich eine Zeile
/// in der kleinen Systemschrift am Rand eines Bereichs. Zwei eigene Zahlen
/// daneben waeren zwei Antworten auf dieselbe Frage, und der Nutzer saehe zwei
/// verschieden hohe Streifen nebeneinander.
///
/// Die Farbe ist die zurueckgenommene Beschriftungsfarbe, wie bei der
/// Statuszeile ohne Meldung: der Kopf ist eine Angabe und keine Warnung. Das
/// Abweichungszeichen traegt die Aussage, nicht die Farbe; damit haengt sie
/// nicht am Farbsehen.
fn kopf_bauen(mtm: MainThreadMarker) -> Retained<NSTextField> {
    let kopf = NSTextField::labelWithString(ns_string!(""), mtm);
    kopf.setFont(Some(&NSFont::systemFontOfSize(
        NSFont::smallSystemFontSize(),
    )));
    kopf.setTextColor(Some(&NSColor::secondaryLabelColor()));
    kopf.setAlignment(NSTextAlignment::Left);
    kopf.setMaximumNumberOfLines(1);
    // Am oberen Rand festgemacht, in der Breite mitwachsend: der Abstand nach
    // unten ist beweglich, der nach oben nicht.
    kopf.setAutoresizingMask(
        NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewMinYMargin,
    );
    kopf
}

/// Baut die Textflaeche: eine editierbare `NSTextView` in einer
/// Bildlaufansicht.
///
/// Editierbar und auswaehlbar, waehrend die Textanzeige der Vorschau
/// (`super::vorschau`) seit der Runde 14 auswaehlbar, aber nicht bearbeitbar
/// ist. **Der Unterschied ist damit nur noch einer**, und es ist der, der die
/// beiden Flaechen unterscheidet: der Editor bearbeitet, die Vorschau zeigt.
///
/// Beide nehmen damit den Fokus als Textsystem — der Editor, weil er ihn
/// braucht, die Vorschau, weil eine auswaehlbare Flaeche ihn nimmt und die
/// Runde 14 das in Kauf genommen hat. Der Fokusvorbehalt laesst deshalb beide
/// ueber die Naemlichkeitsfrage aus dem Modulkopf durch; bis zu jener Runde war
/// die Textflaeche des Editors die einzige, die er so durchliess.
///
/// Die Schrift ist die der Rohansicht, also die feste Schreibmaschinenschrift
/// des Nutzers. **Sie kommt aus [`super::textmerkmale::grundschrift`] und nicht
/// aus einer eigenen Wahl**, wie in der Textanzeige der Vorschau: bis zum
/// 260907 stand hier `userFixedPitchFontOfSize(systemFontSize())`
/// ausgeschrieben, und damit baute die Flaeche in einer anderen Groesse auf, als
/// [`Editorbereich::darstellung_nachziehen`] gleich darauf setzte. Die
/// Mindestbreite des Bereichs (320 Punkte) ist an der groesseren Schrift von
/// damals gerechnet und traegt in der heutigen entsprechend mehr Zeichen.
fn textflaeche_bauen(
    mtm: MainThreadMarker,
    rahmen: NSRect,
) -> (Retained<NSScrollView>, Retained<NSTextView>) {
    let rolle = NSScrollView::initWithFrame(NSScrollView::alloc(mtm), rahmen);
    rolle.setHasVerticalScroller(true);
    rolle.setAutohidesScrollers(true);
    rolle.setAutoresizingMask(
        NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable,
    );

    let text = NSTextView::initWithFrame(NSTextView::alloc(mtm), rahmen);
    text.setEditable(true);
    text.setSelectable(true);
    // Reiner Text, und die sieben Automatiken aus: der gesicherte Stand ist der
    // getippte. Der Grund steht im Modulkopf, die Zeilen selbst seit der Runde 9
    // in `super::textautomatik`, der einen Antwort fuer jede bearbeitbare
    // Flaeche dieses Programms.
    textautomatik::automatiken_abschalten(&text);
    // Ohne diese Zeile traegt die Textansicht keine einzige
    // Rueckgaengig-Handlung, und die beiden Menueeintraege aus S7 finden am
    // Ende der Antwortkette einen leeren Verwalter vor. `allowsUndo` steht bei
    // einer programmatisch erzeugten `NSTextView` ab Werk auf `NO`; die
    // Menueseite derselben Sache steht in `super::menue`.
    text.setAllowsUndo(true);
    // Und ohne diese Zeile kommt keine dieser Handlungen im Modell an. Der
    // Rueckweg aus der Flaeche ist `textDidChange:`, und eine `NSTextView` auf
    // TextKit 2 verschickt es bei einem `undo` **nicht**; auf TextKit 1 verschickt
    // sie genau eines, mit dem schon zurueckgenommenen Text. Gemessen am 260810 auf
    // macOS 15.7.7 (Build 24G720), dreimal reproduziert, einziger Unterschied der
    // Zugriff auf `layoutManager`. Der Zugriff ist der Umschalter: er laesst AppKit
    // auf den aelteren `NSLayoutManager` zurueckfallen.
    //
    // Bis zum 260810-1243 stand hier keine Zeile, und der Rueckfall entstand als
    // **Nebenwirkung** von `textmerkmale::zuruecksetzen` und der Nummernspalte, die den
    // Verwalter aus einem anderen Grund anfassen. Wer die Nummernspalte auf
    // `NSTextLayoutManager` nachzieht — der Weg, den Apple fuer neue Arbeit
    // vorsieht —, bekaeme einen gruenen Bau, gruene Proben und ein `cmd+s`, das
    // den zurueckgenommenen Text sichert. Deshalb steht der Rueckfall hier als
    // Absicht mit ihrem Grund und nicht dort als Folge
    // (`issues/260810-1243_*_dass-ein-cmd-z-ueberhaupt-im-modell-ankommt-haengt-an-textkit-1-und-das-steht-nirgends-als-tragend.md`).
    //
    // SAFETY: Der Verwalter gehoert der Flaeche, die ihn hier selbst anlegt; er
    // wird nur erfragt und nicht gehalten.
    let _ = unsafe { text.layoutManager() };
    text.setVerticallyResizable(true);
    text.setHorizontallyResizable(false);
    text.setMinSize(NSSize::ZERO);
    text.setMaxSize(NSSize::new(f64::MAX, f64::MAX));
    text.setAutoresizingMask(NSAutoresizingMaskOptions::ViewWidthSizable);
    textmerkmale::grund_vorgeben(&text, Ansicht::Roh, Darstellungsart::EinfacherText);
    rolle.setDocumentView(Some(&text));
    // Die Nummernspalte aus C10, dieselbe Klasse, die die Vorschau einhaengt.
    // Sie steht im Editor immer: der Spec laesst sie nicht abschalten, und der
    // Editor zeigt ausschliesslich den Inhalt einer Datei.
    Nummernspalte::einhaengen(mtm, &rolle, &text);
    (rolle, text)
}

/// Leert Rueckgaengig- und Wiederherstellungsstapel eines Verwalters.
///
/// **Der Aufrufer ist einer**, [`Editorbereich::stand_einsetzen`], und der Grund
/// steht dort. Hier steht, was die Funktion vom Verwalter annimmt und was sie
/// von ihm nicht annimmt.
///
/// **`None` ist keine Ausnahme, sondern der Normalfall vor dem Einhaengen.**
/// `NSResponder::undoManager` geht die Antwortkette hinauf und findet den
/// Verwalter erst, wenn die Flaeche in einem Fenster steht; der erste Aufruf
/// aus [`Editorbereich::bauen`] kommt davor. Dort ist nichts zu leeren, weil die
/// Flaeche noch leer ist.
///
/// **Eine offene Gruppe haelt sie nicht auf.** `setString:` faellt mitten in die
/// Ereignisbehandlung, und `NSUndoManager` gruppiert ab Werk je Ereignis: zur
/// Aufrufzeit kann eine Gruppe offen stehen. `removeAllActions` raeumt beide
/// Stapel **und** die offene Gruppe ab; `endUndoGrouping` an derselben Stelle
/// wuerde ohne offene Gruppe eine Ausnahme werfen. **Drei Pruefungen messen
/// das, und die Arbeitsteilung unter ihnen gehoert dazu**, weil sie bis zum
/// 260810 eine Luecke hatte
/// (`issues/260810-0420_*_die-beiden-rueckgaengigproben-schalten-die-betriebsart-ab-die-sie-messen-sollen.md`):
/// die beiden `…_traegt_keine_rueckgaengig_handlung_mehr` und
/// `…_traegt_auch_eine_offene_gruppe_nicht_mehr` messen eine **von Hand**
/// geoeffnete Gruppe bei abgeschalteter Ereignisgruppierung, und
/// `ein_geleerter_stapel_ueberlebt_auch_die_ereignisgruppierung` misst die
/// Betriebsart der Laufzeit, also `groupsByEvent = true` samt einem Umlauf der
/// Laufschleife danach.
///
/// **Der Verwalter gehoert dem Fenster und nicht der Textflaeche.** Wer sonst
/// noch in demselben Fenster Rueckgaengig-Handlungen anmeldet, verliert sie
/// hier mit. **Heute ist das niemand, und das ist gemessen und nicht
/// geschlossen** — am 260810 auf macOS 15.7.7 (Build 24G720), nachdem die
/// Begruendung an dieser Stelle ueber die falsche Flaeche gefuehrt worden war
/// (`issues/260810-0419_*_der-rueckgaengigverwalter-des-fensters-traegt-auch-den-feldeditor-der-umbenennung.md`).
/// Die Flaeche, um die es geht, ist nicht das Suchfeld, sondern das
/// beschreibbare Namensfeld der Umbenennung aus C4 der Runde 1
/// (`super::tabelle`, `feld.setEditable(true)`); ein `NSTextField` bekommt beim
/// Bearbeiten den Feldeditor des **Fensters**, und der ist selbst eine
/// `NSTextView`. Gemessen wurde an einem Fenster mit beidem darin:
///
/// ```text
///   Verwalter des Feldeditors      NSCellUndoManager   ─┐ zwei Objekte,
///   Verwalter des Fensters         NSUndoManager       ─┘ nicht dasselbe
///   removeAllActions am Fenster ─> Feldeditor: canUndo bleibt wahr
///   undo im Feld danach         ─> der getippte Name ist zurueckgenommen
/// ```
///
/// Der Feldeditor bekommt seinen Verwalter also von der `NSTextField`, die ihn
/// ausleiht, und nicht aus der Antwortkette. Damit ist die Textflaeche des
/// Editors die einzige in KRK, die diesen Verwalter benutzt, und dieser Ruf
/// nimmt niemandem etwas fort.
///
/// **Die Grenze liesse sich fuer diese Flaeche enger ziehen, und sie ist es
/// nicht.** `undoManagerForTextView:` am Delegierten gaebe ihr einen
/// **eigenen** Verwalter, und dass er vom Menue aus erreichbar bliebe, ist
/// mitgemessen: `undo:` beantwortet in der ganzen Antwortkette allein
/// `NSWindow` — nicht `NSTextView`, nicht `NSApplication`, nicht
/// `NSResponder` —, und `NSWindow` nimmt dabei den Verwalter des
/// **Ersthelfers** und nicht seinen eigenen. **Genommen wird der Weg von der
/// Quicknote** ([`super::quicknote`], `verwalter_fuer`): ihre Flaeche ist eine
/// gewoehnliche `NSTextView` und bekommt ihren eigenen Verwalter ueber den
/// Delegierten, damit ihr Tippen nicht in diesem Verwalter landet und ein
/// Leeren hier ihren Stapel nicht mitnimmt. Dass `cmd+z` auch bei leerem
/// eigenem Stapel nicht bis zu diesem Verwalter durchgreift, ist am 260927
/// gemessen (`messungen/260927-0232-quicknote-rueckgaengig.txt`): der Eintrag
/// ist dann grau, und an der Pruefung vorbei nimmt `NSWindow.undo:` den
/// eigenen Verwalter und tut nichts. Die Textflaeche des Editors selbst bleibt
/// am Verwalter des Fensters.
///
/// **Fuer einen Feldeditor gilt die Regel vom Verwalter des Ersthelfers nicht
/// in der Richtung `cmd+z`**, gemessen am 260926
/// (`messungen/260926-0828-zellen-rueckgaengig.txt`): ist sein eigener Stapel
/// leer, nimmt `NSWindow.undo:` die naechste Handlung aus **diesem** Verwalter
/// zurueck, und ein ueberschriebenes `undoManager` am Feldeditor aendert daran
/// nichts. Die Zellen der Eintragstabelle haben deshalb einen eigenen
/// Feldeditor, der `undo:` selbst beantwortet
/// ([`super::eintragsansicht::Zelleneditor`]).
fn rueckgaengigstapel_leeren(verwalter: Option<&NSUndoManager>) {
    if let Some(verwalter) = verwalter {
        verwalter.removeAllActions();
    }
}

#[cfg(test)]
pub(super) use tests::HAUPTFADENPROBEN;

/// Die Meldungen sind reine Werte und brauchen kein Fenster; deshalb stehen die
/// Pruefungen hier und nicht unter `Nutzerarbeit`.
#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::ffi::{CStr, CString, c_uint};
    use std::io::Write;
    use std::path::PathBuf;
    use std::rc::Rc;

    use krk_core::text::marke::wiederfinden;
    use krk_core::text::suche;
    use objc2::runtime::{AnyClass, AnyProtocol, Sel};
    use objc2_app_kit::{NSResponder, NSTextInputTraitType, NSWritingToolsBehavior};
    use objc2_foundation::NSNumber;

    use krk_core::heimordner::eintraege::geheimnisse::Feld;

    use super::*;
    // Die lesende Seite der Merkmalsfrage bildet denselben Setzernamen wie die
    // setzende; seit der Runde 9 wohnt er in `super::super::textautomatik`.
    use super::super::textautomatik::setzername;

    use super::super::hauptfaden::{Probe, hauptfadenprobe};

    /// Die Proben dieses Moduls, die AppKit bauen und deshalb im Pruefziel
    /// `hauptfaden` auf dem Hauptfaden laufen und nicht unter `libtest`.
    ///
    /// Eine Funktion `fn(MainThreadMarker)` dieses Moduls, die hier fehlt, ist im
    /// Bau von `libtest` toter Code und macht `make lint` rot.
    pub(crate) const HAUPTFADENPROBEN: &[Probe] = &[
        hauptfadenprobe!(beim_tausch_ist_die_neue_flaeche_sichtbar_bevor_der_ersthelfer_uebergeht),
        hauptfadenprobe!(die_flaeche_der_quicknote_ist_reiner_text_mit_eigenem_verwalter),
        hauptfadenprobe!(die_abgeschalteten_stehen_an_der_gebauten_flaeche_auf_aus),
        hauptfadenprobe!(die_sammeltuer_ist_eine_sicht_auf_dieselben_bits),
        hauptfadenprobe!(ein_geleerter_stapel_traegt_keine_rueckgaengig_handlung_mehr),
        hauptfadenprobe!(ein_geleerter_stapel_traegt_auch_eine_offene_gruppe_nicht_mehr),
        hauptfadenprobe!(ein_geleerter_stapel_ueberlebt_auch_die_ereignisgruppierung),
        hauptfadenprobe!(eine_anmeldung_nach_dem_leeren_steht_im_stapel),
        hauptfadenprobe!(der_verwalter_gibt_den_block_auf_allen_vier_wegen_frei),
        hauptfadenprobe!(
            eine_anmeldung_waehrend_eines_rueckgaengig_landet_im_wiederherstellungsstapel
        ),
        hauptfadenprobe!(der_zelleneditor_schaltet_die_automatiken_bei_jedem_beginn_wieder_ab),
        hauptfadenprobe!(die_gegenstandslosen_stehen_unberuehrt_und_ihr_traeger_steht_aus),
        hauptfadenprobe!(die_gebaute_flaeche_steht_auf_textkit_1),
        hauptfadenprobe!(jede_zweite_tuer_und_ihre_erste_legen_einander_um),
        hauptfadenprobe!(die_erste_tuer_kann_default_weder_herstellen_noch_anzeigen),
        hauptfadenprobe!(der_vorgabewert_der_schreibwerkzeuge_ueberlaesst_dem_system_die_wahl),
        hauptfadenprobe!(die_tabelle_zeigt_die_zeilen_des_standes),
        hauptfadenprobe!(textflaeche_und_tabelle_finden_denselben_verwalter),
        hauptfadenprobe!(
            die_laufende_zelle_wird_vor_dem_ersten_zeichen_erkannt_und_ein_fremdes_feld_nicht
        ),
        hauptfadenprobe!(
            eine_endende_zelle_wird_geprueft_einmal_festgeschrieben_und_zeigt_die_ableitung
        ),
        hauptfadenprobe!(esc_verwirft_die_aufgabenzelle_und_laesst_den_stand),
        hauptfadenprobe!(
            das_ankreuzfeld_ruft_abhaken_mit_seiner_zeile_und_zeigt_danach_die_ableitung
        ),
        hauptfadenprobe!(der_klick_ins_ankreuzfeld_holt_den_fokus_in_die_tabelle),
        hauptfadenprobe!(nach_dem_neuladen_ist_eine_zeile_gewaehlt),
        hauptfadenprobe!(ein_doppelklick_unter_die_zeilen_legt_an_und_die_kopfzeile_nicht),
        hauptfadenprobe!(den_eigenen_feldeditor_bekommen_allein_die_felder_der_eintragstabelle),
        hauptfadenprobe!(cmd_z_in_der_zelle_endet_am_anfang_der_zelle_und_laesst_den_umbau),
        hauptfadenprobe!(umkehren_und_eine_eingetroffene_datei_lassen_keine_offene_zelle_stehen),
        hauptfadenprobe!(eine_csv_oeffnet_als_tabelle_mit_spalten_aus_der_datei),
        hauptfadenprobe!(
            der_kopf_zeigt_buchstabe_und_text_der_ersten_zeile_und_die_erste_zeile_bleibt_zeile
        ),
        hauptfadenprobe!(nur_die_trenntextform_rollt_waagerecht),
        hauptfadenprobe!(
            messung_der_csv_tabelle_an_16_mib,
            ignoriert = "Messprobe, im Bericht von Schritt 3 genannt"
        ),
        hauptfadenprobe!(
            messung_der_breitesten_tabelle,
            ignoriert = "Messprobe, im Bericht von Schritt 3 genannt"
        ),
        hauptfadenprobe!(ein_klick_auf_den_kopf_waehlt_die_spalte_und_auf_die_nummer_die_zeile),
        hauptfadenprobe!(cmd_c_legt_den_bereich_als_tsv_ab),
        hauptfadenprobe!(die_uebrigen_arten_behalten_ihre_zeilenauswahl),
        hauptfadenprobe!(eine_neue_csv_beginnt_mit_anfangsbreiten_und_bei_a1),
        hauptfadenprobe!(die_pfeile_bewegen_die_auswahl_und_return_oeffnet_ihre_zelle),
        hauptfadenprobe!(die_reihe_des_protokolls_folgt_datei_und_form),
    ];

    fn pfad() -> PathBuf {
        PathBuf::from("/tmp/probe.txt")
    }

    /// Das zehnte Abnahmekriterium von C2: jede Abweisung nennt ihren Grund,
    /// und "zu gross" ist von "nicht als Text lesbar" zu unterscheiden.
    #[test]
    fn die_drei_abweisungsgruende_tragen_drei_verschiedene_saetze() {
        let saetze = [
            Editormeldung::Abgewiesen(Abweisung::KeinGueltigesZiel {
                pfad: pfad(),
                grund: "ein Ordner".into(),
                mangel: false,
            })
            .text(),
            Editormeldung::Abgewiesen(Abweisung::ZuGross {
                pfad: pfad(),
                groesse: 20 * 1024 * 1024,
            })
            .text(),
            Editormeldung::Abgewiesen(Abweisung::NichtAlsTextLesbar { pfad: pfad() }).text(),
        ];
        for satz in &saetze {
            assert!(
                !satz.is_empty(),
                "kommentarlos nichts zu sagen ist unzulässig"
            );
        }
        assert_ne!(saetze[0], saetze[1]);
        assert_ne!(saetze[1], saetze[2]);
        assert_ne!(saetze[0], saetze[2]);
    }

    /// Das achte Abnahmekriterium von C6: nur der Fehlschlag meldet, und er
    /// meldet, dass die Stelle sich geaendert hat.
    #[test]
    fn allein_die_nicht_wiedergefundene_markenstelle_meldet_sich() {
        let text = "eins\nzwei\ndrei\n";
        // Der gemerkte Inhalt steht auf der gemerkten Nummer.
        assert_eq!(
            Editormeldung::markenstelle(&wiederfinden(text, 2, "zwei")),
            None
        );
        // Er steht daneben und wird im Fenster wiedergefunden.
        assert_eq!(
            Editormeldung::markenstelle(&wiederfinden(text, 1, "drei")),
            None
        );
        // Er ist fort: die Marke fuehrt trotzdem, und der Sprung meldet sich.
        let sprung = wiederfinden(text, 2, "vier");
        assert_eq!(sprung.fund, Fund::NichtGefunden);
        let meldung = Editormeldung::markenstelle(&sprung)
            .expect("ein nicht wiedergefundener Inhalt meldet sich");
        assert_eq!(
            meldung,
            Editormeldung::MarkenstelleGeaendert {
                zeile: 2,
                lage: Zeilenlage::Getroffen,
            }
        );
        assert!(
            meldung.text().contains('2'),
            "die Meldung nennt die Zeile, an die sie geführt hat"
        );
    }

    /// Der zusammengesetzte Fall aus
    /// `issues/260809-1631_*_ein-markensprung-kann-zwei-meldungen-zugleich-haben-und-die-zeile-traegt-eine.md`:
    /// die gemerkte Stelle ist fort **und** die Datei ist kuerzer als die
    /// gemerkte Nummer. Ein Satz sagt beides, und keine der beiden Auskuenfte
    /// faellt weg.
    #[test]
    fn eine_marke_auf_eine_gekuerzte_datei_meldet_beide_auskuenfte_in_einem_satz() {
        let text = "eins\nzwei\ndrei\n";
        let sprung = wiederfinden(text, 500, "Zeile 500");
        assert_eq!(sprung.fund, Fund::NichtGefunden);
        assert_eq!(sprung.sprung.lage, Zeilenlage::HinterDerLetzten);

        let satz = Editormeldung::markenstelle(&sprung)
            .expect("der zusammengesetzte Fall meldet sich")
            .text();
        assert!(
            satz.contains("geändert"),
            "die erste Auskunft steht im Satz: {satz}"
        );
        assert!(
            satz.contains("500") && satz.contains("Dateiende"),
            "die zweite Auskunft steht im selben Satz: {satz}"
        );
    }

    /// Die dritte Lage, erreichbar allein aus einer von Hand geaenderten
    /// `bookmarks.toml` mit `zeile = 0`. Auch sie bekommt ihren eigenen Satz,
    /// statt in einen der beiden anderen zu fallen.
    #[test]
    fn eine_gemerkte_nummer_null_meldet_den_dateianfang() {
        let text = "eins\nzwei\ndrei\n";
        let sprung = wiederfinden(text, 0, "kommt nicht vor");
        assert_eq!(sprung.sprung.lage, Zeilenlage::VorDerErsten);

        let satz = Editormeldung::markenstelle(&sprung)
            .expect("auch die Nummer 0 meldet sich")
            .text();
        assert!(satz.contains("geändert"), "{satz}");
        assert!(satz.contains("Dateianfang"), "{satz}");
    }

    /// Die drei Saetze des Markensprungs sind verschieden. Ohne diese Probe
    /// koennte eine Lage still den Satz einer anderen bekommen.
    #[test]
    fn die_drei_lagen_des_markensprungs_tragen_drei_verschiedene_saetze() {
        let saetze: Vec<String> = [
            Zeilenlage::Getroffen,
            Zeilenlage::VorDerErsten,
            Zeilenlage::HinterDerLetzten,
        ]
        .into_iter()
        .map(|lage| Editormeldung::MarkenstelleGeaendert { zeile: 7, lage }.text())
        .collect();
        assert_ne!(saetze[0], saetze[1]);
        assert_ne!(saetze[1], saetze[2]);
        assert_ne!(saetze[0], saetze[2]);
    }

    /// C4: beide Ausgaenge des Sicherns melden sich, und sie melden
    /// Verschiedenes.
    ///
    /// Der Grund des Fehlschlags kommt fertig aus dem Modell; geprueft wird
    /// hier, dass die Meldung ihn unveraendert weitergibt, statt einen zweiten
    /// Satz daneben zu bauen.
    #[test]
    fn das_sichern_meldet_gelingen_und_fehlschlag_verschieden() {
        let gelungen = Editormeldung::Gesichert { pfad: pfad() }.text();
        assert!(
            gelungen.contains("probe.txt"),
            "die Meldung nennt die geschriebene Datei: {gelungen}"
        );

        let grund = "/tmp/probe.txt ließ sich nicht sichern: Permission denied";
        let gescheitert = Editormeldung::SichernGescheitert {
            grund: grund.to_owned(),
        }
        .text();
        assert_eq!(
            gescheitert, grund,
            "der Grund des Modells geht unverändert durch"
        );
        assert_ne!(gelungen, gescheitert);
    }

    /// C5 verlangt beim Zeilensprung, dass der Grund genannt wird, statt
    /// kommentarlos nichts zu tun. Die drei Faelle, in denen die Nummer keine
    /// Zeile bezeichnet, tragen deshalb drei verschiedene Saetze.
    #[test]
    fn die_drei_verfehlten_zeilenspruenge_tragen_drei_verschiedene_saetze() {
        let saetze = [
            Editormeldung::KeineZeilennummer {
                eingabe: "zwölf".to_owned(),
            }
            .text(),
            Editormeldung::ZeileVorDerErsten.text(),
            Editormeldung::ZeileHinterDerLetzten { zeilenzahl: 42 }.text(),
        ];
        for satz in &saetze {
            assert!(
                !satz.is_empty(),
                "kommentarlos nichts zu sagen ist unzulässig"
            );
        }
        assert!(
            saetze[0].contains("zwölf"),
            "die Meldung nennt, was der Nutzer geschrieben hat: {}",
            saetze[0]
        );
        assert!(
            saetze[2].contains("42"),
            "die Meldung nennt die Zeilenzahl der Datei: {}",
            saetze[2]
        );
        assert_ne!(saetze[0], saetze[1]);
        assert_ne!(saetze[1], saetze[2]);
        assert_ne!(saetze[0], saetze[2]);
    }

    /// C5 verlangt, dass die Suche Trefferzahl und Stelle nennt und dass eine
    /// erfolglose Suche sich meldet. Beide Saetze baut das Modell; geprueft wird
    /// hier, dass die Meldung sie unveraendert weitergibt.
    #[test]
    fn der_suchstand_gibt_den_satz_des_modells_unveraendert_weiter() {
        let satz = "Treffer 2 von 7";
        assert_eq!(
            Editormeldung::Suchstand {
                satz: satz.to_owned()
            }
            .text(),
            satz
        );
        assert_ne!(
            Editormeldung::KeineSuche.text(),
            satz,
            "eine gar nicht laufende Suche ist etwas anderes als eine ohne Treffer"
        );
        assert!(!Editormeldung::KeineSuche.text().is_empty());
    }

    /// C5 verlangt, dass das Ersetzen aller Treffer ihre Zahl nennt. Die drei
    /// Zahlformen sind verschieden, und keine ist leer.
    #[test]
    fn das_sammelersetzen_nennt_die_zahl_in_jeder_form() {
        let keiner = Editormeldung::Ersetzt { zahl: 0 }.text();
        let einer = Editormeldung::Ersetzt { zahl: 1 }.text();
        let viele = Editormeldung::Ersetzt { zahl: 7 }.text();
        assert!(!keiner.is_empty());
        assert_ne!(keiner, einer);
        assert_ne!(einer, viele);
        assert!(
            viele.contains('7'),
            "die Meldung nennt die Zahl der ersetzten Treffer: {viele}"
        );
    }

    /// Das zweite Abnahmekriterium von C4, an der Stelle gemessen, an der der
    /// Satz entsteht: der Kopf traegt den Namen, und ein ungesicherter Stand
    /// setzt ein Zeichen davor.
    #[test]
    fn der_kopf_zeigt_den_namen_und_bei_abweichung_ein_zeichen() {
        let pfad = PathBuf::from("/tmp/tief/lies.md");

        assert_eq!(kopfzeile(Some(&pfad), false), "lies.md");
        let abweichend = kopfzeile(Some(&pfad), true);
        assert_ne!(
            abweichend, "lies.md",
            "ein ungesicherter Stand ist am Kopf zu sehen"
        );
        assert!(abweichend.contains("lies.md"), "der Name bleibt lesbar");
        assert!(
            abweichend.starts_with(ABWEICHUNGSZEICHEN),
            "das Zeichen steht vorn, wo eine Kürzung von rechts es nicht erreicht: {abweichend}"
        );
    }

    /// Der Kopf nennt den Namen und nicht den Pfad; den vollen Pfad traegt der
    /// Fenstertitel aus C11.
    #[test]
    fn der_kopf_nennt_den_namen_und_nicht_den_pfad() {
        let pfad = PathBuf::from("/Users/jemand/Projekte/krk/lies.md");
        assert_eq!(kopfzeile(Some(&pfad), false), "lies.md");
    }

    /// Ohne gehaltene Datei bleibt der Kopf leer.
    #[test]
    fn ohne_datei_bleibt_der_kopf_leer() {
        assert_eq!(kopfzeile(None, false), "");
        assert_eq!(
            kopfzeile(None, true),
            "",
            "ohne Datei gibt es auch nichts, was abweichen könnte"
        );
    }

    /// Der Defekt 260810-0215, in der Rechnung nachgespielt, die
    /// [`Editorbereich::flaeche_richten`] fuehrt.
    ///
    /// Das Fenster fehlt dieser Pruefung, die beiden Zeichenketten nicht: die
    /// Textflaeche steht als gewoehnliches `String` da, und was `setString:`
    /// spaeter tut, steht hier als Zuweisung. Gemessen wird, was der Defekt
    /// benennt — dass dieselbe Stelle in beiden Texten auf dasselbe zeigt.
    #[test]
    fn nach_einem_eingefuegten_crlf_zeigt_dieselbe_stelle_in_beiden_texten_auf_dasselbe() {
        // Was eine `NSTextView` nach dem Einfuegen aus einer Windows-Quelle
        // traegt, und wo AppKit die Schreibmarke danach hat: hinter dem
        // Eingefuegten.
        let mut flaeche = String::from("erste\r\nzweite\r\ndritte");
        let schreibmarke = koordinaten::in_utf16(&flaeche, &[13])[0];

        let mut modell = Editormodell::neu(crate::heimgriff::ungelesen());
        assert!(
            modell.bearbeiten(flaeche.clone()),
            "das Modell verlangt, die Flaeche nachzuziehen"
        );
        assert_eq!(modell.stand(), "erste\nzweite\ndritte");

        // Ungerichtet: die Schreibmarke steht in der Flaeche hinter „zweite“,
        // dieselbe Zahl zeigt im Stand aber schon in die dritte Zeile.
        let ungerichtet = koordinaten::in_bytes(modell.stand(), schreibmarke);
        assert_eq!(&flaeche[..13], "erste\r\nzweite");
        assert_eq!(
            &modell.stand()[..ungerichtet],
            "erste\nzweite\n",
            "genau das ist die Abweichung, die 260810-0215 benennt"
        );

        // Gerichtet: die Stelle wird mitgerechnet, dann bekommt die Flaeche den
        // Stand — dieselben zwei Schritte wie in `flaeche_richten`.
        let versatz = datei::versatz_nach_der_wandlung(
            &flaeche,
            koordinaten::in_bytes(&flaeche, schreibmarke),
            modell.stand(),
        );
        flaeche = modell.stand().to_owned();

        assert_eq!(flaeche, modell.stand(), "beide tragen dieselben Zeichen");
        assert_eq!(
            &modell.stand()[..versatz],
            "erste\nzweite",
            "die Schreibmarke steht wieder, wo der Nutzer sie hatte"
        );

        // Und von jetzt an trifft jede Stelle des Standes in der Flaeche
        // dieselbe: das ist die Zusage, auf der Zeilensprung, Suche,
        // Markensprung und die Schreibmarkenzeile rechnen.
        for stelle in (0..=modell.stand().len()).filter(|s| modell.stand().is_char_boundary(*s)) {
            let in_der_flaeche = koordinaten::in_utf16(&flaeche, &[stelle])[0];
            assert_eq!(
                koordinaten::in_bytes(modell.stand(), in_der_flaeche),
                stelle,
                "die Stelle {stelle} kommt nicht zurueck"
            );
        }
    }

    /// Die Staende, an denen der Umkehrpunkt geprueft wird: je ein Paar aus
    /// `vorher` und `nachher` samt einem Wort, das sagt, was dazwischen geschah.
    ///
    /// Die Liste deckt die Faelle, in denen ein Schnitt auf Byteebene falsch
    /// laege: mehrbytige Zeichen unmittelbar an der Aenderung, ein Zeichen, das
    /// durch ein anderes derselben Bytelaenge ersetzt wird, eine Aenderung am
    /// Anfang, eine am Ende, der leere Text in beide Richtungen und ein Austausch
    /// des ganzen Textes.
    const UMKEHRFAELLE: &[(&str, &str, &str)] = &[
        ("ein Treffer in der Mitte", "eins foo zwei", "eins bar zwei"),
        ("laenger geworden", "eins foo zwei", "eins barbar zwei"),
        ("kuerzer geworden", "eins foobar zwei", "eins f zwei"),
        ("am Anfang eingefuegt", "zwei", "eins zwei"),
        ("am Ende angehaengt", "eins", "eins zwei"),
        ("ganz ersetzt", "eins", "zwei"),
        ("aus nichts", "", "eins"),
        ("zu nichts", "eins", ""),
        ("unveraendert", "eins", "eins"),
        (
            "Umlaute rings um die Stelle",
            "gröÖßer foo ächz",
            "gröÖßer bar ächz",
        ),
        ("ein Zeichen gegen ein gleich langes", "ä", "ö"),
        ("Bildzeichen ausserhalb der BMP", "a🌍b", "a🌦b"),
        (
            "mehrere Stellen auf einmal, wie beim Sammelersetzen",
            "a foo b foo c foo d",
            "a bar b bar c bar d",
        ),
        ("nur Zeilenenden", "eins\nzwei\n", "eins\n\nzwei\n"),
    ];

    /// Der Umkehrpunkt haelt den geaenderten Bereich und nicht den ganzen Stand
    /// (Defekt 260810-1241).
    ///
    /// **Gemessen an der Editorgrenze und nicht geschaetzt.** Gerechnet wird an
    /// einem Stand von `krk_core::text::datei::EDITORGRENZE` Bytes mit **einer**
    /// Ersetzung darin — dem Weg, den C5 mit `shift+cmd+r` selbst anbietet — und
    /// verglichen wird gegen das, was die Darstellung bis zum 260810-1241 hielt:
    /// eine Abschrift des ganzen Standes je Handlung.
    ///
    /// Die Probe haelt den Bau an, sobald der Punkt wieder mit der Dateigroesse
    /// waechst. Die Schranke ist der Kilobyte-Sprung: sie faellt aus, wenn ein
    /// Punkt an einer Datei von 16 MB mehr als 1 kB haelt, und laesst offen, wie
    /// genau der Bereich zugeschnitten ist.
    #[test]
    fn ein_umkehrpunkt_traegt_den_geaenderten_bereich_und_nicht_den_ganzen_stand() {
        let haelfte = usize::try_from(datei::EDITORGRENZE / 2).expect("16 MB passen in usize");
        let vorher = format!("{}foo{}", "a".repeat(haelfte), "b".repeat(haelfte));
        let nachher = vorher.replacen("foo", "quux", 1);

        let punkt = Umkehrpunkt::zwischen(&vorher, &nachher, NSRange::new(0, 0));
        let vorher_je_handlung = vorher.len();
        let jetzt_je_handlung = punkt.getragene_bytes();

        assert_eq!(
            jetzt_je_handlung, 3,
            "der Punkt haelt mehr als das ersetzte `foo`: {jetzt_je_handlung} Bytes"
        );
        assert!(
            jetzt_je_handlung < 1024,
            "eine Handlung haelt an einer Datei von {vorher_je_handlung} Bytes wieder \
             {jetzt_je_handlung} Bytes — der Stapel des NSUndoManager hat keine Tiefengrenze, \
             also ist das die Dateigroesse mal der Zahl der Handlungen (260810-1241)"
        );
        // Der Fall des Datensatzes: hundert Ersetzungen hintereinander.
        assert!(
            jetzt_je_handlung * 100 < vorher_je_handlung / 1024,
            "hundert Handlungen halten {} Bytes; vor dem Umbau waren es {} Bytes",
            jetzt_je_handlung * 100,
            vorher_je_handlung * 100
        );
        assert_eq!(
            punkt.angewandt_auf(&nachher),
            vorher,
            "der Punkt stellt den Stand nicht zeichengleich wieder her"
        );
    }

    /// Der Stapel haelt hoechstens das Budget und die letzte Handlung (Defekt
    /// 260810-1314).
    ///
    /// # Der Fall, den sie faehrt
    ///
    /// Der des Datensatzes, und an der Editorgrenze gemessen statt an einem
    /// kleinen Stellvertreter: eine Datei von `krk_core::text::datei::EDITORGRENZE`
    /// Bytes, ein `a` nahe dem Anfang und ein `a` nahe dem Ende, Ersatztext `aa`.
    /// Der Bereich zwischen dem ersten und dem letzten Treffer ist damit die ganze
    /// Datei — genau der Fall, in dem die Darstellung des Umkehrpunkts aus
    /// `260810-1241` nichts einspart —, und weil der Ersatztext den Suchtext
    /// enthaelt, findet jeder weitere Ruf wieder Treffer.
    ///
    /// Ersetzt wird mit `krk_core::text::suche::alle_ersetzen`, also mit der
    /// Funktion, die hinter `ctrl+cmd+r` steht. Die Staende sind deshalb die, die
    /// der Befehl herstellt, und nicht von Hand gebaute daneben.
    ///
    /// # Was sie misst und was sie nicht schaetzt
    ///
    /// Zwei Durchgaenge ueber dieselbe Folge von Rufen. Der erste haelt die Punkte
    /// nicht und summiert allein ihre Bytes: ohne Budget faellt keiner von ihnen,
    /// also **ist** diese Summe, was der Stapel bis zum 260810-1314 hielt. Der
    /// zweite haelt sie wirklich, in einem `Vec`, das [`Verlauf::TraegtNurDiese`]
    /// leert, bevor es die Handlung darauf legt — dieselbe Reihenfolge wie in
    /// [`Editorbereich::stand_einsetzen`] —, und liest den Zaehler ab, den
    /// [`Stapellast`] fuehrt. Gemessen wird also die Zahl, die auch im Betrieb
    /// entscheidet.
    #[test]
    fn der_stapel_haelt_hoechstens_das_budget_und_die_letzte_handlung() {
        /// So viele Rufe, wie die Rechnung braucht: mit dem zweiten greift das
        /// Budget, der dritte zeigt, dass es weiter greift. Mehr kosteten hier
        /// allein Laufzeit, denn jeder Ruf laeuft dreimal ueber 16 MB.
        const RUFE: usize = 3;

        let grenze = usize::try_from(datei::EDITORGRENZE).expect("16 MB passen in usize");
        let anfangsstand = format!("a{}a", "b".repeat(grenze - 2));
        let auswahl = NSRange::new(0, 0);

        let mut je_ruf = Vec::new();
        let mut stand = anfangsstand.clone();
        for _ in 0..RUFE {
            let neu = suche::alle_ersetzen(&stand, "a", "aa").stand;
            je_ruf.push(Umkehrpunkt::zwischen(&stand, &neu, auswahl).getragene_bytes());
            stand = neu;
        }
        let ohne_budget: usize = je_ruf.iter().sum();
        let groesster = *je_ruf.iter().max().expect("mindestens ein Ruf");

        let zaehler = Rc::new(Cell::new(0));
        let mut stapel: Vec<Stapellast> = Vec::new();
        let mut geraeumt = 0;
        let mut stand = anfangsstand;
        let mut voriger = String::new();
        for _ in 0..RUFE {
            let neu = suche::alle_ersetzen(&stand, "a", "aa").stand;
            let punkt = Umkehrpunkt::zwischen(&stand, &neu, auswahl);
            match verlauf_fuer_umbau(punkt, zaehler.get()) {
                Verlauf::Traegt(punkt) => stapel.push(Stapellast::angemeldet(punkt, &zaehler)),
                Verlauf::TraegtNurDiese(punkt) => {
                    stapel.clear();
                    stapel.push(Stapellast::angemeldet(punkt, &zaehler));
                    geraeumt += 1;
                }
                Verlauf::Faellt => unreachable!("ein Ersetzen laesst den Verlauf nicht fallen"),
            }
            voriger = std::mem::replace(&mut stand, neu);
        }
        let mit_budget = zaehler.get();

        println!(
            "{RUFE} Rufe an einer Datei von {grenze} Bytes: je Ruf {je_ruf:?} Bytes, \
             ohne Budget {ohne_budget} Bytes, mit Budget {mit_budget} Bytes, \
             {geraeumt} mal geraeumt"
        );
        // Die Zahl je Ruf steht fest, und daran haengt die Hochrechnung im
        // Datensatz: hundert Rufe halten ohne Budget hundertmal diese Zahl, mit
        // Budget weiter eine. Waechst oder faellt sie zwischen den Rufen, ist die
        // Hochrechnung keine Multiplikation mehr und der Datensatz zu berichtigen.
        assert!(
            je_ruf.iter().all(|bytes| *bytes == groesster),
            "die Rufe halten verschieden viel: {je_ruf:?}"
        );
        assert!(
            ohne_budget > STAPELBUDGET,
            "die Probe misst den Fall nicht: {ohne_budget} Bytes bleiben unter dem Budget von \
             {STAPELBUDGET}, also greift es nie"
        );
        assert!(
            mit_budget <= STAPELBUDGET + groesster,
            "der Stapel haelt {mit_budget} Bytes und damit mehr als das Budget von \
             {STAPELBUDGET} samt der groessten Handlung von {groesster} (260810-1314)"
        );
        assert!(
            mit_budget < ohne_budget,
            "das Budget spart nichts: {mit_budget} gegen {ohne_budget} Bytes"
        );

        // Ruecknehmbar bleibt der letzte Ruf, und das ist die Zusage aus C5, die
        // das Raeumen nicht antasten darf.
        let letzter = stapel.last().expect("der letzte Ruf steht im Stapel");
        assert_eq!(
            letzter.punkt.angewandt_auf(&stand),
            voriger,
            "das letzte Sammelersetzen ist nicht mehr zuruecknehmbar"
        );

        drop(stapel);
        assert_eq!(
            zaehler.get(),
            0,
            "der Zaehler steht nicht wieder auf null, nachdem der Stapel fort ist"
        );
    }

    /// Das Tippen bleibt unbegrenzt, und der Zaehler ist der Grund.
    ///
    /// **Sie misst eine Abwesenheit**, und deshalb steht sie hier: das Budget
    /// greift ueber [`Stapellast`], und eine Handlung, die die `NSTextView` fuer
    /// einen Anschlag selbst anmeldet, geht durch keine [`Stapellast`]. Ein
    /// Zaehler, der bei null steht, kann keine Raeumung ausloesen — `0` plus ein
    /// Punkt von drei Bytes liegt unter jedem Budget.
    ///
    /// Der Gegenweg dazu waere `setLevelsOfUndo`, und der Grund gegen ihn steht an
    /// [`Umkehrpunkt`]: eine Tiefengrenze gilt fuer den ganzen Verwalter und traefe
    /// das Tippen mit.
    #[test]
    fn ein_gewoehnlicher_umbau_bleibt_neben_dem_verlauf_und_erst_der_volle_stapel_wird_geraeumt() {
        let punkt = Umkehrpunkt::zwischen("eins foo zwei", "eins bar zwei", NSRange::new(0, 0));
        assert_eq!(punkt.getragene_bytes(), 3, "der Punkt haelt mehr als `foo`");
        assert!(
            matches!(verlauf_fuer_umbau(punkt, 0), Verlauf::Traegt(_)),
            "ein Umbau von drei Bytes raeumt den Verlauf"
        );

        // Und die Gegenrichtung: voll ist voll, gleich wie klein der Umbau ist.
        let punkt = Umkehrpunkt::zwischen("eins foo zwei", "eins bar zwei", NSRange::new(0, 0));
        assert!(
            matches!(
                verlauf_fuer_umbau(punkt, STAPELBUDGET),
                Verlauf::TraegtNurDiese(_)
            ),
            "ein voller Stapel nimmt noch eine Handlung dazu"
        );
    }

    /// Der Punkt stellt jeden Stand zeichengleich wieder her, und sein Gegenweg
    /// fuehrt zurueck.
    ///
    /// **Beide Richtungen in einer Probe**, weil sie in [`Editorbereich::umkehren`]
    /// dieselbe Zeile sind: der Gegenweg entsteht dort aus dem gehaltenen und dem
    /// wiederhergestellten Stand, und ein `shift+cmd+z` wendet ihn an. Faellt eine
    /// der beiden Richtungen aus, ist `cmd+z` und `shift+cmd+z` nicht mehr
    /// gegeneinander lauffaehig.
    #[test]
    fn ein_umkehrpunkt_und_sein_gegenweg_stellen_beide_staende_zeichengleich_her() {
        for (was, vorher, nachher) in UMKEHRFAELLE {
            let auswahl = NSRange::new(0, 0);
            let punkt = Umkehrpunkt::zwischen(vorher, nachher, auswahl);
            let zurueck = punkt.angewandt_auf(nachher);
            assert_eq!(&zurueck, vorher, "{was}: das Rueckgaengig trifft nicht");

            let gegenweg = Umkehrpunkt::zwischen(nachher, &zurueck, auswahl);
            assert_eq!(
                &gegenweg.angewandt_auf(&zurueck),
                nachher,
                "{was}: das Wiederherstellen trifft nicht"
            );
        }
    }

    /// Der Punkt bleibt in der gehaltenen Form, und deshalb meldet
    /// [`Editormodell::bearbeiten`] beim Umkehren keine Nachrichtung der Flaeche.
    ///
    /// **Daran haengt die Zusicherung in [`Editorbereich::umkehren`].** Waere der
    /// wiederhergestellte Stand nicht in gehaltener Form, wandelte das Modell ihn,
    /// und Flaeche und Stand liefen auseinander — genau der Defekt `260810-0215`,
    /// nur aus der anderen Richtung.
    #[test]
    fn ein_wiederhergestellter_stand_ist_in_gehaltener_form() {
        for (was, vorher, nachher) in UMKEHRFAELLE {
            assert!(
                datei::ist_in_gehaltener_form(vorher) && datei::ist_in_gehaltener_form(nachher),
                "{was}: die Probe misst nur Staende, die selbst gehalten sind"
            );
            let punkt = Umkehrpunkt::zwischen(vorher, nachher, NSRange::new(0, 0));
            assert!(
                datei::ist_in_gehaltener_form(&punkt.angewandt_auf(nachher)),
                "{was}: der wiederhergestellte Stand ist nicht in gehaltener Form"
            );
        }
    }

    /// Ein Verwalter fuer sich, ohne Flaeche und ohne Fenster.
    ///
    /// Den Marker bekommt er von der Probe, und die bekommt ihn vom Laeufer des
    /// Pruefziels `hauptfaden`, der den Hauptfaden mit `MainThreadMarker::new()`
    /// fragt, statt ihn zu behaupten. Bis zum 261101 nahm diese Stelle den
    /// Marker mit `new_unchecked` auf dem Faden von `libtest`; warum das endete,
    /// steht im Kopf von `super::super::hauptfaden`. Ein `NSUndoManager` haengt
    /// an keinem Fenster, sondern an der Laufschleife seines Fadens, und die
    /// Proben waehlen sie mit `setGroupsByEvent(false)` ab, wo es darauf
    /// ankommt; auf dem Hauptfaden laeuft diese Laufschleife waehrend des
    /// Pruefziels nicht.
    fn verwalter_ohne_fenster(mtm: MainThreadMarker) -> Retained<NSUndoManager> {
        NSUndoManager::new(mtm)
    }

    /// Meldet eine Rueckgaengig-Handlung an, wie eine `NSTextView` es beim
    /// Tippen tut.
    ///
    /// Die Handlung selbst tut nichts — gemessen wird, ob der Verwalter sie
    /// **hat**, nicht was sie taete.
    fn handlung_anmelden(verwalter: &NSUndoManager, ziel: &NSObject) {
        let handlung = RcBlock::new(|_ziel: NonNull<AnyObject>| {});
        // SAFETY: `ziel` ist ein NSObject und wird vom Verwalter nur als
        // Kennung gehalten; der Block spricht es nicht an.
        unsafe { verwalter.registerUndoWithTarget_handler(ziel, &handlung) };
    }

    /// Meldet eine Handlung an und schliesst ihre Gruppe **von Hand**, bei
    /// abgeschalteter Ereignisgruppierung.
    ///
    /// **Das ist nicht die Betriebsart der Laufzeit**, und der Unterschied stand
    /// bis zum 260810 nicht dabei
    /// (`issues/260810-0420_*_die-beiden-rueckgaengigproben-schalten-die-betriebsart-ab-die-sie-messen-sollen.md`).
    /// `groupsByEvent` steht ab Werk auf `true` und schliesst die Gruppe erst am
    /// Ende eines Umlaufs der Laufschleife; in einer Pruefung laeuft keine, also
    /// gaebe es hier ohne die Abschaltung nie eine geschlossene Gruppe. Die
    /// beiden Pruefungen darunter messen deshalb den **Mechanismus**
    /// `removeAllActions` an einer geschlossenen und an einer offenen Gruppe, und
    /// nicht die Betriebsart. Die Betriebsart hat ihre eigene Pruefung:
    /// [`ein_geleerter_stapel_ueberlebt_auch_die_ereignisgruppierung`].
    fn stapel_fuellen(verwalter: &NSUndoManager, ziel: &NSObject) {
        verwalter.setGroupsByEvent(false);
        verwalter.beginUndoGrouping();
        handlung_anmelden(verwalter, ziel);
        verwalter.endUndoGrouping();
        assert!(
            verwalter.canUndo(),
            "die Voraussetzung der Pruefung: der Stapel traegt eine Handlung"
        );
    }

    /// Der Defekt 260809-1727: nach einem Schreiben ueber `setString:` darf
    /// kein Rueckgaengig-Verlauf stehenbleiben, der auf den Text der vorigen
    /// Datei zeigt.
    ///
    /// Das Fenster fehlt dieser Pruefung, der Verwalter nicht: `NSUndoManager`
    /// steht fuer sich und braucht weder Flaeche noch Fenster. Gemessen wird
    /// der Schritt, den [`Editorbereich::stand_einsetzen`] seit diesem Defekt
    /// hinter `setString:` setzt.
    fn ein_geleerter_stapel_traegt_keine_rueckgaengig_handlung_mehr(mtm: MainThreadMarker) {
        let verwalter = verwalter_ohne_fenster(mtm);
        let ziel = NSObject::new();
        stapel_fuellen(&verwalter, &ziel);

        rueckgaengigstapel_leeren(Some(&verwalter));

        assert!(
            !verwalter.canUndo(),
            "nach dem Leeren zeigt keine Handlung mehr auf den vorigen Text"
        );
        assert!(
            !verwalter.canRedo(),
            "der Wiederherstellungsstapel gehoert zum selben Verlauf und faellt mit"
        );
    }

    /// Eine **offene** Gruppe haelt `removeAllActions` ebenso wenig auf wie eine
    /// geschlossene, und nichts wirft.
    ///
    /// Das ist der Grund, aus dem
    /// [`rueckgaengigstapel_leeren`] `removeAllActions` nimmt und nicht
    /// `endUndoGrouping`: das zweite verlangt eine offene Gruppe und wirft ohne
    /// eine.
    ///
    /// **Die Gruppe ist hier von Hand geoeffnet**, und das ist nicht dasselbe
    /// wie die Gruppe, die der Verwalter in der Betriebsart der Laufzeit selbst
    /// oeffnet; siehe [`stapel_fuellen`] und
    /// [`ein_geleerter_stapel_ueberlebt_auch_die_ereignisgruppierung`].
    fn ein_geleerter_stapel_traegt_auch_eine_offene_gruppe_nicht_mehr(mtm: MainThreadMarker) {
        let verwalter = verwalter_ohne_fenster(mtm);
        let ziel = NSObject::new();
        stapel_fuellen(&verwalter, &ziel);

        // Eine zweite Handlung, deren Gruppe offen bleibt.
        verwalter.beginUndoGrouping();
        handlung_anmelden(&verwalter, &ziel);

        rueckgaengigstapel_leeren(Some(&verwalter));

        assert!(
            !verwalter.canUndo(),
            "auch die offene Gruppe ist weg, nicht nur die geschlossene"
        );
        assert_eq!(
            verwalter.groupingLevel(),
            0,
            "und der Verwalter steht wieder ausserhalb jeder Gruppe"
        );
    }

    /// Dieselbe Frage in der Betriebsart, in der [`Editorbereich::stand_einsetzen`]
    /// zur Laufzeit steht: `groupsByEvent` auf dem Werkswert `true`.
    ///
    /// **Die Betriebsart ist ein anderer Mechanismus und keine Einstellung
    /// daneben.** Bei `groupsByEvent = true` oeffnet der Verwalter die Gruppe
    /// selbst bei der ersten Anmeldung und schliesst sie ueber einen Beobachter
    /// der Laufschleife am Ende des Umlaufs. Die Frage, die die beiden Pruefungen
    /// darueber nicht beantworten: findet dieser Beobachter eine Gruppe vor, die
    /// `removeAllActions` inzwischen abgeraeumt hat, und wirft er dann? Der
    /// Defekt ist
    /// `issues/260810-0420_*_die-beiden-rueckgaengigproben-schalten-die-betriebsart-ab-die-sie-messen-sollen.md`;
    /// die Antwort stand bis zum 260810 in einem Wegwerf-Programm im
    /// Sitzungsverzeichnis und steht seither hier.
    ///
    /// **Der Umlauf der Laufschleife ist der Kern dieser Pruefung.** Ohne ihn
    /// kommt der Beobachter nicht zum Zug, und dann misst sie nichts, was die
    /// beiden anderen nicht schon messen. Der Laeufer des Pruefziels
    /// `hauptfaden` faehrt seine Proben auf dem Hauptfaden, dessen Schleife
    /// zwischen den Proben niemand dreht; `NSRunLoop::currentRunLoop` liefert
    /// diese Schleife, und der Verwalter haengt seinen Beobachter beim Anmelden
    /// in genau sie ein. Ein Umlauf ohne Quelle kehrt sofort zurueck,
    /// die Zeitgrenze ist deshalb keine Wartezeit, sondern eine Obergrenze.
    fn ein_geleerter_stapel_ueberlebt_auch_die_ereignisgruppierung(mtm: MainThreadMarker) {
        let verwalter = verwalter_ohne_fenster(mtm);
        assert!(
            verwalter.groupsByEvent(),
            "der Werkswert von groupsByEvent ist true; steht er auf false, misst diese \
             Pruefung dieselbe Betriebsart wie die beiden darueber"
        );

        let ziel = NSObject::new();
        handlung_anmelden(&verwalter, &ziel);
        assert_eq!(
            verwalter.groupingLevel(),
            1,
            "der Verwalter hat die Gruppe selbst geoeffnet — genau das tut er zur Laufzeit \
             mitten in der Behandlung eines Tastendrucks"
        );
        assert!(
            verwalter.canUndo(),
            "die Voraussetzung der Pruefung: der Stapel traegt eine Handlung"
        );

        rueckgaengigstapel_leeren(Some(&verwalter));
        assert!(!verwalter.canUndo(), "die Handlung ist fort");
        assert_eq!(
            verwalter.groupingLevel(),
            0,
            "und mit ihr die Gruppe, die der Verwalter selbst geoeffnet hatte"
        );

        // Der Umlauf, in dem der Beobachter die Gruppe schliessen wollte, die es
        // nicht mehr gibt. Wirft er, faellt die Pruefung mit dem Programm.
        //
        // SAFETY: `NSDefaultRunLoopMode` ist ein Fremdsymbol von Foundation,
        // dieselbe Form wie `NSRunLoopCommonModes` beim Einzugstakt.
        let umlauf = NSRunLoop::currentRunLoop().runMode_beforeDate(
            unsafe { NSDefaultRunLoopMode },
            &NSDate::dateWithTimeIntervalSinceNow(0.05),
        );
        let _ = umlauf;

        assert_eq!(
            verwalter.groupingLevel(),
            0,
            "nach dem Umlauf steht der Verwalter ausserhalb jeder Gruppe"
        );
        assert!(
            !verwalter.canUndo(),
            "und der Umlauf hat keine Handlung zurueckgebracht"
        );
    }

    /// Ohne Verwalter geschieht nichts. Der Fall ist der Regelfall vor dem
    /// Einhaengen der Flaeche in ein Fenster, nicht ein Fehler.
    #[test]
    fn ohne_verwalter_geschieht_nichts() {
        rueckgaengigstapel_leeren(None);
    }

    /// Die Mechanik, auf der [`Verlauf::TraegtNurDiese`] ruht: eine Anmeldung
    /// **nach** `removeAllActions` steht im Stapel, wirkt, und die Handlungen
    /// davor sind fort.
    ///
    /// **Die Frage ist eine eigene und nicht schon beantwortet.**
    /// `removeAllActions` raeumt bei `groupsByEvent = true` auch die Gruppe ab,
    /// die der Verwalter mitten in der Behandlung eines Tastendrucks selbst
    /// geoeffnet hat (gemessen von
    /// [`ein_geleerter_stapel_ueberlebt_auch_die_ereignisgruppierung`]). Ob er
    /// danach im **selben** Ereignis eine neue Gruppe oeffnet und die Anmeldung
    /// annimmt, folgt daraus nicht — genau davon haengt aber ab, ob ein `cmd+z`
    /// nach einem eingefuegten `\r\n` etwas tut
    /// (`issues/260810-1044_*_ein-eingefuegtes-crlf-bleibt-nicht-ruecknehmbar-und-der-grund-liegt-am-eingang-der-flaeche.md`).
    ///
    /// Die Probe faehrt die Betriebsart der Laufzeit, samt Umlauf der
    /// Laufschleife danach: der Beobachter, der die Gruppe schliesst, kommt damit
    /// zum Zug.
    fn eine_anmeldung_nach_dem_leeren_steht_im_stapel(mtm: MainThreadMarker) {
        let verwalter = verwalter_ohne_fenster(mtm);
        assert!(
            verwalter.groupsByEvent(),
            "diese Probe misst die Betriebsart der Laufzeit"
        );
        let ziel = NSObject::new();
        let wert = Rc::new(Cell::new(2u8));

        // Was die Flaeche fuer das Einfuegen selbst angemeldet hat, und was ein
        // zweites `cmd+z` erreichen wuerde: der Stapel traegt eine Handlung, die
        // auf den ungewandelten Text zeigt.
        handlung_anmelden(&verwalter, &ziel);
        assert!(verwalter.canUndo());

        // Die Reihenfolge aus `stand_einsetzen` fuer `TraegtNurDiese`.
        rueckgaengigstapel_leeren(Some(&verwalter));
        wert_anmelden(&verwalter, &ziel, Rc::clone(&wert), 1);

        assert!(
            verwalter.canUndo(),
            "die Anmeldung nach dem Leeren steht im Stapel — ohne das taete ein cmd+z nach \
             einem eingefuegten \\r\\n weiter nichts"
        );

        // Der Umlauf, in dem der Beobachter die Gruppe schliesst, die es beim
        // Leeren nicht mehr gab.
        //
        // SAFETY: `NSDefaultRunLoopMode` ist ein Fremdsymbol von Foundation,
        // dieselbe Form wie beim Einzugstakt.
        let _ = NSRunLoop::currentRunLoop().runMode_beforeDate(
            unsafe { NSDefaultRunLoopMode },
            &NSDate::dateWithTimeIntervalSinceNow(0.05),
        );
        assert!(
            verwalter.canUndo(),
            "und der Umlauf hat sie nicht wieder fortgenommen"
        );

        verwalter.undo();
        assert_eq!(wert.get(), 1, "das Rueckgaengig hat gewirkt");
        assert!(
            !verwalter.canUndo(),
            "und ein zweites cmd+z tut nichts: die Handlung der Flaeche ist mit dem Leeren \
             gefallen, und genau das ist der benannte Preis"
        );
        assert!(
            verwalter.canRedo(),
            "der Weg zurueck steht offen, wie beim Ersetzen aus S37"
        );
    }

    /// Meldet einen Block an, der eine [`Stapellast`] traegt, und liefert deren
    /// Zaehler.
    ///
    /// Die Bauart von [`Editorbereich::umkehrung_anmelden`], auf das Zaehlen
    /// verkuerzt: der Block tut nichts, haelt aber die Last, und damit steht der
    /// Zaehler genau so lange auf den Bytes des Punktes, wie der Verwalter den
    /// Block haelt.
    fn last_anmelden(verwalter: &NSUndoManager, ziel: &NSObject) -> Rc<Cell<usize>> {
        let zaehler = Rc::new(Cell::new(0usize));
        let punkt = Umkehrpunkt::zwischen("eins foo zwei", "eins bar zwei", NSRange::new(0, 0));
        let bytes = punkt.getragene_bytes();
        assert!(
            bytes > 0,
            "die Probe misst nur einen Punkt, der ueberhaupt Bytes traegt"
        );
        let last = Stapellast::angemeldet(punkt, &zaehler);
        assert_eq!(
            zaehler.get(),
            bytes,
            "die Voraussetzung: die Anmeldung hat angetragen"
        );
        let handlung = RcBlock::new(move |_ziel: NonNull<AnyObject>| {
            // Der Block tut nichts und **haelt** die Last: genau das ist der
            // Mechanismus, den diese Probe misst.
            let _ = &last;
        });
        // SAFETY: `ziel` ist ein NSObject und wird vom Verwalter nur als Kennung
        // gehalten; der Block spricht es nicht an.
        unsafe { verwalter.registerUndoWithTarget_handler(ziel, &handlung) };
        zaehler
    }

    /// Der Verwalter gibt den angemeldeten Block auf allen vier Wegen wieder
    /// frei, und der Zaehler von [`Stapellast`] faellt mit ihm.
    ///
    /// **Die eine Annahme unter dem Budget, jetzt gemessen.** Der Kopf von
    /// [`Stapellast`] zaehlt vier Wege auf, auf denen ein `NSUndoManager` eine
    /// Handlung fallen laesst, und stuetzte sich bis zum 260907 darauf, dass er
    /// dabei auch den Block freigibt — mit der Begruendung, eine Messung
    /// braeuchte einen `MainThreadMarker`, ueber den eine offene Nutzerfrage
    /// stehe. [`verwalter_ohne_fenster`] liefert diesen Verwalter seit dem
    /// 260810, und die Messung kostet deshalb diese eine Probe und kein neues
    /// Pruefziel
    /// (`issues/260826-1327_*_die-freigabe-des-rueckgaengig-blocks-ist-mit-verwalter-ohne-fenster-messbar-und-die-begruendung-fuer-ungemessen-traegt-nicht-mehr.md`).
    ///
    /// **Jeder Weg laeuft in einem eigenen Freigabeverbund**, und das ist die
    /// zweite Auskunft dieser Probe: ohne ihn faellt der Zaehler auf keinem der
    /// vier Wege, weil der Verbund den Block bis zu seinem Ende haelt. Genau das
    /// nennt der Kopf von [`Stapellast`] unter „Genauigkeit im Augenblick
    /// leistet die Huelle ohnehin nicht"; hier ist es nachgemessen und nicht
    /// mehr fuer moeglich gehalten. Ein Umlauf der Laufschleife ersetzt den
    /// Verbund **nicht**: `runMode:beforeDate:` kehrt ohne Eingabequelle sofort
    /// zurueck, und die Probe stand auf diesem Irrtum, bevor sie stimmte.
    ///
    /// **Was ein Fehlschlag bedeutet**, steht im Kopf von [`Stapellast`]: faellt
    /// der Zaehler nicht, greift das Budget bei jedem Umbau, und der Stapel
    /// haelt statt „Budget plus eine Handlung" genau eine Handlung. Der
    /// Fehlschlag benennt also einen Preis an der Verlaufstiefe und keinen
    /// Absturz.
    ///
    /// Jeder Weg bekommt einen eigenen Verwalter: sie wirken auf denselben
    /// Stapel, und zwei Wege an einem Verwalter maessen nicht mehr, welcher von
    /// beiden freigegeben hat.
    fn der_verwalter_gibt_den_block_auf_allen_vier_wegen_frei(mtm: MainThreadMarker) {
        // Weg 3: `removeAllActions` raeumt beide Stapel.
        {
            let verwalter = verwalter_ohne_fenster(mtm);
            let ziel = NSObject::new();
            let zaehler = autoreleasepool(|_| {
                let zaehler = last_anmelden(&verwalter, &ziel);
                verwalter.removeAllActions();
                zaehler
            });
            assert_eq!(
                zaehler.get(),
                0,
                "removeAllActions gibt den Block nicht frei"
            );
        }

        // Weg 1: die Handlung wird ausgefuehrt.
        {
            let verwalter = verwalter_ohne_fenster(mtm);
            let ziel = NSObject::new();
            let zaehler = autoreleasepool(|_| {
                let zaehler = last_anmelden(&verwalter, &ziel);
                assert!(
                    verwalter.canUndo(),
                    "die Voraussetzung: der Stapel traegt sie"
                );
                verwalter.undo();
                zaehler
            });
            assert_eq!(
                zaehler.get(),
                0,
                "das ausgefuehrte Rueckgaengig gibt den Block nicht frei"
            );
        }

        // Weg 2: eine neue Anmeldung raeumt den Wiederherstellungsstapel. Die
        // erste Anmeldung geht dorthin, weil `undo` sie ausfuehrt; damit misst
        // dieser Block einen anderen Stapel als der darueber.
        {
            let verwalter = verwalter_ohne_fenster(mtm);
            let ziel = NSObject::new();
            let (erster, zweiter) = autoreleasepool(|_| {
                let erster = last_anmelden(&verwalter, &ziel);
                verwalter.undo();
                let zweiter = last_anmelden(&verwalter, &ziel);
                (erster, zweiter)
            });
            assert_eq!(
                erster.get(),
                0,
                "die neue Anmeldung raeumt den Wiederherstellungsstapel nicht"
            );
            assert!(
                zweiter.get() > 0,
                "die Probe misst nur, solange die zweite Anmeldung selbst noch steht"
            );
        }

        // Weg 4: das Objekt selbst geht fort.
        //
        // **Ohne `setGroupsByEvent(false)` misst dieser Block nichts.** Ein
        // `NSUndoManager` in der Werksbetriebsart haengt einen Beobachter in die
        // Laufschleife, und die haelt ihn damit fest; das `drop` gibt dann die
        // eine Referenz dieser Probe frei und nicht das Objekt. Der Editor
        // laesst seinen Verwalter mit dem Fenster fallen, in dem die
        // Laufschleife derselben Anwendung gehoert — hier gehoert sie dem
        // Pruefstand und ueberlebt die Probe.
        {
            let ziel = NSObject::new();
            let zaehler = autoreleasepool(|_| {
                let verwalter = verwalter_ohne_fenster(mtm);
                verwalter.setGroupsByEvent(false);
                verwalter.beginUndoGrouping();
                let zaehler = last_anmelden(&verwalter, &ziel);
                verwalter.endUndoGrouping();
                drop(verwalter);
                zaehler
            });
            assert_eq!(
                zaehler.get(),
                0,
                "der fallengelassene Verwalter gibt den Block nicht frei"
            );
        }
    }

    /// Meldet eine Handlung an, die einen Wert herstellt und dabei den Gegenweg
    /// anmeldet — die Bauart von [`Editorbereich::umkehren`], ohne Flaeche und
    /// ohne Modell.
    ///
    /// Der Zaehler steht fuer den gehaltenen Stand, den das Ersetzen aus S37 hin
    /// und her traegt; gemessen wird die Mechanik und nicht der Text.
    fn wert_anmelden(verwalter: &NSUndoManager, ziel: &NSObject, wert: Rc<Cell<u8>>, ziffer: u8) {
        let verwalter_hier = verwalter.retain();
        let ziel_hier = ziel.retain();
        let handlung = RcBlock::new(move |_ziel: NonNull<AnyObject>| {
            // Der Gegenweg zuerst, in genau der Reihenfolge, die
            // `Editorbereich::umkehren` haelt.
            let vorher = wert.get();
            wert_anmelden(&verwalter_hier, &ziel_hier, Rc::clone(&wert), vorher);
            wert.set(ziffer);
        });
        // SAFETY: `ziel` ist ein NSObject und wird vom Verwalter nur als Kennung
        // gehalten; der Block spricht es nicht an.
        unsafe { verwalter.registerUndoWithTarget_handler(ziel, &handlung) };
    }

    /// Die Mechanik, auf der das rueckgaengigfaehige Ersetzen aus S37 ruht: eine
    /// Anmeldung **waehrend** eines Rueckgaengig landet im
    /// Wiederherstellungsstapel und nicht wieder im Rueckgaengigstapel.
    ///
    /// **Ohne diese Eigenschaft gaebe es kein Wiederherstellen und moeglicherweise
    /// einen Ring.** [`Editorbereich::umkehren`] meldet den Gegenweg an, bevor es
    /// den Stand herstellt, und verlaesst sich darauf, dass `NSUndoManager` die
    /// Anmeldung in diesem Augenblick anders einordnet als sonst. Die Probe haelt
    /// die Eigenschaft fest, statt sie der Dokumentation zu entnehmen; sie
    /// braucht dafuer weder Flaeche noch Fenster, weil `NSUndoManager` fuer sich
    /// steht.
    ///
    /// **Die Ereignisgruppierung bleibt auf dem Werkswert.** `undo` schliesst
    /// eine offene Gruppe der obersten Ebene selbst, also braucht diese Probe
    /// keinen Umlauf der Laufschleife und keine Abschaltung — sie laeuft in
    /// derselben Betriebsart wie der Editor.
    fn eine_anmeldung_waehrend_eines_rueckgaengig_landet_im_wiederherstellungsstapel(
        mtm: MainThreadMarker,
    ) {
        let verwalter = verwalter_ohne_fenster(mtm);
        let ziel = NSObject::new();
        // 2 ist der Stand nach dem Ersetzen, 1 der davor.
        let wert = Rc::new(Cell::new(2u8));
        wert_anmelden(&verwalter, &ziel, Rc::clone(&wert), 1);

        assert!(
            verwalter.canUndo(),
            "die angemeldete Handlung steht im Stapel"
        );
        assert!(
            !verwalter.canRedo(),
            "und der Wiederherstellungsstapel ist leer"
        );

        verwalter.undo();
        assert_eq!(
            wert.get(),
            1,
            "das Rueckgaengig hat den vorigen Stand hergestellt"
        );
        assert!(
            verwalter.canRedo(),
            "die Anmeldung aus der Handlung steht im Wiederherstellungsstapel — ohne das \
             waere ein Ersetzen einmal zurueckzunehmen und nie wiederherzustellen"
        );
        assert!(
            !verwalter.canUndo(),
            "und sie steht nicht wieder im Rueckgaengigstapel; sonst liefe cmd+z im Kreis"
        );

        verwalter.redo();
        assert_eq!(
            wert.get(),
            2,
            "das Wiederherstellen hat den neuen Stand zurueckgebracht"
        );
        assert!(
            verwalter.canUndo(),
            "und der Weg zurueck steht wieder offen: die beiden wechseln sich ab"
        );
    }

    /// Die Namensformen, in denen `NSTextView` seine Einstellungen fuehrt — die
    /// **heuristische** Haelfte des Schnitts.
    ///
    /// Sechs sind es heute: die alte boolesche `set…Enabled:`, die dreiwertige
    /// `set…Type:` aus macOS 14, ihre Sammelform `set…Types:`, die eine
    /// `set…Behavior:` und die beiden Formen der Schreibwerkzeuge `set…Options:`
    /// und `set…Affordance:`. Der Modulkopf sagt unter „Die Namensform ist nicht
    /// der Schnitt", warum diese Aufzaehlung ein Stolperdraht ist und kein
    /// Beweis, und welche zweite Quelle daneben steht.
    ///
    /// **Drei Formen waren es bis zum 260810**, und die drei fehlenden haben je
    /// einen belegten Fall gekostet: `Types:` die Sammeltuer
    /// `setEnabledTextCheckingTypes:`, `Options:` zwei
    /// Schreibwerkzeug-Einstellungen und `Affordance:` die dritte. Wer eine
    /// siebte Form braucht, hat einen Fall dafuer — sonst waechst hier eine
    /// Liste, die immer breiter und nie vollstaendiger wird.
    const FORMEN: [&str; 6] = [
        "Enabled:",
        "Type:",
        "Types:",
        "Behavior:",
        "Options:",
        "Affordance:",
    ];

    /// Das Protokoll, dessen Mitgliedschaft ohne Namensform entscheidet — die
    /// **geschlossene** Haelfte des Schnitts.
    ///
    /// Wer hier Mitglied ist, ist eine Texteingabe-Einstellung, gleich wie der
    /// Selektor endet. Vierzehn Pflichtmerkmale fuehrt es auf diesem Geraet.
    const MERKMALSPROTOKOLL: &CStr = c"NSTextInputTraits";

    /// Wie eine Einstellung der Textflaeche zur Zusage aus C4 steht.
    ///
    /// **Fuenf Antworten, und die Aufzaehlung hat keinen Auffangzweig.** Die
    /// dritte und die vierte trennen zwei Sorten Tuer, die vor dem 260810 eine
    /// waren: eine Tuer auf **eine** Einstellung und eine Tuer auf **mehrere**.
    /// Die beiden werden verschieden nachgemessen und lassen sich deshalb nicht
    /// in einer Variante fuehren
    /// (`issues/260810-0746_*_es-gibt-eine-dritte-tuer-und-sie-liegt-ausserhalb-aller-drei-namensformen.md`).
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    enum Einordnung {
        /// [`textautomatik::automatiken_abschalten`] schaltet sie ab, das
        /// [`textflaeche_bauen`] ruft, weil sie
        /// Zeichen in den Text bringt oder aus ihm nimmt, die der Nutzer nicht
        /// getippt hat.
        ///
        /// Dass sie an der gebauten Flaeche wirklich aus steht, misst
        /// [`die_abgeschalteten_stehen_an_der_gebauten_flaeche_auf_aus`].
        Abgeschaltet,
        /// Sie darf anbleiben, weil sie den Textspeicher nicht anfasst.
        Geduldet,
        /// Zweite Tuer zu **einer** genannten Einstellung: beide legen einander
        /// um. Sie eigens zu setzen schaltete ab, was schon aus ist.
        ///
        /// Die Kopplung misst [`jede_zweite_tuer_und_ihre_erste_legen_einander_um`],
        /// je Paar einzeln und in beiden Richtungen. „Derselbe Speicher" waere
        /// eine Stufe zu stark: was die erste Tuer nicht kann, ist `Default`
        /// herstellen oder anzeigen, und das misst
        /// [`die_erste_tuer_kann_default_weder_herstellen_noch_anzeigen`].
        ZweiteTuerZu(&'static str),
        /// Eine Tuer auf **mehrere** genannte Einstellungen zugleich, naemlich
        /// die Bitmaske `setEnabledTextCheckingTypes:`.
        ///
        /// Sie wird in KRK **nicht gesetzt**: sie waere eine zweite Stelle mit
        /// einer Meinung darueber, was abgeschaltet ist, und die einzelnen
        /// Zeilen in [`textautomatik::automatiken_abschalten`] sind die erste. Dass sie auf
        /// dieselben Bits sieht, misst
        /// [`die_sammeltuer_ist_eine_sicht_auf_dieselben_bits`].
        SammeltuerZu(&'static [&'static str]),
        /// Sie beschreibt, **was** eine Faehigkeit duerfte, die an dieser Flaeche
        /// abgeschaltet ist — und traegt selbst keinen Wert, der nichts zulaesst.
        /// Genannt ist der Setzer, der die Faehigkeit abschaltet.
        ///
        /// **Der Unterschied zu [`Einordnung::ZweiteTuerZu`] ist gemessen.** Eine
        /// zweite Tuer wird vom Genannten **umgelegt**; eine gegenstandslose
        /// Einstellung bleibt stehen, wo sie stand, und verliert nur ihren
        /// Gegenstand. Beides misst
        /// [`die_gegenstandslosen_stehen_unberuehrt_und_ihr_traeger_steht_aus`].
        ///
        /// Zwei sind es, die beiden Bitmasken der Schreibwerkzeuge: ihre Null
        /// heisst `…ResultDefault`, also "das System waehlt", und nicht "nichts".
        /// [`textautomatik::automatiken_abschalten`] setzt sie deshalb **nicht**
        /// — eine Zeile waere ein Aufruf ohne Wirkung, und [`aus_bedeutet`] kennt
        /// fuer die Form `Options:` folgerichtig keinen Aus-Wert.
        Gegenstandslos(&'static str),
        /// Bekannt, benannt, und die Einordnung haengt an einer Lesart von C4,
        /// die der Nutzer zu treffen hat. Der Datensatz steht dabei.
        ///
        /// **Heute steht keine Einstellung hier, und das ist der Zustand nach
        /// einer getroffenen Entscheidung**, nicht ein leer gebliebener Platz. Die
        /// vier Schreibwerkzeug-Einstellungen standen bis zum 260810 so; die
        /// Variante bleibt, weil die naechste Lesart, die dem Nutzer gehoert,
        /// wieder eine braucht.
        #[allow(dead_code)]
        NochOffen(&'static str),
    }

    /// Jede Einstellung, die diese Laufzeit in einer der [`FORMEN`] oder als
    /// Mitglied von [`MERKMALSPROTOKOLL`] traegt, mit ihrer Antwort auf die
    /// Frage aus C4.
    ///
    /// **Sechsunddreissig waren es auf macOS 15.7.7, und die Aufstellung ist die Vorlage der
    /// Messungen und nicht ihr Nachtrag.** Was hier als `Abgeschaltet`,
    /// `ZweiteTuerZu` oder `SammeltuerZu` steht, fahren die Proben weiter unten
    /// an einer eigens gebauten `NSTextView` nach. Eine Zeile, die etwas
    /// Falsches behauptet, haelt damit den Bau an, statt eine Behauptung zu
    /// bleiben.
    ///
    /// **Abgeschaltet sind sieben.** Vier greifen beim Tippen, die fuenfte beim
    /// Einfuegen und Ausschneiden (Defekt 260809-1650), die sechste und die
    /// siebte tragen keinen booleschen Schalter und rutschten deshalb durch die
    /// Vorform dieser Probe (Defekt 260810-0416).
    ///
    /// **Geduldet sind die uebrigen**, und je Sorte aus einem eigenen Grund:
    /// - Die beiden Erkennungen zeichnen einen Fund als Verknuepfung aus und
    ///   aendern kein Zeichen; `setRichText(false)` nimmt ihnen ohnehin die
    ///   Wirkung.
    /// - Rechtschreib- und Grammatikpruefung setzen voruebergehende Merkmale
    ///   des Layoutverwalters — derselbe Schnitt, aus dem die Einfaerbung der
    ///   Formatansicht aus C3 nicht in die Datei geraet.
    /// - Die Spracherkennung waehlt, **woran** die beiden vorigen messen, und
    ///   nicht den gemessenen Text.
    /// - Die Textvervollstaendigung legt im Vorschlagsstreifen der Touch Bar
    ///   Kandidaten vor; ein Zeichen kommt erst in den Text, wenn der Nutzer
    ///   einen davon waehlt, und das ist eine Eingabe und keine Automatik.
    /// - Die Schrittsuche waehlt einen Fund aus und schreibt nicht; das
    ///   Ersetzen aus C5 laeuft nicht ueber diesen Schalter.
    /// - Die Inhaltsart (`contentType`) sagt dem System, wofuer ein Feld
    ///   gedacht ist, damit es Ausfuellvorschlaege machen kann. An KRKs Flaeche
    ///   steht sie ab Werk auf `nil`, es gibt also nichts vorzuschlagen; und
    ///   auch mit Wert traegt erst die Wahl des Nutzers Zeichen ein.
    /// - Die sieben aus `NSView` und `NSResponder` gehoeren keiner Textklasse und
    ///   kennen keinen Textspeicher: welche Beruehrungsarten eine Ansicht
    ///   annimmt, wie ihr Fokusring aussieht, ob Gestenerkenner anspringen, ob
    ///   sie einander ausschliessen, und drei Angaben fuer die Bedienungshilfen.
    ///   `setExclusiveGestureBehavior:` kam mit macOS 27 (`NSView.h`). Es regelt
    ///   laut Kopf allein, ob ein zweites Eingabeereignis weitere Gestenerkenner
    ///   anspringen laesst. Gemessen am 261104 auf 27.2 an einer `NSTextView`: alle
    ///   drei Werte lassen Text, Automatiken, Sammeltuer und `gesturesEnabled`
    ///   stehen, und `gesturesEnabled` legt es nicht um, also ist es auch keine
    ///   weitere Tuer. KRK setzt es nicht. Sie stehen hier, weil die
    ///   Aufzaehlung ueber die ganze Vererbungskette laeuft und nicht, weil sie
    ///   je zur Frage aus C4 gehoert haetten
    ///   (Defekt 260810-0751).
    const EINSTELLUNGEN: &[(&str, Einordnung)] = &[
        // Die vier, die beim Tippen greifen.
        (
            "setAutomaticQuoteSubstitutionEnabled:",
            Einordnung::Abgeschaltet,
        ),
        (
            "setAutomaticDashSubstitutionEnabled:",
            Einordnung::Abgeschaltet,
        ),
        (
            "setAutomaticTextReplacementEnabled:",
            Einordnung::Abgeschaltet,
        ),
        (
            "setAutomaticSpellingCorrectionEnabled:",
            Einordnung::Abgeschaltet,
        ),
        // Die fuenfte, beim Einfuegen und Ausschneiden.
        ("setSmartInsertDeleteEnabled:", Einordnung::Abgeschaltet),
        // Die sechste und die siebte, ohne booleschen Zwilling.
        ("setInlinePredictionType:", Einordnung::Abgeschaltet),
        ("setMathExpressionCompletionType:", Einordnung::Abgeschaltet),
        // Die geduldeten der alten Form.
        ("setAutomaticLinkDetectionEnabled:", Einordnung::Geduldet),
        ("setAutomaticDataDetectionEnabled:", Einordnung::Geduldet),
        ("setContinuousSpellCheckingEnabled:", Einordnung::Geduldet),
        ("setGrammarCheckingEnabled:", Einordnung::Geduldet),
        (
            "setAutomaticLanguageIdentificationEnabled:",
            Einordnung::Geduldet,
        ),
        ("setAutomaticTextCompletionEnabled:", Einordnung::Geduldet),
        ("setIncrementalSearchingEnabled:", Einordnung::Geduldet),
        // Die zehn zweiten Tueren. Keine braucht eine eigene Zeile in
        // `textautomatik::automatiken_abschalten`.
        (
            "setSmartQuotesType:",
            Einordnung::ZweiteTuerZu("setAutomaticQuoteSubstitutionEnabled:"),
        ),
        (
            "setSmartDashesType:",
            Einordnung::ZweiteTuerZu("setAutomaticDashSubstitutionEnabled:"),
        ),
        (
            "setTextReplacementType:",
            Einordnung::ZweiteTuerZu("setAutomaticTextReplacementEnabled:"),
        ),
        (
            "setAutocorrectionType:",
            Einordnung::ZweiteTuerZu("setAutomaticSpellingCorrectionEnabled:"),
        ),
        (
            "setSmartInsertDeleteType:",
            Einordnung::ZweiteTuerZu("setSmartInsertDeleteEnabled:"),
        ),
        (
            "setSpellCheckingType:",
            Einordnung::ZweiteTuerZu("setContinuousSpellCheckingEnabled:"),
        ),
        (
            "setGrammarCheckingType:",
            Einordnung::ZweiteTuerZu("setGrammarCheckingEnabled:"),
        ),
        (
            "setLinkDetectionType:",
            Einordnung::ZweiteTuerZu("setAutomaticLinkDetectionEnabled:"),
        ),
        (
            "setDataDetectionType:",
            Einordnung::ZweiteTuerZu("setAutomaticDataDetectionEnabled:"),
        ),
        (
            "setTextCompletionType:",
            Einordnung::ZweiteTuerZu("setAutomaticTextCompletionEnabled:"),
        ),
        // Die Inhaltsart, ohne Zwilling und ohne Wert.
        ("setContentType:", Einordnung::Geduldet),
        // Die eine Sammeltuer: eine Bitmaske ueber fuenf der geführten
        // Einstellungen. Der Werkswert setzt die vier tippenden Automatiken und
        // nimmt die Grammatikpruefung fort — beides gemessen.
        (
            "setEnabledTextCheckingTypes:",
            Einordnung::SammeltuerZu(&[
                "setAutomaticQuoteSubstitutionEnabled:",
                "setAutomaticDashSubstitutionEnabled:",
                "setAutomaticTextReplacementEnabled:",
                "setAutomaticSpellingCorrectionEnabled:",
                "setGrammarCheckingEnabled:",
            ]),
        ),
        // Die vier Schreibwerkzeug-Einstellungen. Es sind vier und nicht eine: wer
        // die Schreibwerkzeuge ausschliesst, schliesst sie ueber
        // `writingToolsBehavior` allein nicht aus (Defekt 260810-0745). Dass C4
        // sie ausschliesst, ist am 260810 entschieden
        // (`decisions/260810-0959_*_schliesst-c4-die-schreibwerkzeuge-aus.md`);
        // zwei tragen daraufhin einen Aus-Wert und je eine Zeile in
        // `textautomatik::automatiken_abschalten`, zwei tragen keinen — der
        // Grund steht bei `Einordnung::Gegenstandslos`.
        ("setWritingToolsBehavior:", Einordnung::Abgeschaltet),
        ("setAllowsWritingToolsAffordance:", Einordnung::Abgeschaltet),
        (
            "setAllowedWritingToolsResultOptions:",
            Einordnung::Gegenstandslos("setWritingToolsBehavior:"),
        ),
        (
            "setWritingToolsAllowedInputOptions:",
            Einordnung::Gegenstandslos("setWritingToolsBehavior:"),
        ),
        // Die sieben aus `NSView` und `NSResponder`, die die Aufzaehlung ueber die
        // Vererbungskette mitbringt. Keine fasst einen Textspeicher an.
        ("setAllowedTouchTypes:", Einordnung::Geduldet),
        ("setFocusRingType:", Einordnung::Geduldet),
        ("setGesturesEnabled:", Einordnung::Geduldet),
        ("setExclusiveGestureBehavior:", Einordnung::Geduldet),
        ("setAccessibilityContainerType:", Einordnung::Geduldet),
        ("setAccessibilityEnabled:", Einordnung::Geduldet),
        ("setAccessibilityRulerMarkerType:", Einordnung::Geduldet),
    ];

    /// Die Antwort zu einem Selektornamen, oder `None`, wenn
    /// [`EINSTELLUNGEN`] ihn nicht kennt.
    fn einordnung_von(name: &str) -> Option<Einordnung> {
        EINSTELLUNGEN
            .iter()
            .find(|(eintrag, _)| *eintrag == name)
            .map(|(_, einordnung)| *einordnung)
    }

    /// Die Setzer der Merkmale aus [`MERKMALSPROTOKOLL`], aus der Laufzeit.
    ///
    /// **Das ist der sachliche Schnitt, und er kommt ohne Namensform aus.**
    /// `protocol_copyPropertyList` liefert die Pflichtmerkmale des Protokolls;
    /// aus jedem Merkmalsnamen wird der Setzer nach der Regel, die Objective-C
    /// selbst anwendet, wenn eine Eigenschaft keinen eigenen Setzer nennt: `set`
    /// davor, der erste Buchstabe gross, ein Doppelpunkt dahinter. Dass keines
    /// der vierzehn einen eigenen Setzernamen fuehrt, ist nachgesehen (kein
    /// Merkmal traegt das Attribut `S`), und wenn eines es tuete, kaeme hier ein
    /// Name heraus, den die Klasse nicht traegt — die Probe nennt ihn dann als
    /// unbekannt, statt ihn zu verschweigen.
    ///
    /// **Rohes FFI, und das ist hier zulaessig.** `objc2` fuehrt die
    /// Protokoll-Aufzaehlung nur in seinem `ffi`-Modul; die sichere
    /// Schnittstelle hat sie nicht. Der Modulkopf sagt unter „Das Protokoll
    /// `NSTextInputTraits`", warum das keine Grenze verletzt.
    fn setzer_des_protokolls() -> BTreeSet<String> {
        let protokoll = AnyProtocol::get(MERKMALSPROTOKOLL).unwrap_or_else(|| {
            panic!(
                "das Protokoll {MERKMALSPROTOKOLL:?} steht auf diesem System nicht — \
                 dann ist die eine geschlossene Haelfte des Schnitts fort und die \
                 Aufzaehlung haengt allein an FORMEN"
            )
        });
        let mut anzahl: c_uint = 0;
        let liste =
            unsafe { objc2::ffi::protocol_copyPropertyList(protokoll as *const _, &mut anzahl) };
        assert!(
            !liste.is_null() && anzahl > 0,
            "{MERKMALSPROTOKOLL:?} fuehrt kein einziges Pflichtmerkmal"
        );
        let mut setzer = BTreeSet::new();
        for stelle in 0..anzahl as usize {
            let merkmal = unsafe { *liste.add(stelle) };
            let name = unsafe { CStr::from_ptr(objc2::ffi::property_getName(merkmal)) };
            setzer.insert(setzername(&name.to_string_lossy()));
        }
        unsafe { objc2::ffi::free(liste.cast()) };
        setzer
    }

    /// `setSmartQuotesType:` wird zu `smartQuotesType` — der Weg zurueck, den
    /// `valueForKey:` braucht. Die Hinrichtung ist
    /// [`setzername`](super::super::textautomatik::setzername), und die steht seit
    /// der Runde 9 in `super::textautomatik`, weil beide Seiten der Frage — die
    /// setzende dort, die lesende hier — denselben Namen bilden muessen.
    fn merkmalsname(setzer: &str) -> String {
        let kern = setzer
            .strip_prefix("set")
            .and_then(|rest| rest.strip_suffix(':'))
            .unwrap_or_else(|| panic!("{setzer} ist kein Setzer der Form set…:"));
        let mut zeichen = kern.chars();
        let erstes = zeichen.next().expect("ein Setzername hat einen Kern");
        format!("{}{}", erstes.to_lowercase(), zeichen.as_str())
    }

    /// Was diese Laufzeit an Einstellungen traegt, aus beiden Quellen.
    ///
    /// **Die Kette laeuft bis `NSObject`.** `class_copyMethodList`, das hinter
    /// `instance_methods` steht, liefert die Methoden der Klasse selbst und
    /// **keine** ererbten; eine Einstellung, die Apple statt an `NSTextView` an
    /// `NSText`, `NSView` oder `NSResponder` legt, fiele sonst stumm aus der
    /// Aufzaehlung (Defekt 260810-0751).
    fn getragene_einstellungen() -> BTreeSet<String> {
        let mut getragen = setzer_des_protokolls();
        let mut klasse =
            Some(AnyClass::get(c"NSTextView").expect("die Klasse NSTextView steht im Programm"));
        while let Some(stufe) = klasse {
            getragen.extend(
                stufe
                    .instance_methods()
                    .iter()
                    .map(|methode| methode.name().name().to_string_lossy().into_owned())
                    .filter(|name| {
                        name.starts_with("set") && FORMEN.iter().any(|form| name.ends_with(form))
                    }),
            );
            klasse = stufe.superclass();
        }
        getragen
    }

    /// Die Zusage aus C4 ist entweder vollstaendig oder sie traegt nicht: eine
    /// achte Automatik, die durchrutscht, machte die sieben abgeschalteten zu
    /// einer halben Massnahme.
    ///
    /// Die Probe fragt deshalb nicht die sieben ab, die sie kennt, sondern die
    /// Laufzeit: [`getragene_einstellungen`] zaehlt auf, was das Protokoll fuehrt
    /// und was die Vererbungskette in den [`FORMEN`] traegt, und die Probe
    /// verlangt, dass jeder Fund in [`EINSTELLUNGEN`] eine Antwort hat.
    ///
    /// **Die beiden Richtungen sind verschiedene Fragen und bekommen
    /// verschiedene Antworten** (Defekt 260810-0417). Was die Laufzeit traegt und
    /// die Aufstellung nicht kennt, haelt den Bau an: dort ist C4 offen. Was
    /// die Aufstellung kennt und die Laufzeit nicht mehr traegt, ist ein Hinweis
    /// und kein Fehlschlag — eine Einstellung, die es nicht gibt, aendert keine
    /// Zeichen, und KRK wird auf macOS 15 bis 26 unterstuetzt, waehrend diese
    /// Aufzaehlung allein das Geraet sieht, auf dem sie laeuft.
    ///
    /// **Der Hinweis geht nicht ueber `eprintln!`.** `libtest` faengt die
    /// Standardausgabe eines Tests ab und gibt sie nur bei einem Fehlschlag oder
    /// unter `--nocapture` aus; dieser Zweig laeuft genau dann, wenn der Test
    /// **nicht** fehlschlaegt, und ging deshalb auf allen begangenen Wegen ins
    /// Leere (Defekt 260810-0747). Ein Schreiben auf [`std::io::stderr`] geht am
    /// Abfang vorbei, weil der an den Druckmakros haengt und nicht am
    /// Fehlerkanal des Prozesses. Nachzustellen: eine erfundene Zeile in
    /// [`EINSTELLUNGEN`] eintragen und `cargo test` **ohne** weitere Schalter
    /// fahren; der Hinweis steht in der Ausgabe, die Reihe bleibt gruen.
    ///
    /// **Weder Flaeche noch Fenster.** Klasse, Protokoll und Selektoren stehen
    /// fuer sich, und die Aufzaehlung braucht keine Instanz. Dass die sieben
    /// Zeilen in [`textflaeche_bauen`] wirken, misst sie nicht — das misst
    /// [`die_abgeschalteten_stehen_an_der_gebauten_flaeche_auf_aus`].
    #[test]
    fn keine_unbekannte_einstellung_steht_an_der_textflaeche() {
        let getragen = getragene_einstellungen();
        let eingeordnet: BTreeSet<String> = EINSTELLUNGEN
            .iter()
            .map(|(name, _)| (*name).to_owned())
            .collect();

        let unbekannt: Vec<&str> = getragen
            .difference(&eingeordnet)
            .map(String::as_str)
            .collect();
        assert!(
            unbekannt.is_empty(),
            "diese Laufzeit traegt {} Einstellung(en), die EINSTELLUNGEN nicht kennt: \
             {unbekannt:?} — wer sie ergaenzt, beantwortet zuerst, ob sie Zeichen aendert (C4), \
             und prueft, ob sie nicht bloss eine weitere Tuer zu einer bekannten ist",
            unbekannt.len()
        );

        let verschwunden: Vec<&str> = eingeordnet
            .difference(&getragen)
            .map(String::as_str)
            .collect();
        if !verschwunden.is_empty() {
            let _ = writeln!(
                std::io::stderr(),
                "Hinweis aus {}: {verschwunden:?} steht in EINSTELLUNGEN, aber weder an der \
                 Vererbungskette von NSTextView noch in {MERKMALSPROTOKOLL:?} dieses Systems. \
                 C4 ist davon nicht beruehrt — was es nicht gibt, aendert keine Zeichen. Wer \
                 aufraeumt, streicht den Eintrag.",
                module_path!()
            );
        }
    }

    /// Die Aufstellung ist in sich stimmig: kein Name doppelt, und jeder Verweis
    /// zeigt auf Eintraege, die selbst eine Antwort tragen.
    ///
    /// Ohne diese Probe koennte ein Verweis auf einen Verweis zeigen oder ins
    /// Leere, und die Aufstellung saehe vollstaendig aus, ohne es zu sein. Drei
    /// Antworten nennen einen anderen Eintrag: [`Einordnung::ZweiteTuerZu`] mit
    /// ihrem einen Ziel, [`Einordnung::SammeltuerZu`] mit ihren mehreren und
    /// [`Einordnung::Gegenstandslos`] mit dem Traeger, dessen Abschaltung ihr den
    /// Gegenstand nimmt. Fuer die dritte ist die Pruefung die tragende Haelfte
    /// ihrer Begruendung: eine Einstellung ist nur dann gegenstandslos, wenn das
    /// Genannte wirklich aus ist.
    #[test]
    fn jeder_verweis_zeigt_auf_beantwortete_einstellungen() {
        let mut gesehen = BTreeSet::new();
        for (name, _) in EINSTELLUNGEN {
            assert!(
                gesehen.insert(name),
                "{name} steht zweimal in EINSTELLUNGEN"
            );
        }

        for (name, einordnung) in EINSTELLUNGEN {
            for ziel in ziele_von(einordnung) {
                match einordnung_von(ziel) {
                    Some(Einordnung::Abgeschaltet | Einordnung::Geduldet) => {}
                    andere => panic!(
                        "{name} zeigt auf {ziel}, und das traegt keine eigene Antwort: {andere:?}"
                    ),
                }
            }
        }
    }

    /// Die Eintraege, die eine Antwort namentlich nennt, oder nichts, wenn sie
    /// keinen nennt.
    fn ziele_von(einordnung: &'static Einordnung) -> &'static [&'static str] {
        match einordnung {
            Einordnung::ZweiteTuerZu(ziel) => std::slice::from_ref(ziel),
            Einordnung::SammeltuerZu(ziele) => ziele,
            Einordnung::Gegenstandslos(traeger) => std::slice::from_ref(traeger),
            Einordnung::Abgeschaltet | Einordnung::Geduldet | Einordnung::NochOffen(_) => &[],
        }
    }

    /// Der Rahmen, in dem die Proben ihre Flaechen bauen. Die Groesse spielt
    /// keine Rolle: gelesen werden Merkmale und nicht Masse.
    fn probenrahmen() -> NSRect {
        NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(100.0, 100.0))
    }

    /// Liest ein Merkmal der Flaeche ueber seinen Namen.
    ///
    /// **Ueber `valueForKey:` und nicht ueber den Lesernamen.** Die Lesernamen
    /// sind nicht einheitlich — `isAutomaticQuoteSubstitutionEnabled` traegt das
    /// `is`, `smartInsertDeleteEnabled` nicht —, der Merkmalsname dagegen ist
    /// genau der Setzername ohne `set` und ohne Doppelpunkt. Ein Weg statt einer
    /// Ausnahmeliste.
    fn merkmal(flaeche: &NSTextView, merkmal: &str) -> isize {
        merkmal_falls_vorhanden(flaeche, merkmal).unwrap_or_else(|| {
            panic!(
                "die Flaeche fuehrt kein Merkmal {merkmal} — sie kennt {} nicht",
                setzername(merkmal)
            )
        })
    }

    /// Dasselbe wie [`merkmal`], aber ohne Abbruch: `None`, wenn diese Laufzeit
    /// den Namen nicht fuehrt.
    ///
    /// **Der Unterschied ist, wer den Namen fuehrt** (Defekt 260810-1246). Kommt
    /// er aus [`EINSTELLUNGEN`], ist ein fehlender Name die Meldung, dass KRKs
    /// Aufstellung nachzuziehen ist, und der Abbruch ist die richtige Antwort.
    /// Kommt er von Apple und steht nicht auf der Untergrenze, die das Projekt
    /// zusagt, faerbte er `cargo test` auf einem unterstuetzten System rot, ohne
    /// dass am ausgelieferten Code etwas falsch waere — dort gilt der Zuschnitt,
    /// den `260810-0417` fuer die Nachbarprobe gewaehlt hat: Hinweis statt
    /// Fehlschlag.
    ///
    /// # Gefragt wird vorher und nicht am Ergebnis
    ///
    /// **`valueForKey:` liefert fuer einen unbekannten Schluessel nicht `nil`**,
    /// sondern laeuft in `valueForUndefinedKey:` und wirft
    /// `NSUnknownKeyException`. Gemessen am 260810 auf macOS 15.7.7 (Build 24G720),
    /// an einer `NSTextView` in Swift: der Prozess endet mit Signal 6 und der
    /// Meldung "this class is not key value coding-compliant for the key …". Eine
    /// Objective-C-Ausnahme ist in Rust nicht zu fangen; sie beendet das **ganze**
    /// Pruefprogramm und nicht die eine Probe. Ein `Option` am Rueckgabewert
    /// allein haette den Defekt deshalb nicht behoben, und der Datensatz nennt den
    /// Abbruch eine Panik, was ihn zu harmlos beschreibt.
    ///
    /// **Gefragt wird nach dem Setzer und nicht nach dem Leser.** Die Lesernamen
    /// sind nicht einheitlich — `automaticQuoteSubstitutionEnabled` liest sich
    /// `isAutomaticQuoteSubstitutionEnabled` —, und `valueForKey:` sucht der Reihe
    /// nach mehrere Formen ab; eine Frage nach dem blossen Merkmalsnamen meldete
    /// die Haelfte der Aufstellung als fehlend. Der Setzer ist die eine Form, die
    /// dieses Modul ohnehin als kanonisch fuehrt, und ein Merkmal ohne Setzer gibt
    /// es an keiner dieser Klassen.
    fn merkmal_falls_vorhanden(flaeche: &NSTextView, merkmal: &str) -> Option<isize> {
        let setzer =
            CString::new(setzername(merkmal)).expect("ein Setzername traegt kein Nullbyte");
        if !flaeche.respondsToSelector(Sel::register(&setzer)) {
            return None;
        }
        let schluessel = NSString::from_str(merkmal);
        let wert: Option<Retained<NSNumber>> =
            unsafe { msg_send![flaeche, valueForKey: &*schluessel] };
        Some(
            wert.expect("ein Merkmal mit Setzer antwortet auf valueForKey:")
                .integerValue(),
        )
    }

    /// Setzt ein Merkmal der Flaeche ueber seinen Namen. Gegenstueck zu
    /// [`merkmal`].
    fn merkmal_setzen(flaeche: &NSTextView, merkmal: &str, wert: isize) {
        let schluessel = NSString::from_str(merkmal);
        let zahl = NSNumber::new_isize(wert);
        let _: () = unsafe { msg_send![flaeche, setValue: &*zahl, forKey: &*schluessel] };
    }

    /// Der Wert, auf dem eine abgeschaltete Einstellung steht: `NO` an einer
    /// booleschen Tuer, `No` an einer dreiwertigen.
    ///
    /// **Die Unterscheidung ist vollstaendig und hat keinen Auffangzweig**, und
    /// jede Form traegt einen **eigenen** Aus-Wert: ein stiller Rueckfall auf `No`
    /// haette bei `set…Behavior:` eine falsche Erwartung gemessen und sie als
    /// Fehlschlag der Flaeche gemeldet — dort ist das Aus die `-1` von
    /// [`NSWritingToolsBehavior::None`] und nicht die `1`.
    ///
    /// Vier Formen stehen heute hier, und `Abgeschaltet` tragen neun
    /// Einstellungen: fuenf `set…Enabled:`, zwei `set…Type:`, ein `set…Behavior:`
    /// und ein `set…Affordance:`. Die Ziele der Tueren sind alle `set…Enabled:`.
    ///
    /// **`Options:` fehlt hier mit Absicht.** Die beiden Bitmasken der
    /// Schreibwerkzeuge tragen keinen Wert, der nichts zulaesst — ihre Null heisst
    /// "das System waehlt" —, und darum stehen sie als
    /// [`Einordnung::Gegenstandslos`] und nicht als `Abgeschaltet`. Wer sie
    /// umtruege, bekaeme hier den Abbruch, und das ist die richtige Antwort: es
    /// waere ein Aus-Wert zu erfinden, den Apple nicht fuehrt.
    fn aus_bedeutet(setzer: &str) -> isize {
        if setzer.ends_with("Enabled:") || setzer.ends_with("Affordance:") {
            0
        } else if setzer.ends_with("Type:") {
            NSTextInputTraitType::No.0
        } else if setzer.ends_with("Behavior:") {
            NSWritingToolsBehavior::None.0
        } else {
            panic!(
                "{setzer} traegt keine der vier Formen, deren Aus-Wert hier bekannt ist. \
                 Wer eine Einstellung der Formen Types: oder Options: auf Abgeschaltet \
                 setzt, traegt ihren Aus-Wert zuerst hier ein — sie ist nicht `No`, und \
                 bei den Bitmasken der Schreibwerkzeuge gibt es sie nicht"
            )
        }
    }

    /// Die sieben Zeilen aus [`textautomatik::automatiken_abschalten`] wirken,
    /// und das steht nicht mehr allein in der Prosa.
    ///
    /// **Eine Flaeche, ein Zeuge.** Gemessen wird an der bearbeitbaren Flaeche,
    /// die KRK baut, der des Editors aus [`textflaeche_bauen`], und sie wird
    /// gegen einen Zeugen gestellt: eine frisch erzeugte `NSTextView`. An der
    /// unseren steht jede abgeschaltete Einstellung aus, am Zeugen jede
    /// **anders**. Die zweite Haelfte ist die tragende: ohne sie liefe
    /// die Probe gruen durch, wenn eine Einstellung ab Werk schon aus waere und
    /// die Zeile fehlte.
    ///
    /// # Warum die Probe ueber eine Liste von Flaechen laeuft
    ///
    /// Seit der Runde 9 lautet die Aussage „jede bearbeitbare Flaeche in KRK" und
    /// nicht mehr „die Flaeche des Editors" (C3 der Runde 9). Bis F2 nach
    /// `~/krkhome/` fuehrte, stand die Flaeche des Notizzettels mit in der
    /// Liste; seither steht dort der eigene Feldeditor der Eintragszellen, in
    /// denen auch `secrets.txt` bearbeitet wird. Die Liste bleibt, damit
    /// die naechste bearbeitbare Flaeche eine Zeile bekommt und nicht eine
    /// zweite Probe, und [`EINSTELLUNGEN`] steht weiter an **einer** Stelle.
    /// Gemessen wird der Feldeditor, wie er gebaut ist; dass die Abschaltung
    /// das Einrichten durch AppKit uebersteht, haelt
    /// [`der_zelleneditor_schaltet_die_automatiken_bei_jedem_beginn_wieder_ab`].
    ///
    /// **Was die Probe nicht sieht:** eine weitere bearbeitbare Flaeche einer
    /// spaeteren Runde, die die Abschaltung nicht ruft. Der Bau haelt dabei nicht
    /// an; ob er es kuenftig tut, ist als Frage gefilt
    /// (`decisions/260814-0656_*_wird-die-abschaltung-der-textautomatiken-bauanhaltend.md`).
    ///
    /// Die Aufstellung liefert die Namen. Wer eine zehnte Einstellung als
    /// `Abgeschaltet` eintraegt, ohne die Zeile in
    /// [`textautomatik::automatiken_abschalten`] zu schreiben, bekommt hier den
    /// Fehlschlag — und nicht erst der Nutzer am laufenden Buendel. **Die Zeile
    /// gehoert dorthin und nicht in [`textflaeche_bauen`]**: dort geschrieben
    /// bekaeme sie allein der Editor, und die naechste bearbeitbare Flaeche
    /// stuende ohne sie da.
    ///
    /// # Eine Einstellung, die diese Laufzeit nicht fuehrt, ist ein Hinweis
    ///
    /// Neun sind es seit dem 260810, und die neunte —
    /// `setAllowsWritingToolsAffordance:` — ist die erste, die **oberhalb der
    /// Untergrenze** des Buendels liegen kann: das SDK fuehrt sie erst ab macOS
    /// 15.4 und nur an `NSTextField`, das Buendel zielt auf 15.0. Deshalb liest
    /// diese Probe ueber [`merkmal_falls_vorhanden`] und nicht ueber [`merkmal`],
    /// dessen Abbruch das **ganze** Pruefprogramm beendete.
    ///
    /// **Fehlt sie, faellt die Probe nicht.** Eine Einstellung, die es nicht gibt,
    /// aendert kein Zeichen; C4 ist von ihr nicht beruehrt. Das ist derselbe
    /// Zuschnitt, den `260810-0417` fuer die Gegenrichtung des Stolperdrahts
    /// gewaehlt hat — Hinweis statt Fehlschlag —, und aus demselben Grund geht der
    /// Hinweis ueber [`std::io::stderr`] und nicht ueber `eprintln!`.
    ///
    /// # Der Zeuge traegt die Werkseinstellung
    ///
    /// Die frische Flaeche ist der Zeuge, und sie liest die Automatiken aus den
    /// Vorgaben des Nutzers. Dass sie trotzdem die Werkseinstellung traegt, gleich
    /// was der Nutzer global eingestellt hat, legt der Laeufer des Pruefziels
    /// `hauptfaden` vor der ersten Probe im fluechtigen Argumentbereich fest
    /// (`WERKSVORGABEN` in `super::super::hauptfaden`); auf die Platte geht nichts.
    fn die_abgeschalteten_stehen_an_der_gebauten_flaeche_auf_aus(mtm: MainThreadMarker) {
        let abgeschaltet: Vec<&str> = EINSTELLUNGEN
            .iter()
            .filter(|(_, einordnung)| *einordnung == Einordnung::Abgeschaltet)
            .map(|(name, _)| *name)
            .collect();
        assert!(
            !abgeschaltet.is_empty(),
            "ohne eine abgeschaltete Einstellung misst diese Probe nichts"
        );

        let (_rolle, editorflaeche) = textflaeche_bauen(mtm, probenrahmen());
        let eintraege = Eintragsansicht::bauen(mtm, probenrahmen());
        eintraege.zeilen_zeigen(eintragsansicht::aufgabenzeilen(AUFGABEN));
        let (feld, _) = felder_der_zeile(&eintraege, 0);
        let zelleneditor = eintraege
            .feldeditor_fuer(&feld)
            .expect("ein Feld der Tabelle bekommt den eigenen Feldeditor");
        let quicknote = Quicknote::bauen(mtm, probenrahmen());
        let unsere = [
            ("die Flaeche des Editors", editorflaeche),
            ("dem Feldeditor der Eintragszellen", zelleneditor),
            (
                "der Flaeche der Quicknote",
                quicknote.textflaeche().retain(),
            ),
        ];
        let frische = NSTextView::initWithFrame(NSTextView::alloc(mtm), probenrahmen());
        for setzer in abgeschaltet {
            let name = merkmalsname(setzer);
            let aus = aus_bedeutet(setzer);
            let mut gemessen = false;
            for (woher, flaeche) in &unsere {
                let Some(unser_wert) = merkmal_falls_vorhanden(flaeche, &name) else {
                    continue;
                };
                gemessen = true;
                assert_eq!(
                    unser_wert, aus,
                    "{setzer} steht an {woher} nicht auf aus — C4 verlangt, dass der \
                     gesicherte Stand der getippte ist, und C3 der Runde 9, dass es \
                     fuer jede bearbeitbare Flaeche gilt"
                );
            }
            if !gemessen {
                let _ = writeln!(
                    std::io::stderr(),
                    "Hinweis aus {}: diese Laufzeit fuehrt {setzer} nicht. Was es nicht \
                     gibt, aendert kein Zeichen; C4 ist davon nicht beruehrt. Die \
                     Untergrenze des Buendels ist macOS 15.0.",
                    module_path!()
                );
                continue;
            }
            assert_ne!(
                merkmal(&frische, &name),
                aus,
                "{setzer} steht schon ab Werk auf aus; dann sagt diese Probe ueber die \
                 Zeile in der Abschaltung nichts, und der Vergleich braucht einen \
                 anderen Zeugen"
            );
        }
    }

    /// Der Feldeditor der Eintragszellen schaltet die Automatiken beim Beginn
    /// jeder Bearbeitung ein zweites Mal ab, **nach** dem Einrichten durch AppKit.
    ///
    /// **Was AppKit dabei tut, ist gemessen und steht hier als Vorbedingung.**
    /// Am 260926 auf macOS 15.7.9 (Swift, ein Fenster, ein `NSTextField` mit
    /// eigenem Feldeditor aus `windowWillReturnFieldEditor:toObject:`): die acht
    /// Einstellungen der Abschaltung, beim Bau gesetzt, ueberstehen das
    /// Einrichten; `writingToolsBehavior` nicht — AppKit setzt es **vor**
    /// `becomeFirstResponder` auf `Limited` (2). Ohne Fenster richtet AppKit
    /// nichts ein, also stellt die Probe diesen einen Schritt nach: sie legt
    /// die Schreibwerkzeuge auf `Limited` und ruft danach `becomeFirstResponder`,
    /// wie AppKit es tut. Danach muss jede abgeschaltete Einstellung wieder aus
    /// stehen, nicht nur die eine.
    ///
    /// **Was sie nicht sieht:** eine kuenftige Fassung von AppKit, die eine
    /// weitere Einstellung beim Einrichten zuruecksetzt, oder eine, die es erst
    /// **nach** `becomeFirstResponder` tut. Beides zeigte sich nur am Buendel.
    fn der_zelleneditor_schaltet_die_automatiken_bei_jedem_beginn_wieder_ab(mtm: MainThreadMarker) {
        let eintraege = Eintragsansicht::bauen(mtm, probenrahmen());
        eintraege.zeilen_zeigen(eintragsansicht::aufgabenzeilen(AUFGABEN));
        let (feld, _) = felder_der_zeile(&eintraege, 0);
        let zelleneditor = eintraege
            .feldeditor_fuer(&feld)
            .expect("ein Feld der Tabelle bekommt den eigenen Feldeditor");

        // Der eine gemessene Schritt des Einrichtens durch AppKit.
        zelleneditor.setWritingToolsBehavior(NSWritingToolsBehavior::Limited);
        // SAFETY: `becomeFirstResponder` von NSResponder nimmt kein
        // Argument und liefert ein BOOL.
        let angenommen: bool = unsafe { msg_send![&*zelleneditor, becomeFirstResponder] };
        assert!(
            angenommen,
            "ohne Fenster nimmt der Feldeditor den Rang an; sonst misst diese Probe nichts"
        );

        for (setzer, einordnung) in EINSTELLUNGEN {
            if *einordnung != Einordnung::Abgeschaltet {
                continue;
            }
            let name = merkmalsname(setzer);
            let Some(wert) = merkmal_falls_vorhanden(&zelleneditor, &name) else {
                continue;
            };
            assert_eq!(
                wert,
                aus_bedeutet(setzer),
                "{setzer} steht nach dem Beginn einer Bearbeitung nicht auf aus — \
                 die Zelle veraenderte Getipptes, in secrets.txt vor dem Verschluesseln"
            );
        }
    }

    /// Die beiden gegenstandslosen Einstellungen stehen an KRKs Flaeche
    /// **unberuehrt**, und die Faehigkeit, die sie beschreiben, steht aus.
    ///
    /// **Das ist die Probe, die [`Einordnung::Gegenstandslos`] von
    /// [`Einordnung::ZweiteTuerZu`] trennt.** Eine zweite Tuer wird vom Genannten
    /// umgelegt — das misst [`jede_zweite_tuer_und_ihre_erste_legen_einander_um`].
    /// Eine gegenstandslose Einstellung wird **nicht** umgelegt: gemessen am
    /// 260810 auf macOS 15.7.7 laesst `setWritingToolsBehavior(None)` beide
    /// Bitmasken auf ihrer Null stehen. Sie verliert nur ihren Gegenstand, weil
    /// die Faehigkeit, deren Ergebnisformen sie beschreibt, nicht mehr laeuft.
    ///
    /// Zwei Behauptungen haelt sie fest:
    ///
    /// 1. KRKs Flaeche traegt denselben Wert wie eine frische: [`textflaeche_bauen`]
    ///    setzt sie nicht, und das ist Absicht und kein Vergessen.
    /// 2. Dieser Wert ist die Null, also der Vorgabewert "das System waehlt". Waere
    ///    er es einmal nicht, waere die Begruendung "es gibt keinen Aus-Wert"
    ///    nachzupruefen.
    ///
    /// Die dritte — dass der genannte Traeger wirklich aus ist — steht nicht hier,
    /// sondern in [`jeder_verweis_zeigt_auf_beantwortete_einstellungen`], das sie
    /// fuer alle drei verweisenden Antworten in einem Zug prueft.
    fn die_gegenstandslosen_stehen_unberuehrt_und_ihr_traeger_steht_aus(mtm: MainThreadMarker) {
        let gegenstandslos: Vec<&str> = EINSTELLUNGEN
            .iter()
            .filter(|(_, einordnung)| matches!(einordnung, Einordnung::Gegenstandslos(_)))
            .map(|(name, _)| *name)
            .collect();
        assert!(
            !gegenstandslos.is_empty(),
            "ohne eine gegenstandslose Einstellung misst diese Probe nichts"
        );

        let (_rolle, unsere) = textflaeche_bauen(mtm, probenrahmen());
        let frische = NSTextView::initWithFrame(NSTextView::alloc(mtm), probenrahmen());
        for setzer in gegenstandslos {
            let name = merkmalsname(setzer);
            let Some(unser_wert) = merkmal_falls_vorhanden(&unsere, &name) else {
                let _ = writeln!(
                    std::io::stderr(),
                    "Hinweis aus {}: diese Laufzeit fuehrt {setzer} nicht. Eine \
                     Einstellung, die es nicht gibt, laesst auch nichts zu.",
                    module_path!()
                );
                continue;
            };
            assert_eq!(
                unser_wert,
                merkmal(&frische, &name),
                "{setzer} steht an KRKs Flaeche anders als an einer frischen — dann setzt \
                 textflaeche_bauen sie doch, und sie gehoert nicht mehr auf \
                 Gegenstandslos"
            );
            assert_eq!(
                unser_wert, 0,
                "{setzer} steht nicht mehr auf seinem Vorgabewert Null. Die Einordnung \
                 Gegenstandslos haengt daran, dass die Null 'das System waehlt' heisst \
                 und es keinen Wert gibt, der nichts zulaesst — das ist nachzupruefen"
            );
        }
    }

    /// Die gebaute Flaeche steht auf TextKit 1, und daran haengt der Rueckweg des
    /// Rueckgaengig (Defekt 260810-1243).
    ///
    /// **Die Reihenfolge der beiden Fragen ist die ganze Probe.** Ein Zugriff auf
    /// `layoutManager` **loest** den Rueckfall aus; wer ihn zuerst fragte, machte
    /// seine eigene Antwort wahr und misst nichts. Gefragt wird deshalb zuerst
    /// `textLayoutManager`: steht der noch, ist die Flaeche auf TextKit 2 und
    /// `textDidChange:` feuert bei einem `undo` nicht.
    ///
    /// **Was ausfaellt, wenn jemand die Zeile in [`textflaeche_bauen`] wegnimmt:**
    /// diese Probe, und sonst nichts. Der Bau bliebe gruen, alle uebrigen Proben
    /// blieben gruen — keine von ihnen faehrt ein `undo` an einer Flaeche in einem
    /// Fenster —, und der Nutzer bekaeme ein `cmd+s`, das den zurueckgenommenen
    /// Text sichert, weil `Editormodell::sichern` den nie nachgezogenen Stand
    /// schreibt.
    ///
    /// Sie liest zwei Merkmale und baut kein Fenster.
    fn die_gebaute_flaeche_steht_auf_textkit_1(mtm: MainThreadMarker) {
        let (_rolle, unsere) = textflaeche_bauen(mtm, probenrahmen());
        assert!(
            unsere.textLayoutManager().is_none(),
            "die Flaeche aus textflaeche_bauen steht auf TextKit 2. Dann verschickt ein \
             `undo` kein textDidChange:, der Rueckweg ins Editormodell faellt aus, und ein \
             cmd+s sichert den zurueckgenommenen Text (260810-1243). Der Rueckfall auf \
             TextKit 1 gehoert in textflaeche_bauen und ist dort begruendet"
        );
        // SAFETY: Der Verwalter gehoert der Flaeche; er wird nur erfragt.
        assert!(
            unsafe { unsere.layoutManager() }.is_some(),
            "die Flaeche fuehrt weder den einen noch den anderen Layoutverwalter"
        );
    }

    /// Die Kopplung der zehn Paare, nachgemessen statt behauptet.
    ///
    /// **Daran haengt die Entscheidung, `textflaeche_bauen` nicht um zehn Zeilen
    /// zu ergaenzen**, und im Baum hielt sie vorher nichts: das Messprogramm war
    /// nirgends abgelegt, und die beiden Aufstellungsproben pruefen die
    /// Aufstellung gegen sich selbst
    /// (`issues/260810-0748_*_die-kopplung-der-zehn-paare-traegt-den-commit-und-ist-im-baum-durch-nichts-gehalten.md`).
    /// Entkoppelt eine spaetere Fassung von macOS ein Paar, haelt diese Probe den
    /// Bau an, statt gruen zu bleiben.
    ///
    /// Je Paar zwei Richtungen und je Richtung eine eigene Flaeche, damit die
    /// zweite Messung nicht auf dem Ergebnis der ersten sitzt.
    fn jede_zweite_tuer_und_ihre_erste_legen_einander_um(mtm: MainThreadMarker) {
        let paare: Vec<(&str, &str)> = EINSTELLUNGEN
            .iter()
            .filter_map(|(name, einordnung)| match einordnung {
                Einordnung::ZweiteTuerZu(erste) => Some((*name, *erste)),
                _ => None,
            })
            .collect();
        assert_eq!(paare.len(), 10, "die Aufstellung fuehrt zehn Paare");

        for (zweite, erste) in paare {
            let zweite_tuer = merkmalsname(zweite);
            let erste_tuer = merkmalsname(erste);

            let hin = NSTextView::initWithFrame(NSTextView::alloc(mtm), probenrahmen());
            merkmal_setzen(&hin, &erste_tuer, aus_bedeutet(erste));
            assert_eq!(
                merkmal(&hin, &zweite_tuer),
                NSTextInputTraitType::No.0,
                "{erste} auf aus laesst {zweite} nicht auf No stehen — die beiden sind \
                 entkoppelt, und dann braucht {zweite} eine eigene Zeile in \
                 textflaeche_bauen"
            );

            let her = NSTextView::initWithFrame(NSTextView::alloc(mtm), probenrahmen());
            merkmal_setzen(&her, &zweite_tuer, NSTextInputTraitType::No.0);
            assert_eq!(
                merkmal(&her, &erste_tuer),
                aus_bedeutet(erste),
                "{zweite} auf No laesst {erste} nicht auf aus stehen — die Kopplung \
                 traegt nur in eine Richtung, und die Aufstellung behauptet beide"
            );
        }
    }

    /// Zwei Tueren zu einer Einstellung sind nicht derselbe Speicher, und diese
    /// Probe haelt den Unterschied fest.
    ///
    /// **„Derselbe Speicher" war eine Stufe zu stark** (Defekt 260810-0750).
    /// `NSTextInputTraitType` hat drei Werte, der Wahrheitswert zwei, und zwei
    /// Messungen zeigen, dass die erste Tuer den dritten nicht fuehrt:
    ///
    /// 1. **Sie zeigt ihn nicht.** Steht die zweite Tuer auf `Default`, liest die
    ///    erste eine Systemvorgabe, und die faellt je Einstellung anders aus.
    ///    Waeren es dieselben Bits, gaebe es diesen Auflösungsschritt nicht.
    /// 2. **Sie stellt ihn nicht her.** Schreibt man den eben gelesenen
    ///    Wahrheitswert unveraendert zurueck, steht die zweite Tuer danach auf
    ///    `Yes` oder `No` und nie wieder auf `Default`.
    ///
    /// Die erste Messung prueft die Probe daran, dass die Vorgabe **nicht bei
    /// allen Paaren gleich** ausfaellt; welche zwei aus der Reihe fallen, ist
    /// eine Systemeigenschaft und nicht Gegenstand einer Zusicherung.
    fn die_erste_tuer_kann_default_weder_herstellen_noch_anzeigen(mtm: MainThreadMarker) {
        let paare: Vec<(&str, &str)> = EINSTELLUNGEN
            .iter()
            .filter_map(|(name, einordnung)| match einordnung {
                Einordnung::ZweiteTuerZu(erste) => Some((*name, *erste)),
                _ => None,
            })
            .collect();

        let vorgaben = {
            let mut vorgaben = Vec::new();
            for (zweite, erste) in paare {
                let zweite_tuer = merkmalsname(zweite);
                let erste_tuer = merkmalsname(erste);

                let flaeche = NSTextView::initWithFrame(NSTextView::alloc(mtm), probenrahmen());
                merkmal_setzen(&flaeche, &zweite_tuer, NSTextInputTraitType::Default.0);
                let gelesen = merkmal(&flaeche, &erste_tuer);
                merkmal_setzen(&flaeche, &erste_tuer, gelesen);
                assert_ne!(
                    merkmal(&flaeche, &zweite_tuer),
                    NSTextInputTraitType::Default.0,
                    "{erste} hat {zweite} auf Default zurueckgestellt — dann waere die erste \
                     Tuer doch dieselbe Sache wie die zweite, und der Modulkopf sagt das \
                     Gegenteil"
                );
                vorgaben.push(gelesen);
            }
            vorgaben
        };

        assert!(
            vorgaben.iter().any(|wert| *wert != vorgaben[0]),
            "alle Paare loesen Default zum selben Wahrheitswert auf ({vorgaben:?}) — dann \
             traegt die Messung die Aussage nicht mehr, dass die Vorgabe je Einstellung \
             verschieden ausfaellt"
        );
    }

    /// Die Sammeltuer sieht auf dieselben Bits, die die einzelnen Zeilen legen.
    ///
    /// **Das ist die dritte Tuer** und die einzige, die mehrere Automatiken auf
    /// einmal umlegt (Defekt 260810-0746). Zwei Messungen halten sie:
    ///
    /// 1. Die Maske an der Flaeche aus [`textflaeche_bauen`] hat gegenueber einer
    ///    frischen Flaeche **nur Bits verloren** und keines dazugewonnen. Die
    ///    sieben Zeilen legen also dieselben Bits, die die Maske fuehrt.
    /// 2. Setzt man die Maske an unserer Flaeche auf den Werkswert zurueck, so
    ///    aendert das jede Einstellung, die die Aufstellung als Ziel der
    ///    Sammeltuer nennt. Deshalb wird sie in KRK nicht gesetzt.
    ///
    /// Die Zahlenwerte der Maske stehen bewusst nirgends: gemessen wird der
    /// Unterschied zwischen zwei Flaechen und nicht eine Konstante von Apple.
    ///
    /// Die frische Flaeche traegt dabei die Werkseinstellung und nicht die
    /// Vorgaben des Nutzers: der Laeufer des Pruefziels `hauptfaden` legt sie vor
    /// der ersten Probe im fluechtigen Argumentbereich fest (`WERKSVORGABEN` in
    /// `super::super::hauptfaden`).
    fn die_sammeltuer_ist_eine_sicht_auf_dieselben_bits(mtm: MainThreadMarker) {
        let (sammeltuer, ziele) = EINSTELLUNGEN
            .iter()
            .find_map(|(name, einordnung)| match einordnung {
                Einordnung::SammeltuerZu(ziele) => Some((*name, *ziele)),
                _ => None,
            })
            .expect("die Aufstellung fuehrt eine Sammeltuer");
        assert_eq!(
            sammeltuer, "setEnabledTextCheckingTypes:",
            "diese Probe kennt die Maske dieser einen Sammeltuer"
        );

        let (_rolle, unsere) = textflaeche_bauen(mtm, probenrahmen());
        let frische = NSTextView::initWithFrame(NSTextView::alloc(mtm), probenrahmen());
        let werkswert = frische.enabledTextCheckingTypes();
        let unsere_maske = unsere.enabledTextCheckingTypes();
        assert_ne!(
            unsere_maske, werkswert,
            "die sieben Zeilen lassen die Maske unberuehrt — dann fuehrt sie andere \
             Bits als die Einstellungen, die die Aufstellung ihr zuschreibt"
        );
        assert_eq!(
            unsere_maske & !werkswert,
            0,
            "unsere Maske traegt ein Bit, das die frische nicht hat — die sieben Zeilen \
             schalten dann etwas ein"
        );

        let vorher: Vec<isize> = ziele
            .iter()
            .map(|ziel| merkmal(&unsere, &merkmalsname(ziel)))
            .collect();
        unsere.setEnabledTextCheckingTypes(werkswert);
        for (ziel, alt) in ziele.iter().zip(vorher) {
            assert_ne!(
                merkmal(&unsere, &merkmalsname(ziel)),
                alt,
                "der Werkswert der Maske laesst {ziel} unberuehrt — dann ist {ziel} kein \
                 Ziel der Sammeltuer und die Aufstellung nennt es zu Unrecht"
            );
        }
    }

    /// Der Vorgabewert der Schreibwerkzeuge ueberlaesst dem System die Wahl, und
    /// ihre Angebotsflaeche steht ab Werk an — **an einer frischen `NSTextView`**.
    ///
    /// **Gemessen und nicht der Dokumentation entnommen** (Defekt 260810-0512, der
    /// den Wert als `speculation:` gefuehrt hat). Das war der Grund, aus dem die
    /// Lesart von C4 ueberhaupt eine Frage war: waeren die Schreibwerkzeuge ab Werk
    /// aus, haette es nichts zu entscheiden gegeben.
    ///
    /// **Seit dem 260810 misst diese Probe die frische Flaeche und nicht mehr
    /// KRKs.** Die Frage ist gegen die Schreibwerkzeuge entschieden
    /// (`decisions/260810-0959_*_schliesst-c4-die-schreibwerkzeuge-aus.md`), und an
    /// KRKs Flaeche stehen beide jetzt aus — das haelt
    /// [`die_abgeschalteten_stehen_an_der_gebauten_flaeche_auf_aus`] fest. Was hier
    /// bleibt, ist die Aussage darunter: dass die beiden Zeilen in
    /// [`textflaeche_bauen`] etwas **aendern** und nicht einen Werkswert
    /// wiederholen. Dieselbe Aussage steckt in der zweiten Haelfte jener Probe;
    /// hier steht sie mit den Namen der Werte statt als Ungleichheit, weil der
    /// Werkswert die gemessene Groesse ist, auf die sich der Entscheidungsdatensatz
    /// beruft.
    ///
    /// # Die beiden Merkmale sind nicht von einer Art, und die Probe behandelt sie
    /// verschieden
    ///
    /// Der Defekt 260810-1246 hat den Unterschied an den Kopfdateien belegt:
    ///
    /// ```text
    ///   writingToolsBehavior            NSTextView.h:434   macos(15.0)
    ///   allowedWritingToolsResultOptions NSTextView.h:435  macos(15.0)
    ///   writingToolsAllowedInputOptions  in keiner Kopfdatei
    ///   allowsWritingToolsAffordance     nur an NSTextField, macos(15.4)
    /// ```
    ///
    /// **Nur das erste steht auf der Untergrenze, die das Projekt zusagt**, und nur
    /// es ist deshalb eine Zusicherung. Die Angebotsflaeche fuehrt das SDK allein
    /// an `NSTextField` und erst ab macOS 15.4; an `NSTextView` antwortet die
    /// Laufzeit von 15.7.7, aber undokumentiert. Sie unbedingt zu lesen band den
    /// Bau wieder an die Fassung des pruefenden Geraets — auf 15.0 bis 15.3, die
    /// KRK unterstuetzt, oder sobald Apple den Zugang fortnimmt —, und zwar nicht
    /// mit einem Fehlschlag, sondern mit dem Abbruch des ganzen Pruefprogramms;
    /// siehe [`merkmal_falls_vorhanden`].
    ///
    /// **Fehlt sie, steht ein Hinweis und kein Fehlschlag.** Er geht ueber
    /// [`std::io::stderr`] und nicht ueber `eprintln!`, aus demselben Grund wie bei
    /// [`keine_unbekannte_einstellung_steht_an_der_textflaeche`]: `libtest` faengt
    /// die Druckmakros ab und gibt sie bei einer gruenen Probe nicht aus.
    fn der_vorgabewert_der_schreibwerkzeuge_ueberlaesst_dem_system_die_wahl(mtm: MainThreadMarker) {
        let frische = NSTextView::initWithFrame(NSTextView::alloc(mtm), probenrahmen());
        assert_eq!(
            merkmal(&frische, "writingToolsBehavior"),
            NSWritingToolsBehavior::Default.0,
            "eine frische NSTextView steht nicht mehr auf Default. Stuende sie ab Werk \
             auf None, waere die Zeile in automatiken_abschalten ueberfluessig und die \
             Entscheidung aus dem Datensatz gegenstandslos geworden"
        );
        match merkmal_falls_vorhanden(&frische, "allowsWritingToolsAffordance") {
            Some(angebotsflaeche) => assert_ne!(
                angebotsflaeche, 0,
                "die Angebotsflaeche steht an einer frischen Flaeche schon aus — dann \
                 nimmt die Zeile in automatiken_abschalten nichts fort, und der Grund, aus \
                 dem der Datensatz sie mitfuehrt, ist ein anderer geworden"
            ),
            None => {
                let _ = writeln!(
                    std::io::stderr(),
                    "Hinweis aus {}: diese Laufzeit fuehrt allowsWritingToolsAffordance an \
                     NSTextView nicht. Das SDK fuehrt sie nur an NSTextField und erst ab \
                     macOS 15.4; die Untergrenze des Buendels ist 15.0. C4 ist davon nicht \
                     beruehrt — was es nicht gibt, bietet nichts an. Wer aufraeumt, streicht \
                     den Eintrag aus EINSTELLUNGEN.",
                    module_path!()
                );
            }
        }
    }

    /// Die beiden Defekte, an der Stelle festgehalten, an der sie entstanden
    /// sind: die Aufzaehlung hoerte erst nach den vier tippenden Automatiken auf
    /// (260809-1650) und fragte danach nach einer Namensform, die zwei weitere
    /// nicht tragen (260810-0416).
    #[test]
    fn die_drei_nachgereichten_automatiken_stehen_unter_den_abgeschalteten() {
        for name in [
            "setSmartInsertDeleteEnabled:",
            "setInlinePredictionType:",
            "setMathExpressionCompletionType:",
        ] {
            assert_eq!(
                einordnung_von(name),
                Some(Einordnung::Abgeschaltet),
                "{name} bringt Zeichen in den Text, die niemand getippt hat"
            );
        }
    }

    // ------------------------------------------------------------------
    // Der Umbauweg und der Flaechentausch (Schritt 3.2a der krkhome-Arbeit)
    // ------------------------------------------------------------------
    //
    // **Ein ganzer Editorbereich steht in keiner dieser Proben, und das ist
    // gemessen und nicht bequem.** Am 260926 an dieser Datei: ein `NSWindow`
    // endet auf dem Faden von `libtest` mit „Rust cannot catch foreign
    // exceptions" und `SIGABRT`, und schon `setString:` an einer nackten
    // `NSTextView` endet dort mit `SIGSEGV`, mit und ohne Freigabeverbund.
    // `Editorbereich::bauen` schreibt ueber `stand_erneuern` in seine Flaeche,
    // also ist er hier nicht zu bauen. Die Proben darunter fahren deshalb die
    // Teile, die sich ohne ihn fahren lassen: die reinen Regeln, die Tabelle,
    // den Tausch an echten Rollen, den gemeinsamen Verwalter an echten
    // Flaechen und die Ruempfe. Was dabei offen bleibt, ist Nutzerarbeit am
    // laufenden Buendel. Seit dem 261101 faehrt das Pruefziel `hauptfaden`
    // diese Proben auf dem wirklichen Hauptfaden, und der Grund, der Faden von
    // `libtest`, faellt; ob ein ganzer Editorbereich dort eine Probe bekommt,
    // ist nicht entschieden.

    /// `tasks.txt` der Proben: Vorspann, zwei Aufgaben, eine fremde Zeile an
    /// der ersten.
    const AUFGABEN: &str = "Aufgaben:\n- [ ] Brot\n  fremde Zeile\n- [x] Steuer\n";

    define_class!(
        /// Ein Glied der Antwortkette, das einen Rueckgaengigverwalter hat.
        ///
        /// **Der Ersatz fuer das Fenster, das die Proben nicht haben.**
        /// `undoManager` von `NSResponder` fragt ohne eigene Antwort das
        /// naechste Glied der Kette; haengt dieses Objekt hinter einer Ansicht,
        /// finden alle Flaechen darin **denselben** Verwalter, wie sie im
        /// Programm den des Fensters finden.
        // SAFETY:
        // - Die Oberklasse NSResponder stellt keine Bedingungen an
        //   Unterklassen; die eine Ueberschreibung liefert ein Objekt, das
        //   dieses Objekt selbst haelt.
        // - Die Klasse implementiert `Drop` nicht.
        #[unsafe(super = NSResponder)]
        #[thread_kind = MainThreadOnly]
        #[ivars = Retained<NSUndoManager>]
        struct Verwalterhalter;

        // SAFETY: `NSObjectProtocol` stellt keine Bedingungen.
        unsafe impl NSObjectProtocol for Verwalterhalter {}

        impl Verwalterhalter {
            // SAFETY: Die Signatur entspricht der Eigenschaft von NSResponder
            // (`NSResponder.h:309`).
            #[unsafe(method_id(undoManager))]
            fn verwalter(&self) -> Option<Retained<NSUndoManager>> {
                Some(self.ivars().clone())
            }
        }
    );

    /// Gleiche Flaechen: kein Schritt, gleich wer den Ersthelfer haelt. Damit
    /// ruft ein zweiter Ruf von `flaeche_waehlen` weder `setHidden:` noch
    /// `makeFirstResponder:`.
    #[test]
    fn ohne_wechsel_der_flaeche_gibt_es_keinen_tauschschritt() {
        for flaeche in [Flaeche::Textflaeche, Flaeche::Tabelle] {
            for haelt in [false, true] {
                assert!(tauschschritte(flaeche, flaeche, haelt).is_empty());
            }
        }
    }

    /// Der Ersthelfer geht auf die neue Flaeche ueber, **bevor** die alte
    /// ausgeblendet wird, und die neue ist dabei schon sichtbar.
    #[test]
    fn der_ersthelfer_geht_vor_dem_ausblenden_auf_die_neue_flaeche() {
        use Flaeche::{Tabelle, Textflaeche};
        use Tauschschritt::{Ausblenden, Einblenden, Ersthelfer};
        assert_eq!(
            tauschschritte(Textflaeche, Tabelle, true),
            vec![
                Einblenden(Tabelle),
                Ersthelfer(Tabelle),
                Ausblenden(Textflaeche)
            ]
        );
        assert_eq!(
            tauschschritte(Tabelle, Textflaeche, true),
            vec![
                Einblenden(Textflaeche),
                Ersthelfer(Textflaeche),
                Ausblenden(Tabelle)
            ]
        );
    }

    /// Haelt die alte Flaeche den Ersthelfer nicht, bleibt er, wo er ist: ein
    /// Dateiwechsel aus dem Dateifenster heraus holt den Fokus nicht in den
    /// Editor.
    #[test]
    fn ohne_ersthelfer_wird_nur_getauscht() {
        use Flaeche::{Tabelle, Textflaeche};
        use Tauschschritt::{Ausblenden, Einblenden};
        assert_eq!(
            tauschschritte(Textflaeche, Tabelle, false),
            vec![Einblenden(Tabelle), Ausblenden(Textflaeche)]
        );
    }

    /// Die Saetze der Quicknote, soweit sie Meldungen des Editors sind, sind
    /// paarweise verschieden und nennen keine Zahl ausser der Zeichenzahl
    /// (Entscheidung 6 des Plans der Quicknote): eine Grenze in einer Meldung
    /// wanderte mit `EDITORGRENZE`.
    #[test]
    fn die_saetze_der_quicknote_sind_verschieden_und_ohne_grenze() {
        let saetze: Vec<String> = [
            Editormeldung::QuicknoteKopiert { zeichen: 7 },
            Editormeldung::QuicknoteLeer,
            Editormeldung::QuicknoteNichtKopiert,
            Editormeldung::QuicknoteZuGross,
        ]
        .iter()
        .map(Editormeldung::text)
        .collect();
        for (stelle, satz) in saetze.iter().enumerate() {
            for anderer in &saetze[stelle + 1..] {
                assert_ne!(satz, anderer);
            }
            let ziffern: String = satz.chars().filter(char::is_ascii_digit).collect();
            let erlaubt = if stelle == 0 { "7" } else { "" };
            assert_eq!(ziffern, erlaubt, "„{satz}“ nennt eine Zahl");
            assert!(
                satz.contains("Quicknote"),
                "„{satz}“ nennt die Quicknote nicht"
            );
        }
    }

    /// Die drei Saetze des Kopierens im Protokoll sind in jeder Sprache
    /// paarweise verschieden, nennen die Quicknote nicht und versprechen weder
    /// ein Leeren noch ein Schliessen (E7 des Plans
    /// `261111-2248-plan-protokolldatei-traegt-kopieren-singlestrip-format.md`):
    /// im Protokoll kopiert der Befehl allein.
    #[test]
    fn die_saetze_des_protokolls_sind_verschieden_und_nennen_die_quicknote_nicht() {
        use krk_core::sprache::Sprache;
        for sprache in Sprache::ALLE {
            let (einzahl, mehrzahl) = sprache.zahlwort(Zahlwort::ProtokolltextKopiert);
            let saetze = [
                einzahl,
                mehrzahl,
                sprache.text(Text::ProtokolltextLeer),
                sprache.text(Text::ProtokolltextNichtKopiert),
            ];
            // Einzahl und Mehrzahl duerfen gleich lauten (deutsch „Zeichen“);
            // verschieden sind die drei Meldungen untereinander.
            for (stelle, satz) in saetze.iter().enumerate() {
                for (weiter, anderer) in saetze.iter().enumerate().skip(stelle + 1) {
                    if (stelle, weiter) != (0, 1) {
                        assert_ne!(satz, anderer, "{sprache:?}");
                    }
                }
            }
            for satz in saetze {
                let klein = satz.to_lowercase();
                for wort in [
                    "quicknote",
                    "geleert",
                    "geschlossen",
                    "emptied",
                    "cleared",
                    "closed",
                    "vidé",
                    "fermé",
                ] {
                    assert!(
                        !klein.contains(wort),
                        "{sprache:?}: „{satz}“ nennt „{wort}“"
                    );
                }
            }
        }
        let gemeldet: Vec<String> = [
            Editormeldung::ProtokolltextKopiert { zeichen: 7 },
            Editormeldung::ProtokolltextLeer,
            Editormeldung::ProtokolltextNichtKopiert,
        ]
        .iter()
        .map(Editormeldung::text)
        .collect();
        assert!(
            gemeldet[0].contains('7'),
            "„{}“ nennt die Zahl nicht",
            gemeldet[0]
        );
        assert_ne!(gemeldet[0], gemeldet[1]);
        assert_ne!(gemeldet[1], gemeldet[2]);
        assert_ne!(gemeldet[0], gemeldet[2]);
    }

    /// Die Quicknote zeigt ihre eigene Flaeche, keine Tabelle, und `esc` in
    /// ihr richtet sich nach ihr selbst (Schritt 2 des Plans
    /// `260927-0110_*_plan-f10-oeffnet-quicknote-mit-fluechtigem-puffer.md`).
    #[test]
    fn die_quicknote_zeigt_ihre_eigene_flaeche() {
        assert_eq!(flaeche_der_form(Editorform::Quicknote), Flaeche::Quicknote);
        assert_eq!(eintragsart_der_form(Editorform::Quicknote), None);
        assert_eq!(
            esc_regel(Editorform::Quicknote, None),
            Editorform::Quicknote
        );
    }

    /// Die Quicknote stellt auf dem Hauptfaden keinen Systemaufruf an die
    /// Platte (Entscheidung 15 des Plans
    /// `261031-1034-plan-quicknote-sichert-sich-als-scratch-txt-und-traegt-strip-und-format.md`):
    /// Lesen und Schreiben von `quicknote.txt` laufen auf dem Faden
    /// `krk-quicknote`.
    ///
    /// Gelesen werden die Ruempfe der Wege des Editorbereichs, die die
    /// Quicknote bauen, ihre Sicherung starten, vormerken, geben und abholen,
    /// sie verlassen und umformen, und die Codezeilen von
    /// `appkit/quicknote.rs` vor ihrem Pruefmodul; in keinem steht `std::fs`,
    /// `fs::`, `File::`, `metadata(`, `datei::` oder `Stempel::von_pfad`.
    /// **Die eine benannte Ausnahme ist `quicknote_abschliessen`**, das beim
    /// Beenden hoechstens zwei Sekunden auf den Faden wartet; die Probe liest
    /// es nicht.
    ///
    /// **Was sie nicht sieht:** einen Systemaufruf in einer tiefer gerufenen
    /// Funktion einer anderen Datei, etwa in `Sicherung::schreiben` (der
    /// heute allein einen Kanal beschickt), und einen Weg, der unter anderem
    /// Namen an diesen Ruempfen vorbei auf die Platte geht.
    #[test]
    fn die_quicknote_stellt_auf_dem_hauptfaden_keinen_systemaufruf() {
        use super::super::anwendung::quelltextproben::{datei, rumpf};

        let nadeln = [
            concat!("std::", "fs"),
            concat!("fs", "::"),
            concat!("File", "::"),
            concat!("metadata", "("),
            concat!("datei", "::"),
            concat!("Stempel::", "von_pfad"),
        ];
        let editor = datei("krk-ui/src/appkit/editor.rs");
        let mut gelesen: Vec<(String, String)> = [
            "quicknote",
            "quicknote_bauen",
            "quicknote_sicherung_starten",
            "quicknote_vormerken",
            "quicknote_sichern",
            "quicknote_sicherung_einziehen",
            "quicknote_sicherung_laeuft",
            "quicknote_verlassen",
            "quicknote_umformen",
        ]
        .iter()
        .map(|name| ((*name).to_owned(), rumpf(&editor, name)))
        .collect();
        let flaeche = datei("krk-ui/src/appkit/quicknote.rs");
        let (code, _) = flaeche
            .split_once(concat!("#[cfg(test)]\nmod ", "tests {"))
            .expect("das Pruefmodul steht am Fuss der Datei");
        let code: String = crate::quellbaum::codezeilen(code)
            .collect::<Vec<_>>()
            .join("\n");
        gelesen.push(("appkit/quicknote.rs".to_owned(), code));
        for (wo, rumpf) in &gelesen {
            for nadel in nadeln {
                assert!(
                    !rumpf.contains(nadel),
                    "{wo} nennt {nadel} und fragt damit auf dem Hauptfaden die Platte"
                );
            }
        }
    }

    /// Vor dem Einlesen ist die Flaeche der Quicknote nicht bearbeitbar, und
    /// frei wird sie erst, wenn die Sicherung den Stand nach dem Lesen kennt
    /// (Entscheidung 3 des Plans der Sicherung).
    ///
    /// **Am Quelltext und nicht an einer Flaeche**, aus dem Grund ueber den
    /// Proben des Umbauwegs: eine `NSTextView`, deren Text sich aendert, liess
    /// sich unter `libtest` nicht fahren (am 261031 wieder gemessen: der
    /// Prueflauf hing). Seit dem 261101 laeuft die Probe im Pruefziel
    /// `hauptfaden` auf dem wirklichen Hauptfaden, und dieser Grund faellt; ob
    /// sie dort eine Flaeche bekommt, ist nicht entschieden. Was sie nicht sieht, ist, ob AppKit eine nicht
    /// bearbeitbare Flaeche wirklich unberuehrt laesst; das ist am 261031 im
    /// laufenden Programm gemessen
    /// (`messungen/261031-1300-quicknote-textdidchange.txt`).
    #[test]
    fn vor_dem_einlesen_ist_die_flaeche_nicht_bearbeitbar() {
        use super::super::anwendung::quelltextproben::{datei, rumpf};

        let quelle = datei("krk-ui/src/appkit/editor.rs");
        let bauen = rumpf(&quelle, "quicknote_bauen");
        assert!(
            bauen.contains("quicknote.bearbeitbar_setzen(false)"),
            "die Quicknote entsteht bearbeitbar"
        );
        let einziehen = rumpf(&quelle, "quicknote_sicherung_einziehen");
        let ungelesen = einziehen
            .find("vorher == Sicherungsstand::Ungelesen")
            .expect("die Freigabe fragt nicht nach dem Stand vor dem Abholen");
        let frei = einziehen
            .find("quicknote.bearbeitbar_setzen(true)")
            .expect("die Flaeche wird nach dem Lesen nicht frei");
        assert!(ungelesen < frei);
        let eingesetzt = einziehen
            .find("quicknote.einsetzen_ohne_rueckgaengig(&text)")
            .expect("der gelesene Text wird nicht eingesetzt");
        assert!(
            eingesetzt < frei,
            "die Flaeche wird frei, bevor der Text steht"
        );
    }

    /// Eine Umformung, die nichts aendert, ergibt keine Ersetzung und damit
    /// keinen leeren Rueckgaengigeintrag (Entscheidung 12 des Plans der
    /// Sicherung): `umgeformt` antwortet `None`, und `quicknote_umformen`
    /// kehrt dann mit der Meldung zurueck, bevor es `ersetzen` ruft.
    #[test]
    fn eine_umformung_ohne_aenderung_legt_keinen_rueckgaengigeintrag_an() {
        use super::super::anwendung::quelltextproben::{datei, rumpf};

        assert_eq!(umgeformt(Umformung::Singlestrip, "ls -la"), None);
        assert_eq!(umgeformt(Umformung::Format, "Ein Satz.\n"), None);
        assert_eq!(
            umgeformt(Umformung::Singlestrip, "  ls -la  \n"),
            Some("ls -la".to_owned())
        );
        let quelle = rumpf(&datei("krk-ui/src/appkit/editor.rs"), "quicknote_umformen");
        let unveraendert = quelle
            .find("Editormeldung::QuicknoteUnveraendert(art)")
            .expect("die Umformung meldet „nichts zu aendern“ nicht");
        let ersetzen = quelle
            .find(concat!("quicknote.", "ersetzen("))
            .expect("die Umformung ersetzt nicht ueber den einen Weg");
        assert!(unveraendert < ersetzen);
    }

    /// E6 des Plans der Protokollknoepfe: die Umformung am Stand einer
    /// Protokolldatei rechnet an der Auswahl, bei leerer Auswahl am ganzen
    /// Stand, und nennt den Bereich des Ergebnisses im neuen Stand; aendert
    /// sie nichts, antwortet sie `None`. Je fuer Singlestrip und Format.
    ///
    /// **Mit einem Zeichen ausserhalb der BMP vor der Auswahl**: es zaehlt in
    /// der Flaeche zwei Einheiten und im Stand vier Bytes, und ein Schnitt in
    /// der falschen Koordinate verduerbe den Text oder braeche an einer
    /// Zeichengrenze ab.
    #[test]
    fn die_umformung_am_protokoll_rechnet_an_auswahl_oder_ganzem_stand() {
        // Singlestrip am ganzen Stand, bei leerer Auswahl gleich an welcher
        // Stelle die Schreibmarke steht.
        for marke in [NSRange::new(0, 0), NSRange::new(4, 0)] {
            assert_eq!(
                protokoll_umgeformt(Umformung::Singlestrip, "  ls -la  \n", marke),
                Some(Protokollumbau {
                    text: "ls -la".to_owned(),
                    anfang: 0,
                    ende: 6,
                })
            );
        }

        // Singlestrip an der Auswahl; davor steht ein Zeichen ausserhalb der
        // BMP (zwei Einheiten, vier Bytes) und ein Umbruch.
        let stand = "\u{1F600}\n  ls -la  \nRest\n";
        let vor = "\u{1F600}\n";
        let gewaehlt = "  ls -la  ";
        let auswahl = NSRange::new(
            koordinaten::einheiten(vor),
            koordinaten::einheiten(gewaehlt),
        );
        assert_eq!(auswahl.location, 3, "zwei Einheiten und der Umbruch");
        let umbau = protokoll_umgeformt(Umformung::Singlestrip, stand, auswahl)
            .expect("die Auswahl aendert sich");
        assert_eq!(umbau.text, "\u{1F600}\nls -la\nRest\n");
        assert_eq!(&umbau.text[umbau.anfang..umbau.ende], "ls -la");
        assert_eq!(umbau.anfang, vor.len());

        // Format an der Auswahl und am ganzen Stand: das Ergebnis ist, was
        // `umgeformt` aus dem Ausschnitt macht, und der Rest steht Byte fuer
        // Byte.
        let absatz = "- ein Punkt, der im Terminal\n  umgebrochen wurde\n";
        let geformt = umgeformt(Umformung::Format, absatz);
        let stand = format!("\u{1F600} Kopf\n\n{absatz}\nFuss\n");
        let vor = "\u{1F600} Kopf\n\n";
        let auswahl = NSRange::new(koordinaten::einheiten(vor), koordinaten::einheiten(absatz));
        match (
            geformt,
            protokoll_umgeformt(Umformung::Format, &stand, auswahl),
        ) {
            (Some(geformt), Some(umbau)) => {
                assert_eq!(umbau.text, format!("{vor}{geformt}\nFuss\n"));
                assert_eq!(&umbau.text[umbau.anfang..umbau.ende], geformt);
            }
            (None, None) => panic!("das Beispiel der Probe aendert sich unter Format nicht"),
            anderes => panic!("Ausschnitt und Stand antworten verschieden: {anderes:?}"),
        }
        let ganz = protokoll_umgeformt(Umformung::Format, &stand, NSRange::new(0, 0));
        assert_eq!(
            ganz.map(|umbau| (umbau.anfang, umbau.ende, Some(umbau.text))),
            umgeformt(Umformung::Format, &stand).map(|text| (0, text.len(), Some(text))),
            "bei leerer Auswahl der ganze Stand"
        );

        // Unveraendert: keine Handlung, an der Auswahl wie am ganzen Stand.
        for art in [Umformung::Singlestrip, Umformung::Format] {
            assert_eq!(protokoll_umgeformt(art, "", NSRange::new(0, 0)), None);
        }
        assert_eq!(
            protokoll_umgeformt(Umformung::Singlestrip, "ls -la", NSRange::new(0, 0)),
            None
        );
        assert_eq!(
            protokoll_umgeformt(Umformung::Format, "Ein Satz.\n", NSRange::new(0, 0)),
            None
        );
        assert_eq!(
            protokoll_umgeformt(Umformung::Singlestrip, "\u{1F600}  x  \nls -la", {
                let vor = koordinaten::einheiten("\u{1F600}  x  \n");
                NSRange::new(vor, 6)
            }),
            None,
            "die gewaehlte Zeile ist schon ein Befehl"
        );
        assert_eq!(
            protokoll_umgeformt(Umformung::Format, "  x  \nEin Satz.\n", NSRange::new(6, 10)),
            None
        );

        // Ein Bereich hinter dem Textende und einer mitten in einem
        // Ersatzzeichenpaar brechen nicht ab und schneiden auf Zeichengrenzen.
        assert_eq!(
            protokoll_umgeformt(Umformung::Singlestrip, "ls", NSRange::new(40, 5)),
            None
        );
        let umbau = protokoll_umgeformt(
            Umformung::Singlestrip,
            "\u{1F600}  ls  ",
            NSRange::new(1, 40),
        )
        .expect("der Rest aendert sich");
        assert!(umbau.text.is_char_boundary(umbau.anfang));
        assert!(umbau.text.is_char_boundary(umbau.ende));
    }

    /// Der Stand einer CSV oder TSV traegt ihre Zeilenenden selbst, und die
    /// drei Schaltflaechen stehen vor ihrer Rohansicht in `minutes/`
    /// (Defekt `261112-0002-format-und-singlestrip-stellen-eine-crlf-csv-in-minutes-auf-lf-auch-wenn-sonst-nichts-zu-aendern-ist.md`):
    /// eine Umformung, die ausser den Zeilenenden nichts aendert, ist keine
    /// Handlung, und ein umgeformter Ausschnitt eines Standes mit `\r\n`
    /// traegt kein einzelnes `\n`. Je fuer Singlestrip und Format.
    #[test]
    fn die_umformung_am_protokoll_haelt_die_zeilenenden_des_ausschnitts() {
        /// Ob jedes `\n` hinter einem `\r` steht.
        fn ohne_einzelnes_lf(text: &str) -> bool {
            text.replace("\r\n", "").find('\n').is_none()
        }

        // Nichts zu aendern, am ganzen Stand und an der Auswahl: `None`, und
        // zwar auch bei gemischten Zeilenenden und einem einzelnen `\r`.
        for stand in [
            "a,b\r\n1,2\r\n",
            "a,b\r\n1,2",
            "a,b\r\n1,2\n3,4\r\n",
            "a,b\r1,2\r\n",
        ] {
            assert_eq!(
                protokoll_umgeformt(Umformung::Format, stand, NSRange::new(0, 0)),
                None,
                "Format an {stand:?}"
            );
            assert_eq!(
                protokoll_umgeformt(
                    Umformung::Format,
                    stand,
                    NSRange::new(0, koordinaten::einheiten(stand))
                ),
                None,
                "Format an der Auswahl von {stand:?}"
            );
        }
        for stand in ["ls -la", "kopf\r\nls -la\r\n"] {
            let vor = stand.len() - stand.trim_start_matches("kopf\r\n").len();
            assert_eq!(
                protokoll_umgeformt(Umformung::Singlestrip, stand, NSRange::new(vor, 6)),
                None,
                "Singlestrip an {stand:?}"
            );
        }

        // Singlestrip an zwei Zeilen eines Standes mit `\r\n`: der Rest
        // steht Byte fuer Byte, und kein `\n` steht allein.
        let stand = "kopf\r\n  ls \\\r\n  -la  \r\nfuss\r\n";
        let vor = "kopf\r\n";
        let gewaehlt = "  ls \\\r\n  -la  ";
        let umbau = protokoll_umgeformt(
            Umformung::Singlestrip,
            stand,
            NSRange::new(vor.len(), gewaehlt.len()),
        )
        .expect("die Auswahl aendert sich");
        assert_eq!(umbau.text, "kopf\r\nls -la\r\nfuss\r\n");
        assert_eq!(&umbau.text[umbau.anfang..umbau.ende], "ls -la");

        // Format am ganzen Stand mit `\r\n`: dasselbe Ergebnis wie am Stand
        // mit `\n`, mit `\r\n` an jedem Zeilenende.
        let lf = "- ein Punkt, der im Terminal\n  umgebrochen wurde\n\nZweiter Absatz, der im Kopf\n  umgebrochen wurde\n";
        let geformt = umgeformt(Umformung::Format, lf).expect("das Beispiel aendert sich");
        assert!(geformt.contains('\n'), "das Ergebnis traegt Zeilenenden");
        let crlf = lf.replace('\n', "\r\n");
        let umbau = protokoll_umgeformt(Umformung::Format, &crlf, NSRange::new(0, 0))
            .expect("der Stand aendert sich");
        assert_eq!(umbau.text, geformt.replace('\n', "\r\n"));
        assert!(ohne_einzelnes_lf(&umbau.text));
        assert_eq!((umbau.anfang, umbau.ende), (0, umbau.text.len()));

        // Gemischt und geaendert: das erste Zeilenende des Ausschnitts
        // entscheidet, hier `\r\n`, und ein einzelnes `\r` zaehlt als
        // Zeilenende, entscheidet aber nichts.
        let gemischt = lf.replacen('\n', "\r\n", 1).replacen("\n\n", "\r\r", 1);
        let umbau = protokoll_umgeformt(Umformung::Format, &gemischt, NSRange::new(0, 0))
            .expect("der Stand aendert sich");
        assert_eq!(umbau.text, geformt.replace('\n', "\r\n"));
        // Steht das erste `\n` allein, bleibt es bei `\n`.
        let umgekehrt = lf.replacen("\n\n", "\r\n\r\n", 1);
        let umbau = protokoll_umgeformt(Umformung::Format, &umgekehrt, NSRange::new(0, 0))
            .expect("der Stand aendert sich");
        assert_eq!(umbau.text, geformt);

        // Ein Schnitt zwischen `\r` und `\n` laesst das Paar ganz ausserhalb
        // des Ausschnitts, am Anfang wie am Ende.
        let stand = "kopf\r\n  ls  \r\nfuss\r\n";
        let umbau = protokoll_umgeformt(
            Umformung::Singlestrip,
            stand,
            NSRange::new("kopf\r".len(), "\n  ls  \r".len()),
        )
        .expect("die Auswahl aendert sich");
        assert_eq!(umbau.text, "kopf\r\nls\r\nfuss\r\n");
        assert_eq!(&umbau.text[umbau.anfang..umbau.ende], "ls");
        for auswahl in [NSRange::new(4, 1), NSRange::new(5, 1)] {
            assert_eq!(
                protokoll_umgeformt(Umformung::Singlestrip, stand, auswahl),
                None,
                "die Haelfte eines Zeilenendes allein: {auswahl:?}"
            );
        }
    }

    /// E6 des Plans der Protokollknoepfe am Quelltext: `protokoll_umformen`
    /// schreibt ueber den einen Umbauweg des Editors und nach der Meldung
    /// „nichts zu aendern“, `quicknote_umformen` bleibt bei dem einen
    /// Ersetzungsweg der Quicknote, und die Wahl zwischen beiden steht in
    /// `notiztext_umformen`, die der Anwendungsdelegierte ruft.
    ///
    /// **Was sie nicht sieht:** ob die Flaeche nach dem Umbau das Ergebnis
    /// wirklich ausgewaehlt zeigt und ob `cmd+z` ihn zuruecknimmt; das zeigt
    /// allein das laufende Buendel.
    #[test]
    fn das_protokoll_wird_ueber_den_umbauweg_umgeformt_und_die_quicknote_ueber_ihren() {
        use super::super::anwendung::quelltextproben::{datei, rumpf};

        let quelle = datei("krk-ui/src/appkit/editor.rs");
        let protokoll = rumpf(&quelle, "protokoll_umformen");
        let unveraendert = protokoll
            .find("Editormeldung::QuicknoteUnveraendert(art)")
            .expect("die Umformung am Protokoll meldet „nichts zu aendern“ nicht");
        let umbau = protokoll
            .find(concat!("self.", "umbau_anwenden("))
            .expect("das Protokoll wird nicht ueber den einen Umbauweg umgeformt");
        assert!(unveraendert < umbau);
        assert!(protokoll.contains(concat!("protokoll_", "umgeformt(")));
        for fremd in [
            concat!("quicknote.", "ersetzen("),
            concat!("stand_", "einsetzen("),
            concat!("stand_", "erneuern("),
            concat!("zelle_", "uebernehmen("),
        ] {
            assert!(
                !protokoll.contains(fremd),
                "protokoll_umformen nennt {fremd}"
            );
        }

        let quicknote = rumpf(&quelle, "quicknote_umformen");
        assert!(quicknote.contains(concat!("quicknote.", "ersetzen(")));
        assert!(
            !quicknote.contains(concat!("umbau_", "anwenden(")),
            "die Quicknote hat keinen Stand im Modell"
        );

        let wahl = rumpf(&quelle, "notiztext_umformen");
        let offen = wahl
            .find(concat!("self.quicknote_", "offen()"))
            .expect("die Wahl fragt nicht, ob die Quicknote offen ist");
        let erst = wahl
            .find(concat!("self.quicknote_", "umformen(art)"))
            .expect("die Wahl erreicht die Quicknote nicht");
        let sonst = wahl
            .find(concat!("self.protokoll_", "umformen(art)"))
            .expect("die Wahl erreicht das Protokoll nicht");
        assert!(offen < erst && erst < sonst);

        let delegierter = rumpf(
            &datei("krk-ui/src/appkit/anwendung.rs"),
            "quicknote_umformen",
        );
        assert!(
            delegierter.contains(concat!("editor.notiztext_", "umformen(art)")),
            "der Anwendungsdelegierte ruft die Wahl nicht"
        );
    }

    /// Die Textmarke fragt die Quicknote vor dem Modell (Entscheidung 8 des
    /// Plans der Quicknote): sonst gaebe eine offene `secrets.txt` darunter
    /// ihren Satz, oder eine Datei darunter bekaeme eine Marke, die der Nutzer
    /// nicht vor Augen hat.
    #[test]
    fn die_textmarke_fragt_die_quicknote_vor_dem_modell() {
        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let rumpf = rumpf(
            &datei("krk-ui/src/appkit/editor.rs"),
            "textmarke_verweigert",
        );
        let quicknote = rumpf
            .find(concat!("self.quicknote_", "offen()"))
            .expect("textmarke_verweigert fragt die Quicknote nicht");
        let modell = rumpf
            .find(concat!(".textmarke_", "verweigert()"))
            .expect("textmarke_verweigert fragt das Modell nicht mehr");
        assert!(
            quicknote < modell,
            "das Modell wird vor der Quicknote gefragt"
        );
        assert!(rumpf.contains(concat!("Text::Quicknote", "KeineTextmarken")));
    }

    /// Eine Datei, die hereinkommt, verlaesst die Quicknote, und zwar nach der
    /// Uebernahme der Zelle (Schritt 6 des Plans der Quicknote): eine
    /// abgewiesene Zelle haelt das Oeffnen an und laesst die Quicknote, wie sie
    /// war.
    #[test]
    fn eine_hereinkommende_datei_verlaesst_die_quicknote_nach_der_zelle() {
        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let rumpf = rumpf(&datei("krk-ui/src/appkit/editor.rs"), "datei_oeffnen");
        let zelle = rumpf
            .find(concat!("self.zelle_", "uebernehmen()"))
            .expect("datei_oeffnen uebernimmt die Zelle nicht mehr");
        let abgewiesen = rumpf
            .find(concat!("Ladeausgang::Zelle", "Abgewiesen("))
            .expect("datei_oeffnen meldet die abgewiesene Zelle nicht mehr");
        let verlassen = rumpf
            .find(concat!("self.quicknote_", "verlassen()"))
            .expect("datei_oeffnen verlaesst die Quicknote nicht");
        let modell = rumpf
            .find(concat!("self.ladeauftrag_", "erteilen(pfad, None)"))
            .expect("datei_oeffnen oeffnet nicht mehr ueber das Modell");
        assert!(zelle < abgewiesen && abgewiesen < verlassen && verlassen < modell);
    }

    /// Die gebaute Flaeche der Quicknote ist kein Rich Text, nimmt keine
    /// Grafiken, erlaubt Rueckgaengig, und ihr Verwalter ist der eigene der
    /// Quicknote und nicht der eines Fensters.
    ///
    /// **Sie steht hier und nicht im Pruefmodul von `super::quicknote`**, weil
    /// sie eine Ansicht baut und deshalb im Pruefziel `hauptfaden` laeuft; die
    /// Liste [`HAUPTFADENPROBEN`] dieses Pruefmoduls fuehrt sie, und den Marker
    /// bekommt sie vom Laeufer auf dem Hauptfaden. Unter `libtest` hing sie.
    fn die_flaeche_der_quicknote_ist_reiner_text_mit_eigenem_verwalter(mtm: MainThreadMarker) {
        let quicknote = Quicknote::bauen(mtm, probenrahmen());
        let flaeche = quicknote.textflaeche();
        assert!(!flaeche.isRichText(), "die Quicknote nimmt Rich Text");
        assert!(!flaeche.importsGraphics(), "die Quicknote nimmt Grafiken");
        assert!(
            flaeche.allowsUndo(),
            "die Quicknote erlaubt kein Rueckgaengig"
        );
        assert!(flaeche.isEditable());
        let verwalter = flaeche
            .undoManager()
            .expect("die Flaeche nennt ohne Fenster keinen Verwalter");
        assert!(
            verwalter.isEqual(Some(quicknote.verwalter())),
            "der Verwalter der Flaeche ist nicht der eigene der Quicknote"
        );
        assert!(quicknote.rolle().isHidden(), "die Rolle entsteht sichtbar");
    }

    /// Die Tabelle gehoert zu `tasks.txt` und zu `secrets.txt`
    /// in der Formatansicht; eine `.md` und jede Datei in der Rohansicht zeigen
    /// die Textflaeche. Beide Tabellenformen zeigen dieselbe Flaeche, in ihrer
    /// eigenen Art. `notes.txt` ist seit dem 261111 `Sonstiges` und zeigt in
    /// beiden Ansichten die Textflaeche (C3.1 des Spec
    /// `261111-0809-spec-menue-navigation-und-notizordner-mit-minutes.md`).
    #[test]
    fn die_form_folgt_aus_ansicht_und_dateityp() {
        let aufgaben = Dateityp::Eintraege(Sonderdatei::Aufgaben);
        assert_eq!(editorform(Ansicht::Format, aufgaben), Editorform::Aufgaben);
        assert_eq!(flaeche_der_form(Editorform::Aufgaben), Flaeche::Tabelle);
        assert_eq!(editorform(Ansicht::Roh, aufgaben), Editorform::Text);
        assert_eq!(flaeche_der_form(Editorform::Text), Flaeche::Textflaeche);
        assert_eq!(eintragsart_der_form(Editorform::Text), None);
        assert_eq!(
            eintragsart_der_form(Editorform::Aufgaben),
            Some(Eintragsart::Aufgaben)
        );
        // Seit Schritt 5.4b eine eigene Form in derselben Tabelle, seit dem
        // 261016 mit eigener Art und sechs Spalten (Plan der sechs Felder,
        // Schritt 4); die Rohansicht zeigt die Textflaeche.
        let geheimnisse = Dateityp::Eintraege(Sonderdatei::Geheimnisse);
        assert_eq!(
            editorform(Ansicht::Format, geheimnisse),
            Editorform::Geheimnisse
        );
        assert_eq!(flaeche_der_form(Editorform::Geheimnisse), Flaeche::Tabelle);
        assert_eq!(
            eintragsart_der_form(Editorform::Geheimnisse),
            Some(Eintragsart::Geheimnisse)
        );
        assert_eq!(editorform(Ansicht::Roh, geheimnisse), Editorform::Text);
        for typ in [Dateityp::Markdown, Dateityp::Sonstiges] {
            for ansicht in [Ansicht::Roh, Ansicht::Format] {
                assert_eq!(
                    editorform(ansicht, typ),
                    Editorform::Text,
                    "{typ:?} {ansicht:?}"
                );
            }
        }
    }

    /// Der Weg eines Oeffnens (Schritt 5.4b der krkhome-Arbeit): `secrets.txt`
    /// geht auf einen Befehl hin ueber das PIN-Blatt, aus der Sitzung nirgends
    /// hin, und die schon gehaltene laedt ohne PIN ueber die Abkuerzung. Jede
    /// andere Datei laedt wie bisher.
    #[test]
    fn secrets_txt_geht_ueber_das_blatt_und_aus_der_sitzung_nirgends_hin() {
        use Oeffnungsherkunft::{Befehl, Sitzung};
        let geheim = Some(Sonderdatei::Geheimnisse);
        assert_eq!(
            oeffnungsweg(Befehl, geheim, false),
            Oeffnungsweg::PinErfragen
        );
        assert_eq!(
            oeffnungsweg(Sitzung, geheim, false),
            Oeffnungsweg::Unterlassen
        );
        assert_eq!(oeffnungsweg(Befehl, geheim, true), Oeffnungsweg::Laden);
        for herkunft in [Befehl, Sitzung] {
            for sonderdatei in [None, Some(Sonderdatei::Aufgaben)] {
                for haelt in [false, true] {
                    assert_eq!(
                        oeffnungsweg(herkunft, sonderdatei, haelt),
                        Oeffnungsweg::Laden,
                        "{herkunft:?} {sonderdatei:?} {haelt}"
                    );
                }
            }
        }
    }

    /// `datei_oeffnen` fragt die Sonderdatei **vor** dem Ladeauftrag, und der
    /// Weg aus der Sitzung kehrt zurueck, ohne zu laden und ohne zu melden
    /// (Schritt 5.4b, C7.10 und C7.14).
    ///
    /// Eine Quelltextprobe, weil sich ein ganzer Editorbereich in keiner Probe
    /// bauen laesst; die Regel selbst misst die Probe darueber an
    /// [`oeffnungsweg`]. Hier steht, dass der Rumpf sie vor dem einen
    /// Ladeauftrag fragt, dass `Unterlassen` allein zurueckkehrt und dass der
    /// PIN-Bedarf ohne Ladeauftrag gemeldet wird.
    #[test]
    fn datei_oeffnen_fragt_die_sonderdatei_vor_dem_ladeauftrag() {
        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let quelle = datei("krk-ui/src/appkit/editor.rs");
        let oeffnen = rumpf(&quelle, "datei_oeffnen");
        let frage = oeffnen
            .find(".sonderdatei_genau(pfad)")
            .expect("datei_oeffnen fragt die Sonderdatei nicht genau");
        let weg = oeffnen
            .find("oeffnungsweg(herkunft")
            .expect("datei_oeffnen entscheidet den Weg nicht");
        let auftrag = oeffnen
            .find("self.ladeauftrag_erteilen(pfad, None)")
            .expect("datei_oeffnen erteilt keinen Ladeauftrag");
        assert!(
            frage < weg && weg < auftrag,
            "die Frage steht nach dem Ladeauftrag"
        );
        assert_eq!(
            oeffnen.matches("self.ladeauftrag_erteilen(").count(),
            1,
            "datei_oeffnen erteilt mehr als einen Ladeauftrag"
        );
        let unterlassen = oeffnen
            .split_once("Oeffnungsweg::Unterlassen =>")
            .map(|(_, rest)| rest.lines().next().unwrap_or_default().trim().to_owned())
            .expect("der Zweig aus der Sitzung fehlt");
        assert_eq!(unterlassen, "return,", "aus der Sitzung geschieht etwas");
        let pin = oeffnen
            .split_once("Oeffnungsweg::PinErfragen =>")
            .and_then(|(_, rest)| rest.split_once("return;"))
            .map(|(zweig, _)| zweig)
            .expect("der Zweig des PIN-Bedarfs fehlt");
        assert!(pin.contains("self.geheimnisgroesse_fragen_lassen(pfad)"));
        assert!(
            !pin.contains(".oeffnen(") && !pin.contains("ladeauftrag_erteilen"),
            "der PIN-Bedarf erteilt einen Ladeauftrag"
        );
        assert!(
            !pin.contains("takt_starten"),
            "der PIN-Bedarf startet den Takt"
        );
        // Der gemerkte Schluessel wird allein fuer `secrets.txt` gefragt, in der
        // Einzugsmethode des PIN-Bedarfs und vor dem Blatt (Schritt 5d des Plans
        // der sechs Felder).
        let einzug = rumpf(&quelle, "geheimnisgroesse_einziehen");
        let merker = einzug
            .find(concat!("tresorweg::gemerkter_", "schluessel("))
            .expect("der PIN-Bedarf fragt den Merker");
        assert!(merker < einzug.find("Ladeausgang::PinVerlangt").unwrap_or(0));
        assert_eq!(
            quelle.matches(concat!("gemerkter_", "schluessel(")).count(),
            1,
            "der Merker wird nicht allein in der Einzugsmethode gefragt"
        );
    }

    /// Die Antwort auf die Groesse gilt allein beim Stand der Frage, und jedes Feld
    /// zaehlt.
    #[test]
    fn die_geheimnisgroesse_gilt_allein_beim_stand_der_frage() {
        let gefragt = Oeffnungsstand {
            nummer: 2,
            gehalten: Some(PathBuf::from("/heim/secrets.txt")),
            quicknote: false,
        };
        assert!(geheimnisgroesse_gilt(&gefragt, &gefragt.clone()));
        for jetzt in [
            Oeffnungsstand {
                nummer: 3,
                ..gefragt.clone()
            },
            Oeffnungsstand {
                gehalten: Some(PathBuf::from("/heim/notes.txt")),
                ..gefragt.clone()
            },
            Oeffnungsstand {
                gehalten: None,
                ..gefragt.clone()
            },
            Oeffnungsstand {
                quicknote: true,
                ..gefragt.clone()
            },
        ] {
            assert!(
                !geheimnisgroesse_gilt(&gefragt, &jetzt),
                "ein anderer Stand laesst die Antwort durch: {jetzt:?}"
            );
        }
    }

    /// Die Groesse von `secrets.txt` steht auf dem Faden, und die Einzugsmethode
    /// ruft die reine Entscheidung (Defekt `261104-2000-…`; die Faelle haelt
    /// `die_geheimnisgroesse_gilt_allein_beim_stand_der_frage`).
    ///
    /// Dieselbe Bauform wie
    /// `der_loeschweg_stellt_auf_dem_hauptfaden_keinen_systemaufruf`. **Was sie
    /// nicht sieht:** `sonderdatei_genau` in `datei_oeffnen`, das fuer eine dritte
    /// Schreibweise ein `stat(2)` auf dem Hauptfaden stellt und ein benannter Rest
    /// der Regeldatei ist.
    #[test]
    fn die_geheimnisgroesse_stellt_auf_dem_hauptfaden_keinen_systemaufruf() {
        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let quelle = datei("krk-ui/src/appkit/editor.rs");
        for name in [
            "datei_oeffnen",
            "geheimnisgroesse_einziehen",
            "oeffnungsstand",
        ] {
            let rumpf = rumpf(&quelle, name);
            for nadel in ["fs::", "metadata("] {
                assert!(
                    !rumpf.contains(nadel),
                    "{name} enthaelt {nadel}: ein Systemaufruf auf dem Hauptfaden"
                );
            }
        }
        let huelle = rumpf(&quelle, "geheimnisgroesse_fragen_lassen");
        for nadel in [
            concat!("nebenfaden::befehl_", "fragen_lassen("),
            "PLATTENFRAGE",
            "metadata(",
            "self.oeffnungsstand()",
            "editor.geheimnisgroesse_einziehen(",
        ] {
            assert!(huelle.contains(nadel), "die Huelle enthaelt {nadel} nicht");
        }
        assert!(
            rumpf(&quelle, "geheimnisgroesse_einziehen").contains("if !geheimnisgroesse_gilt("),
            "die Einzugsmethode entscheidet nicht ueber die reine Funktion"
        );
        for name in ["datei_oeffnen", "geheimnisse_oeffnen", "neu_laden"] {
            assert!(
                rumpf(&quelle, name).contains("self.oeffnung_ueberholen()"),
                "{name} ueberholt eine laufende Frage nicht"
            );
        }
    }

    /// Der Tausch an echten Rollen: im Augenblick der Uebergabe ist die neue
    /// Flaeche schon sichtbar und die alte noch nicht ausgeblendet, danach ist
    /// nur die neue zu sehen. Die Uebergabe selbst zeichnet die Probe auf, weil
    /// `makeFirstResponder:` ein Fenster braucht.
    fn beim_tausch_ist_die_neue_flaeche_sichtbar_bevor_der_ersthelfer_uebergeht(
        mtm: MainThreadMarker,
    ) {
        let (textrolle, _text) = textflaeche_bauen(mtm, probenrahmen());
        let eintraege = Eintragsansicht::bauen(mtm, probenrahmen());
        let quicknote = Quicknote::bauen(mtm, probenrahmen());
        let rolle = |flaeche: Flaeche| -> &NSView {
            match flaeche {
                Flaeche::Textflaeche => &textrolle,
                Flaeche::Tabelle => eintraege.rolle(),
                Flaeche::Quicknote => quicknote.rolle(),
            }
        };
        // Eine Kette: jedes Paar beginnt bei der Flaeche, bei der das
        // vorige geendet hat, denn nur die gezeigte Flaeche ist sichtbar.
        for (alt, neu) in [
            (Flaeche::Textflaeche, Flaeche::Tabelle),
            (Flaeche::Tabelle, Flaeche::Textflaeche),
            (Flaeche::Textflaeche, Flaeche::Quicknote),
            (Flaeche::Quicknote, Flaeche::Tabelle),
            (Flaeche::Tabelle, Flaeche::Quicknote),
            (Flaeche::Quicknote, Flaeche::Textflaeche),
        ] {
            let mut uebergaben = Vec::new();
            tausch_ausfuehren(&tauschschritte(alt, neu, true), rolle, |flaeche| {
                uebergaben.push((flaeche, rolle(neu).isHidden(), rolle(alt).isHidden()));
            });
            assert_eq!(
                uebergaben,
                vec![(neu, false, false)],
                "eine Uebergabe, an die sichtbare neue Flaeche, solange die alte noch steht"
            );
            assert!(!rolle(neu).isHidden(), "{neu:?} ist zu sehen");
            assert!(rolle(alt).isHidden(), "{alt:?} ist ausgeblendet");
        }
    }

    /// Die Tabelle leitet ihre Zeilen aus dem Stand ab, beschneidet die
    /// Auswahl, wenn eine Zeile faellt, und nimmt keine Stelle hinter der
    /// letzten an.
    fn die_tabelle_zeigt_die_zeilen_des_standes(mtm: MainThreadMarker) {
        use krk_core::heimordner::eintraege::aufgaben;
        let eintraege = Eintragsansicht::bauen(mtm, probenrahmen());
        assert!(eintraege.rolle().isHidden(), "sie entsteht ausgeblendet");
        eintraege.zeilen_zeigen(eintragsansicht::aufgabenzeilen(AUFGABEN));
        assert_eq!(
            eintraege.tabelle().numberOfRows(),
            2,
            "Vorspann und fremde Zeile sind keine Zeilen"
        );

        eintraege.auswahl_setzen(Some(1));
        assert_eq!(eintraege.tabelle().selectedRow(), 1);
        eintraege.auswahl_setzen(Some(2));
        assert_eq!(
            eintraege.tabelle().selectedRow(),
            1,
            "eine Stelle hinter der letzten Zeile laesst die Auswahl stehen"
        );

        let ohne_letzte = aufgaben::loeschen(AUFGABEN, 1).expect("die zweite Aufgabe steht");
        eintraege.zeilen_zeigen(eintragsansicht::aufgabenzeilen(&ohne_letzte.text));
        assert_eq!(eintraege.tabelle().numberOfRows(), 1);
        assert_eq!(
            eintraege.tabelle().selectedRow(),
            0,
            "die Auswahl rueckt auf die neue letzte Zeile"
        );

        eintraege.zeilen_zeigen(Zeilen::Aufgaben(Vec::new()));
        assert_eq!(eintraege.tabelle().numberOfRows(), 0);
    }

    /// Textflaeche und Tabelle finden ueber die Antwortkette **denselben**
    /// Verwalter. Das ist die Bedingung dafuer, dass ein `cmd+z` mit der
    /// Tabelle als Ersthelfer das Tippen der ausgeblendeten Textflaeche und
    /// jeden Umbau zuruecknimmt: `NSWindow` beantwortet `undo:` mit dem
    /// Verwalter des Ersthelfers (Kopf von `rueckgaengigstapel_leeren`), und es
    /// gibt nur einen.
    fn textflaeche_und_tabelle_finden_denselben_verwalter(mtm: MainThreadMarker) {
        let sicht = Editorsicht::neu(mtm, probenrahmen());
        let (textrolle, text) = textflaeche_bauen(mtm, probenrahmen());
        let eintraege = Eintragsansicht::bauen(mtm, probenrahmen());
        sicht.addSubview(&textrolle);
        sicht.addSubview(eintraege.rolle());
        assert!(
            text.undoManager().is_none(),
            "die Voraussetzung: ohne Kette gibt es keinen Verwalter"
        );

        let verwalter = NSUndoManager::new(mtm);
        let halter = Verwalterhalter::alloc(mtm).set_ivars(verwalter.clone());
        // SAFETY: `init` von NSObject, die NSResponder erbt, hat die hier
        // angenommene Signatur.
        let halter: Retained<Verwalterhalter> = unsafe { msg_send![super(halter), init] };
        // SAFETY: Die Sicht hat keine Oberansicht und damit kein naechstes
        // Glied; der Halter hat selbst keines, ein Ring entsteht nicht, und
        // er lebt bis zum Ende dieser Probe.
        unsafe { sicht.setNextResponder(Some(&halter)) };

        let von_text = text.undoManager().expect("die Textflaeche findet ihn");
        let von_tabelle = eintraege
            .tabelle()
            .undoManager()
            .expect("die Tabelle findet ihn");
        assert!(von_text.isEqual(Some(&verwalter)));
        assert!(
            von_tabelle.isEqual(Some(&verwalter)),
            "ein Verwalter und kein zweiter Stapel"
        );
        eintraege.rolle().setHidden(false);
        textrolle.setHidden(true);
        assert!(
            text.undoManager()
                .is_some_and(|v| v.isEqual(Some(&verwalter))),
            "auch ausgeblendet bleibt die Textflaeche an demselben Verwalter"
        );
    }

    /// Jede Handlung des Kerns an `tasks.txt` ist ueber einen [`Umkehrpunkt`]
    /// Byte fuer Byte zuruecknehmbar und wiederherstellbar — das ist, was
    /// `umbau_anwenden` in den Verwalter legt.
    #[test]
    fn jede_aufgabenhandlung_ist_ueber_einen_umkehrpunkt_zuruecknehmbar() {
        use krk_core::heimordner::eintraege::{Richtung, aufgaben};
        let neustaende = [
            aufgaben::hinzufuegen(AUFGABEN, "Milch").expect("ein Text ohne Umbruch"),
            aufgaben::text_aendern(AUFGABEN, 0, "Brot und Butter")
                .expect("ein Text ohne Umbruch")
                .expect("die Aufgabe steht und der Text ist neu"),
            aufgaben::abhaken(AUFGABEN, 1).expect("die zweite Aufgabe steht"),
            aufgaben::loeschen(AUFGABEN, 0).expect("die erste Aufgabe steht"),
            aufgaben::verschieben(AUFGABEN, 1, Richtung::Hoch).expect("sie hat eine darueber"),
        ];
        for neustand in neustaende {
            let punkt = Umkehrpunkt::zwischen(AUFGABEN, &neustand.text, NSRange::new(0, 0));
            let zurueck = punkt.angewandt_auf(&neustand.text);
            assert_eq!(zurueck, AUFGABEN, "zurueck aus {:?}", neustand.text);
            let gegenweg = Umkehrpunkt::zwischen(&neustand.text, &zurueck, NSRange::new(0, 0));
            assert_eq!(gegenweg.angewandt_auf(&zurueck), neustand.text);
        }
    }

    /// Der Bereich, den ein Umbau an der Flaeche ersetzt, macht aus dem Stand
    /// davor den Stand danach, in AppKits Koordinate gerechnet; auch mit
    /// Umlauten, `\r\n` und einem Bildzeichen vor der Stelle
    /// (`261019-0037-die-zelluebernahme-an-16-mib-ist-ohne-setstring-gemessen-und-die-100-ms-grenze-des-plans-ist-nicht-entschieden.md`).
    /// Und der Umbau wie das Umkehren reichen ihn an `stand_erneuern`, die
    /// uebrigen Anlaesse den ganzen Stand.
    #[test]
    fn der_blockweise_vergleich_zaehlt_wie_der_bytevergleich() {
        let lang: Vec<u8> = (0..20_000u32).map(|i| (i % 251) as u8).collect();
        for stelle in [0, 1, 4095, 4096, 4097, 12_288, 19_999] {
            let mut anders = lang.clone();
            anders[stelle] ^= 0xff;
            let vorn = lang.iter().zip(&anders).take_while(|(l, r)| l == r).count();
            let hinten = lang
                .iter()
                .rev()
                .zip(anders.iter().rev())
                .take_while(|(l, r)| l == r)
                .count();
            assert_eq!(gleich_von_vorn(&lang, &anders), vorn, "{stelle}");
            assert_eq!(gleich_von_hinten(&lang, &anders), hinten, "{stelle}");
        }
        assert_eq!(gleich_von_vorn(&lang, &lang[..5000]), 5000);
        assert_eq!(gleich_von_hinten(&lang, &lang[15_000..]), 5000);
        assert_eq!(gleich_von_vorn(b"", b"abc"), 0);
    }

    /// Die Pruefung vor dem Teilersatz haelt allein die Grenzen: eine Flaeche,
    /// die nicht den erwarteten Stand traegt, laesst sie durch, sobald der
    /// Bereich hineinpasst. Bis zum 261019 sagte der Doc-Kommentar von
    /// `stand_einsetzen`, ein passender Bereich heisse, die Flaeche trage den
    /// Stand
    /// (`261019-1122-der-teilersatz-an-der-textflaeche-prueft-allein-die-laenge-und-der-doc-kommentar-sagt-mehr.md`);
    /// diese Probe zeigt, dass das nicht folgt, und haelt die Grenzen fest.
    #[test]
    fn ein_passender_bereich_sagt_nichts_ueber_den_stand_der_flaeche() {
        let vorher = "a;b\nc;d\n";
        let nachher = "a;b\nc;x\n";
        let punkt = Umkehrpunkt::zwischen(vorher, nachher, NSRange::new(0, 0));
        let Einsatz::Bereich { bereich, .. } = Einsatz::aus_umkehrpunkt(&punkt, nachher) else {
            panic!("ein Umbau ersetzt einen Bereich");
        };
        let abweichend = "z;z\nz;z\n";
        assert_ne!(abweichend, vorher);
        assert!(
            bereich_passt(bereich, abweichend.encode_utf16().count()),
            "eine gleich lange, abweichende Flaeche besteht die Pruefung"
        );
        assert!(!bereich_passt(
            bereich,
            bereich.location + bereich.length - 1
        ));
        assert!(!bereich_passt(NSRange::new(usize::MAX, 1), usize::MAX));

        use super::super::anwendung::quelltextproben::rumpf;
        let quelle = super::super::anwendung::quelltextproben::datei("krk-ui/src/appkit/editor.rs");
        let kommentar_und_rumpf = {
            let anfang = quelle
                .find("/// **[`Einsatz::Bereich`] ersetzt allein den geaenderten Bereich**")
                .expect("der Doc-Kommentar von stand_einsetzen");
            &quelle[anfang..]
        };
        assert!(
            !kommentar_und_rumpf[..kommentar_und_rumpf
                .find("fn stand_einsetzen")
                .expect("die Funktion")]
                .contains("traegt sie also nicht den Stand"),
            "der Doc-Kommentar schliesst nicht vom passenden Bereich auf den Stand"
        );
        assert!(rumpf(&quelle, "stand_einsetzen").contains("bereich_passt("));
    }

    #[test]
    fn ein_umbau_ersetzt_an_der_flaeche_allein_den_geaenderten_bereich() {
        let ersetzt = |vorher: &str, nachher: &str| -> String {
            let punkt = Umkehrpunkt::zwischen(vorher, nachher, NSRange::new(0, 0));
            let Einsatz::Bereich { bereich, ersatz } = Einsatz::aus_umkehrpunkt(&punkt, nachher)
            else {
                panic!("ein Umbau ersetzt einen Bereich");
            };
            let mut einheiten: Vec<u16> = vorher.encode_utf16().collect();
            let hinein: Vec<u16> = ersatz.encode_utf16().collect();
            einheiten.splice(bereich.location..bereich.location + bereich.length, hinein);
            String::from_utf16(&einheiten).expect("gueltiges UTF-16")
        };
        for (vorher, nachher) in [
            ("a;b\r\nc;d\r\n", "a;b\r\nc;x\r\n"),
            (
                "😀Äpfel;1,50\r\nB;\"x\ny\"\r\n",
                "😀Äpfel;1,75\r\nB;\"x\ny\"\r\n",
            ),
            ("a,b\n", "a,b\n,\n"),
            ("a,b\nc,d\n", "c,d\n"),
            ("", "x\n"),
            ("gleich", "gleich"),
        ] {
            assert_eq!(
                ersetzt(vorher, nachher),
                nachher,
                "{vorher:?} -> {nachher:?}"
            );
        }

        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let quelle = datei("krk-ui/src/appkit/editor.rs");
        for name in ["umbau_anwenden", "umkehren"] {
            assert!(
                rumpf(&quelle, name).contains(concat!("Einsatz::aus_", "umkehrpunkt(")),
                "{name} reicht den Bereich nicht"
            );
        }
        assert!(
            rumpf(&quelle, "stand_einsetzen")
                .contains(concat!("replaceCharactersInRange_", "withString("))
        );
    }

    /// `umbau_anwenden` geht den Weg von `treffer_ersetzen` und keinen
    /// zweiten: Abschrift, `bearbeiten`, Umkehrpunkt, Budget, `stand_erneuern`.
    /// Er leert keinen Verlauf und laesst keinen fallen.
    #[test]
    fn der_umbau_geht_den_weg_des_ersetzens() {
        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let quelle = datei("krk-ui/src/appkit/editor.rs");
        let umbau = rumpf(&quelle, "umbau_anwenden");
        for nadel in [
            concat!(".bear", "beiten("),
            concat!("Umkehrpunkt::zwi", "schen("),
            concat!("self.verlauf_fuer", "_umbau("),
            concat!("self.stand_er", "neuern("),
        ] {
            assert!(umbau.contains(nadel), "umbau_anwenden ruft {nadel} nicht");
        }
        for nadel in [
            concat!("Verlauf::Fa", "ellt"),
            concat!("rueckgaengigstapel", "_leeren("),
        ] {
            assert!(!umbau.contains(nadel), "umbau_anwenden ruft {nadel}");
        }
    }

    /// Das Suchblatt fuehrt die Wege der Tastenbefehle aus und keinen dritten.
    ///
    /// `suchblatt_beantworten` ruft die drei Befehle hinter `cmd+g`,
    /// `shift+cmd+r` und `ctrl+cmd+r` samt dem Suchbeginn und schreibt selbst
    /// weder in den Stand noch in den Rueckgaengigstapel: Budget und der eine
    /// Rueckgaengig-Schritt des Sammelersetzens haengen damit an denselben
    /// Stellen wie bei der Taste. Und das Blatt erreicht diesen Weg: der
    /// Rueckruf in `editor_suchen` (`anwendung.rs`) ruft ihn und nicht mehr
    /// allein den Suchbeginn.
    #[test]
    fn das_suchblatt_geht_die_wege_der_tastenbefehle() {
        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let quelle = datei("krk-ui/src/appkit/editor.rs");
        let antwort = rumpf(&quelle, "suchblatt_beantworten");
        for nadel in [
            concat!("self.weiter", "suchen()"),
            concat!("self.treffer_er", "setzen()"),
            concat!("self.alle_treffer_er", "setzen()"),
            concat!("self.suche_be", "ginnen("),
        ] {
            assert!(
                antwort.contains(nadel),
                "suchblatt_beantworten ruft {nadel} nicht"
            );
        }
        for nadel in [
            concat!(".bear", "beiten("),
            concat!("self.verlauf_fuer", "_umbau("),
            concat!("self.stand_er", "neuern("),
            concat!("Umkehrpunkt::zwi", "schen("),
        ] {
            assert!(
                !antwort.contains(nadel),
                "suchblatt_beantworten ruft {nadel}"
            );
        }

        let anwendung = datei("krk-ui/src/appkit/anwendung.rs");
        assert!(
            rumpf(&anwendung, "editor_suchen").contains(concat!(".suchblatt_beant", "worten(")),
            "das Suchblatt erreicht suchblatt_beantworten nicht"
        );
    }

    /// Die Tabelle zieht nach jeder Aenderung des Standes nach: aus
    /// `stand_erneuern` (Umbau, Umkehren, Oeffnen, Schliessen) und aus
    /// `text_zurueckschreiben`, dem Weg, auf dem das Tippen **und** sein
    /// Rueckgaengig ankommen. Ohne den zweiten zeigte die Tabelle nach einem
    /// `cmd+z` auf eine Tipp-Handlung der Rohansicht den Stand davor.
    #[test]
    fn die_tabelle_zieht_nach_jeder_aenderung_des_standes_nach() {
        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let quelle = datei("krk-ui/src/appkit/editor.rs");
        for name in ["stand_erneuern", "text_zurueckschreiben"] {
            assert!(
                rumpf(&quelle, name).contains(concat!("self.tabelle_", "nachziehen(")),
                "{name} zieht die Tabelle nicht nach"
            );
        }
    }

    /// Die Nachzuege des Standes ruehren die Flaechen nicht an: weder
    /// `setHidden:` noch `makeFirstResponder:` steht in ihren Ruempfen. Ein
    /// Tausch aus `stand_erneuern` liefe bei jedem Umbau und jedem `cmd+z`,
    /// also auch mitten in einem Rueckgaengig-Block. Bauart von
    /// `der_nachzug_der_anzeige_ruehrt_die_auslegung_nicht_an`.
    ///
    /// **Was sie nicht sieht:** einen Weg, der ueber eine dritte Funktion zum
    /// Tausch fuehrt, ohne sie hier beim Namen zu nennen. Deshalb stehen die
    /// beiden Gerufenen `darstellung_nachziehen` und `tabelle_nachziehen` mit
    /// in der Liste, und die Probe darunter haelt die Rufer des Tauschs.
    #[test]
    fn die_nachzuege_des_standes_ruehren_die_flaechen_nicht_an() {
        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let quelle = datei("krk-ui/src/appkit/editor.rs");
        for name in [
            "stand_erneuern",
            "text_zurueckschreiben",
            "umbau_anwenden",
            "darstellung_nachziehen",
            "tabelle_nachziehen",
        ] {
            let rumpf = rumpf(&quelle, name);
            for nadel in [
                concat!("set", "Hidden("),
                concat!("makeFirst", "Responder("),
                concat!("flaeche_", "waehlen("),
                concat!("tausch_", "ausfuehren("),
            ] {
                assert!(!rumpf.contains(nadel), "{name} ruft {nadel}");
            }
        }
    }

    /// Getauscht wird allein bei einem Wechsel von Datei oder Ansicht und
    /// seit dem 260927 beim Zeigen und Verlassen der Quicknote:
    /// `flaeche_waehlen` hat genau diese Rufer, `makeFirstResponder:`
    /// steht im Editor an genau einer Stelle, in `flaeche_waehlen`, und
    /// `setHidden:` allein in `tausch_ausfuehren` und, fuer die
    /// Schaltflaechenreihe des Protokolls, in `protokollknoepfe_nachfuehren`.
    #[test]
    fn getauscht_wird_allein_bei_einem_wechsel_von_datei_oder_ansicht() {
        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let quelle = datei("krk-ui/src/appkit/editor.rs");
        let (code, _) = quelle
            .split_once(concat!("#[cfg(test)]\nmod ", "tests {"))
            .expect("das Pruefmodul steht am Fuss der Datei");

        let rufer = [
            "ladeausgang_einziehen",
            "zurueckgehaltenes_uebernehmen",
            "schliessen",
            "ansicht_umschalten",
            "quicknote_zeigen",
            "quicknote_verlassen",
            // Das Trennzeichen einer CSV wechselt die Deutung, und laesst sich
            // die Datei im neuen Dialekt nicht als Tabelle zeigen, wechselt
            // die Ansicht auf Roh wie beim Ansichtswechsel (E2, E3).
            "trennzeichen_wechseln",
        ];
        for name in rufer {
            assert!(
                rumpf(&quelle, name).contains(concat!("self.flaeche_", "waehlen()")),
                "{name} tauscht nicht"
            );
        }
        let zeilen = |nadel: &str| {
            code.lines()
                .filter(|zeile| !zeile.trim_start().starts_with("//"))
                .filter(|zeile| zeile.contains(nadel))
                .count()
        };
        assert_eq!(
            zeilen(concat!("self.flaeche_", "waehlen()")),
            rufer.len(),
            "ein Rufer ausser denen der Liste"
        );
        assert_eq!(zeilen(concat!("makeFirst", "Responder(")), 1);
        assert!(rumpf(&quelle, "flaeche_waehlen").contains(concat!("makeFirst", "Responder(")));
        // Zwei in `tausch_ausfuehren`, die dritte blendet die
        // Schaltflaechenreihe des Protokolls ein und aus; sie ist keine
        // Flaeche und haelt nie den Ersthelfer.
        assert_eq!(zeilen(concat!("set", "Hidden(")), 3);
        assert!(rumpf(&quelle, "tausch_ausfuehren<'a>").contains(concat!("set", "Hidden(")));
        assert!(rumpf(&quelle, "protokollknoepfe_nachfuehren").contains(concat!("set", "Hidden(")));
    }

    // ------------------------------------------------------------------
    // Zellen, Anmeldung und die eine Uebernahmestelle (Schritt 3.2b)
    // ------------------------------------------------------------------
    //
    // **Dieselbe Zerlegung wie in 3.2a, aus demselben gemessenen Grund.** Eine
    // laufende Zelle braucht einen Feldeditor im Fenster, und ein Fenster
    // endet unter `libtest` mit `SIGABRT`. Gefahren werden deshalb die Teile
    // ohne Fenster: die Erkennung an einem selbst gebauten Feldeditor, die zwei
    // Delegiertenwege der Ansicht an echten Feldern mit aufzeichnenden Wegen,
    // die reine Rechnung jeder Handlung, und die Ruempfe der Rufer. Was offen
    // bleibt — `makeFirstResponder:` loest wirklich die zwei Delegiertenwege
    // aus, `esc` erreicht den Rang der Zelle —, ist Nutzerarbeit am laufenden
    // Buendel.

    /// Das Textfeld und das Ankreuzfeld einer Zeile, wie die Tabelle sie baut.
    fn felder_der_zeile(
        eintraege: &Eintragsansicht,
        zeile: isize,
    ) -> (Retained<NSTextField>, Retained<objc2_app_kit::NSButton>) {
        let zelle = eintraege
            .tabelle()
            .viewAtColumn_row_makeIfNecessary(0, zeile, true)
            .expect("die Tabelle baut die Zelle auch ohne Fenster");
        let zelle = zelle
            .downcast::<objc2_app_kit::NSTableCellView>()
            .expect("die Zelle ist eine NSTableCellView");
        // SAFETY: Ein Leser ohne Vorbedingung.
        let feld = unsafe { zelle.textField() }.expect("die Zelle nennt ihr Textfeld");
        let kasten = zelle
            .subviews()
            .iter()
            .find_map(|ansicht| ansicht.downcast::<objc2_app_kit::NSButton>().ok())
            .expect("die Zelle traegt ein Ankreuzfeld");
        (feld, kasten)
    }

    /// Ein Feldeditor mit dem genannten Delegierten, ohne Fenster.
    fn feldeditor_fuer(mtm: MainThreadMarker, delegierter: &NSObject) -> Retained<NSTextView> {
        let feldeditor = NSTextView::initWithFrame(NSTextView::alloc(mtm), probenrahmen());
        feldeditor.setFieldEditor(true);
        // SAFETY: `setDelegate:` nimmt ein Objekt; die Eigenschaft ist schwach,
        // und der Delegierte lebt in jeder Probe laenger als der Feldeditor.
        // Ein `NSTextField` erfuellt `NSTextViewDelegate` in der Kiste nicht
        // dem Typ nach, im Programm aber so, wie AppKit ihn beim Bearbeiten
        // einsetzt; deshalb `msg_send!` statt des getypten Setzers.
        let _: () = unsafe { msg_send![&feldeditor, setDelegate: delegierter] };
        feldeditor
    }

    /// C6.7: die laufende Zelle wird am Feldeditor erkannt, **bevor ein
    /// Zeichen getippt ist** — gefragt wird nach Feldeditor und Delegiertem,
    /// nicht nach einer Meldung ueber den Beginn. Der Feldeditor eines fremden
    /// Textfeldes, eine gewoehnliche Textflaeche mit demselben Delegierten und
    /// die Textflaeche des Editors werden nicht erkannt.
    fn die_laufende_zelle_wird_vor_dem_ersten_zeichen_erkannt_und_ein_fremdes_feld_nicht(
        mtm: MainThreadMarker,
    ) {
        let eintraege = Eintragsansicht::bauen(mtm, probenrahmen());
        eintraege.zeilen_zeigen(eintragsansicht::aufgabenzeilen(AUFGABEN));
        let (feld, _) = felder_der_zeile(&eintraege, 1);

        let feldeditor = feldeditor_fuer(mtm, &feld);
        assert_eq!(
            eintraege.laufende_zelle(&feldeditor),
            Some(eintragsansicht::Zelle {
                stelle: 1,
                spalte: 0
            }),
            "ein Feldeditor, dessen Delegierter das Feld der zweiten Zeile ist"
        );

        let fremd = NSTextField::textFieldWithString(ns_string!("Blatt"), mtm);
        let fremder_editor = feldeditor_fuer(mtm, &fremd);
        assert_eq!(
            eintraege.laufende_zelle(&fremder_editor),
            None,
            "ein Textfeld ausserhalb der Tabelle, etwa in einem Blatt"
        );

        let keine_feldeditorin = feldeditor_fuer(mtm, &feld);
        keine_feldeditorin.setFieldEditor(false);
        assert_eq!(eintraege.laufende_zelle(&keine_feldeditorin), None);

        let (_rolle, textflaeche) = textflaeche_bauen(mtm, probenrahmen());
        assert_eq!(eintraege.laufende_zelle(&textflaeche), None);
        assert_eq!(eintraege.laufende_zelle(eintraege.tabelle()), None);
    }

    /// Die Spalte im Buch der aufzeichnenden Wege: nichts fuer die erste,
    /// damit die Eintraege der Aufgabentabelle lesen wie vor Schritt 4.3.
    fn spaltenzusatz(zelle: eintragsansicht::Zelle) -> String {
        if zelle.spalte == eintragsansicht::THEMENSPALTE {
            String::new()
        } else {
            format!("/{}", zelle.spalte)
        }
    }

    /// Die Wege der Ansicht, aufgezeichnet.
    fn aufzeichnende_wege(
        pruefung: bool,
    ) -> (eintragsansicht::Zellenwege, Rc<RefCell<Vec<String>>>) {
        let buch = Rc::new(RefCell::new(Vec::new()));
        let (p, f, a, n, e) = (
            buch.clone(),
            buch.clone(),
            buch.clone(),
            buch.clone(),
            buch.clone(),
        );
        let wege = eintragsansicht::Zellenwege {
            pruefen: Box::new(move |zelle, text| {
                p.borrow_mut().push(format!(
                    "pruefen {}{} {text}",
                    zelle.stelle,
                    spaltenzusatz(zelle)
                ));
                pruefung
            }),
            festschreiben: Box::new(move |zelle, text| {
                f.borrow_mut().push(format!(
                    "festschreiben {}{} {text}",
                    zelle.stelle,
                    spaltenzusatz(zelle)
                ));
            }),
            abhaken: Box::new(move |zeile| {
                a.borrow_mut().push(format!("abhaken {zeile}"));
            }),
            anlegen: Box::new(move || {
                n.borrow_mut().push("anlegen".to_owned());
            }),
            einfuegen: Box::new(move |text| {
                e.borrow_mut().push(format!("einfuegen {text}"));
            }),
        };
        (wege, buch)
    }

    /// Die zwei Delegiertenwege: die Pruefung fragt mit Zeile und getipptem
    /// Text, ihr Nein bleibt ein Nein; das Ende schreibt genau einmal fest und
    /// zeigt danach die Ableitung, nicht den getippten Text.
    fn eine_endende_zelle_wird_geprueft_einmal_festgeschrieben_und_zeigt_die_ableitung(
        mtm: MainThreadMarker,
    ) {
        let eintraege = Eintragsansicht::bauen(mtm, probenrahmen());
        eintraege.zeilen_zeigen(eintragsansicht::aufgabenzeilen(AUFGABEN));
        let (feld, _) = felder_der_zeile(&eintraege, 0);

        let (wege, buch) = aufzeichnende_wege(false);
        eintraege.wege_setzen(wege);
        assert!(
            !eintraege.zelle_darf_enden(&feld, "a\nb"),
            "ein Nein der Pruefung laesst die Zelle in Bearbeitung"
        );

        let (wege, buch_ja) = aufzeichnende_wege(true);
        eintraege.wege_setzen(wege);
        assert!(eintraege.zelle_darf_enden(&feld, "Brot und Butter"));
        feld.setStringValue(ns_string!("Brot und Butter"));
        eintraege.zelle_geendet(&feld);
        assert_eq!(*buch.borrow(), vec!["pruefen 0 a\nb".to_owned()]);
        assert_eq!(
            *buch_ja.borrow(),
            vec![
                "pruefen 0 Brot und Butter".to_owned(),
                "festschreiben 0 Brot und Butter".to_owned()
            ],
            "genau ein Festschreiben, mit dem Text des Feldes"
        );
        assert_eq!(
            feld.stringValue().to_string(),
            "Brot",
            "ohne Umbau zeigt die Zelle den abgeleiteten Text"
        );
    }

    /// `zelle_abbrechen` verwirft die Aufgabenzelle (Moeglichkeit 2 von
    /// `260926-0115_*_was-tut-esc-*`), und nach dem Abbruch ist der Stand
    /// unveraendert: der Weg dorthin, `zelle_verwerfen`, fuehrt in keinen
    /// Umbau, und die Uebernahme der Notizenzelle der Geheimnisse steht allein
    /// in ihrem eigenen Zweig (Schritt 4.3); waehrend
    /// `bearbeitung_verwerfen` den Ersthelfer wechselt, sagt die Pruefung ja,
    /// ohne zu fragen, und das Ende schreibt nichts fest. **Gelesen am Rumpf**,
    /// weil der Wechsel ein Fenster braucht; ausserhalb des Wechsels gilt die
    /// Pruefung wieder, und das faehrt der zweite Teil an einem echten Feld.
    fn esc_verwirft_die_aufgabenzelle_und_laesst_den_stand(mtm: MainThreadMarker) {
        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let quelle = datei("krk-ui/src/appkit/eintragsansicht.rs");
        let verwerfen = rumpf(&quelle, "bearbeitung_verwerfen");
        let setzen = verwerfen
            .find(concat!("verwerfen.set(", "true)"))
            .expect("die Marke wird gesetzt");
        let wechsel = verwerfen
            .find(concat!("makeFirst", "Responder("))
            .expect("der Wechsel steht im Rumpf");
        let loeschen = verwerfen
            .find(concat!("verwerfen.set(", "false)"))
            .expect("die Marke wird geloescht");
        assert!(setzen < wechsel && wechsel < loeschen);
        for name in ["zelle_darf_enden", "zelle_geendet"] {
            assert!(
                rumpf(&quelle, name).contains(concat!("verwerfen.", "get()")),
                "{name} fragt die Marke nicht"
            );
        }
        let editor = datei("krk-ui/src/appkit/editor.rs");
        let abbrechen = rumpf(&editor, "zelle_abbrechen");
        assert!(
            abbrechen.contains(concat!(
                "Editorform::Aufgaben => self.zelle_",
                "verwerfen()"
            )),
            "die Aufgabenzelle verwirft (Moeglichkeit 2)"
        );
        let notizzweig = abbrechen
            // Bis zum 261111 teilte die Notiztabelle den Zweig; seitdem
            // gehoert er allein der Tabelle der Geheimnisse.
            .split_once(concat!("Editorform::Geheimnisse ", "=> {"))
            .map(|(_, rest)| rest)
            .and_then(|rest| rest.split_once("Editorform::Text =>"))
            .map(|(zweig, _)| zweig)
            .expect("zelle_abbrechen traegt den Zweig der Notizenzelle vor dem der Textflaeche");
        assert!(
            notizzweig.contains(concat!("self.zelle_", "uebernehmen()")),
            "die Notizenzelle uebernimmt (Moeglichkeit 2)"
        );
        assert_eq!(
            abbrechen.matches(concat!("zelle_", "uebernehmen(")).count(),
            1,
            "uebernommen wird allein im Zweig der Notizenzelle"
        );
        for nadel in [
            concat!("umbau_", "anwenden("),
            concat!("zelle_", "festschreiben("),
        ] {
            assert!(!abbrechen.contains(nadel), "zelle_abbrechen ruft {nadel}");
        }
        let verwerfen_im_editor = rumpf(&editor, "zelle_verwerfen");
        for nadel in [
            concat!("umbau_", "anwenden("),
            concat!("zelle_", "uebernehmen("),
            concat!("zelle_", "festschreiben("),
        ] {
            assert!(
                !verwerfen_im_editor.contains(nadel),
                "zelle_verwerfen ruft {nadel}"
            );
        }

        let eintraege = Eintragsansicht::bauen(mtm, probenrahmen());
        eintraege.zeilen_zeigen(eintragsansicht::aufgabenzeilen(AUFGABEN));
        let (feld, _) = felder_der_zeile(&eintraege, 1);
        let (wege, buch) = aufzeichnende_wege(false);
        eintraege.wege_setzen(wege);
        assert!(
            !eintraege.zelle_darf_enden(&feld, "vertippt"),
            "ausserhalb des Verwerfens fragt die Pruefung, und ihr Nein gilt"
        );
        assert_eq!(buch.borrow().len(), 1);
    }

    /// Das Ankreuzfeld ist eingeschaltet, zielt auf die Ansicht und ruft den
    /// Weg `abhaken` mit **seiner** Zeile; danach zeigt es die Ableitung und
    /// nicht den Klick.
    fn das_ankreuzfeld_ruft_abhaken_mit_seiner_zeile_und_zeigt_danach_die_ableitung(
        mtm: MainThreadMarker,
    ) {
        let eintraege = Eintragsansicht::bauen(mtm, probenrahmen());
        eintraege.zeilen_zeigen(eintragsansicht::aufgabenzeilen(AUFGABEN));
        let (_, kasten) = felder_der_zeile(&eintraege, 1);
        assert!(kasten.isEnabled(), "das Kaestchen ist bedienbar");
        assert_eq!(kasten.action(), Some(sel!(kastenGeklickt:)));
        let (wege, buch) = aufzeichnende_wege(true);
        eintraege.wege_setzen(wege);

        kasten.setState(objc2_app_kit::NSControlStateValueOff);
        // SAFETY: Die Aktion nimmt den Absender; das ist der Weg, den AppKit
        // beim Klick nimmt.
        let _: () = unsafe { msg_send![&*eintraege, kastenGeklickt: &*kasten] };
        assert_eq!(*buch.borrow(), vec!["abhaken 1".to_owned()]);
        assert_eq!(
            kasten.state(),
            objc2_app_kit::NSControlStateValueOn,
            "die zweite Aufgabe ist erledigt, und das zeigt das Kaestchen wieder"
        );
    }

    /// Der Klick ins Ankreuzfeld holt den Fokus in die Tabelle, wie ein Klick
    /// auf den Text der Zeile
    /// (`issues/260926-1737_*_die-neuen-tastenkombinationen-der-eintragstabelle-wirken-beim-nutzer-nicht-und-am-nachbau-in-jeder-lage.md`).
    ///
    /// Zerlegt wie `esc_verwirft_die_aufgabenzelle_und_laesst_den_stand`,
    /// weil der Wechsel ein Fenster braucht: **am Rumpf gelesen**, dass
    /// `kastenGeklickt:` erst abhakt und dann den Fokus holt, und dass der
    /// Wechsel ueber `makeFirstResponder:` des Fensters geht und nichts
    /// ausblendet; **an echten Ansichten gefahren** die Frage, ob der Rang
    /// schon bei der Tabelle liegt. Dort sagt sie ja fuer die Tabelle und
    /// alles unter ihr, das Kaestchen eingeschlossen, und nein fuer jede
    /// fremde Ansicht und fuer keinen Ersthelfer.
    fn der_klick_ins_ankreuzfeld_holt_den_fokus_in_die_tabelle(mtm: MainThreadMarker) {
        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let quelle = datei("krk-ui/src/appkit/eintragsansicht.rs");
        let klick = rumpf(&quelle, "kasten_geklickt");
        let abhaken = klick
            .find(concat!("(wege.", "abhaken)(stelle)"))
            .expect("der Klick hakt ab");
        let fokus = klick
            .find(concat!("self.fokus_in_die_", "tabelle()"))
            .expect("der Klick holt den Fokus");
        assert!(abhaken < fokus, "erst abhaken, dann den Fokus holen");
        let holen = rumpf(&quelle, "fokus_in_die_tabelle");
        let frage = holen
            .find(concat!("self.haelt_den_", "fokus("))
            .expect("gefragt wird, ob die Tabelle den Rang schon haelt");
        let wechsel = holen
            .find(concat!("fenster.makeFirst", "Responder(Some(tabelle))"))
            .expect("der Wechsel geht ueber das Fenster");
        assert!(frage < wechsel);
        assert!(!holen.contains(concat!("set", "Hidden(")));

        let eintraege = Eintragsansicht::bauen(mtm, probenrahmen());
        eintraege.zeilen_zeigen(eintragsansicht::aufgabenzeilen(AUFGABEN));
        let (feld, kasten) = felder_der_zeile(&eintraege, 1);
        let tabelle: &NSResponder = eintraege.tabelle();
        let (kasten, feld): (&NSResponder, &NSResponder) = (&kasten, &feld);
        assert!(eintraege.haelt_den_fokus(Some(tabelle)));
        assert!(eintraege.haelt_den_fokus(Some(kasten)));
        assert!(eintraege.haelt_den_fokus(Some(feld)));
        let fremd = NSView::initWithFrame(NSView::alloc(mtm), probenrahmen());
        let fremd: &NSResponder = &fremd;
        assert!(
            !eintraege.haelt_den_fokus(Some(fremd)),
            "eine Ansicht ausserhalb, etwa die Dateiliste, haelt ihn nicht"
        );
        assert!(!eintraege.haelt_den_fokus(None));
    }

    /// Nach dem Neuladen ist eine Zeile gewaehlt, sobald es eine gibt: die
    /// erste, wenn keine gewaehlt war, sonst die gewaehlte; eine leere Tabelle
    /// waehlt nichts, und die Auswahl einer Handlung setzt sich danach durch
    /// (`issues/260926-1737_*_…`). Die Regel selbst haelt
    /// `ohne_auswahl_ist_nach_dem_neuladen_die_erste_zeile_gewaehlt` in
    /// [`super::super::eintragsansicht`]; hier wird sie an der Tabelle gefahren.
    fn nach_dem_neuladen_ist_eine_zeile_gewaehlt(mtm: MainThreadMarker) {
        use krk_core::heimordner::eintraege::aufgaben;
        let eintraege = Eintragsansicht::bauen(mtm, probenrahmen());
        eintraege.zeilen_zeigen(eintragsansicht::aufgabenzeilen(AUFGABEN));
        assert_eq!(
            eintraege.tabelle().selectedRow(),
            0,
            "nach dem Oeffnen ist die erste Zeile gewaehlt"
        );

        eintraege.auswahl_setzen(Some(1));
        let abgehakt = aufgaben::abhaken(AUFGABEN, 0).expect("die erste Aufgabe steht");
        eintraege.zeilen_zeigen(eintragsansicht::aufgabenzeilen(&abgehakt.text));
        assert_eq!(
            eintraege.tabelle().selectedRow(),
            1,
            "eine bestehende Auswahl bleibt"
        );

        let neustand = aufgaben::abhaken(&abgehakt.text, 1).expect("die zweite Aufgabe steht");
        eintraege.zeilen_zeigen(eintragsansicht::aufgabenzeilen(&neustand.text));
        eintraege.auswahl_setzen(neustand.auswahl);
        assert_eq!(
            eintraege.tabelle().selectedRow(),
            1,
            "die Auswahl der Handlung gilt"
        );

        eintraege
            .tabelle()
            .selectRowIndexes_byExtendingSelection(&objc2_foundation::NSIndexSet::new(), false);
        eintraege.zeilen_zeigen(Zeilen::Geheimnisse(eintragsansicht::geheimniszeilen(
            GEHEIMNISSE,
        )));
        assert_eq!(
            eintraege.tabelle().selectedRow(),
            0,
            "auch nach einem Wechsel der Art"
        );

        eintraege.zeilen_zeigen(Zeilen::Aufgaben(Vec::new()));
        assert_eq!(
            eintraege.tabelle().selectedRow(),
            -1,
            "die leere Tabelle waehlt nichts"
        );
    }

    /// Ein Doppelklick unter die Zeilen, auch in die leere Tabelle, ruft den
    /// Weg `anlegen` und sonst keinen; die Kopfzeile ruft nichts
    /// (`issues/260926-1400_*_eine-zelle-der-eintragstabelle-laesst-sich-im-laufenden-buendel-nicht-bearbeiten.md`).
    ///
    /// Ohne diesen Weg hatte eine leere `tasks.txt` oder `secrets.txt` fuer
    /// die Maus nichts anzuklicken, und mit einer `keymap.toml` von vor diesen
    /// Befehlen auch keine Taste.
    fn ein_doppelklick_unter_die_zeilen_legt_an_und_die_kopfzeile_nicht(mtm: MainThreadMarker) {
        let eintraege = Eintragsansicht::bauen(mtm, probenrahmen());
        eintraege.zeilen_zeigen(Zeilen::Geheimnisse(Vec::new()));
        assert_eq!(
            eintraege.tabelle().numberOfRows(),
            0,
            "die Tabelle ist leer"
        );
        let (wege, buch) = aufzeichnende_wege(true);
        eintraege.wege_setzen(wege);

        eintraege.doppelklick_ausfuehren(eintragsansicht::doppelklick(None, -1, true));
        assert_eq!(*buch.borrow(), vec!["anlegen".to_owned()]);

        eintraege.doppelklick_ausfuehren(eintragsansicht::doppelklick(None, 1, false));
        assert_eq!(buch.borrow().len(), 1, "die Kopfzeile legt nichts an");

        // Der Weg ueber den Selektor ohne laufendes Ereignis: keine Zeile,
        // kein Ort in der Tabelle, also nichts.
        // SAFETY: Die Aktion nimmt einen optionalen Absender; das ist der
        // Weg, den die Tabelle beim Doppelklick nimmt.
        let _: () = unsafe { msg_send![&*eintraege, zeileDoppelt: Option::<&AnyObject>::None] };
        assert_eq!(buch.borrow().len(), 1, "ohne Ereignis kein Eintrag");
    }

    /// Der Weg `anlegen` des Editorbereichs ist die Handlung „Eintrag
    /// hinzufuegen" und meldet ihre Antwort; gelesen am Rumpf von `bauen`,
    /// weil sich der Editorbereich unter `libtest` nicht bauen laesst.
    #[test]
    fn der_weg_anlegen_ist_eintrag_hinzufuegen_und_meldet() {
        let quelle = include_str!("editor.rs");
        let anfang = quelle
            .find("anlegen: Box::new(move || {")
            .expect("der Weg anlegen steht in bauen");
        let rumpf = &quelle[anfang..anfang + 300];
        assert!(rumpf.contains("editor.eintrag_hinzufuegen()"), "{rumpf}");
        assert!(rumpf.contains("editor.meldung_melden(meldung)"), "{rumpf}");
    }

    /// Eine Ueberschrift der Aufgabentabelle (Zeile mit `#` vorn) laesst sich
    /// nicht abhaken: kein Umbau, und die Antwort sagt warum. Verschieben und
    /// Loeschen wirken an ihr wie an einer Aufgabe.
    #[test]
    fn eine_ueberschrift_wird_nicht_abgehakt_aber_verschoben_und_geloescht() {
        use Eintragsantwort as A;
        let stand = "## Backend\n- [ ] a\n- [ ] b\n## Frontend\n- [ ] c\n";
        let antwort = |antwort| Editormeldung::Eintrag(Eintragsart::Aufgaben, antwort);

        assert_eq!(
            handlung_rechnen(stand, Eintragsart::Aufgaben, Handlung::Abhaken, Some(3)),
            (antwort(A::UeberschriftOhneKaestchen), None)
        );
        assert!(
            A::UeberschriftOhneKaestchen
                .text(Eintragsart::Aufgaben)
                .contains("Überschrift")
        );

        let (meldung, neu) = handlung_rechnen(
            stand,
            Eintragsart::Aufgaben,
            Handlung::Verschieben(Richtung::Runter),
            Some(2),
        );
        assert_eq!(meldung, antwort(A::Verschoben));
        assert_eq!(
            neu.map(|neu| neu.text).as_deref(),
            Some("## Backend\n- [ ] a\n## Frontend\n- [ ] b\n- [ ] c\n")
        );

        let (meldung, neu) =
            handlung_rechnen(stand, Eintragsart::Aufgaben, Handlung::Loeschen, Some(3));
        assert_eq!(meldung, antwort(A::Geloescht));
        assert_eq!(
            neu.map(|neu| neu.text).as_deref(),
            Some("## Backend\n- [ ] a\n- [ ] b\n- [ ] c\n")
        );
    }

    /// Jede Handlung rechnet ueber den Kern und antwortet: mit Umbau, wo sie
    /// etwas aendert, ohne, wo sie nichts tun kann, und nie kommentarlos.
    #[test]
    fn jede_handlung_rechnet_ueber_den_kern_und_antwortet() {
        use Eintragsantwort as A;
        let umbau = |handlung, zeile| {
            let (meldung, neustand) =
                handlung_rechnen(AUFGABEN, Eintragsart::Aufgaben, handlung, zeile);
            (meldung, neustand.map(|neustand| neustand.text))
        };
        let antwort = |antwort| Editormeldung::Eintrag(Eintragsart::Aufgaben, antwort);

        let (meldung, text) = umbau(Handlung::Hinzufuegen, None);
        assert_eq!(meldung, antwort(A::Hinzugefuegt));
        assert_eq!(
            text.as_deref(),
            Some(concat!(
                "Aufgaben:\n- [ ] Brot\n  fremde Zeile\n- [x] Steuer\n",
                "- [ ] \n"
            ))
        );
        assert_eq!(
            handlung_rechnen(AUFGABEN, Eintragsart::Aufgaben, Handlung::Hinzufuegen, None)
                .1
                .and_then(|neustand| neustand.auswahl),
            Some(2),
            "die neue Aufgabe ist gewaehlt, ihre Zelle geht danach in Bearbeitung"
        );

        assert_eq!(umbau(Handlung::Abhaken, Some(0)).0, antwort(A::Abgehakt));
        assert_eq!(umbau(Handlung::Abhaken, Some(1)).0, antwort(A::WiederOffen));
        assert_eq!(
            umbau(Handlung::Abhaken, Some(1)).1.as_deref(),
            Some("Aufgaben:\n- [ ] Brot\n  fremde Zeile\n- [ ] Steuer\n")
        );
        assert_eq!(
            umbau(Handlung::Verschieben(Richtung::Hoch), Some(0)),
            (antwort(A::SchonOben), None)
        );
        assert_eq!(
            umbau(Handlung::Verschieben(Richtung::Runter), Some(1)),
            (antwort(A::SchonUnten), None)
        );
        assert_eq!(
            umbau(Handlung::Verschieben(Richtung::Runter), Some(0))
                .1
                .as_deref(),
            Some("Aufgaben:\n- [x] Steuer\n- [ ] Brot\n  fremde Zeile\n")
        );
        assert_eq!(
            umbau(Handlung::Loeschen, Some(0)),
            (
                antwort(A::Geloescht),
                Some("Aufgaben:\n  fremde Zeile\n- [x] Steuer\n".to_owned())
            )
        );
        assert_eq!(
            umbau(Handlung::Bearbeiten, Some(1)),
            (antwort(A::BearbeitungBegonnen), None),
            "Bearbeiten aendert den Stand nicht, es oeffnet die Zelle"
        );
        for handlung in [
            Handlung::Bearbeiten,
            Handlung::Verschieben(Richtung::Hoch),
            Handlung::Loeschen,
            Handlung::Abhaken,
        ] {
            for zeile in [None, Some(2)] {
                assert_eq!(
                    umbau(handlung, zeile),
                    (antwort(A::KeinEintragGewaehlt), None),
                    "{handlung:?} ohne gueltige Auswahl"
                );
            }
        }
    }

    /// Der Weg der Zelle in den Stand: ein geaenderter Text ergibt genau einen
    /// Umbau, ein unveraenderter keinen, einer mit Umbruch eine Abweisung ohne
    /// Umbau; und die Abweisung traegt den Satz des Kerns in die Statuszeile.
    #[test]
    fn eine_zelle_ergibt_einen_umbau_keinen_oder_eine_abweisung() {
        use super::super::anwendung::quelltextproben::{datei, rumpf};
        use krk_core::heimordner::eintraege::Abweisung as Eintragsabweisung;
        assert!(matches!(
            aufgaben::text_aendern(AUFGABEN, 0, "Brot und Butter"),
            Ok(Some(_))
        ));
        assert_eq!(aufgaben::text_aendern(AUFGABEN, 0, "Brot"), Ok(None));
        assert_eq!(
            aufgaben::text_aendern(AUFGABEN, 0, "Brot\nButter"),
            Err(Eintragsabweisung::UmbruchImAufgabentext)
        );
        assert_eq!(
            Editormeldung::EintragAbgewiesen(Eintragsabweisung::UmbruchImAufgabentext).text(),
            Eintragsabweisung::UmbruchImAufgabentext.meldung()
        );

        let quelle = datei("krk-ui/src/appkit/editor.rs");
        let festschreiben = rumpf(&quelle, "zelle_festschreiben");
        assert_eq!(
            festschreiben
                .matches(concat!("self.umbau_", "anwenden("))
                .count(),
            1,
            "genau ein Umbau, und nur fuer einen geaenderten Text"
        );
        let geaendert = festschreiben
            .find("Ok(Some(neustand)) =>")
            .expect("der Zweig des geaenderten Textes steht im Rumpf");
        let ohne = festschreiben
            .find("Ok(None) =>")
            .expect("der Zweig des unveraenderten Textes steht im Rumpf");
        let umbau = festschreiben
            .find(concat!("self.umbau_", "anwenden("))
            .expect("der Umbau steht im Rumpf");
        assert!(
            geaendert < umbau && umbau < ohne,
            "der Umbau steht im Zweig des geaenderten Textes"
        );
        let pruefen = rumpf(&quelle, "zelle_pruefen");
        assert!(pruefen.contains(concat!("zellen", "abweisung.set(Some(")));
        assert!(!pruefen.contains(concat!("umbau_", "anwenden(")));
    }

    /// **Die eine Uebernahmestelle und ihre Rufer.** `zelle_uebernehmen` wird
    /// von genau den Rufern der Liste darunter gerufen — seit Schritt 4.3 auch
    /// von `zelle_abbrechen`, das eine Notizenzelle mit `esc` uebernimmt, seit
    /// Schritt 5.5 von `pin_aendern` vor dem PIN-Blatt —, von jedem vor allem anderen, was den
    /// Stand liest oder die Flaeche wechselt; und die Uebernahme selbst geht
    /// ueber `bearbeitung_beenden`, also ueber die zwei Delegiertenwege, und
    /// nicht an ihnen vorbei.
    #[test]
    fn die_zellenuebernahme_hat_genau_diese_rufer() {
        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let editor = datei("krk-ui/src/appkit/editor.rs");
        let anwendung = datei("krk-ui/src/appkit/anwendung.rs");
        let nadel = concat!(".zelle_", "uebernehmen()");
        let rufer = [
            (&editor, "sichern"),
            (&editor, "ueberschreiben"),
            (&editor, "datei_oeffnen"),
            (&editor, "ansicht_umschalten"),
            (&editor, "handlung_ausfuehren"),
            (&editor, "zelle_abbrechen"),
            (&editor, "pin_aendern"),
            (&editor, "quicknote_zeigen"),
            (&editor, "verbindungsname"),
            (&editor, "tabellenhandlung_ausfuehren"),
            (&editor, "trennzeichen_wechseln"),
            (&anwendung, "editor_stand_befragen"),
        ];
        for (quelle, name) in rufer {
            let rumpf = rumpf(quelle, name);
            let stelle = rumpf
                .find(nadel)
                .unwrap_or_else(|| panic!("{name} uebernimmt die Zelle nicht"));
            for spaeter in [
                ".modell",
                concat!("flaeche_", "waehlen("),
                concat!("hat_ungesicherten_", "stand("),
                concat!("umbau_", "anwenden("),
            ] {
                if let Some(dort) = rumpf.find(spaeter) {
                    assert!(stelle < dort, "{name} liest {spaeter} vor der Uebernahme");
                }
            }
        }
        let codezeilen = |quelle: &str| -> usize {
            let (code, _) = quelle
                .split_once(concat!("#[cfg(test)]\nmod ", "tests {"))
                .unwrap_or((quelle, ""));
            code.lines()
                .filter(|zeile| !zeile.trim_start().starts_with("//"))
                .filter(|zeile| zeile.contains(nadel))
                .count()
        };
        assert_eq!(
            codezeilen(&editor) + codezeilen(&anwendung),
            rufer.len(),
            "ein Rufer ausser denen der Liste"
        );
        assert!(
            rumpf(&editor, "zelle_uebernehmen")
                .contains(concat!("eintraege.bearbeitung_", "beenden("))
        );
    }

    /// `cmd+d` antwortet allein vor der Tabelle von `secrets.txt` mit einem
    /// Namen oder Grund (261017): `verbindungsname` fragt zuerst die Form
    /// und sonst nichts, dann in dieser Reihenfolge, ob es die Datei des
    /// Notizordners ist, die laufende Zelle, den
    /// gesicherten Stand, die gewaehlte Stelle und die Regel im Kern.
    ///
    /// **Am Rumpf gelesen**, weil sich ein ganzer Editorbereich in keiner
    /// Probe bauen laesst. Dass die Rohansicht von `secrets.txt` die Form
    /// `Text` hat und die Frage dort `None` antwortet, die Sperre der
    /// Textmarken also greift, haelt
    /// `rohansicht_und_tabelle_nennen_dieselbe_eintragsart` an
    /// [`editorform`]; die Sperre selbst die Proben von
    /// `Editormodell::textmarke_verweigert`.
    #[test]
    fn verbindungsname_antwortet_allein_vor_der_tabelle_der_geheimnisse() {
        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let koerper = rumpf(&datei("krk-ui/src/appkit/editor.rs"), "verbindungsname");
        let erste = koerper
            .lines()
            .nth(1)
            .expect("der Rumpf hat eine erste Zeile")
            .trim();
        assert_eq!(
            erste,
            concat!("if self.form() != Editorform::", "Geheimnisse {"),
            "verbindungsname fragt zuerst etwas anderes als die Form"
        );
        let stellen: Vec<usize> = [
            concat!("if !self.haelt_", "notizgeheimnisse() {"),
            concat!("Text::VerbindungsmarkeNur", "Notizordner"),
            concat!(".zelle_", "uebernehmen()"),
            concat!(".schreibgang_", "gesperrt()"),
            concat!(".gewaehlte_", "stelle()"),
            concat!("geheimnisse::verbindungs", "name("),
        ]
        .iter()
        .map(|nadel| {
            koerper
                .find(nadel)
                .unwrap_or_else(|| panic!("verbindungsname fragt {nadel} nicht"))
        })
        .collect();
        assert!(
            stellen.windows(2).all(|paar| paar[0] < paar[1]),
            "die Reihenfolge der Fragen stimmt nicht: {stellen:?}"
        );
        assert_eq!(
            editorform(Ansicht::Roh, Dateityp::Eintraege(Sonderdatei::Geheimnisse)),
            Editorform::Text
        );
        assert_eq!(
            editorform(
                Ansicht::Format,
                Dateityp::Eintraege(Sonderdatei::Geheimnisse)
            ),
            Editorform::Geheimnisse
        );
    }

    /// Die Pruefung auf eine Aenderung von aussen uebergeht allein die Antwort
    /// „Trotzdem überschreiben“, und „Neu laden“ verwirft allein auf diese
    /// Antwort (Nutzerentscheid vom 261004).
    ///
    /// `.ueberschreiben()` steht in den Codezeilen von `krk-ui` genau zweimal:
    /// in [`Editorbereich::ueberschreiben`], das das Modell ruft, und in
    /// `fremdaenderung_beantworten` beim Anwendungsdelegierten, unter der
    /// Antwort `Ueberschreiben`. Fuer `.neu_laden()` gilt dasselbe mit der
    /// Antwort `NeuLaden`. Ein dritter Rufer, etwa ein `cmd+s`, das still
    /// ueberschreibt, macht die Probe rot.
    /// Der Name einer Nadel `.name()` ohne Punkt und Klammern.
    fn name_der_nadel(nadel: &str) -> &str {
        nadel.trim_start_matches('.').trim_end_matches("()")
    }

    #[test]
    fn das_ueberschreiben_hat_genau_einen_rufer() {
        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let editor = datei("krk-ui/src/appkit/editor.rs");
        let anwendung = datei("krk-ui/src/appkit/anwendung.rs");
        for (nadel, antwort) in [
            (
                concat!(".ueber", "schreiben()"),
                concat!("Antwort::", "Ueberschreiben"),
            ),
            (
                concat!(".neu_", "laden()"),
                concat!("Antwort::", "NeuLaden"),
            ),
        ] {
            let rufer: Vec<String> = crate::quellbaum::quelldateien()
                .into_iter()
                .filter(|(name, _)| name.starts_with("krk-ui/"))
                .flat_map(|(name, inhalt)| {
                    let (code, _) = inhalt
                        .split_once(concat!("#[cfg(test)]\nmod ", "tests {"))
                        .map_or((inhalt.as_str(), ""), |(code, rest)| (code, rest));
                    code.lines()
                        .filter(|zeile| !zeile.trim_start().starts_with("//"))
                        .filter(|zeile| zeile.contains(nadel))
                        .map(|zeile| format!("{name}: {}", zeile.trim()))
                        .collect::<Vec<_>>()
                })
                .collect();
            // `.neu_laden()` hat seit dem 261016 einen dritten Rufer:
            // `anhaengen_einziehen` laedt `secrets.txt` nach „Verbinden…“
            // neu, und zwar allein ohne ungesicherten Stand, verwirft also
            // nichts (Entscheidung 15 des Plans der sechs Felder).
            let erwartet = if name_der_nadel(nadel) == "neu_laden" {
                3
            } else {
                2
            };
            assert_eq!(rufer.len(), erwartet, "{nadel}: {rufer:#?}");
            if erwartet == 3 {
                let anhaengen = rumpf(&anwendung, "anhaengen_einziehen");
                let frage = anhaengen
                    .find(concat!("!editor.hat_ungesicherten_", "stand()"))
                    .expect("das Neuladen fragt nach dem ungesicherten Stand");
                let ruf = anhaengen
                    .find(nadel)
                    .expect("anhaengen_einziehen laedt neu");
                assert!(frage < ruf);
            }
            let name = nadel.trim_start_matches('.').trim_end_matches("()");
            assert!(
                rumpf(&editor, name).contains(&format!("modell.borrow_mut(){nadel}")),
                "{name} im Editorbereich reicht an das Modell durch"
            );
            let beantworten = rumpf(&anwendung, "fremdaenderung_beantworten");
            let zweig = beantworten
                .find(antwort)
                .unwrap_or_else(|| panic!("{antwort} hat keinen Zweig"));
            let ruf = beantworten
                .find(nadel)
                .unwrap_or_else(|| panic!("{nadel} steht nicht in fremdaenderung_beantworten"));
            assert!(zweig < ruf, "{nadel} steht vor dem Zweig {antwort}");
            if let Some(naechster) = beantworten[zweig + antwort.len()..].find("Antwort::") {
                assert!(
                    ruf < zweig + antwort.len() + naechster,
                    "{nadel} steht unter einem anderen Zweig als {antwort}"
                );
            }
        }
    }

    // ------------------------------------------------------------------
    // Solange eine Zelle laeuft, aendert nichts von aussen den Stand
    // (`issues/260926-0813_*_cmd-z-bei-offener-zelle-…` im Arbeitspaket
    // `260925-2356-f2-oeffnet-krkhome-statt-notizfenster`)
    // ------------------------------------------------------------------
    //
    // Was AppKit dabei tut — welches `undo:` ankommt, was `reloadData` mit
    // einer offenen Zelle macht —, ist gemessen und steht in
    // `messungen/260926-0828-zellen-rueckgaengig.txt`. Die Proben hier halten,
    // was sich ohne Fenster halten laesst: welches Feld den eigenen Feldeditor
    // bekommt, dass er `undo:` und `redo:` an seinem Verwalter beantwortet und
    // den Umbau des Fensters nicht erreicht, und die Wege vor dem Neuladen.

    /// Den eigenen Feldeditor bekommen genau die Felder unter der
    /// Eintragstabelle: nicht ein fremdes Textfeld, nicht die Tabelle selbst,
    /// nicht die Textflaeche des Editors. Er ist ein Feldeditor, fuer jede Zelle
    /// derselbe, und hat einen eigenen Verwalter.
    fn den_eigenen_feldeditor_bekommen_allein_die_felder_der_eintragstabelle(
        mtm: MainThreadMarker,
    ) {
        let eintraege = Eintragsansicht::bauen(mtm, probenrahmen());
        eintraege.zeilen_zeigen(eintragsansicht::aufgabenzeilen(AUFGABEN));
        let (erstes, _) = felder_der_zeile(&eintraege, 0);
        let (zweites, _) = felder_der_zeile(&eintraege, 1);

        let editor = eintraege
            .feldeditor_fuer(&erstes)
            .expect("ein Feld der Tabelle bekommt den eigenen");
        assert!(editor.isFieldEditor(), "AppKit erkennt ihn als Feldeditor");
        assert!(editor.allowsUndo(), "sonst naehme er nichts zurueck");
        assert!(
            eintraege
                .feldeditor_fuer(&zweites)
                .is_some_and(|zweiter| std::ptr::eq(&*zweiter, &*editor)),
            "einer fuer alle Zellen"
        );

        let fremd = NSTextField::textFieldWithString(ns_string!("Blatt"), mtm);
        assert!(eintraege.feldeditor_fuer(&fremd).is_none());
        assert!(
            eintraege.feldeditor_fuer(eintraege.tabelle()).is_none(),
            "die Tabelle ist kein Feld, obwohl isDescendantOf: fuer sie ja sagt"
        );
        let (_rolle, textflaeche) = textflaeche_bauen(mtm, probenrahmen());
        assert!(eintraege.feldeditor_fuer(&textflaeche).is_none());

        let eigener = editor
            .undoManager()
            .expect("er bringt seinen Verwalter mit");
        let (rolle, textflaeche) = textflaeche_bauen(mtm, probenrahmen());
        let sicht = Editorsicht::neu(mtm, probenrahmen());
        sicht.addSubview(&rolle);
        let fensterverwalter = NSUndoManager::new(mtm);
        let halter = Verwalterhalter::alloc(mtm).set_ivars(fensterverwalter.clone());
        // SAFETY: `init` von NSObject, die NSResponder erbt, hat die hier
        // angenommene Signatur.
        let halter: Retained<Verwalterhalter> = unsafe { msg_send![super(halter), init] };
        // SAFETY: wie in `textflaeche_und_tabelle_finden_denselben_verwalter`.
        unsafe { sicht.setNextResponder(Some(&halter)) };
        assert!(
            textflaeche
                .undoManager()
                .is_some_and(|v| v.isEqual(Some(&fensterverwalter))),
            "die Voraussetzung: die Textflaeche findet den Verwalter der Kette"
        );
        assert!(
            !eigener.isEqual(Some(&fensterverwalter)),
            "der Feldeditor der Zellen fuehrt einen anderen Stapel als der Umbau"
        );
    }

    /// `undo:` und `redo:` am Zelleneditor gehen an seinen Verwalter und an
    /// keinen anderen; ist dort nichts zurueckzunehmen, tut `undo:` nichts,
    /// und der Umbau des Fensters steht weiter. Das ist die Nutzerpruefung 1
    /// der Zweitlesung ohne Fenster: "B doppelklicken, ohne Tippen `cmd+z`".
    /// Dass die Klasse `undo:` selbst beantwortet, ist die Bedingung dafuer,
    /// dass die Nachricht nicht bis `NSWindow` weiterlaeuft.
    fn cmd_z_in_der_zelle_endet_am_anfang_der_zelle_und_laesst_den_umbau(mtm: MainThreadMarker) {
        let eintraege = Eintragsansicht::bauen(mtm, probenrahmen());
        eintraege.zeilen_zeigen(eintragsansicht::aufgabenzeilen(AUFGABEN));
        let (feld, _) = felder_der_zeile(&eintraege, 0);
        let editor = eintraege
            .feldeditor_fuer(&feld)
            .expect("ein Feld der Tabelle bekommt den eigenen");
        for aktion in [sel!(undo:), sel!(redo:)] {
            assert!(
                editor.class().responds_to(aktion),
                "der Zelleneditor beantwortet {aktion} selbst"
            );
        }
        let eigener = editor
            .undoManager()
            .expect("er bringt seinen Verwalter mit");
        let rueckgaengig = || {
            // SAFETY: `undo:` ist eine Aktion mit einem optionalen Absender
            // und ohne Rueckgabe.
            let _: () = unsafe { msg_send![&*editor, undo: Option::<&AnyObject>::None] };
        };
        let wiederholen = || {
            // SAFETY: wie `undo:`.
            let _: () = unsafe { msg_send![&*editor, redo: Option::<&AnyObject>::None] };
        };

        // Der Umbau steht im Verwalter des Fensters.
        let fensterverwalter = NSUndoManager::new(mtm);
        let ziel = NSObject::new();
        let umbau = Rc::new(Cell::new(2u8));
        wert_anmelden(&fensterverwalter, &ziel, Rc::clone(&umbau), 1);

        rueckgaengig();
        assert_eq!(
            umbau.get(),
            2,
            "am Anfang der Zelle bleibt der Umbau stehen"
        );
        assert!(fensterverwalter.canUndo(), "und zuruecknehmbar");

        // Getipptes in der Zelle: eine Handlung am eigenen Verwalter.
        let getippt = Rc::new(Cell::new(2u8));
        wert_anmelden(&eigener, &ziel, Rc::clone(&getippt), 1);
        rueckgaengig();
        assert_eq!(getippt.get(), 1, "das Getippte ist zurueckgenommen");
        rueckgaengig();
        assert_eq!(
            (getippt.get(), umbau.get()),
            (1, 2),
            "ein zweites cmd+z tut nichts, auch am Umbau nicht"
        );
        wiederholen();
        assert_eq!(getippt.get(), 2, "shift+cmd+z bringt es zurueck");
        assert!(fensterverwalter.canUndo());
    }

    /// Jede Zelle beginnt mit leerem Stapel: `becomeFirstResponder` fragt
    /// zuerst die Oberklasse und leert den eigenen Verwalter nur, wenn sie den
    /// Rang annimmt. **Am Rumpf gelesen**, weil der Rang ein Fenster braucht.
    #[test]
    fn jede_zelle_beginnt_mit_leerem_stapel() {
        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let quelle = datei("krk-ui/src/appkit/eintragsansicht.rs");
        let beginn = rumpf(&quelle, "wird_ersthelfer");
        let oberklasse = beginn
            .find(concat!("super(self), become", "FirstResponder]"))
            .expect("die Oberklasse wird gefragt");
        let leeren = beginn
            .find(concat!("removeAll", "Actions()"))
            .expect("der Verwalter wird geleert");
        assert!(oberklasse < leeren);
        assert!(beginn.contains("if angenommen"));
    }

    /// **Die Gegenrichtung zu `die_zellenuebernahme_hat_genau_diese_rufer`:**
    /// `umkehren` und das Eintreffen einer geladenen Datei lassen keine offene
    /// Zelle stehen. Beide gehen ueber `stand_erneuern` und
    /// `tabelle_nachziehen` nach `zeilen_zeigen`, und dort wird eine Zelle
    /// unter einem fremden Stand verworfen, bevor irgendetwas anderes
    /// geschieht — vor dem Vergleich und damit vor `reloadData`, das sie mit
    /// Zeile -1 beendete. Ausgenommen ist allein das eigene Ende der Zelle.
    ///
    /// Die Kette ist am Rumpf gelesen, weil das Verwerfen ein Fenster braucht;
    /// die Frage, ob verworfen wird, ist an einer echten Zelle gefahren, auch
    /// im eigenen Ende.
    fn umkehren_und_eine_eingetroffene_datei_lassen_keine_offene_zelle_stehen(
        mtm: MainThreadMarker,
    ) {
        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let editor = datei("krk-ui/src/appkit/editor.rs");
        for name in ["umkehren", "ladeausgang_einziehen"] {
            assert!(
                rumpf(&editor, name).contains(concat!("self.stand_", "erneuern(")),
                "{name} geht nicht ueber stand_erneuern"
            );
        }
        assert!(
            rumpf(&editor, "stand_erneuern").contains(concat!("self.tabelle_", "nachziehen()"))
        );
        assert!(rumpf(&editor, "tabelle_nachziehen").contains(concat!(".zeilen_", "zeigen(")));

        let ansicht = datei("krk-ui/src/appkit/eintragsansicht.rs");
        let zeigen = rumpf(&ansicht, "zeilen_zeigen");
        let verwerfen = zeigen
            .find(concat!("self.fremde_zelle_", "verwerfen()"))
            .expect("zeilen_zeigen verwirft eine fremde Zelle");
        let vergleich = zeigen
            .find(concat!("== ", "zeilen"))
            .expect("der Vergleich steht im Rumpf");
        let neuladen = zeigen
            .find(concat!("reload", "Data()"))
            .expect("das Neuladen steht im Rumpf");
        assert!(verwerfen < vergleich && vergleich < neuladen);
        let (code, _) = ansicht
            .split_once(concat!("#[cfg(test)]\nmod ", "tests {"))
            .unwrap_or((&ansicht, ""));
        assert_eq!(
            code.lines()
                .filter(|zeile| !zeile.trim_start().starts_with("//"))
                .filter(|zeile| zeile.contains(concat!("reload", "Data(")))
                .count(),
            1,
            "die Tabelle laedt an genau einer Stelle neu, und das ist zeilen_zeigen"
        );
        assert!(
            rumpf(&ansicht, "fremde_zelle_verwerfen")
                .contains(concat!("self.bearbeitung_", "verwerfen("))
        );
        let ende = rumpf(&ansicht, "zelle_geendet");
        let an = ende
            .find(concat!("endet.set(", "true)"))
            .expect("die Marke wird gesetzt");
        let fest = ende
            .find(concat!("(wege.fest", "schreiben)("))
            .expect("es schreibt fest");
        let ab = ende
            .find(concat!("endet.set(", "false)"))
            .expect("die Marke wird geloescht");
        assert!(an < fest && fest < ab);

        let eintraege = Eintragsansicht::bauen(mtm, probenrahmen());
        eintraege.zeilen_zeigen(eintragsansicht::aufgabenzeilen(AUFGABEN));
        let (feld, _) = felder_der_zeile(&eintraege, 0);
        let feldeditor = feldeditor_fuer(mtm, &feld);
        assert!(
            eintraege.zelle_unter_fremdem_stand(&feldeditor),
            "eine offene Zelle vor einem Neuladen wird verworfen"
        );
        let (_rolle, textflaeche) = textflaeche_bauen(mtm, probenrahmen());
        assert!(!eintraege.zelle_unter_fremdem_stand(&textflaeche));
        assert!(!eintraege.zelle_unter_fremdem_stand(eintraege.tabelle()));

        // Im eigenen Ende fragt das Festschreiben ueber den Umbau dieselbe
        // Frage, und dort ist die Antwort nein.
        let im_ende = Rc::new(Cell::new(None));
        let schwach = Weak::from_retained(&eintraege);
        let editor_schwach = Weak::from_retained(&feldeditor);
        let antwort = Rc::clone(&im_ende);
        eintraege.wege_setzen(Zellenwege {
            pruefen: Box::new(|_, _| true),
            festschreiben: Box::new(move |_, _| {
                if let (Some(ansicht), Some(editor)) = (schwach.load(), editor_schwach.load()) {
                    antwort.set(Some(ansicht.zelle_unter_fremdem_stand(&editor)));
                }
            }),
            abhaken: Box::new(|_| {}),
            anlegen: Box::new(|| {}),
            einfuegen: Box::new(|_| {}),
        });
        feld.setStringValue(ns_string!("Brot und Butter"));
        eintraege.zelle_geendet(&feld);
        assert_eq!(
            im_ende.get(),
            Some(false),
            "das eigene Festschreiben verwirft seine Zelle nicht"
        );
        assert!(
            eintraege.zelle_unter_fremdem_stand(&feldeditor),
            "nach dem Ende gilt die Frage wieder"
        );
    }

    // ------------------------------------------------------------------
    // Die mehrzeilige Zelle und die Regeln der Zellen (Schritt 4.3 der
    // krkhome-Arbeit, C5)
    // ------------------------------------------------------------------
    //
    // Gebaut fuer die Notiztabelle, die am 261111 gefallen ist (Schritt 4 des
    // Plans `261111-0852-plan-menue-navigation-und-notizordner-mit-minutes.md`);
    // mit ihr sind die Proben gefallen, die ihre zwei Spalten, ihre Zellen und
    // ihre Handlungen fuhren. Was hier steht, haelt die Bauart, die die
    // Geheimnistabelle von ihr hat.
    //
    // Dieselbe Zerlegung wie in 3.2a und 3.2b, aus demselben gemessenen Grund:
    // was ein Fenster braucht — `makeFirstResponder:`, der Feldeditor im Feld,
    // das Wachsen der Zeile beim Tippen —, ist Nutzerarbeit am laufenden
    // Buendel. Gefahren werden die reinen Regeln, die Tabelle ohne Fenster und
    // die Ruempfe.

    /// Ein Klartext von `secrets.txt` im frueheren Format, ohne Feldzeilen:
    /// Vorspann, ein Eintrag mit zwei Absaetzen und Trenner, einer ohne Text.
    const FRUEHERES_FORMAT: &str = "Vorspann\n## Einkauf\nBrot\n\nMilch\n\n## Reise\n";

    /// Die Zellen der Geheimnistabelle, **am Rumpf gelesen**: eine Zelle mit Auto
    /// Layout laesst sich auf dem Faden von `libtest` nicht bauen (gemessen am
    /// 260926: `viewAtColumn:row:makeIfNecessary:` wirft dort „Modifications to
    /// the layout engine must not be performed from a background thread",
    /// Rust faengt es nicht). Gehalten wird, was die Messung verlangt: das Feld
    /// ist ein [`eintragsansicht::Notizfeld`], traegt den vertikalen
    /// Stauchwiderstand `NSLayoutPriorityRequired`, haengt ueber Auto Layout an
    /// seiner Zelle, und jeder Anschlag macht seine Eigenhoehe ungueltig, die
    /// waehrend der Bearbeitung die des Feldeditors ist. `noteHeightOf…` steht
    /// nirgends, weil es nach der Messung nichts beitraegt.
    #[test]
    fn die_notizzelle_waechst_nach_dem_gemessenen_verfahren() {
        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let quelle = datei("krk-ui/src/appkit/eintragsansicht.rs");
        let zelle = rumpf(&quelle, "notizzelle");
        for nadel in [
            "Notizfeld::neu(",
            "setContentCompressionResistancePriority_forOrientation(",
            "NSLayoutPriorityRequired",
            "NSLayoutConstraintOrientation::Vertical",
            "setTranslatesAutoresizingMaskIntoConstraints(false)",
            "setPreferredMaxLayoutWidth(",
            "setDelegate(",
            "setTextField(",
            ".setActive(true)",
        ] {
            assert!(zelle.contains(nadel), "notizzelle ruft {nadel} nicht");
        }
        assert!(
            rumpf(&quelle, "eigengroesse").contains("self.feldeditorhoehe()"),
            "die Eigengroesse fragt waehrend der Bearbeitung den Feldeditor"
        );
        let hoehe = rumpf(&quelle, "feldeditorhoehe");
        for nadel in [
            "currentEditor()",
            "ensureLayoutForTextContainer(",
            "usedRectForTextContainer(",
            "textContainerInset()",
        ] {
            assert!(hoehe.contains(nadel), "feldeditorhoehe ruft {nadel} nicht");
        }
        assert!(
            rumpf(&quelle, "text_geaendert").contains("invalidateIntrinsicContentSize()"),
            "jeder Anschlag misst neu"
        );
        assert!(
            rumpf(&quelle, "zelle_geendet").contains("invalidateIntrinsicContentSize()"),
            "das Ende misst neu"
        );
        assert!(
            !quelle.contains(concat!("noteHeightOfRows", "WithIndexesChanged(")),
            "nach der Messung nicht noetig"
        );
    }

    /// `tab` in der Geheimnistabelle uebernimmt ueber den Weg jedes Endes und
    /// beginnt die naechste Zelle erst danach, und nur, wenn AppKit den
    /// Wechsel angenommen hat; `return` in der Notizenspalte schreibt den Umbruch
    /// am Feldeditor vorbei an AppKits Ende. Am Rumpf gelesen, weil beides ein
    /// Fenster braucht.
    #[test]
    fn tab_uebernimmt_und_beginnt_danach_die_naechste_zelle() {
        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let quelle = datei("krk-ui/src/appkit/eintragsansicht.rs");
        let ausfuehren = rumpf(&quelle, "zellenbefehl_ausfuehren");
        let beenden = ausfuehren
            .find(concat!("self.bearbeitung_", "beenden("))
            .expect("tab uebernimmt");
        let beginnen = ausfuehren
            .find(concat!("self.zelle_", "beginnen("))
            .expect("und beginnt die naechste Zelle");
        assert!(beenden < beginnen);
        assert!(ausfuehren.contains(concat!("&& self.bearbeitung_", "beenden(")));
        assert!(ausfuehren.contains("insertNewlineIgnoringFieldEditor"));
    }

    /// C5, C6: in der Notizenspalte der Geheimnistabelle schreibt `return`
    /// einen Zeilenumbruch und beendet die Zelle nicht; in ihren einzeiligen
    /// Spalten und in der Aufgabenzelle beendet es sie. `tab` wechselt in der
    /// Geheimnistabelle die Zelle, in der Aufgabentabelle nicht.
    #[test]
    fn return_schreibt_in_der_notizenzelle_einen_umbruch_und_beendet_die_aufgabenzelle() {
        use eintragsansicht::{THEMENSPALTE, Zellenbefehl, zellenbefehl};
        let zeilenende = sel!(insertNewline:);
        let notizen = eintragsansicht::spalte_des_feldes(Feld::Notizen);
        assert_eq!(
            zellenbefehl(Eintragsart::Geheimnisse, notizen, zeilenende),
            Zellenbefehl::Umbruch
        );
        assert_eq!(
            zellenbefehl(Eintragsart::Geheimnisse, THEMENSPALTE, zeilenende),
            Zellenbefehl::Appkit,
            "ein Name traegt keinen Umbruch"
        );
        assert_eq!(
            zellenbefehl(Eintragsart::Aufgaben, THEMENSPALTE, zeilenende),
            Zellenbefehl::Appkit,
            "die Aufgabenzelle endet mit return"
        );
        for spalte in [THEMENSPALTE, notizen] {
            assert_eq!(
                zellenbefehl(Eintragsart::Geheimnisse, spalte, sel!(insertTab:)),
                Zellenbefehl::Weiter(true)
            );
            assert_eq!(
                zellenbefehl(Eintragsart::Geheimnisse, spalte, sel!(insertBacktab:)),
                Zellenbefehl::Weiter(false)
            );
            assert_eq!(
                zellenbefehl(Eintragsart::Geheimnisse, spalte, sel!(cancelOperation:)),
                Zellenbefehl::Appkit
            );
        }
        assert_eq!(
            zellenbefehl(Eintragsart::Aufgaben, THEMENSPALTE, sel!(insertTab:)),
            Zellenbefehl::Appkit
        );
    }

    /// C5: `esc` in einer geaenderten Notizenzelle der Geheimnistabelle
    /// uebernimmt und meldet `cmd+z`;
    /// in einer unveraenderten endet die Zelle ohne Umbau und ohne Meldung.
    /// **Am Rumpf gelesen**, weil die Uebernahme ein Fenster braucht: die
    /// Meldung haengt an der Marke, die allein das Festschreiben eines Umbaus
    /// setzt und die `zelle_uebernehmen` vorher loescht; dass eine
    /// unveraenderte Zelle keinen Umbau ergibt, faehrt
    /// `jede_spalte_der_geheimnistabelle_aendert_genau_ihr_feld`.
    #[test]
    fn esc_uebernimmt_eine_geaenderte_notizenzelle_und_meldet_cmd_z() {
        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let quelle = datei("krk-ui/src/appkit/editor.rs");
        let uebernehmen = rumpf(&quelle, "zelle_uebernehmen");
        let loeschen = uebernehmen
            .find(concat!("zelle_umgebaut.set(", "false)"))
            .expect("die Marke wird vor dem Wechsel geloescht");
        let wechsel = uebernehmen
            .find(concat!("bearbeitung_", "beenden("))
            .expect("der Wechsel steht im Rumpf");
        assert!(loeschen < wechsel);
        let festschreiben = rumpf(&quelle, "zelle_festschreiben");
        let setzen = festschreiben
            .find(concat!("zelle_umgebaut.set(", "true)"))
            .expect("das Festschreiben setzt die Marke");
        let umbau = festschreiben
            .find(concat!("self.umbau_", "anwenden("))
            .expect("und baut um");
        assert!(setzen < umbau);
        assert_eq!(
            festschreiben
                .matches(concat!("zelle_umgebaut.", "set("))
                .count(),
            1,
            "allein ein Umbau setzt sie"
        );
        let abbrechen = rumpf(&quelle, "zelle_abbrechen");
        assert!(abbrechen.contains(concat!("zelle_umgebaut.", "get()")));
        assert!(abbrechen.contains(concat!("Eintragsantwort::MitEsc", "Uebernommen")));
        let satz =
            Editormeldung::Eintrag(Eintragsart::Geheimnisse, Eintragsantwort::MitEscUebernommen)
                .text();
        assert!(
            satz.contains("übernommen") && satz.contains("cmd+z"),
            "{satz}"
        );
    }
    // ------------------------------------------------------------------
    // Die Geheimnistabelle, und was fuer jede Eintragstabelle gilt
    // ------------------------------------------------------------------
    //
    // Bis zum 261111 stand hier die Termintabelle mit ihren Proben an einer
    // umgeordneten Tabelle; sie ist gefallen (Schritt 3 des Plans
    // `261111-0852-plan-menue-navigation-und-notizordner-mit-minutes.md`), und
    // mit ihr die Proben, die die Naht aus Stelle und Zeile an einer Folge
    // hielten, die nicht die der Datei ist.

    /// Ein Klartext von `secrets.txt` mit einem Eintrag in der Grundform und
    /// einem des frueheren Formats (Entscheidungen 1 und 2 des Plans der
    /// sechs Felder).
    const GEHEIMNISSE: &str = "## NAS\nprotocol: smb\naddress: nas.local/daten\naccount: kai\npassword: geheim\nNur im Buero.\n\n## Alt\nerste Zeile\nzweite Zeile\n";

    /// Schritt 4 des Plans der sechs Felder: die Geheimnistabelle zeigt
    /// sechs Spalten in der Folge der Felder, ein Eintrag des frueheren
    /// Formats erscheint mit leeren Feldern und vollstaendigen Notizen, und
    /// Stelle und Zeile sind dieselbe Zahl, durch die Naht gerechnet.
    #[test]
    fn die_geheimnistabelle_zeigt_sechs_spalten_und_alte_eintraege_mit_leeren_feldern() {
        let zeilen = eintragsansicht::geheimniszeilen(GEHEIMNISSE);
        assert_eq!(zeilen.len(), 2);
        let neu = &zeilen[0];
        for (feld, wert) in [
            (Feld::Name, "NAS"),
            (Feld::Protokoll, "smb"),
            (Feld::Adresse, "nas.local/daten"),
            (Feld::Konto, "kai"),
            (Feld::Passwort, "geheim"),
            (Feld::Notizen, "Nur im Buero."),
        ] {
            assert_eq!(neu.feld(feld), wert, "{feld:?}");
            assert_eq!(
                neu.wert(eintragsansicht::spalte_des_feldes(feld)),
                wert,
                "{feld:?}: die Spalte zeigt das Feld"
            );
        }
        let alt = &zeilen[1];
        assert_eq!(alt.feld(Feld::Name), "Alt");
        for feld in [Feld::Protokoll, Feld::Adresse, Feld::Konto, Feld::Passwort] {
            assert_eq!(alt.feld(feld), "", "{feld:?} ist leer");
        }
        assert_eq!(alt.feld(Feld::Notizen), "erste Zeile\nzweite Zeile");
        assert!(
            !format!("{zeilen:?}").contains("geheim"),
            "Debug zeigt das Passwort nicht"
        );

        let zeilen = Zeilen::from(zeilen);
        assert_eq!(zeilen.art(), Eintragsart::Geheimnisse);
        assert_eq!(eintragsansicht::spaltenzahl(Eintragsart::Geheimnisse), 6);
        assert_eq!(
            eintragsansicht::mehrzeilige_spalte(Eintragsart::Geheimnisse),
            Some(eintragsansicht::spalte_des_feldes(Feld::Notizen))
        );
        for stelle in 0..2 {
            assert_eq!(zeilen.zeile_der_stelle(stelle), Some(stelle));
            assert_eq!(zeilen.stelle_der_zeile(stelle), Some(stelle));
        }
        assert_eq!(zeilen.stelle_der_zeile(2), None);
        assert_eq!(zeilen.zeile_der_stelle(2), None);
    }

    /// Schritt 4: das Aendern einer Zelle aendert genau ihr Feld, in jeder
    /// der sechs Spalten, und laesst den anderen Eintrag Byte fuer Byte; ein
    /// unveraenderter Wert ist kein Umbau.
    #[test]
    fn jede_spalte_der_geheimnistabelle_aendert_genau_ihr_feld() {
        for feld in Feld::ALLE {
            let spalte = eintragsansicht::spalte_des_feldes(feld);
            let zelle = Zelle { stelle: 0, spalte };
            let neustand = zellenrechnung(Editorform::Geheimnisse, GEHEIMNISSE, zelle, "neu")
                .expect("ein Wert ohne Umbruch ist zulaessig")
                .expect("ein geaenderter Wert ist ein Umbau");
            let vorher = eintragsansicht::geheimniszeilen(GEHEIMNISSE);
            let nachher = eintragsansicht::geheimniszeilen(&neustand.text);
            for anderes in Feld::ALLE {
                let erwartet = if anderes == feld {
                    "neu"
                } else {
                    vorher[0].feld(anderes)
                };
                assert_eq!(
                    nachher[0].feld(anderes),
                    erwartet,
                    "{feld:?} -> {anderes:?}"
                );
            }
            assert_eq!(nachher[1], vorher[1], "{feld:?}: der andere Eintrag bleibt");
            assert!(
                neustand
                    .text
                    .ends_with("## Alt\nerste Zeile\nzweite Zeile\n"),
                "{feld:?}: der andere Eintrag bleibt Byte fuer Byte"
            );
            let gleich = vorher[0].feld(feld).to_owned();
            assert_eq!(
                zellenrechnung(Editorform::Geheimnisse, GEHEIMNISSE, zelle, &gleich),
                Ok(None),
                "{feld:?}: unveraendert ist kein Umbau"
            );
        }
        // Am alten Eintrag schreibt das Aendern die Grundform.
        let zelle = Zelle {
            stelle: 1,
            spalte: eintragsansicht::spalte_des_feldes(Feld::Konto),
        };
        let neustand = zellenrechnung(Editorform::Geheimnisse, GEHEIMNISSE, zelle, "kai")
            .expect("zulaessig")
            .expect("ein Umbau");
        assert!(neustand.text.ends_with(
            "## Alt\nprotocol:\naddress:\naccount: kai\npassword:\nerste Zeile\nzweite Zeile\n"
        ));
        // Ein Umbruch in einer einzeiligen Spalte wird abgewiesen.
        let zelle = Zelle {
            stelle: 0,
            spalte: eintragsansicht::spalte_des_feldes(Feld::Adresse),
        };
        assert_eq!(
            zellenrechnung(Editorform::Geheimnisse, GEHEIMNISSE, zelle, "a\nb"),
            Err(eintraege::Abweisung::UmbruchImGeheimnisfeld)
        );
        // `return` schreibt allein in der Notizenspalte einen Umbruch.
        for feld in Feld::ALLE {
            let befehl = eintragsansicht::zellenbefehl(
                Eintragsart::Geheimnisse,
                eintragsansicht::spalte_des_feldes(feld),
                sel!(insertNewline:),
            );
            let erwartet = if feld == Feld::Notizen {
                eintragsansicht::Zellenbefehl::Umbruch
            } else {
                eintragsansicht::Zellenbefehl::Appkit
            };
            assert_eq!(befehl, erwartet, "{feld:?}");
        }
    }

    /// Schritt 4: `tab` fuehrt durch alle sechs Spalten und dann in die
    /// naechste Zeile, `shift+tab` zurueck.
    #[test]
    fn tab_fuehrt_durch_die_sechs_spalten_der_geheimnistabelle() {
        let zeilen = Zeilen::from(eintragsansicht::geheimniszeilen(GEHEIMNISSE));
        let zelle = |stelle, spalte| Zelle { stelle, spalte };
        for spalte in 0..5 {
            assert_eq!(
                eintragsansicht::naechste_zelle(zelle(0, spalte), true, &zeilen),
                Some(zelle(0, spalte + 1))
            );
            assert_eq!(
                eintragsansicht::naechste_zelle(zelle(0, spalte + 1), false, &zeilen),
                Some(zelle(0, spalte))
            );
        }
        assert_eq!(
            eintragsansicht::naechste_zelle(zelle(0, 5), true, &zeilen),
            Some(zelle(1, 0))
        );
        assert_eq!(
            eintragsansicht::naechste_zelle(zelle(1, 0), false, &zeilen),
            Some(zelle(0, 5))
        );
        assert_eq!(
            eintragsansicht::naechste_zelle(zelle(1, 5), true, &zeilen),
            None
        );
        assert_eq!(
            eintragsansicht::naechste_zelle(zelle(0, 0), false, &zeilen),
            None
        );
    }

    /// Das Loeschen ist in jeder Tabelle des Notizordners ueber einen
    /// [`Umkehrpunkt`] Byte fuer Byte zuruecknehmbar und wiederherstellbar
    /// (Nutzerauftrag vom 261005: `delete` loescht den gewaehlten Eintrag,
    /// `cmd+z` nimmt es zurueck).
    ///
    /// Gerechnet wird ueber [`handlung_rechnen`], den Weg von
    /// `eintrag_loeschen`, und je Form ueber [`eintragsart_der_form`]: die
    /// Geheimnisse gehen damit denselben Weg wie die Aufgaben, im frueheren
    /// Format wie in der Grundform. Der Umkehrpunkt
    /// ist, was `umbau_anwenden` in den Verwalter legt
    /// (`der_umbau_geht_den_weg_des_ersetzens`), und `cmd+z` mit der Tabelle
    /// als Ersthelfer erreicht diesen Verwalter
    /// (`textflaeche_und_tabelle_finden_denselben_verwalter`). Der Gegenweg
    /// ist der, den `umkehren` fuer `shift+cmd+z` anmeldet.
    #[test]
    fn das_loeschen_ist_in_jeder_tabelle_des_notizordners_zuruecknehmbar() {
        for (form, stand) in [
            (Editorform::Aufgaben, AUFGABEN),
            (Editorform::Geheimnisse, FRUEHERES_FORMAT),
            (Editorform::Geheimnisse, GEHEIMNISSE),
        ] {
            let art = eintragsart_der_form(form).expect("eine Tabellenform");
            for stelle in 0..2 {
                let (meldung, neustand) =
                    handlung_rechnen(stand, art, Handlung::Loeschen, Some(stelle));
                assert_eq!(
                    meldung,
                    Editormeldung::Eintrag(art, Eintragsantwort::Geloescht),
                    "{form:?}"
                );
                let neustand = neustand.expect("geloescht ist ein Umbau");
                assert_ne!(neustand.text, stand, "{form:?}");
                let punkt = Umkehrpunkt::zwischen(stand, &neustand.text, NSRange::new(0, 0));
                let zurueck = punkt.angewandt_auf(&neustand.text);
                assert_eq!(zurueck, stand, "{form:?}: zurueck aus {:?}", neustand.text);
                let gegenweg = Umkehrpunkt::zwischen(&neustand.text, &zurueck, NSRange::new(0, 0));
                assert_eq!(gegenweg.angewandt_auf(&zurueck), neustand.text, "{form:?}");
            }
        }
    }

    /// Die Rohansicht und die Tabelle nennen fuer jede Datei dieselbe
    /// Eintragsart, und eine Datei ohne Tabelle hat in der Rohansicht keine.
    #[test]
    fn rohansicht_und_tabelle_nennen_dieselbe_eintragsart() {
        for typ in [
            Dateityp::Markdown,
            Dateityp::Sonstiges,
            Dateityp::Eintraege(Sonderdatei::Aufgaben),
            Dateityp::Eintraege(Sonderdatei::Geheimnisse),
        ] {
            assert_eq!(
                eintragsart_des_typs(typ),
                eintragsart_der_form(editorform(Ansicht::Format, typ)),
                "{typ:?}"
            );
            assert_eq!(
                editorform(Ansicht::Roh, typ),
                Editorform::Text,
                "die Rohansicht ist immer die Textflaeche"
            );
        }
    }

    /// `cmd+n` in der Rohansicht einer Eintragsdatei (Nutzerauftrag vom
    /// 261005): angehaengt wird genau der leere Eintrag, den die Tabelle
    /// anlegt, die Schreibmarke steht am Ende seiner Kopfzeile, und der Umbau
    /// ist ueber einen [`Umkehrpunkt`] zuruecknehmbar.
    ///
    /// **Am Rumpf gelesen**, dass der Weg der Rohansicht ueber
    /// [`handlung_rechnen`] und `umbau_anwenden` geht und keine Zeile der
    /// Grammatik selbst schreibt: ein ganzer Editorbereich laesst sich in
    /// keiner Probe bauen.
    #[test]
    fn die_rohansicht_haengt_den_eintrag_der_tabelle_an() {
        use super::super::anwendung::quelltextproben::{datei, rumpf};
        use Eintragsantwort as A;
        for (art, stand, erwartet, kopf) in [
            (
                Eintragsart::Aufgaben,
                AUFGABEN,
                aufgaben::hinzufuegen(AUFGABEN, "").expect("ein leerer Text ist zulaessig"),
                "- [ ] ",
            ),
            // Ein leeres Geheimnis in der Grundform, alle vier Feldzeilen.
            (
                Eintragsart::Geheimnisse,
                GEHEIMNISSE,
                geheimnisse::hinzufuegen(GEHEIMNISSE, &Geheimnisentwurf::default())
                    .expect("ein leerer Eintrag ist zulaessig"),
                "## ",
            ),
        ] {
            let (meldung, neustand) = handlung_rechnen(stand, art, Handlung::Hinzufuegen, None);
            assert_eq!(meldung, Editormeldung::Eintrag(art, A::Hinzugefuegt));
            let neustand = neustand.expect("hinzugefuegt ist ein Umbau");
            assert_eq!(neustand, erwartet, "{art:?}: der Eintrag des Kerns");
            assert!(neustand.text.starts_with(stand), "{art:?}: angehaengt");

            let stelle = schreibstelle_im_letzten_eintrag(art, &neustand.text);
            assert_eq!(
                &neustand.text[stand.len()..stelle],
                kopf,
                "{art:?}: die Marke steht am Ende der neuen Kopfzeile"
            );
            // Hinter der Marke steht hoechstens der Umbruch; beim Geheimnis
            // davor noch die vier leeren Feldzeilen der Grundform.
            let rest = if art == Eintragsart::Geheimnisse {
                "\nprotocol:\naddress:\naccount:\npassword:"
            } else {
                ""
            };
            assert_eq!(
                neustand.text[stelle..].trim_end_matches('\n'),
                rest,
                "{art:?}: hinter der Marke steht hoechstens der Umbruch"
            );

            let punkt = Umkehrpunkt::zwischen(stand, &neustand.text, NSRange::new(0, 0));
            assert_eq!(punkt.angewandt_auf(&neustand.text), stand, "{art:?}");
        }
        // Ohne Schlussumbruch und in der leeren Datei steht die Marke ebenso.
        let ohne_umbruch = aufgaben::hinzufuegen("- [ ] Brot", "").expect("zulaessig");
        let stelle = schreibstelle_im_letzten_eintrag(Eintragsart::Aufgaben, &ohne_umbruch.text);
        assert_eq!(&ohne_umbruch.text[..stelle], "- [ ] Brot\n- [ ] ");
        assert_eq!(
            schreibstelle_im_letzten_eintrag(Eintragsart::Geheimnisse, ""),
            0
        );

        let quelle = datei("krk-ui/src/appkit/editor.rs");
        let weg = rumpf(&quelle, "eintrag_im_text_hinzufuegen");
        let rechnung = weg
            .find("handlung_rechnen(")
            .expect("die Rohansicht rechnet ueber den Kern");
        let umbau = weg
            .find("self.umbau_anwenden(")
            .expect("und schreibt ueber den einen Weg in den Verwalter");
        let marke = weg
            .find("self.stelle_zeigen(")
            .expect("und setzt danach die Schreibmarke");
        assert!(rechnung < umbau && umbau < marke);
        assert!(
            !weg.contains("stand_einsetzen") && !weg.contains("bearbeiten("),
            "die Rohansicht schreibt den Stand auf keinem zweiten Weg"
        );
        let anlegen = rumpf(&quelle, "eintrag_hinzufuegen");
        assert!(anlegen.contains("Editorform::Text => self.eintrag_im_text_hinzufuegen()"));
    }

    /// C3.1 des Spec
    /// `261111-0809-spec-menue-navigation-und-notizordner-mit-minutes.md`:
    /// `notes.txt` im erkannten Notizordner ist gewoehnlicher Text. Der
    /// Dateityp folgt der Endung, beide Ansichten zeigen die Textflaeche und
    /// keine Tabelle, und die Datei fuehrt keine Eintragsart: daran haengt
    /// `Lage::eintragsdatei`, also sind die Eintragsbefehle unter „Home“ vor
    /// ihr ausgegraut wie vor jeder anderen Textdatei. `tasks.txt` daneben
    /// behaelt ihre Tabelle (C3.8).
    #[test]
    fn notes_txt_im_notizordner_ist_gewoehnlicher_text() {
        let zuhause = Path::new("/pruefung-ohne-platte/zuhause");
        let heim = krk_core::heimordner::Heimordner::im_benutzerverzeichnis(zuhause);
        let pfad = heim.geschrieben().join("notes.txt");
        let typ = Dateityp::von_pfad(&pfad, Some(&heim));
        assert_eq!(typ, Dateityp::Sonstiges);
        assert_eq!(
            typ,
            Dateityp::von_pfad(Path::new("/anderswo/notes.txt"), Some(&heim)),
            "im Notizordner wie anderswo"
        );
        for ansicht in [Ansicht::Roh, Ansicht::Format] {
            assert_eq!(editorform(ansicht, typ), Editorform::Text, "{ansicht:?}");
        }
        assert_eq!(
            flaeche_der_form(editorform(Ansicht::Format, typ)),
            Flaeche::Textflaeche
        );
        assert_eq!(eintragsart_des_typs(typ), None);
        assert_eq!(eintragsart_der_datei(typ, None), None);

        let aufgaben = Dateityp::von_pfad(&heim.geschrieben().join("tasks.txt"), Some(&heim));
        assert_eq!(aufgaben, Dateityp::Eintraege(Sonderdatei::Aufgaben));
        assert_eq!(
            editorform(Ansicht::Format, aufgaben),
            Editorform::Aufgaben,
            "tasks.txt behaelt ihre Tabelle"
        );
        assert_eq!(
            eintragsart_der_datei(aufgaben, None),
            Some(Eintragsart::Aufgaben)
        );
    }

    /// Seit dem 261202: eine `tasks.txt` ausserhalb des Notizordners zeigt in
    /// der Formatansicht die Aufgabentabelle und fuehrt die Eintragsart der
    /// Aufgaben, also ist `Lage::eintragsdatei` vor ihr wahr und die
    /// Eintragsbefehle wirken.
    #[test]
    fn tasks_txt_anderswo_zeigt_die_aufgabentabelle() {
        let typ = Dateityp::von_pfad(Path::new("/anderswo/tasks.txt"), None);
        assert_eq!(typ, Dateityp::Eintraege(Sonderdatei::Aufgaben));
        assert_eq!(editorform(Ansicht::Format, typ), Editorform::Aufgaben);
        assert_eq!(editorform(Ansicht::Roh, typ), Editorform::Text);
        assert_eq!(
            eintragsart_der_datei(typ, None),
            Some(Eintragsart::Aufgaben)
        );
    }

    /// C3.2 des Spec
    /// `261111-0809-spec-menue-navigation-und-notizordner-mit-minutes.md`:
    /// `appointments.md` im erkannten Notizordner ist gewoehnliches Markdown.
    /// Der Dateityp folgt der Endung, die Formatansicht zeigt die Textflaeche
    /// und keine Tabelle, und die Datei fuehrt keine Eintragsart, also ist
    /// „Eintrag hinzufügen“ vor ihr ausgegraut wie vor jeder anderen Datei.
    #[test]
    fn appointments_md_im_notizordner_ist_gewoehnliches_markdown() {
        let zuhause = Path::new("/pruefung-ohne-platte/zuhause");
        let heim = krk_core::heimordner::Heimordner::im_benutzerverzeichnis(zuhause);
        let pfad = heim.geschrieben().join("appointments.md");
        let typ = Dateityp::von_pfad(&pfad, Some(&heim));
        assert_eq!(typ, Dateityp::Markdown);
        assert_eq!(
            typ,
            Dateityp::von_pfad(Path::new("/anderswo/appointments.md"), Some(&heim)),
            "im Notizordner wie anderswo"
        );
        for ansicht in [Ansicht::Roh, Ansicht::Format] {
            assert_eq!(editorform(ansicht, typ), Editorform::Text, "{ansicht:?}");
        }
        assert_eq!(
            flaeche_der_form(editorform(Ansicht::Format, typ)),
            Flaeche::Textflaeche
        );
        assert_eq!(eintragsart_des_typs(typ), None);
        assert_eq!(eintragsart_der_datei(typ, None), None);
    }

    /// `esc` in einer einzeiligen Zelle der Geheimnistabelle richtet sich
    /// nach der Aufgabenzelle und verwirft, in ihren Notizen bleibt sie bei
    /// ihrer eigenen Form und uebernimmt; jede andere Form nach sich selbst. Der Rang
    /// der Zelle in `abbrechen` bleibt, also leert keines von beiden den
    /// Filtertext.
    #[test]
    fn esc_verwirft_die_einzeiligen_zellen_und_uebernimmt_die_notizen() {
        use eintragsansicht::THEMENSPALTE;
        // Die Geheimnistabelle (Entscheidung 18 des Plans der sechs Felder):
        // die fuenf einzeiligen Spalten verwerfen, die Notizen uebernehmen.
        for feld in Feld::ALLE {
            let spalte = eintragsansicht::spalte_des_feldes(feld);
            let erwartet = if feld == Feld::Notizen {
                Editorform::Geheimnisse
            } else {
                Editorform::Aufgaben
            };
            assert_eq!(
                esc_regel(Editorform::Geheimnisse, Some(spalte)),
                erwartet,
                "{feld:?}"
            );
        }
        assert_eq!(
            esc_regel(Editorform::Geheimnisse, None),
            Editorform::Geheimnisse
        );
        for form in [Editorform::Text, Editorform::Aufgaben] {
            for spalte in [None, Some(THEMENSPALTE), Some(1)] {
                assert_eq!(esc_regel(form, spalte), form, "{form:?} {spalte:?}");
            }
        }
        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let quelle = datei("krk-ui/src/appkit/editor.rs");
        assert!(
            rumpf(&quelle, "zelle_abbrechen").contains(concat!("esc_", "regel(")),
            "zelle_abbrechen fragt die Regel"
        );
    }

    /// `tabelle_nachziehen` liest den Stand und schreibt ihn nicht: die Datei
    /// gilt danach nicht als geaendert.
    #[test]
    fn das_nachziehen_der_tabelle_aendert_den_stand_nicht() {
        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let quelle = datei("krk-ui/src/appkit/editor.rs");
        let nachziehen = rumpf(&quelle, "tabelle_nachziehen");
        assert!(nachziehen.contains(concat!("eintragsansicht::geheimnis", "zeilen(")));
        for nadel in [
            concat!("borrow_", "mut("),
            concat!(".bear", "beiten("),
            concat!("umbau_", "anwenden("),
            concat!("stand_", "einsetzen("),
        ] {
            assert!(
                !nachziehen.contains(nadel),
                "tabelle_nachziehen ruft {nadel}"
            );
        }
    }

    // ------------------------------------------------------------------
    // Die Tabelle einer CSV- oder TSV-Datei (Schritt 3 des Plans
    // `261018-0822_*_plan-csv-und-tsv-als-tabelle-in-vorschau-und-editor.md`)
    // ------------------------------------------------------------------
    //
    // Wie die Proben der Eintragstabellen darueber: ein ganzer Editorbereich
    // laesst sich nicht bauen, und gefahren werden die reinen Regeln, die
    // Eintragsansicht an echten Rollen und die Ruempfe.

    /// Eine deutsche Excel-Datei der Proben: Semikolon, Dezimalkomma,
    /// Umlaute, ein Satz mit einem Feld weniger. Mit Komma gelesen traegt
    /// kein Feldzahl so viele Saetze wie mit Semikolon, also waehlt der Kern
    /// das Semikolon (E2).
    const CSV: &str = "Name;Preis;Menge\n\u{c4}pfel;1,50;3\nBirnen;2,00;5\nKiwi;1\n";

    /// Die Sicht auf `text` im Dialekt, den der Kern fuer eine `.csv` waehlt.
    fn csv_sicht(text: &str, generation: u64) -> Trenntextsicht {
        let dialekt = trenntext::dialekt_erkennen(trenntext::Art::Csv, text);
        Trenntextsicht::neu(
            Rc::from(text),
            Rc::new(trenntext::indexieren(text, &dialekt)),
            generation,
        )
    }

    /// Eine `.csv`, `.tsv` oder `.tab` oeffnet in der Formatansicht als
    /// Tabelle und in der Rohansicht als Text; die Tabelle traegt so viele
    /// Spalten, wie der laengste Satz Felder hat, und davor die Nummernspalte.
    fn eine_csv_oeffnet_als_tabelle_mit_spalten_aus_der_datei(mtm: MainThreadMarker) {
        for (name, art) in [
            ("preise.csv", Some(trenntext::Art::Csv)),
            ("PREISE.TSV", Some(trenntext::Art::Tsv)),
            ("liste.tab", Some(trenntext::Art::Tsv)),
            ("liste.txt", None),
        ] {
            let pfad = PathBuf::from("/tmp").join(name);
            let typ = Dateityp::von_pfad(&pfad, None);
            assert_eq!(crate::editormodell::trenntextart(&pfad, typ), art, "{name}");
        }
        assert_eq!(
            crate::editormodell::trenntextart(
                Path::new("/tmp/tasks.csv"),
                Dateityp::Eintraege(Sonderdatei::Aufgaben)
            ),
            None,
            "eine Eintragsdatei ist nie Trenntext"
        );
        let csv = Some(trenntext::Art::Csv);
        assert_eq!(
            editorform_der_datei(Ansicht::Format, Dateityp::Sonstiges, csv, false),
            Editorform::Trenntext
        );
        assert_eq!(flaeche_der_form(Editorform::Trenntext), Flaeche::Tabelle);
        assert_eq!(
            eintragsart_der_form(Editorform::Trenntext),
            Some(Eintragsart::Trenntext)
        );
        assert_eq!(
            editorform_der_datei(Ansicht::Roh, Dateityp::Sonstiges, csv, false),
            Editorform::Text
        );
        for ansicht in [Ansicht::Format, Ansicht::Roh] {
            for typ in [Dateityp::Markdown, Dateityp::Sonstiges] {
                assert_eq!(
                    editorform_der_datei(ansicht, typ, None, false),
                    editorform(ansicht, typ),
                    "ohne Trenntext gilt die Form der Datei"
                );
            }
        }

        let eintraege = Eintragsansicht::bauen(mtm, probenrahmen());
        eintraege.zeilen_zeigen(csv_sicht(CSV, 1));
        let tabelle = eintraege.tabelle();
        assert_eq!(eintraege.art(), Eintragsart::Trenntext);
        assert_eq!(tabelle.numberOfRows(), 4, "vier Saetze, vier Zeilen");
        assert_eq!(
            tabelle.numberOfColumns(),
            4,
            "die Nummernspalte und drei Felder, die der laengste Satz traegt"
        );
        let erste = tabelle.tableColumns().iter().next().expect("eine Spalte");
        assert_eq!(erste.identifier().to_string(), "trenntextnummer");
    }

    /// Der Kopf zeigt je Feld den Buchstaben und den Text der ersten Zeile,
    /// und die erste Zeile bleibt Zeile 1 der Tabelle (E6).
    fn der_kopf_zeigt_buchstabe_und_text_der_ersten_zeile_und_die_erste_zeile_bleibt_zeile(
        mtm: MainThreadMarker,
    ) {
        assert_eq!(eintragsansicht::kopftitel(0, Some("Name")), "A  Name");
        assert_eq!(eintragsansicht::kopftitel(27, Some("")), "AB");
        assert_eq!(eintragsansicht::kopftitel(1, None), "B");
        assert_eq!(
            eintragsansicht::kopftitel(2, Some("eine sehr lange Ueberschrift ohne Ende")),
            "C  eine sehr lange Uebersch…"
        );
        let eintraege = Eintragsansicht::bauen(mtm, probenrahmen());
        eintraege.zeilen_zeigen(csv_sicht(CSV, 1));
        let tabelle = eintraege.tabelle();
        let titel: Vec<String> = tabelle
            .tableColumns()
            .iter()
            .map(|spalte| spalte.title().to_string())
            .collect();
        assert_eq!(titel, ["", "A  Name", "B  Preis", "C  Menge"]);
        assert!(tabelle.headerView().is_some(), "der Kopf ist zu sehen");
        let text = |spalte: objc2_foundation::NSInteger, zeile: objc2_foundation::NSInteger| {
            tabelle
                .viewAtColumn_row_makeIfNecessary(spalte, zeile, true)
                .and_then(|zelle| zelle.downcast::<objc2_app_kit::NSTableCellView>().ok())
                .and_then(|zelle| unsafe { zelle.textField() })
                .map(|feld| feld.stringValue().to_string())
        };
        assert_eq!(
            text(0, 0).as_deref(),
            Some("1"),
            "die Nummer der ersten Zeile"
        );
        assert_eq!(
            text(1, 0).as_deref(),
            Some("Name"),
            "die erste Zeile ist Zeile 1"
        );
        assert_eq!(text(1, 1).as_deref(), Some("\u{c4}pfel"));
        assert_eq!(
            text(3, 3).as_deref(),
            Some(""),
            "ein fehlendes Feld ist leer"
        );
    }

    /// Eine geaenderte Zelle ersetzt allein die Bytes ihres Feldes, und der
    /// Umkehrpunkt, den `umbau_anwenden` daraus bildet, stellt den Stand davor
    /// wieder her: das ist der Weg von `cmd+z` (E5, E15).
    #[test]
    fn eine_zellaenderung_schreibt_nur_ihr_feld_und_ein_cmd_z_nimmt_sie_zurueck() {
        let stand = "a,\"b,c\",d\ne,f,g\n";
        let sicht = csv_sicht(stand, 1);
        let zelle = Zelle {
            stelle: 1,
            spalte: 1,
        };
        let neu = trenntext_zellenrechnung(stand, sicht.index(), zelle, "x;y")
            .expect("die Zelle aendert sich");
        assert_eq!(
            neu.text, "a,\"b,c\",d\ne,x;y,g\n",
            "nur das Feld, der Rest Byte fuer Byte"
        );
        assert_eq!(neu.auswahl, Some(1), "gewaehlt bleibt die Zeile der Zelle");
        let mit_komma = trenntext_zellenrechnung(stand, sicht.index(), zelle, "x,y")
            .expect("die Zelle aendert sich");
        assert_eq!(
            mit_komma.text, "a,\"b,c\",d\ne,\"x,y\",g\n",
            "der Kern quotet"
        );
        assert_eq!(
            trenntext_zellenrechnung(stand, sicht.index(), zelle, "f"),
            None,
            "ein unveraenderter Wert ist kein Umbau"
        );

        let punkt = Umkehrpunkt::zwischen(stand, &neu.text, NSRange::new(0, 0));
        assert_eq!(punkt.angewandt_auf(&neu.text), stand);
        assert!(
            punkt.getragene_bytes() <= "f".len(),
            "der Punkt traegt allein das Feld und nicht die Datei"
        );

        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let quelle = datei("krk-ui/src/appkit/editor.rs");
        assert!(rumpf(&quelle, "zelle_rechnen").contains(concat!("trenntext_zellen", "rechnung(")));
        assert!(rumpf(&quelle, "zelle_festschreiben").contains(concat!("umbau_", "anwenden(")));
    }

    /// Die Rohansicht zeigt denselben Stand wie die Tabelle: die Sicht traegt
    /// den Stand, aus dem sie entstand, und der Ansichtswechsel fasst ihn
    /// nicht an, sondern zieht die Tabelle allein nach.
    #[test]
    fn die_rohansicht_zeigt_denselben_stand_wie_die_tabelle() {
        let mut lage = Trenntextlage {
            dialekt: trenntext::dialekt_erkennen(trenntext::Art::Csv, CSV),
            sicht: None,
            verweigert: false,
        };
        let generation = Cell::new(0);
        let sicht = trenntextsicht_fuer(CSV, &mut lage, &generation);
        assert_eq!(
            sicht.text(),
            CSV,
            "die Tabelle zeigt den Stand der Rohansicht"
        );
        assert_eq!(sicht.werte(1), ["\u{c4}pfel", "1,50", "3"]);
        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let quelle = datei("krk-ui/src/appkit/editor.rs");
        let umschalten = rumpf(&quelle, "ansicht_umschalten");
        assert!(umschalten.contains(concat!("self.tabelle_", "nachziehen()")));
        for nadel in [
            concat!(".bear", "beiten("),
            concat!("umbau_", "anwenden("),
            concat!("stand_", "einsetzen("),
        ] {
            assert!(!umschalten.contains(nadel), "der Wechsel ruft {nadel}");
        }
    }

    /// Eine CSV, die keine Tabelle ergibt, steht als Text, **ohne die Ansicht
    /// des Modells umzustellen**: die naechste Datei, etwa eine `.md`, steht in
    /// der Formatansicht wie vorher
    /// (`261019-0037-eine-csv-die-keine-tabelle-ergibt-schaltet-die-ansicht-fuer-jede-folgende-datei-auf-roh.md`).
    /// Am Modell gerechnet und an der reinen Form: das Modell haelt die
    /// Formatansicht ueber beide Dateien, die verweigerte CSV zeigt Text und
    /// ihre Flaeche in der Rohdarstellung, die `.md` danach ihre Formatform.
    #[test]
    fn eine_verweigerte_csv_laesst_die_ansicht_fuer_die_naechste_datei_stehen() {
        use crate::editormodell::{Editormodell, Ladeausgang};
        fn modell_laden(modell: &mut Editormodell, pfad: &Path) {
            assert_eq!(modell.oeffnen(pfad, None), None);
            for _ in 0..2000 {
                if let Some(ausgang) = modell.einziehen() {
                    assert_eq!(ausgang, Ladeausgang::Geoeffnet);
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            panic!("der Arbeitsfaden hat nichts geliefert");
        }
        let ordner = crate::pruefordner::Pruefordner::neu("verweigerte-csv");
        let csv = ordner.datei("offen.csv", "a,b\nc,\"d\ne,f\n");
        let md = ordner.datei("lies.md", "# Titel\n");
        let mut modell = Editormodell::neu(crate::heimgriff::ungelesen());
        assert_eq!(modell.ansicht(), Ansicht::Format);
        modell_laden(&mut modell, &csv);
        let csv_art = modell.trenntext();
        assert_eq!(csv_art, Some(trenntext::Art::Csv));
        let dialekt = trenntext::dialekt_erkennen(trenntext::Art::Csv, modell.stand());
        let verweigert =
            tabellenform_verweigert(&trenntext::indexieren(modell.stand(), &dialekt)).is_some();
        assert!(
            verweigert,
            "das offene Anfuehrungszeichen verweigert die Tabelle"
        );
        assert_eq!(
            editorform_der_datei(modell.ansicht(), modell.typ(), csv_art, verweigert),
            Editorform::Text,
            "die CSV steht als Text"
        );
        assert_eq!(
            dargestellte_ansicht(modell.ansicht(), verweigert),
            Ansicht::Roh
        );
        assert_eq!(modell.ansicht(), Ansicht::Format, "die Wahl bleibt stehen");

        modell_laden(&mut modell, &md);
        assert_eq!(modell.ansicht(), Ansicht::Format);
        assert_eq!(
            editorform_der_datei(modell.ansicht(), modell.typ(), modell.trenntext(), false),
            editorform(Ansicht::Format, Dateityp::Markdown),
            "die .md steht in der Formatansicht"
        );
        assert_eq!(
            dargestellte_ansicht(Ansicht::Format, false),
            Ansicht::Format
        );
    }

    /// Ein Neuladen derselben CSV behaelt ein gewechseltes Trennzeichen; eine
    /// andere Datei und ein nicht gewechselter Dialekt waehlen nach der Regel
    /// (`261019-0037-ein-neuladen-derselben-csv-nimmt-das-gewechselte-trennzeichen-still-zurueck.md`).
    #[test]
    fn ein_neuladen_derselben_csv_behaelt_das_gewechselte_trennzeichen() {
        let stand = "a;b;c\n1;2;3\n";
        let erkannt = trenntext::dialekt_erkennen(trenntext::Art::Csv, stand);
        assert_eq!(erkannt.trennzeichen, trenntext::Trennzeichen::Semikolon);
        let gewechselt = erkannt.gewechselt();
        assert_eq!(gewechselt.herkunft, trenntext::Herkunft::Gewechselt);

        assert_eq!(
            dialekt_beim_eintreffen(trenntext::Art::Csv, stand, true, Some(gewechselt)),
            gewechselt,
            "dieselbe Datei, neu geladen: die Wahl des Nutzers bleibt"
        );
        assert_eq!(
            dialekt_beim_eintreffen(trenntext::Art::Csv, stand, false, Some(gewechselt)),
            erkannt,
            "eine andere Datei beginnt mit der Regel"
        );
        assert_eq!(
            dialekt_beim_eintreffen(trenntext::Art::Csv, stand, true, Some(erkannt)),
            erkannt,
            "ohne Wechsel gilt die Regel auch beim Neuladen"
        );
        assert_eq!(
            dialekt_beim_eintreffen(trenntext::Art::Csv, stand, true, None),
            erkannt
        );
        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let quelle = datei("krk-ui/src/appkit/editor.rs");
        assert!(
            rumpf(&quelle, "trenntext_vorbereiten")
                .contains(concat!("dialekt_beim_", "eintreffen("))
        );
    }

    /// Eine CSV mit einem Anfuehrungszeichen, das nicht schliesst, und eine
    /// mit mehr Spalten, als die Tabelle zeigt, bleiben in der Rohansicht, und
    /// die Statuszeile nennt den Grund (E3, E9). Die Umstellung geschieht vor
    /// dem Einsetzen des Standes, beim Eintreffen und beim Ansichtswechsel.
    #[test]
    fn eine_unterminierte_und_eine_zu_breite_csv_bleiben_in_der_rohansicht_mit_meldung() {
        let dialekt = trenntext::dialekt_erkennen(trenntext::Art::Csv, "a,b\n");
        let index = |text: &str| trenntext::indexieren(text, &dialekt);
        assert_eq!(tabellenform_verweigert(&index("a,b\nc,d\n")), None);
        let offen = index("a,b\nc,\"d\ne,f\n");
        assert_eq!(
            tabellenform_verweigert(&offen),
            Some(Verweigerung::Unterminiert { zeile: 2 })
        );
        let breit = ",".repeat(trenntext::HOECHSTENS_SPALTEN);
        assert_eq!(
            tabellenform_verweigert(&index(&format!("{breit}\n"))),
            Some(Verweigerung::ZuVieleSpalten {
                spalten: trenntext::HOECHSTENS_SPALTEN + 1
            })
        );
        let genau = ",".repeat(trenntext::HOECHSTENS_SPALTEN - 1);
        assert_eq!(tabellenform_verweigert(&index(&format!("{genau}\n"))), None);
        assert_eq!(
            Editormeldung::TabellenformVerweigert(Verweigerung::Unterminiert { zeile: 2 }).text(),
            "In Zeile 2 schließt ein Anführungszeichen bis zum Dateiende nicht; \
             die Datei bleibt in der Rohansicht."
        );
        assert_eq!(
            Editormeldung::TabellenformVerweigert(Verweigerung::ZuVieleSpalten { spalten: 2000 })
                .text(),
            format!(
                "Die Datei trägt 2000 Spalten, die Tabelle zeigt höchstens {}; \
                 die Datei bleibt in der Rohansicht.",
                trenntext::HOECHSTENS_SPALTEN
            )
        );
        assert_eq!(
            Editormeldung::Trennzeichen(trenntext::dialekt_erkennen(trenntext::Art::Csv, CSV))
                .text(),
            "Trennzeichen: Semikolon (nach den Feldzahlen am Dateianfang)"
        );
        // Jede Zeilenhandlung haelt an einem offenen Anfuehrungszeichen an.
        assert_eq!(
            trenntext_handlung_rechnen("a,\"b\n", &index("a,\"b\n"), Handlung::Hinzufuegen, None),
            (
                Editormeldung::TabellenformVerweigert(Verweigerung::Unterminiert { zeile: 1 }),
                None
            )
        );

        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let quelle = datei("krk-ui/src/appkit/editor.rs");
        let pruefen = rumpf(&quelle, "tabellenform_pruefen");
        assert!(pruefen.contains(concat!("tabellenform_", "verweigert(")));
        assert!(
            !pruefen.contains(concat!(".ansicht_", "umschalten()")),
            "der Rueckfall gehoert der Datei und nicht der Ansicht"
        );
        assert!(pruefen.contains(concat!("lage.verweigert ", "= true")));
        assert!(
            rumpf(&quelle, "trenntext_vorbereiten")
                .contains(concat!("self.tabellenform_", "pruefen()"))
        );
        for (name, vorher, nachher) in [
            (
                "ladeausgang_einziehen",
                concat!("self.trenntext_", "vorbereiten()"),
                concat!("self.stand_", "erneuern("),
            ),
            (
                "zurueckgehaltenes_uebernehmen",
                concat!("self.trenntext_", "vorbereiten()"),
                concat!("self.stand_", "erneuern("),
            ),
            (
                "ansicht_umschalten",
                concat!("self.tabellenform_", "pruefen()"),
                concat!("self.darstellung_", "nachziehen()"),
            ),
        ] {
            let koerper = rumpf(&quelle, name);
            let erst = koerper
                .find(vorher)
                .unwrap_or_else(|| panic!("{name} ruft {vorher} nicht"));
            let dann = koerper
                .find(nachher)
                .unwrap_or_else(|| panic!("{name} ruft {nachher} nicht"));
            assert!(erst < dann, "{name} prueft die Tabellenform zu spaet");
        }
    }

    /// Allein die Tabelle einer CSV rollt waagerecht und richtet ihre Spalten
    /// nicht nach der Rolle; jede andere Art behaelt `LastColumnOnly` ohne
    /// waagerechten Rollbalken, auch nach einem Wechsel zurueck (E8).
    fn nur_die_trenntextform_rollt_waagerecht(mtm: MainThreadMarker) {
        let eintraege = Eintragsansicht::bauen(mtm, probenrahmen());
        let pruefen = |art: Eintragsart| {
            let tabelle = eintraege.tabelle();
            let waagerecht = art == Eintragsart::Trenntext;
            assert_eq!(eintraege.art(), art);
            assert_eq!(
                eintraege.rolle().hasHorizontalScroller(),
                waagerecht,
                "{art:?}"
            );
            assert_eq!(
                tabelle.columnAutoresizingStyle(),
                if waagerecht {
                    objc2_app_kit::NSTableViewColumnAutoresizingStyle::NoColumnAutoresizing
                } else {
                    objc2_app_kit::NSTableViewColumnAutoresizingStyle::LastColumnOnlyAutoresizingStyle
                },
                "{art:?}"
            );
            assert_eq!(tabelle.allowsColumnReordering(), !waagerecht, "{art:?}");
        };
        pruefen(Eintragsart::Aufgaben);
        eintraege.zeilen_zeigen(csv_sicht(CSV, 1));
        pruefen(Eintragsart::Trenntext);
        eintraege.zeilen_zeigen(eintragsansicht::geheimniszeilen(GEHEIMNISSE));
        pruefen(Eintragsart::Geheimnisse);
        eintraege.zeilen_zeigen(eintragsansicht::aufgabenzeilen(AUFGABEN));
        pruefen(Eintragsart::Aufgaben);
        for art in [
            Eintragsart::Aufgaben,
            Eintragsart::Geheimnisse,
            Eintragsart::Trenntext,
        ] {
            assert_eq!(
                eintragsansicht::rollt_waagerecht(art),
                art == Eintragsart::Trenntext
            );
        }
    }

    /// Der Index entsteht allein bei gezeigter Tabelle (E9): beim Tippen in
    /// der Rohansicht steht der Zaehler der Zerlegungen, ein neuer Stand in
    /// der Tabelle zerlegt einmal, derselbe Stand ein zweites Mal nicht.
    #[test]
    fn der_index_entsteht_nur_bei_gezeigter_tabelle() {
        let zerlegungen = || ZERLEGUNGEN.with(Cell::get);
        let mut lage = Trenntextlage {
            dialekt: trenntext::dialekt_erkennen(trenntext::Art::Csv, CSV),
            sicht: None,
            verweigert: false,
        };
        let generation = Cell::new(0);
        let vorher = zerlegungen();
        let mut stand = CSV.to_owned();
        for zeichen in "Kirschen;4,00;1\n".chars() {
            stand.push(zeichen);
            assert_eq!(
                sicht_zum_nachzug(Editorform::Text, &stand, &mut lage, &generation),
                None
            );
        }
        assert_eq!(
            zerlegungen(),
            vorher,
            "die Rohansicht zerlegt beim Tippen nichts"
        );
        let erste = sicht_zum_nachzug(Editorform::Trenntext, &stand, &mut lage, &generation)
            .expect("die Tabelle zeigt eine Sicht");
        assert_eq!(
            zerlegungen(),
            vorher + 1,
            "der Wechsel in die Tabelle zerlegt einmal"
        );
        let zweite = sicht_zum_nachzug(Editorform::Trenntext, &stand, &mut lage, &generation)
            .expect("die Tabelle zeigt eine Sicht");
        assert_eq!(
            zerlegungen(),
            vorher + 1,
            "derselbe Stand zerlegt kein zweites Mal"
        );
        assert_eq!(erste, zweite, "dieselbe Generation, kein Neuladen");
        stand.push_str("x;y;z\n");
        let dritte = sicht_zum_nachzug(Editorform::Trenntext, &stand, &mut lage, &generation)
            .expect("die Tabelle zeigt eine Sicht");
        assert_eq!(zerlegungen(), vorher + 2);
        assert_ne!(dritte, zweite, "ein neuer Stand ist eine neue Generation");
        for form in [
            Editorform::Aufgaben,
            Editorform::Geheimnisse,
            Editorform::Quicknote,
        ] {
            assert_eq!(sicht_zum_nachzug(form, CSV, &mut lage, &generation), None);
        }
        assert_eq!(zerlegungen(), vorher + 2);
        use super::super::anwendung::quelltextproben::datei;
        let quelle = datei("krk-ui/src/appkit/editor.rs");
        let (code, _) = quelle
            .split_once(concat!("#[cfg(test)]\nmod ", "tests {"))
            .expect("das Pruefmodul steht am Fuss der Datei");
        assert_eq!(
            code.matches(concat!("trenntext::", "indexieren(")).count(),
            1,
            "der Editor zerlegt an genau einer Stelle"
        );
    }

    /// `tab` geht in der Tabelle einer CSV von Feld zu Feld und am Ende einer
    /// Zeile in die erste Zelle der naechsten, `shift+tab` zurueck; `return`
    /// geht an AppKit und uebernimmt (E16).
    #[test]
    fn tab_geht_in_die_naechste_zelle_und_am_zeilenende_in_die_naechste_zeile() {
        let zeilen = Zeilen::from(csv_sicht(CSV, 1));
        let zelle = |stelle, spalte| Zelle { stelle, spalte };
        assert_eq!(
            naechste_zelle_der(&zeilen, zelle(0, 0), true),
            Some(zelle(0, 1))
        );
        assert_eq!(
            naechste_zelle_der(&zeilen, zelle(0, 2), true),
            Some(zelle(1, 0))
        );
        assert_eq!(naechste_zelle_der(&zeilen, zelle(3, 2), true), None);
        assert_eq!(
            naechste_zelle_der(&zeilen, zelle(1, 0), false),
            Some(zelle(0, 2))
        );
        assert_eq!(naechste_zelle_der(&zeilen, zelle(0, 0), false), None);
        assert_eq!(
            eintragsansicht::zellenbefehl(Eintragsart::Trenntext, 1, sel!(insertTab:)),
            eintragsansicht::Zellenbefehl::Weiter(true)
        );
        assert_eq!(
            eintragsansicht::zellenbefehl(Eintragsart::Trenntext, 1, sel!(insertBacktab:)),
            eintragsansicht::Zellenbefehl::Weiter(false)
        );
        assert_eq!(
            eintragsansicht::zellenbefehl(Eintragsart::Trenntext, 1, sel!(insertNewline:)),
            eintragsansicht::Zellenbefehl::Appkit,
            "return uebernimmt die Zelle"
        );
        assert_eq!(
            esc_regel(Editorform::Trenntext, Some(1)),
            Editorform::Aufgaben,
            "esc verwirft wie in der Aufgabentabelle"
        );
        // Die Tabellenspalte ist nicht das Feld: davor steht die Nummer.
        assert_eq!(zeilen.feld_der_tabellenspalte(0), None);
        assert_eq!(zeilen.feld_der_tabellenspalte(1), Some(0));
        assert_eq!(zeilen.feld_der_tabellenspalte(3), Some(2));
        assert_eq!(zeilen.feld_der_tabellenspalte(4), None);
        assert_eq!(zeilen.tabellenspalte_des_feldes(2), 3);
        let geheimnisse = Zeilen::from(eintragsansicht::geheimniszeilen(GEHEIMNISSE));
        assert_eq!(
            geheimnisse.feld_der_tabellenspalte(1),
            Some(1),
            "sonst die Gleichheit"
        );
        assert_eq!(geheimnisse.tabellenspalte_des_feldes(1), 1);
    }

    /// `naechste_zelle` unter dem Namen, den die Probe darueber liest.
    fn naechste_zelle_der(zeilen: &Zeilen, zelle: Zelle, vorwaerts: bool) -> Option<Zelle> {
        eintragsansicht::naechste_zelle(zelle, vorwaerts, zeilen)
    }

    /// Anlegen, Loeschen und Verschieben wirken auf Zeilen der CSV, in der
    /// Tabelle wie in der Rohansicht, und dort steht die Schreibmarke danach
    /// am Anfang der neuen Zeile (E7, E13).
    #[test]
    fn eintrag_hinzufuegen_loeschen_und_verschieben_wirken_auf_zeilen_der_csv() {
        let stand = "a;b;c\nd;e\n";
        let sicht = csv_sicht(stand, 1);
        let index = sicht.index();
        let antwort = |antwort| Editormeldung::Eintrag(Eintragsart::Trenntext, antwort);
        // Eine Zeile als Auswahl ihrer ersten Zelle, und der Stand danach als
        // Neustand, wie `trenntext_umbauen` ihn an `umbau_anwenden` gibt; die
        // Rechteckauswahl pruefen die Proben des Schritts 4.
        let rechnen = |handlung, zeile: Option<usize>| {
            let bereich = zeile.map(|zeile| Zellbereich::zelle(zeile, 0));
            let (meldung, neu) =
                trenntext_handlung_rechnen(stand, index, handlung, bereich.as_ref());
            (meldung, neu.map(als_neustand))
        };

        let (meldung, neu) = rechnen(Handlung::Hinzufuegen, None);
        assert_eq!(meldung, antwort(Eintragsantwort::Hinzugefuegt));
        let neu = neu.expect("eine neue Zeile");
        assert_eq!(
            neu.text, "a;b;c\nd;e\n;;\n",
            "Spaltenzahl weniger eins Trennzeichen"
        );
        assert_eq!(neu.auswahl, Some(2));
        assert_eq!(
            schreibstelle_im_letzten_eintrag(Eintragsart::Trenntext, &neu.text),
            "a;b;c\nd;e\n".len(),
            "die Marke am Anfang der neuen Zeile"
        );
        assert_eq!(
            schreibstelle_im_letzten_eintrag(Eintragsart::Trenntext, ";;\n"),
            0
        );

        let (meldung, neu) = rechnen(Handlung::Loeschen, Some(0));
        assert_eq!(meldung, antwort(Eintragsantwort::Geloescht));
        assert_eq!(neu.map(|neu| neu.text).as_deref(), Some("d;e\n"));
        assert_eq!(
            rechnen(Handlung::Loeschen, None),
            (antwort(Eintragsantwort::KeinEintragGewaehlt), None)
        );

        let (meldung, neu) = rechnen(Handlung::Verschieben(Richtung::Runter), Some(0));
        assert_eq!(meldung, antwort(Eintragsantwort::Verschoben));
        let neu = neu.expect("verschoben");
        assert_eq!(neu.text, "d;e\na;b;c\n");
        assert_eq!(neu.auswahl, Some(1), "die Auswahl wandert mit");
        assert_eq!(
            rechnen(Handlung::Verschieben(Richtung::Hoch), Some(0)),
            (antwort(Eintragsantwort::SchonOben), None)
        );
        assert_eq!(
            rechnen(Handlung::Verschieben(Richtung::Runter), Some(1)),
            (antwort(Eintragsantwort::SchonUnten), None)
        );
        assert_eq!(
            rechnen(Handlung::Bearbeiten, Some(1)),
            (antwort(Eintragsantwort::BearbeitungBegonnen), None)
        );
        assert_eq!(
            rechnen(Handlung::Abhaken, Some(1)),
            (antwort(Eintragsantwort::Abgehakt), None),
            "kein Umbau"
        );
        assert_eq!(
            antwort(Eintragsantwort::Abgehakt).text(),
            "eine Zeile einer CSV-Datei hat kein Kästchen"
        );

        // Die Rohansicht einer CSV ist eine Eintragsdatei, und ihr Anlegen
        // geht denselben Weg in den Kern.
        assert_eq!(
            eintragsart_der_datei(Dateityp::Sonstiges, Some(trenntext::Art::Csv)),
            Some(Eintragsart::Trenntext)
        );
        assert_eq!(eintragsart_der_datei(Dateityp::Sonstiges, None), None);
        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let quelle = datei("krk-ui/src/appkit/editor.rs");
        assert!(
            rumpf(&quelle, "eintrag_im_text_hinzufuegen")
                .contains(concat!("self.trenntext_", "handlung("))
        );
        assert!(
            rumpf(&quelle, "handlung_ausfuehren").contains(concat!("self.trenntext_", "handlung("))
        );
        assert!(
            rumpf(&quelle, "haelt_eintragsdatei").contains(concat!("eintragsart_der_", "datei("))
        );
    }

    /// Die Zeiten der Tabelle einer CSV an einer erzeugten Datei von 16 MiB
    /// (E9): der Index, eine Zellaenderung samt Umkehrpunkt, neuer Sicht und
    /// der Abschrift, die `stand_einsetzen` an die Textflaeche reicht, und eine
    /// Spalteneinfuegung. `setString:` selbst misst sie nicht: entstanden ist
    /// sie unter `libtest`, wo sich eine `NSTextView` nicht beschreiben liess
    /// (Kopf der Proben zum Umbauweg). Seit dem 261101 laeuft sie im Pruefziel
    /// `hauptfaden` auf dem wirklichen Hauptfaden; ob sie dort auch
    /// `setString:` misst, ist nicht entschieden.
    ///
    /// `cargo test --release -p krk-ui -- --ignored --nocapture messung_der_csv_tabelle_an_16_mib`
    fn messung_der_csv_tabelle_an_16_mib(_mtm: MainThreadMarker) {
        use std::time::Instant;
        let grenze = 16 * 1024 * 1024 - 1024;
        let mut text = String::with_capacity(grenze + 256);
        let mut zeile = 0usize;
        while text.len() < grenze {
            for feld in 0..12 {
                if feld > 0 {
                    text.push(',');
                }
                if feld == 5 && zeile.is_multiple_of(7) {
                    text.push_str("\"mit, Komma\"");
                } else {
                    text.push_str(&format!("w{zeile}_{feld}"));
                }
            }
            text.push('\n');
            zeile += 1;
        }
        let ms = |dauer: std::time::Duration| dauer.as_secs_f64() * 1000.0;
        let dialekt = trenntext::dialekt_erkennen(trenntext::Art::Csv, &text);

        let start = Instant::now();
        let index = zerlegen(&text, &dialekt);
        let zerlegt = start.elapsed();
        let start = Instant::now();
        let sicht = Trenntextsicht::neu(Rc::from(text.as_str()), Rc::new(index), 1);
        let abgeschrieben = start.elapsed();

        let start = Instant::now();
        let zelle = Zelle {
            stelle: zeile / 2,
            spalte: 3,
        };
        let neu = trenntext_zellenrechnung(sicht.text(), sicht.index(), zelle, "geaendert")
            .expect("die Zelle aendert sich");
        let gerechnet = start.elapsed();
        let start = Instant::now();
        let punkt = Umkehrpunkt::zwischen(sicht.text(), &neu.text, NSRange::new(0, 0));
        let umkehrpunkt = start.elapsed();
        let start = Instant::now();
        let neuer_index = zerlegen(&neu.text, &dialekt);
        let neue_sicht = Trenntextsicht::neu(Rc::from(neu.text.as_str()), Rc::new(neuer_index), 2);
        let nachgezogen = start.elapsed();
        let start = Instant::now();
        let fuer_die_flaeche = NSString::from_str(&neu.text);
        let abschrift = start.elapsed();
        // Der Weg seit dem 261019: der Bereich statt des ganzen Standes, die
        // Frage nach der Wandlung statt der Abschrift, und der Vergleich der
        // Sicht, den `trenntextsicht_fuer` vor dem neuen Index stellt.
        let start = Instant::now();
        let wandelt = !krk_core::text::datei::ist_in_stand_form(
            &neu.text,
            krk_core::text::datei::Dateiform {
                marke: false,
                zeilenenden: krk_core::text::datei::Zeilenenden::WieGelesen,
            },
        );
        let einsatz = Einsatz::aus_umkehrpunkt(&punkt, &neu.text);
        let Einsatz::Bereich { ersatz, .. } = &einsatz else {
            panic!("ein Bereich");
        };
        let fuer_den_bereich = NSString::from_str(ersatz);
        let bereich = start.elapsed();
        let start = Instant::now();
        let gleich = sicht.text() == neu.text.as_str();
        let verglichen = start.elapsed();
        assert!(!wandelt && !gleich && fuer_den_bereich.length() > 0);

        let start = Instant::now();
        let spalte = trenntext::spalte_einfuegen(
            neue_sicht.text(),
            neue_sicht.index(),
            3,
            &Zellbereich::zelle(0, 3),
        )
        .expect("die Spalte entsteht");
        let spalte_eingefuegt = start.elapsed();

        println!(
            "CSV {} Bytes, {} Zeilen, {} Spalten",
            text.len(),
            sicht.index().zeilenzahl(),
            sicht.index().spaltenzahl()
        );
        println!("Index                         {:8.2} ms", ms(zerlegt));
        println!("Abschrift in die Sicht        {:8.2} ms", ms(abgeschrieben));
        println!("Zelle setzen (Kern)           {:8.2} ms", ms(gerechnet));
        println!("Umkehrpunkt                   {:8.2} ms", ms(umkehrpunkt));
        println!("neuer Index und neue Sicht    {:8.2} ms", ms(nachgezogen));
        println!("NSString fuer setString:      {:8.2} ms", ms(abschrift));
        println!(
            "Zellübernahme ohne setString: {:8.2} ms",
            ms(gerechnet + umkehrpunkt + nachgezogen + abschrift)
        );
        println!(
            "Spalte einfuegen (Kern)       {:8.2} ms",
            ms(spalte_eingefuegt)
        );

        // Die Spalteneinfuegung auf demselben Weg wie die Zelle.
        let start = Instant::now();
        let spaltenpunkt =
            Umkehrpunkt::zwischen(neue_sicht.text(), &spalte.text, NSRange::new(0, 0));
        let spaltenbereich = Einsatz::aus_umkehrpunkt(&spaltenpunkt, &spalte.text);
        let spaltenindex = zerlegen(&spalte.text, &dialekt);
        let _spaltensicht =
            Trenntextsicht::neu(Rc::from(spalte.text.as_str()), Rc::new(spaltenindex), 3);
        let spalte_nachgezogen = start.elapsed();
        let Einsatz::Bereich {
            ersatz: spaltenersatz,
            ..
        } = &spaltenbereich
        else {
            panic!("ein Bereich");
        };

        // Der Textspeicher allein, ohne Flaeche: so ist die Messung unter
        // `libtest` entstanden, wo sich eine `NSTextView` nicht beschreiben
        // liess, ein nackter Speicher aber schon (Kopf dieser Probe).
        let (im_speicher, ganz_im_speicher) = {
            let speicher = objc2_app_kit::NSTextStorage::new();
            speicher.replaceCharactersInRange_withString(
                NSRange::new(0, 0),
                &NSString::from_str(&text),
            );
            let start = Instant::now();
            if let Einsatz::Bereich { bereich, ersatz } = &einsatz {
                speicher.replaceCharactersInRange_withString(*bereich, &NSString::from_str(ersatz));
            }
            let im_speicher = start.elapsed();
            let start = Instant::now();
            speicher.replaceCharactersInRange_withString(
                NSRange::new(0, speicher.length()),
                &NSString::from_str(&neu.text),
            );
            (im_speicher, start.elapsed())
        };

        println!("--- seit 261019 ---");
        println!("Bereich und NSString dafuer   {:8.2} ms", ms(bereich));
        println!("Vergleich der Sicht           {:8.2} ms", ms(verglichen));
        println!("Bereich im Textspeicher       {:8.2} ms", ms(im_speicher));
        println!(
            "ganzer Text im Textspeicher   {:8.2} ms",
            ms(ganz_im_speicher)
        );
        println!(
            "Zellübernahme, Rechenweg:     {:8.2} ms",
            ms(gerechnet + umkehrpunkt + bereich + verglichen + nachgezogen + im_speicher)
        );
        println!(
            "Spalte einfuegen, Rechenweg:  {:8.2} ms  (Bereich {} Bytes)",
            ms(spalte_eingefuegt + spalte_nachgezogen + verglichen),
            spaltenersatz.len()
        );
        assert_eq!(punkt.angewandt_auf(&neu.text), text);
        assert!(fuer_die_flaeche.length() > 0);
        assert!(spalte.text.len() > neu.text.len());
    }

    /// Wie lange die Tabelle braucht, um die Spalten einer Datei mit
    /// `trenntext::HOECHSTENS_SPALTEN` Spalten einzurichten, und wie lange
    /// ein Nachzug derselben Art mit geaendertem Stand braucht (E9); die
    /// Grundlage fuer die Zahl der Spalten.
    ///
    /// `cargo test --release -p krk-ui -- --ignored --nocapture messung_der_breitesten_tabelle`
    fn messung_der_breitesten_tabelle(mtm: MainThreadMarker) {
        use std::time::Instant;
        let spalten = trenntext::HOECHSTENS_SPALTEN;
        let zeile: String = (0..spalten)
            .map(|feld| format!("w{feld}"))
            .collect::<Vec<_>>()
            .join(",");
        let text: String = std::iter::repeat_n(format!("{zeile}\n"), 1000).collect();
        let eintraege = Eintragsansicht::bauen(mtm, probenrahmen());
        let start = Instant::now();
        eintraege.zeilen_zeigen(csv_sicht(&text, 1));
        let eingerichtet = start.elapsed();
        let mut zweiter = text.clone();
        zweiter.replace_range(0..2, "xx");
        let start = Instant::now();
        eintraege.zeilen_zeigen(csv_sicht(&zweiter, 2));
        let nachgezogen = start.elapsed();
        assert_eq!(
            usize::try_from(eintraege.tabelle().numberOfColumns()).ok(),
            Some(spalten + 1)
        );
        println!(
            "{spalten} Spalten, 1000 Zeilen: einrichten {:.2} ms, nachziehen {:.2} ms",
            eingerichtet.as_secs_f64() * 1000.0,
            nachgezogen.as_secs_f64() * 1000.0
        );
    }

    // ------------------------------------------------------------------
    // Die Rechteckauswahl, Kopieren und Einfuegen (Schritt 4 des Plans der
    // CSV-Tabelle) und die Befehle allein der Tabelle (Schritt 5)
    // ------------------------------------------------------------------

    /// Das Feld der gebauten Zelle in AppKits Spalte `spalte` und Zeile
    /// `zeile`, ob es als gewaehlt gefaerbt ist.
    fn als_gewaehlt_gefaerbt(
        eintraege: &Eintragsansicht,
        spalte: objc2_foundation::NSInteger,
        zeile: objc2_foundation::NSInteger,
    ) -> bool {
        eintraege
            .tabelle()
            .viewAtColumn_row_makeIfNecessary(spalte, zeile, true)
            .and_then(|zelle| zelle.downcast::<objc2_app_kit::NSTableCellView>().ok())
            .and_then(|zelle| unsafe { zelle.textField() })
            .is_some_and(|feld| feld.drawsBackground())
    }

    /// Ein Klick auf den Kopf waehlt die Spalte, mit der Umschalttaste bis zu
    /// ihr, ein Klick auf die Nummer die Zeile, und der Kopf der Nummernspalte
    /// jede Zelle (E10). Die Spaltennummer von AppKit geht dabei durch die
    /// Umrechnung: die Tabellenspalte 2 zeigt das Feld B. Gewaehlte Zellen
    /// zeigen sich ueber ihren Hintergrund, und nur sie.
    fn ein_klick_auf_den_kopf_waehlt_die_spalte_und_auf_die_nummer_die_zeile(
        mtm: MainThreadMarker,
    ) {
        use eintragsansicht::{
            Klickort, Tabellenmass, Zellauswahl, Ziehart, klick_waehlen, klickort,
        };
        let mass = Tabellenmass {
            zeilen: 4,
            spalten: 3,
        };
        let bereich = |auswahl: Option<Zellauswahl>| auswahl.map(Zellauswahl::bereich);
        let (spalte, ziehart) = klick_waehlen(None, Klickort::Kopf { feld: 1 }, false, mass);
        assert_eq!(
            bereich(spalte),
            Some(Zellbereich {
                zeilen: 0..4,
                spalten: 1..2
            })
        );
        assert_eq!(ziehart, Ziehart::Keine);
        let (bis, _) = klick_waehlen(spalte, Klickort::Kopf { feld: 2 }, true, mass);
        assert_eq!(
            bereich(bis),
            Some(Zellbereich {
                zeilen: 0..4,
                spalten: 1..3
            }),
            "mit der Umschalttaste bis zur Spalte"
        );
        let (zeile, ziehart) = klick_waehlen(bis, Klickort::Nummer { zeile: 2 }, false, mass);
        assert_eq!(
            bereich(zeile),
            Some(Zellbereich {
                zeilen: 2..3,
                spalten: 0..3
            })
        );
        assert_eq!(ziehart, Ziehart::Zeilen, "ein Ziehen danach nimmt Zeilen");
        let (zeilen, _) = klick_waehlen(zeile, Klickort::Nummer { zeile: 0 }, true, mass);
        assert_eq!(
            bereich(zeilen),
            Some(Zellbereich {
                zeilen: 0..3,
                spalten: 0..3
            })
        );
        assert_eq!(
            klick_waehlen(
                None,
                Klickort::Zelle { zeile: 0, feld: 0 },
                false,
                Tabellenmass {
                    zeilen: 0,
                    spalten: 1
                }
            )
            .0,
            None,
            "eine Tabelle ohne Zeilen hat keine Auswahl"
        );

        let zeilen_der_csv = Zeilen::from(csv_sicht(CSV, 1));
        assert_eq!(
            klickort(&zeilen_der_csv, 1, 2),
            Some(Klickort::Zelle { zeile: 1, feld: 1 }),
            "die Tabellenspalte 2 zeigt das Feld B"
        );
        assert_eq!(
            klickort(&zeilen_der_csv, 3, 0),
            Some(Klickort::Nummer { zeile: 3 })
        );
        assert_eq!(klickort(&zeilen_der_csv, -1, 1), None);
        assert_eq!(klickort(&zeilen_der_csv, 0, 4), None);
        assert_eq!(
            klickort(
                &Zeilen::from(eintragsansicht::geheimniszeilen(GEHEIMNISSE)),
                0,
                0
            ),
            None,
            "allein die Tabelle einer CSV traegt eine Zellauswahl"
        );

        let eintraege = Eintragsansicht::bauen(mtm, probenrahmen());
        eintraege.zeilen_zeigen(csv_sicht(CSV, 1));
        assert_eq!(
            eintraege.gewaehlter_bereich(),
            Some(Zellbereich::zelle(0, 0)),
            "nach dem Oeffnen ist A1 gewaehlt"
        );
        eintraege.kopf_angeklickt(2, false);
        assert_eq!(
            eintraege.gewaehlter_bereich(),
            Some(Zellbereich {
                zeilen: 0..4,
                spalten: 1..2
            }),
            "der Kopf der Tabellenspalte 2 waehlt die Spalte B"
        );
        assert!(als_gewaehlt_gefaerbt(&eintraege, 2, 3));
        assert!(!als_gewaehlt_gefaerbt(&eintraege, 1, 0));
        assert!(!als_gewaehlt_gefaerbt(&eintraege, 0, 0), "die Nummer nie");
        eintraege.klick(Some(Klickort::Nummer { zeile: 1 }), false);
        assert_eq!(
            eintraege.gewaehlter_bereich(),
            Some(Zellbereich {
                zeilen: 1..2,
                spalten: 0..3
            })
        );
        assert!(als_gewaehlt_gefaerbt(&eintraege, 1, 1));
        assert!(!als_gewaehlt_gefaerbt(&eintraege, 2, 3));
        assert_eq!(eintraege.gewaehlte_stelle(), Some(1));
        eintraege.kopf_angeklickt(0, false);
        assert_eq!(
            eintraege.gewaehlter_bereich(),
            Some(Zellbereich {
                zeilen: 0..4,
                spalten: 0..3
            }),
            "der Kopf der Nummernspalte waehlt jede Zelle"
        );
        assert!(
            eintraege.alles_waehlen(),
            "cmd+a beantwortet die Tabelle einer CSV"
        );
    }

    /// `cmd+c` legt den gewaehlten Bereich als TSV ab: Zeilen durch `\n`,
    /// Zellen durch Tabulator, jede Zelle mit Tabulator als Trennzeichen
    /// kodiert; eine Zelle hinter dem Satzende ist leer (E11). Geschrieben
    /// wird ueber die eine Huelle an eine eigene Ablage.
    fn cmd_c_legt_den_bereich_als_tsv_ab(mtm: MainThreadMarker) {
        let eintraege = Eintragsansicht::bauen(mtm, probenrahmen());
        let stand = "Name;Wert;Notiz\nA;1,5;\"mit\ttab\"\nB;2\n";
        eintraege.zeilen_zeigen(csv_sicht(stand, 1));
        eintraege.klick(
            Some(eintragsansicht::Klickort::Zelle { zeile: 1, feld: 0 }),
            false,
        );
        eintraege.klick(
            Some(eintragsansicht::Klickort::Zelle { zeile: 2, feld: 2 }),
            true,
        );
        let tsv = eintraege
            .gewaehlter_text()
            .expect("ein Bereich ist gewaehlt");
        assert_eq!(tsv, "A\t1,5\t\"mit\ttab\"\nB\t2\t");
        let ablage = super::super::zwischenablage::proben::probenablage();
        assert!(super::super::zwischenablage::text_auf_ablage_schreiben(
            &ablage, &tsv
        ));
        assert_eq!(
            super::super::zwischenablage::nur_text_lesen_aus(&ablage).as_deref(),
            Some(tsv.as_str())
        );
        eintraege.klick(
            Some(eintragsansicht::Klickort::Zelle { zeile: 0, feld: 1 }),
            false,
        );
        assert_eq!(
            eintraege.gewaehlter_text().as_deref(),
            Some("Wert"),
            "eine einzelne Zelle ist ihr blosser Wert"
        );
        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let ansicht = datei("krk-ui/src/appkit/eintragsansicht.rs");
        assert!(
            rumpf(&ansicht, "kopieren").contains(concat!("zwischenablage::text_", "schreiben("))
        );
        assert!(rumpf(&ansicht, "gewaehlter_text").contains(concat!("bereich_als_", "tsv(")));
    }

    /// `cmd+v` setzt einen TSV-Block ab der oberen linken Zelle der Auswahl
    /// ein, haengt Zeilen an und fuellt Saetze auf, wo er ueber das Ende
    /// reicht, und ist **eine** Handlung: der eine Umkehrpunkt nimmt sie ganz
    /// zurueck (E12, E15). Die Auswahl danach ist der eingesetzte Bereich.
    #[test]
    fn cmd_v_setzt_einen_tsv_block_ab_der_zelle_und_ein_cmd_z_nimmt_ihn_ganz_zurueck() {
        let stand = "a;b;c\nd;e;f\n";
        let sicht = csv_sicht(stand, 1);
        let auswahl = Zellbereich::zelle(1, 1);
        let einfuegen = |text: &str| {
            tabellenhandlung_rechnen(
                stand,
                sicht.index(),
                &Tabellenhandlung::Einfuegen(text.to_owned()),
                Some(&auswahl),
            )
        };
        let (meldung, neu) = einfuegen("x\ty\tz\n1\t2\t3\n");
        assert_eq!(
            meldung,
            Editormeldung::Trenntext(Trenntextantwort::BereichEingefuegt {
                zeilen: 2,
                spalten: 3
            })
        );
        let neu = neu.expect("der Block steht");
        assert_eq!(
            neu.text, "a;b;c\nd;x;y;z\n;1;2;3\n",
            "ueberschrieben ab B2, aufgefuellt und angehaengt"
        );
        assert_eq!(
            neu.auswahl,
            Zellbereich {
                zeilen: 1..3,
                spalten: 1..4
            }
        );
        let punkt = Umkehrpunkt::zwischen(stand, &neu.text, NSRange::new(0, 0));
        assert_eq!(
            punkt.angewandt_auf(&neu.text),
            stand,
            "ein Umkehrpunkt, ein cmd+z, der ganze Block"
        );
        assert_eq!(
            einfuegen("e").0,
            Editormeldung::Trenntext(Trenntextantwort::NichtsGeaendert),
            "derselbe Wert ist kein Umbau"
        );
        assert_eq!(
            einfuegen("").0,
            Editormeldung::Trenntext(Trenntextantwort::AblageOhneText)
        );
        assert_eq!(
            einfuegen("\n").1.map(|neu| neu.text).as_deref(),
            Some("a;b;c\nd;;f\n"),
            "eine leere Zeile leert die Zelle"
        );
        let (_, ohne_zeilen) = tabellenhandlung_rechnen(
            "",
            csv_sicht("", 2).index(),
            &Tabellenhandlung::Einfuegen("p\tq".to_owned()),
            None,
        );
        assert_eq!(
            ohne_zeilen.map(|neu| neu.text).as_deref(),
            Some("p,q\n"),
            "in eine leere Datei ab A1"
        );
        let breit = vec!["w"; trenntext::HOECHSTENS_SPALTEN].join("\t");
        assert_eq!(
            einfuegen(&breit),
            (
                Editormeldung::Trenntext(Trenntextantwort::ZuBreit(
                    trenntext::HOECHSTENS_SPALTEN + 1
                )),
                None
            ),
            "ab B ruecken die Werte ueber die Spaltengrenze"
        );

        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let quelle = datei("krk-ui/src/appkit/editor.rs");
        let ausfuehren = rumpf(&quelle, "tabellenhandlung_ausfuehren");
        assert!(ausfuehren.contains(concat!("tabellenhandlung_", "rechnen(")));
        assert!(ausfuehren.contains(concat!("self.trenntext_", "umbauen(")));
        assert!(rumpf(&quelle, "trenntext_umbauen").contains(concat!("self.umbau_", "anwenden(")));
        let ansicht = datei("krk-ui/src/appkit/eintragsansicht.rs");
        assert!(
            rumpf(&ansicht, "einfuegen").contains(concat!("zwischenablage::nur_text_", "lesen()"))
        );
    }

    /// Loeschen nimmt die Zeilen der Auswahl, Verschieben bewegt sie als
    /// Block, und die Auswahl wandert mit (E13); jede Spalte der Auswahl
    /// bleibt dabei, wie sie war.
    #[test]
    fn loeschen_nimmt_die_zeilen_der_auswahl_und_verschieben_bewegt_sie_als_block() {
        let stand = "a;1\nb;2\nc;3\nd;4\n";
        let sicht = csv_sicht(stand, 1);
        let bloeck = Zellbereich {
            zeilen: 1..3,
            spalten: 1..2,
        };
        let antwort = |antwort| Editormeldung::Eintrag(Eintragsart::Trenntext, antwort);
        let (meldung, neu) =
            trenntext_handlung_rechnen(stand, sicht.index(), Handlung::Loeschen, Some(&bloeck));
        assert_eq!(meldung, antwort(Eintragsantwort::Geloescht));
        let neu = neu.expect("geloescht");
        assert_eq!(neu.text, "a;1\nd;4\n", "beide Zeilen der Auswahl");
        assert_eq!(
            neu.auswahl.zeilen.start, 1,
            "gewaehlt ist die nachrueckende"
        );
        let (meldung, neu) = trenntext_handlung_rechnen(
            stand,
            sicht.index(),
            Handlung::Verschieben(Richtung::Runter),
            Some(&bloeck),
        );
        assert_eq!(meldung, antwort(Eintragsantwort::Verschoben));
        let neu = neu.expect("verschoben");
        assert_eq!(neu.text, "a;1\nd;4\nb;2\nc;3\n", "als Block um eine Stelle");
        assert_eq!(
            neu.auswahl,
            Zellbereich {
                zeilen: 2..4,
                spalten: 1..2
            },
            "die Auswahl wandert mit"
        );
        let (meldung, _) = trenntext_handlung_rechnen(
            stand,
            sicht.index(),
            Handlung::Verschieben(Richtung::Runter),
            Some(&Zellbereich {
                zeilen: 2..4,
                spalten: 0..1,
            }),
        );
        assert_eq!(meldung, antwort(Eintragsantwort::SchonUnten));
        assert_eq!(
            trenntext_handlung_rechnen(
                stand,
                sicht.index(),
                Handlung::Loeschen,
                Some(&Zellbereich::zelle(4, 0))
            ),
            (antwort(Eintragsantwort::KeinEintragGewaehlt), None),
            "ein Bereich hinter der letzten Zeile zaehlt wie keiner"
        );

        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let quelle = datei("krk-ui/src/appkit/editor.rs");
        assert!(
            rumpf(&quelle, "handlung_ausfuehren")
                .contains(concat!(".eintraege.gewaehlter_", "bereich()"))
        );
    }

    /// Die uebrigen Arten behalten ihre Zeilenauswahl: sie heben die Zeile
    /// hervor wie vorher, waehlen ueber AppKits Zeilenauswahl und tragen keine
    /// Zellauswahl; allein die Tabelle einer CSV schaltet die Hervorhebung ab
    /// und waehlt ein Rechteck (E10).
    fn die_uebrigen_arten_behalten_ihre_zeilenauswahl(mtm: MainThreadMarker) {
        use objc2_app_kit::NSTableViewSelectionHighlightStyle as Hervorhebung;
        let eintraege = Eintragsansicht::bauen(mtm, probenrahmen());
        let tabelle = eintraege.tabelle();
        let zeilenweise = |eintraege: &Eintragsansicht, art: Eintragsart| {
            let tabelle = eintraege.tabelle();
            assert_eq!(eintraege.art(), art);
            assert_eq!(
                tabelle.selectionHighlightStyle(),
                Hervorhebung::Regular,
                "{art:?}"
            );
            assert!(!tabelle.allowsMultipleSelection(), "{art:?}");
            assert_eq!(eintraege.zellauswahl(), None, "{art:?}");
            assert_eq!(eintraege.gewaehlter_bereich(), None, "{art:?}");
            eintraege.auswahl_setzen(Some(1));
            assert_eq!(tabelle.selectedRow(), 1, "{art:?} waehlt ueber AppKit");
            assert_eq!(eintraege.gewaehlte_stelle(), Some(1), "{art:?}");
            assert!(!eintraege.alles_waehlen(), "{art:?}: cmd+a geht an AppKit");
        };
        eintraege.zeilen_zeigen(eintragsansicht::geheimniszeilen(FRUEHERES_FORMAT));
        zeilenweise(&eintraege, Eintragsart::Geheimnisse);
        eintraege.zeilen_zeigen(csv_sicht(CSV, 1));
        assert_eq!(tabelle.selectionHighlightStyle(), Hervorhebung::None);
        assert_eq!(
            eintraege.gewaehlter_bereich(),
            Some(Zellbereich::zelle(0, 0))
        );
        eintraege.auswahl_setzen(Some(2));
        assert_eq!(
            eintraege.gewaehlter_bereich(),
            Some(Zellbereich::zelle(2, 0)),
            "in der Tabelle einer CSV die Zelle der Zeile"
        );
        eintraege.zeilen_zeigen(eintragsansicht::aufgabenzeilen(AUFGABEN));
        zeilenweise(&eintraege, Eintragsart::Aufgaben);
        eintraege.zeilen_zeigen(eintragsansicht::geheimniszeilen(GEHEIMNISSE));
        zeilenweise(&eintraege, Eintragsart::Geheimnisse);
        for art in [Eintragsart::Aufgaben, Eintragsart::Geheimnisse] {
            assert_eq!(eintragsansicht::hervorhebung(art), Hervorhebung::Regular);
        }
        assert_eq!(
            eintragsansicht::hervorhebung(Eintragsart::Trenntext),
            Hervorhebung::None
        );
    }

    /// Eine neue CSV beginnt mit Anfangsbreiten und bei A1, auch wenn die
    /// Tabelle eben eine andere zeigte und ihre Spalten gezogen waren; ein
    /// neuer Stand derselben Datei behaelt beides.
    fn eine_neue_csv_beginnt_mit_anfangsbreiten_und_bei_a1(mtm: MainThreadMarker) {
        let eintraege = Eintragsansicht::bauen(mtm, probenrahmen());
        eintraege.zeilen_zeigen(csv_sicht(CSV, 1));
        let breite = || {
            eintraege
                .tabelle()
                .tableColumns()
                .iter()
                .nth(1)
                .map(|spalte| spalte.width())
        };
        let anfang = breite().expect("die Spalte A");
        if let Some(spalte) = eintraege.tabelle().tableColumns().iter().nth(1) {
            spalte.setWidth(anfang + 77.0);
        }
        eintraege.klick(
            Some(eintragsansicht::Klickort::Zelle { zeile: 2, feld: 2 }),
            false,
        );
        let geaendert = CSV.replace("Kiwi", "Kiwis");
        eintraege.zeilen_zeigen(csv_sicht(&geaendert, 2));
        assert_eq!(
            breite(),
            Some(anfang + 77.0),
            "derselbe Datei bleibt die Breite"
        );
        assert_eq!(
            eintraege.gewaehlter_bereich(),
            Some(Zellbereich::zelle(2, 2))
        );
        eintraege.neue_datei();
        eintraege.zeilen_zeigen(csv_sicht(CSV, 3));
        assert_eq!(
            breite(),
            Some(anfang),
            "die neue Datei beginnt mit der Anfangsbreite"
        );
        assert_eq!(
            eintraege.gewaehlter_bereich(),
            Some(Zellbereich::zelle(0, 0))
        );
        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let quelle = datei("krk-ui/src/appkit/editor.rs");
        assert!(
            rumpf(&quelle, "trenntext_vorbereiten")
                .contains(concat!(".eintraege.neue_", "datei()"))
        );
    }

    /// Die Pfeile und `return` sind die Tabellentasten, ohne Befehls-, Wahl-
    /// und Steuerungstaste; mit der Umschalttaste dehnt ein Pfeil das Rechteck
    /// aus (E10, E16). Gefangen werden sie an der einen Stelle des Abgriffs.
    fn die_pfeile_bewegen_die_auswahl_und_return_oeffnet_ihre_zelle(mtm: MainThreadMarker) {
        use eintragsansicht::{Pfeil, Tabellentaste, tabellentaste};
        use krk_core::tasten::{Kombination, Tastendruck};
        let druck = |schreibweise: &str| -> Tastendruck {
            Kombination::lesen(schreibweise)
                .expect("eine gueltige Kombination")
                .tastendruck()
        };
        assert_eq!(
            tabellentaste(druck("down")),
            Some(Tabellentaste::Pfeil(Pfeil::Runter, false))
        );
        assert_eq!(
            tabellentaste(druck("shift+left")),
            Some(Tabellentaste::Pfeil(Pfeil::Links, true))
        );
        assert_eq!(tabellentaste(druck("return")), Some(Tabellentaste::Oeffnen));
        for anderer in [
            "cmd+down",
            "opt+up",
            "ctrl+right",
            "cmd+return",
            "shift+return",
            "a",
            "tab",
        ] {
            assert_eq!(tabellentaste(druck(anderer)), None, "{anderer}");
        }
        let eintraege = Eintragsansicht::bauen(mtm, probenrahmen());
        eintraege.zeilen_zeigen(csv_sicht(CSV, 1));
        eintraege.tabellentaste_ausfuehren(Tabellentaste::Pfeil(Pfeil::Rechts, false));
        eintraege.tabellentaste_ausfuehren(Tabellentaste::Pfeil(Pfeil::Runter, true));
        eintraege.tabellentaste_ausfuehren(Tabellentaste::Pfeil(Pfeil::Rechts, true));
        assert_eq!(
            eintraege.gewaehlter_bereich(),
            Some(Zellbereich {
                zeilen: 0..2,
                spalten: 1..3
            })
        );
        eintraege.tabellentaste_ausfuehren(Tabellentaste::Pfeil(Pfeil::Hoch, false));
        assert_eq!(
            eintraege.gewaehlter_bereich(),
            Some(Zellbereich::zelle(0, 2))
        );
        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let anwendung = datei("krk-ui/src/appkit/anwendung.rs");
        assert!(
            rumpf(&anwendung, "tastendruck_fangen")
                .contains(concat!("self.tabellentaste_", "fangen(druck)"))
        );
        let quelle = datei("krk-ui/src/appkit/editor.rs");
        assert!(rumpf(&quelle, "tabellentaste_fangen").contains(concat!("std::ptr::", "eq(")));
    }

    /// „Trennzeichen wechseln“ geht reihum Komma, Semikolon, Tabulator und
    /// aendert kein Byte: es wechselt allein die Deutung, und die Sicht im
    /// alten Dialekt faellt (E2).
    #[test]
    fn trennzeichen_wechseln_aendert_kein_byte_und_geht_reihum() {
        let stand = "a,b;c\td\n";
        let mut lage = Trenntextlage {
            dialekt: trenntext::dialekt_erkennen(trenntext::Art::Csv, stand),
            sicht: None,
            verweigert: false,
        };
        let generation = Cell::new(0);
        let anfang = lage.dialekt.trennzeichen;
        assert_eq!(anfang, trenntext::Trennzeichen::Komma);
        let erste = trenntextsicht_fuer(stand, &mut lage, &generation);
        assert_eq!(erste.werte(0), ["a", "b;c\td"]);
        let mut gesehen = Vec::new();
        for _ in 0..3 {
            let dialekt = lage.trennzeichen_weiter();
            assert!(lage.sicht.is_none(), "die Sicht im alten Dialekt faellt");
            assert_eq!(dialekt.herkunft, trenntext::Herkunft::Gewechselt);
            gesehen.push(dialekt.trennzeichen);
            let sicht = trenntextsicht_fuer(stand, &mut lage, &generation);
            assert_eq!(sicht.text(), stand, "kein Byte geaendert");
        }
        assert_eq!(
            gesehen,
            [
                trenntext::Trennzeichen::Semikolon,
                trenntext::Trennzeichen::Tabulator,
                trenntext::Trennzeichen::Komma
            ],
            "reihum und zurueck zum Anfang"
        );
        assert_eq!(
            Editormeldung::Trenntext(Trenntextantwort::TrennzeichenFest).text(),
            "eine TSV-Datei trennt fest mit dem Tabulator"
        );

        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let quelle = datei("krk-ui/src/appkit/editor.rs");
        let wechseln = rumpf(&quelle, "trennzeichen_wechseln");
        for nadel in [
            concat!(".bear", "beiten("),
            concat!("umbau_", "anwenden("),
            concat!("stand_", "einsetzen("),
        ] {
            assert!(!wechseln.contains(nadel), "der Wechsel ruft {nadel}");
        }
        assert!(wechseln.contains(concat!("self.tabellenform_", "pruefen()")));
        assert!(wechseln.contains(concat!(".eintraege.neue_", "datei()")));
    }

    /// „Zeile darüber einfügen“ fuegt so viele leere Zeilen ueber der Auswahl
    /// ein, wie sie umfasst, „Spalte links einfügen“ eine leere Spalte links
    /// von ihr, „Spalte anhängen“ hinter der letzten, „Spalten löschen“ die
    /// Spalten der Auswahl bis auf die letzte (E7, E14).
    #[test]
    fn zeile_darueber_und_spalte_links_entstehen_an_der_auswahl() {
        let stand = "a;b;c\nd;e\n";
        let sicht = csv_sicht(stand, 1);
        let rechnen = |handlung: Tabellenhandlung, auswahl: Zellbereich| {
            tabellenhandlung_rechnen(stand, sicht.index(), &handlung, Some(&auswahl))
        };
        let zwei_zeilen = Zellbereich {
            zeilen: 0..2,
            spalten: 1..2,
        };
        let (meldung, neu) = rechnen(Tabellenhandlung::ZeilenDarueber, zwei_zeilen.clone());
        assert_eq!(
            meldung,
            Editormeldung::Trenntext(Trenntextantwort::ZeilenEingefuegt(2))
        );
        let neu = neu.expect("zwei Zeilen");
        assert_eq!(neu.text, ";;\n;;\na;b;c\nd;e\n");
        assert_eq!(
            neu.auswahl, zwei_zeilen,
            "die neuen Zeilen in den Spalten davor"
        );

        let (meldung, neu) = rechnen(Tabellenhandlung::SpalteLinks, Zellbereich::zelle(1, 1));
        assert_eq!(
            meldung,
            Editormeldung::Trenntext(Trenntextantwort::SpalteEingefuegt)
        );
        let neu = neu.expect("eine Spalte");
        assert_eq!(
            neu.text, "a;;b;c\nd;;e\n",
            "links von B, in jedem langen Satz"
        );
        assert_eq!(neu.auswahl.spalten, 1..2, "gewaehlt ist die neue Spalte");

        let (meldung, neu) = rechnen(Tabellenhandlung::SpalteAnhaengen, Zellbereich::zelle(0, 0));
        assert_eq!(
            meldung,
            Editormeldung::Trenntext(Trenntextantwort::SpalteAngehaengt)
        );
        assert_eq!(
            neu.map(|neu| neu.text).as_deref(),
            Some("a;b;c;\nd;e\n"),
            "der laengste Satz bekommt das Trennzeichen, der kuerzere bleibt"
        );

        let (meldung, neu) = rechnen(
            Tabellenhandlung::SpaltenLoeschen,
            Zellbereich {
                zeilen: 0..1,
                spalten: 0..2,
            },
        );
        assert_eq!(
            meldung,
            Editormeldung::Trenntext(Trenntextantwort::SpaltenGeloescht(2))
        );
        assert_eq!(neu.map(|neu| neu.text).as_deref(), Some("c\n\n"));
        assert_eq!(
            rechnen(
                Tabellenhandlung::SpaltenLoeschen,
                Zellbereich {
                    zeilen: 0..1,
                    spalten: 0..3
                }
            ),
            (
                Editormeldung::Trenntext(Trenntextantwort::LetzteSpalte),
                None
            ),
            "die letzte Spalte bleibt"
        );
        let breit = format!("{}\n", ",".repeat(trenntext::HOECHSTENS_SPALTEN - 1));
        assert_eq!(
            tabellenhandlung_rechnen(
                &breit,
                csv_sicht(&breit, 2).index(),
                &Tabellenhandlung::SpalteAnhaengen,
                None
            ),
            (
                Editormeldung::Trenntext(Trenntextantwort::ZuBreit(
                    trenntext::HOECHSTENS_SPALTEN + 1
                )),
                None
            )
        );
        assert_eq!(
            tabellenhandlung_rechnen(
                "a,\"b\n",
                csv_sicht("a,\"b\n", 3).index(),
                &Tabellenhandlung::SpalteLinks,
                None
            ),
            (
                Editormeldung::TabellenformVerweigert(Verweigerung::Unterminiert { zeile: 1 }),
                None
            )
        );
        assert_eq!(
            Editormeldung::Trenntext(Trenntextantwort::ZeilenEingefuegt(2)).text(),
            "2 Zeilen eingefügt; cmd+z nimmt sie zurück"
        );
    }

    // ------------------------------------------------------------------
    // Die Schaltflaechenreihe vor dem Text einer Protokolldatei (Schritt 6
    // des Plans `261111-2248-plan-protokolldatei-traegt-kopieren-singlestrip-format.md`)
    // ------------------------------------------------------------------

    /// Mit Reihe ist die Textrolle um [`KNOPFZEILE`] niedriger, und die Reihe
    /// liegt genau darueber bis an den oberen Rand der Flaeche; ohne Reihe
    /// fuellt die Textrolle die Flaeche. Die Reihe hat in beiden Faellen
    /// denselben Rahmen.
    #[test]
    fn mit_reihe_gibt_die_textrolle_eine_knopfzeile_ab_und_ohne_fuellt_sie_die_flaeche() {
        for flaeche in [
            NSRect::new(NSPoint::ZERO, NSSize::new(460.0, 372.0)),
            NSRect::new(NSPoint::new(3.0, 7.0), NSSize::new(900.0, 55.5)),
        ] {
            let oben = flaeche.origin.y + flaeche.size.height;

            let (text, reihe) = protokollrahmen(flaeche, true);
            assert_eq!(text.origin, flaeche.origin);
            assert_eq!(text.size.width, flaeche.size.width);
            assert_eq!(text.size.height, flaeche.size.height - KNOPFZEILE);
            assert_eq!(reihe.origin.x, flaeche.origin.x);
            assert_eq!(
                reihe.origin.y,
                text.origin.y + text.size.height,
                "die Reihe liegt unmittelbar ueber der Textrolle"
            );
            assert_eq!(reihe.size, NSSize::new(flaeche.size.width, KNOPFZEILE));
            assert_eq!(reihe.origin.y + reihe.size.height, oben);

            let (text_ohne, reihe_ohne) = protokollrahmen(flaeche, false);
            assert_eq!(text_ohne, flaeche, "ohne Reihe fuellt die Textrolle");
            assert_eq!(
                reihe_ohne, reihe,
                "die ausgeblendete Reihe behaelt ihren Ort"
            );
        }

        // Eine Flaeche, die niedriger ist als die Reihe: keine negative Hoehe.
        let flach = NSRect::new(NSPoint::ZERO, NSSize::new(200.0, 10.0));
        let (text, reihe) = protokollrahmen(flach, true);
        assert_eq!(text.size.height, 0.0);
        assert_eq!(reihe.origin.y, 0.0);
    }

    /// Die Nachfuehrung der Reihe steht in `flaeche_waehlen`, vor der Frage
    /// nach dem Tausch, und hat keinen zweiten Rufer; eine `Knopfzeile` baut
    /// der Editor an genau einer Stelle, und die Quicknote nimmt ihren Rahmen
    /// aus dem Flaechenrahmen.
    ///
    /// **Was diese Probe nicht sieht:** einen Weg, der Form oder Datei
    /// wechselt, ohne `flaeche_waehlen` zu rufen; dessen Rufer haelt
    /// `getauscht_wird_allein_bei_einem_wechsel_von_datei_oder_ansicht`, und
    /// einen neuen, der dort fehlen muesste, haelt keine.
    #[test]
    fn die_reihe_des_protokolls_wird_in_flaeche_waehlen_nachgefuehrt_und_an_einer_stelle_gebaut() {
        use super::super::anwendung::quelltextproben::{datei, rumpf};
        let quelle = datei("krk-ui/src/appkit/editor.rs");
        let (code, _) = quelle
            .split_once(concat!("#[cfg(test)]\nmod ", "tests {"))
            .expect("das Pruefmodul steht am Fuss der Datei");
        let zeilen = |nadel: &str| {
            code.lines()
                .filter(|zeile| !zeile.trim_start().starts_with("//"))
                .filter(|zeile| zeile.contains(nadel))
                .count()
        };

        let nachfuehren = concat!("self.protokollknoepfe_", "nachfuehren()");
        let waehlen = rumpf(&quelle, "flaeche_waehlen");
        let ruf = waehlen
            .find(nachfuehren)
            .expect("flaeche_waehlen fuehrt die Reihe nicht nach");
        let planen = waehlen
            .find(concat!("self.tausch_", "planen()"))
            .expect("flaeche_waehlen plant keinen Tausch");
        assert!(
            ruf < planen,
            "die Reihe wird erst hinter der Frage nach dem Tausch nachgefuehrt"
        );
        assert_eq!(zeilen(nachfuehren), 1, "ein zweiter Rufer der Nachfuehrung");

        let bau = concat!("Knopfzeile::", "bauen(");
        assert_eq!(zeilen(bau), 1, "der Editor baut eine zweite Knopfzeile");
        assert!(rumpf(&quelle, "protokollknoepfe").contains(bau));
        assert_eq!(
            zeilen(concat!("self.protokoll", "knoepfe()")),
            1,
            "die Reihe wird ausserhalb der Nachfuehrung gebaut"
        );
        let nachfuehrung = rumpf(&quelle, "protokollknoepfe_nachfuehren");
        assert!(nachfuehrung.contains(concat!("self.protokoll", "knoepfe()")));
        assert!(
            nachfuehrung.contains(concat!(
                "zulaessigkeit::protokolltext(self.form(), ",
                "self.haelt_protokolldatei())"
            )),
            "die Sichtbarkeit fragt nicht die eine Regel"
        );
        assert!(nachfuehrung.contains(concat!("protokoll", "rahmen(")));

        let quicknote = rumpf(&quelle, "quicknote_bauen");
        assert!(
            quicknote.contains(concat!(
                "Quicknote::bauen(self.mtm(), ",
                "self.flaechenrahmen())"
            )),
            "die Quicknote nimmt ihren Rahmen nicht aus dem Flaechenrahmen"
        );
        assert!(!quicknote.contains(concat!("textrolle", ".frame()")));
    }

    /// Der Editorbereich zeigt die Reihe genau vor dem Text einer
    /// Protokolldatei: nach dem Laden eines Protokolls steht sie sichtbar mit
    /// drei Schaltflaechen ueber der verkuerzten Textrolle, vor einer anderen
    /// Textdatei, in der Quicknote, in der Tabelle einer CSV aus `minutes/`
    /// und ohne Datei nicht, und in der Rohansicht jener CSV wieder.
    ///
    /// **Der Wechsel Protokoll, andere Textdatei, Protokoll tauscht keine
    /// Flaeche**; dass die Reihe ihm trotzdem folgt, ist der Grund, aus dem
    /// die Nachfuehrung vor der leeren Schrittliste steht. Eine Quicknote, die
    /// ueber einem Protokoll entsteht, nimmt die ganze Flaeche.
    ///
    /// Geladen wird ueber den Arbeitsfaden des Modells; die Probe holt seine
    /// Meldung selbst ab, weil hier keine Laufschleife den Takt faehrt. Das
    /// Fenster fehlt, den Fokus holt ein Klick hier also nicht.
    fn die_reihe_des_protokolls_folgt_datei_und_form(mtm: MainThreadMarker) {
        use crate::fenstermodell::Randrueckkehr;
        use crate::kommandos::fokus::Fokus;

        let ordner = crate::pruefordner::Pruefordner::neu("editor-protokollknoepfe");
        let zuhause = ordner.ordner("zuhause");
        let heim = heimordner::Heimordner::im_benutzerverzeichnis(&zuhause);
        let notizordner = heim.geschrieben().to_path_buf();
        let minutes = notizordner.join(heimordner::PROTOKOLLORDNER);
        std::fs::create_dir_all(&minutes).expect("minutes/");
        let protokoll = minutes.join("treffen.md");
        let liste = minutes.join("liste.csv");
        let brief = notizordner.join("brief.md");
        std::fs::write(&protokoll, "# Treffen\n\nText\n").expect("treffen.md");
        std::fs::write(&liste, "a,b\n1,2\n").expect("liste.csv");
        std::fs::write(&brief, "# Brief\n").expect("brief.md");

        let griff = heimgriff::ungelesen();
        heimgriff::ersetzen(&griff, heimgriff::Notizlage::gilt(heim));
        let editor =
            Editorbereich::bauen(mtm, griff, Rc::new(RefCell::new(Schluesselmerker::neu())));
        let gemeldet: Rc<RefCell<Vec<Kommando>>> = Rc::new(RefCell::new(Vec::new()));
        let senke = Rc::clone(&gemeldet);
        editor.kommandomelder_setzen(Box::new(move |kommando| senke.borrow_mut().push(kommando)));

        let oeffnen = |pfad: &Path| {
            editor.datei_oeffnen(pfad, Oeffnungsherkunft::Befehl);
            for _ in 0..5000 {
                editor.einziehen();
                let modell = editor.ivars().modell.borrow();
                if !modell.laedt_noch() && modell.haelt_bereits(pfad) {
                    return;
                }
                drop(modell);
                std::thread::sleep(Duration::from_millis(1));
            }
            panic!("{} ist nach fuenf Sekunden nicht geladen", pfad.display());
        };
        // Die Lage der Reihe gegen die reine Rahmenrechnung: mit Reihe steht
        // sie sichtbar mit drei Schaltflaechen ueber der verkuerzten
        // Textrolle, ohne ist sie ausgeblendet oder nie gebaut, und die
        // Textrolle fuellt die Flaeche.
        let pruefen = |erwartet: bool, wann: &str| {
            let flaeche = editor.flaechenrahmen();
            let (textrahmen, reihenrahmen) = protokollrahmen(flaeche, erwartet);
            assert_eq!(editor.ivars().textrolle.frame(), textrahmen, "{wann}");
            let reihe = editor.ivars().protokollknoepfe.get();
            if erwartet {
                let reihe = reihe.unwrap_or_else(|| panic!("{wann}: die Reihe ist nicht gebaut"));
                assert!(!reihe.ansicht().isHidden(), "{wann}: ausgeblendet");
                assert_eq!(reihe.ansicht().frame(), reihenrahmen, "{wann}");
                assert_eq!(reihe.ansicht().subviews().len(), 3, "{wann}");
                assert!(
                    reihe.ansicht().isDescendantOf(&editor.ivars().bereich),
                    "{wann}: die Reihe haengt nicht im Bereich"
                );
            } else {
                assert!(
                    reihe.is_none_or(|reihe| reihe.ansicht().isHidden()),
                    "{wann}: die Reihe steht"
                );
            }
        };

        // E8: ohne Protokoll entsteht keine Reihe.
        assert!(editor.ivars().protokollknoepfe.get().is_none());
        oeffnen(&brief);
        assert_eq!(editor.form(), Editorform::Text);
        assert!(
            editor.ivars().protokollknoepfe.get().is_none(),
            "vor einer anderen Textdatei wird die Reihe nicht gebaut"
        );
        pruefen(false, "andere Datei vor dem ersten Protokoll");

        // Protokoll, andere Textdatei, Protokoll: dieselbe Flaeche, kein Tausch.
        oeffnen(&protokoll);
        assert_eq!(editor.form(), Editorform::Text);
        assert!(editor.tausch_planen().is_empty());
        pruefen(true, "Protokoll");
        oeffnen(&brief);
        assert_eq!(editor.form(), Editorform::Text);
        pruefen(false, "andere Datei nach dem Protokoll");
        oeffnen(&protokoll);
        pruefen(true, "Protokoll zum zweiten Mal");

        // Der Bereich waechst: die Reihe klebt oben, die Textrolle behaelt
        // ihren Abstand.
        editor
            .ivars()
            .bereich
            .setFrame(NSRect::new(NSPoint::ZERO, NSSize::new(640.0, 520.0)));
        pruefen(true, "nach dem Wachsen des Bereichs");

        // Ein Klick ist ein Kommando an den Melder des Bereichs.
        let knopf = editor
            .ivars()
            .protokollknoepfe
            .get()
            .expect("die Reihe steht")
            .ansicht()
            .subviews()
            .iter()
            .next()
            .expect("drei Schaltflaechen")
            .downcast::<objc2_app_kit::NSButton>()
            .expect("in der Reihe steht etwas anderes als eine Schaltflaeche");
        // SAFETY: Der Absender darf fehlen; das Ziel der Schaltflaeche ist die
        // Reihe, die der Editorbereich haelt.
        unsafe { knopf.performClick(None) };
        assert_eq!(*gemeldet.borrow(), [Kommando::QuicknoteKopieren]);

        // Die Quicknote entsteht ueber dem Protokoll und nimmt die ganze
        // Flaeche; die Reihe weicht ihr und kommt mit dem Verlassen zurueck.
        let rueckkehr = Rueckkehr {
            fokus: Fokus::Dateifenster,
            rand: Randrueckkehr::Nichts,
        };
        assert_eq!(editor.quicknote_zeigen(rueckkehr), Ok(()));
        assert_eq!(editor.form(), Editorform::Quicknote);
        pruefen(false, "Quicknote ueber dem Protokoll");
        let quicknote = editor.ivars().quicknote.get().expect("die Quicknote steht");
        assert_eq!(
            quicknote.rolle().frame(),
            editor.flaechenrahmen(),
            "die Quicknote ist um eine Reihe zu niedrig"
        );
        assert_eq!(editor.quicknote_verlassen(), Some(rueckkehr));
        pruefen(true, "nach dem Verlassen der Quicknote");

        // Eine CSV in `minutes/`: in der Tabelle keine Reihe, in der
        // Rohansicht ja (E4).
        oeffnen(&liste);
        assert!(editor.haelt_protokolldatei());
        assert_eq!(editor.form(), Editorform::Trenntext);
        pruefen(false, "Tabelle einer CSV in minutes/");
        assert_eq!(editor.ansicht_umschalten(), None);
        assert_eq!(editor.form(), Editorform::Text);
        pruefen(true, "Rohansicht der CSV in minutes/");
        assert_eq!(editor.ansicht_umschalten(), None);
        pruefen(false, "zurueck in der Tabelle");

        // Ohne Datei steht keine Reihe.
        oeffnen(&protokoll);
        pruefen(true, "Protokoll nach der CSV");
        editor.schliessen();
        pruefen(false, "nach dem Schliessen");

        // Der Faden der Quicknote und der Takt enden, bevor der Pruefordner
        // faellt.
        editor.quicknote_abschliessen();
        editor.takt_beenden();
    }
}
