<!-- machine-translated from doc/readme.md (source-hash: ac4ca499d080f25a; sections: dac496c9,18e87931,7468e0be,c866148d,1387e8b7,cc45f088,b8d2b5fb,61da175c,cc050e36,c991651a,c0301694,d3762a01,e9860ee8,f997a1b8); please review and edit as needed -->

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

### Version 1.3

#### Hinzugefügt

##### iOS
* Ein Schalter „Hören" und „Lesen" unter den Tabs ersetzt die Modus-Einträge im Menü. „Hören" zeigt das Kapitel und eine größere Passage, mit einem Schieberegler durch das Buch, und die Bedienelemente der Leseleiste sehen aus wie Schaltflächen.
* „Lesen" zeigt die Bilder eines Buchs, mit ihren Beschreibungen als Bildunterschriften.
* Eigene Farben von Paperback, eine warme Papierseite und eine Auswahl an Serifenschriften für den Buchtext. Auf einem iPad behalten Zeilen eine angenehme Breite.
* Ist kein Buch geöffnet, sagt Paperback, was es tut, bietet „Buch öffnen" an und bietet „Beispielbuch ausprobieren" an, das ein illustriertes Alice im Wunderland öffnet.

##### Scannen
* Scan speichern unter speichert einen Scan auch als JPEG-Bilder oder als PDF. Diese behalten nur die Bilder, nicht den erkannten Text.
* Unter Windows funktioniert Dokument scannen mit Dokumentenkameras, wie dem PEARL von Freedom Scientific. Jedes Drücken von Nächste Seite scannen nimmt ein Bild auf, und das Bild wird für die Texterkennung aufgehellt.

##### Vorlesen
* Unter Windows werden auch 32-Bit-Stimmen vorgelesen. SAPI-4-Synthesizer, wie Microsoft Sam, Mary und Mike, TruVoice und IBM ViaVoice, haben im Audio-Reiter der Einstellungen eine eigene Engine, sobald einer installiert ist, und 32-Bit-SAPI-5-Stimmen werden mit den anderen unter SAPI 5 aufgelistet. Der Name jeder SAPI-5-Stimme gibt an, ob sie 32-Bit oder 64-Bit ist, und ein Kontrollkästchen blendet die 32-Bit-Stimmen aus, die auch eine 64-Bit-Version haben. Stürzt ein alter Synthesizer ab, bleibt dein Buch geöffnet und das Vorlesen geht weiter.

##### Neue Formate
* Japanische Braille-Dateien von BES und den Editoren, die sie schreiben (`.bes`, `.bet`), zurückübersetzt in Kana, mit den Überschriften, die der Transkribent markiert hat.

##### Allgemein
* Unter Windows und macOS werden Bilder im Text dargestellt, unter dem Absatz, zu dem sie gehören.
* Unter macOS sagt VoiceOver „Link" bei Links in einem Dokument und listet sie in seinem Rotor „Links" auf, und das Klicken auf einen Link folgt ihm, wie `Enter` es tut.
* Bei Kindle-Büchern, die bei Amazon gekauft wurden, und EPUB-Büchern, die durch Adobe, Apple oder Readium LCP gesperrt sind, wird angesagt, dass sie durch DRM geschützt sind, statt als beschädigt zu scheitern.
* Ein Seitenlayout, das jede Zeile in der eigenen Reihenfolge des PDFs getrennt hält, ohne nach Spalten zu suchen, sodass eine Tabelle, deren Zellen sich über mehrere Zeilen umbrechen, jede Zelle zusammenhält. Es befindet sich im Reiter „Dokumente“ der Einstellungen und unter „Ansicht“ > „Seitenlayout“, und die alte Einstellung, die Zeilen auseinander hielt, wird darauf übertragen. `pb --layout drawn-lines` tut dasselbe.
* Mit Zeichenkodierung erneut öffnen im Menü „Ansicht“ und unter „Weitere Optionen“ auf Android legt die Zeichenkodierung eines Text-, HTML-, Markdown- oder reStructuredText-Dokuments fest, dessen Buchstaben falsch angezeigt werden. `pb --encoding` tut dasselbe, und `pb --list-encodings` listet die Kodierungen auf.

#### Geändert
* Textdateien in einer älteren Kodierung wie Windows-1250 oder Windows-1251 werden häufiger erkannt, wenn sie in der Sprache vorliegen, auf die Paperback oder dein System eingestellt ist.
* Die Leseansicht hat ein neues Standardaussehen: Wortumbruch, eine größere Schrift, fette Überschriften, Ränder und einen Abstand zwischen Absätzen.
* Nachdem du bei einem Update „Nein" gesagt hast, wartet Paperback 12 Stunden, bevor es erneut fragt, statt bei jedem Start zu fragen. Wähle 1 Stunde, 1 Tag oder den nächsten Start im Reiter „Allgemein" der Einstellungen. Auf Updates prüfen prüft weiterhin immer.
* iOS: Weitere Optionen ist gruppiert, Zuletzt geöffnete Dokumente befindet sich in Buch öffnen, Alle schließen ist in den Tabs, und Wortanzahl ist aus dem Menü verschwunden. Dokumentinfo zeigt die Wörter weiterhin an.
* iOS: Sprechgeschwindigkeit und Tonhöhe in den Einstellungen sowie die Geschwindigkeit der Leseleiste sind für VoiceOver jeweils ein einstellbares Steuerelement, und der Fortschrittsregler nennt nur seinen Prozentsatz.
* Linux: Das Setup stellt dieselben Fragen wie das Windows-Installationsprogramm, Paperback erscheint in „Öffnen mit" für jedes Format, das es liest, und Dateimanager kennen jetzt Braille-, Info-, OS/2- und Kindle-Dateien.

