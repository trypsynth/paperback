<!-- machine-translated from doc/changelog.md (source-hash: 1484ef05ce777b06; sections: c43d03e2,e4f1f136,8a420561,436e75b4,329278e6,f0374440,62e84dea,6bbe9088,19cc14d9,7ad955dc,3543aacf,4b749787,36d411fa,99db8b67,ce69b2d9,f9fbbaaa,80b572d9,2ddd81eb,4045d9a6,b99edfe2,e2f39871,0a55e308,d89c8565); please review and edit as needed -->

# Änderungsprotokoll

## Version 1.4

### Hinzugefügt

#### Bücher in mehreren Versionen
* Ein EPUB, das mehr als eine Version seines Textes enthält, etwa einen Roman und seine Übersetzung oder eine Bibel in mehreren Fassungen, wird in der Version für die eigene Sprache geöffnet. Mit `F8` und `Shift+F8` geht es zur nächsten bzw. vorherigen Version, und die Position im Text bleibt dieselbe Stelle. `Ctrl+F8` (`Cmd+F8` unter macOS) listet alle Versionen auf. Paperback merkt sich die gewählte Version, und Lesezeichen und Notizen werden in jede Version übernommen.
* Unter iOS und Android werden diese Bücher in der Sprache des Telefons geöffnet.

#### Android
* Ein neues Erscheinungsbild in den eigenen Farben von Paperback, mit einer warmen Papierseite und einer Auswahl an Serifenschriften für den Buchtext.
* Ein Schalter „Hören“ und „Lesen“ unter den Tabs ersetzt die Modus-Einträge im Menü. „Hören“ zeigt das Kapitel und einen größeren Abschnitt, mit einem Schieberegler durch das Buch.
* „Lesen“ stellt die Bilder eines Buchs dar, mit ihren Beschreibungen als Bildunterschriften.
* Ist kein Buch geöffnet, erklärt Paperback, was es kann, und bietet „Buch öffnen“ und „Beispielbuch ausprobieren“ an.

#### Mathematik
* Mit „Mathematik anzeigen als“ in der Registerkarte „Dokumente“ der Einstellungen sowie in den Einstellungen unter iOS und Android werden Formeln als AsciiMath, als einfache Worte, in Nemeth-Brailleschrift oder in Unified English Braille ausgegeben. Vorlesen spricht sie immer in Worten.
* Unter iOS und Android öffnet ein Tippen auf eine Formel oder die Aktion „Formel anzeigen“ sie separat.

#### Lesen und Auswählen
* `F6` wählt bei jedem Drücken mehr aus: das Wort, den Satz, die Zeile, den Absatz, die Seite und schließlich das gesamte Dokument. `Shift+F6` geht einen Schritt zurück, und `Ctrl+F6` liest die Auswahl vor. Unter macOS und Linux gibt es keinen Zeilenschritt.
* Werkzeuge > Auswahl exportieren speichert nur den ausgewählten Text, als reinen Text, HTML oder Markdown.
* Zeilenlänge begrenzen, auf der Registerkarte „Darstellung“ der Einstellungen, hält die Zeilen auf etwa die gewählte Anzahl an Zeichen. Bildschirmleser lesen auch die kürzeren Zeilen vor.
* Papierfarbe verwenden, in der Einstellung für die Hintergrundfarbe, sorgt für eine warme Seite, die zur Textfarbe passt.
* Bilder und Abbildungen ausblenden, auf der Registerkarte „Dokumente“ der Einstellungen sowie in den Einstellungen unter iOS und Android, entfernt Bilder und ihre Beschreibungen aus dem Text.
* Leere Zeilen aus TXT- und RTF-Dokumenten entfernen, an denselben Stellen, entfernt jede leere Zeile. Für Bücher, die Absätze nur mit einer leeren Zeile kennzeichnen, etwa die von Project Gutenberg, bleibt die Option besser ausgeschaltet.
* Unter Windows und macOS verhindert das Ausschalten von „Links im Text markieren“ auf der Registerkarte „Dokumente“ der Einstellungen, dass Bildschirmleser beim Lesen „Link“ ansagen. Zu Links kann weiterhin gesprungen werden, und sie lassen sich öffnen.

#### Vorlesen
* Unter Windows lesen SAPI-4-Synthesizer wie Microsoft Sam, Mary und Mike, TruVoice und IBM ViaVoice vor. Sobald einer installiert ist, steht SAPI 4 als eigene Engine auf der Registerkarte „Audio“ der Einstellungen zur Verfügung. Stürzt ein alter Synthesizer ab, bleibt das Buch geöffnet und das Vorlesen wird fortgesetzt.
* Unter Windows werden 32-Bit-SAPI-5-Stimmen zusammen mit den anderen unter SAPI 5 aufgelistet. Der Name jeder Stimme gibt an, ob es sich um eine 32-Bit- oder 64-Bit-Stimme handelt, und ein Kontrollkästchen blendet die 32-Bit-Stimmen aus, für die es auch eine 64-Bit-Version gibt.

#### Braille
* Englische Braillebücher werden in der Brailleschrift geöffnet, in der sie verfasst sind, EBAE oder UEB. Wenn Paperback eine falsch erkennt, lässt sich die Brailleschrift unter Ansicht > Brailleschrift auswählen.
* Fett-, Kursiv- und Unterstreichungsformatierungen in Braillebüchern werden angezeigt und bei HTML- und Markdown-Exporten beibehalten.

#### Scribe für Dokumente
* Die Statusleiste zeigt an, wie viel von einem PDF bereits konvertiert wurde.
* Speichern unter speichert in Meine Dokumente ein konvertiertes Dokument als EPUB-Buch, Word-Dokument, PDF, Webseite, Braille-Datei, DAISY-Hörbuch, MP3-Audio oder MOBI-Buch.

#### Neue Formate
* Kurzweil-1000-Bücher (`.kes`) mit ihren Lesezeichen, Links und Notizen. Ein Buch wird beim ersten Mal dort geöffnet, wo Kurzweil 1000 aufgehört hat.
* Einzelne Audiodateien im Format FLAC, Ogg, Opus, WAV, AIFF und M4A, mit den Kapiteln in Opus-, Ogg- und FLAC-Dateien.
* Braille-Dateien von Duxbury und MicroBraille (`.brl`).
* Word- und OpenDocument-Vorlagen, `.prc`-Bücher und `.htmlz` von Calibre.

#### iOS
* Das Inhaltsverzeichnis zeigt, wie weit im Buch jedes Kapitel beginnt.
* „Hören“ zeigt unter dem Schieberegler, wie weit du im Kapitel bist.

#### Allgemein
* Ein Seitenlayout, das jede Zeile in der eigenen Reihenfolge des PDFs für sich hält, ohne nach Spalten zu suchen, sodass eine Tabelle, deren Zellen über mehrere Zeilen umbrechen, jede Zelle zusammenhält. Es findet sich im Tab „Dokumente“ der Einstellungen und unter Ansicht > Seitenlayout. Die alte Einstellung, die Zeilen getrennt hielt, wird darauf übernommen. `pb --layout drawn-lines` bewirkt dasselbe.
* „Mit Zeichenkodierung erneut öffnen“ im Menü „Ansicht“ sowie unter „Weitere Optionen“ auf iOS und Android legt die Zeichenkodierung eines einzelnen Text-, HTML-, Markdown- oder reStructuredText-Dokuments fest, dessen Buchstaben falsch dargestellt werden. `pb --encoding` bewirkt dasselbe, und `pb --list-encodings` listet die Zeichenkodierungen auf.

#### pb
* `--lines` und `--percent` konvertieren nur einen Teil eines Dokuments, so wie `--pages`.
* `--language` wählt aus, welche Version eines Buchs konvertiert wird, wenn es Versionen in mehreren Sprachen enthält.

### Changed
* Dokumente werden im Hintergrund geöffnet, sodass Paperback bei großen Dokumenten nicht mehr einfriert. Bei einem langsamen Dokument erscheint ein Fenster mit der Schaltfläche „Abbrechen“. Beim Start wird zuerst das Dokument geöffnet, das zuletzt gelesen wurde.
* Das Ändern einer Einstellung oder eine Änderung einer Datei auf dem Datenträger lässt Paperback nicht mehr einfrieren, während die Dokumente erneut gelesen werden.
* Unter macOS sind die Einstellungen ein natives Einstellungsfenster. Jede Änderung wird sofort übernommen, und das Fenster kann beim Lesen geöffnet bleiben.
* Schaltflächen in Dialogen benennen, was sie tun, etwa „Gehe zu“, „Öffnen“, „Speichern“ oder „Start“, statt „OK“. Unter macOS hat das Inhaltsverzeichnis keine Schaltflächen, und Dialoge, die nur eine Schaltfläche „Schließen“ hatten, haben diese verloren: `Return` springt zu einem Eintrag, und `Escape` schließt.
* Unter Windows zeigen Menüs jede Tastenkombination so an, wie sie in der verwendeten Tastaturbelegung lautet.
* Eine Tastenkombination, die ein geöffnetes Dokument braucht, weist darauf hin, wenn keines geöffnet ist, statt nichts zu tun.
* Überschriften haben mehr Abstand nach oben, und die Leseansicht hat breitere Ränder.
* Strichzeichnungen ohne Hintergrund werden unter Windows, macOS und iOS hell auf einer dunklen Seite dargestellt.
* Mehrere aufeinanderfolgende Leerzeilen in einer TXT- oder RTF-Datei werden als eine angezeigt.
* Formeln werden schneller gelesen, und mehr Symbole werden erkannt.
* Textdateien in einer älteren Zeichenkodierung, etwa Windows-1250 oder Windows-1251, werden häufiger erkannt, wenn sie in der Sprache vorliegen, auf die Paperback oder das System eingestellt ist.

### Behoben

#### Allgemein
* Lesezeichen, Notizen und die Leseposition bleiben an ihren Worten haften, wenn sich der Text eines Dokuments ändert, etwa wenn die Datei bearbeitet wird oder eine Einstellung beeinflusst, wie sie gelesen wird.
* Ein beschädigtes Dokument, das früher zum Schließen von Paperback führte, lässt sich jetzt nur noch nicht öffnen.
* Paperback läuft nach dem Schließen des Fensters für ein Update nicht mehr weiter, wenn ein Dialog geöffnet ist.
* Lange PDFs mit vielen Bildern werden deutlich schneller geöffnet.

#### Dokumente
* Audible-Bücher in xHE-AAC und einige andere Audible-M4B-Dateien werden abgespielt, statt stumm zu bleiben.
* Markdown-Aufgabenlisten geben an, ob jeder Eintrag abgehakt ist.
* Der Markdown-Export schreibt echte Listen, mit ihrer Verschachtelung und Nummerierung.
* Kurze Worte in manchen PDFs, etwa solchen, die mit `ps2pdf` von Ghostscript erstellt wurden, laufen nicht mehr ineinander.
* Links in Windows-Hilfedateien, die mitten in ein Thema führen, funktionieren.
* PDF-Seiten werden spaltenweise gelesen: Eine hochgestellte Zahl, etwa die 2 in O(n²), bleibt in ihrer Zeile, statt in einer eigenen Zeile gelesen zu werden, und eine neben der letzten Textzeile stehende Seitenzahl wird entfernt, statt mitten im Satz gelesen zu werden.

#### macOS
* VoiceOver lässt Paperback in Büchern mit vielen Links nicht mehr hängen.
* Titel im Inhaltsverzeichnis und in den Elementen können nicht mehr versehentlich bearbeitet werden.

