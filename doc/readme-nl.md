<!-- machine-translated from doc/readme.md (source-hash: d86cceecefa7505d; sections: dac496c9,e2725f20,105e592c,0866bac8,7e568c6e,022141e0,b7f93f8c,899c0816,b17aa0a9,0136544f,2671102b,7e5b8f6f,6c77e381,cc45f088,9e2ee66c,19306b0d,173d3ab6,2d4a0ff2,8de6fa85,e9860ee8,32398ebd); please review and edit as needed -->

# Paperback - versie 1.3

## Introductie

Paperback opent ebooks, documenten en audioboeken, in meer dan dertig formaten. Elk formaat krijgt een eigen tabblad, en je navigeert, zoekt en plaatst bladwijzers in al je documenten met dezelfde commando's. Paperback kan ook hardop aan je voorlezen, en papier scannen en omzetten naar tekst. Het werkt volledig met schermlezers, en als je met je ogen leest, kun je het lettertype, de kleuren en de regelafstand aanpassen.

Ik heb het gemaakt omdat ik voor alles wat ik las een andere app nodig had. Op de universiteit stuurden mijn docenten PowerPoint- en Word-bestanden, mijn pdf's openden in een webbrowser en mijn eigen boeken waren meestal EPUB's, waarvoor ik weer een andere app nodig had. Ik ben blind, dus dat betekende ook elke keer een andere set commando's leren. Op een zomer ging ik een paar dagen zitten om te hacken aan iets beters, en dat groeide uit tot de lezer die ik wilde hebben. Als een boek er niet goed in opent, [stuur het naar mij](https://paperback.dev/support), dan los ik het op.

## Aan de slag

### Paperback installeren