#### Behoben
* Chinesische und japanische Bücher zählen jedes Zeichen und jedes Kana als ein Wort, sodass ihre Wortanzahlen und Lesezeiten nicht mehr viel zu niedrig sind.
* Eine ZIP-Datei mit Hörbuchteilen, die auf einem Mac erstellt wurde, listet die versteckten Dateien des Mac nicht mehr als Titel auf und öffnet sich viel schneller.
* iOS: Lange Absätze werden unter iOS 27.2 bis zum Ende gelesen, statt zum nächsten Absatz zu springen.
* iOS: Der Sperrbildschirm zeigt an, wie weit du in einem Hörbuch bist und wie lange es dauert.
* iOS: Die beim Start erneut geöffneten Bücher werden in Zuletzt geöffnete Dokumente als geöffnet angezeigt, jedes Buch wird nur einmal aufgelistet, und ein Buch im eigenen Ordner von Paperback wird nach einer Neuinstallation wieder gefunden.
* Linux: Zeilen- und Absatzabstand funktionieren.
* PDF-Seiten, die spaltenweise gelesen werden: Ein Hochgestelltes, wie die 2 in O(n²), bleibt in seiner Zeile, statt in einer eigenen Zeile gelesen zu werden, und eine Seitenzahl neben der letzten Textzeile wird entfernt, statt mitten im Satz gelesen zu werden.

### Version 1.2

#### Hinzugefügt

##### Scannen
* Menü „Datei“ > Dokument scannen scannt Papier aus einem Flachbettscanner oder Dokumenteneinzug, eine oder beide Seiten, über die Scanunterstützung des Systems, einschließlich Netzwerkscannern. Paperback sagt jeden Schritt an, liest jede Seite mit Texterkennung, sobald sie ankommt, dreht Seiten, die verkehrt herum oder seitwärts eingezogen wurden, und öffnet den Scan als Dokument, das du lesen, durchsuchen und exportieren kannst.
* Erneut scannen ersetzt eine Seite, die schlecht herauskam, leere Seiten können aus doppelseitigen Scans weggelassen werden, und Scan speichern unter bewahrt den Scan mit seinem Text dort auf, wo du es wählst. Ein Scan, der durch einen Absturz unterbrochen wurde, wird bis zu seiner letzten vollständigen Seite wiederhergestellt.

##### Vorlesen
* Lies jedes Dokument vor, mit OneCore- oder SAPI-5-Stimmen unter Windows und den Systemstimmen unter macOS. `Ctrl+Space` startet und stoppt das Vorlesen, die Sprungfunktionstasten überspringen Absätze, und die Geschwindigkeits- und Lautstärketasten funktionieren wie bei Hörbüchern.
* Wähle die Stimme, Geschwindigkeit, Tonhöhe und Absatzpause im Audio-Reiter der Einstellungen, probiere sie mit einer Beispielschaltfläche aus, und gib einem Buch eine eigene Stimme.
* Das Vorlesen beginnt an der Einfügemarke, beginnt erneut, wo immer du sie verschiebst, und bewegt die Einfügemarke zu jedem gesprochenen Wort.
* Ein Sprachzörterbuch aus dem Audio-Reiter der Einstellungen ändert, wie Wörter vorgelesen werden: jede Regel ersetzt ein Wort oder ein Muster, kann nur ganze Wörter abgleichen oder ein regulärer Ausdruck sein, und kann aktiviert und deaktiviert werden.

##### Braille
* Braille-Ready-Dateien (`.brf`) und PEF-Bücher öffnen zurückübersetzt auf Druckschrift, im Braille-Code nach Wahl in den Einstellungen.
* eBraille-Bücher (`.ebrl`) öffnen in Druckschrift, wenn sie diese enthalten, werden sonst mit dem Braille-Code zurückübersetzt, den sie angeben.
* NLS BARD Braille-Bücher aus der ZIP-Datei oder ihrer `.bopf` öffnen als ein Buch aller ihrer Bände, im Braille-Code, den das Paket benennt.
* Um Braille-Bücher auf einer Braille-Zeile zu lesen, hält eine Einstellung im Reiter „Dokumente“ der Einstellungen sie in Braille, als Unicode-Braille, sodass der Bildschirmleser die Braille des Transkribers anzeigt, anstatt Druckschrift zurück in Braille zu übersetzen. `pb --keep-braille` tut dasselbe.
* Braille-Dateien in einem anderen Länder-Braille-ASCII wie Norwegisch, Dänisch, Französisch, Spanisch, Slowakisch, Tschechisch oder Ungarisch werden erkannt.

##### Scribe for Documents
* Konvertiere Dokumente mit Pneuma Solutions’ Scribe for Documents unter Windows und macOS über Services > Scribe > Dokument konvertieren und beginne zu lesen, während die Seiten eintreffen. Eine Konvertierung des geöffneten Dokuments erscheint in seinem Reiter.
* Melde dich auf dem Scribe-Reiter unter Einstellungen bei Scribe an, wo du auch die verbleibenden Seiten sehen und die Konvertierungsstandardwerte deines Kontos festlegen kannst.
* Services > Scribe > Meine Dokumente öffnet deine früheren Konvertierungen erneut oder verschiebt sie in den Papierkorb.

