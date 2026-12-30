<!-- machine-translated from doc/readme.md (source-hash: ac4ca499d080f25a; sections: dac496c9,18e87931,7468e0be,c866148d,1387e8b7,cc45f088,b8d2b5fb,61da175c,cc050e36,c991651a,c0301694,d3762a01,e9860ee8,32398ebd); please review and edit as needed -->

# Paperback – Version 1.3

## Einleitung

Paperback ist ein Reader für E-Books, Dokumente und Hörbücher. EPUBs, PDFs, Word-Dateien und mehr werden nebeneinander in Tabs geöffnet, und du navigierst, durchsuchst und setzt Lesezeichen in allen mit denselben Befehlen. Außerdem kann Paperback jedes davon laut vorlesen.

Paperback funktioniert vollständig mit Bildschirmlesern, richtet sich aber nicht nur an blinde Leser: Schriftart, Schriftgröße, Farben und Abstände lassen sich nach deinen Wünschen einstellen.

## Systemanforderungen

Paperback läuft unter Windows 10 und neuer, macOS 15 und neuer sowie auf den meisten Linux-Systemen. Auf iPhone und iPad wird iOS 17 oder neuer benötigt, unter Android Android 7 oder neuer. Die Apps für Smartphones sind im App Store und bei Google Play erhältlich.

## Funktionen

* Muss nichts weiter installiert werden, um mit dem Lesen zu beginnen.
* Große Bücher öffnen sich in einem Augenblick, auch auf einem alten Computer.
* Hält beliebig viele Dokumente in Registerkarten geöffnet.
* Speichert die genaue Leseposition in jedem Dokument.
* Merkt sich optional, welche Dokumente geöffnet waren, und stellt sie beim nächsten Start wieder her.
* Bietet Navigationsfunktionen ähnlich denen im Webbrowser-Modus vieler Bildschirmleser, um schnell und einfach durch Dokumente zu navigieren.
* Enthält einen robusten Suchdialog mit Funktionen wie Verlauf und Unterstützung für reguläre Ausdrücke.
* Kann vollständig portabel ausgeführt oder mit automatisch eingerichteten Dateizuordnungen installiert werden.
* Öffnet mehr als zwanzig Formate, aufgelistet unter „Aktuell unterstützte Dateitypen“.
* Richtet ein Buch so ein, dass es sich angenehm mit den Augen lesen lässt: Bilder an ihrer Stelle, Abstand um Überschriften, eine optionale papierfarbene Seite und, unter Einstellungen > Darstellung, Zeilen, die auf etwa so viele Zeichen begrenzt werden, wie du möchtest, und die ein Bildschirmleser dann ebenfalls Zeile für Zeile liest.
* Liest jedes Dokument laut vor, mit der Stimme deiner Wahl, so schnell oder langsam, wie du möchtest.
* Spielt Hörbücher mit verstellbarer Geschwindigkeit ab, und Lesezeichen merken sich die genaue Zeit.
* Liest eingescannte PDF-Seiten mit der in Windows und macOS integrierten Texterkennung oder mit Tesseract unter Linux.
* Scannt Papierdokumente von einem Flachbettscanner oder Dokumenteneinzug, spricht dabei jeden Schritt laut an und liest sie mit Texterkennung.
* Lesezeichen und Notizen, damit du deine Stelle markieren und später zu ihr zurückkehren kannst.
* Jede Tastenkombination kann geändert werden.
* Öffnet Dokumente direkt aus http- und https-Links und lädt sie erneut herunter, wenn du sie erneut öffnest oder `F5` drückst, wobei die Leseposition und Lesezeichen erhalten bleiben. Beim Wiederherstellen der geöffneten Dokumente werden die Dokumente aus Links, die 2 MB oder kleiner waren, erneut heruntergeladen.
* Wird mit `pb` ausgeliefert, einem Befehlszeilentool, das alle unterstützten Dokumente in HTML, Markdown oder Klartext konvertiert. Es verarbeitet beliebig viele Dokumente, erweitert `*.pdf` und ähnliches selbst, sodass derselbe Befehl unter Windows funktioniert, und kann pro Dokument eine Datei in einem Ordner schreiben, um mehrere gleichzeitig zu konvertieren (mit `--jobs` wird festgelegt, wie viele). Es kann auch eine Liste von Dokumenten aus einer Datei oder von stdin mit `--files-from` lesen und Dokumente direkt aus http- und https-Links konvertieren.
* Konvertiert Dokumente mit Scribe für Dokumente, Pneuma Solutions’ Barrierefreiheitsdienst, unter Windows und macOS, und liest das Ergebnis, während es ankommt.

## Bildschirmleser-Kompatibilität

Paperback funktioniert gut mit allen gängigen Bildschirmlesern. Es gibt jedoch zwei bekannte Probleme für JAWS-Benutzer.

### JAWS und Braillezeilen

Wenn du JAWS mit einer Braillezeileverwendest, kann es sein, dass lange Absätze gekürzt werden, wenn du mit den Navigationstasten deiner Zeile vorwärts blätterst. Auch der Befehl zum Vorlesen des aktuellen Absatzes ist betroffen. Dies ist ein Fehler in der Verarbeitung des RICHEDIT50W-Textsteuerelements durch JAWS und nicht etwas in Paperback selbst – ein Fehler, bei dem es angesichts von Visperos Begeisterung für die Reaktion auf Probleme mit Open-Source-Software lange gedauert hat, bis eine Korrektur verfügbar war.

Die Umgehungslösung, die schließlich nach Monaten des Wartens durch die JAWS-Diskussionsgruppe bekannt wurde, besteht darin, `paperback.jcf` zu bearbeiten und „Braille Presentation and Panning“ auf „Always use DOM if available“ (Immer DOM verwenden, falls verfügbar) einzustellen. Du möchtest auch „Pan Text by Paragraph“ aktivieren, sonst bleibt deine Zeile beim aktiven Absatz stehen, statt voranzurücken. Mit beiden Einstellungen sollte das Blättern korrekt funktionieren.

### JAWS und Paperbacks Meldungen

Paperback gibt Meldungen wie „Keine Seiten.“ oder „Dieses Dokument hat kein Audio.“ als Barrierefreiheitsmitteilungen aus, die es dem Bildschirmleser ermöglichen, diese über seine anderen Ausgaben zu sprechen. JAWS reagiert auf diese nur, wenn „Enable accessible notification events“ (Barrierefreiheitsmitteilungen aktivieren) für die Anwendung eingeschaltet ist, und auf manchen Computern ist das nicht der Fall.