Download Paperback via [paperback.dev/downloads](https://paperback.dev/downloads). Het is gratis op Windows 10 en later, macOS 15 en later en de meeste Linux-systemen.

* Voer op Windows het installatieprogramma uit. Je krijgt de vraag of Paperback je standaardapp moet worden voor EPUB-boeken en PDF's. Als Windows waarschuwt dat de app niet wordt herkend, kies je "Meer info" en daarna "Toch uitvoeren".
* Open op macOS de `.dmg` en sleep Paperback naar je map Programma's.
* Download op Linux de AppImage, maak het bestand uitvoerbaar en voer het uit. De eerste keer krijg je dezelfde vragen als in het installatieprogramma voor Windows.

Er is ook een draagbare versie, die je op een USB-stick kunt bewaren. Pak op Windows het `.zip`-bestand uit, of op Linux het `.tar.gz`-bestand, en start Paperback vanuit die map. Je instellingen, leesposities en bladwijzers worden daar allemaal samen met het programma bewaard. Zet de map niet in Program Files, want daar kan Paperback niets opslaan.

### Je eerste boek openen

Druk op `Ctrl+O`, kies een bestand en begin met lezen met de pijltjestoetsen of met het voorleescommando van je schermlezer. Gebruik op een Mac `Cmd` overal waar in deze gids `Ctrl` staat, tenzij anders vermeld.

Paperback onthoudt altijd waar je bent gebleven en heropent bij de volgende start alles wat je open had. Wil je liever met een lege start beginnen, schakel dan "Restore previously opened documents on startup" uit op het tabblad Algemeen van Instellingen.

Je kunt zoveel documenten openen als je wilt, elk op een eigen tabblad. Met `Ctrl+Tab` schakel je tussen de tabbladen en `Ctrl+R` toont een lijst van alle documenten die je ooit hebt geopend.

### Tien toetsen om als eerste te leren

Veel sneltoetsen van Paperback zijn losse letters, net zoals die van je schermlezer op webpagina's. Met deze tien toetsen kom je door de meeste boeken heen. De rest staat onder [Toetsenbordsneltoetsen](#keyboard-shortcuts):

* `Ctrl+T` opent de inhoudsopgave.
* `H` gaat naar de volgende kop.
* `]` gaat naar de volgende sectie, in de meeste ebooks het volgende hoofdstuk.
* `K` gaat naar de volgende link, en `Enter` volgt die link.
* `Alt+Left` (`Cmd+[` op macOS) gaat terug naar waar je was voordat je een link volgde of ergens naartoe sprong.
* `Ctrl+F` zoekt tekst, en `F3` (`Cmd+G` op macOS) zoekt die opnieuw.
* `=` vertelt je hoe ver je in het boek bent.
* `Ctrl+Shift+B` plaatst een bladwijzer.
* `Ctrl+Space` (`Control+Space` op macOS) leest het boek voor, of speelt het af als het een audioboek is.
* `Ctrl+F4` (`Cmd+W` op macOS) sluit het boek.

Voeg `Shift` toe aan een letter om de andere kant op te gaan. Voor secties is dat `[`.

Als je iets hoort als "Geen koppen.", heeft het boek er geen. Veel boeken hebben ze niet.

Je kunt elke sneltoets in Paperback wijzigen met Toetsenbordsneltoetsen aanpassen, op het tabblad Algemeen van Instellingen.

## Je weg vinden

### Navigeren per letter

Deze letters gaan naar het volgende element van hun soort, en met `Shift` naar het vorige:

* `H` voor koppen, of `1` tot en met `6` voor koppen van dat niveau.
* `K` voor links.
* `P` voor pagina's.
* `L` voor lijsten, en `I` voor items in een lijst.
* `T` voor tabellen.
* `G` voor afbeeldingen, en `F` voor figuren.
* `M` voor formules.
* `S` voor scheidingen.

`]` en `[` gaan naar de volgende en de vorige sectie. In een lijst of tabel brengt `,` je voorbij het einde ervan, en `Shift+,` naar het begin.

Paperback stopt bij de laatste van elk. Wil je dat het weer bovenaan het document begint, schakel dan "Navigatie laten rondlopen" in op het tabblad Lezen van Instellingen.

### Links, tabellen en formules

`Enter` volgt een link en opent een tabel of formule in een eigen venster, waar de tabel- en wiskundecommando's van je schermlezer werken. Weblinks openen in je browser.

`Alt+Left` (`Cmd+[` op macOS) brengt je terug na het volgen van een link, en met `Alt+Right` (`Cmd+]` op macOS) ga je weer vooruit.

### De inhoudsopgave en de elementenlijst

Met `Ctrl+T` open je de inhoudsopgave, op het hoofdstuk waar je in zit. HTML- en Markdown-documenten hebben er geen, dus Paperback maakt er een op basis van hun koppen.

`F7` toont alle koppen, links, pagina's, tabellen of lijsten in het document. Kies met Beeld welke. Zo vind je het snelst een link als je je alleen nog herinnert wat erin stond.

### Naar een pagina, regel of percentage gaan

* Met `Ctrl+P` ga je naar een pagina.
* Met `Ctrl+G` (`Cmd+L` op macOS) ga je naar een regel.
* Met `Ctrl+Shift+G` (`Cmd+Shift+L` op macOS) ga je naar een percentage.

Paginanummers komen uit het document, dus veel ebooks hebben er geen.

### Zoeken

Met `Ctrl+F` open je Zoeken. Met `F3` en `Shift+F3` (`Cmd+G` en `Cmd+Shift+G` op macOS) ga je naar de volgende en vorige overeenkomst zonder Zoeken opnieuw te openen. Druk in het zoekvak op de pijl-omlaag voor je eerdere zoekopdrachten.

Alles zoeken toont elke regel met een overeenkomst. Kies er een en druk op `Enter` om ernaartoe te gaan.

Je kunt hoofdlettergevoelig zoeken, zoeken op hele woorden of een reguliere expressie gebruiken. Paperback selecteert wat hij vindt. Wil je liever dat de cursor alleen naar die plek gaat, schakel dan "Gevonden tekst markeren" uit op het tabblad Lezen van Instellingen.

### Selecteren en kopiëren

Alle gebruikelijke selectietoetsen werken, en met `F6` selecteer je bij elke druk meer: het woord, dan de zin, regel, alinea, pagina en ten slotte het hele document. Met `Shift+F6` ga je een stap terug, en met `Ctrl+F6` lees je voor wat is geselecteerd.

Voor een lange passage druk je op `Alt+F9` (`Cmd+F9` op macOS) waar de passage begint, ga je naar waar ze eindigt, en druk je op `Alt+F10` (`Cmd+F10` op macOS) om alles ertussen te kopiëren.

## Bladwijzers en notities

### Bladwijzer plaatsen

Druk op `Ctrl+Shift+B` om een bladwijzer te plaatsen waar je bent. Als je eerst tekst selecteert, geldt de bladwijzer alleen voor die tekst. In een audioboek zonder tekst slaat hij het exacte tijdstip op.

Om een bladwijzer te verwijderen druk je op `B` of `Shift+B` tot je erop terechtkomt en druk je nogmaals op `Ctrl+Shift+B`. Als de bladwijzer op geselecteerde tekst stond, verwijder je hem uit de lijst met bladwijzers.

### Een notitie toevoegen

`Ctrl+Shift+N` plaatst een bladwijzer met een notitie. Als er op je huidige positie al een bladwijzer staat, voegt het daar een notitie aan toe, of kun je de bestaande notitie bewerken. `Ctrl+Shift+W` (`Control+Shift+W` op macOS) opent de notitie in een eigen venster, wat handig is voor lange notities.

### Ze terugvinden

Met `B` en `Shift+B` ga je door je bladwijzers, en met `N` en `Shift+N` door de bladwijzers met notities. Paperback leest eerst de notitie voor en daarna de regel waarop die staat.

`Ctrl+B` toont een lijst van alle bladwijzers, te beginnen bij de bladwijzer die het dichtst bij je staat. Druk op `Enter` om naar een bladwijzer te springen, of op `Delete` om die te verwijderen. Vanuit deze lijst kun je ook notities bewerken. `Ctrl+Alt+B` opent dezelfde lijst met alleen gewone bladwijzers, en `Ctrl+Alt+M` met alleen notities.

Er klinkt een geluid wanneer je naar een bladwijzer gaat, en een ander geluid bij een notitie. In Windows kan er ook een geluid klinken wanneer er ergens in het woord, de regel of de alinea waar je naartoe gaat een bladwijzer staat. Wijzig dit, of schakel de geluiden uit, met "Bladwijzer- en notitiegeluiden" op het tabblad Audio van Instellingen.

### Tijdelijke bladwijzers

Soms wil je even iets nakijken zonder je plek kwijt te raken, en dan voelt een echte bladwijzer als overkill. Druk op `/` om een tijdelijke bladwijzer te plaatsen, ga zo ver weg als je wilt en druk dan op `\` om meteen terug te keren. Je hebt er één per document, en hij is er nog steeds nadat je Paperback opnieuw hebt gestart.

### Exporteren en importeren

Met `Ctrl+Shift+E` sla je je bladwijzers, notities en leespositie op in een `.paperback`-bestand, en met `Ctrl+Shift+I` importeer je zo'n bestand. De apps voor telefoons gebruiken dezelfde bestanden. Staat er naast een boek een bestand met dezelfde naam, dan biedt Paperback aan dit te importeren wanneer je het boek opent. Importeren vervangt de bladwijzers die je al in dat boek hebt.

Met `Ctrl+Alt+E` sla je je bladwijzers en notities op als tekstbestand of HTML-bestand, zodat je ze zelf kunt lezen of naar iemand kunt sturen.

## Luisteren

Paperback kan elk document aan je voorlezen en speelt ook audioboeken af. Met `Ctrl+Space` (`Control+Space` op macOS) start en stop je beide.

### Hardop voorlezen

Druk op `Ctrl+Space`, en Paperback begint met voorlezen vanaf de cursor. Dit werkt op Windows en macOS, maar nog niet op Linux.

De cursor loopt mee, en als je hem verplaatst, gaat het voorlezen vanaf daar verder. Je kunt midden in een zin op `H` drukken of Zoeken gebruiken en gewoon blijven luisteren.

* `'` springt naar de volgende alinea, en met `;` ga je één alinea terug.
* Met `Ctrl+Shift+.` lees je sneller voor, en met `Ctrl+Shift+,` langzamer.
* Met `Ctrl+'` maak je het audiovolume hoger, en met `Ctrl+;` lager.

Op Windows werken ook de knoppen voor afspelen, pauzeren en overslaan op een headset of toetsenbord. Het voorlezen stopt wanneer je naar een ander document overschakelt.

### Een stem kiezen

Stemmen vind je in de groep Voorlezen op het tabblad Audio van Instellingen, samen met snelheid en toonhoogte. Met Voorbeeld afspelen hoor je wat je hebt gekozen. Je kunt ook na elke alinea een pauze van maximaal één seconde toevoegen.

Op Windows is er ook een lijst met engines:

* OneCore is de standaard en bevat de stemmen die bij Windows horen.
* SAPI 5 bevat de meeste stemmen die je zelf hebt gekocht of geïnstalleerd, ook oude 32-bits stemmen. Als je dezelfde stem zowel in 32-bits als in 64-bits hebt, kun je de 32-bits stem verbergen.
* SAPI 4 bevat zeer oude synthesizers, zoals Microsoft Sam. Deze staat alleen in de lijst als je hem hebt geïnstalleerd.

Als je een boek een eigen stem wilt geven, open je Instellingen terwijl je in dat boek bent, kies je de stem en vink je "Use this voice, rate and pitch for this book only" aan.

### Het uitspraakwoordenboek

Als een stem steeds een woord verkeerd uitspreekt, kun je dat oplossen met Uitspraakwoordenboek, op het tabblad Audio van Instellingen. Kies Toevoegen, typ het woord bij Patroon en typ bij Vervanging hoe het moet klinken. Hoofdletters moeten overeenkomen. Als je de vervanging leeg laat, wordt het woord overgeslagen.

Een regel kan gelden voor alle stemmen of voor slechts enkele. Als "Alleen hele woorden" is aangevinkt, raakt een regel voor "Ann" het woord "Annual" niet.

Reguliere expressies werken ook. Stel "Geldt voor" in op "Hele alinea's" en vink daarna "Reguliere expressie" aan. In de vervanging is `\1` wat de eerste groep heeft gevonden.

### Audioboeken

Paperback speelt M4B-, MP3-, FLAC-, Ogg-, Opus-, WAV- en AIFF-bestanden af, DAISY-boeken en ZIP-bestanden met MP3- of M4B-bestanden. Paperback onthoudt het exacte tijdstip waarop je bent gestopt.

* Met `'` en `;` spoel je 10 seconden vooruit en terug. Met `Shift+'` en `Shift+;` wijzig je die stap in alles van 5 seconden tot een uur.
* Met `Ctrl+Shift+.` en `Ctrl+Shift+,` wijzig je de snelheid, van 0,5x tot 4x. Die geldt voor al je audioboeken.
* Met `Ctrl+'` en `Ctrl+;` wijzig je het volume, van 10% tot 200%. Elk boek heeft een eigen volume.
* Met `Ctrl+J` ga je naar een tijdstip, zoals `1:23:45`. Je kunt ook `+5:00` typen om vijf minuten vooruit te springen, of `-5:00` om terug te gaan. Dit werkt niet in sommige DAISY-boeken, omdat die niet aangeven hoe lang hun opnames zijn.
* Met `=` hoor je hoe ver je in het boek bent, en met `Shift+=` hoe ver je in het hoofdstuk bent.

Sommige DAISY-boeken hebben de volledige tekst naast de opname. Daarin volgt de cursor de voorlezing, en als je naar een kop springt, gaat de opname mee. Je kunt het volgende uitschakelen met "Cursor synchroniseren met afspelen van audio" op het tabblad Audio van Instellingen.

Als het spoelen stopt aan het einde van een hoofdstuk, schakel dan op hetzelfde tabblad "Spoelen voorbij het einde van een hoofdstuk gaat door in het volgende" in.

### De slaaptimer

Met `Ctrl+Shift+S` stel je een slaaptimer in. Als de tijd om is, slaat Paperback je positie op en sluit het af. Druk nogmaals op `Ctrl+Shift+S` om de timer te annuleren. De statusbalk toont hoeveel tijd er nog over is.

## Scannen en OCR

OCR zet een afbeelding van tekst om in tekst die je kunt lezen. Paperback gebruikt de OCR die in Windows en macOS is ingebouwd en die de talen leest die je in je systeeminstellingen hebt toegevoegd. Installeer op Linux Tesseract en de bijbehorende taalpakketten via je pakketbeheerder.

### Gescande PDF's

Sommige PDF's zijn alleen afbeeldingen van hun pagina's. Paperback toont op elke pagina "[Image only. Press enter to OCR.]", en als je daar op `Enter` drukt, wordt die pagina gelezen.

Om ze allemaal te lezen druk je op `Ctrl+Shift+O` voor Bulk-OCR en kies je OCR. Je kunt ook een bereik van pagina's opgeven. Pagina's die al tekst hebben worden overgeslagen, tenzij je "Include text pages too" aanvinkt. Om te stoppen druk je nogmaals op `Ctrl+Shift+O`.

Sommige PDF's hebben tekst die onzin is, meestal door slechte OCR van iemand anders. Met `Ctrl+Shift+R` lees je de pagina waarop je staat opnieuw en vervang je wat er stond. Het werkt ook in comicboeken.

Paperback slaat de tekst op die hij herkent, en die is er nog steeds wanneer je het document de volgende keer opent.

### Tekst in afbeeldingen

Druk op `Enter` op een afbeelding om de tekst erin te lezen. Als de afbeelding ook een link is, volgt `Enter` de link en bevat het contextmenu (`Shift+F10`) de opdracht om de tekst te lezen. Via hetzelfde menu sla je de afbeelding op in een bestand.

### Papier scannen

Bestand > Document scannen scant papier met je scanner en opent het als document. Paperback spreekt elke stap uit, en het eigen venster van de scanner wordt nooit geopend.

Elke scanner die werkt in de eigen scanapp van je systeem, zou hier ook moeten werken, ook netwerkscanners. Installeer op Linux `sane-utils`, en `sane-airscan` voor netwerkscanners.

De eerste keer zoekt Paperback naar scanners en toont hij ze in een lijst. Daarna gebruikt hij de scanner die je als laatste hebt gebruikt. Met Andere scanners zoeken zoekt hij opnieuw. Je kunt kiezen:

* Bron: de flatbed, of een of beide zijden van elk vel in de documentinvoer.
* Kleur: grijswaarden of kleur. OCR leest beide even goed, en bestanden in grijswaarden zijn een derde zo groot.
* Resolutie: 300 DPI is het beste voor OCR.
* Lege pagina's overslaan: dit is voor de documentinvoer, en staat standaard uit. Een pagina met alleen een vage handtekening erop kan leeg lijken.

Paperback onthoudt deze instellingen per scanner.

### De flatbed gebruiken

Leg een pagina verkeerd om op de glasplaat en kies Scannen. Paperback leest de pagina, opent hem als document en meldt wat er is gevonden, zoals "Pagina 1: 245 woorden." De focus staat dan op Volgende pagina scannen, onder de tekst. Leg de volgende pagina neer en druk op `Enter`, of druk op `Shift+Tab` om te lezen wat je tot nu toe hebt.

Als een pagina leeg lijkt, ligt hij waarschijnlijk met de verkeerde kant boven. Draai de pagina om en kies Opnieuw scannen, of kies Overslaan om de pagina weg te laten. Als een pagina heel weinig tekst heeft, of als de tekst over de rand loopt, ligt de pagina waarschijnlijk niet recht. Ook dan biedt Paperback Opnieuw scannen aan.

### Documentinvoer gebruiken

Leg je pagina's in de invoer en kies Scannen. Het document wordt geopend zodra de eerste pagina is gelezen, en je kunt al beginnen met lezen terwijl de rest wordt gescand. Nieuwe pagina's worden aan het eind toegevoegd en verplaatsen je niet. Als de invoer leeg is, meldt Paperback hoeveel pagina's hij heeft gescand en bij welke er problemen waren. Om er meer toe te voegen, leg je ze in de invoer, druk je op `Tab` om onder de tekst bij Meer scannen te komen en druk je op `Enter`. Stoppen staat op dezelfde plek terwijl pagina's worden gescand.

Pagina's die ondersteboven of een kwartslag gedraaid lagen, worden goed gedraaid, zowel vanaf de glasplaat als vanuit de documentinvoer.

Als "Lege pagina's overslaan" aan staat, wordt een pagina met inkt erop altijd bewaard, ook als OCR hem niet kan lezen. Foto's en handschrift blijven dus staan. Zonder deze optie worden lege pagina's bewaard en meldt Paperback welke dat waren.

Je kunt een scan pas opslaan of sluiten als de laatste pagina is gelezen.

### Later pagina's toevoegen

Elk document dat je met Paperback hebt gescand, heeft onder de tekst een knop Meer scannen, ook als je het hebt opgeslagen en opnieuw hebt geopend. Zo kun je een hele stapel post in één document bewaren. Pagina's die aan een opgeslagen scan worden toegevoegd, worden opgeslagen terwijl ze worden gescand.

Bestand > Meer pagina's scannen doet hetzelfde vanaf elke plek in het document. Het heeft geen sneltoets totdat je er een aan geeft met Toetsenbordsneltoetsen aanpassen, op het tabblad Algemeen van Instellingen.

### Een scan opslaan

Bestand > Scan opslaan als, of Opslaan onder de tekst, slaat een comicarchief (`.cbz`) van de pagina's op, met de tekst erin. Paperback opent het op elke computer zonder opnieuw OCR uit te voeren, en andere comicprogramma's tonen de pagina's.

Je kunt ook een PDF opslaan, of een JPEG van elke pagina, om af te drukken of naar iemand te sturen. Die bevatten alleen de afbeeldingen en niet de tekst, dus Paperback beschouwt de scan nog steeds als niet opgeslagen. Voor alleen de tekst gebruik je Bestand > Exporteren.

Paperback vraagt het eerst voordat een scan wordt gesloten die je niet hebt opgeslagen. Als je afsluit terwijl er een geopend is, of als Paperback crasht, is de scan er de volgende keer dat je Paperback start nog steeds.

## Brailleboeken

Paperback opent BRF-, PEF-, eBraille- en BES-bestanden en brailleboeken van BARD en vertaalt ze terug naar zwartschrift. Ze werken met spraak, Zoeken en alles wat verder mogelijk is, net als elk ander boek.

Engelse BRF-bestanden geven niet aan of ze in EBAE of UEB zijn, dus Paperback leidt dat af uit de tekst. Als een boek verkeerd wordt herkend, kies je de juiste code via Beeld > Braillecode. Voor andere talen kies je de code onder "Braillecode van BRF- en PEF-boeken" op het tabblad Documenten van Instellingen. eBraille- en BARD-boeken geven zelf aan in welke code ze staan.

Japanse boeken komen terug als kana, omdat braille de kanji niet vastlegt.

Als je op een brailleleesregel leest, schakel dan "Brailleboeken in braille laten, om te lezen op een brailleleesregel" in op het tabblad Documenten. Je krijgt dan de braille zoals die is geschreven.

## Hoe boeken eruitzien wijzigen

Deze staan allemaal op het tabblad Uiterlijk van Instellingen:

* Lettertype, met grootte en kleur. Lettertype kiezen opent het lettertypevenster van je systeem.
* Achtergrondkleur. Papierkleur gebruiken geeft je een warm gebroken wit, of een warm bijna zwart als je tekst licht is.
* Automatische terugloop, die je ook in- en uitschakelt met `Ctrl+Alt+W`.
* Regellengte beperken houdt regels op ongeveer het aantal tekens dat je kiest, van 20 tot 200. Hiervoor moet automatische terugloop aanstaan. Je schermlezer leest ook de kortere regels voor.
* Regel-, alinea- en letterafstand.
* Tekstuitlijning.

`F11` (`Control+Cmd+F` op macOS) is volledig scherm.

## Wijzigen hoe documenten worden gelezen

### PDF's die in de verkeerde volgorde worden gelezen

Een PDF kan zijn tekst in elke volgorde opslaan, en sommige zetten de tweede kolom midden in de eerste. Open Beeld > Pagina-indeling en probeer deze opties:

* Automatisch volgt de volgorde van de PDF en voegt regels samen tot alinea's. Dit is de standaardinstelling.
* Per kolom negeert die volgorde en bepaalt de kolommen aan de hand van waar de tekst op de pagina staat.
* Per kolom, elke regel apart doet hetzelfde, maar zonder regels samen te voegen. Dit is handig voor poëzie en code.
* Elke regel apart, in de volgorde van het document volgt de volgorde van de PDF zonder regels samen te voegen.

Paperback onthoudt je keuze voor dat document. Wil je dit voor alle documenten wijzigen, gebruik dan het tabblad Documenten van Instellingen. XPS-bestanden werken op dezelfde manier.

Paperback verwijdert ook kop- en voetteksten die op elke pagina terugkomen. Als daardoor iets verdwijnt wat je wilde houden, schakel je "Herhaalde kop- en voetteksten van pagina's verwijderen" uit op het tabblad Documenten.

### Tekstbestanden vol verkeerde letters

Een oud tekstbestand geeft misschien niet aan welke tekencodering het gebruikt, en Paperback raadt soms verkeerd. Kies de juiste via Beeld > Heropenen met codering, en Paperback onthoudt die voor dat bestand. Dit werkt voor platte tekst, HTML, Markdown en reStructuredText.

### Lege regels in tekstbestanden

Als een TXT- of RTF-bestand meerdere lege regels achter elkaar bevat, toont Paperback er één. Wil je er helemaal geen, schakel dan "Lege regels verwijderen uit TXT- en RTF-documenten" in op het tabblad Documenten. Laat dit uitgeschakeld voor boeken waarvan de regels op een vaste breedte zijn afgebroken, zoals die van Project Gutenberg, waar een lege regel het einde van een alinea markeert.

### Wiskunde

Met "Wiskunde tonen als" op het tabblad Documenten van Instellingen kies je hoe formules in de tekst worden geschreven: AsciiMath (`x^2 + 1/2`), gewone woorden, Nemeth-braille of Unified English Braille. Voorlezen zegt ze altijd in woorden. Met `Enter` op een formule open je die voor de eigen wiskundecommando's van je schermlezer.

Paperback leest tekst tussen dollartekens in Markdown als wiskunde. Als je bestanden dollartekens voor prijzen gebruiken, schakel je dat uit op hetzelfde tabblad.

### Links, afbeeldingen en tabellen

Deze staan ook op het tabblad Documenten:

* "Links in de tekst markeren" zorgt ervoor dat je schermlezer "link" zegt. Deze optie staat standaard aan, op Windows en macOS.
* "Afbeeldingen en figuren verbergen" haalt afbeeldingen en de beschrijvingen ervan uit de tekst. Gescande pagina's en comics behouden hun afbeeldingen en beschrijvingen.
* "Tabellen in de tekst weergeven" zet de tekst van een tabel in het document. Schakel deze optie uit om in plaats daarvan een link naar elke tabel te krijgen.

### Boeken met meer dan één versie

Sommige EPUB-boeken bevatten meer dan één versie van dezelfde tekst, zoals het origineel en een vertaling. Met `F8` ga je naar de volgende versie en met `Shift+F8` naar de vorige. Je blijft op de passage die je aan het lezen was, en Paperback meldt welke versie het is.

`Ctrl+F8` (`Cmd+F8` op macOS) toont een lijst van de versies. Schakel daar een versie uit, dan slaat `F8` die in dit boek over.

Paperback opent een boek in de versie die voor jouw taal is gemarkeerd, of anders in de eerste. Zodra je een versie hebt gekozen, opent het het boek in die versie.

### Bestanden die veranderen en bestanden van het web

Als een bestand verandert terwijl je het open hebt, leest Paperback het opnieuw in en blijft je plek behouden. Je kunt dit uitschakelen op het tabblad Algemeen van Instellingen. Met `F5` doe je het zelf.

Met `Ctrl+L` (`Cmd+Option+O` op macOS) open je een document via een weblink. Met `F5` download je het opnieuw. Wanneer Paperback start, downloadt het de documenten die je open had opnieuw, als ze 2 MB of kleiner waren.

### Het originele document

`Ctrl+Shift+V` opent wat je leest in Webweergave, een klein browservenster. `Escape` sluit het. `Ctrl+U` opent de bron van het document in een nieuw tabblad.

## Exporteren

`Ctrl+E` exporteert het document als platte tekst. Via Bestand > Exporteren kun je ook kiezen voor HTML en Markdown, die koppen, links en lijsten behouden. Extra > Selectie exporteren exporteert alleen de tekst die je hebt geselecteerd, in elk van de drie formaten.

Om veel bestanden tegelijk te converteren gebruik je [pb](#pb-the-command-line-tool).

## Scribe for Documents

Scribe for Documents is de onlinedienst van Pneuma Solutions voor het toegankelijk maken van documenten. Hij leest gescande pagina's en beschrijft afbeeldingen. Je hebt een account nodig, en elke pagina die je converteert, gebruikt een van je Scribe-pagina's. Paperback werkt ermee op Windows en macOS.

### Aanmelden

Kies Aanmelden op het tabblad Scribe van Instellingen, meld je aan via je browser en ga terug naar Paperback. Het tabblad toont dan hoeveel pagina's je nog over hebt en bevat de instellingen van je account voor nieuwe conversies, zoals taal, stem en brailletabel. Die worden gedeeld met de Scribe-website.

### Een document converteren

Diensten > Scribe > Document converteren converteert het geopende document, of een ander document dat je kiest. Paperback meldt hoeveel pagina's het gebruikt voordat het begint. Als je er niet genoeg hebt, converteert Scribe een gratis voorbeeld van de eerste paar pagina's.

Je kunt al beginnen met lezen terwijl de rest nog wordt geconverteerd. Bij een PDF toont de statusbalk hoeveel al klaar is.

### Je Scribe-documenten

Onder Diensten > Scribe > Mijn documenten staat alles in je account. Je kunt een document openen, naar de prullenbak verplaatsen of opslaan als EPUB, Word, PDF, HTML, braille, DAISY, MP3 of MOBI. Het maken van het bestand kan even duren. Als je annuleert, blijft Scribe eraan werken, en als je opnieuw Opslaan als kiest, wordt het alsnog opgepakt.

Een conversie blijft in je Scribe-account staan en Paperback bewaart er geen kopie van. Sla de conversie op als bestand als je je plek en bladwijzers erin wilt behouden. Scribe verwijdert documenten in de prullenbak na 7 dagen definitief.

## iPhone, iPad en Android

Paperback staat in de App Store voor iPhone en iPad (iOS 17 en later) en in Google Play voor Android (7 en later). Het opent dezelfde formaten als op een computer.

### Een boek openen

Tik op Boek openen, of open een bestand vanuit een andere app en kies Paperback. Heb je geen boek bij de hand, dan opent Voorbeeldboek proberen een geïllustreerde *Alice's Adventures in Wonderland*.

Houd Boek openen lang ingedrukt, of gebruik de schermlezeracties ervan, om `.paperback`-bestanden te importeren en te exporteren. Recente documenten vind je daar op iOS ook, en Android heeft een opdracht om een weblink te openen.

Android heeft ook een eigen bestandsbrowser, die je kunt inschakelen in Instellingen. Die heeft de toestemming Toegang tot alle bestanden nodig en opent grote bestanden zonder ze eerst te kopiëren.

### Luisteren en lezen

De schakelaar onder de tabbladen heeft twee opties. In Lezen lees je de tekst met je schermlezer of visueel. In Luisteren leest Paperback aan je voor, en gaat dat door op de achtergrond en met vergrendeld scherm. Audioboeken spelen hun eigen opname af in Luisteren.

Luisteren toont het hoofdstuk waarin je zit en een schuifregelaar Voortgang in boek, waarmee je per procent door het boek beweegt. Op Android voegt Voortgang in hoofdstuk tonen toe hoe ver je in het hoofdstuk bent.

### De leesbalk

De balk onderaan het scherm bevat:

* Waarmee je navigeert, zoals alinea, kop of pagina. Veeg erop omhoog of omlaag om dit te wijzigen.
* Vorige, afspelen en volgende.
* De spraaksnelheid. Veeg omhoog of omlaag om die te wijzigen.

Je kunt ook omhoog of omlaag vegen op de knop Afspelen om te navigeren. Als je dat steeds doet, schakel dan "Hide previous and next buttons" in bij Instellingen. "Omhoog vegen gaat vooruit" wijzigt welke kant de veegbewegingen op gaan.

### Bladwijzers en notities

De bladwijzerknop bovenaan plaatst een bladwijzer bij je alinea of verwijdert de bladwijzer die er al is. In een luisterboek zonder tekst bewaart hij het exacte tijdstip. Houd de knop ingedrukt, of gebruik de acties van je schermlezer, om een notitie te schrijven of de lijst met bladwijzers te openen.

In Lezen heeft elke alinea acties van de schermlezer voor de bladwijzer en de notitie. Op iOS heeft het rotor van VoiceOver ook Bladwijzers. In Luisteren wordt de notitie van een alinea eronder getoond, en tik je erop om de notitie te bewerken.

Veeg op een bladwijzer in de lijst op iOS, of houd hem lang ingedrukt op Android, om de notitie te bewerken of de bladwijzer te verwijderen. Acties van de schermlezer doen hetzelfde.

Zodra een boek bladwijzers heeft, kun je er op de leesbalk doorheen navigeren.

### Versies van een boek

Je kunt wisselen tussen de versies van een boek dat er meer dan één heeft. Je blijft bij de passage die je aan het lezen was.

* Om uit een lijst te kiezen, kies je Versies in Meer opties. Tik daar op Bewerken om een versie uit te schakelen. Met flicks en veegbewegingen sla je die versie dan over in dit boek, maar je kunt hem nog steeds uit de lijst kiezen.
* In Luisteren staat de versie net boven de schuifregelaar Voortgang in boek. Veeg erop omhoog of omlaag om de versie te wijzigen, of tik er twee keer op voor de lijst.
* In Lezen op iOS flick je met drie vingers naar links voor de volgende versie en naar rechts voor de vorige. VoiceOver zegt welke versie het is.

### Meer opties

Dit menu bevat al het andere:

* Inhoudsopgave opent bij het hoofdstuk dat je leest.
* Versies toont de versies van een boek dat er meer dan één heeft.
* Elementen toont de koppen of links van het document.
* Zoeken werkt zoals op een computer. Na een zoekopdracht in Luisteren kun je ook per overeenkomst door de leesbalk navigeren. Paperback stopt na het voorlezen van een overeenkomst, tenzij je "Stop reading after search matches" uitschakelt in Instellingen.
* Ga naar springt naar een regel, pagina of percentage.
* Recente documenten toont alles wat je hebt geopend. Als je een bestand hebt verplaatst, gebruik je Terugvinden om het weer te vinden.
* Documentinformatie toont de titel, de auteur, je voortgang en woordenaantallen.
* Exporteren slaat het document op als platte tekst, HTML of Markdown.
* Slaaptimer stopt het voorlezen na de tijd die je kiest. Open de timer opnieuw om te zien hoeveel tijd er nog over is, of om hem te annuleren.
* Spraak voor dit boek, op iOS, geeft dit boek een eigen stem, snelheid of toonhoogte.
* Heropenen met codering, op Android, herstelt tekstbestanden met verkeerde letters.

Om op iOS alle documenten te sluiten, houd je een tab lang ingedrukt. Op Android staat Alles sluiten in dit menu.

### Instellingen op telefoons

Stemmen, spraaksnelheid, toonhoogte, de pauze tussen alinea's en het uitspraakwoordenboek vind je onder tekst-naar-spraak. Op Android kun je daar ook een spraakengine kiezen.

Leesbaarheid bevat de tekstgrootte, de regelafstand, de uitlijning, een schreeflettertype, tekst met hoog contrast en Papierkleuren, een warme achtergrond die standaard aan staat. Op iOS kun je ook kiezen voor licht of donker.

Je kunt ook de pagina-indeling van PDF's wijzigen, hoe wiskunde wordt geschreven en of afbeeldingen worden verborgen. Deze werken zoals [op een computer](#changing-how-documents-are-read).

### Toetsenborden en headsets

Als je een toetsenbord aansluit, zijn de letters om je door het document te bewegen en de sneltoetsen voor bladwijzers, Zoeken, Ga naar, de inhoudsopgave en de slaaptimer hetzelfde als op een computer. Gebruik op iOS `Cmd` in plaats van `Ctrl`. Met `Space` start en pauzeer je het afspelen. Met `F8` en `Shift+F8` ga je naar de volgende en de vorige versie van een boek, en op Android toont `Ctrl+F8` de lijst met versies. Op iOS werken de letters alleen als de Quick Nav met één letter van VoiceOver uitstaat.

Druk op Android één keer op de knop van je headset om af te spelen of te pauzeren, twee keer om vooruit te gaan en drie keer om terug te gaan.

## Momenteel ondersteunde bestandstypen

Paperback ondersteunt de volgende formaten en extensies:

* Audiobestanden (`.flac`, `.ogg`, `.oga`, `.opus`, `.wav`, `.aif`, `.aiff`), opgesplitst in hoofdstukken als een FLAC-, Ogg- of Opus-bestand die heeft
* BARD-brailleboeken van de National Library Service, gelezen als één boek met al hun banden, terugvertaald met de braillecode die in hun pakket staat (de `.zip` die je van BARD downloadt, of de `.bopf` ervan na het uitpakken)
* Braille Ready Files en boeken in Portable Embosser Format, terugvertaald naar zwartschrift met de brailletabel die je kiest (`.brf`, en `.brl` van Duxbury en MicroBraille, `.pef`). Een Engels boek wordt gelezen in de code waarin het staat, EBAE of UEB, ook als jouw tabel de andere is, omdat het bestand niet aangeeft welke dat is. Met Beeld > Braillecode stel je de code voor één boek handmatig in.
* Japanse braillebestanden van BES en andere editors die dit formaat schrijven, terugvertaald naar kana met de Japanse braillevertaler van [MOMO](https://github.com/ji6czd/momo) (`.bes`, `.bet`). Kanji komen niet terug, omdat bij het omzetten van een tekst naar braille alleen de uitspraak bewaard blijft. Regels die de transcribent als kop heeft gemarkeerd, zijn ook in Paperback koppen en vormen de inhoudsopgave.
* Comicarchieven (`.cbz`, `.cbr`)
* CHM-helpbestanden (`.chm`)
* DAISY-boeken (`.opf`, `.zip`)
* eBraille-boeken, in zwartschrift gelezen als ze dat bevatten, en anders terugvertaald met de braillecode die ze noemen (`.ebrl`, of de `.opf` van een boek dat niet gecomprimeerd is)
* EPUB-boeken (`.epub`, of de `.opf` van een boek dat niet gecomprimeerd is)
* FB2-e-books (`.fb2`)
* GNU Info-handleidingen (`.info`, met of zonder gzip, en gesplitste handleidingen geopend vanaf een van hun onderdelen)
* HTML-documenten (`.htm`, `.html`, `.shtml`, `.xhtml`)
* Kurzweil 1000-boeken, met hun bladwijzers als inhoudsopgave, hun links en hun tekstnotities (`.kes`)
* Manual pages, zowel `man` als BSD `mdoc` (`.1` t/m `.9`, `.man`, `.roff` en de met gzip gecomprimeerde vormen daarvan)
* Markdown-documenten (`.md`, `.markdown`, `.mdx`, `.mdown`, `.mdwn`, `.mkd`, `.mkdn`, `.mkdown`, `.ronn`)
* Microsoft Word-documenten (`.docx`, `.docm`, `.doc`)
* M4B-audioboeken (`.m4b`)
* MOBI/Kindle-boeken (`.mobi`, `.azw`, `.azw3`)
* MP3-audioboeken (`.mp3`)
* OpenDocument-presentaties (`.odp`, `.fodp`)
* OpenDocument-tekstbestanden (`.odt`, `.fodt`)
* OS/2-helpbestanden en -boeken, met hun afbeeldingen (`.inf`, `.hlp`)
* PDF-documenten (`.pdf`)
* Qt-helpbestanden, de documentatie die Qt Assistant en Qt Creator lezen, zoals die van Qt en CMake zelf (`.qch`)
* QRead-boeken, de kopieën die QRead van elk geopend boek opsloeg (`.qrd`)
* PowerPoint-presentaties (`.pptx`, `.pptm`, `.ppt`)
* RAR-archieven van boeken, die net als een ZIP-bestand worden geopend, met een lijst om uit te kiezen als er meerdere in zitten (`.rar`)
* reStructuredText-documenten (`.rst`, `.rest`)
* RTF-documenten (`.rtf`)
* Windows Write-documenten (`.wri`)
* WinHelp-bestanden (`.hlp`)
* XPS- en OpenXPS-documenten (`.xps`, `.oxps`)
* Plattetekst- en logbestanden (`.txt`, `.log`)

## Sneltoetsen

Je kunt al deze sneltoetsen wijzigen met Toetsenbordsneltoetsen aanpassen, op het tabblad Algemeen van Instellingen. Gebruik op een Mac `Cmd` in plaats van `Ctrl`, behalve waar een andere toets wordt genoemd.

Leestekens zijn genoemd naar de toetsen op een Amerikaans toetsenbord. Druk op een andere indeling op de toets die op dezelfde plek zit. Op een Hongaars toetsenbord werkt bijvoorbeeld de toets met het opschrift `é` als `;`.

Eén sneltoets werkt vanuit elk programma op Windows en Linux: met `Ctrl+Alt+P` toon of verberg je Paperback. Je kunt deze wijzigen op het tabblad Systeembreed van Toetsenbordsneltoetsen aanpassen.

### Bestand

* `Ctrl+O`: Een document openen.
* `Ctrl+L` (`Cmd+Option+O` op macOS): Een document openen via een weblink.
* `Ctrl+F4` (`Cmd+W` op macOS): Het document sluiten.
* `Ctrl+Shift+F4` (`Cmd+Shift+W` op macOS): Alle documenten sluiten.
* `Ctrl+Shift+T`: Het laatst gesloten document heropenen.
* `Ctrl+R`: Alle documenten tonen die je hebt geopend.
* `Ctrl+Shift+C`: Het bestand tonen in de map.
* `Ctrl+E`: Exporteren naar platte tekst.
* `Ctrl+Shift+E`: Bladwijzers, notities en leespositie exporteren naar een `.paperback`-bestand.
* `Ctrl+Shift+I`: Een `.paperback`-bestand importeren.
* `Ctrl+Alt+E`: Bladwijzers en notities exporteren als tekst of HTML.
* `Ctrl+Q`: Afsluiten.

Document scannen, Scan opslaan als en exporteren naar HTML en Markdown hebben geen sneltoetsen totdat je er zelf een aan toewijst.

### Bewerken

* `Ctrl+F`: Zoeken.
* `F3` (`Cmd+G` op macOS): Volgende zoeken.
* `Shift+F3` (`Cmd+Shift+G` op macOS): Vorige zoeken.
* `F6`: Selectie uitbreiden: woord, zin, regel, alinea, pagina, daarna het hele document. macOS en Linux slaan de regel over.
* `Shift+F6`: Selectie verkleinen.
* `Ctrl+F6`: Selectie voorlezen.
* `Alt+F9` (`Cmd+F9` op macOS): Begin van selectie markeren.
* `Alt+F10` (`Cmd+F10` op macOS): Kopiëren van de markering tot de cursor.
* `Alt+Shift+F9` (`Cmd+Shift+F9` op macOS): Terugspringen naar de markering.

### Beeld

* `F5`: Document opnieuw laden.
* `F8` / `Shift+F8`: Volgende of vorige versie van een boek dat er meer dan één heeft.
* `Ctrl+F8` (`Cmd+F8` op macOS): Versies van het boek weergeven.
* `Ctrl+Alt+W`: Automatische terugloop in- of uitschakelen.
* `F11` (`Control+Cmd+F` op macOS): Volledig scherm.
* `Ctrl+Shift+V`: Openen in webweergave.
* `Ctrl+U`: Bron weergeven.

### Ga

Voeg `Shift` toe aan de letters en cijfers om naar het vorige item te gaan.

* `Ctrl+T`: Inhoudsopgave.
* `F7`: Elementenlijst.
* `Ctrl+G` (`Cmd+L` op macOS): Ga naar regel.
* `Ctrl+Shift+G` (`Cmd+Shift+L` op macOS): Ga naar percentage.
* `Ctrl+P`: Ga naar pagina.
* `=`: Melden hoe ver je in het document bent, en de pagina of tijd.
* `Alt+Left` (`Cmd+[` op macOS): Ga terug.
* `Alt+Right` (`Cmd+]` op macOS): Ga vooruit.
* `[` en `]`: Vorige en volgende sectie.
* `H`: Volgende kop.
* `1` tot `6`: Volgende kop op dat niveau.
* `P`: Volgende pagina.
* `K`: Volgende link.
* `L`: Volgende lijst.
* `I`: Volgend lijstitem.
* `T`: Volgende tabel.
* `G`: Volgende afbeelding.
* `F`: Volgende figuur.
* `M`: Volgende formule.
* `S`: Volgende scheiding.
* `,`: Voorbij het einde van een lijst of tabel gaan. `Shift+,` gaat naar het begin ervan.

### Bladwijzers

* `Ctrl+Shift+B`: Een bladwijzer plaatsen of verwijderen.
* `Ctrl+Shift+N`: Een notitie toevoegen of bewerken.
* `Ctrl+Shift+W` (`Control+Shift+W` op macOS): De notitie in een eigen venster lezen.
* `B` en `Shift+B`: Volgende en vorige bladwijzer.
* `N` en `Shift+N`: Volgende en vorige notitie.
* `Ctrl+B`: Bladwijzers en notities tonen.
* `Ctrl+Alt+B`: Alleen bladwijzers tonen.
* `Ctrl+Alt+M`: Alleen notities tonen.
* `/`: Je tijdelijke bladwijzer instellen.
* `\`: Ga naar je tijdelijke bladwijzer.

### Audio

* `Ctrl+Space` (`Control+Space` op macOS): afspelen of pauzeren.
* `'` en `;`: vooruit- en terugspoelen.
* `Shift+'` en `Shift+;`: per keer meer of minder spoelen.
* `Ctrl+Shift+.` en `Ctrl+Shift+,`: sneller en langzamer.
* `Ctrl+'` en `Ctrl+;`: audiovolume verhogen en verlagen.
* `Ctrl+J`: ga naar een tijdstip in een audioboek.
* `Shift+=`: melden hoe ver je in het hoofdstuk bent en hoeveel er nog over is.

### Extra en Help

* `Ctrl+W` (`Control+W` op macOS): Woordenaantal en leestijd, voor de selectie als die er is.
* `Ctrl+I`: Documentinformatie.
* `Ctrl+Shift+O`: Bulk-OCR.
* `Ctrl+Shift+R`: Huidige pagina herkennen met OCR.
* `Ctrl+Shift+S`: Slaaptimer instellen of annuleren.
* `Ctrl+,`: Instellingen.
* `F1`: Deze handleiding openen in je browser.
* `Shift+F1`: Deze handleiding openen in Paperback.
* `Ctrl+Shift+U`: Controleren op updates.
* `Ctrl+D`: Doneren.
* `Ctrl+F1`: Over Paperback.

### Tabbladen en het document

* `Ctrl+Tab` en `Ctrl+Shift+Tab`: volgend en vorig document.
* `Ctrl+1` tot `Ctrl+9`: ga naar een van de eerste negen documenten.
* `Delete`, op de rij met tabbladen: dat document sluiten.
* `Enter` of `Space`: een link volgen, of een tabel of formule openen.
* `Enter` op een gescande pagina of een afbeelding: de tekst ervan lezen met OCR.
* `Shift+F10`: het contextmenu openen.

## Instellingen

Druk op `Ctrl+,` voor Instellingen. Op macOS worden wijzigingen direct toegepast terwijl je ze aanbrengt. Overal elders worden ze toegepast wanneer je op OK drukt.

### Algemeen

* "Eerder geopende documenten heropenen bij opstarten" staat standaard aan.
* "Gewijzigde documenten automatisch opnieuw laden" staat standaard aan.
* "Aantal recente documenten om te tonen" is het aantal documenten in het menu Recente documenten. Alles tonen, in dat menu, bevat altijd alle documenten.
* "Gemaximaliseerd starten" opent het venster van Paperback op volledige grootte.
* "Minimaliseren naar systeemvak" is voor Windows.
* "Controleren op updates bij opstarten", en hoe lang Paperback wacht voordat hij opnieuw vraagt als je nee zegt.
* "Taal" is de taal waarin Paperback zelf is.
* Toetsenbordsneltoetsen aanpassen.

### Lezen

* "Compact menu Ga tonen" zet de opdrachten voor koppen, links enzovoort in submenu's. Schakel dit uit om ze allemaal in één lang menu te hebben.
* "Navigatie laten rondlopen" begint weer aan het andere uiteinde wanneer er geen koppen, links enzovoort meer zijn.
* "Naar begin van regel gaan" zet de cursor aan het begin van elke regel waar je met de pijltjestoetsen naartoe gaat. Dit is voor Windows.
* "Gevonden tekst markeren" selecteert wat Zoeken vindt.
* "Selectie uitbreiden vanaf oorspronkelijke cursorpositie" zorgt ervoor dat elke druk op `F6` begint bij waar de cursor stond, en niet bij wat al is geselecteerd.
* "Leessnelheid (woorden per minuut)" is voor de leestijd in Woordenaantal.

### Audio

Het hoofdstuk [Luisteren](#listening) behandelt de stemmen en het uitspraakwoordenboek.

* "Bladwijzer- en notitiegeluiden" bepaalt wanneer ze worden afgespeeld.
* "Caret synchroniseren met audioweergave" verplaatst de cursor mee met de audio.
* "Audiospoelstap" is hoe ver `'` en `;` springen in audioboeken.
* "Spoelen voorbij het einde van een hoofdstuk gaat door in het volgende".

### Uiterlijk en documenten

Zie [Het uiterlijk van boeken wijzigen](#changing-how-books-look), [Wijzigen hoe documenten worden gelezen](#changing-how-documents-are-read) en [Brailleboeken](#braille-books).

### Scribe

Zie [Scribe for Documents](#scribe-for-documents). Dit tabblad is beschikbaar op Windows en macOS.

### Geavanceerd

* "Updatekanaal" kan Stabiel of Ontwikkel zijn. Ontwikkel geeft je elke wijziging zodra ik die maak, inclusief bugs.
* "Logniveau" bepaalt hoeveel Paperback in het logboek schrijft. Laat het op Debug staan, want dat helpt me om een probleem op te lossen dat je meldt.

## pb, het terminalprogramma

`pb` converteert elk document dat Paperback kan openen naar platte tekst, HTML of Markdown. Het wordt met Paperback meegeleverd. Op Windows kan het installatieprogramma het aan je `PATH` toevoegen. Op Linux doet het installatiedialoogvenster dat.

Hiermee toon je een boek als tekst:

```
pb book.epub
```

Dit converteert elke PDF in een map naar Markdown en zet de resultaten in een map met de naam `out`:

```
pb *.pdf --format markdown --output-dir out
```

Dit zijn de opties die je waarschijnlijk het vaakst nodig hebt. De rest vind je met `pb --help`:

* `-f` of `--format`: `text`, `html` of `markdown`.
* `-o` of `--output`: Het bestand om naar te schrijven, voor één document.
* `--output-dir`: De map om naar te schrijven, voor meerdere documenten.
* `--force`: Bestanden vervangen die er al zijn.
* `--files-from`: De documenten converteren die in een bestand staan.
* `--pages`, `--lines` of `--percent`: Slechts een deel converteren, zoals `--pages 5-10,55`.
* `--ocr-image-pages`: Gescande pagina's lezen met OCR.
* `--layout`: Hoe PDF-pagina's worden gelezen: `automatic`, `columns`, `lines` of `drawn-lines`.
* `--metadata`: De titel, auteur en dergelijke tonen.
* `--password`: Het wachtwoord van het document.
* `--no-prompt`: Nooit stoppen om naar een wachtwoord te vragen. Dit is bedoeld voor scripts.
* `--list-formats`: Alle formaten tonen die `pb` kan lezen.

Je kunt ook weblinks opgeven. Zet aanhalingstekens rond een link met `?` of `&` erin.

## Als er iets misgaat

### Een probleem melden

Kies Probleem melden in het menu Help en vertel me wat je aan het doen was toen het gebeurde. Het verstuurt het logboek van Paperback, tenzij je "Logboek meesturen" uitvinkt, en Voorbeeld laat je alles zien wat er verstuurd wordt. Voeg je e-mailadres toe als je graag antwoord wilt. Als Paperback crasht, biedt het aan dit te doen de volgende keer dat je het start.

Je kunt me ook schrijven via de [ondersteuningspagina](https://paperback.dev/support). Als een bepaald boek het probleem is, stuur het dan mee als je kunt.

### JAWS en brailleleesregels

Als je JAWS gebruikt met een brailleleesregel, kan het gebeuren dat lange alinea's worden afgekapt wanneer je vooruit pant. Ook het commando dat de huidige alinea voorleest, wordt hierdoor beïnvloed. Dit is een bug in de manier waarop JAWS het tekstbesturingselement RICHEDIT50W verwerkt en geen fout in Paperback zelf. Het heeft bovendien flink lang geduurd voordat er een oplossing kwam, gezien Vispero's enthousiasme om op meldingen over opensourcesoftware te reageren.

De oplossing kwam na maanden wachten uit de JAWS-discussiegroep. Bewerk `paperback.jcf` en stel "Braille Presentation and Panning" in op "Always use DOM if available". Schakel ook "Pan Text by Paragraph" in, anders blijft je leesregel op dezelfde alinea staan.

### JAWS meldt de berichten van Paperback niet

Als JAWS niets zegt wanneer je op `H` drukt in een document zonder koppen, druk dan met Paperback geopend op `Insert+6` om Settings Center te openen. Zoek naar "notification" en schakel "Enable accessible notification events" in. Dit wijzigt de instelling alleen voor Paperback.

### Een bestand gaat niet open

* Als Paperback niet weet wat voor soort bestand het is, vraagt het hoe je het wilt openen.
* Als een document een wachtwoord heeft, vraagt Paperback erom.
* Paperback kan geen boeken met DRM openen, waaronder de meeste Kindle-boeken.

### Updates

Paperback zoekt naar updates wanneer het start. Als je een update weigert, wacht Paperback 12 uur voordat het opnieuw vraagt. Je kunt dat wijzigen, of uitschakelen, op het tabblad Algemeen van Instellingen. Help > Controleren op updates zoekt altijd naar updates.

## Ondersteunde talen

Paperback is beschikbaar in het Engels en de onderstaande talen. Wil je jouw taal toevoegen of een taal verbeteren? Lees dan de [vertaalgids](https://paperback.dev/translations).

* Bosnisch
* Tsjechisch
* Nederlands
* Fins
* Frans
* Duits
* Hongaars
* Japans
* Pools
* Portugees (Brazilië)
* Russisch
* Vereenvoudigd Chinees
* Servisch
* Spaans
* Oekraïens
* Vietnamees

## Met dank aan
### Ontwikkeling
* Quin Gillespie: hoofdontwikkelaar en oprichter van het project.
* Aryan Choudhary: voornaamste bijdrager.

### Donaties
De volgende mensen hebben een donatie van enige omvang gedaan aan de ontwikkeling van Paperback. Als je een donatie doet, wordt je naam hier niet automatisch toegevoegd; ik voeg alleen mensen toe die hun donatie openbaar willen maken.

Let op: een openbare GitHub-sponsor beschouw ik als grond voor automatische opname in deze lijst.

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

## Versiegeschiedenis

In de [versiegeschiedenis](https://paperback.dev/changelog-nl.html) staat wat er nieuw is in elke versie.