##### Neue Formate
* XPS- und OpenXPS-Dokumente.
* RAR-Archive und RAR-Comics (`.cbr`).
* GNU-Info-Handbücher, gepackt oder aufgeteilt, mit ihren Menüs, Querverweisen und Index.
* OS/2-Hilfedateien und -bücher (`.inf`, `.hlp`) mit ihren Bildern und Links.
* PalmDOC-Bücher.
* `.shtml`-Seiten und EPUB-Bücher, die nicht gezippt sind, geöffnet durch ihre `.opf`.
* Eine ZIP-Datei mit MP3- oder M4B-Teilen öffnet sich als ein Hörbuch.
* Qt-Hilfedateien (`.qch`), die Dokumentation, die Qt Assistant und Qt Creator lesen, wie Qt’s und CMake’s eigene.
* QRead-Bücher (`.qrd`), die Kopien, die QRead von jedem Buch speicherte, das es öffnete, die dort öffnen, wo QRead das erste Mal aufgehört hat.

##### Audiobooks
* Menü „Gehe zu“ > Gehe zu Zeit (`Ctrl+J`) springt zu einer Zeit wie `1:23:45` oder `+5:00`.
* `=` sagt auch an, wie weit du im Buch bist und wie lange es dauert, und `Shift+=` sagt das Gleiche für das Kapitel an, auch im Menü „Audio“ als Ankündigung der Kapitelzeit.
* Gehe zu Prozent beginnt die Wiedergabe von diesem Punkt, nicht vom Anfang des Kapitels, in dem er liegt.
* Die Tasten zum Abspielen, Pausieren und Überspringen eines Kopfhörers steuern das Buch, und die Wiedergabe wechselt zum neuen Standard-Ausgabegerät, wenn es sich ändert.

##### Allgemein
* „Problem melden“ im Menü „Hilfe“ sendet einen Bericht über den Fehler und wird beim nächsten Start angeboten, nachdem Paperback unerwartet beendet wurde.
* `Shift+=` in einem Textbuch zeigt an, wie weit man im Kapitel vorangekommen ist und wie viele Wörter noch verbleiben.
* Bilder mit leerer Beschreibung in EPUB- und HTML-Büchern werden angezeigt, wenn sie groß genug sind, um Inhalte zu sein, wie eingescannte Briefe und Abbildungen.
* Formeln in Links und Tabellenzellen können angesteuert werden.
* Der HTML-Export behält Blockzitate, Abbildungen, Definitionslisten, Randnotizen, Zeilenumbrüche, Hochzeichen und Tiefzeichen.
* Auf Windows sagen Bildschirmleser „Link“ bei Links in einem Dokument, während du liest, und das Klicken auf einen Link folgt ihm, wie `Enter` es tut.
* Eine Seitenlayout-Einstellung für PDFs, die außer der Reihe gelesen werden, im Reiter „Dokumente“ der Einstellungen und für ein Dokument in „Ansicht“ > „Seitenlayout“: nach Spalten findet die Spalten dort, wo der Text sitzt, statt dem Dokument zu folgen, und kann jede Zeile auseinander halten. Sie ersetzt die Einstellung, die Zeilen auseinander hielt. `pb --layout` tut dasselbe.

##### iOS und Android
* Menü „Gehe zu“ hat einen Zeitmodus für Hörbücher, mit `Cmd+J` auf einer iPad-Tastatur, und der Wiedergabebildschirm zeigt an, wie weit du fortgeschritten bist und wie lange das Buch dauert.
* Jedes Buch merkt sich seine Navigationseinheit.
* Alle schließen im Menü „Weitere Optionen“ schließt jedes geöffnete Dokument.
* Lesezeichen und Notizen über eine Schaltfläche in der oberen Leiste des Readers: Halten, oder nutze die Aktionen des Bildschirmlesers, um eine Notiz hinzuzufügen oder die Lesezeichen-Liste zu öffnen. Es sind dieselben Lesezeichen, die der Desktop speichert, sodass sie in `.paperback`-Dateien mitgenommen werden, und die Tastenkombinationen des Desktops funktionieren mit einer Tastatur.
* Tippen auf den Fortschritt unter der Vorlesen-Leiste wechselt ihn zu dem des Kapitels: dessen Name, Prozentsatz und verbleibende Worte, oder dessen Zeiten in einem Hörbuch.
* Die Seitenlayout-Einstellung für PDFs, die außer der Reihe gelesen werden, befindet sich in den Einstellungen und im Menü „Weitere Optionen“ für ein PDF- oder XPS-Dokument.
* Android hat ein Sprach-Wörterbuch in den Einstellungen, und beide Apps lesen ihre Regeln jetzt genauso wie der Desktop. Regeln, die unter iOS gespeichert wurden, werden beim ersten Öffnen übertragen.

##### pb
* pb ist bei den meisten Textformaten zwei- bis viermal schneller und konvertiert so viele Dokumente gleichzeitig, wie es Prozessoren gibt, oder so viele, wie `--jobs` angibt.
* `--braille-table` wählt den Code eines Braille-Buchs, `--list-braille-tables` listet die Codes auf, und `--version` gibt an, welches pb es ist.

#### Geändert
* Einstellungen ist in sechs Registerkarten aufgeteilt, eine für jede Art von Einstellung.
* PDFs, große CHM-Referenzen und MOBI-Bücher werden schneller geöffnet.
* Das Windows-Installationsprogramm fragt weniger ab: Paperback wird in „Öffnen mit“ für jedes Format angezeigt, das es liest, und das Setup bietet nur an, es zur Standard-App für EPUB-Bücher und PDFs zu machen. Die Startmenü-Verknüpfung ist nun standardmäßig aktiviert.
* Das Windows-Installationsprogramm wird in deiner Windows-Anzeigesprache geöffnet, wenn Paperback in diese übersetzt ist, und fragt, welche Sprache verwendet werden soll, wenn dies nicht der Fall ist.

#### Behoben

##### Allgemein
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