#### iOS und Android
* Das Inhaltsverzeichnis zeigt die Kapitel eines Buches sofort an, wenn sie alle unter einem Eintrag stehen.
* iOS: Hörbücher klingen besser, sowohl bei normaler als auch bei erhöhter Geschwindigkeit.
* iOS: Stimmen mit optisch gleichen Namen, etwa die Classic Voices, zeigen ihre vollständigen Namen an.

## Version 1.3

### Hinzugefügt

#### iOS
* Ein Umschalter „Hören“ und „Lesen“ unter den Tabs ersetzt die Modus-Einträge im Menü. „Hören“ zeigt das Kapitel und einen größeren Abschnitt, mit einem Schieberegler durch das Buch, und die Bedienelemente der Leseleiste sehen aus wie Schaltflächen.
* „Lesen“ zeigt die Bilder eines Buchs, mit ihren Beschreibungen als Bildunterschriften.
* Eigene Farben von Paperback, eine warme Papierseite und eine Auswahl an Serifenschriften für den Buchtext. Auf dem iPad behalten Zeilen eine angenehme Breite.
* Ist kein Buch geöffnet, erklärt Paperback, was es kann, bietet „Buch öffnen“ an und bietet „Beispielbuch ausprobieren“ an, das ein illustriertes „Alice im Wunderland“ öffnet.

#### Scannen
* „Scan speichern unter“ speichert einen Scan auch als JPEG-Bilder oder als PDF. Dabei bleiben nur die Bilder erhalten, nicht der erkannte Text.
* Unter Windows funktioniert „Dokument scannen“ mit Dokumentenkameras, etwa dem PEARL von Freedom Scientific. Jedes Mal, wenn „Nächste Seite scannen“ gewählt wird, entsteht ein Bild, das für die Texterkennung aufgehellt wird.

#### Neue Formate
* Japanische Brailledateien von BES und den Editoren, die sie schreiben (`.bes`, `.bet`), rückübersetzt in Kana, mit den vom Übertragenden markierten Überschriften.

#### Allgemein
* Unter Windows und macOS werden Bilder im Text dargestellt, und zwar unter dem Absatz, zu dem sie gehören.
* Unter macOS sagt VoiceOver bei den Links in einem Dokument „Link“ und listet sie in seinem Rotor „Links“ auf; ein Klick auf einen Link folgt ihm, ebenso wie `Enter`.
* Bei Kindle-Büchern von Amazon sowie bei EPUB-Büchern, die durch Adobe, Apple oder Readium LCP gesperrt sind, wird gemeldet, dass sie durch DRM geschützt sind, statt dass sie wie defekt fehlschlagen.

### Geändert
* Die Leseansicht hat ein neues Standardaussehen: Zeilenumbruch, größere Schrift, fette Überschriften, Ränder und ein Abstand zwischen den Absätzen.
* Nach einem „Nein“ bei einem Update wartet Paperback 12 Stunden, bevor es erneut fragt, statt bei jedem Start zu fragen. Zur Wahl stehen 1 Stunde, 1 Tag oder der nächste Start, und zwar im Tab „Allgemein“ der Einstellungen. Auf Updates prüfen prüft weiterhin immer.
* iOS: Weitere Optionen ist gruppiert, Zuletzt geöffnete Dokumente befindet sich unter Buch öffnen, Alle schließen ist in den Tabs, und Wortanzahl ist aus dem Menü entfallen. Dokumentinfo zeigt weiterhin die Worte.
* iOS: Sprechgeschwindigkeit und Tonhöhe in den Einstellungen sowie die Geschwindigkeit der Leseleiste sind für VoiceOver jeweils ein einstellbares Steuerelement, und der Fortschrittsregler nennt nur seinen Prozentwert.
* Linux: Die Einrichtung stellt dieselben Fragen wie das Windows-Installationsprogramm, Paperback erscheint in „Öffnen mit“ für jedes Format, das es liest, und Dateimanager kennen jetzt Braille-, Info-, OS/2- und Kindle-Dateien.

### Behoben
* Chinesische und japanische Bücher zählen jedes Schriftzeichen und jedes Kana als ein Wort, sodass Wortanzahl und Lesezeiten nicht mehr viel zu niedrig ausfallen.
* Eine auf einem Mac erstellte ZIP-Datei mit Hörbuchteilen listet die versteckten Dateien des Macs nicht mehr als Titel auf und wird deutlich schneller geöffnet.
* iOS: Lange Absätze werden unter iOS 27.2 bis zum Ende gelesen, statt zum nächsten Absatz zu springen.
* iOS: Der Sperrbildschirm zeigt an, wie weit man in einem Hörbuch ist und wie lange es dauert.
* iOS: Die beim Start erneut geöffneten Bücher erscheinen in „Zuletzt geöffnete Dokumente“ als geöffnet, jedes Buch wird nur einmal aufgeführt, und ein Buch im eigenen Ordner von Paperback wird nach einer Neuinstallation wiedergefunden.
* Linux: Zeilen- und Absatzabstand funktionieren.

## Version 1.2

### Hinzugefügt

#### Scannen
* Menü „Datei“ > Dokument scannen scannt Papier aus einem Flachbettscanner oder Dokumenteneinzug, eine oder beide Seiten, über die Scanunterstützung des Systems, einschließlich Netzwerkscannern. Paperback sagt jeden Schritt an, liest jede Seite mit Texterkennung, sobald sie ankommt, dreht Seiten, die verkehrt herum oder seitwärts eingezogen wurden, und öffnet den Scan als Dokument, das du lesen, durchsuchen und exportieren kannst.
* Erneut scannen ersetzt eine Seite, die schlecht herauskam, leere Seiten können aus doppelseitigen Scans weggelassen werden, und Scan speichern unter bewahrt den Scan mit seinem Text dort auf, wo du es wählst. Ein Scan, der durch einen Absturz unterbrochen wurde, wird bis zu seiner letzten vollständigen Seite wiederhergestellt.

#### Vorlesen
* Lies jedes Dokument vor, mit OneCore- oder SAPI-5-Stimmen unter Windows und den Systemstimmen unter macOS. `Ctrl+Space` startet und stoppt das Vorlesen, die Sprungfunktionstasten überspringen Absätze, und die Geschwindigkeits- und Lautstärketasten funktionieren wie bei Hörbüchern.
* Wähle die Stimme, Geschwindigkeit, Tonhöhe und Absatzpause im Audio-Reiter der Einstellungen, probiere sie mit einer Beispielschaltfläche aus, und gib einem Buch eine eigene Stimme.
* Das Vorlesen beginnt an der Einfügemarke, beginnt erneut, wo immer du sie verschiebst, und bewegt die Einfügemarke zu jedem gesprochenen Wort.
* Ein Sprachzörterbuch aus dem Audio-Reiter der Einstellungen ändert, wie Wörter vorgelesen werden: jede Regel ersetzt ein Wort oder ein Muster, kann nur ganze Wörter abgleichen oder ein regulärer Ausdruck sein, und kann aktiviert und deaktiviert werden.

#### Braille
* Braille-Ready-Dateien (`.brf`) und PEF-Bücher öffnen zurückübersetzt auf Druckschrift, im Braille-Code nach Wahl in den Einstellungen.
* eBraille-Bücher (`.ebrl`) öffnen in Druckschrift, wenn sie diese enthalten, werden sonst mit dem Braille-Code zurückübersetzt, den sie angeben.
* NLS BARD Braille-Bücher aus der ZIP-Datei oder ihrer `.bopf` öffnen als ein Buch aller ihrer Bände, im Braille-Code, den das Paket benennt.
* Um Braille-Bücher auf einer Braille-Zeile zu lesen, hält eine Einstellung im Reiter „Dokumente“ der Einstellungen sie in Braille, als Unicode-Braille, sodass der Bildschirmleser die Braille des Transkribers anzeigt, anstatt Druckschrift zurück in Braille zu übersetzen. `pb --keep-braille` tut dasselbe.
* Braille-Dateien in einem anderen Länder-Braille-ASCII wie Norwegisch, Dänisch, Französisch, Spanisch, Slowakisch, Tschechisch oder Ungarisch werden erkannt.

#### Scribe for Documents
* Konvertiere Dokumente mit Pneuma Solutions’ Scribe for Documents unter Windows und macOS über Services > Scribe > Dokument konvertieren und beginne zu lesen, während die Seiten eintreffen. Eine Konvertierung des geöffneten Dokuments erscheint in seinem Reiter.
* Melde dich auf dem Scribe-Reiter unter Einstellungen bei Scribe an, wo du auch die verbleibenden Seiten sehen und die Konvertierungsstandardwerte deines Kontos festlegen kannst.
* Services > Scribe > Meine Dokumente öffnet deine früheren Konvertierungen erneut oder verschiebt sie in den Papierkorb.

#### Neue Formate
* XPS- und OpenXPS-Dokumente.
* RAR-Archive und RAR-Comics (`.cbr`).
* GNU-Info-Handbücher, gepackt oder aufgeteilt, mit ihren Menüs, Querverweisen und Index.
* OS/2-Hilfedateien und -bücher (`.inf`, `.hlp`) mit ihren Bildern und Links.
* PalmDOC-Bücher.
* `.shtml`-Seiten und EPUB-Bücher, die nicht gezippt sind, geöffnet durch ihre `.opf`.
* Eine ZIP-Datei mit MP3- oder M4B-Teilen öffnet sich als ein Hörbuch.
* Qt-Hilfedateien (`.qch`), die Dokumentation, die Qt Assistant und Qt Creator lesen, wie Qt’s und CMake’s eigene.
* QRead-Bücher (`.qrd`), die Kopien, die QRead von jedem Buch speicherte, das es öffnete, die dort öffnen, wo QRead das erste Mal aufgehört hat.

#### Audiobooks
* Menü „Gehe zu“ > Gehe zu Zeit (`Ctrl+J`) springt zu einer Zeit wie `1:23:45` oder `+5:00`.
* `=` sagt auch an, wie weit du im Buch bist und wie lange es dauert, und `Shift+=` sagt das Gleiche für das Kapitel an, auch im Menü „Audio“ als Ankündigung der Kapitelzeit.
* Gehe zu Prozent beginnt die Wiedergabe von diesem Punkt, nicht vom Anfang des Kapitels, in dem er liegt.
* Die Tasten zum Abspielen, Pausieren und Überspringen eines Kopfhörers steuern das Buch, und die Wiedergabe wechselt zum neuen Standard-Ausgabegerät, wenn es sich ändert.

#### Allgemein
* „Problem melden“ im Menü „Hilfe“ sendet einen Bericht über den Fehler und wird beim nächsten Start angeboten, nachdem Paperback unerwartet beendet wurde.
* `Shift+=` in einem Textbuch zeigt an, wie weit man im Kapitel vorangekommen ist und wie viele Wörter noch verbleiben.
* Bilder mit leerer Beschreibung in EPUB- und HTML-Büchern werden angezeigt, wenn sie groß genug sind, um Inhalte zu sein, wie eingescannte Briefe und Abbildungen.
* Formeln in Links und Tabellenzellen können angesteuert werden.
* Der HTML-Export behält Blockzitate, Abbildungen, Definitionslisten, Randnotizen, Zeilenumbrüche, Hochzeichen und Tiefzeichen.
* Auf Windows sagen Bildschirmleser „Link“ bei Links in einem Dokument, während du liest, und das Klicken auf einen Link folgt ihm, wie `Enter` es tut.
* Eine Seitenlayout-Einstellung für PDFs, die außer der Reihe gelesen werden, im Reiter „Dokumente“ der Einstellungen und für ein Dokument in „Ansicht“ > „Seitenlayout“: nach Spalten findet die Spalten dort, wo der Text sitzt, statt dem Dokument zu folgen, und kann jede Zeile auseinander halten. Sie ersetzt die Einstellung, die Zeilen auseinander hielt. `pb --layout` tut dasselbe.

