<!-- machine-translated from doc/readme.md (source-hash: d86cceecefa7505d; sections: dac496c9,e2725f20,105e592c,0866bac8,7e568c6e,022141e0,b7f93f8c,899c0816,b17aa0a9,0136544f,2671102b,7e5b8f6f,6c77e381,cc45f088,9e2ee66c,19306b0d,173d3ab6,2d4a0ff2,8de6fa85,e9860ee8,32398ebd); please review and edit as needed -->

# Paperback – Version 1.3

## Einführung

Paperback öffnet E-Books, Dokumente und Hörbücher in mehr als dreißig Formaten. Jedes Dokument erhält einen eigenen Tab, und alle lassen sich mit denselben Befehlen durchsuchen, markieren und navigieren. Paperback kann außerdem vorlesen sowie Papier einscannen und in Text umwandeln. Die Bedienung mit Bildschirmlesern ist vollständig möglich, und wer visuell liest, kann Schriftart, Farben und Abstände anpassen.

Entstanden ist Paperback, weil ich für alles, was ich las, eine andere App brauchte. Im Studium schickten meine Professoren PowerPoint- und Word-Dateien, meine PDFs öffneten sich im Webbrowser, und meine eigenen Bücher waren meist EPUBs, für die wieder eine andere App nötig war. Ich bin blind, also musste ich jedes Mal auch einen anderen Satz an Befehlen lernen. In einem Sommer setzte ich mich hin, um ein paar Tage an etwas Besserem zu tüfteln, und daraus wurde der Reader, den ich mir gewünscht hatte. Wenn sich ein Buch darin nicht richtig öffnen lässt, [schick es mir](https://paperback.dev/support), und ich kümmere mich darum.

## Erste Schritte

### Paperback installieren

Paperback gibt es unter [paperback.dev/downloads](https://paperback.dev/downloads). Es ist kostenlos für Windows 10 und neuer, macOS 15 und neuer sowie die meisten Linux-Systeme.

* Unter Windows wird der Installer ausgeführt. Er fragt, ob Paperback die Standard-App für EPUB-Bücher und PDFs sein soll. Warnt Windows, dass die App nicht erkannt wird, wähle „Weitere Informationen“ und anschließend „Trotzdem ausführen“.
* Unter macOS die `.dmg` öffnen und Paperback in den Ordner „Programme“ ziehen.
* Unter Linux das AppImage herunterladen, ausführbar machen und starten. Beim ersten Start stellt es dieselben Fragen wie der Windows-Installer.

Außerdem gibt es eine portable Version, die sich auf einem USB-Stick mitnehmen lässt. Unter Windows die `.zip` entpacken, unter Linux die `.tar.gz`, und Paperback aus diesem Ordner starten. Einstellungen, Lesepositionen und Lesezeichen werden dort mit abgelegt. Der Ordner sollte nicht in „Programme“ (Program Files) liegen, da Paperback dort nichts speichern kann.

### Das erste Buch öffnen

Mit `Ctrl+O` eine Datei auswählen und mit den Pfeiltasten oder dem Befehl „Alles lesen“ des Bildschirmlesers losle­sen. Auf einem Mac gilt `Cmd` überall dort, wo in dieser Anleitung `Ctrl` steht, sofern nicht anders angegeben.

Paperback merkt sich immer, wo du aufgehört hast, und öffnet beim nächsten Start wieder alles, was zuletzt geöffnet war. Soll der Start lieber ohne geöffnete Dokumente erfolgen, schaltest du „Zuletzt geöffnete Dokumente beim Start wiederherstellen“ auf der Registerkarte „Allgemein“ der Einstellungen aus.

Es können beliebig viele Dokumente gleichzeitig geöffnet sein, jedes in einem eigenen Tab. Mit `Ctrl+Tab` wechselst du zwischen ihnen, und `Ctrl+R` listet alle Dokumente auf, die du jemals geöffnet hast.

### Zehn Tasten zum Einstieg

Viele Tastenkombinationen in Paperback bestehen aus einzelnen Buchstaben, wie die, die dein Bildschirmleser auf Webseiten verwendet. Mit diesen zehn Tasten kommst du durch die meisten Bücher. Alle übrigen sind unter [Tastenkombinationen](#keyboard-shortcuts) aufgeführt:

* `Ctrl+T` öffnet das Inhaltsverzeichnis.
* `H` springt zur nächsten Überschrift.
* `]` springt zum nächsten Abschnitt, in den meisten E-Books ist das das nächste Kapitel.
* `K` springt zum nächsten Link, und `Enter` folgt ihm.
* `Alt+Left` (`Cmd+[` unter macOS) geht zurück zu der Stelle, an der du vor dem Folgen eines Links oder einem Sprung warst.
* `Ctrl+F` sucht Text, und `F3` (`Cmd+G` unter macOS) sucht erneut.
* `=` gibt an, wie weit du im Buch bist.
* `Ctrl+Shift+B` setzt ein Lesezeichen.
* `Ctrl+Space` (`Control+Space` unter macOS) liest das Buch laut vor oder spielt es ab, wenn es ein Hörbuch ist.
* `Ctrl+F4` (`Cmd+W` unter macOS) schließt das Buch.

Mit zusätzlich `Shift` geht es bei einem Buchstaben in die Gegenrichtung. Bei Abschnitten ist es `[`.

Wenn du etwas wie „Keine Überschriften.“ hörst, enthält das Buch keine. Viele haben keine.

Jede Tastenkombination in Paperback lässt sich über „Tastenkombinationen anpassen“ auf der Registerkarte „Allgemein“ der „Einstellungen“ ändern.

## Sich zurechtfinden

### Springen per Buchstabe

Diese Buchstaben springen zum nächsten Element der jeweiligen Art, mit `Shift` zum vorherigen:

* `H` für Überschriften, oder `1` bis `6` für Überschriften der jeweiligen Ebene.
* `K` für Links.
* `P` für Seiten.
* `L` für Listen und `I` für Elemente in einer Liste.
* `T` für Tabellen.
* `G` für Bilder und `F` für Abbildungen.
* `M` für Formeln.
* `S` für Trennlinien.

`]` und `[` springen zum nächsten bzw. vorherigen Abschnitt. In einer Liste oder Tabelle führt `,` hinter deren Ende und `Shift+,` an deren Anfang.

Paperback hält beim jeweils letzten Element an. Soll stattdessen wieder oben im Dokument begonnen werden, lässt sich auf der Registerkarte „Lesen“ der Einstellungen die Option „Kreisförmige Navigation“ aktivieren.

### Links, Tabellen und Formeln

`Enter` folgt einem Link und öffnet eine Tabelle oder Formel in einem eigenen Fenster, in dem die Tabellen- und Mathematikbefehle des Bildschirmlesers funktionieren. Weblinks werden im Browser geöffnet.

`Alt+Left` (`Cmd+[` unter macOS) führt nach dem Folgen eines Links zurück, und `Alt+Right` (`Cmd+]` unter macOS) geht wieder vorwärts.

### Das Inhaltsverzeichnis und die Elementliste

`Ctrl+T` öffnet das Inhaltsverzeichnis am aktuellen Kapitel. HTML- und Markdown-Dokumente haben keines, daher erstellt Paperback eines aus ihren Überschriften.

`F7` listet alle Überschriften, Links, Seiten, Tabellen oder Listen im Dokument auf. Mit „Ansicht“ wählst du aus, welche. Das ist der schnellste Weg, einen Link zu finden, wenn nur noch bekannt ist, was darin stand.

### Zu einer Seite, Zeile oder einem Prozentwert springen

* `Ctrl+P` springt zu einer Seite.
* `Ctrl+G` (`Cmd+L` unter macOS) springt zu einer Zeile.
* `Ctrl+Shift+G` (`Cmd+Shift+L` unter macOS) springt zu einem Prozentwert.

Seitenzahlen stammen aus dem Dokument, daher enthalten viele E-Books keine.

### Suchen

`Ctrl+F` öffnet die Suche, und mit `F3` und `Shift+F3` (`Cmd+G` und `Cmd+Shift+G` unter macOS) geht es zum nächsten bzw. vorherigen Treffer, ohne die Suche erneut zu öffnen. Mit der Pfeiltaste nach unten im Suchfeld werden frühere Suchanfragen angezeigt.

„Alles finden“ listet jede Zeile mit einem Treffer auf. Einen Eintrag auswählen und `Enter` drücken, um dorthin zu springen.

Dabei lassen sich Groß- und Kleinschreibung beachten, ganze Wörter suchen oder ein regulärer Ausdruck verwenden. Paperback wählt den gefundenen Text aus. Soll nur der Cursor dorthin bewegt werden, lässt sich „Gefundenen Text hervorheben“ auf der Registerkarte „Lesen“ in den Einstellungen ausschalten.

### Auswählen und Kopieren

Alle üblichen Tasten zum Auswählen funktionieren, und `F6` wählt bei jedem Drücken mehr aus: zuerst das Wort, dann den Satz, die Zeile, den Absatz, die Seite und schließlich das gesamte Dokument. `Shift+F6` geht einen Schritt zurück, und `Ctrl+F6` liest die Auswahl vor.

Bei einem langen Abschnitt `Alt+F9` (unter macOS `Cmd+F9`) an der Stelle drücken, an der er beginnt, zum Ende des Abschnitts gehen und `Alt+F10` (unter macOS `Cmd+F10`) drücken, um alles dazwischen zu kopieren.

## Lesezeichen und Notizen

### Lesezeichen setzen

Mit `Ctrl+Shift+B` wird an der aktuellen Stelle ein Lesezeichen gesetzt. Ist zuvor Text markiert, umfasst das Lesezeichen nur diesen Text. In einem Hörbuch ohne Text wird der genaue Zeitpunkt gespeichert.

Um ein Lesezeichen zu entfernen, drückst du `B` oder `Shift+B`, bis das Lesezeichen erreicht ist, und dann erneut `Ctrl+Shift+B`. Lag es auf markiertem Text, wird es in der Liste der Lesezeichen gelöscht.

### Notiz hinzufügen

`Ctrl+Shift+N` setzt ein Lesezeichen mit angehängter Notiz. Ist an der aktuellen Position bereits ein Lesezeichen vorhanden, wird diesem eine Notiz hinzugefügt, oder die vorhandene Notiz kann bearbeitet werden. `Ctrl+Shift+W` (`Control+Shift+W` unter macOS) öffnet die Notiz in einem eigenen Fenster, was bei langen Notizen praktisch ist.

### Wieder dorthin zurückkehren

Mit `B` und `Shift+B` wird durch die Lesezeichen navigiert, mit `N` und `Shift+N` durch die Lesezeichen mit Notizen. Paperback liest zuerst die Notiz vor, dann die Zeile, in der sie steht.

`Ctrl+B` listet alle auf, beginnend mit dem Eintrag, der der aktuellen Position am nächsten liegt. Mit `Enter` springst du zu einem Eintrag, mit `Delete` wird er gelöscht. Notizen lassen sich hier auch bearbeiten. `Ctrl+Alt+B` öffnet dieselbe Liste, die nur einfache Lesezeichen enthält, und `Ctrl+Alt+M` eine Liste, die nur Notizen enthält.

Beim Wechsel zu einem Lesezeichen wird ein Ton abgespielt, bei einer Notiz ein anderer. Unter Windows kann zusätzlich ein Ton erklingen, sobald irgendwo im Wort, in der Zeile oder im Absatz, zu dem du gewechselt hast, ein Lesezeichen liegt. Das lässt sich ändern oder die Töne lassen sich ausschalten mit der Option „Töne für Lesezeichen und Notizen“ auf der Registerkarte „Audio“ der Einstellungen.

### Temporäre Lesezeichen

Manchmal soll man nur schnell etwas nachschlagen, ohne die aktuelle Stelle zu verlieren, und ein richtiges Lesezeichen wäre dafür übertrieben. Mit `/` wird ein temporäres Lesezeichen gesetzt. Danach kannst du beliebig weit wegspringen und mit `\` direkt zurückkehren. Pro Dokument gibt es ein temporäres Lesezeichen, das auch nach einem Neustart von Paperback erhalten bleibt.

### Exportieren und Importieren

`Ctrl+Shift+E` speichert Lesezeichen, Notizen und Leseposition in einer `.paperback`-Datei, `Ctrl+Shift+I` importiert eine solche Datei. Die Smartphone-Apps verwenden dieselben Dateien. Liegt neben einem Buch eine Datei mit demselben Namen, bietet Paperback beim Öffnen des Buchs an, sie zu importieren. Der Import ersetzt die vorhandenen Lesezeichen in diesem Buch.

`Ctrl+Alt+E` speichert Lesezeichen und Notizen als Text- oder HTML-Datei, die sich lesen oder an andere weitergeben lässt.

## Zuhören

Paperback kann jedes Dokument vorlesen und spielt außerdem Hörbücher ab. Mit `Ctrl+Space` (`Control+Space` unter macOS) lässt sich beides starten und beenden.

### Vorlesen

Mit `Ctrl+Space` beginnt Paperback ab dem Cursor vorzulesen. Das funktioniert unter Windows und macOS, unter Linux aber noch nicht.

Der Cursor läuft mit, und wird er verschoben, geht das Vorlesen von dort aus weiter. Du kannst mitten in einem Satz `H` drücken oder Suchen verwenden und einfach weiterhören.

* `'` springt zum nächsten Absatz, `;` einen Absatz zurück.
* `Ctrl+Shift+.` liest schneller, `Ctrl+Shift+,` langsamer.
* `Ctrl+'` macht lauter, `Ctrl+;` leiser.

Unter Windows funktionieren auch die Tasten für Wiedergabe, Pause und Überspringen an einem Headset oder einer Tastatur. Das Vorlesen endet, sobald zu einem anderen Dokument gewechselt wird.

### Eine Stimme auswählen

Die Stimmen befinden sich in der Gruppe „Vorlesen“ auf dem Reiter „Audio“ der Einstellungen, zusammen mit Geschwindigkeit und Tonhöhe. Mit „Beispiel abspielen“ lässt sich die gewählte Stimme anhören. Außerdem kann nach jedem Absatz eine Pause von bis zu einer Sekunde eingefügt werden.

Unter Windows gibt es zusätzlich eine Liste der Engines:

* OneCore ist die Standardeinstellung und enthält die Stimmen, die mit Windows mitgeliefert werden.
* SAPI 5 enthält die meisten Stimmen, die du gekauft oder selbst installiert hast, darunter auch alte 32-Bit-Stimmen. Ist dieselbe Stimme sowohl als 32-Bit- als auch als 64-Bit-Version vorhanden, lässt sich die 32-Bit-Version ausblenden.
* SAPI 4 enthält sehr alte Synthesizer, wie zum Beispiel Microsoft Sam. Sie wird nur aufgelistet, wenn sie installiert ist.

Um einem Buch eine eigene Stimme zuzuweisen, öffne die Einstellungen, während das Buch geöffnet ist, wähle die Stimme und aktiviere „Diese Stimme, Geschwindigkeit und Tonhöhe nur für dieses Buch verwenden“.

### Das Sprachwörterbuch

Wenn eine Stimme ein Wort immer wieder falsch ausspricht, lässt sich das mit dem Sprachwörterbuch beheben, auf der Registerkarte „Audio“ der Einstellungen. Hinzufügen wählen, das Wort unter „Muster“ eingeben und unter „Ersetzung“ eintragen, wie es klingen soll. Die Groß- und Kleinschreibung muss übereinstimmen. Bleibt die Ersetzung leer, wird das Wort übersprungen.

Eine Regel kann für alle Stimmen oder nur für einige gelten. Ist „Nur ganze Wörter finden“ aktiviert, betrifft eine Regel für „Ann“ nicht „Annual“.

Reguläre Ausdrücke funktionieren ebenfalls. „Gilt für“ auf „Ganze Absätze“ stellen und dann „Regulärer Ausdruck“ aktivieren. In der Ersetzung steht `\1` für das, was die erste Gruppe gefunden hat.

### Hörbücher

Paperback spielt M4B-, MP3-, FLAC-, Ogg-, Opus-, WAV- und AIFF-Dateien, DAISY-Bücher sowie ZIP-Archive mit MP3- oder M4B-Dateien ab. Die genaue Zeit, zu der das Hören beendet wurde, wird gespeichert.

* `'` und `;` springen um 10 Sekunden vor und zurück. Mit `Shift+'` und `Shift+;` lässt sich dieser Wert auf eine beliebige Dauer zwischen 5 Sekunden und einer Stunde ändern.
* `Ctrl+Shift+.` und `Ctrl+Shift+,` ändern die Geschwindigkeit von 0,5x bis 4x. Sie gilt für alle Hörbücher gleichermaßen.
* `Ctrl+'` und `Ctrl+;` ändern die Lautstärke von 10 % bis 200 %. Jedes Buch hat seine eigene Lautstärke.
* `Ctrl+J` springt zu einer Zeit, zum Beispiel `1:23:45`. Mit `+5:00` springst du fünf Minuten vor, mit `-5:00` entsprechend zurück. Bei manchen DAISY-Büchern funktioniert das nicht, da sie die Länge ihrer Aufnahmen nicht angeben.
* `=` gibt an, wie weit man im Buch fortgeschritten ist, und `Shift+=`, wie weit im Kapitel.

Manche DAISY-Bücher enthalten neben der Aufnahme auch den vollständigen Text. Dort folgt der Cursor der Sprachaufnahme, und ein Sprung zu einer Überschrift verschiebt auch die Aufnahme an diese Stelle. Das lässt sich mit der Option „Textcursor mit Audiowiedergabe synchronisieren“ auf der Registerkarte „Audio“ in den Einstellungen ausschalten.

Wenn das Springen am Ende eines Kapitels stoppt, hilft die Option „Springen über das Kapitelende hinaus wird im nächsten Kapitel fortgesetzt“ auf derselben Registerkarte.

### Der Einschlaftimer

`Ctrl+Shift+S` stellt einen Einschlaftimer ein. Sobald die Zeit abgelaufen ist, speichert Paperback die Leseposition und wird beendet. Mit erneutem Drücken von `Ctrl+Shift+S` wird der Timer abgebrochen. Die Statusleiste zeigt die verbleibende Zeit an.

## Scannen und Texterkennung

Die Texterkennung wandelt ein Bild von Text in Text um, der sich lesen lässt. Paperback nutzt die in Windows und macOS integrierte Texterkennung, die die Sprachen liest, die in den Systemeinstellungen hinzugefügt wurden. Unter Linux werden Tesseract und die zugehörigen Sprachpakete über die Paketverwaltung installiert.

### Gescannte PDFs

Manche PDFs bestehen nur aus Bildern ihrer Seiten. Paperback zeigt bei jeder dieser Seiten „[Nur Bild. Enter drücken für Texterkennung.]“ an, und ein Druck auf `Enter` liest diese Seite.

Um alle Seiten zu lesen, `Ctrl+Shift+O` für Texterkennung (Stapelverarbeitung) drücken und Texterkennung wählen. Stattdessen lässt sich auch ein Seitenbereich angeben. Seiten, die bereits Text enthalten, werden übersprungen, es sei denn, „Textseiten einbeziehen“ ist aktiviert. Zum Abbrechen erneut `Ctrl+Shift+O` drücken.

Manche PDFs enthalten unsinnigen Text, meist durch eine fehlerhafte Texterkennung von jemand anderem. `Ctrl+Shift+R` liest die aktuelle Seite erneut und ersetzt den vorhandenen Text. Das funktioniert auch bei Comics.

Paperback speichert den erkannten Text, sodass er beim nächsten Öffnen des Dokuments weiterhin vorhanden ist.

### Text in Bildern

Mit `Enter` auf einem Bild wird der darin enthaltene Text vorgelesen. Ist das Bild zugleich ein Link, folgt `Enter` dem Link, und das Kontextmenü (`Shift+F10`) enthält den Befehl zum Lesen des Bildtexts. Über dasselbe Menü lässt sich das Bild in einer Datei speichern.

### Papier scannen

Datei > Dokument scannen scannt Papier mit dem Scanner und öffnet es als Dokument. Paperback spricht jeden Schritt aus, und das eigene Fenster des Scanners wird nie geöffnet.

Jeder Scanner, der in der Scan-App des Systems funktioniert, sollte auch hier funktionieren, auch Netzwerkscanner. Unter Linux werden `sane-utils` und für Netzwerkscanner zusätzlich `sane-airscan` installiert.

Beim ersten Mal sucht Paperback nach Scannern und listet sie auf. Danach wird der zuletzt verwendete Scanner benutzt. Andere Scanner suchen startet die Suche erneut. Zur Auswahl stehen:

* Quelle: der Flachbettscanner oder eine bzw. beide Seiten jedes Blatts im Dokumenteneinzug.
* Farbe: Graustufen oder Farbe. Die Texterkennung liest beides gleich gut, und Graustufendateien sind nur ein Drittel so groß.
* Auflösung: 300 DPI ist für die Texterkennung am besten geeignet.
* Leere Seiten überspringen: gedacht für den Dokumenteneinzug, standardmäßig ist die Option aus. Eine Seite mit nur einer schwachen Unterschrift kann leer wirken.

Paperback merkt sich diese Einstellungen für jeden Scanner.

### Den Flachbettscanner verwenden

Eine Seite mit der bedruckten Seite nach unten auf das Glas legen und „Scannen“ wählen. Paperback liest sie ein, öffnet sie als Dokument und meldet, was erkannt wurde, etwa „Seite 1: 245 Worte.“ Der Fokus liegt danach auf „Nächste Seite scannen“ unter dem Text. Die nächste Seite auflegen und `Enter` drücken, oder `Shift+Tab` drücken, um das bisher Gelesene zu lesen.

Wirkt eine Seite leer, liegt sie wahrscheinlich falsch herum. Die Seite umdrehen und „Erneut scannen“ wählen, oder „Überspringen“ wählen, um sie auszulassen. Hat eine Seite nur sehr wenig Text oder läuft der Text über den Rand, liegt sie wahrscheinlich nicht gerade, und Paperback bietet auch dafür „Erneut scannen“ an.

### Den Dokumenteneinzug verwenden

Die Seiten einlegen und „Scannen“ wählen. Das Dokument wird geöffnet, sobald die erste Seite gelesen wurde, und das Lesen kann beginnen, während die übrigen Seiten noch gescannt werden. Neue Seiten werden am Ende angefügt und verschieben die Leseposition nicht. Ist der Einzug leer, nennt Paperback, wie viele Seiten gescannt wurden und bei welchen es Probleme gab. Um weitere Seiten hinzuzufügen, diese einlegen, mit `Tab` unter dem Text zu „Mehr scannen“ wechseln und `Enter` drücken. „Stopp“ befindet sich an derselben Stelle, solange Seiten gescannt werden.

Seiten, die auf dem Kopf standen oder seitlich eingelegt waren, werden richtig herum gedreht, sowohl vom Flachbettscanner als auch vom Einzug.

Ist „Leere Seiten überspringen“ auf „An“ gestellt, bleibt eine Seite mit Tinte immer erhalten, auch wenn die Texterkennung sie nicht lesen kann. Fotos und Handschrift bleiben erhalten. Ohne diese Option bleiben leere Seiten erhalten, und Paperback nennt, welche es waren.

Ein Scan kann erst gespeichert oder geschlossen werden, wenn die letzte Seite gelesen wurde.

### Seiten später hinzufügen

Jedes Dokument, das mit Paperback gescannt wurde, hat unter seinem Text eine Schaltfläche „Mehr scannen“, auch wenn es gespeichert und erneut geöffnet wurde. So lässt sich ein ganzer Stapel Post in einem Dokument aufbewahren. Seiten, die zu einem gespeicherten Scan hinzugefügt werden, werden beim Scannen gespeichert.

Datei > Weitere Seiten scannen bewirkt dasselbe von jeder Stelle im Dokument aus. Dafür gibt es keine Tastenkombination, bis du über „Tastenkombinationen anpassen“ auf dem Tab „Allgemein“ der „Einstellungen“ eine festlegst.

### Einen Scan speichern

Über Datei > Scan speichern unter oder „Speichern“ unter dem Text wird ein Comic-Archiv (`.cbz`) der Seiten samt Text gespeichert. Paperback öffnet es auf jedem Computer, ohne die Texterkennung erneut auszuführen, und andere Comic-Reader zeigen die Seiten an.

Außerdem lässt sich ein PDF oder ein JPEG jeder Seite speichern, zum Drucken oder Weitergeben. Diese enthalten nur die Bilder und keinen Text, daher behandelt Paperback den Scan weiterhin als nicht gespeichert. Für den reinen Text dient Datei > Exportieren.

Paperback fragt nach, bevor ein nicht gespeicherter Scan geschlossen wird. Wird das Programm mit einem geöffneten Scan beendet oder stürzt Paperback ab, ist der Scan beim nächsten Start noch vorhanden.

## Braillebücher

Paperback öffnet BRF-, PEF-, eBraille- und BES-Dateien sowie Braillebücher von BARD und wandelt sie zurück in Schwarzschrift. Sie funktionieren mit Sprachausgabe, Suchen und allem anderen wie jedes andere Buch.

Englische BRF-Dateien geben nicht an, ob sie in EBAE oder UEB vorliegen, deshalb ermittelt Paperback das anhand des Textes. Wird ein Buch falsch erkannt, lässt sich die richtige Brailleschrift über Ansicht > Brailleschrift auswählen. Für andere Sprachen wird die Brailleschrift unter „Brailleschrift für BRF- und PEF-Bücher“ auf der Registerkarte „Dokumente“ der Einstellungen gewählt. eBraille- und BARD-Bücher geben an, in welcher Brailleschrift sie vorliegen.

Japanische Bücher erscheinen als Kana, weil die Brailleschrift die Kanji nicht festhält.

Wer auf einer Braillezeile liest, aktiviert auf der Registerkarte „Dokumente“ die Option „Braillebücher für das Lesen auf einer Braillezeile in Braille belassen“. Dann erscheint die Brailleschrift so, wie sie geschrieben wurde.

## Darstellung der Bücher ändern

Diese Optionen befinden sich alle auf der Registerkarte „Darstellung“ in den Einstellungen:

* Schriftart mit Größe und Farbe. „Schriftart wählen“ öffnet das Schriftartfenster des Systems.
* Hintergrundfarbe. „Papierfarbe verwenden“ liefert ein warmes Off-White oder ein warmes Fast-Schwarz, wenn der Text hell ist.
* Wortumbruch, der sich auch mit `Ctrl+Alt+W` ein- und ausschalten lässt.
* „Zeilenlänge begrenzen“ hält Zeilen bei ungefähr der gewählten Zeichenanzahl, von 20 bis 200. Dafür muss der Wortumbruch eingeschaltet sein. Der Bildschirmleser liest auch die kürzeren Zeilen vor.
* Zeilen-, Absatz- und Buchstabenabstand.
* Textausrichtung.

`F11` (`Control+Cmd+F` unter macOS) schaltet den Vollbildmodus ein.

## Ändern, wie Dokumente gelesen werden

### PDFs, die in falscher Reihenfolge gelesen werden

Ein PDF kann seinen Text in beliebiger Reihenfolge speichern, und manche setzen die zweite Spalte mitten in die erste. Unter Ansicht > Seitenlayout lassen sich diese Optionen ausprobieren:

* Automatisch folgt der Reihenfolge, die das PDF vorgibt, und fügt die Zeilen zu Absätzen zusammen. Das ist die Vorgabe.
* Nach Spalten ignoriert diese Reihenfolge und ermittelt die Spalten anhand der Position des Textes auf der Seite.
* Nach Spalten, jede Zeile einzeln macht dasselbe, fügt aber keine Zeilen zusammen. Das eignet sich gut für Gedichte und Code.
* Jede Zeile einzeln, in der Reihenfolge des Dokuments folgt der Reihenfolge des PDFs, ohne Zeilen zusammenzufügen.

Paperback merkt sich die Auswahl für das jeweilige Dokument. Um sie für alle Dokumente zu ändern, dient der Reiter „Dokumente“ in den Einstellungen. XPS-Dateien funktionieren auf die gleiche Weise.

Paperback entfernt außerdem Kopf- und Fußzeilen, die sich auf jeder Seite wiederholen. Wenn dadurch etwas fehlt, das du behalten wolltest, deaktiviere auf dem Reiter „Dokumente“ die Option „Wiederholte Seitenkopf- und Fußzeilen entfernen“.

### Textdateien voller falscher Zeichen

Eine alte Textdatei gibt womöglich nicht an, welche Zeichenkodierung sie verwendet, und Paperback rät manchmal falsch. Die passende Kodierung lässt sich unter Ansicht > Mit Zeichenkodierung erneut öffnen auswählen. Paperback merkt sie sich für diese Datei. Das funktioniert bei reinem Text, HTML, Markdown und reStructuredText.

### Leere Zeilen in Textdateien

Enthält eine TXT- oder RTF-Datei mehrere leere Zeilen hintereinander, zeigt Paperback nur eine an. Um gar keine leeren Zeilen anzuzeigen, aktiviere auf der Registerkarte „Dokumente“ die Option „Leere Zeilen aus TXT- und RTF-Dokumenten entfernen“. Bei Büchern mit festem Zeilenumbruch, wie etwa denen von Project Gutenberg, bleibt die Option besser ausgeschaltet, da dort eine leere Zeile einen Absatz beendet.

### Mathematik

„Mathematik anzeigen als“ auf der Registerkarte „Dokumente“ der Einstellungen legt fest, wie Formeln im Text geschrieben werden: AsciiMath (`x^2 + 1/2`), Worte, Nemeth-Brailleschrift oder Unified English Braille. Beim Vorlesen werden sie immer in Worten gesprochen. `Enter` auf einer Formel öffnet sie für die eigenen Mathematikbefehle des Bildschirmlesers.

Paperback liest Text zwischen Dollarzeichen in Markdown als Mathematik. Wenn Dateien Dollarzeichen für Preise verwenden, lässt sich das auf derselben Registerkarte ausschalten.

### Links, Bilder und Tabellen

Diese Optionen stehen ebenfalls auf der Registerkarte „Dokumente“:

* „Links im Text markieren“ sorgt dafür, dass der Bildschirmleser „Link“ ansagt. Die Option ist unter Windows und macOS standardmäßig aktiviert.
* „Bilder und Abbildungen ausblenden“ entfernt Bilder und ihre Beschreibungen aus dem Text. Gescannte Seiten und Comics behalten ihre Beschreibungen.
* „Tabellen innerhalb darstellen“ übernimmt den Text einer Tabelle ins Dokument. Ist die Option deaktiviert, gibt es stattdessen einen Link zu jeder Tabelle.

### Bücher mit mehr als einer Version

Manche EPUB-Bücher enthalten mehrere Versionen desselben Textes, etwa das Original und eine Übersetzung. `F8` wechselt zur nächsten Version, `Shift+F8` zur vorherigen. Die gelesene Textstelle bleibt erhalten, und Paperback nennt die jeweilige Version.

`Ctrl+F8` (`Cmd+F8` unter macOS) listet die Versionen auf. Wird dort eine Version abgewählt, überspringt `F8` sie in diesem Buch.

Paperback öffnet ein Buch in der Version, die für die eigene Sprache markiert ist, sonst in der ersten. Sobald eine Version gewählt wurde, wird das Buch künftig in dieser geöffnet.

### Dateien, die sich ändern, und Dateien aus dem Web

Ändert sich eine geöffnete Datei, liest Paperback sie erneut ein und behält die Leseposition bei. Das lässt sich auf der Registerkarte „Allgemein“ der Einstellungen abschalten. Mit `F5` wird das Neuladen manuell ausgelöst.

`Ctrl+L` (`Cmd+Option+O` unter macOS) öffnet ein Dokument über einen Weblink. `F5` lädt es erneut herunter. Beim Start von Paperback werden die zuvor geöffneten Dokumente erneut heruntergeladen, sofern sie höchstens 2 MB groß sind.

### Das ursprüngliche Dokument

`Ctrl+Shift+V` öffnet den gelesenen Inhalt in der Webansicht, einem kleinen Browserfenster. `Escape` schließt sie. `Ctrl+U` öffnet den Quelltext des Dokuments in einem neuen Tab.

## Exportieren

Mit `Ctrl+E` wird das Dokument als reiner Text exportiert. Unter Datei > Exportieren stehen zusätzlich HTML und Markdown zur Verfügung, die Überschriften, Links und Listen beibehalten. Werkzeuge > Auswahl exportieren exportiert nur den markierten Text, wahlweise in jedem der drei Formate.

Zum gleichzeitigen Konvertieren vieler Dateien dient [pb](#pb-the-command-line-tool).

## Scribe for Documents

Scribe for Documents ist der Onlinedienst von Pneuma Solutions, mit dem sich Dokumente barrierefrei machen lassen. Er liest eingescannte Seiten und beschreibt Bilder. Ein Konto ist erforderlich, und jede konvertierte Seite verbraucht eine deiner Scribe-Seiten. Paperback arbeitet unter Windows und macOS damit zusammen.

### Anmeldung

Auf dem Tab „Scribe“ in den Einstellungen „Anmelden“ wählen, im Browser anmelden und zu Paperback zurückkehren. Der Tab zeigt dann an, wie viele Seiten noch übrig sind, und enthält die Kontoeinstellungen für neue Konvertierungen, etwa Sprache, Stimme und Brailletabelle. Sie werden mit der Scribe-Website geteilt.

### Ein Dokument konvertieren

Mit „Dienste > Scribe > Dokument konvertieren“ wird das geöffnete Dokument konvertiert, oder ein anderes, das du auswählst. Paperback nennt vor dem Start, wie viele Seiten dafür verbraucht werden. Reicht das Guthaben nicht aus, konvertiert Scribe eine kostenlose Vorschau der ersten Seiten.

Das Lesen kann beginnen, während der Rest noch konvertiert wird. Bei einer PDF-Datei zeigt die Statusleiste den Fortschritt an.

### Deine Scribe-Dokumente

Dienste > Scribe > Meine Dokumente listet alles auf, was sich in deinem Konto befindet. Ein Dokument lässt sich öffnen, in den Papierkorb verschieben oder als EPUB, Word, PDF, HTML, Braille, DAISY, MP3 oder MOBI speichern. Das Erstellen der Datei kann eine Weile dauern. Wenn du abbrichst, arbeitet Scribe weiter daran, und mit einem erneuten Speichern unter wird das Ergebnis übernommen.

Eine Konvertierung bleibt in deinem Scribe-Konto, und Paperback behält keine Kopie. Für den Erhalt von Leseposition und Lesezeichen das Dokument als Datei speichern. Scribe löscht Dokumente im Papierkorb nach 7 Tagen endgültig.

## iPhone, iPad und Android

Paperback ist im App Store für iPhone und iPad (iOS 17 und neuer) sowie bei Google Play für Android (7 und neuer) erhältlich. Es öffnet dieselben Formate wie auf einem Computer.

### Ein Buch öffnen

Auf „Buch öffnen“ tippen oder eine Datei aus einer anderen App öffnen und Paperback auswählen. Wer kein Buch zur Hand hat, öffnet mit „Beispielbuch ausprobieren“ ein illustriertes *Alice im Wunderland*.

„Buch öffnen“ lang drücken oder die Aktionen des Bildschirmlesers verwenden, um `.paperback`-Dateien zu importieren und zu exportieren. Unter iOS findet sich dort auch „Zuletzt geöffnete Dokumente“, und Android bietet einen Befehl zum Öffnen eines Weblinks.

Android hat außerdem einen eigenen Dateibrowser, der sich in den Einstellungen aktivieren lässt. Er benötigt die Berechtigung „Zugriff auf alle Dateien“ und öffnet große Dateien, ohne sie vorher zu kopieren.

### Hören und Lesen

Der Schalter unter den Tabs hat zwei Optionen. Unter „Lesen“ liest du den Text mit deinem Bildschirmleser oder visuell. Unter „Hören“ liest Paperback vor und macht im Hintergrund und bei gesperrtem Bildschirm weiter. Hörbücher spielen unter „Hören“ ihre eigene Aufnahme ab.

„Hören“ zeigt das aktuelle Kapitel und einen Schieberegler „Buchfortschritt“, der das Buch in Prozentschritten durchläuft. Unter Android ergänzt „Kapitelfortschritt anzeigen“, wie weit du im Kapitel bist.

### Die Lesekontrolle

Die Leiste am unteren Bildschirmrand enthält:

* Die Einheit, nach der navigiert wird, etwa Absatz, Überschrift oder Seite. Durch Hoch- oder Runterwischen darauf lässt sie sich ändern.
* Zurück, Abspielen und Weiter.
* Die Sprechgeschwindigkeit. Durch Hoch- oder Runterwischen wird sie geändert.

Auch auf der Schaltfläche „Abspielen“ kann durch Hoch- oder Runterwischen navigiert werden. Wer das ständig nutzt, aktiviert in den Einstellungen die Option „Hide previous and next buttons“. „Hochwischen bewegt vorwärts“ legt fest, in welche Richtung die Wischgesten wirken.

### Lesezeichen und Notizen

Die Lesezeichen-Schaltfläche oben setzt ein Lesezeichen am aktuellen Absatz oder entfernt das vorhandene. In einem Hörbuch ohne Text wird die genaue Zeit gespeichert. Lang drücken oder die Aktionen des Bildschirmlesers verwenden, um eine Notiz zu schreiben oder die Liste der Lesezeichen zu öffnen.

In „Lesen“ hat jeder Absatz Aktionen des Bildschirmlesers für sein Lesezeichen und seine Notiz. Unter iOS bietet der Rotor von VoiceOver ebenfalls Lesezeichen an. In „Hören“ wird die Notiz eines Absatzes darunter angezeigt, und durch Antippen lässt sie sich bearbeiten.

Auf einem Lesezeichen in der Liste unter iOS wischen oder es unter Android lang drücken, um die Notiz zu bearbeiten oder das Lesezeichen zu löschen. Die Aktionen des Bildschirmlesers leisten dasselbe.

Sobald ein Buch Lesezeichen enthält, lässt sich in der Leseleiste von Lesezeichen zu Lesezeichen navigieren.

### Versionen eines Buches

Bei einem Buch mit mehreren Versionen kann zwischen den Versionen gewechselt werden. Die gerade gelesene Textstelle bleibt dabei erhalten.

* Um aus einer Liste zu wählen, unter „Weitere Optionen“ den Eintrag „Versionen“ auswählen. Dort auf „Bearbeiten“ tippen, um eine Version auszuschalten. Flicks und Wischgesten überspringen sie dann in diesem Buch, sie lässt sich aber weiterhin aus der Liste wählen.
* Unter „Hören“ steht die Version direkt über dem Schieberegler „Buchfortschritt“. Durch Hoch- oder Runterwischen darauf wird sie geändert, durch doppeltes Tippen öffnet sich die Liste.
* Unter „Lesen“ auf iOS mit drei Fingern nach links flicken für die nächste Version und nach rechts für die vorherige. VoiceOver sagt an, welche Version es ist.

### Weitere Optionen

Dieses Menü enthält alles Übrige:

* Inhaltsverzeichnis öffnet sich am gerade gelesenen Kapitel.
* Versionen listet die Versionen eines Buches mit mehreren Versionen auf.
* Elemente listet die Überschriften oder Links des Dokuments auf.
* Suchen funktioniert wie auf einem Computer. Nach einer Suche in Hören kann auch in der Leseleiste von Treffer zu Treffer gewechselt werden. Paperback hält nach dem Lesen eines Treffers an, es sei denn, „Nach Suchtreffern Lesen stoppen“ wird in den Einstellungen ausgeschaltet.
* Gehe zu springt zu einer Zeile, einer Seite oder einem Prozentwert.
* Zuletzt geöffnete Dokumente listet alles auf, was bisher geöffnet wurde. Wurde eine Datei verschoben, kann sie mit Finden wiedergefunden werden.
* Dokumentinfo enthält den Titel, den Autor, den Fortschritt und die Wortanzahl.
* Exportieren speichert das Dokument als reinen Text, HTML oder Markdown.
* Einschlaftimer beendet das Lesen nach der gewählten Zeit. Erneutes Öffnen zeigt die verbleibende Zeit an oder bricht den Timer ab.
* Sprachausgabe für dieses Buch gibt unter iOS diesem Buch eine eigene Stimme, Geschwindigkeit oder Tonhöhe.
* Mit Zeichenkodierung erneut öffnen behebt unter Android Textdateien mit falschen Zeichen.

Um unter iOS alle Dokumente zu schließen, lange auf einen beliebigen Tab drücken. Unter Android befindet sich Alle schließen in diesem Menü.

### Einstellungen auf dem Smartphone

Stimmen, Sprechgeschwindigkeit, Tonhöhe, die Pause zwischen Absätzen und das Aussprachewörterbuch befinden sich unter Sprachausgabe. Android bietet dort zusätzlich die Wahl der Sprachengine.

Unter Lesbarkeit gibt es Textgröße, Abstände, Ausrichtung, eine Serifenschrift, Text mit hohem Kontrast und Papierseite, einen warmen Hintergrund, der anfangs aktiviert ist. Auf iOS lässt sich außerdem zwischen hellem und dunklem Erscheinungsbild wählen.

Ebenfalls änderbar sind das Seitenlayout von PDFs, die Schreibweise von Formeln und das Ausblenden von Bildern. Diese Einstellungen funktionieren wie [auf dem Computer](#changing-how-documents-are-read).

### Tastaturen und Headsets

Wird eine Tastatur angeschlossen, entsprechen die Buchstaben zum Navigieren und die Tastenkombinationen für Lesezeichen, Suchen, Gehe zu, Inhaltsverzeichnis und Einschlaftimer denen auf einem Computer. Unter iOS wird `Cmd` anstelle von `Ctrl` verwendet. Mit `Space` wird abgespielt und pausiert. `F8` und `Shift+F8` wechseln zur nächsten und zur vorherigen Version eines Buches, und unter Android listet `Ctrl+F8` die Versionen auf. Unter iOS funktionieren die Buchstaben nur, wenn die Einzelbuchstaben-Schnellnavigation (Quick Nav) von VoiceOver ausgeschaltet ist.

Unter Android wird die Taste am Headset einmal gedrückt, um abzuspielen oder zu pausieren, zweimal, um vorwärts zu springen, und dreimal, um zurückzuspringen.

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

## Tastenkombinationen

Alle lassen sich über „Tastenkombinationen anpassen“ auf der Registerkarte „Allgemein“ in den Einstellungen ändern. Auf einem Mac steht `Cmd` für `Ctrl`, sofern nicht eine andere Taste angegeben ist.

Satzzeichen sind nach den Tasten einer US-Tastatur benannt. Bei einem anderen Tastaturlayout wird die Taste an derselben Stelle gedrückt. Auf einer ungarischen Tastatur beispielsweise funktioniert die Taste mit der Beschriftung `é` als `;`.

Eine Tastenkombination funktioniert unter Windows und Linux aus jedem Programm heraus: `Ctrl+Alt+P` zeigt Paperback an oder blendet es aus. Sie lässt sich auf der Registerkarte „Systemweit“ unter „Tastenkombinationen anpassen“ ändern.

### Datei

* `Ctrl+O`: Ein Dokument öffnen.
* `Ctrl+L` (`Cmd+Option+O` unter macOS): Ein Dokument über einen Weblink öffnen.
* `Ctrl+F4` (`Cmd+W` unter macOS): Schließt das Dokument.
* `Ctrl+Shift+F4` (`Cmd+Shift+W` unter macOS): Alle Dokumente schließen.
* `Ctrl+Shift+T`: Öffnet das zuletzt geschlossene Dokument erneut.
* `Ctrl+R`: Listet alle bisher geöffneten Dokumente auf.
* `Ctrl+Shift+C`: Zeigt die Datei in ihrem Ordner an.
* `Ctrl+E`: Exportiert als reinen Text.
* `Ctrl+Shift+E`: Exportiert Lesezeichen, Notizen und Leseposition in eine `.paperback`-Datei.
* `Ctrl+Shift+I`: Importiert eine `.paperback`-Datei.
* `Ctrl+Alt+E`: Exportiert Lesezeichen und Notizen als Text oder HTML.
* `Ctrl+Q`: Beenden.

Dokument scannen, Scan speichern unter sowie der Export nach HTML und Markdown haben keine Tastenkombinationen, bis du ihnen welche zuweist.

### Bearbeiten

* `Ctrl+F`: Suchen.
* `F3` (`Cmd+G` unter macOS): Nächstes finden.
* `Shift+F3` (`Cmd+Shift+G` unter macOS): Vorheriges finden.
* `F6`: Auswahl erweitern: Wort, Satz, Zeile, Absatz, Seite, dann das gesamte Dokument. Unter macOS und Linux entfällt die Zeile.
* `Shift+F6`: Auswahl verkleinern.
* `Ctrl+F6`: Auswahl vorlesen.
* `Alt+F9` (`Cmd+F9` unter macOS): Markiert den Anfang einer Auswahl.
* `Alt+F10` (`Cmd+F10` unter macOS): Kopiert von der Markierung bis zum Cursor.
* `Alt+Shift+F9` (`Cmd+Shift+F9` unter macOS): Springt zurück zur Markierung.

### Ansicht

* `F5`: Aktualisiert das Dokument.
* `F8` / `Shift+F8`: Nächste oder vorherige Version eines Buchs, das mehrere Versionen enthält.
* `Ctrl+F8` (`Cmd+F8` unter macOS): Listet die Versionen des Buchs auf.
* `Ctrl+Alt+W`: Schaltet den Zeilenumbruch ein oder aus.
* `F11` (`Control+Cmd+F` unter macOS): Vollbild.
* `Ctrl+Shift+V`: In Webansicht öffnen.
* `Ctrl+U`: Zeigt den Quelltext an.

### Gehe zu

Mit zusätzlich gedrückter `Shift`-Taste springen die Buchstaben und Zahlen zum jeweils vorherigen Element.

* `Ctrl+T`: Inhaltsverzeichnis.
* `F7`: Elementeliste.
* `Ctrl+G` (`Cmd+L` unter macOS): Zu einer Zeile gehen.
* `Ctrl+Shift+G` (`Cmd+Shift+L` unter macOS): Zu einem Prozentwert gehen.
* `Ctrl+P`: Zu einer Seite gehen.
* `=`: Kündigt an, wie weit du im Dokument bist, sowie die Seite oder die Zeit.
* `Alt+Left` (`Cmd+[` unter macOS): Zurückgehen.
* `Alt+Right` (`Cmd+]` unter macOS): Vorwärts gehen.
* `[` und `]`: Vorheriger und nächster Abschnitt.
* `H`: Nächste Überschrift.
* `1` bis `6`: Nächste Überschrift auf dieser Ebene.
* `P`: Nächste Seite.
* `K`: Nächster Link.
* `L`: Nächste Liste.
* `I`: Nächster Listeneintrag.
* `T`: Nächste Tabelle.
* `G`: Nächstes Bild.
* `F`: Nächste Abbildung.
* `M`: Nächste Formel.
* `S`: Nächster Trenner.
* `,`: Hinter das Ende einer Liste oder Tabelle springen. `Shift+,` springt zu deren Anfang.

### Lesezeichen

* `Ctrl+Shift+B`: Fügt ein Lesezeichen hinzu oder entfernt es.
* `Ctrl+Shift+N`: Fügt eine Notiz hinzu oder bearbeitet sie.
* `Ctrl+Shift+W` (`Control+Shift+W` unter macOS): Liest die Notiz in einem eigenen Fenster.
* `B` und `Shift+B`: Nächstes und vorheriges Lesezeichen.
* `N` und `Shift+N`: Nächste und vorherige Notiz.
* `Ctrl+B`: Listet Lesezeichen und Notizen auf.
* `Ctrl+Alt+B`: Listet nur Lesezeichen auf.
* `Ctrl+Alt+M`: Listet nur Notizen auf.
* `/`: Setzt das temporäre Lesezeichen.
* `\`: Springt zum temporären Lesezeichen.

### Audio

* `Ctrl+Space` (`Control+Space` unter macOS): Abspielen oder pausieren.
* `'` und `;`: Vorwärts und zurück springen.
* `Shift+'` und `Shift+;`: Jeweils um mehr oder weniger überspringen.
* `Ctrl+Shift+.` und `Ctrl+Shift+,`: Schneller und langsamer.
* `Ctrl+'` und `Ctrl+;`: Lauter und leiser.
* `Ctrl+J`: Zu einer Zeitangabe in einem Hörbuch springen.
* `Shift+=`: Ansagen, wie weit du im Kapitel bist und wie viel noch übrig ist.

### Werkzeuge und Hilfe

* `Ctrl+W` (`Control+W` unter macOS): Wortanzahl und Lesezeit, bei vorhandener Auswahl für diese.
* `Ctrl+I`: Dokumentinformationen.
* `Ctrl+Shift+O`: Texterkennung (Stapelverarbeitung).
* `Ctrl+Shift+R`: Die aktuelle Seite per Texterkennung erkennen.
* `Ctrl+Shift+S`: Schlaf-Timer festlegen oder abbrechen.
* `Ctrl+,`: Einstellungen.
* `F1`: Dieses Handbuch im Browser öffnen.
* `Shift+F1`: Dieses Handbuch in Paperback öffnen.
* `Ctrl+Shift+U`: Auf Updates prüfen.
* `Ctrl+D`: Spenden.
* `Ctrl+F1`: Über Paperback.

### Registerkarten und das Dokument

* `Ctrl+Tab` und `Ctrl+Shift+Tab`: Nächstes und vorheriges Dokument.
* `Ctrl+1` bis `Ctrl+9`: Zu einem der ersten neun Dokumente wechseln.
* `Delete` in der Registerkartenleiste: Schließt dieses Dokument.
* `Enter` oder `Space`: Folgt einem Link oder öffnet eine Tabelle oder Formel.
* `Enter` auf einer gescannten Seite oder einem Bild: Liest den Text per Texterkennung.
* `Shift+F10`: Öffnet das Kontextmenü.

## Einstellungen

Mit `Ctrl+,` werden die Einstellungen geöffnet. Unter macOS werden Änderungen sofort übernommen. Überall sonst gelten sie, sobald du auf OK drückst.

### Allgemein

* „Zuvor geöffnete Dokumente beim Start wiederherstellen“ ist anfangs aktiviert.
* „Geänderte Dokumente automatisch neu laden“ ist anfangs aktiviert.
* „Anzahl der zuletzt geöffneten Dokumente“ legt fest, wie viele im Menü „Zuletzt geöffnete Dokumente“ stehen. „Zeige alle“ in diesem Menü enthält immer alle.
* „Maximiert starten“ öffnet das Fenster von Paperback in voller Größe.
* „In den Infobereich minimieren“ gilt für Windows.
* „Beim Start auf Updates prüfen“ sowie die Wartezeit, bis erneut nachgefragt wird, wenn du mit Nein antwortest.
* „Sprache“ ist die Sprache von Paperback selbst.
* Tastenkombinationen anpassen.

### Lesen

* „Kompaktes Menü ‚Gehe zu‘ anzeigen“ legt die Befehle für Überschriften, Links und so weiter in Untermenüs. Wenn die Option ausgeschaltet ist, stehen alle in einem langen Menü.
* „Kreisförmige Navigation“ beginnt am anderen Ende von vorn, wenn keine Überschriften, Links und so weiter mehr folgen.
* „Zum Zeilenanfang springen“ setzt den Cursor an den Anfang jeder Zeile, zu der du mit den Pfeiltasten gehst. Die Option ist für Windows gedacht.
* „Gefundenen Text hervorheben“ markiert, was „Finden“ findet.
* „Markierung von der ursprünglichen Cursorposition aus erweitern“ bewirkt, dass jeder Druck auf `F6` dort beginnt, wo der Cursor war, und nicht bei dem, was bereits markiert ist.
* „Lesegeschwindigkeit (Worte pro Minute)“ gilt für die Lesezeit in der Wortanzahl.

### Audio

Das Kapitel [Hören](#listening) behandelt die Stimmen und das Sprachwörterbuch.

* „Töne für Lesezeichen und Notizen“ legt fest, wann sie abgespielt werden.
* „Cursor mit Audiowiedergabe synchronisieren“ bewegt den Cursor mit der Sprachausgabe mit.
* „Audiosprungweite“ bestimmt, wie weit `'` und `;` in Hörbüchern springen.
* „Springen über das Kapitelende hinaus wechselt ins nächste Kapitel“.

### Darstellung und Dokumente

Siehe [Darstellung von Büchern ändern](#changing-how-books-look), [Wiedergabe von Dokumenten ändern](#changing-how-documents-are-read) und [Braille-Bücher](#braille-books).

### Scribe

Siehe [Scribe für Dokumente](#scribe-for-documents). Diese Registerkarte gibt es unter Windows und macOS.

### Erweitert

* „Update-Kanal“ kann Stabil oder Entwicklung sein. „Entwicklung“ liefert jede Änderung, sobald ich sie vornehme, einschließlich Fehlern.
* „Protokollierungsstufe“ legt fest, wie viel Paperback in sein Protokoll schreibt. Am besten auf Debug lassen, denn das hilft mir, ein gemeldetes Problem zu beheben.

## pb, das Kommandozeilenwerkzeug

`pb` konvertiert jedes Dokument, das Paperback öffnen kann, in reinen Text, HTML oder Markdown. Es wird mit Paperback geliefert. Unter Windows kann der Installer es zu deinem `PATH` hinzufügen. Unter Linux übernimmt das der Einrichtungsdialog.

So wird ein Buch als Text angezeigt:

```
pb book.epub
```

So wird jede PDF-Datei in einem Ordner in Markdown konvertiert und die Ergebnisse werden in einem Ordner namens `out` abgelegt:

```
pb *.pdf --format markdown --output-dir out
```

Das sind die Optionen, die am ehesten gebraucht werden. Alle weiteren zeigt `pb --help`:

* `-f` oder `--format`: `text`, `html` oder `markdown`.
* `-o` oder `--output`: Die Datei, die geschrieben wird, für ein einzelnes Dokument.
* `--output-dir`: Der Ordner, in den geschrieben wird, für mehrere Dokumente.
* `--force`: Ersetzt bereits vorhandene Dateien.
* `--files-from`: Konvertiert die Dokumente, die in einer Datei aufgelistet sind.
* `--pages`, `--lines` oder `--percent`: Konvertiert nur einen Teil, zum Beispiel `--pages 5-10,55`.
* `--ocr-image-pages`: Liest eingescannte Seiten mit Texterkennung.
* `--layout`: Wie PDF-Seiten gelesen werden: `automatic`, `columns`, `lines` oder `drawn-lines`.
* `--metadata`: Zeigt Titel, Autor und so weiter an.
* `--password`: Das Passwort des Dokuments.
* `--no-prompt`: Nie anhalten, um nach einem Passwort zu fragen. Das ist für Skripte gedacht.
* `--list-formats`: Listet jedes Format auf, das `pb` lesen kann.

Auch Weblinks können angegeben werden. Ein Link mit `?` oder `&` darin wird in Anführungszeichen gesetzt.

## Wenn etwas schiefgeht

### Ein Problem melden

Im Menü „Hilfe“ den Eintrag „Problem melden“ wählen und beschreiben, was passiert ist, als das Problem auftrat. Dabei wird das Protokoll von Paperback gesendet, sofern „Protokoll beifügen“ nicht deaktiviert wird; die „Vorschau“ zeigt alles an, was gesendet wird. Wer eine Antwort möchte, gibt zusätzlich die E-Mail-Adresse an. Wenn Paperback abstürzt, wird beim nächsten Start angeboten, dies nachzuholen.

Schreiben kann man auch über die [Support-Seite](https://paperback.dev/support). Wenn ein bestimmtes Buch das Problem verursacht, bitte nach Möglichkeit mitsenden.

### JAWS und Braillezeilen

Bei der Verwendung von JAWS mit einer Braillezeile kann es vorkommen, dass lange Absätze abgeschnitten werden, sobald du vorwärts schwenkst. Auch der Befehl, der den aktuellen Absatz vorliest, ist davon betroffen. Die Ursache ist ein Fehler in der Behandlung des Textsteuerelements RICHEDIT50W durch JAWS und nicht in Paperback selbst. Bis dafür eine Lösung auftauchte, dauerte es angesichts von Visperos Begeisterung, auf Probleme mit Open-Source-Software zu reagieren, ziemlich lange.

Die Umgehungslösung stammt aus der JAWS-Diskussionsgruppe, nach monatelangem Warten. Bearbeite `paperback.jcf` und stelle „Braille Presentation and Panning“ auf „Always use DOM if available“. Aktiviere außerdem „Pan Text by Paragraph“, sonst bleibt die Braillezeile im selben Absatz hängen.

### JAWS spricht die Meldungen von Paperback nicht

Gibt JAWS nichts aus, wenn du in einem Dokument ohne Überschriften `H` drückst, rufst du bei geöffnetem Paperback mit `Insert+6` das Einstellungscenter auf. Suche nach „notification“ und aktiviere „Enable accessible notification events“. Diese Einstellung gilt nur für Paperback.

### Eine Datei lässt sich nicht öffnen

* Wenn Paperback den Dateityp nicht erkennt, fragt es, wie die Datei geöffnet werden soll.
* Wenn ein Dokument ein Passwort hat, fragt Paperback danach.
* Paperback kann Bücher mit DRM nicht öffnen. Dazu gehören die meisten Kindle-Bücher.

### Updates

Paperback prüft beim Start auf Updates. Wird ein Update abgelehnt, vergehen 12 Stunden, bis erneut nachgefragt wird. Das lässt sich auf der Registerkarte „Allgemein“ in den Einstellungen ändern oder ausschalten. Hilfe > Auf Updates prüfen sucht immer nach Updates.

## Unterstützte Sprachen

Paperback gibt es auf Englisch und in den unten aufgeführten Sprachen. Wer die eigene Sprache ergänzen oder eine bestehende verbessern möchte, findet alles Nötige im [Übersetzungsleitfaden](https://paperback.dev/translations).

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