##### Dokumente
* Seiten, die eine Tabelle für ihr Layout verwenden, werden als Text gelesen, daher funktionieren Suchen, `Enter` und Überschriften darin.
* Wortlisten, die ihre Nummerierung neu starten, nummerieren jedes Mal gleich, beginnend mit ihrem Neustartswert.
* OpenDocument-Tabellenzeilen innerhalb von Kopfzeilen und Zeilengruppen werden nicht länger verworfen.
* Verschachtelte Listen in DTBook-Büchern behalten ihre Ebenen.
* Beschädigte MOBI-Dateien führen nicht länger zu Abstürzen.
* Eine Manpage, die zu einer nicht installierten Seite umleitet, gibt an, welche Seite das ist.
* Textdateien in einer Mitteleuropäischen oder anderen nationalen Codepage und DOS-Textdateien öffnen mit den richtigen Zeichen statt Symbolen innerhalb von Wörtern.
* Ein Inhaltsverzeichniseintrag, dessen Anker innerhalb seiner Titelzeile liegt, z. B. nach einer Initiale, landet am Anfang dieser Zeile, und seine Überschrift wird so gelesen, wie die Zeile geschrieben ist.
* Markdown-Export schreibt nicht länger leere Fett- oder Kursiv-Markierungen.

##### iOS und Android
* iOS: Vorlesen stoppt nicht mehr nach dem ersten Absatz auf iOS 27.3.
* iOS: Das Schließen eines heruntergeladenen Dokuments hält es geschlossen.
* Android: Links, Bilder und Tabellen werden nach einem Emoji in derselben Zeile nicht mehr falsch platziert.
* Das Entfernen eines offenen Dokuments aus den Zuletzt geöffneten Dokumenten schließt es, wie unter Windows.
* iOS: VoiceOver bietet nicht mehr zweimal „Entfernen“ in den Zuletzt geöffneten Dokumenten an, und Textgröße und Absatzpause in den Einstellungen sind jeweils ein einzelnes Steuerelement.

##### Linux
* Der Linux-Build läuft auf Ubuntu 24.04 und anderen Systemen mit dessen glibc.
* Eine an eine laufende Kopie gesendete Datei öffnet sich sofort.

### Version 1.1

#### Hinzugefügt

##### Allgemein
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

##### Neue Formate
* Word für Windows 1 und 2, Word für DOS, Word für Mac 4 und 5 und die Unicode-Editionen von Word 6 und 95.
* PowerPoint 95.
* Gezippte FictionBook (`.fb2.zip`).
* DAISY 3-Bücher, die nur ein DTBook in einem Zip-Archiv oder nur Audio sind.

##### Texterkennung
* Texterkennung auf Linux durch Tesseract.
* Aktuelle Seite erkennen (`Ctrl+Shift+R`) liest die aktuelle Seite erneut, auch wenn sie bereits Text enthält.
* `Enter` auf einem Bild liest seinen Text.
* Erkannter Text folgt dem Seitenlayout und wird gespeichert, sodass sich ein gescanntes Dokument mit seinem Text öffnet.
* Texterkennung (Stapelverarbeitung) kann Seiten mit Text erneut verarbeiten, liest mehrere Seiten gleichzeitig und stoppt, wenn du das Dokument schließt.

##### Audio Books
* Geschwindigkeiten bis zu 4x überall, sitzungsübergreifend gespeichert.
* Lautstärkeregelung.

##### PDF-Dokumente
* Ein neuer PDF-Engine: schneller, nutzt jeden CPU-Kern und benötigt keine pdfium-Bibliothek.
* Überschriften in nicht gekennzeichneten Seiten gefunden, und bessere Titel.
* Eine Einstellung, um wiederholte Seitenkopf- und Fußzeilen beizubehalten.

##### Andere Dokumente
* Word: nummerierte und Aufzählungslisten, Fußnoten, Endnoten, Kommentare, Bildbeschreibungen, Listennavigation und Seiten von Word selbst.
* OpenDocument: Fußnoten und Kommentare nach dem Text.
* Titel und Autoren aus den Metadaten des Dokuments in Word, PowerPoint, OpenDocument, RTF, Markdown und reStructuredText.
* Comics: Titel, Autor, Seitentypen und Lesezeichen aus ComicInfo.xml.
* FB2: Überschriften, ein Inhaltsverzeichnis und separate Verszeilen.
* Bilder in MOBI-, KF8- und gezippten DAISY-Büchern können gespeichert und mit Texterkennung gelesen werden.
* Dollar-begrenzte Mathematik in Markdown.
* Sphinx-Direktiven in reStructuredText.
* Bilder ohne Beschreibung werden als [Bild] angezeigt.

##### iOS und Android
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

##### macOS
* Eine universelle App, nativ auf Intel und Apple silicon.
* pb ist in der App enthalten.

##### pb
* Konvertiere seitenweise, einen ganzen Ordner, eine Liste von Dateien (`--files-from`) oder einen Link.

#### Geändert
* Die Menüleiste ist in acht Menüs reorganisiert.
* Die Statusleiste zeigt „Fortschritt" statt „Lesen".
* Menübefehle künden an, was sie getan haben, statt von der schließenden Menüleiste übertönt zu werden.
* Updates schließen Paperback normal und bringen es in den Vordergrund zurück.
* Große Textdateien öffnen sich mit einem Bruchteil des Speichers, und die 4-GB-Grenze ist weg.
* MOBI-, Word- und HTML-Konvertierung, „Alles finden" und die Suche in „Alle Dokumente" sind schneller.
* Die Windows-Exe ist 3 MB kleiner.

#### Behoben

##### Allgemein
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

##### Dokumente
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

##### macOS
* Navigation am Zeilenanfang, Tastaturaktivierung und Ankündigungen beim Kopieren.
* Der Kontextmenü-Befehl von VoiceOver öffnet das eigene Menü von Paperback.
* Tastenkombinationen im Menü werden nicht mehr über ihre Funktion ankündigt.