#### iOS und Android
* Menü „Gehe zu“ hat einen Zeitmodus für Hörbücher, mit `Cmd+J` auf einer iPad-Tastatur, und der Wiedergabebildschirm zeigt an, wie weit du fortgeschritten bist und wie lange das Buch dauert.
* Jedes Buch merkt sich seine Navigationseinheit.
* Alle schließen im Menü „Weitere Optionen“ schließt jedes geöffnete Dokument.
* Lesezeichen und Notizen über eine Schaltfläche in der oberen Leiste des Readers: Halten, oder nutze die Aktionen des Bildschirmlesers, um eine Notiz hinzuzufügen oder die Lesezeichen-Liste zu öffnen. Es sind dieselben Lesezeichen, die der Desktop speichert, sodass sie in `.paperback`-Dateien mitgenommen werden, und die Tastenkombinationen des Desktops funktionieren mit einer Tastatur.
* Tippen auf den Fortschritt unter der Vorlesen-Leiste wechselt ihn zu dem des Kapitels: dessen Name, Prozentsatz und verbleibende Worte, oder dessen Zeiten in einem Hörbuch.
* Die Seitenlayout-Einstellung für PDFs, die außer der Reihe gelesen werden, befindet sich in den Einstellungen und im Menü „Weitere Optionen“ für ein PDF- oder XPS-Dokument.
* Android hat ein Sprach-Wörterbuch in den Einstellungen, und beide Apps lesen ihre Regeln jetzt genauso wie der Desktop. Regeln, die unter iOS gespeichert wurden, werden beim ersten Öffnen übertragen.

#### pb
* pb ist bei den meisten Textformaten zwei- bis viermal schneller und konvertiert so viele Dokumente gleichzeitig, wie es Prozessoren gibt, oder so viele, wie `--jobs` angibt.
* `--braille-table` wählt den Code eines Braille-Buchs, `--list-braille-tables` listet die Codes auf, und `--version` gibt an, welches pb es ist.

### Geändert
* Einstellungen ist in sechs Registerkarten aufgeteilt, eine für jede Art von Einstellung.
* PDFs, große CHM-Referenzen und MOBI-Bücher werden schneller geöffnet.
* Das Windows-Installationsprogramm fragt weniger ab: Paperback wird in „Öffnen mit“ für jedes Format angezeigt, das es liest, und das Setup bietet nur an, es zur Standard-App für EPUB-Bücher und PDFs zu machen. Die Startmenü-Verknüpfung ist nun standardmäßig aktiviert.
* Das Windows-Installationsprogramm wird in deiner Windows-Anzeigesprache geöffnet, wenn Paperback in diese übersetzt ist, und fragt, welche Sprache verwendet werden soll, wenn dies nicht der Fall ist.

### Behoben

#### Allgemein
* Tastenkombinationen für Satzzeichen funktionieren auf jedem Tastaturlayout, erkannt nach der Position der Taste auf einer US-Tastatur.
* Paperback hängt nicht mehr, wenn eine Tastenkombination mit `Shift` und Satzzeichen die Einstellungen öffnet, wenn eine Datei, die nicht gelesen werden kann, von der Befehlszeile aus geöffnet wird, oder wenn Texterkennung-Ergebnisse, eine Datei aus einer anderen Kopie oder der Schlaf-Timer ankommen, während ein Dialog offen ist.
* Sehr tief verschachtelte HTML- und XML-Dokumente führen nicht mehr zu Abstürzen.
* Eine Konfiguration, die nicht geladen werden kann, wird als `.bad`-Datei gespeichert, statt überschrieben zu werden, und das Speichern kann sie nicht mehr halb geschrieben hinterlassen.
* Menü „Datei“ > Beenden speichert die Größe des Fensters und den geöffneten Tab und entfernt das Taskleistensymbol.
* Paperback, versteckt in der Taskleiste, beschäftigt nicht mehr einen Prozessorkern, und geschlossene Dialoge bleiben nicht mehr im Speicher.
* Mehrere Dateien zu öffnen, während Paperback läuft, öffnet alle.
* Der Titel des Dokuments wird ankündigt, wenn es öffnet, ohne dass vorher ein Dialog schließt.
* Die Kapitelnummer eines Inhaltsverzeichnis-Eintrags wird mit seinem Titel ankündigt.
* Unter macOS und Linux läuft ein Dokument, das zu lang ist, um auf einmal geladen zu werden, nicht mehr bis zum Ende voraus und speichert das als Leseposition.
* Unter macOS wechselt die Wiedergabe zum neuen Standard-Ausgabegerät, zum Beispiel wenn Kopfhörer abgezogen werden, statt bis zu einem Neustart von Paperback stumm zu bleiben.
* Unter macOS liest VoiceOver die Steuerelemente jeder Gruppe in den Einstellungen innerhalb der Gruppe, benennt Zahlenfelder wie Lesegeschwindigkeit nach ihren Beschriftungen und liest den Namen eines Dropdown-Menüs nicht mehr doppelt vor.

#### Dokumente
* Seiten, die eine Tabelle für ihr Layout verwenden, werden als Text gelesen, daher funktionieren Suchen, `Enter` und Überschriften darin.
* Wortlisten, die ihre Nummerierung neu starten, nummerieren jedes Mal gleich, beginnend mit ihrem Neustartswert.
* OpenDocument-Tabellenzeilen innerhalb von Kopfzeilen und Zeilengruppen werden nicht länger verworfen.
* Verschachtelte Listen in DTBook-Büchern behalten ihre Ebenen.
* Beschädigte MOBI-Dateien führen nicht länger zu Abstürzen.
* Eine Manpage, die zu einer nicht installierten Seite umleitet, gibt an, welche Seite das ist.
* Textdateien in einer Mitteleuropäischen oder anderen nationalen Codepage und DOS-Textdateien öffnen mit den richtigen Zeichen statt Symbolen innerhalb von Wörtern.
* Ein Inhaltsverzeichniseintrag, dessen Anker innerhalb seiner Titelzeile liegt, z. B. nach einer Initiale, landet am Anfang dieser Zeile, und seine Überschrift wird so gelesen, wie die Zeile geschrieben ist.
* Markdown-Export schreibt nicht länger leere Fett- oder Kursiv-Markierungen.

#### iOS und Android
* iOS: Vorlesen stoppt nicht mehr nach dem ersten Absatz auf iOS 27.3.
* iOS: Das Schließen eines heruntergeladenen Dokuments hält es geschlossen.
* Android: Links, Bilder und Tabellen werden nach einem Emoji in derselben Zeile nicht mehr falsch platziert.
* Das Entfernen eines offenen Dokuments aus den Zuletzt geöffneten Dokumenten schließt es, wie unter Windows.
* iOS: VoiceOver bietet nicht mehr zweimal „Entfernen“ in den Zuletzt geöffneten Dokumenten an, und Textgröße und Absatzpause in den Einstellungen sind jeweils ein einzelnes Steuerelement.

#### Linux
* Der Linux-Build läuft auf Ubuntu 24.04 und anderen Systemen mit dessen glibc.
* Eine an eine laufende Kopie gesendete Datei öffnet sich sofort.

## Version 1.1

### Hinzugefügt

#### Allgemein
* Eine ungarische Übersetzung und Benutzerhandbuch.
* Ein Dokument von einem Link aus öffnen, auf jeder Plattform. `F5` lädt es erneut herunter.
* `F5` lädt das Dokument neu.
* `Ctrl+1` bis `Ctrl+9` springen zu deinen ersten neun offenen Dokumenten.
* `Ctrl+Tab` und `Ctrl+Shift+Tab` wechseln zwischen Dokumenten auf macOS und Linux.
* Das Dialogfeld „Öffnen" und „Alle Dokumente" öffnen jedes ausgewählte Dokument in einem eigenen Tab.
* Ein Bild aus dem Kontextmenü speichern.
* Lesezeichen und Notizen als Text oder HTML exportieren.
* Einstellungen für die Protokollebene und dafür, ob „Finden" das Ergebnis auswählt.
* Die Fenster-Tastenkombination kann eine beliebige Taste sein, eingestellt auf der neuen Registerkarte „Systemweit" von „Tastenkombinationen anpassen".
* Beim Kopieren wird angezeigt, wie viel kopiert wurde, und der Text bleibt nach dem Schließen von Paperback in der Zwischenablage.
* Jedes Menüelement hat in jeder Sprache eine eigene Zugriffstaste.
* Ein unzutreffendes Zip-Archiv öffnet sich als Liste der darin enthaltenen Dokumente.

#### Neue Formate
* Word für Windows 1 und 2, Word für DOS, Word für Mac 4 und 5 und die Unicode-Editionen von Word 6 und 95.
* PowerPoint 95.
* Gezippte FictionBook (`.fb2.zip`).
* DAISY 3-Bücher, die nur ein DTBook in einem Zip-Archiv oder nur Audio sind.

#### Texterkennung
* Texterkennung auf Linux durch Tesseract.
* Aktuelle Seite erkennen (`Ctrl+Shift+R`) liest die aktuelle Seite erneut, auch wenn sie bereits Text enthält.
* `Enter` auf einem Bild liest seinen Text.
* Erkannter Text folgt dem Seitenlayout und wird gespeichert, sodass sich ein gescanntes Dokument mit seinem Text öffnet.
* Texterkennung (Stapelverarbeitung) kann Seiten mit Text erneut verarbeiten, liest mehrere Seiten gleichzeitig und stoppt, wenn du das Dokument schließt.

#### Audio Books
* Geschwindigkeiten bis zu 4x überall, sitzungsübergreifend gespeichert.
* Lautstärkeregelung.

#### PDF-Dokumente
* Ein neuer PDF-Engine: schneller, nutzt jeden CPU-Kern und benötigt keine pdfium-Bibliothek.
* Überschriften in nicht gekennzeichneten Seiten gefunden, und bessere Titel.
* Eine Einstellung, um wiederholte Seitenkopf- und Fußzeilen beizubehalten.

#### Andere Dokumente
* Word: nummerierte und Aufzählungslisten, Fußnoten, Endnoten, Kommentare, Bildbeschreibungen, Listennavigation und Seiten von Word selbst.
* OpenDocument: Fußnoten und Kommentare nach dem Text.
* Titel und Autoren aus den Metadaten des Dokuments in Word, PowerPoint, OpenDocument, RTF, Markdown und reStructuredText.
* Comics: Titel, Autor, Seitentypen und Lesezeichen aus ComicInfo.xml.
* FB2: Überschriften, ein Inhaltsverzeichnis und separate Verszeilen.
* Bilder in MOBI-, KF8- und gezippten DAISY-Büchern können gespeichert und mit Texterkennung gelesen werden.
* Dollar-begrenzte Mathematik in Markdown.
* Sphinx-Direktiven in reStructuredText.
* Bilder ohne Beschreibung werden als [Bild] angezeigt.