Wenn JAWS nichts sagt, wenn du eine Taste drückst, die etwas mitteilen sollte, öffne die Einstellungen mit Paperback im Vordergrund (`Insert+6`), suche nach „notification“, und aktiviere „Enable accessible notification events“. Das schreibt die Einstellung in `paperback.jcf`, sodass sie nur auf Paperback angewendet wird.

## Aktuell unterstützte Dateitypen

Paperback unterstützt die folgenden Formate und Dateitypen:

* Audiodateien (`.flac`, `.ogg`, `.oga`, `.opus`, `.wav`, `.aif`, `.aiff`), in Kapitel unterteilt, wenn eine FLAC-, Ogg- oder Opus-Datei welche enthält
* BARD-Braille-Bücher aus der National Library Service, gelesen als ein Buch aller ihrer Bände, rückübersetzt mit dem im Paket benannten Braille-Code (die `.zip`-Datei, die BARD herunterlädt, oder deren `.bopf` nach dem Entpacken)
* Braille Ready Files und Portable Embosser Format-Bücher, rückübersetzt in Druck mit der von dir gewählten Braille-Tabelle (`.brf`, und `.brl` von Duxbury und MicroBraille, `.pef`). Ein englisches Buch wird in dem Code gelesen, in dem es vorliegt, EBAE oder UEB, auch wenn deine Tabelle der andere ist, da die Datei nicht angibt, welcher es ist. Mit Ansicht > Brailleschrift wird der Code für ein einzelnes Buch von Hand festgelegt.
* Japanische Braille-Dateien von BES und den Editoren, die es schreiben, rückübersetzt in Kana mit dem japanischen Braille-Übersetzer von [MOMO](https://github.com/ji6czd/momo) (`.bes`, `.bet`). Kanji können nicht zurückgewonnen werden, da beim Übertragen eines Textes in Braille nur seine Lesung erhalten bleibt. Zeilen, die der Übertragende als Überschriften markiert hat, sind auch in Paperback Überschriften und bilden das Inhaltsverzeichnis.
* Comic-Book-Archive (`.cbz`, `.cbr`)
* CHM-Hilfedateien (`.chm`)
* DAISY-Bücher (`.opf`, `.zip`)
* eBraille-Bücher, gelesen in Druck, wenn sie ihn enthalten, andernfalls rückübersetzt mit dem benannten Braille-Code (`.ebrl`, oder die `.opf` einer nicht gezippten Datei)
* EPUB-Bücher (`.epub`, oder die `.opf` einer nicht gezippten Datei)
* FB2-eBooks (`.fb2`)
* GNU Info-Manuale (`.info`, gezippt oder nicht, und geteilte Manuale, die von einem ihrer Teile aus geöffnet werden)
* HTML-Dokumente (`.htm`, `.html`, `.shtml`, `.xhtml`)
* Kurzweil 1000-Bücher, mit ihren Lesezeichen als Inhaltsverzeichnis, ihren Links und ihren Textnotizen (`.kes`)
* Handbuchseiten, sowohl `man` als auch BSD `mdoc` (`.1` bis `.9`, `.man`, `.roff` und die gezippten Varianten von jedem)
* Markdown-Dokumente (`.md`, `.markdown`, `.mdx`, `.mdown`, `.mdwn`, `.mkd`, `.mkdn`, `.mkdown`, `.ronn`)
* Microsoft Word-Dokumente (`.docx`, `.docm`, `.doc`)
* M4B-Hörbücher (`.m4b`)
* MOBI/Kindle-Bücher (`.mobi`, `.azw`, `.azw3`)
* MP3-Hörbücher (`.mp3`)
* OpenDocument-Präsentationen (`.odp`, `.fodp`)
* OpenDocument-Textdateien (`.odt`, `.fodt`)
* OS/2-Hilfedateien und -bücher mit ihren Bildern (`.inf`, `.hlp`)
* PDF-Dokumente (`.pdf`)
* Qt-Hilfedateien, die Dokumentation, die Qt Assistant und Qt Creator lesen, etwa die von Qt und CMake selbst (`.qch`)
* QRead-Bücher, die Kopien, die QRead von jedem geöffneten Buch speicherte (`.qrd`)
* PowerPoint-Präsentationen (`.pptx`, `.pptm`, `.ppt`)
* RAR-Archive von Büchern, die sich wie eine ZIP öffnen, mit einer Liste zur Auswahl, wenn eines mehrere enthält (`.rar`)
* reStructuredText-Dokumente (`.rst`, `.rest`)
* RTF-Dokumente (`.rtf`)
* Windows Write-Dokumente (`.wri`)
* WinHelp-Dateien (`.hlp`)
* XPS- und OpenXPS-Dokumente (`.xps`, `.oxps`)
* Reine Text- und Protokolldateien (`.txt`, `.log`)

## Dokumente scannen

Menü „Datei“ > „Dokument scannen“ scannt Papier mit deinem Scanner und öffnet es als Dokument, das du lesen, durchsuchen und exportieren kannst. Paperback nutzt die Scan-Unterstützung deines Systems: Windows Image Acquisition unter Windows, Image Capture auf macOS und SANE unter Linux. Netzwerk-Scanner, die mit der Scan-App deines Systems funktionieren, funktionieren auch hier, ohne zusätzliche Treiber. Es wird nie ein Scanner-Fenster angezeigt: Paperback kündigt stattdessen jeden Schritt an.

### Scanner auswählen

Beim ersten Mal sucht Paperback nach Scannern, was einige Sekunden dauern kann, und listet sie auf. Danach verwendet es den zuletzt benutzten Scanner, sodass ein Scan ein Menüeintrag und ein Druck auf Enter ist. Um einen anderen Scanner zu verwenden, wähle „Weitere Scanner suchen“ im Menü „Dokument scannen“.

Im Menü „Dokument scannen“ wählst du:

* Quelle: Flachbett (das Glas), Dokumenteneinzug, eine Seite oder Dokumenteneinzug, beide Seiten. Nur die Quellen, die dein Scanner hat, werden aufgelistet.
* Farbe: Graustufen (Standard) oder Farbe. Texterkennung liest Graustufen und Farbe gleich gut, und Graustufen-Seiten sind ein Drittel der Größe.
* Auflösung: 300 DPI standardmäßig, was für Texterkennung optimal ist. Nicht jeder Scanner bietet jede Auflösung an; falls deiner nicht, teilt dir Paperback das mit.
* Leere Seiten überspringen für den Dokumenteneinzug. Es ist aus, bis du es anschaltest. Siehe unten.

Paperback merkt sich diese Einstellungen für jeden Scanner separat.

### Scannen vom Flachbett

Lege eine Seite mit der Vorderseite nach unten auf das Glas und wähle Scannen. Paperback scannt sie, liest sie mit Texterkennung, öffnet das Dokument und teilt dir die Seitennummer und die Anzahl der gefundenen Worte mit, zum Beispiel „Seite 1: 245 Worte.“ Für Sprachen ohne Leerzeichen zwischen Worten, wie Chinesisch, Japanisch oder Thai, zählt es stattdessen Zeichen. Lege dann die nächste Seite auf das Glas und drücke Enter, um sie zu scannen, oder drücke Escape, um zu beenden. Wenn du fertig bist, wirst du zum Dokument gebracht, auf der ersten Seite.

### Scannen aus dem Dokumenteneinzug

Lege die Seiten ein und wähle Scannen. Paperback scannt sie alle, kündigt die erste Seite an, während ihr Text gelesen wird, und sagt dann alle paar Sekunden an, wie viele Seiten es bislang hat, damit die Sprachausgabe nicht hinter dem Einzug zurückbleibt. Jede Seite wird behalten; eine mit nichts darauf wird als scheinbar leer vermerkt, da sie möglicherweise verkehrt herum liegt. Wenn der Einzug leer ist, teilt es dir mit, wie viele Seiten gescannt wurden, gefolgt von allem, das es bei einzelnen Seiten bemerkt hat (gedreht, leer, nicht ausgerichtet). Um mehr Seiten in das gleiche Dokument zu scannen, lege sie ein und drücke Enter; drücke Escape zum Beenden. Wenn du Escape drückst, während der Einzug noch scannt, fragt Paperback nach, bevor es stoppt.

Dokumenteneinzug, beide Seiten scannt die Vorder- und Rückseite jedes Blattes und behält beide.

Wenn du „Leere Seiten überspringen“ aktivierst, lässt Paperback die leeren Seiten oder Seitenseiten aus, sodass ein einseitig bedruckter Stapel nur mit seinen bedruckten Seiten herauskommt, und bei beidseitigem Scan ebenso, wie auch immer du ihn eingelegt hast. Eine Seite zählt als leer, wenn sie keine Tinte darauf hat oder wenn ihre einzige Tinte ein Durchschlag von der anderen Seite dünnen Papiers ist. Eine Seite mit Tinte, die die Texterkennung nicht lesen kann, etwa ein Foto, Handschrift, eine Zahlentabelle oder eine Sprache, für die die Texterkennung nicht eingerichtet ist, wird behalten und als ohne gefundenen Text vermerkt. Die Option ist standardmäßig deaktiviert, da eine Seite mit nur einer schwachen Unterschrift immer noch leer aussehen könnte. Wenn sie aktiviert ist, fasst Paperback am Ende zusammen, etwa „5 Blätter, 7 Seiten, 3 leere Seiten übersprungen.“ Wenn mehrere Seiten hintereinander Tinte haben, aber keinen lesbaren Text, erwähnt Paperback, dass die Sprache der Texterkennung möglicherweise nicht zum Dokument passt.

Das Dokument öffnet sich, nachdem die erste Seite gelesen wurde, und später erscheinen darin weitere Seiten, während sie gelesen werden, sodass du sehen kannst, was bereits vorhanden ist, während der Rest gescannt wird. Während das Fenster „Scannen“ offen ist, wird das Dokument etwa alle Sekunde aktualisiert; nachdem du es schließt, werden die noch gelesenen Seiten hinzugefügt, sobald sie alle fertig sind, sodass sich der Text unter deinem Cursor während des Lesens nicht ändert, und Paperback teilt dir dann die endgültige Seitenzahl mit. Bis dahin kannst du den Scan nicht speichern oder schließen, und das Beenden fragt nach, da die letzten Seiten verloren gingen.

Wenn eine Seite nicht gespeichert werden kann, etwa weil der Speicherplatz voll ist, stoppt Paperback den Scan und teilt dir das mit; die Seiten davor sind sicher.

### Wenn eine Seite Aufmerksamkeit erfordert

Paperback teilt dir in klaren Worten mit, wenn etwas an einer Seite falsch aussieht:

* Eine Seite, die kopfüber oder seitwärts liegt, wird automatisch richtig herum gedreht, und Paperback sagt dir das kurz an, zum Beispiel „Seite 3 war kopfüber; korrigiert.“ Du musst nichts tun.
* Eine leere Seite ist normalerweise eine, die mit der Rückseite nach oben liegt. Auf dem Flachbett hält Paperback an und fragt: Drehe die Seite um und wähle Erneut scannen, oder wähle Überspringen, um sie auszulassen. Aus dem Dokumenteneinzug wird eine leere Seite behalten und als leer aussehend angekündigt, es sei denn, Leere Seiten überspringen ist aktiv, dann wird sie ausgelassen und gezählt.
* Sehr wenig Text oder Text, der die Kante des Scans berührt, kann bedeuten, dass die Seite nicht richtig ausgerichtet ist. Paperback sagt dir das, hält aber nicht an: Auf dem Flachbett erscheint neben Nächste Seite scannen eine Schaltfläche Erneut scannen. Richte die Seite gerade und wähle Erneut scannen, um sie an ihrer Stelle erneut zu scannen, oder drücke einfach Enter, um zur nächsten Seite zu gehen. Aus dem Dokumenteneinzug teilt es dir mit, welche Seite es war.

### Speichern der gescannten Inhalte

Ein neuer Scan ist eine laufende Arbeit, die im Ordner `scans` in Paperbacks Einstellungsordner gespeichert ist, bis du ihn speicherst. Um ihn zu behalten, wähle Datei > Scan speichern unter und wähle den Speicherort. Er wird als Comic-Book-Archiv (`.cbz`) der Seiten bilder gespeichert, das Paperback und andere Comic-Reader öffnen. Der von Paperback erkannte Text wird im Archiv neben jeder Seite gespeichert, sodass das erneute Öffnen, auch auf einem anderen Computer, die Texterkennung nicht erneut durchführt; andere Comic-Reader ignorieren ihn einfach. Nach dem Speichern ist die gespeicherte Kopie diejenige, die in Paperback offen ist.

Um einen Scan zu versenden oder zu drucken, wähle in „Scan speichern unter“ einen anderen Dateityp:

* JPEG-Bilder (`.jpg`) speichert jede Seite als Bild. Eine einzelne Seite wird unter dem von dir angegebenen Namen gespeichert, bei mehreren folgt danach ihre Nummer, etwa `Receipt 1.jpg` und `Receipt 2.jpg`.
* PDF-Dokumente (`.pdf`) behält alle Seiten zusammen in einer Datei, jede in ihrer Größe auf Papier.

Beide enthalten nur Bilder der Seiten, nicht den von Paperback erkannten Text, sodass der Scan geöffnet bleibt und weiterhin als ungespeichert gilt. Wenn du einen dieser Dateitypen speicherst, während du beim Schließen eines ungespeicherten Scans gefragt wirst, schließt Paperback den Scan und löscht ihn, sobald die Datei gespeichert ist.

Wenn du einen Scan schließt, den du nicht gespeichert hast, fragt Paperback, ob er zuerst gespeichert werden soll. Wenn du Nicht speichern wählst, wird der Scan gelöscht.

Paperback löscht nie einen Scan, den du nicht löschen wolltest. Ein Scan, der noch offen ist, wenn du das Programm beendest, kommt beim nächsten Mal zurück, wenn Paperback so eingestellt ist, deine Dokumente erneut zu öffnen. Andernfalls oder wenn er nicht erneut geöffnet wurde, teilt Paperback dir beim Start mit, wie viele ungespeicherte Scans von letztem Mal gefunden wurden, und bietet an, sie zu öffnen: wähle Öffnen, Löschen (das dich zur Bestätigung auffordert) oder Später speichern, um beim nächsten Mal erneut gefragt zu werden. Wenn Paperback unerwartet geschlossen wurde, während eine Seite hinzugefügt wurde, wird der Scan beim nächsten Start repariert: jede Seite, die vollständig war, wird behalten, und Paperback teilt dir das mit.

Um nur den Text zu speichern, verwende Datei > Als nur Text exportieren oder Als Markdown exportieren. Um eine Seite erneut zu lesen, verwende Aktuelle Seite erkennen (`Ctrl+Shift+R`).

Unter Linux benötigt das Scannen SANE: Installiere `sane-utils` und `sane-airscan` für Netzwerk-Scanner aus deinem Paketmanager. Wenn SANE nicht installiert ist, teilt Paperback dir das mit.

## Tastenkombinationen

Paperback ist für die Bedienung mit der Tastatur ausgelegt. Hier sind die aktuellen Tastenkombinationen.

Die folgenden Tastenkombinationen gelten für Windows. Wo macOS abweicht, wird das Äquivalent in Klammern angegeben — hauptsächlich, weil Ctrl+G, Ctrl+W und Alt+Left/Right auf dieser Plattform bereits durch andere System- oder App-Konventionen belegt sind.

Sonderzeichentastenkombinationen sind nach den Tasten einer US-Tastatur benannt. Auf einem anderen Tastaturlayout drückst du die Taste an der gleichen Stelle, egal wie sie beschriftet ist: Auf einer ungarischen Tastatur funktioniert die mit `é` beschriftete Taste wie `;` und die mit `á` beschriftete Taste wie `'`, also bedeutet `Ctrl+'` Ctrl und die `á`-Taste. Auf Windows und macOS zeigen Menüs stattdessen die Tasten an, die dein eigenes Tastaturlayout verwendet, und auf Windows tut dies auch Tastenkombinationen anpassen.

### Menü „Datei“

* `Ctrl+O`: Ein Dokument öffnen.
* `Ctrl+L` (macOS: `Cmd+Option+O`): Ein Dokument von einem Weblink öffnen.
* Dokument scannen und Scan speichern unter haben keine eigenen Tastenkombinationen; du kannst ihnen eine unter Tastenkombinationen anpassen zuweisen.
* `Ctrl+F4` (macOS: `Cmd+W`): Das aktuelle Dokument schließen.
* `Ctrl+Shift+F4` (macOS: `Cmd+Shift+W`): Alle offenen Dokumente schließen.
* `Ctrl+Shift+T`: Das zuletzt geschlossene Dokument erneut öffnen.
* `Ctrl+R`: Das Dialogfeld „Alle Dokumente“ anzeigen (aus Zuletzt geöffnete Dokumente).
* `Ctrl+Shift+C`: Enthaltenden Ordner öffnen.
* `Ctrl+Shift+E`: Dokumentdaten exportieren (`.paperback`).
* `Ctrl+Alt+E`: Lesezeichen und Notizen als lesbare Text- oder HTML-Datei exportieren.
* `Ctrl+Shift+I`: Dokumentdaten importieren (`.paperback`).
* `Ctrl+E`: Das aktuelle Dokument in reinen Text exportieren.
* `Ctrl+Q`: Beenden (nur Windows; unter macOS befindet sich dies stattdessen im App-Menü).

### Menü „Bearbeiten“

* `Ctrl+F`: Zeigt das Suchdialog an.
* `F3` (macOS: `Cmd+G`): Nächstes finden.
* `Shift+F3` (macOS: `Cmd+Shift+G`): Vorheriges finden.
* `Alt+F9` (macOS: `Cmd+F9`): Markiert den Anfang einer Auswahl, sodass alles von hier bis dahin, wo du hinkommst, auf einmal kopiert werden kann.
* `Alt+F10` (macOS: `Cmd+F10`): Kopiert alles von der markierten Anfangsposition der Auswahl bis zur aktuellen Position.
* `Alt+Shift+F9` (macOS: `Cmd+Shift+F9`): Springt zurück zur markierten Anfangsposition der Auswahl und behält die Markierung bei.
* `F6`: Erweitert die Auswahl schrittweise um Wort, Satz, Zeile, Absatz, Seite und das gesamte Dokument. Unter macOS und Linux wird der Zeilenschritt übersprungen, da er denselben Text wie der Absatzschritt auswählen würde.
* `Shift+F6`: Verkleinert die schrittweise Auswahl um eine Stufe und stellt die vorherigen Auswahlgrenzen wieder her.
* `Ctrl+F6` (macOS: `Cmd+F6`): Liest den aktuell ausgewählten Text vor (angekündigt wird nur, was ausgewählt ist, etwa „Seite ausgewählt.“, „2 Seiten ausgewählt.“ oder „Dokument ausgewählt.“, wenn die Auswahl aus ganzen Seiten oder dem gesamten Dokument besteht).

### Menü „Ansicht“

* `F5`: Das aktuelle Dokument von der Festplatte erneut einlesen oder erneut herunterladen, wenn es von einem Link aus geöffnet wurde. Funktioniert unabhängig davon, ob „Geänderte Dokumente automatisch neu laden“ in den Einstellungen aktiviert ist.
* `Ctrl+Alt+W`: Wortumbruch umschalten.
* `F11` (macOS: `Control+Cmd+F`, also Control+Command+F): Vollbild umschalten.
* `Ctrl+Shift+V`: Aktuellen Inhalt in Webansicht öffnen.
* `Ctrl+U`: Dokumentquelle in einem neuen Tab ansehen.

Werden die Buchstaben in einem Dokument aus reinem Text, HTML, Markdown oder reStructuredText falsch dargestellt, wähle unter Ansicht > Mit Zeichenkodierung erneut öffnen die Zeichenkodierung, in der es geschrieben wurde. Paperback liest das Dokument in dieser Kodierung erneut ein und merkt sie sich für dieses Dokument. Automatisch erkennen überlässt es wieder Paperback, die Kodierung selbst zu ermitteln.

### Menü „Gehe zu“

* `Ctrl+T`: Inhaltsverzeichnis anzeigen.
* `F7`: Elementliste anzeigen.
* `Ctrl+G` (macOS: `Cmd+L`): Gehe zu Zeile.
* `Ctrl+Shift+G` (macOS: `Cmd+Shift+L`): Gehe zu Prozent.
* `Ctrl+P`: Gehe zu Seite (wenn vom aktuellen Dokument unterstützt).
* `=`: Ankündigen des aktuellen Leseprozentsatzes und der Seite, z. B. „15%, Seite 30“. Die Seite wird bei Dokumenten ohne Seitenzahlen nicht genannt. In einem Hörbuch folgen nach, wie weit du vorankommst und wie lange es dauert, z. B. „15%, 1:02:03 von 10:30:00“.
* `Alt+Left` (macOS: `Cmd+[`): In der Navigationshistorie zurück.
* `Alt+Right` (macOS: `Cmd+]`): In der Navigationshistorie vorwärts.
* `[`: Vorheriger Abschnitt.
* `]`: Nächster Abschnitt.
* `Shift+H`: Vorherige Überschrift.
* `H`: Nächste Überschrift.
* `Shift+1` bis `Shift+6`: Vorherige Überschrift der Ebene 1–6.
* `1` bis `6`: Nächste Überschrift der Ebene 1–6.
* `Shift+P`: Vorherige Seite.
* `P`: Nächste Seite.
* `Shift+K`: Vorheriger Link.
* `K`: Nächster Link.
* `Shift+G`: Vorheriges Bild.
* `G`: Nächstes Bild.
* `Shift+F`: Vorherige Abbildung.
* `F`: Nächste Abbildung.
* `Shift+T`: Vorherige Tabelle.
* `T`: Nächste Tabelle.
* `Shift+M`: Vorherige Formel.
* `M`: Nächste Formel.
* `Shift+S`: Vorheriger Separator.
* `S`: Nächster Separator.
* `Shift+L`: Vorherige Liste.
* `L`: Nächste Liste.
* `Shift+I`: Vorheriges Listenelement.
* `I`: Nächstes Listenelement.
* `Shift+,`: Zum Anfang des aktuellen Containers springen (Liste oder Tabelle).
* `,`: Nach dem Ende des aktuellen Containers springen (Liste oder Tabelle).

### Menü „Lesezeichen“

* `Ctrl+Shift+B`: Lesezeichen bei der aktuellen Auswahl/dem Cursor umschalten.
* `Ctrl+Shift+N`: Notiz bei der aktuellen Auswahl/dem Cursor hinzufügen oder bearbeiten.
* `Shift+B`: Vorheriges Lesezeichen.
* `B`: Nächstes Lesezeichen.
* `Shift+N`: Vorherige Notiz.
* `N`: Nächste Notiz.
* `Ctrl+Shift+W` (macOS: `Control+Shift+W`, d. h. die physische Control-Taste statt Cmd): Notizentext an der aktuellen Position ansehen.
* `Ctrl+B`: Zu allen Lesezeichen und Notizen springen.
* `Ctrl+Alt+B`: Nur zu Lesezeichen springen.
* `Ctrl+Alt+M`: Nur zu Notizen springen.
* `/`: Temporäres Lesezeichen setzen.
* `\`: Zu deinem temporären Lesezeichen springen.

### Menü „Audio“

* `Ctrl+Space` (macOS: `Control+Space`, d. h. die physische Taste Control, da Cmd+Space Spotlight öffnet): Audioerzählung wiedergeben/unterbrechen.
* `Ctrl+J`: Zu einer Stelle in der Aufnahme springen. Gib sie als `1:23:45`, `23:45` oder `45` Sekunden ein, oder stell `+` oder `-` voran, um von deiner aktuellen Position aus zu springen, z. B. `+5:00`. Der Dialog zeigt, wie weit du fortgeschritten bist und wie lange das Buch dauert.
* `Shift+=`: Ankündigen, wie weit du in diesem Kapitel fortgeschritten bist und wie viel davon noch übrig ist, z. B. „Chapter 3, 4:10 von 12:00, 7:50 verbleibend“. In einem Buch ohne aufgezeichnete Audioerzählung wird der Fortschritt in Prozent angezeigt und wie viele Worte im Kapitel verbleibend sind, z. B. „Chapter 3, 42%, 1850 Worte verbleibend“.
* `’`: Audioerzählung vorwärtsspulen.
* `;`: Audioerzählung rückwärtsspulen.
* `Shift+’`: Spulabstand für Audio erhöhen.
* `Shift+;`: Spulabstand für Audio verringern.
* `Ctrl+Shift+.`: Audioerzählung beschleunigen.
* `Ctrl+Shift+,`: Audioerzählung verlangsamen.
* `Ctrl+’`: Audioerzählung lauter machen.
* `Ctrl+;`: Audioerzählung leiser machen.

### Menü „Werkzeuge“

* `Ctrl+W` (macOS: `Control+W`, d. h. die physische Control-Taste, nicht Cmd): Wortanzahl für das aktuelle Dokument zeigen.
* `Ctrl+I`: Dokumentinformationen anzeigen.
* `Ctrl+Shift+O`: Einen Bereich gescannter PDF-Seiten mit Texterkennung erkennen.
* `Ctrl+Shift+R`: Die PDF- oder Comic-Seite, auf der sich der Cursor befindet, mit Texterkennung erkennen und vorhandenen Text ersetzen.
* `Ctrl+Shift+S`: Sleep-Timer umschalten.
* `Ctrl+,`: Einstellungen öffnen (macOS: im App-Menü).

### Hilfemenü

* `Ctrl+F1`: About-Dialog anzeigen.
* `F1`: Hilfe im Standard-Browser ansehen.
* `Shift+F1`: Hilfe in Paperback ansehen.
* `Ctrl+Shift+U`: Auf Updates prüfen.
* `Ctrl+D`: Spendenseite im Standard-Browser öffnen.

### Zusätzliche Tasten in der Dokumentansicht

* `Delete` / `Numpad Delete` auf dem Reiter-Steuerelement: Den ausgewählten Dokument-Reiter schließen.
* `Ctrl+1` bis `Ctrl+9` (macOS: `Cmd+1` bis `Cmd+9`) im Dokumenttext oder auf dem Reiter-Steuerelement: Zu den ersten neun offenen Dokumenten springen, in der Reihenfolge, in der sie geöffnet wurden.
* `Ctrl+Tab` und `Ctrl+Shift+Tab`: Zum nächsten oder vorherigen offenen Dokument springen, mit Umbruch an beiden Enden.
* `Enter` oder `Space` im Dokumenttext: Einem Link folgen oder eine Tabellen- oder Formelansicht am Cursor öffnen.
* `Enter` auf einer gescannten PDF-Seite: Die Seite mit Texterkennung erkennen.
* `Enter` auf einem Bild, das kein Link ist: Den in dem Bild erkannten Text in einer Ansicht anzeigen, die `Escape` schließt. Das Bild selbst bleibt unverändert, und der Text des Dokuments wird nicht verändert.
* `Shift+F10` oder die Menü-/Anwendungstaste im Dokumenttext: Das Kontextmenü öffnen. Auf einem Bild in einem PDF, EPUB, HTML, Markdown, CHM, FB2 oder Comicbuch bietet es auch an, das Bild in einer Datei zu speichern, und unter Windows und macOS den Text darin zu lesen, womit du ein Bild lesen kannst, das auch ein Link ist.

## Updates

Paperback sucht beim Start nach Updates, es sei denn, das wird auf der Registerkarte „Allgemein“ der Einstellungen ausgeschaltet. Wird ein Update abgelehnt, wartet Paperback beim nächsten Start 12 Stunden, bevor erneut gefragt wird. Auf derselben Registerkarte lässt sich das auf 1 Stunde oder 1 Tag ändern, oder es wird erst beim übernächsten Start wieder gefragt. „Auf Updates prüfen“ im Menü „Hilfe“ prüft immer sofort.

## Scribe for Documents

Scribe for Documents ist der Online-Service von Pneuma Solutions zur Barrierefreiheit von Dokumenten: Er liest eingescannte Seiten und beschreibt Bilder. Auf Windows und macOS kann Paperback ihm ein Dokument senden und das Ergebnis lesen. Du brauchst ein Scribe-Konto, und eine Konvertierung verwendet eine deiner Scribe-Seiten pro Dokumentseite.

* **Anmeldung:** Auf der Scribe-Registerkarte unter „Einstellungen“ öffnet „Anmelden“ deinen Browser. Melde dich dort an und kehre dann zu Paperback zurück. Die Registerkarte zeigt dann dein Konto und wie viele Seiten dir noch zur Verfügung stehen. „Konto verwalten“ öffnet dein Konto auf der Scribe-Website. Paperback speichert die Anmeldung im Credential Manager auf Windows und in der Keychain auf macOS. „Abmelden“ löscht sie.
* **Konvertierungsvorgaben:** Die Scribe-Registerkarte legt auch die Standardeinstellungen deines Kontos für neue Konvertierungen fest: die Sprache und der Dialekt, die Stimme, ihr Geschlecht und die Sprechgeschwindigkeit sowie die Braille-Tabelle und Zellen pro Zeile. Die Scribe-Website und Apps teilen diese Vorgaben. Sie werden gespeichert, wenn du „OK“ wählst.
* **Services > Scribe > Dokument konvertieren** konvertiert das offene Dokument oder ein anderes, das du wählst. Bevor es beginnt, teilt Paperback dir mit, wie viele Seiten es verwendet und wie viele dir noch zur Verfügung stehen. Wenn du nicht genug hast, konvertiert Scribe eine kostenlose Vorschau der ersten Seiten. Die Konvertierung wird gefüllt, während Scribe die Seiten sendet, sodass du mit dem Lesen beginnen kannst, bevor sie abgeschlossen ist. Bei einer PDF-Datei zeigt die Statusleiste an, wie viel bereits konvertiert wurde. Eine Konvertierung des offenen Dokuments wird auf der Registerkarte dieses Dokuments angezeigt.
* **Services > Scribe > Meine Dokumente** listet die Dokumente in deinem Scribe-Konto auf, um eines erneut zu öffnen, in einer Datei zu speichern oder in den Papierkorb zu verschieben. „Speichern unter“ speichert ein EPUB-Buch, ein Word-Dokument, eine PDF-Datei, eine Webseite, eine Braille-Datei, ein DAISY-Hörbuch, MP3-Audio oder ein MOBI-Buch und bietet anschließend an, die Datei zu öffnen. Das Erstellen der Datei kann eine Weile dauern. Wenn du abbrichst, arbeitet Scribe weiter, und wenn du erneut „Speichern unter“ wählst, wird dort fortgesetzt. Scribe löscht ein Dokument im Papierkorb nach 7 Tagen endgültig.

Paperback speichert keine Kopie einer Konvertierung: Sie bleibt in deinem Scribe-Konto. Um deine Leseposition und Lesezeichen darin zu behalten, speichere sie als Datei und lies diese.

## iOS und Android

Die iOS- und Android-Apps verwenden dasselbe Lesemodul wie die Desktop-Version, öffnen also die gleichen Formate und speichern deine Leseposition auf die gleiche Weise. Sie sind für die Verwendung mit VoiceOver unter iOS und TalkBack unter Android konzipiert.

### Öffnen von Dokumenten

* Nutze die Schaltfläche „Buch öffnen“, oder öffne ein Dokument aus der Files-App oder einer anderen App und wähle Paperback.
* Solange kein Dokument geöffnet ist, öffnet „Beispielbuch ausprobieren“ das illustrierte Buch *Alice's Adventures in Wonderland*, das mit der App geliefert wird. Auf iOS ist es im Ordner von Paperback in der Dateien-App gespeichert, sodass du es dort löschen kannst.
* Auf Android kannst du stattdessen den integrierten Dateimanager in den Einstellungen aktivieren. Er benötigt die Berechtigung „Zugriff auf alle Dateien“ und öffnet große Dateien direkt, statt sie vorher zu kopieren.
* Halte die Schaltfläche „Buch öffnen“ lange gedrückt, oder verwende ihre Bildschirmleser-Aktionen, um die Daten eines Dokuments (`.paperback`) zu importieren oder zu exportieren – dieselben Dateien, die die Desktop-App nutzt. Auf iOS öffnen sie außerdem „Zuletzt geöffnete Dokumente“, und auf Android öffnen sie außerdem ein Dokument über einen Weblink.

### Lesen und Hören

Jede App hat zwei Arten, ein Dokument zu lesen. Im Textmodus liest dein Bildschirmleser den Text vor. Im Vorlesen-Modus liest Paperback den Text mit der Stimme vor, die du in den Einstellungen wählst, und läuft im Hintergrund und vom Sperrbildschirm weiter. Der Schalter „Hören“ und „Lesen“ unter den Registerkarten wechselt zwischen ihnen.

Hörbücher wie DAISY, M4B und MP3-Bücher spielen stattdessen ihre eigene Aufnahme ab.

Im Vorlesen-Modus wird das Kapitel, in dem du dich befindest, oben auf dem Bildschirm genannt, und ein Schieberegler „Buchfortschritt“ zeigt, wie weit du im Buch vorangekommen bist. Wische darauf nach oben oder unten, oder ziehe ihn, um dich in Prozentschritten durch das Buch zu bewegen, bei einem Hörbuch durch die Aufnahme. Auf Android zeigt „Kapitelfortschritt anzeigen“ unter dem Schieberegler, wie weit du im Kapitel vorangekommen bist und wie viele Worte noch übrig sind, z. B. „Kapitel 3, 42 %, 1.850 Worte übrig“. In einem Hörbuch wird die Zeit angegeben, z. B. „Kapitel 3, 4:10 von 12:00, 7:50 übrig“. Tippe erneut darauf, um es auszublenden.

### Die Leiste zum Lesen

Die Leiste am unteren Bildschirmrand hat von links nach rechts:

* Die Navigationseinheit, wie Absatz, Überschrift, Seite oder Link. Wische nach oben oder unten, um sie zu ändern.
* Schaltflächen für Zurück, Abspielen und Weiter. Zurück und Weiter bewegen sich um die Navigationseinheit.
* Die Sprechgeschwindigkeit. Wische nach oben oder unten, um zu ändern, wie schnell Paperback vorliest.

Du kannst auch nach oben oder unten auf die Abspielen-Schaltfläche wischen, um dich um die Navigationseinheit zu bewegen, ohne nach den Schaltflächen für Zurück und Weiter greifen zu müssen. Falls du nur das nutzt, nimmt die Einstellung „Schaltflächen ‚Zurück‘ und ‚Weiter‘ ausblenden“ sie aus dem Weg deines Bildschirmlesers. Die Einstellung „Hochwischen bewegt vorwärts“ bestimmt, in welche Richtung eine Wischgeste geht.

### Lesezeichen und Notizen

Der Lesezeichen-Button oben auf dem Bildschirm markiert deine Position. Tippe ihn an, um ein Lesezeichen für den Absatz zu setzen, in dem du dich befindest, und tippe erneut, um das Lesezeichen zu entfernen. Dein Bildschirmleser sagt Selected, wenn der Absatz bereits ein Lesezeichen hat. Das Entfernen eines Lesezeichens mit einer Notiz fragt zuerst nach.

* Im Modus „Vorlesen“ wird das Lesezeichen am Anfang des gerade gelesenen Absatzes gesetzt, sodass die Rückkehr dazu den Absatz von oben wieder liest. Im Textmodus wird es auf dem Absatz gesetzt, in dem du dich befindest.
* In einem Hörbuch ohne Text, wie einem MP3-Buch, speichert das Lesezeichen stattdessen die genaue Zeit, wie auch auf dem Desktop.
* Halte den Lesezeichen-Button lang gedrückt, oder verwende seine Bildschirmleser-Aktionen, um eine Notiz hinzuzufügen oder zu bearbeiten oder um die Liste „Lesezeichen“ zu öffnen. Während du eine Notiz schreibst, wird das Lesen unterbrochen und startet wieder, wenn du die Notiz schließt.
* Im Modus „Vorlesen“ wird die Notiz eines Absatzes darunter angezeigt. Tippe die Notiz an, um sie zu bearbeiten.
* Im Textmodus hat jeder Absatz Bildschirmleser-Aktionen zum Hinzufügen oder Entfernen eines Lesezeichens und zum Hinzufügen oder Bearbeiten einer Notiz. Unter iOS sagt ein Absatz mit Lesezeichen nach seinem Text „Bookmark“ oder seine Notiz, und der Rotor „Lesezeichen“ bewegt sich zwischen ihnen.
* **Lesezeichen** im Menü „Weitere Optionen“ listet jedes Lesezeichen und jede Notiz auf, mit „Alle“, „Lesezeichen“ und „Notizen“ zum Filtern. Es öffnet sich bei dem nächstgelegenen zu deiner Position. Wähle eines aus, um dorthin zu gehen. Wische auf iOS auf einem Lesezeichen, oder halte es auf Android lang gedrückt, oder verwende die Bildschirmleser-Aktionen, um seine Notiz zu bearbeiten oder es zu löschen.
* Sobald ein Dokument Lesezeichen hat, wird „Lesezeichen“ zu den Navigationseinheiten in der Leiste zum Lesen hinzugefügt, sodass „Vorheriges“ und „Nächstes“ zwischen ihnen wechseln.

Lesezeichen und Notizen sind dieselben, die der Desktop verwendet, daher wandern sie in der `.paperback`-Datei eines Dokuments zwischen ihnen.

### Weitere Optionen

Das Menü „Weitere Optionen“ enthält alles Übrige, gruppiert in „Navigieren“ und „Dieses Buch“. Einige Einträge funktionieren auf jeder App etwas anders.

* **Vorlesen (Android, im Modus „Lesen“):** startet und pausiert das Vorlesen, ohne den Modus „Lesen“ zu verlassen.
* **Inhaltsverzeichnis:** die Kapitel des Buches, geöffnet beim aktuellen Kapitel. Wähle eines aus, um direkt dorthin zu gehen. Einträge mit Kapiteln darunter können mit den Aktionen des Bildschirmlesers ein- und ausgeklappt werden.
* **Lesezeichen:** deine Lesezeichen und Notizen in diesem Dokument, oben beschrieben.
* **Elemente:** eine Liste der Überschriften oder Links des Dokuments. Wechsle zwischen den beiden mit dem Typ-Picker auf iOS oder den Registerkarten auf Android, wähle dann eines aus, um dorthin zu gehen.
* **Suchen:** gib ein, was du suchen möchtest, oder wähle eine frühere Suche aus dem Suchverlauf, und entscheide, ob Groß-/Kleinschreibung beachtet werden soll, nur ganze Wörter gefunden werden sollen oder ein regulärer Ausdruck verwendet werden soll. Vorheriges finden und Nächstes finden springen zu einer Übereinstimmung und sagen, wo sie gelandet ist, und Suchen bleibt offen, damit du weitermachen kannst. Im Vorlesen-Modus erscheint Suchen auch als Navigationseinheit in der Leseleiste, damit du die Übereinstimmungen von dort aus durchlaufen kannst. **Nach Suchergebnissen stoppen** in Einstellungen unter Sprachausgabe ist standardmäßig aktiviert und stoppt nach dem Vorlesen des Absatzes, der eine Übereinstimmung enthält. Deaktiviere es, um vom Suchergebnis aus weiterzulesen, während die Steuerelemente der Leseleiste zum Navigieren weiterhin Suchen verwenden.
* **Gehe zu:** springe zu einer Zeile, einer Seite oder einem Prozentsatz durch das Dokument. Wähle mit dem Modus-Picker, was.
* **Zuletzt geöffnete Dokumente** (auf iOS durch langes Drücken der Schaltfläche „Buch öffnen“; solange kein Dokument geöffnet ist, stehen die letzten paar auch auf dem Hauptbildschirm)**:** jedes Dokument, das du geöffnet hast, jeweils als aktuell geöffnet, geschlossen oder Datei fehlt gekennzeichnet. Jedes hat zwei Aktionen für den Bildschirmleser: „Entfernen“ nimmt es aus der Liste, und „Finden“ lässt dich ein Dokument finden, dessen Datei verschoben wurde. „Zuletzt geöffnete Dokumente aufräumen“ leert die Liste, ohne Dokumente zu löschen.
* **Alle schließen** (auf iOS durch langes Drücken oder eine Bildschirmleser-Aktion auf einer beliebigen Registerkarte, wenn mehr als ein Dokument geöffnet ist)**:** schließt jedes geöffnete Dokument.
* **Mit Zeichenkodierung erneut öffnen** (Android, bei Dokumenten in reinem Text, HTML, Markdown und reStructuredText)**:** liest das Dokument erneut in der gewählten Zeichenkodierung ein, für ein Dokument, dessen Buchstaben falsch dargestellt werden, und merkt sich diese Auswahl für dieses Dokument.
* **Dokumentinfo:** der Titel, der Autor, der Dateiname, wie weit du durch das Dokument gekommen bist, und die Anzahl der Wörter, Zeilen und Zeichen. Für ein Hörbuch zeigt es auch, wie viele Dateien es hat und, wenn Paperback es erkennen kann, wie lange sie insgesamt und im Durchschnitt laufen.
* **Exportieren:** speichert das Dokument als reinen Text, HTML oder Markdown.
* **Einschlaftimer:** stoppt das Vorlesen nach 5, 10, 15, 30, 45 oder 60 Minuten oder einer eigenen Zeit. Öffne es erneut, während es läuft, um zu sehen, wie lange noch bleibt, oder um es zu beenden.
* **Hilfe:** öffnet diese Readme.
* **Einstellungen:**
    * **Sprachausgabe:** die Stimme, die Sprechgeschwindigkeit und die Tonhöhe, eine Schaltfläche „Beispiel abspielen“, um sie zu hören, und die Pause zwischen Absätzen. Android lässt dich auch die Sprachausgabe-Engine wählen. Auf iOS ist dies auch der Ort, wo das Sprachwörterbuch ist: Regeln, die ändern, wie Wörter gesprochen werden, für jede Stimme oder nur für einige.
* **Lesbarkeit:** Textgröße, Zeilenabstand, Absatzabstand, Ausrichtung, hochkontrastiger Text, eine Serifenschrift und eine warme „Papierseite“, standardmäßig aktiviert. iOS hat auch eine helle und dunkle Darstellung. Beide Apps zeigen die Bilder eines Buches im Modus „Lesen“ an, wo dein Bildschirmleser weiterhin ihre Beschreibungen vorliest.
    * **Verhalten:** ob deine Dokumente erneut geöffnet werden sollen, wenn die App startet, in welche Richtung eine Wischgeste auf der Abspielen-Schaltfläche bewegt, und ob die Schaltflächen „Zurück“ und „Weiter“ ausgeblendet werden sollen. Android hat auch den In-App-Dateibrowser hier.

### Tastaturen und Headsets

Mit einer Tastatur funktionieren die Desktop-Tastenkombinationen zum Öffnen von Büchern, zuletzt geöffneten Dokumenten, Suchen, Gehe zu, dem Inhaltsverzeichnis, Wortanzahl (auf Android), Dokumentinfo, Exportieren und dem Einschlaftimer, wobei auf iOS `Cmd` anstelle von `Ctrl` verwendet wird. Dasselbe gilt für die Einzelbuchstabentasten zum Navigieren nach Überschrift, Seite, Link und so weiter, und `Space` spielt ab und pausiert. Die Lesezeichen-Tasten entsprechen auch denen des Desktops: `B` und `Shift+B` bewegen zum nächsten und vorherigen Lesezeichen, `N` und `Shift+N` zur nächsten und vorherigen Notiz, `Ctrl+Shift+B` fügt ein Lesezeichen hinzu oder entfernt es, `Ctrl+Shift+N` fügt eine Notiz hinzu oder bearbeitet sie, und `Ctrl+B` öffnet die Liste der Lesezeichen. Auf iOS erreichen die Einzelbuchstabentasten Paperback nur, während VoiceOvers Einzelbuchstaben-Schnellnavigation ausgeschaltet ist.

Auf Android spielt ein Headset-Button mit einem Druck ab und pausiert, bewegt mit zwei Drücken vorwärts und geht mit drei Drücken zurück.

## Unterstützte Sprachen

Paperback ist in viele verschiedene Sprachen übersetzt, und ständig kommen neue hinzu. Eine vollständige Liste folgt unten.

Um zu erfahren, wie du beitragen kannst, lies bitte unseren [Übersetzungsleitfaden](translating.md).

* Bosnisch
* Tschechisch
* Niederländisch
* Finnisch
* Französisch
* Deutsch
* Ungarisch
* Japanisch
* Polnisch
* Portugiesisch (Brasilien)
* Russisch
* Vereinfachtes Chinesisch
* Serbisch
* Spanisch
* Ukrainisch
* Vietnamesisch

## Danksagungen

### Entwicklung
* Quin Gillespie: Hauptentwickler und Projektgründer.
* Aryan Choudhary: Hauptmitwirkender.

### Spenden
Die folgenden Personen haben Spenden in verschiedener Höhe zur Entwicklung von Paperback geleistet. Falls du eine Spende machst, wird dein Name hier nicht automatisch hinzugefügt – ich füge nur Personen hinzu, die möchten, dass ihre Spende öffentlich gemacht wird.

Hinweis: Ich betrachte einen öffentlichen GitHub-Sponsor als Grund für die automatische Aufnahme in diese Liste.

* Alex Hall
* Brandon McGinty
* Brian Hartgen
* Debbie Yuille
* Devin Prater
* Felix Steindorff
* Hamish Mackenzie
* James Scholes
* Jayson Smith
* Jonathan Rodriguez
* Jonathan Schuster
* Keao Wright
* Michael Marshall
* Pratik Patel
* Roberto Perez
* Sean Randall
* Timothy Wynn
* Tyler Rodick

## Änderungsprotokoll

Im [Änderungsprotokoll](https://paperback.dev/changelog-de.html) steht, was in jeder Version neu ist.