##### iOS und Android
* iOS: Der Launch wird nicht mehr beendet, wenn große Bücher wiederhergestellt werden.
* iOS: Startet auf dem Tab, den du gelesen hast. Das Schließen eines Tabs liest nicht mehr das vorherige Buch vor, und die Einträge unter Zuletzt geöffnete Dokumente behalten ihre Reihenfolge.
* iOS: Audiobücher werden nicht mehr bei jedem Launch erneut extrahiert.
* iOS: Sprachausgabe-Wörterbuch-Regex-Regeln akzeptieren `\1`.
* Android: Vorlesen aus kennwortgeschützten Dokumenten.
* Android: Vorheriger oben liest den ersten Absatz nicht mehr erneut vor, und der Textmodus fängt sein Scrollen nicht mehr ab.
* Android: Weniger Batterienutzung beim Lesen und während einer Pause.

### Version 1.0

1.0 ist die erste Veröffentlichung auf allen fünf Plattformen: Windows, macOS, Linux, iOS und Android, mit den iOS- und Android-Apps im App Store und Google Play.

#### Hinzugefügt

##### Allgemein
* Linux-Unterstützung als AppImage oder tar.gz mit Desktopintegration, so dass sich Dokumente aus dem Dateimanager öffnen lassen.
* Markiere den Anfang einer Auswahl mit `Alt+F9`, kopiere alles von dort bis zur aktuellen Position mit `Alt+F10`, und kehre zur Markierung mit `Alt+Shift+F9` zurück, um eine lange Textpassage zu kopieren, ohne sie durchzupfeillen. Alle drei Tastenkombinationen befinden sich unter Menü „Werkzeuge" > Auswahl und Kopieren.
* Die Tastenkombination `=` gibt jetzt die Seite sowie den Prozentsatz an, z. B. „15%, Seite 30", und funktioniert wie zuvor bei Dokumenten ohne Seitennummern.
* Das Infofenster zeigt jetzt die Lizenz von Paperback und jeden Übersetzer.
* Eine ukrainische Übersetzung.

##### Neue Formate
* Comic-Book-Archive (`.cbz`).
* M4B-Hörbücher, aufgeteilt in ihre Kapitel.
* Handbuchseiten, sowohl `man` als auch BSD `mdoc`, komprimiert oder nicht.
* MP3-Hörbücher, aufgeteilt in Kapitel, wenn die Datei diese enthält.
* reStructuredText-Dokumente.
* Windows Write-Dateien (`.wri`).
* WinHelp-Dateien (`.hlp`).
* Word 6 und Word 95-Dokumente.

##### Texterkennung
* Gescannte PDF-Seiten können jetzt mit der in Windows und macOS integrierten Texterkennung erkannt werden. Drücke `Enter` auf einer gescannten Seite, um sie zu erkennen, oder verwende Texterkennung (Stapelverarbeitung) (`Ctrl+Shift+O`) für einen Seitenbereich.

##### Navigation
* MathML-Formeln in EPUB und HTML werden mit MathCAT als AsciiMath dargestellt. Verwende `M` oder `Shift+M` zum Navigieren in Formeln, dann `Enter` oder `Leertaste` zum Öffnen des ursprünglichen MathML in Formelansicht.
* Ein Alles-finden-Schaltfläche im Suchdialog, die jede Zeile mit einem Treffer auflistet, damit du direkt zu der gewünschten springen kannst.
* Tabellen-, Listen- und Seitenansichten in der Elementliste (`F7`).
* Gehe zu Zeile, Gehe zu Seite und Gehe zu Prozent akzeptieren jetzt `+n` und `-n`, um relativ zu deiner aktuellen Position zu navigieren.
* EPUB-, MOBI- und CHM-Bücher ohne eigene Überschriften erhalten jetzt Überschriftennavigation aus ihrem Inhaltsverzeichnis.
* KF8-(AZW3-)Bücher unterstützen jetzt die Navigationsebenenstruktur.
* EPUB-Seiten, die nur aus einem Bild bestehen, zeigen jetzt eine Zeile dafür an, damit du auf ihnen landen kannst, statt direkt daran vorbeizuspringen.

##### Audio-Bücher
* Wiedergabegeschwindigkeit-Regler von halber Geschwindigkeit bis dreifacher Geschwindigkeit. Verwende `Ctrl+Shift+.` und `Ctrl+Shift+,`, oder das Menü „Werkzeuge".
* Lesezeichen und Notizen in reinen Audio-Büchern speichern nun die genaue Zeit, auf die du sie setzt.
* Nächste und vorherige Position (`Alt+Left` und `Alt+Right`) funktionieren nun in Audio-Büchern.
* Der Fortschritt durch ein Audio-Buch wird nun anhand seiner Aufzeichnung gemessen, daher stimmen „Gehe zu Prozent" und die Statusleiste damit überein, wie weit du wirklich vorangekommen bist.

##### Zuletzt geöffnete Dokumente
* Ein Element „Zuletzt geöffnete Dokumente aufräumen" im Untermenü „Zuletzt geöffnete Dokumente".

##### PDF-Dokumente
* Eine Einstellung, um jede Zeile einer PDF separate zu halten, anstatt sie in Absätze zusammenzufassen.
* Bilder und Abbildungen in PDFs werden jetzt ankündigt.
* PDFs, die Lesestruktur enthalten, aber ihre Bilder nicht kennzeichnen, kündigen diese Bilder jetzt an, anstatt sie vollständig aus dem Dokument auszulassen.