#### iOS und Android
* Eine Sprache-Zeile in den Einstellungen.
* Dokumentinfo zeigt deinen Fortschritt und bei Hörbüchern die Dateianzahl und Spieldauer.
* Der Textmodus wird beibehalten.
* Kontinuierliches Weiterlesen nach einer Suche.
* iOS: Textmodus für VoiceOver überarbeitet. „Alles vorlesen" durchsucht das ganze Buch, die Rotoren erreichen alles, Listen und Tabellen sind echte Listen und Tabellen, Drei-Finger-Flicks blättern Seiten um, und der Drei-Finger-Tipp gibt die Seite und den Prozentsatz an.
* iOS: eine Stimme, Geschwindigkeit und Tonhöhe pro Buch aus der Sprachausgabe für dieses Buch.
* iOS: kennwortgeschützte Dokumente.
* iOS: komprimierte DAISY-Bücher und MP3-Hörbücher zu Paperback freigeben.
* iOS: der Schlaf-Timer stoppt Hörbücher.
* iOS: Slowakisch und Ukrainisch.
* Android: Geschwindigkeits- und Tonhöhenänderungen gelten für den gerade gelesenen Absatz und funktionieren mit der Systemstandardmaschine.
* Android: läuft auf x86_64-Geräten.

#### macOS
* Eine universelle App, nativ auf Intel und Apple silicon.
* pb ist in der App enthalten.

#### pb
* Konvertiere seitenweise, einen ganzen Ordner, eine Liste von Dateien (`--files-from`) oder einen Link.

### Geändert
* Die Menüleiste ist in acht Menüs reorganisiert.
* Die Statusleiste zeigt „Fortschritt" statt „Lesen".
* Menübefehle künden an, was sie getan haben, statt von der schließenden Menüleiste übertönt zu werden.
* Updates schließen Paperback normal und bringen es in den Vordergrund zurück.
* Große Textdateien öffnen sich mit einem Bruchteil des Speichers, und die 4-GB-Grenze ist weg.
* MOBI-, Word- und HTML-Konvertierung, „Alles finden" und die Suche in „Alle Dokumente" sind schneller.
* Die Windows-Exe ist 3 MB kleiner.

### Behoben

#### Allgemein
* Interpunktions-Tastenkombinationen auf Tastaturlayouts, die Shift erfordern; „Tastenkombinationen anpassen" kennzeichnet alle, die dein Layout nicht eingeben kann.
* Der Fokus kehrt nach `Win+D` zum Dokument zurück.
* Abstürze beim Öffnen von Lesezeichen für ein neues Dokument, bei „Alles finden" und bei einigen beschädigten MOBI-Dateien.
* Regex-Suche wählt den vollständigen Treffer aus.
* Die Statusleiste eines Audiobuches schaltet nicht mehr zwischen Audio- und Textfortschritt um.
* Die Wortanzahl umfasst Text, der mit Texterkennung gelesen wurde.
* Gescannte Seiten künden ihr eigenes Bild nicht mehr an.
* Die PATH-Option des Installationsprogramms.
* Linux-Updates finden ihre Downloads, und ein AppImage wird als AppImage aktualisiert.
* Die Kommentarzeile in Word- und OpenDocument-Dateien wird übersetzt.

#### Dokumente
* Windows Write-Dateien, die als Binärdatei geöffnet wurden.
* PDF: Text wiederholt an Seitenumbrüchen in getaggten PDFs, zweite Spalten zuerst gelesen, verlorene Abstände und Zeilenendetrennstriche, Text in Type 3-Schriftarten und Inhalte mit Punktführern.
* RTF: nackte CR-Zeilenumbrüche, gedankenstrich-bulleted Listen, Text vor dem ersten Absatz, akzentuierter und CJK-Text, Text verloren nach einem Escape-Backslash und RTF gespeichert als `.doc`.
* Word- und PowerPoint-Dateien mit beschädigten Containern, die Word trotzdem öffnet.
* Word-Text in Verfolgten Änderungen, Feldern und Tabellenzellen.
* PowerPoint-Links, Folien ohne Text und Emoji.
* `<` und `&` in Word-, PowerPoint- und OpenDocument-Tabellenzellen.
* Kennwort-geschützte OpenDocument-Dateien aus aktuellem LibreOffice.
* CHM-Dateien in ihrer Codepage und HTML- und DAISY-Dateien in ihrer deklarierten Codierung.
* Gezippte DAISY-Bücher, deren Verweise die falsche Groß-/Kleinschreibung verwenden, und DAISY 2.02-Bücher, die nur die erste Phrase eines Abschnitts lesen.
* Man-Seiten, die mit `.so` umleiten.
* Markdown-Präambel als Text gelesen.

#### macOS
* Navigation am Zeilenanfang, Tastaturaktivierung und Ankündigungen beim Kopieren.
* Der Kontextmenü-Befehl von VoiceOver öffnet das eigene Menü von Paperback.
* Tastenkombinationen im Menü werden nicht mehr über ihre Funktion ankündigt.

#### iOS und Android
* iOS: Der Launch wird nicht mehr beendet, wenn große Bücher wiederhergestellt werden.
* iOS: Startet auf dem Tab, den du gelesen hast. Das Schließen eines Tabs liest nicht mehr das vorherige Buch vor, und die Einträge unter Zuletzt geöffnete Dokumente behalten ihre Reihenfolge.
* iOS: Audiobücher werden nicht mehr bei jedem Launch erneut extrahiert.
* iOS: Sprachausgabe-Wörterbuch-Regex-Regeln akzeptieren `\1`.
* Android: Vorlesen aus kennwortgeschützten Dokumenten.
* Android: Vorheriger oben liest den ersten Absatz nicht mehr erneut vor, und der Textmodus fängt sein Scrollen nicht mehr ab.
* Android: Weniger Batterienutzung beim Lesen und während einer Pause.

## Version 1.0

1.0 ist die erste Veröffentlichung auf allen fünf Plattformen: Windows, macOS, Linux, iOS und Android, mit den iOS- und Android-Apps im App Store und Google Play.

### Hinzugefügt

#### Allgemein
* Linux-Unterstützung als AppImage oder tar.gz mit Desktopintegration, so dass sich Dokumente aus dem Dateimanager öffnen lassen.
* Markiere den Anfang einer Auswahl mit `Alt+F9`, kopiere alles von dort bis zur aktuellen Position mit `Alt+F10`, und kehre zur Markierung mit `Alt+Shift+F9` zurück, um eine lange Textpassage zu kopieren, ohne sie durchzupfeillen. Alle drei Tastenkombinationen befinden sich unter Menü „Werkzeuge" > Auswahl und Kopieren.
* Die Tastenkombination `=` gibt jetzt die Seite sowie den Prozentsatz an, z. B. „15%, Seite 30", und funktioniert wie zuvor bei Dokumenten ohne Seitennummern.
* Das Infofenster zeigt jetzt die Lizenz von Paperback und jeden Übersetzer.
* Eine ukrainische Übersetzung.

#### Neue Formate
* Comic-Book-Archive (`.cbz`).
* M4B-Hörbücher, aufgeteilt in ihre Kapitel.
* Handbuchseiten, sowohl `man` als auch BSD `mdoc`, komprimiert oder nicht.
* MP3-Hörbücher, aufgeteilt in Kapitel, wenn die Datei diese enthält.
* reStructuredText-Dokumente.
* Windows Write-Dateien (`.wri`).
* WinHelp-Dateien (`.hlp`).
* Word 6 und Word 95-Dokumente.

#### Texterkennung
* Gescannte PDF-Seiten können jetzt mit der in Windows und macOS integrierten Texterkennung erkannt werden. Drücke `Enter` auf einer gescannten Seite, um sie zu erkennen, oder verwende Texterkennung (Stapelverarbeitung) (`Ctrl+Shift+O`) für einen Seitenbereich.

#### Navigation
* MathML-Formeln in EPUB und HTML werden mit MathCAT als AsciiMath dargestellt. Verwende `M` oder `Shift+M` zum Navigieren in Formeln, dann `Enter` oder `Leertaste` zum Öffnen des ursprünglichen MathML in Formelansicht.
* Ein Alles-finden-Schaltfläche im Suchdialog, die jede Zeile mit einem Treffer auflistet, damit du direkt zu der gewünschten springen kannst.
* Tabellen-, Listen- und Seitenansichten in der Elementliste (`F7`).
* Gehe zu Zeile, Gehe zu Seite und Gehe zu Prozent akzeptieren jetzt `+n` und `-n`, um relativ zu deiner aktuellen Position zu navigieren.
* EPUB-, MOBI- und CHM-Bücher ohne eigene Überschriften erhalten jetzt Überschriftennavigation aus ihrem Inhaltsverzeichnis.
* KF8-(AZW3-)Bücher unterstützen jetzt die Navigationsebenenstruktur.
* EPUB-Seiten, die nur aus einem Bild bestehen, zeigen jetzt eine Zeile dafür an, damit du auf ihnen landen kannst, statt direkt daran vorbeizuspringen.

#### Audio-Bücher
* Wiedergabegeschwindigkeit-Regler von halber Geschwindigkeit bis dreifacher Geschwindigkeit. Verwende `Ctrl+Shift+.` und `Ctrl+Shift+,`, oder das Menü „Werkzeuge".
* Lesezeichen und Notizen in reinen Audio-Büchern speichern nun die genaue Zeit, auf die du sie setzt.
* Nächste und vorherige Position (`Alt+Left` und `Alt+Right`) funktionieren nun in Audio-Büchern.
* Der Fortschritt durch ein Audio-Buch wird nun anhand seiner Aufzeichnung gemessen, daher stimmen „Gehe zu Prozent" und die Statusleiste damit überein, wie weit du wirklich vorangekommen bist.

#### Zuletzt geöffnete Dokumente
* Ein Element „Zuletzt geöffnete Dokumente aufräumen" im Untermenü „Zuletzt geöffnete Dokumente".

#### PDF-Dokumente
* Eine Einstellung, um jede Zeile einer PDF separate zu halten, anstatt sie in Absätze zusammenzufassen.
* Bilder und Abbildungen in PDFs werden jetzt ankündigt.
* PDFs, die Lesestruktur enthalten, aber ihre Bilder nicht kennzeichnen, kündigen diese Bilder jetzt an, anstatt sie vollständig aus dem Dokument auszulassen.

#### Webansicht
* Jedes Dokument kann nun in der Webansicht geöffnet werden, nicht nur EPUB, HTML und Markdown.

#### Lesbarkeit
* Überschriften werden nun in einer Größe dargestellt, die ihrer Ebene entspricht, und Bilder sowie Tabellen werden vom umgebenden Text abgesetzt.

#### pb
* `pb --list-formats` listet alle Formate auf, die pb lesen kann.
* pb gibt nun an, welche Datei nicht gelesen werden konnte, und warum.

### Behoben