##### Webansicht
* Jedes Dokument kann nun in der Webansicht geöffnet werden, nicht nur EPUB, HTML und Markdown.

##### Lesbarkeit
* Überschriften werden nun in einer Größe dargestellt, die ihrer Ebene entspricht, und Bilder sowie Tabellen werden vom umgebenden Text abgesetzt.

##### pb
* `pb --list-formats` listet alle Formate auf, die pb lesen kann.
* pb gibt nun an, welche Datei nicht gelesen werden konnte, und warum.

#### Behoben

##### Allgemein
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

##### Navigation
* `Alt+Left` geht nun zurück zu der Stelle, von der du gesprungen bist, statt zu einer älteren Position.
* Lesezeichen-Töne erklingen nun nur noch, wenn du dich über ein Lesezeichen bewegst, nicht wenn du auf der Zeile landest, auf der es sich befindet.
* Das Schließen des Inhaltsverzeichnisses, der Elementliste und der Gehe-zu-Dialoge führt dich nun direkt zur Zeile, auf der du landest, statt dich den Bildschirmleser das Fenster erneut vorlesen zu lassen.
* Gehe zu Zeile, Gehe zu Seite und Gehe zu Prozent lehnen nun Zahlen außerhalb des Dokuments ab, statt stillschweigend woanders hin zu gehen.
* NVDA kürzt die Ankündigung nicht mehr ab, wenn ein Dokument keine Seiten hat.
* Das Drücken von OK im Inhaltsverzeichnis ohne Bewegung geht nun zum Eintrag, der bereits ausgewählt war.
* Das Inhaltsverzeichnis, die Elementliste und die Lesezeichen-Liste ruckeln oder frieren bei Büchern mit tausenden Einträgen nicht mehr ein.
* Pfeiltasten nach oben und unten merken sich nun ihre Spalte pro Dokument, statt sie beizubehalten, wenn du die Reiter wechselst.

##### Audio Books
* Die Audiowiedergabe verwendet jetzt `Control+Space` auf macOS, da `Command+Space` zu Spotlight gehört.

##### PDF-Dokumente
* Behoben: Aus Apple Pages exportierte PDFs wurden als reiner Text gelesen, ohne die Überschriften und Listen, mit denen sie geschrieben wurden.
* Behoben: PDF-Absätze und Überschriften teilten sich bei jeder Zeile auf, und Wörter teilten sich an Leerzeichen auf.
* Behoben: Nummerierte PDF-Überschriften liefen zusammen zu einer Überschrift.
* Behoben: PDFs, deren Strukturbaum zu keinem Text führt, öffneten sich leer.
* Zeilen in einer Monospace-Schriftart, wie Code, werden nicht mehr zu Absätzen zusammengefügt.
* Seitenkopf- und Fußzeilen werden auf jeder Seite von nicht markierten PDFs nicht mehr vorgelesen.
* PDFs, die ihre Seitenkopf- und Fußzeilen als normalen Text markieren, wiederholen den Titel und die Seitennummer zwischen zwei Absätzen auf jeder Seite nicht mehr.
* PDFs zeigen jetzt ihren echten Titel an, nicht ihren Dateinamen.

##### MOBI/AZW3-Bücher
* Große MOBI-Bücher erschöpfen den Speicher nicht mehr und werden nicht mehr nach 20 MB abgeschnitten.
* MOBI- und AZW3-Bücher öffnen sich jetzt viel schneller.
* MOBI-Bücher verlieren ihre Kapitelliste nicht mehr.
* Text-Verschleierung behoben, wenn MOBI-Bücher von einem Datensatz zum nächsten übergehen.

##### Webansicht
* Die Webansicht lädt große Bücher nicht mehr komplett auf einmal.
* Die Webansicht zeigt Dokumente vollständig an, wenn der Bildschirmleser sie vollständig anzeigt, statt nur einen Ausschnitt davon.

##### Andere Formate
* FictionBook-Bücher (.fb2) in windows-1251, das ist die Mehrheit, öffnen sich nun statt gar nicht gelesen zu werden.
* FictionBook-Bücher, die einen Namespace oder eine HTML-Entity verwenden, die sie nie deklariert haben, öffnen sich nun, statt als beschädigt abgelehnt zu werden.
* Bücher in Legacy-Encodings öffnen sich nun viel schneller.
* Einige chinesische Textdateien, die als unleserlicher Text geöffnet wurden, wurden behoben.
* Passwortgeschützte OpenDocument-Dateien fragen nun nach ihrem Passwort, statt als beschädigt gemeldet zu werden.
* Passwortgeschützte Legacy-PowerPoint-Dateien öffnen sich nun, und Legacy-PowerPoint-Folien verlieren ihren Text nicht mehr.
* Reine Textdateien, die mit einer `.rtf`-Erweiterung gespeichert wurden, öffnen sich nun als Text, statt mit einem Fehler zu fehlschlagen.
* RTF-Steuerwörter werden nicht mehr als Text angezeigt.

#### iOS und Android

Die iOS- und Android-Apps öffnen jedes Format, das auch die Desktop-Version öffnet, und bieten:

* Vorlesen mit wählbarer Stimme, Geschwindigkeit und Tonhöhe, ein Geschwindigkeitsregler direkt in der Leseleiste und eine optionale Pause zwischen Absätzen.
* Wiedergabe von DAISY-, M4B- und MP3-Hörbüchern, die im Hintergrund und vom Sperrbildschirm aus weiterläuft.
* Navigation nach Überschriften, Seiten, Links, Tabellen, Listen und mehr über die Leseleiste, plus Inhaltsverzeichnis und Suchen.
* Ein Schlaf-Timer, Wortanzahl und Dokumentexport, plus ein Sprach-Wörterbuch auf iOS. Auf iOS erfolgt der Export über das Freigabe-Menü, sodass ein Buch in eine andere App oder zu Dateien gehen kann, in einem anderen Format oder genau wie es ist.
* Textgröße, Abstände und Optionen für kontrastreichen Text.
* Tastenkombinationen, die der Desktop-Version entsprechen.

### Version 0.9.2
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

### Version 0.9.1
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

### Version 0.9.0

#### Hinzugefügt

##### Allgemein
* Ein CLI-Werkzeug namens pb zum schnellen Konvertieren aller von Paperback unterstützten Formate zu HTML, Markdown oder reinem Text.
* Eine Option zum Neuladen von Dokumenten, die von anderen Programmen auf der Festplatte geändert wurden.
* Eine Option „Quelltext ansehen", um den Quelltext eines Dokuments in einem neuen Reiter zu öffnen, nützlich zum Bearbeiten von Markdown beispielsweise.
* Dokumenttext wird jetzt paginiert, was bedeutet, dass du Bücher mit Millionen von Worten in nur wenigen Sekunden laden kannst. Bitte melde Besonderheiten, die du damit findest.

##### Plattformunterstützung
* ARM64-Windows-Unterstützung!
* Native macOS-Unterstützung!
* Ein Vollbildmodus-Umschalter.

##### Dialogfeld „Alle Dokumente"
* Eine Schaltfläche zum Lokalisieren, um fehlende Bücher zu finden, deren Pfad sich gerade geändert hat.
* Ein Statusfilter und eine Statusleiste, um nach Dokumentstatus zu filtern und zu sehen, wie viele Dokumente angezeigt und ausgewählt sind.
* Die Tastenkombination `Ctrl+Shift+A` zum Aufheben der Auswahl aller Dokumente.

##### Optionen und Lesbarkeit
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

##### Navigation
* Unterstützung für die Navigation nach Container.
* Eine Option zum automatischen Verschieben des Cursors an den Anfang der Zeile beim Navigieren zwischen Zeilen, ähnlich wie der Lesemodus in Bildschirmlesern.
* Die Tastenkombination `=` zum Ankündigen des aktuellen Prozentsatzes in einem Dokument.

##### Lesezeichen
* Temporäre Lesezeichen: Du kannst eines pro Dokument haben, und sie bleiben erhalten. Verwende Schrägstrich zum Setzen und umgekehrten Schrägstrich zum Springen dorthin.

##### Wortanzahl
* Geschätzte Lesezeit im Dialog „Wortanzahl" sowie die Möglichkeit, deine Lesegeschwindigkeit einzustellen, um diese Metrik tatsächlich nützlich zu machen.
* Wenn eine Auswahl aktiv ist, wenn du den Dialog „Wortanzahl" öffnest, wird die Anzahl der ausgewählten Wörter angezeigt.

##### Tastenkombinationen
* Die Möglichkeit, jede Tastenkombination in der App durch einen einfachen Dialog anzupassen.
* Eine konfigurierbare Tastenkombination zum Wiederherstellen von Paperback aus dem Systembereich.

##### Sprachen
* Niederländisch, Finnisch und Polnisch.

##### Exportieren
* Das Menüelement „Exportieren" wurde erweitert, um zusätzlich zu Klartext auch den Export zu HTML und Markdown zu ermöglichen.

##### Updater
* Eine Schaltfläche „Abbrechen" zum Dialog „Update wird ausgeführt".
* Das Update-Programm überprüft jetzt, dass die heruntergeladene Datei nicht manipuliert wurde.

##### Webansicht
* Die Webansicht wird jetzt bei deiner aktuellen Leseposition geöffnet.

##### DAISY-Bücher
* Unterstützung für DAISY 2.0-Bücher.
* Unterstützung für DAISY 2.02-Wiedergabe.

##### Hörbücher
* Die Möglichkeit, Hörbücher abzuspielen, derzeit mit Unterstützung von DAISY Audio (einschließlich DAISY Audio + Text) und ZIP-Dateien mit Audiodateien.
* Tastenkombinationen und Menüelemente zum Abspielen/Pausieren der Narration, zum Spulen vorwärts und rückwärts sowie zum Anpassen der Spulmenge.
* Optionen zum Synchronisieren der Leseposition mit der Audiowiedergabe, zum Festlegen der Audiospulmenge und zum Auswählen, ob das Spulen über das Ende eines Kapitels hinaus zum nächsten Kapitel fortgesetzt wird.

##### CHM-Dokumente
* Unterstützung für Listen, Listenelemente, Abbildungen und Bilder.

##### PowerPoint
* PowerPoint-Dokumente unterstützen jetzt Tabellen.

#### Behoben

##### Allgemein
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

##### Dialogfeld „Alle Dokumente"
* Escape schließt die Dialoge „Dokumentinfo" und „Alle Dokumente" nicht.
* Die Titelleiste wird nach dem Schließen eines Dokuments aus dem Dialogfeld „Alle Dokumente" nicht aktualisiert.
* Readme.html wird nicht mehr zur Liste „Alle Dokumente" hinzugefügt, wenn es über Shift+F1 geöffnet wird.
* Das Entfernen von Dokumenten aus dem Dialogfeld „Zuletzt geöffnete Dokumente" schließt nun auch deren aktive Registerkarte.
* Der Suchfilter wird nun nach dem Entfernen eines Dokuments beibehalten.

##### Navigation
* Seitennavigation kündigt in einigen Situationen falschen Zeilentext an.
* Menü „Gehe zu Zeile", „Gehe zu Seite" und „Gehe zu Prozent" platzieren deinen Cursor bei großen Dokumenten an der falschen Position.
* Menü „Finden" und „Nächstes finden" berücksichtigen das geladene Dokumentfenster bei großen Dokumenten nicht.