#### Allgemein
* Ein beim Start erneut geöffnetes Buch spielt jetzt sofort ab, statt stummgeschaltet zu bleiben, bis es geschlossen und neu geöffnet wird.
* Ein Dokument, dessen Datei nicht mehr vorhanden ist, kann jetzt aus „Alle Dokumente" entfernt werden, statt in der Liste zu bleiben, egal wie oft du das bestätigst.
* Ein Absturz beim Beenden von Paperback wurde behoben.
* Das Beenden von Paperback blendet das Fenster jetzt sofort aus, statt es auf dem Bildschirm zu lassen, während es speichert.
* Große Bücher mit wenig Formatierung öffnen sich jetzt etwa halb so schnell.
* Meldungen, die aus einem Menü gewählt werden, z. B. „Dieses Dokument hat kein Audio", werden vom Bildschirmleser nicht mehr abgeschnitten, bevor du sie hörst.
* Das Öffnen eines Dokuments aktiviert „Letztes Dokument erneut öffnen" nicht mehr, wenn es nichts zu erneut zu öffnen gibt.
* Paperback wiederholt nicht mehr die Versuche, Dokumente aus deiner Liste mit zuletzt geöffneten Dateien zu öffnen, die nicht mehr vorhanden sind, und begrenzt die Anzahl der gespeicherten Dokumente.
* Die alte INI-Einstellungsdatei wird jetzt gelöscht, nachdem sie in das neue Format übertragen wurde.
* Die Titel der Schriftart- und Farbdialoge sowie das Menü „Exportieren als" in Vietnamesisch sind jetzt übersetzt.
* Nach einer Aktualisierung wird das neu gestartete Fenster nach vorne gebracht, statt es hinter allen anderen Fenstern in `Alt+Tab` zu lassen.
* Der Wortumbruch wird jetzt sofort auf große Dokumente angewendet, statt das ganze Dokument neu zu laden.

#### Navigation
* `Alt+Left` geht nun zurück zu der Stelle, von der du gesprungen bist, statt zu einer älteren Position.
* Lesezeichen-Töne erklingen nun nur noch, wenn du dich über ein Lesezeichen bewegst, nicht wenn du auf der Zeile landest, auf der es sich befindet.
* Das Schließen des Inhaltsverzeichnisses, der Elementliste und der Gehe-zu-Dialoge führt dich nun direkt zur Zeile, auf der du landest, statt dich den Bildschirmleser das Fenster erneut vorlesen zu lassen.
* Gehe zu Zeile, Gehe zu Seite und Gehe zu Prozent lehnen nun Zahlen außerhalb des Dokuments ab, statt stillschweigend woanders hin zu gehen.
* NVDA kürzt die Ankündigung nicht mehr ab, wenn ein Dokument keine Seiten hat.
* Das Drücken von OK im Inhaltsverzeichnis ohne Bewegung geht nun zum Eintrag, der bereits ausgewählt war.
* Das Inhaltsverzeichnis, die Elementliste und die Lesezeichen-Liste ruckeln oder frieren bei Büchern mit tausenden Einträgen nicht mehr ein.
* Pfeiltasten nach oben und unten merken sich nun ihre Spalte pro Dokument, statt sie beizubehalten, wenn du die Reiter wechselst.

#### Audio Books
* Die Audiowiedergabe verwendet jetzt `Control+Space` auf macOS, da `Command+Space` zu Spotlight gehört.

#### PDF-Dokumente
* Behoben: Aus Apple Pages exportierte PDFs wurden als reiner Text gelesen, ohne die Überschriften und Listen, mit denen sie geschrieben wurden.
* Behoben: PDF-Absätze und Überschriften teilten sich bei jeder Zeile auf, und Wörter teilten sich an Leerzeichen auf.
* Behoben: Nummerierte PDF-Überschriften liefen zusammen zu einer Überschrift.
* Behoben: PDFs, deren Strukturbaum zu keinem Text führt, öffneten sich leer.
* Zeilen in einer Monospace-Schriftart, wie Code, werden nicht mehr zu Absätzen zusammengefügt.
* Seitenkopf- und Fußzeilen werden auf jeder Seite von nicht markierten PDFs nicht mehr vorgelesen.
* PDFs, die ihre Seitenkopf- und Fußzeilen als normalen Text markieren, wiederholen den Titel und die Seitennummer zwischen zwei Absätzen auf jeder Seite nicht mehr.
* PDFs zeigen jetzt ihren echten Titel an, nicht ihren Dateinamen.

#### MOBI/AZW3-Bücher
* Große MOBI-Bücher erschöpfen den Speicher nicht mehr und werden nicht mehr nach 20 MB abgeschnitten.
* MOBI- und AZW3-Bücher öffnen sich jetzt viel schneller.
* MOBI-Bücher verlieren ihre Kapitelliste nicht mehr.
* Text-Verschleierung behoben, wenn MOBI-Bücher von einem Datensatz zum nächsten übergehen.

#### Webansicht
* Die Webansicht lädt große Bücher nicht mehr komplett auf einmal.
* Die Webansicht zeigt Dokumente vollständig an, wenn der Bildschirmleser sie vollständig anzeigt, statt nur einen Ausschnitt davon.

#### Andere Formate
* FictionBook-Bücher (.fb2) in windows-1251, das ist die Mehrheit, öffnen sich nun statt gar nicht gelesen zu werden.
* FictionBook-Bücher, die einen Namespace oder eine HTML-Entity verwenden, die sie nie deklariert haben, öffnen sich nun, statt als beschädigt abgelehnt zu werden.
* Bücher in Legacy-Encodings öffnen sich nun viel schneller.
* Einige chinesische Textdateien, die als unleserlicher Text geöffnet wurden, wurden behoben.
* Passwortgeschützte OpenDocument-Dateien fragen nun nach ihrem Passwort, statt als beschädigt gemeldet zu werden.
* Passwortgeschützte Legacy-PowerPoint-Dateien öffnen sich nun, und Legacy-PowerPoint-Folien verlieren ihren Text nicht mehr.
* Reine Textdateien, die mit einer `.rtf`-Erweiterung gespeichert wurden, öffnen sich nun als Text, statt mit einem Fehler zu fehlschlagen.
* RTF-Steuerwörter werden nicht mehr als Text angezeigt.

### iOS und Android

Die iOS- und Android-Apps öffnen jedes Format, das auch die Desktop-Version öffnet, und bieten:

* Vorlesen mit wählbarer Stimme, Geschwindigkeit und Tonhöhe, ein Geschwindigkeitsregler direkt in der Leseleiste und eine optionale Pause zwischen Absätzen.
* Wiedergabe von DAISY-, M4B- und MP3-Hörbüchern, die im Hintergrund und vom Sperrbildschirm aus weiterläuft.
* Navigation nach Überschriften, Seiten, Links, Tabellen, Listen und mehr über die Leseleiste, plus Inhaltsverzeichnis und Suchen.
* Ein Schlaf-Timer, Wortanzahl und Dokumentexport, plus ein Sprach-Wörterbuch auf iOS. Auf iOS erfolgt der Export über das Freigabe-Menü, sodass ein Buch in eine andere App oder zu Dateien gehen kann, in einem anderen Format oder genau wie es ist.
* Textgröße, Abstände und Optionen für kontrastreichen Text.
* Tastenkombinationen, die der Desktop-Version entsprechen.

## Version 0.9.2
* Audiobücher lassen deinen Bildschirmleser nicht mehr eine Reihe von Leerzeichen vorlesen, wenn du den Textfeld fokussierst.
* Audiobücher benennen jetzt die Datei, während du sie Abschnitt für Abschnitt durchgehst.
* Audiobücher geben jetzt ihre tatsächliche Länge an, statt zu behaupten, dass jede Datei darin 24 Stunden läuft.
* Das Schließen der Webansicht mit `Esc` wirft nach dem Folgen eines Links darin nicht mehr einen Debug-Hinweis auf.
* Das Kopieren nach „Alles auswählen" gibt dir jetzt das gesamte Dokument, statt nur des Teils davon, der gerade geladen ist.
* „Finden" springt jetzt direkt zur gefundenen Zeile, statt dich warten zu lassen, bis der Bildschirmleser das Fenster erneut vorliest, wenn der Fokus zum Buch zurückkehrt.
* EPUBs behoben, die einen verirrten ZIP64-Block trugen und sich mit „Invalid local file header" nicht öffnen ließen.
* Lange Dokumente behoben, die an ihren Anfang zurückliefen, während ein Bildschirmleser sie durchgehend vorlas.
* Links in der Webansicht führen dich jetzt zum Abschnitt, auf den sie zeigen, statt mit „File not found" zu scheitern.
* Die automatische Ankündigung „Dokument neu geladen" unterbricht deinen Bildschirmleser nicht mehr mitten im Satz, sondern wartet, bis er fertig ist.
* Das Reiter „Allgemein" des Dialogs „Einstellungen" durchlauft jetzt seine Optionen in der Reihenfolge, in der sie auf dem Bildschirm erscheinen, mit dem Updatekanal direkt nach der Option zum Suchen nach Updates.
* Windows zeigt jetzt immer „Paperback" im Menü „Öffnen mit" an, statt des vollständigen Tagline des Programms.
* „Wortanzahl" und „Dokumentinfo" zeigen jetzt, wie viele Dateien ein Audiobuch enthält, und wie lange es insgesamt läuft.

## Version 0.9.1
* Lesezeichen- und Notiztöne spielen jetzt unter macOS ab.
* DAISY-Bücher spielen ihre Audiodaten jetzt unter macOS ab, statt sie zu öffnen und ihre Zeitleiste lautlos zu verfolgen.
* Behoben: Typografische Anführungszeichen, Gedankenstriche und ähnliche Zeichen verschwanden aus RTF-Dokumenten und ließen die umgebenden Wörter zusammenlaufen.
* RTF-Bilder, die ihre Rohdaten als verschlüsselte Zeichen in das Dokument einbanden, wurden behoben.
* Das Untermenü „Zuletzt geöffnete Dokumente", das veraltete Einträge behielt, bis etwas anderes es neu erstellte, wurde behoben.
* Tastenkombinationen sind in jeder Übersetzung zurück, daher hat Russisch wieder Tastaturzugriff auf Menüs.
* Große CHM-Dokumente öffnen sich jetzt bis zu siebenmal schneller.
* Geöffnete Dokumente werden jetzt bei Windows registriert, sodass sie in der Taskleisten-Sprungliste und der Zuletzt-verwendet-Liste des Startmenüs angezeigt werden.
* Einstellungen wurde in „Einstellungen" umbenannt, um mit den mobilen Apps und auf macOS mit der Plattformkonvention übereinzustimmen.
* Paperback merkt sich jetzt sein Fenster, die Größe und den maximierten Status zwischen den Ausführungen.
* Pluralformen werden jetzt übersetzt, daher lesen sich Meldungen, die Dinge zählen, in Sprachen, die mehr als eine Form benötigen, richtig.
* Das Auswählen der ncc.html eines DAISY-Buches öffnet jetzt das vollständige Hörbuch statt nur seinen Text.
* Die Aktionsnamen des Dialogs „Tastenkombinationen anpassen" können jetzt übersetzt werden.
* Der Dokumenttitel steht jetzt an erster Stelle in der Titelleiste, sodass offene Bücher in der Taskleiste und mit Alt+Tab unterschieden werden können.
* Der Update-Dialog wird jetzt übersetzt.

## Version 0.9.0

### Hinzugefügt

#### Allgemein
* Ein CLI-Werkzeug namens pb zum schnellen Konvertieren aller von Paperback unterstützten Formate zu HTML, Markdown oder reinem Text.
* Eine Option zum Neuladen von Dokumenten, die von anderen Programmen auf der Festplatte geändert wurden.
* Eine Option „Quelltext ansehen", um den Quelltext eines Dokuments in einem neuen Reiter zu öffnen, nützlich zum Bearbeiten von Markdown beispielsweise.
* Dokumenttext wird jetzt paginiert, was bedeutet, dass du Bücher mit Millionen von Worten in nur wenigen Sekunden laden kannst. Bitte melde Besonderheiten, die du damit findest.

#### Plattformunterstützung
* ARM64-Windows-Unterstützung!
* Native macOS-Unterstützung!
* Ein Vollbildmodus-Umschalter.

#### Dialogfeld „Alle Dokumente"
* Eine Schaltfläche zum Lokalisieren, um fehlende Bücher zu finden, deren Pfad sich gerade geändert hat.
* Ein Statusfilter und eine Statusleiste, um nach Dokumentstatus zu filtern und zu sehen, wie viele Dokumente angezeigt und ausgewählt sind.
* Die Tastenkombination `Ctrl+Shift+A` zum Aufheben der Auswahl aller Dokumente.

#### Optionen und Lesbarkeit
* Ein Reiter „Lesbarkeit" mit folgenden Optionen:
    * Wortumbruch (aus „Allgemein" verschoben);
    * Tabellen innerhalb darstellen (neu in dieser Version, siehe unten);
    * Schriftart;
    * Hintergrundfarbe;
    * Zeilenabstand;
    * Abstand zwischen Absätzen;
    * Zeichenabstand;
    * Textausrichtung.
* Ein Menüelement „Wortumbruch" und eine entsprechende Tastenkombination.
* Ein Umschalter, um festzulegen, wie Tabellen angezeigt werden sollen, und einheitliche Darstellung von Tabellen über alle Dokumente hinweg.

#### Navigation
* Unterstützung für die Navigation nach Container.
* Eine Option zum automatischen Verschieben des Cursors an den Anfang der Zeile beim Navigieren zwischen Zeilen, ähnlich wie der Lesemodus in Bildschirmlesern.
* Die Tastenkombination `=` zum Ankündigen des aktuellen Prozentsatzes in einem Dokument.

#### Lesezeichen
* Temporäre Lesezeichen: Du kannst eines pro Dokument haben, und sie bleiben erhalten. Verwende Schrägstrich zum Setzen und umgekehrten Schrägstrich zum Springen dorthin.

#### Wortanzahl
* Geschätzte Lesezeit im Dialog „Wortanzahl" sowie die Möglichkeit, deine Lesegeschwindigkeit einzustellen, um diese Metrik tatsächlich nützlich zu machen.
* Wenn eine Auswahl aktiv ist, wenn du den Dialog „Wortanzahl" öffnest, wird die Anzahl der ausgewählten Wörter angezeigt.

#### Tastenkombinationen
* Die Möglichkeit, jede Tastenkombination in der App durch einen einfachen Dialog anzupassen.
* Eine konfigurierbare Tastenkombination zum Wiederherstellen von Paperback aus dem Systembereich.

#### Sprachen
* Niederländisch, Finnisch und Polnisch.

#### Exportieren
* Das Menüelement „Exportieren" wurde erweitert, um zusätzlich zu Klartext auch den Export zu HTML und Markdown zu ermöglichen.

#### Updater
* Eine Schaltfläche „Abbrechen" zum Dialog „Update wird ausgeführt".
* Das Update-Programm überprüft jetzt, dass die heruntergeladene Datei nicht manipuliert wurde.

#### Webansicht
* Die Webansicht wird jetzt bei deiner aktuellen Leseposition geöffnet.

#### DAISY-Bücher
* Unterstützung für DAISY 2.0-Bücher.
* Unterstützung für DAISY 2.02-Wiedergabe.

#### Hörbücher
* Die Möglichkeit, Hörbücher abzuspielen, derzeit mit Unterstützung von DAISY Audio (einschließlich DAISY Audio + Text) und ZIP-Dateien mit Audiodateien.
* Tastenkombinationen und Menüelemente zum Abspielen/Pausieren der Narration, zum Spulen vorwärts und rückwärts sowie zum Anpassen der Spulmenge.
* Optionen zum Synchronisieren der Leseposition mit der Audiowiedergabe, zum Festlegen der Audiospulmenge und zum Auswählen, ob das Spulen über das Ende eines Kapitels hinaus zum nächsten Kapitel fortgesetzt wird.

#### CHM-Dokumente
* Unterstützung für Listen, Listenelemente, Abbildungen und Bilder.

#### PowerPoint
* PowerPoint-Dokumente unterstützen jetzt Tabellen.

### Behoben

#### Allgemein
* Dokumente mit älteren CJK-Zeichenkodierungen wie GBK, Big5 und Shift_JIS werden nun korrekt dargestellt statt als Zeichensalat.
* „Letztes Dokument erneut öffnen" versuchte, die gebündelte Readme erneut zu öffnen.
* Der ausgewählte Tab erhielt nach einem Neustart von Paperback keinen korrekten Fokus.
* Paperbacks Umgang mit Dateien auf Windows-Netzwerklaufwerken: Das Anzeigen der Datei im Ordner konzentriert sich nun korrekt auf die Datei im Netzwerkspeicher, und die Pfade enthalten keine seltsamen Zeichen mehr.
* .paperback-Dateien werden bei der Dokumentwiederherstellung nicht mehr zwangsweise geladen; stattdessen wirst du um Bestätigung gebeten, wenn eine gefunden wird.
* Das Öffnen des enthaltenden Ordners konzentriert sich nun auf die angegebene Datei im Explorer.
* Das Öffnen der Readme berücksichtigt nun deine ausgewählte Sprache.
* Die Benutzeroberfläche von Paperback wird nun auf hochauflösenden Displays richtig skaliert.
* Das Menü wird nun korrekt aktualisiert und der Fokus wechselt zum Textsteuerelement, wenn die Hilfe in Paperback geöffnet wird.
* Umstellung auf eine viel sicherere Methode für IPC unter Windows.
* Der Titel des aktiven Dokuments wird nun angesagt, wenn zwischen Registerkarten gewechselt wird.
* Reduzierter Speicherverbrauch bei großen Dokumenten durch Halbierung der Größe der internen Zeichenindextabellen.

#### Dialogfeld „Alle Dokumente"
* Escape schließt die Dialoge „Dokumentinfo" und „Alle Dokumente" nicht.
* Die Titelleiste wird nach dem Schließen eines Dokuments aus dem Dialogfeld „Alle Dokumente" nicht aktualisiert.
* Readme.html wird nicht mehr zur Liste „Alle Dokumente" hinzugefügt, wenn es über Shift+F1 geöffnet wird.
* Das Entfernen von Dokumenten aus dem Dialogfeld „Zuletzt geöffnete Dokumente" schließt nun auch deren aktive Registerkarte.
* Der Suchfilter wird nun nach dem Entfernen eines Dokuments beibehalten.

#### Navigation
* Seitennavigation kündigt in einigen Situationen falschen Zeilentext an.
* Menü „Gehe zu Zeile", „Gehe zu Seite" und „Gehe zu Prozent" platzieren deinen Cursor bei großen Dokumenten an der falschen Position.
* Menü „Finden" und „Nächstes finden" berücksichtigen das geladene Dokumentfenster bei großen Dokumenten nicht.

#### Lesezeichen
* Lesezeichen- und Notiztöne sollten nun ordnungsgemäß nur abspielen, wenn du über ein Wort navigierst, das eines enthält.

#### Lesbarkeit
* Das Anwenden von Wortumbruch springt dich zum Anfang des Dokuments.

#### Web View
* Der Webansicht-Dialog ist nicht in der Größe anpassbar und öffnet sich mit einer sehr kleinen Anfangsgröße.
* Bilder sollten jetzt ordnungsgemäß in der eingebetteten Webansicht angezeigt werden.

#### Updater
* Der Updater zeigt den Inhalt von Markdown-Code-Tags in Versionshinweisen nun korrekt an.

#### DAISY Books
* DAISY-Bücher zeigen falsche Informationen in der Statusleiste an.
* Laden von DAISY-Büchern mit ungültigen Kodierungsdeklarationen.

#### RTF-Dokumente
* Analyse von RTF-Dokumenten mit Nicht-Lateinschrift-Zeichen.
* RTF `\pict`-Gruppen, damit eingebettete Bilddaten nicht länger in den Dokumenttext gelangen.

#### Mobi/AZW3 Books
* Filepos-Anker in Mobi-Büchern unterbrechen HTML-Tags und fügen Müll in den Buchtext ein.
* Links in älteren Mobi-Büchern.
* Erheblich verbesserte AZW3-Analyse.

#### Word-Dokumente
* Word-Dokumente mit gebietsschemaspezifischen Stilnamen rendern ihre Überschriften nicht ordnungsgemäß.

#### HTML/XHTML-Dokumente
* `dl`-, `dt`- und `dd`-Elemente erzeugen in XHTML-Dokumenten keine Zeilenumbrüche.

#### PDF-Dokumente
* Paperback greift nun auf Rohtext-Extraktion für falsch gekennzeichnete PDFs zurück.
* PDF-Dokumente, die Steuerzeichen in ihren Titeln und/oder Lesezeichen enthalten, führen beim Öffnen nicht mehr zu einem Absturz von Paperback.

## Version 0.8.5
* Seitenunterstützung für EPUB-Bücher hinzugefügt.
* Unterstützung für verschlüsselte Microsoft-Office-Dokumente hinzugefügt. Derzeit werden ältere Word-Dokumente, moderne Word-Dokumente und moderne PowerPoint-Dokumente unterstützt, ältere PowerPoint-Dokumente sind für die Zukunft geplant.
* Unterstützung für Legacy Microsoft Word-Dokumente hinzugefügt!
* Unterstützung für ältere PowerPoint-Präsentationen hinzugefügt!
* Unterstützung für MOBI- und AZW3-Bücher hinzugefügt!
* Unterstützung für getaggte PDF-Dateien hinzugefügt!
* `Ctrl+Q`-Tastenkombination zum Beenden der App hinzugefügt.
* Unterstützung für gezippte Bücher von Bookshare (sowohl DAISY als auch Word) hinzugefügt!
* Alt-Text für eingebettete Bilder sollte nun ordnungsgemäß angezeigt werden.
* CHM-Dokumente unterstützen nun ordnungsgemäß die Navigation über interne Links.
* Fehler bei „Gehe zu Seite" behoben, das um 1 verschoben war.
* Fehler behoben, dass die Esc-Taste nicht funktionierte, um den Dialog „Öffnen unter" zu schließen.
* Fehler behoben, dass das Kontextmenü des Lesers bei Rechtsklick oder der Taste Anwendungsmenü nicht angezeigt wurde.
* Fehler behoben, bei dem manchmal das falsche Dokument den Fokus erhielt, wenn Dokumente über die Befehlszeile geöffnet wurden.
* Reine Bild-PDFs werden wieder erkannt und Sie werden auf ihre Existenz hingewiesen.
* Es ist nun möglich, Bilder und Abbildungen mit `G`/`Shift+G` bzw. `F`/`Shift+F` zu navigieren.
* Paperback respektiert nun die Einstellung für den dunklen Modus der Anwendung.
* DAISY XML-Unterstützung entfernt, da sie nicht mehr benötigt wird.
* Zurückgewechselt zur nativen Win32-Navigation nach erstem Buchstaben im Baum des Inhaltsverzeichnisses.
* Der Fehlerlade-Dialog zeigt nun detailliertere Fehlermeldungen an.
* Die Webansicht wird nun viel schneller und reibungsloser geöffnet.

## Version 0.8.2
* Seitenverwaltung für RTF-Dokumente hinzugefügt!
* Ein Fehler behoben, bei dem das Öffnen der Webansicht in EPUBs mit externen Links diese automatisch aktivieren würde.
* Ein Fehler behoben, bei dem der RTF-Parser in seltenen Fällen keine Leerzeichen zwischen Wörtern einfügen würde.
* Absätze werden in einigen PDF-Dokumenten nicht mehr in mehrere kurze Zeilen aufgeteilt.
* PDF-Dokumente verfügen nun über grundlegende Link- und Überschriftennavigation!
* RTF-Tabulatoren und Zeilenumbrüche werden nun exakt so dargestellt, wie sie im Dokument erscheinen.
* Zurück zur bewährten pdfium-Bibliothek gewechselt zum Parsen von PDFs, wodurch das PDF-Rendering wieder viel zuverlässiger ist.

## Version 0.8.1
* `Ctrl+Shift+T` hinzugefügt zum Erneut öffnen des letzten geschlossenen Dokuments.
* Der Dialog „Alle Dokumente" unterstützt jetzt die Auswahl mehrerer Dokumente zum gleichzeitigen Öffnen.
* Einige Fehler im RTF-Parser behoben.
* Dateipfade mit Nicht-ASCII-Zeichen (wie das bosnische š, č, ć, ž) werden nicht mehr beschädigt, wenn eine Datei über eine zweite Paperback-Instanz geöffnet wird.
* PDF-Text wird nicht mehr in falscher Reihenfolge gelesen und der Abstand um Großbuchstaben ist jetzt korrekt.
* Langsames Laden von Dokumenten beim Öffnen großer Dateien behoben.
* Lokalisierung der Ja/Nein-Schaltflächen in Bestätigungsdialogen behoben.

## Version 0.8.0
* Japanische, vereinfachte chinesische und vietnamesische Übersetzungen hinzugefügt!
* Automatisches Update-System hinzugefügt, das deine aktuell installierte Version von Paperback ersetzt, anstatt nur die neue Version herunterzuladen!
* Optionale Soundbestätigung beim Erreichen eines Lesezeichens oder einer Notiz hinzugefügt, danke an Andre Louis für die Sounds!
* RTF-Dokumentunterstützung hinzugefügt!
* Unterstützung für DAISY-XML-Dokumente hinzugefügt.
* Unterstützung für Flat-Open-Document-Text-Dateien hinzugefügt!
* Unterstützung für Flat-Open-Document-Präsentationen hinzugefügt!
* Unterstützung für Trennzeichen mit `s` und `shift+s` hinzugefügt.
* Jede Bewegung von mehr als 300 Zeichen wird nun automatisch zum Navigationsverlauf hinzugefügt.
* Wiederherstellen des Paperback-Fensters aus dem Systembereich behoben.
* Markdown-Dokumente zeigen nun korrektes HTML in der Webansicht an, anstatt Rohtext.
* Tabellen rendern sich nun korrekt in Markdown-Dateien.
* Bildbasierte PDFs zeigen nun eine Warnung an, wenn du versuchst, eine zu laden.
* Versionsinformationen werden nun korrekt in die Paperback-Exe eingebettet.
* Optionsdialog in Registerkarten aufgeteilt für bessere Bedienbarkeit und Navigation.
* Zu Hayro für das PDF-Parsing gewechselt, was zu mehr Zuverlässigkeit, Geschwindigkeit und weniger DLLs führt.
* Gesamte App in Rust neu geschrieben. Die neue Codebasis ist sicherer, lädt Dokumente schneller und ist einfacher zu verwalten und zu erweitern.
* Das Kontextmenü des Text-Steuerelements enthält nun lesespezifische Aktionen anstelle von generischen Elementen wie Ausschneiden und Einfügen.

## Version 0.7.0
* Tabellenunterstützung für HTML- und XHTML-basierte Dokumente hinzugefügt! Navigiere mit T und Shift+T zwischen Tabellen, und drücke Enter, um eine Tabelle in einer Webansicht anzuzeigen.
* Eine grundlegende Webrendering-Funktion hinzugefügt! Drücke Ctrl+Shift+V, um den aktuellen Abschnitt deines Dokuments in einem webgestützten Renderer zu öffnen, nützlich für Inhalte wie komplexe Formatierung oder Codebeispiele.
* Eine russische Übersetzung hinzugefügt, Dank an Ruslan Gulmagomedov!
* Ein Schaltfläche „Alle löschen" zum Dialog „Alle Dokumente" hinzugefügt.
* Die Update-Prüfung zeigt nun Versionshinweise an, wenn eine neue Version verfügbar ist.
* Wiederherstellen des Fensters aus dem Systembereich behoben.
* Übersetzungen von Ja-/Nein-Schaltflächen in Bestätigungsdialogen behoben.
* Laden von Konfigurationen beim Ausführen als Administrator behoben.
* Kommentarbehandlung in XML- und HTML-Dokumenten behoben.
* TOC-Parsing in Epub 2-Büchern behoben.
* Navigation zum nächsten Element mit demselben Buchstaben im Inhaltsverzeichnis behoben.
* Das Suchdialog wird nicht mehr richtig ausgeblendet, wenn die Schaltflächen „Nächstes"/„Vorheriges" verwendet werden.
* Epub-TOC wirft dich gelegentlich zum falschen Element.
* Verschiedene Probleme bei der Whitespace-Behandlung in XML-, HTML- und pre-Tags behoben.
* Fehler um eins bei der Link-Navigation behoben.
* Manche Bücher haben nachgestellte Leerzeichen in ihren Zeilen.
* Verschiedene Parser-Probleme behoben.
* Lesezeichen-bezogene Menüelemente sowie die Elementliste sind nun ordnungsgemäß deaktiviert, wenn kein Dokument offen ist.
* Listenbehandlung in verschiedenen Dokumentformaten verbessert.
* Der Übersetzungs-Workflow für Mitwirkende verbessert.
* Viele interne Umstrukturierungen, wobei die meiste Geschäftslogik der Anwendung von C++ nach Rust verschoben wurde, um Leistung und Wartbarkeit zu verbessern.

## Version 0.6.1
* Unterstützung für passwortgeschützte PDFs hinzugefügt!
* Ein sehr grundlegendes Feature zum Navigieren zur vorherigen/nächsten Leseposition hinzugefügt. Wenn du die `Enter`-Taste auf einen internen Link drückst und dieser deine Cursorposition verschiebt, wird diese Position jetzt gespeichert und kann mit `Alt+Left`/`Alt+Right` angesteuert werden.
* Eine Elementeliste hinzugefügt! Sie zeigt derzeit nur einen Baum aller Überschriften in deinem Dokument oder eine Liste von Links, es gibt aber Pläne, sie in Zukunft zu erweitern.
* Eine Option hinzugefügt, um Paperback standardmäßig im maximierten Modus zu starten.
* Links in einigen EPUB-Dokumenten funktionieren jetzt korrekt.
* Parsing von EPUB-Inhaltsverzeichnissen mit relativen Pfaden korrigiert.
* Einige EPUB-Dokumente zeigen jetzt korrekt einen Titel oder Autor an.
* Die Titel einiger EPUB-Kapitel werden jetzt korrekt im Inhaltsverzeichnis-Dialog angezeigt.
* Du kannst jetzt die Leertaste verwenden, um die OK/Abbrechen-Schaltflächen im Inhaltsverzeichnis-Dialog zu aktivieren.
* Die Behandlung von Überschriften in Word-Dokumenten verbessert.
* Du erhältst jetzt gesprochenes Feedback, wenn die Liste der zuletzt geöffneten Dokumente leer ist, wenn du versuchst, den Dialog zu öffnen.

## Version 0.6.0
* Eine neue Option zum Anzeigen des Menüs „Gehe zu" in einer viel kompakteren Form wurde dem Optionsdialog hinzugefügt, standardmäßig aktiviert.
* Eine Option hinzugefügt, um die Navigation nach strukturellen Elementen zirkulär zu machen.
* Eine Option zum Menü „Werkzeuge" hinzugefügt, um den Ordner des aktuell fokussierten Dokuments zu öffnen.
* Ein ziemlich einfaches, aber sehr effektives Aktualisierungssystem hinzugefügt.
* Eine grundlegende Schlafzeitgeberfunktion hinzugefügt, zugänglich mit `Ctrl+Shift+S`.
* Unterstützung zum Analysieren von FB2-eBooks hinzugefügt!
* Unterstützung zum Analysieren von OpenDocument-Präsentationen hinzugefügt!
* Unterstützung zum Analysieren von OpenDocument Text-Dateien hinzugefügt!
* Lesezeichen können nun dazu verwendet werden, eine ganze Zeile zu markieren oder nur einen bestimmten Text zu kennzeichnen. Wenn du keine Auswahl aktiv hast, wenn du ein Lesezeichen setzt, verhält sich das wie vor 0.6, und es markiert die ganze Zeile. Wenn du aber etwas Text auswählst, wird nur dieser Text im Lesezeichen enthalten sein.
* Lesezeichen können nun optionale Textnotizen haben! Navigiere zwischen Lesezeichen mit Notizen mit `N` und `Shift+N`, oder öffne den Lesezeichen-Dialog mit allen Lesezeichen, nur Notizen oder nur Nicht-Notizen mit bestimmten Hotkeys.
* Lesezeichen im Lesezeichen-Dialog haben nicht länger ein nerviges „Lesezeichen x"-Präfix.
* EPUB-Bücher mit HTML-Inhalten, die XML vortäuschen, werden nun korrekt behandelt.
* Laden großer Markdown-Dokumente behoben.
* Drücken der Leerzeile im Inhaltsverzeichnis-Baumansicht aktiviert die OK-Schaltfläche behoben.
* Behandlung von Leerzeichen am Anfang von `pre`-Tags in HTML- und XHTML-Dokumenten behoben.
* Textsteuerung erhält manchmal keinen Fokus zurück, wenn zur Paperback-Fenster zurückgekehrt wird, behoben.
* Textfeld im Dialog „Gehe zu Prozent" aktualisiert den Schieberegler-Wert nicht behoben.
* Rendering von benutzerdefinierten HTML-IDs in Markdown-Dokumenten behoben.
* HTML in Markdown-Codeblöcken wird nun korrekt dargestellt.
* Wenn ein Buch mit einem Befehlszeilenparameter geladen wird, während eine vorhandene Paperback-Instanz läuft, erhältst du keinen Fehler mehr, wenn das Laden des Dokuments länger als `5 Sekunden` dauert.
* Wenn Paperback als Administrator ausgeführt wird, wird die Konfiguration nun korrekt geladen und gespeichert.
* Es ist nun möglich, ein Lesezeichen direkt im Lesezeichen-Dialog zu löschen.
* Es ist nun möglich, deine Lesezeichen und Leseposition für ein bestimmtes Dokument zu importieren und zu exportieren. Die generierte Datei wird nach der Datei mit einer `.paperback`-Erweiterung benannt. Wenn eine solche Datei beim Laden in demselben Verzeichnis wie eine Datei gefunden wird, wird sie automatisch geladen. Ansonsten kannst du sie manuell mit einem Element im Menü „Werkzeuge" importieren.
* Links in Dokumenten werden nun vollständig unterstützt! Verwende `K` und `Shift+K`, um vorwärts und rückwärts durch sie zu bewegen, und drücke `Enter`, um einen zu öffnen/zu aktivieren.
* Viele interne Umstrukturierungen, die die App schneller und die Binärdatei kleiner machen.
* Markdown-Inhalte werden nun vorverarbeitet, um vor dem Rendern CommonMark-konform zu sein.
* Navigation nach Listen und ihren Elementen wird nun vollständig unterstützt! Verwende `L` und `Shift+L`, um nach Listen selbst zu gehen, und `I` und `Shift+I`, um durch Listenelemente zu gehen.
* Numpad-Löschen funktioniert nun zusätzlich zu normalem Löschen zum Entfernen von Dokumenten aus der Registerleiste.
* Paperback kann sich nun optional in dein System-Tray minimieren! Diese Option ist standardmäßig deaktiviert, aber das Aktivieren bewirkt, dass die Minimierungsoption im Systemmenü Paperback in dein Tray versetzt, wo es durch Klick auf das erzeugte Symbol wiederhergestellt werden kann.
* Paperback ist nun vollständig übersetzbar! Die Liste der Sprachen, die es unterstützt, ist derzeit ziemlich klein, wächst aber ständig!
* Paperback hat nun eine offizielle Website unter [paperback.dev](https://paperback.dev)!
* PPTX-Dokumente zeigen nun ein grundlegendes Inhaltsverzeichnis mit allen Folien.
* Der vollständige Pfad zum geöffneten Dokument wird nun im Dialog „Dokumentinfo" angezeigt.
* Das Installationsprogramm enthält nun eine Option, die Readme nach der Installation im Browser zu öffnen.
* Die Liste der zuletzt geöffneten Dokumente wurde dramatisch erweitert! Anstatt dir einfach die letzten 10 Dokumente, die du geöffnet hast, zu zeigen, zeigt sie dir nun eine anpassbare Anzahl mit den restlichen Dokumenten, auf die du jemals zugegriffen hast, zugänglich über einen kleinen Dialog.
* Verschiedene kleine Verbesserungen an den Parsern insgesamt, einschließlich des Einfügens einer Leerzeile zwischen Folien in PPTX-Präsentationen, Behebung der Zeilenumbruchbehandlung in Absätzen in Word-Dokumenten und Hinzufügung von Aufzählungszeichen zu Listenelementen.

## Version 0.5.0
* Microsoft Word-Dokumente werden jetzt unterstützt!
* Unterstützung für PowerPoint-Präsentationen hinzugefügt!
* Bestimmte Menüelemente werden jetzt korrekt deaktiviert, wenn keine Dokumente geöffnet sind.
* Die Ausrichtung des Schiebereglers in „Gehe zu Prozent" wurde korrigiert.
* Das Inhaltsverzeichnis in EPUB-Büchern mit URL-codierten Dateipfaden und/oder Fragment-IDs wurde korrigiert.
* Whitespace wird aus XHTML-Überschriften nicht mehr auf merkwürdige Weise entfernt.
* Die Verarbeitung von Whitespace in verschachtelten Pre-Tags in HTML-Dokumenten wurde korrigiert.
* HTML- und Markdown-Dokumente unterstützen jetzt die Inhaltsverzeichnis-Funktion! Wenn du ein HTML-/Markdown-Dokument lädst, erstellt Paperback sein eigenes Inhaltsverzeichnis aus der Struktur der Überschriften in deinem Dokument und zeigt es dir im Dialog `Ctrl+T` an.
* HTML-Dokumente zeigen jetzt den Titel an, wie er im Title-Tag festgelegt ist, falls dieser vorhanden ist. Andernfalls wird weiterhin der Dateiname ohne Erweiterung verwendet.
* Von UniversalSpeech auf Live-Region zur Sprachausgabe umgestellt. Das bedeutet, dass keine Bildschirmleser-DLLs mehr mit dem Programm ausgeliefert werden und mehr Bildschirmleser unterstützt werden, wie z. B. Microsoft Narrator.
* Zip-Bibliotheken gewechselt, um das Öffnen einer breiteren Palette von EPUB-Büchern zu ermöglichen.
* Der Dialog, der dich fragt, ob du dein Dokument als Klartext öffnen möchtest, wurde komplett überarbeitet und ermöglicht es dir jetzt, dein Dokument als Klartext, HTML oder Markdown zu öffnen.
* Der Dialog „Gehe zu Prozent" enthält jetzt ein Textfeld, mit dem du manuell einen Prozentsatz eingeben kannst, um dorthin zu springen.
* Der HTML-Parser erkennt jetzt dd, dt und dl als Listenelemente.
* Das Inhaltsverzeichnis in EPUB-Büchern wird jetzt wieder exakt erhalten.
* Das Unicode-Leerzeichen wird jetzt beim Entfernen von Leerzeilen berücksichtigt.
* Du wirst nicht mehr jedes Mal gefragt, wie du eine unbekannte Datei öffnen möchtest, sondern nur beim ersten Mal.

## Version 0.4.1
* Dem Installer wurde ein optionales Startsymbol für das Startmenü hinzugefügt.
* Das Inhaltsverzeichnis sollte jetzt in einigen Fällen übersichtlicher sein. Wenn du beispielsweise ein untergeordnetes Element und ein übergeordnetes Element mit demselben Text an derselben Position hast, wird dir jetzt nur das übergeordnete Element angezeigt.
* Das Inhaltsverzeichnis in bestimmten CHM-Dokumenten wurde korrigiert.
* Das Inhaltsverzeichnis in EPUB-3-Büchern mit absoluten Pfaden wurde korrigiert.
* CHM-Dokumente sollten jetzt ihren Titel wie in der Metadaten-Datei festgelegt anzeigen.

## Version 0.4.0
* CHM-Dateien werden jetzt unterstützt!
* Lesezeichen-Unterstützung hinzugefügt! Du kannst beliebig viele Lesezeichen in beliebig vielen Dokumenten haben. Du kannst mit `b` und `Shift+b` vorwärts und rückwärts durch sie springen, eins mit `Ctrl+Shift+b` setzen und mit `Ctrl+b` einen Dialog öffnen, um zu einem bestimmten Lesezeichen zu springen.
* Ein Installationsprogramm wurde neben der portablen ZIP-Datei hinzugefügt! Das Installationsprogramm installiert Paperback in dein Verzeichnis „Program Files" und richtet automatisch Dateizuordnungen für dich ein.
* Textdateien mit BOMs sollten nun korrekt dekodiert werden, und die BOM wird nicht mehr am Anfang des Textes angezeigt.
* Viel mehr Informationen wurden zur Statusleiste hinzugefügt. Sie zeigt dir nun deine aktuelle Zeile, das Zeichen und deinen Lese-Prozentsatz an.
* HTML-Kommentare sowie der Inhalt von script- und style-Tags werden nicht mehr in der Textausgabe angezeigt.
* Wenn du einen relativen Pfad an Paperback in der Befehlszeile übergibst, wird er nun korrekt aufgelöst.
* Prozentuale Bewegung wird nun durch einen eigenen schieberegelgestützten Dialog behandelt, der mit `Ctrl+Shift+g` aufgerufen werden kann.
* Dokumente ohne bekannte Titel oder Autoren erhalten nun immer einen Standard.
* Die Logik zum Speichern der Leseposition ist nun viel intelligenter und sollte nur noch schreiben, wenn es absolut notwendig ist.
* Das Dokument, auf das du dich konzentriert hast, als du Paperback geschlossen hast, wird nun über Neustarts der Anwendung hinweg beibehalten.
* Die Eingabe in die Dialoge „Gehe zu Zeile" und „Gehe zu Seite" sollte nun strenger bereinigt werden.
* Navigation im Inhaltsverzeichnis in EPUB-3-Büchern mit relativen Pfaden in ihren Manifesten wurde behoben.

## Version 0.3.0
* Inhaltsverzeichnis in EPUB-Büchern mit URL-codierten Manifesten korrigiert.
* Überschrift-Navigation in HTML-Dokumenten mit mehrbyte Unicode-Zeichen korrigiert.
* Hohe CPU-Auslastung in Dokumenten mit langen Titeln aufgrund einer Regression in wxWidgets korrigiert.
* Laden von UTF-8-Textdateien korrigiert.
* Verschachtelte TOC-Elemente in EPUB-Büchern korrigiert, die den Cursor an die falsche Position setzen.
* Absturz beim Beenden der Anwendung in bestimmten Fällen korrigiert.
* Kontrollkästchen im Dialogfeld „Optionen" hinzugefügt, um Wortumbruch zu aktivieren oder zu deaktivieren!
* Es ist jetzt möglich, Paperbacks Entwicklung zu unterstützen, entweder über den neuen Spendeneintrag im Hilfemenü oder über den Link „Sponsor this project" am unteren Ende der Hauptseite des GitHub-Repositoriums.
* Markdown-Dokumente haben jetzt immer einen Titel, und Paperback sollte jetzt praktisch jede Markdown-Datei laden können.
* PDF-Dokumente haben jetzt immer einen Titel, auch wenn die Metadaten fehlen.
* PDF-Bibliotheken zu denen in Chromium verwendeten gewechselt, was zu viel zuverlässigerem PDF-Parsen insgesamt führt.
* Du kannst jetzt nur noch eine Instanz von Paperback gleichzeitig ausführen. Die Ausführung von paperback.exe mit einem Dateinamen, während es bereits ausgeführt wird, öffnet dieses Dokument in der bereits ausgeführten Instanz.
* Du kannst jetzt die Löschtaste auf ein Dokument in der Registerkarte drücken, um es zu schließen.

## Version 0.2.1
* Die Gesamtzahl der Seiten wurde zur Seitennummer im Dialog „Gehe zu Seite" hinzugefügt.
* Mit der Tabulatortaste kannst du vom Dokumentinhalt zu deiner Liste geöffneter Dokumente wechseln.
* Der Fehler wurde behoben, dass die Tastenkombinationen für Überschriften manchmal zuletzt geöffnete Dokumente öffneten, wenn du genug davon hattest.
* Paperback entfernt nun unnötige bedingte Trennstriche aus der Textausgabe.
* Der Fehler wurde behoben, dass die Navigation nach Überschriften dich manchmal auf das falsche Zeichen setzte.

## Version 0.2.0
* Unterstützung für Markdown-Dokumente hinzugefügt!
* Unterstützung für PDF-Dokumente hinzugefügt, einschließlich der Möglichkeit, zwischen Seiten zu navigieren!
* Tastenkombinationen zum Navigieren nach Überschriften in HTML-Inhalten hinzugefügt, einschließlich EPUB-Bücher und Markdown-Dokumente. Diese Tastenkombinationen wurden so gestaltet, dass sie ähnlich wie ein Bildschirmleser funktionieren.
* Laden von EPUBs mit URL-codierten Dateinamen in ihren Manifesten behoben.
* Laden von EPUB-3-Büchern mit darin eingebettetem XHTML behoben.
* Eine Meldung wird jetzt gesprochen, wenn das Dokument kein Inhaltsverzeichnis oder keine Abschnitte unterstützt, anstatt die Menüelemente zu deaktivieren.
* Menü „Zuletzt geöffnete Dokumente" hinzugefügt! Es speichert derzeit deine letzten 10 geöffneten Dokumente, und das Drücken von `Enter` auf einem dieser Dokumente öffnet es zum Lesen.
* Den Dialog „Finden" komplett umgeschrieben, um ihn viel einfacher zu verwenden, und gleichzeitig einen Verlauf der letzten 25 Suchen und Unterstützung für reguläre Ausdrücke hinzugefügt!
* Zuvor geöffnete Dokumente werden jetzt über Neustarts der Anwendung hinweg gespeichert. Dies ist über den neuen Eintrag „Optionen" im Menü „Werkzeuge" konfigurierbar.
* `Shift+F1` hinzugefügt zum direkten Öffnen der Readme-Datei in Paperback selbst.

## Version 0.1.0
* Erstveröffentlichung.