##### Lesezeichen
* Lesezeichen- und Notiztöne sollten nun ordnungsgemäß nur abspielen, wenn du über ein Wort navigierst, das eines enthält.

##### Lesbarkeit
* Das Anwenden von Wortumbruch springt dich zum Anfang des Dokuments.

##### Web View
* Der Webansicht-Dialog ist nicht in der Größe anpassbar und öffnet sich mit einer sehr kleinen Anfangsgröße.
* Bilder sollten jetzt ordnungsgemäß in der eingebetteten Webansicht angezeigt werden.

##### Updater
* Der Updater zeigt den Inhalt von Markdown-Code-Tags in Versionshinweisen nun korrekt an.

##### DAISY Books
* DAISY-Bücher zeigen falsche Informationen in der Statusleiste an.
* Laden von DAISY-Büchern mit ungültigen Kodierungsdeklarationen.

##### RTF-Dokumente
* Analyse von RTF-Dokumenten mit Nicht-Lateinschrift-Zeichen.
* RTF `\pict`-Gruppen, damit eingebettete Bilddaten nicht länger in den Dokumenttext gelangen.

##### Mobi/AZW3 Books
* Filepos-Anker in Mobi-Büchern unterbrechen HTML-Tags und fügen Müll in den Buchtext ein.
* Links in älteren Mobi-Büchern.
* Erheblich verbesserte AZW3-Analyse.

##### Word-Dokumente
* Word-Dokumente mit gebietsschemaspezifischen Stilnamen rendern ihre Überschriften nicht ordnungsgemäß.

##### HTML/XHTML-Dokumente
* `dl`-, `dt`- und `dd`-Elemente erzeugen in XHTML-Dokumenten keine Zeilenumbrüche.

##### PDF-Dokumente
* Paperback greift nun auf Rohtext-Extraktion für falsch gekennzeichnete PDFs zurück.
* PDF-Dokumente, die Steuerzeichen in ihren Titeln und/oder Lesezeichen enthalten, führen beim Öffnen nicht mehr zu einem Absturz von Paperback.

### Version 0.8.5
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

### Version 0.8.2
* Seitenverwaltung für RTF-Dokumente hinzugefügt!
* Ein Fehler behoben, bei dem das Öffnen der Webansicht in EPUBs mit externen Links diese automatisch aktivieren würde.
* Ein Fehler behoben, bei dem der RTF-Parser in seltenen Fällen keine Leerzeichen zwischen Wörtern einfügen würde.
* Absätze werden in einigen PDF-Dokumenten nicht mehr in mehrere kurze Zeilen aufgeteilt.
* PDF-Dokumente verfügen nun über grundlegende Link- und Überschriftennavigation!
* RTF-Tabulatoren und Zeilenumbrüche werden nun exakt so dargestellt, wie sie im Dokument erscheinen.
* Zurück zur bewährten pdfium-Bibliothek gewechselt zum Parsen von PDFs, wodurch das PDF-Rendering wieder viel zuverlässiger ist.

### Version 0.8.1
* `Ctrl+Shift+T` hinzugefügt zum Erneut öffnen des letzten geschlossenen Dokuments.
* Der Dialog „Alle Dokumente" unterstützt jetzt die Auswahl mehrerer Dokumente zum gleichzeitigen Öffnen.
* Einige Fehler im RTF-Parser behoben.
* Dateipfade mit Nicht-ASCII-Zeichen (wie das bosnische š, č, ć, ž) werden nicht mehr beschädigt, wenn eine Datei über eine zweite Paperback-Instanz geöffnet wird.
* PDF-Text wird nicht mehr in falscher Reihenfolge gelesen und der Abstand um Großbuchstaben ist jetzt korrekt.
* Langsames Laden von Dokumenten beim Öffnen großer Dateien behoben.
* Lokalisierung der Ja/Nein-Schaltflächen in Bestätigungsdialogen behoben.

### Version 0.8.0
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

### Version 0.7.0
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

### Version 0.6.1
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

### Version 0.6.0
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

### Version 0.5.0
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

### Version 0.4.1
* Dem Installer wurde ein optionales Startsymbol für das Startmenü hinzugefügt.
* Das Inhaltsverzeichnis sollte jetzt in einigen Fällen übersichtlicher sein. Wenn du beispielsweise ein untergeordnetes Element und ein übergeordnetes Element mit demselben Text an derselben Position hast, wird dir jetzt nur das übergeordnete Element angezeigt.
* Das Inhaltsverzeichnis in bestimmten CHM-Dokumenten wurde korrigiert.
* Das Inhaltsverzeichnis in EPUB-3-Büchern mit absoluten Pfaden wurde korrigiert.
* CHM-Dokumente sollten jetzt ihren Titel wie in der Metadaten-Datei festgelegt anzeigen.

### Version 0.4.0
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

### Version 0.3.0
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

### Version 0.2.1
* Die Gesamtzahl der Seiten wurde zur Seitennummer im Dialog „Gehe zu Seite" hinzugefügt.
* Mit der Tabulatortaste kannst du vom Dokumentinhalt zu deiner Liste geöffneter Dokumente wechseln.
* Der Fehler wurde behoben, dass die Tastenkombinationen für Überschriften manchmal zuletzt geöffnete Dokumente öffneten, wenn du genug davon hattest.
* Paperback entfernt nun unnötige bedingte Trennstriche aus der Textausgabe.
* Der Fehler wurde behoben, dass die Navigation nach Überschriften dich manchmal auf das falsche Zeichen setzte.

### Version 0.2.0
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

### Version 0.1.0
* Erstveröffentlichung.
