<!-- machine-translated from doc/readme.md (source-hash: 0702b1593fb6cfda; sections: 64167837,db723a70,df2f4c18,8f689600,1387e8b7,bc0095e6,6d7bca65,6b2a4712,9cb7f76f,14372c8c,d3762a01,e9860ee8,2565028a); please review and edit as needed -->

# Paperback - versie 1.1

## Inleiding

Paperback is een lichte, snelle en toegankelijke lezer voor e-boeken, documenten en audioboeken, voor iedereen, van occasionele lezers tot zware powerusers. Het is ontworpen voor schermlezer-toegankelijkheid, hoge snelheid en een ervaringen zonder onnodige extra's.

## Systeemvereisten

Paperback draait op Windows 10/11, alle moderne versies van ARM macOS, Linux, iOS 17 en later, en Android 7 en later. De iOS- en Android-apps zijn beschikbaar in de App Store en Google Play.

## Functies

* Volledig zelfstandig, zonder software op je computer te hoeven installeren om te beginnen met lezen.
* Ongelooflijk snel, zelfs op oude hardware.
* Eenvoudige interface met tabs, waarmee je zoveel documenten als je wilt naast elkaar kunt openen.
* Slaat je exacte leespositie op voor elk document dat je opent.
* Onthoudt optioneel welke documenten je open had toen je het programma sloot, en herstelt ze bij de volgende start.
* Bevat navigatiefunctionaliteit die lijkt op die in de bladermodus van veel schermlezers om snel en gemakkelijk door documenten te navigeren.
* Bevat een robuuste zoekdialoog, inclusief functies zoals geschiedenis en ondersteuning voor reguliere expressies.
* Kan volledig draagbaar worden uitgevoerd of worden geïnstalleerd met bestandskoppelingen die automatisch worden ingesteld.
* Ondersteunt een massieve reeks veelgebruikte bestandsindelingen.
* Speelt audioboeken af, met aanpasbare snelheid en bladwijzers die het exacte tijdstip onthouden.
* Leest gescande PDF-pagina's met de OCR ingebouwd in Windows en macOS, of met Tesseract op Linux.
* Scant papierdocumenten van een vlakbedscanner of documentinvoer, zegt elke stap hardop voor, en leest ze met OCR.
* Bladwijzers en notities, zodat je je plaats kunt markeren en er later naar terugkunt gaan.
* Elk toetsenbordsneltoets kan worden gewijzigd.
* Opent documenten rechtstreeks via http- en https-links, en downloadt ze opnieuw wanneer je ze heropent of `F5` indrukt, waarbij je leespositie en bladwijzers behouden blijven. Bij het heropenen van de documenten die je open had, worden de documenten van links die 2 MB of kleiner waren opnieuw gedownload.
* Wordt geleverd met `pb`, een terminalprogramma dat elk ondersteund document naar HTML, Markdown of platte tekst kan omzetten. Het accepteert zoveel documenten als je het geeft, zet `*.pdf` en dergelijke zelf uit, zodat dezelfde opdrachtregel op Windows werkt, en kan één bestand per document in een map schrijven, waarbij meerdere tegelijk worden omgezet (`--jobs` stelt in hoeveel). Het kan ook een lijst met documenten uit een bestand of stdin lezen met `--files-from`, en documenten rechtstreeks van http- en https-links omzetten.
* Zet documenten om met Scribe for Documents, de toegankelijkheidsservice van Pneuma Solutions, op Windows en macOS, en leest het resultaat terwijl het aankomt.

## Schermlezercompatibiliteit

Paperback werkt goed met alle grote schermiezers. Er zijn echter twee bekende problemen voor JAWS-gebruikers.

### JAWS en brailleleesregels

Als je JAWS gebruikt met een brailleleesregel, kan het voorkomen dat lange alinea's worden afgekapt wanneer je vooruit schuift met de navigatietoetsen van je leesregel. Het commando voor het voorlezen van de huidige alinea wordt ook beïnvloed. Dit is een bug in JAWS's verwerking van het RICHEDIT50W-tekstbesturingselement, niet iets in Paperback zelf, en het duurde behoorlijk lang voordat er een oplossing voor kwam gezien Vispero's enthousiasme voor het reageren op kwesties met open source-software.

De omleiding, uiteindelijk naar voren gebracht via de JAWS-discussiegroep na maanden wachten, is om `paperback.jcf` te bewerken en "Braille Presentation and Panning" in te stellen op "Always use DOM if available". Je wilt ook "Pan Text by Paragraph" inschakelen, anders blijft je leesregel op de actieve alinea staan in plaats van vooruit te gaan. Met beide instellingen op hun plaats zou schuiven correct moeten werken.

### JAWS en Paperbackberichten

Paperback meldt dingen zoals "Geen pagina's." of "Dit document heeft geen audio." als toegankelijkheidsmeldingen, waardoor een schermlezer deze kan uitspreken over wat het verder zegt. JAWS reageert erop alleen wanneer "Enable accessible notification events" voor de applicatie is ingeschakeld, en op sommige machines is dat niet het geval.

Als JAWS niets zegt wanneer je een toets indrukt die iets zou moeten melden, open je Instellingen Center met Paperback op de voorgrond (`Insert+6`), zoeken naar "notification", en vink je "Enable accessible notification events" aan. Dat schrijft de instelling naar `paperback.jcf`, dus het geldt alleen voor Paperback.

## Momenteel ondersteunde bestandstypen

Paperback ondersteunt de volgende indelingen en extensies:

* BARD-brailleboeken van de National Library Service, gelezen als één boek van al hun banden, terugvertaald met de braillecode die in hun pakket staat (de `.zip` die BARD downloadt, of de `.bopf` ervan na uitpakken)
* Braille Gereed-bestanden en Portable Embosser Format-boeken, terugvertaald naar zwartschrift met de brailletabel die je kiest (`.brf`, `.pef`)
* Comicarchiven (`.cbz`, `.cbr`)
* CHM-helpbestanden (`.chm`)
* DAISY-boeken (`.opf`, `.zip`)
* eBraille-boeken, gelezen in zwartschrift wanneer zij dit bevatten, en anders terugvertaald met de braillecode die zij noemen (`.ebrl`, of de `.opf` van een die niet gecomprimeerd is)
* EPUB-boeken (`.epub`, of de `.opf` van een die niet gecomprimeerd is)
* FB2-ebooks (`.fb2`)
* GNU Info-handleidingen (`.info`, al dan niet gecomprimeerd, en verdeelde handleidingen geopend via elk deel ervan)
* HTML-documenten (`.htm`, `.html`, `.shtml`, `.xhtml`)
* Handboekpagina's, zowel `man` als BSD `mdoc` (`.1` tot `.9`, `.man`, `.roff`, en de gecomprimeerde vormen van elk)
* Markdown-documenten (`.md`, `.markdown`, `.mdx`, `.mdown`, `.mdwn`, `.mkd`, `.mkdn`, `.mkdown`, `.ronn`)
* Microsoft Woord-documenten (`.docx`, `.docm`, `.doc`)
* M4B-audioboeken (`.m4b`)
* MOBI/Kindle-boeken (`.mobi`, `.azw`, `.azw3`)
* MP3-audioboeken (`.mp3`)
* OpenDocument-presentaties (`.odp`, `.fodp`)
* OpenDocument-tekstbestanden (`.odt`, `.fodt`)
* OS/2-helpbestanden en -boeken, met hun afbeeldingen (`.inf`, `.hlp`)
* PDF-documenten (`.pdf`)
* Qt-helpbestanden, de documentatie die Qt Assistant en Qt Creator lezen, zoals die van Qt en CMake zelf (`.qch`)
* QRead-boeken, de kopieën die QRead van elk boek dat het opende heeft opgeslagen (`.qrd`)
* PowerPoint-presentaties (`.pptx`, `.pptm`, `.ppt`)
* RAR-archieven van boeken, die openen zoals een zip dat doet, met een lijst om uit te kiezen wanneer er meerdere in zitten (`.rar`)
* reStructuredText-documenten (`.rst`, `.rest`)
* RTF-documenten (`.rtf`)
* Windows Write-documenten (`.wri`)
* WinHelp-bestanden (`.hlp`)
* XPS- en OpenXPS-documenten (`.xps`, `.oxps`)
* Platte tekst- en logboekbestanden (`.txt`, `.log`)

## Documenten scannen

Bestand > Document scannen scant papier met jouw scanner en opent het als een document dat je kunt lezen, doorzoeken en exporteren. Paperback gebruikt de eigen scansupport van jouw systeem: Windows Image Acquisition op Windows, Image Capture op macOS en SANE op Linux. Netwerkscanners die werken met de eigen scanapp van jouw systeem werken hier ook, zonder extra stuurprogramma's. Een scannervenster verschijnt nooit: Paperback spreekt in plaats daarvan elke stap uit.

### Scanner kiezen

De eerste keer zoekt Paperback naar scanners, wat enkele seconden kan duren, en geeft een lijst. Daarna gebruikt het de scanner die je het laatst hebt gebruikt, zodat scannen één menuopdracht en één keer Enter indrukken is. Als je een ander scanner wilt gebruiken, kies je Andere scanners zoeken in het dialoogvenster Document scannen.

In het dialoogvenster Document scannen kies je:

* Bron: Vlakbed (het glas), Documentinvoer, één zijde, of Documentinvoer, beide zijden. Alleen de bronnen die jouw scanner heeft, worden vermeld.
* Kleur: Grijstinten, standaard, of Kleur. OCR leest grijstinten en kleur, en grijstintenpagina's zijn een derde van de grootte.
* Resolutie: 300 DPI standaard, wat het beste voor OCR werkt. Niet iedere scanner biedt iedere resolutie; als de jouwe dat niet doet, meldt Paperback dat.
* Blanco pagina's overslaan, voor de documentinvoer. Dit staat uit tenzij je het inschakelt. Zie hieronder.

Paperback onthouden deze instellingen voor iedere scanner apart.

### Scannen vanaf het vlakbed

Plaats een pagina met de voorkant naar beneden op het glas en kies Scannen. Paperback scant de pagina, leest die met OCR, opent het document en meldt je het paginanummer en hoeveel woorden het heeft gevonden, bijvoorbeeld "Pagina 1: 245 woorden." Voor talen die zonder spaties tussen woorden worden geschreven, zoals Chinees, Japans of Thais, telt het in plaats daarvan tekens. Plaats vervolgens de volgende pagina op het glas en druk op Enter om die te scannen, of druk op Escape om af te ronden. Wanneer je klaar bent, ga je naar het document, op de eerste pagina.

### Scannen vanuit de documentinvoer

Laad de pagina's en kies Scannen. Paperback scant ze allemaal, meldt de eerste pagina terwijl de tekst wordt gelezen, en zegt vervolgens om de paar seconden hoeveel pagina's het tot nu toe heeft, zodat spraak niet achterblijft op de invoer. Elke pagina wordt bewaard; een pagina met niets erop wordt genoteerd als leeg ogend, omdat deze mogelijk ondersteboven kan liggen. Als de invoer leeg is, vertelt het hoeveel pagina's het heeft gescand, gevolgd door alles wat het over bepaalde pagina's heeft opgemerkt (omgedraaid, leeg, niet goed uitgelijnd). Om meer pagina's in hetzelfde document te scannen, laad je ze en druk je op Enter; druk op Escape om af te ronden. Als je op Escape drukt terwijl de invoer nog bezig is met scannen, vraagt Paperback eerst voordat het stopt.

Documentinvoer, beide zijden, scant voor- en achterkant van elk vel en bewaart beide.

Als je Lege pagina's overslaan aanvinkt, laat Paperback de lege pagina's of zijden weg, zodat een stapel die aan één zijde is bedrukt alleen de bedrukte pagina's oplevert, en met beide zijden, ongeacht hoe je de stapel hebt geladen. Een pagina telt als leeg als er geen inkt op staat, of als de enige inkt doorslag is van de andere kant van dun papier. Een pagina met inkt die OCR niet kan lezen, zoals een foto, handschrift, een tabel met cijfers of een taal waarvoor OCR niet is ingesteld, wordt bewaard en genoteerd als geen tekst gevonden. De optie staat standaard uit, omdat een pagina met alleen een vage handtekening nog steeds leeg kan lijken. Als de optie aan staat, vat Paperback aan het eind samen, bijvoorbeeld "5 vellen, 7 pagina's, 3 lege zijden overgeslagen." Als meerdere pagina's achter elkaar inkt hebben maar geen leesbare tekst, vermeldt Paperback dat de OCR-taal mogelijk niet overeenkomt met het document.

Het document wordt geopend nadat de eerste pagina is gelezen, en latere pagina's verschijnen erin naarmate ze worden gelezen, zodat je kunt zien wat er is terwijl de rest wordt gescand. Terwijl het venster Bezig met scannen open is, haalt het document zich om de seconde of zo in; nadat je het sluit, worden de pagina's die nog worden gelezen toegevoegd zodra ze klaar zijn, zodat de tekst onder je cursor niet verandert terwijl je leest, en Paperback vertelt je dan het aantal eindpagina's. Tot dat moment kun je de scan niet opslaan of sluiten, en afsluiten vraagt eerst, omdat de laatste pagina's verloren zouden gaan.

Als een pagina niet kan worden opgeslagen, bijvoorbeeld omdat de schijf vol is, stopt Paperback de scan en zegt dit; de pagina's ervoor zijn veilig.

### Wanneer een pagina aandacht nodig heeft

Paperback vertelt je in duidelijke woorden wanneer er iets met een pagina niet klopt:

* Een pagina ondersteboven of zijwaarts wordt automatisch rechtop gezet, en Paperback meldt dit kort, bijvoorbeeld "Pagina 3 stond ondersteboven; gecorrigeerd." Je hoeft niets te doen.
* Een lege pagina is meestal een pagina die verkeerd om is neergelegd. Op het vlakbed stopt Paperback en vraagt: draai de pagina om en kies Opnieuw scannen, of kies Overslaan om de pagina over te slaan. Uit de documentinvoer wordt een lege pagina bewaard en aangekondigd als leeg ogend, tenzij Lege pagina's overslaan aan staat, in welk geval de pagina wordt overgeslagen en geteld.
* Zeer weinig tekst, of tekst die tegen de rand van de scan aanraakt, kan betekenen dat de pagina niet goed is uitgelijnd. Paperback meldt dit maar stopt niet: op het vlakbed verschijnt een knop Opnieuw scannen naast Volgende pagina scannen. Zet de pagina recht en kies Opnieuw scannen om deze opnieuw op dezelfde plaats in te scannen, of druk gewoon op Enter om naar de volgende pagina te gaan. Uit de documentinvoer vertelt het je welke pagina het was.

### Wat je hebt gescand opslaan

Een nieuwe scan is een werk in uitvoering, opgeslagen in de map `scans` in de instellingenmap van Paperback totdat je deze opslaat. Om deze te bewaren, kies je Bestand > Scan opslaan als en bepaal je waar deze moet worden opgeslagen. Deze wordt opgeslagen als comicarchief (`.cbz`) van de paginaafbeeldingen, die Paperback en andere comicleezers openen. De tekst die Paperback heeft gelezen, wordt in het archief opgeslagen naast elke pagina, dus als je deze later heropent, zelfs op een ander computersysteem, wordt OCR niet opnieuw uitgevoerd; andere comicleezers negeren dit gewoon. Na het opslaan is de opgeslagen kopie degene die open staat in Paperback.

Wanneer je een scan sluit die je niet hebt opgeslagen, vraagt Paperback of je deze eerst wilt opslaan. Als je Niet opslaan kiest, wordt de scan verwijderd.

Paperback verwijdert nooit een scan die je niet zelf hebt gekozen te verwijderen. Een scan die nog open is wanneer je afsluit, verschijnt de volgende keer opnieuw als Paperback is ingesteld op het heropenen van je documenten. Anders, of als deze niet is heropend, vertelt Paperback je bij het starten hoeveel niet-opgeslagen scans deze de vorige keer heeft gevonden en biedt aan deze te openen: kies Open, Verwijderen (waarvoor je moet bevestigen), of Voor later bewaren om de volgende keer opnieuw te worden gevraagd. Als Paperback onverwacht is afgesloten terwijl een pagina werd toegevoegd, wordt de scan bij de volgende start gerepareerd: elke pagina die volledig was, wordt bewaard, en Paperback meldt dit.

Om alleen de tekst op te slaan, gebruik je Bestand > Exporteren naar platte tekst of Exporteren naar Markdown. Om een pagina opnieuw te lezen, gebruik je Huidige pagina herkennen (`Ctrl+Shift+R`).

Op Linux is scannen afhankelijk van SANE: installeer `sane-utils` en `sane-airscan` voor netwerksscanners via je pakketbeheerder. Als SANE niet is geïnstalleerd, meldt Paperback dit.

## Toetsenbordsneltoetsen

Paperback is ontworpen voor toetsenbordgebruik. Dit zijn de huidige sneltoetsen.

Sneltoetsen hieronder gelden voor Windows. Waar macOS afwijkt, staat het equivalent tussen haakjes — vooral omdat Ctrl+G, Ctrl+W en Alt+Left/Right al geclaimd zijn door andere systeemconventies of app-conventies op dat platform.

Sneltoetsen met leestekens zijn genoemd naar de toetsen van een US-toetsenbord. Bij een ander toetsenbordindeling druk je op de toets op dezelfde plaats, ongeacht het label: op een Hongaars toetsenbord werkt de toets met label `é` als `;` en de toets met label `á` als `'`, dus `Ctrl+'` betekent Ctrl en de toets `á`. Menu's tonen nog steeds de US-namen. Op macOS tonen menu's in plaats daarvan de toetsen van je eigen indeling.

### Bestand

* `Ctrl+O`: Een document openen.
* `Ctrl+L` (macOS: `Cmd+Option+O`): Een document openen via een weblink.
* Document scannen en Scan opslaan als hebben geen eigen sneltoetsen; je kunt ze een sneltoets geven in Toetsenbordsneltoetsen aanpassen.
* `Ctrl+F4` (macOS: `Cmd+W`): Het huidige document sluiten.
* `Ctrl+Shift+F4` (macOS: `Cmd+Shift+W`): Alle geopende documenten sluiten.
* `Ctrl+Shift+T`: Het laatst gesloten document heropenen.
* `Ctrl+R`: Het dialoogvenster "Alle documenten" tonen (uit Recente documenten).
* `Ctrl+Shift+C`: Map met het document openen.
* `Ctrl+Shift+E`: Documentgegevens exporteren (`.paperback`).
* `Ctrl+Alt+E`: Bladwijzers en notities als leesbaar tekstbestand of HTML-bestand exporteren.
* `Ctrl+Shift+I`: Documentgegevens importeren (`.paperback`).
* `Ctrl+E`: Het huidige document naar platte tekst exporteren.
* `Ctrl+Q`: Afsluiten (alleen Windows; op macOS staat dit onder het app-menu).

### Bewerken menu

* `Ctrl+F`: Zoeken-dialoogvenster tonen.
* `F3` (macOS: `Cmd+G`): Volgende zoeken.
* `Shift+F3` (macOS: `Cmd+Shift+G`): Vorige zoeken.
* `Alt+F9` (macOS: `Cmd+F9`): Begin van selectie markeren, zodat alles van hier tot waar je naartoe gaat in één keer kan worden gekopieerd.
* `Alt+F10` (macOS: `Cmd+F10`): Alles van het gemarkeerde begin van de selectie tot de huidige positie kopiëren.
* `Alt+Shift+F9` (macOS: `Cmd+Shift+F9`): Terug naar het gemarkeerde begin van de selectie springen, waarbij het merkteken op zijn plaats blijft.

### Beeld

* `F5`: Het huidige document opnieuw van schijf inlezen, of opnieuw downloaden als het van een link is geopend. Werkt ongeacht of "Automatisch gewijzigde documenten herladen" in Instellingen is ingeschakeld.
* `Ctrl+Alt+W`: Automatische terugloop in-/uitschakelen.
* `F11` (macOS: `Control+Cmd+F`, d.w.z. Control+Command+F): Volledig scherm in-/uitschakelen.
* `Ctrl+Shift+V`: Huidige inhoud in Webweergave openen.
* `Ctrl+U`: Documentbron in een nieuw tabblad weergeven.

### Ga menu

* `Ctrl+T`: Inhoudsopgave tonen.
* `F7`: Elementenlijst tonen.
* `Ctrl+G` (macOS: `Cmd+L`): Ga naar regel.
* `Ctrl+Shift+G` (macOS: `Cmd+Shift+L`): Ga naar percentage.
* `Ctrl+P`: Ga naar pagina (wanneer ondersteund door het huidige document).
* `=`: Meld je huidige leespercentage en pagina, bijvoorbeeld "15%, pagina 30". De pagina wordt weggelaten voor documenten zonder paginanummers. In een audioboek volgen de voortgang en totale duur achter, bijvoorbeeld "15%, 1:02:03 van 10:30:00".
* `Alt+Left` (macOS: `Cmd+[`): Ga terug in navigatiegeschiedenis.
* `Alt+Right` (macOS: `Cmd+]`): Ga vooruit in navigatiegeschiedenis.
* `[`: Vorige sectie.
* `]`: Volgende sectie.
* `Shift+H`: Vorige kop.
* `H`: Volgende kop.
* `Shift+1` tot `Shift+6`: Vorige kop op niveau 1-6.
* `1` tot `6`: Volgende kop op niveau 1-6.
* `Shift+P`: Vorige pagina.
* `P`: Volgende pagina.
* `Shift+K`: Vorige link.
* `K`: Volgende link.
* `Shift+G`: Vorige afbeelding.
* `G`: Volgende afbeelding.
* `Shift+F`: Vorige figuur.
* `F`: Volgende figuur.
* `Shift+T`: Vorige tabel.
* `T`: Volgende tabel.
* `Shift+M`: Vorige formule.
* `M`: Volgende formule.
* `Shift+S`: Vorige scheiding.
* `S`: Volgende scheiding.
* `Shift+L`: Vorige lijst.
* `L`: Volgende lijst.
* `Shift+I`: Vorig lijstitem.
* `I`: Volgende lijstitem.
* `Shift+,`: Ga naar het begin van de huidige container (lijst of tabel).
* `,`: Ga voorbij het einde van de huidige container (lijst of tabel).

### Bladwijzers

* `Ctrl+Shift+B`: Bladwijzer plaatsen/verwijderen bij huidige selectie/cursor.
* `Ctrl+Shift+N`: Bladwijzernotitie toevoegen of bewerken bij huidige selectie/cursor.
* `Shift+B`: Vorige bladwijzer.
* `B`: Volgende bladwijzer.
* `Shift+N`: Vorige notitie.
* `N`: Volgende notitie.
* `Ctrl+Shift+W` (macOS: `Control+Shift+W`, dus de fysieke Control-toets in plaats van Cmd): Notitietekst bekijken op huidige positie.
* `Ctrl+B`: Naar alle bladwijzers en notities springen.
* `Ctrl+Alt+B`: Naar bladwijzers springen.
* `Ctrl+Alt+M`: Naar notities springen.
* `/`: Tijdelijke bladwijzer instellen.
* `\`: Naar tijdelijke bladwijzer springen.

### Audiomenu

* `Ctrl+Space` (macOS: `Control+Space`, dus de fysieke Control-toets, omdat Cmd+Space Spotlight opent): Audio afspelen/pauzeren.
* `Ctrl+J`: Ga naar tijd in de opname. Typ het als `1:23:45`, `23:45` of `45` seconden, of zet `+` of `-` ervoor om vanuit je huidige positie te verplaatsen, bijvoorbeeld `+5:00`. Het dialoogvenster toont hoe ver je bent en hoe lang het boek duurt.
* `Shift+=`: Meld hoe ver je in dit hoofdstuk bent en hoeveel ervan nog over is, bijvoorbeeld "Hoofdstuk 3, 4:10 van 12:00, 7:50 resterend". In een boek zonder opgenomen audio: het percentage door het hoofdstuk en hoeveel woorden er nog in staan, bijvoorbeeld "Hoofdstuk 3, 42%, 1850 woorden resterend".
* `'`: Audiospoelen vooruit.
* `;`: Audiospoelen achteruit.
* `Shift+'`: Audiospoelstap verhogen.
* `Shift+;`: Audiospoelstap verlagen.
* `Ctrl+Shift+.`: Audiosnelheid verhogen.
* `Ctrl+Shift+,`: Audiosnelheid verlagen.
* `Ctrl+'`: Audiovolume verhogen.
* `Ctrl+;`: Audiovolume verlagen.

### Extra menu

* `Ctrl+W` (macOS: `Control+W`, i.e. the physical Control key rather than Cmd): Woordenaantal tonen voor het huidige document.
* `Ctrl+I`: Documentinformatie tonen.
* `Ctrl+Shift+O`: Een reeks gescande PDF-pagina's herkennen met OCR.
* `Ctrl+Shift+R`: De PDF- of comicbookpagina waarop de cursor staat herkennen met OCR, bestaande tekst vervangen.
* `Ctrl+Shift+S`: Slaaptimer in-/uitschakelen.
* `Ctrl+,`: Instellingen openen (macOS: onder het appmenu).

### Help menu

* `Ctrl+F1`: Informatie weergeven.
* `F1`: Help bekijken in je standaardbrowser.
* `Shift+F1`: Help bekijken in Paperback.
* `Ctrl+Shift+U`: Controleren op updates.
* `Ctrl+D`: Donatatiepagina openen in je standaardbrowser.

### Aanvullende documentweergavetoetsen

* `Delete` / `Numpad Delete` op het tabbediesel: Het geselecteerde documenttabblad sluiten.
* `Ctrl+1` tot en met `Ctrl+9` (macOS: `Cmd+1` tot en met `Cmd+9`) in de documenttekst of op het tabbediesel: Ga naar de eerste negen geopende documenten, in de volgorde waarin ze zijn geopend.
* `Ctrl+Tab` en `Ctrl+Shift+Tab`: Ga naar het volgende of vorige geopende document, rondlopen aan beide uiteinden.
* `Enter` of `Space` in de documenttekst: Link volgen of tabelweergave of formuleweergave bij de cursor openen.
* `Enter` op een gescande PDF-pagina: Pagina herkennen met OCR.
* `Enter` op een afbeelding die geen link is: Tekstweergave tonen die in de afbeelding wordt herkend. `Escape` sluit deze weergave. De afbeelding zelf blijft ongewijzigd en de documenttekst verandert niet.
* `Shift+F10` of de Menu/Toepassingstoets in de documenttekst: Contextmenu openen. Op een afbeelding in een PDF, EPUB, HTML, Markdown, CHM, FB2 of comicboek kun je ook de afbeelding naar een bestand opslaan, en op Windows en macOS de tekst erin lezen, waarmee je een afbeelding leest die ook een link is.

## Scribe voor documenten

Scribe voor documenten is de onlineservice van Pneuma Solutions om documenten toegankelijk te maken: het leest gescande pagina's en beschrijft afbeeldingen. Op Windows en macOS kan Paperback het een document sturen en lezen wat terugkomt. Je hebt een Scribe-account nodig, en converteren gebruikt één van je Scribe-pagina's voor elke pagina van het document.

* **Aanmelden:** op het Scribe-tabblad van Instellingen opent Aanmelden je browser. Meld je daar aan en ga terug naar Paperback. Het tabblad toont dan je account en hoeveel pagina's je nog hebt, en Account beheren opent je account op de Scribe-website. Paperback bewaart de aanmelding in Credential Manager op Windows en in Keychain op macOS, en Afmelden vergeet het.
* **Standaardwaarden voor conversie:** het Scribe-tabblad stelt ook de standaardwaarden van je account in voor nieuwe conversies: de taal en dialect, de stem, het geslacht en de spraaksnelheid, en de brailletabel en cellen per regel. De Scribe-website en apps delen deze standaardwaarden. Ze worden opgeslagen wanneer je OK kiest.
* **Diensten > Scribe > Document converteren** converteert het open document of een ander document dat je kiest. Voordat het begint, zegt Paperback hoeveel pagina's het zal gebruiken en hoeveel je nog hebt. Als je niet genoeg hebt, converteert Scribe een gratis voorbeeld van de eerste pagina's. De conversie vult zich in als Scribe de pagina's verstuurt, zodat je kan beginnen met lezen voordat het klaar is. Een conversie van het open document verschijnt in het tabblad van dat document.
* **Diensten > Scribe > Mijn documenten** toont de documenten in je Scribe-account, om er één opnieuw te openen of naar de prullenbak te verplaatsen. Scribe verwijdert een document in de prullenbak voorgoed na 7 dagen.

Paperback bewaart geen kopie van een conversie: deze blijft in je Scribe-account.

## iOS en Android

De iOS- en Android-apps gebruiken dezelfde leesmachine als de desktop, dus ze openen dezelfde bestandsindelingen en onthouden je leespositie op dezelfde manier. Ze zijn gebouwd om gebruikt te worden met VoiceOver op iOS en TalkBack op Android.

### Documenten openen

* Gebruik de knop Boek openen, of open een document vanuit de app Bestanden of een andere app en kies Paperback.
* Op Android kun je in Instellingen in plaats daarvan de bestandsbrowser in de app inschakelen. Dit vereist de toestemming Toegang tot alle bestanden, en opent grote bestanden direct in plaats van deze eerst te kopiëren.
* Houd de knop Boek openen ingedrukt om documentgegevens (`.paperback`) te importeren of exporteren, dezelfde bestanden die de desktopapplicatie gebruikt.

### Lezen en luisteren

Elke app heeft twee manieren om een document te lezen. In tekstmodus lees je de tekst met je schermlezer. In voorleesmodus leest Paperback de tekst voor je in de stem die je in Instellingen hebt gekozen, en gaat door op de achtergrond en vanaf het vergrendelscherm. Wissel ertussen via het menu Meer opties.

Audioboeken, zoals DAISY, M4B en MP3-boeken, spelen hun eigen opname af.

In voorleesmodus toont het scherm hoe ver je door het boek bent. Tik daarop om in plaats daarvan het hoofdstuk te zien: de naam ervan, hoe ver je erdoorheen bent en hoeveel woorden er nog over zijn, bijvoorbeeld "Hoofdstuk 3, 42%, 1.850 woorden resterend". Bij een audioboek geeft het de tijd, bijvoorbeeld "Hoofdstuk 3, 4:10 van 12:00, 7:50 resterend". Tik nogmaals om terug te gaan naar het hele boek.

### Leesbalk

De balk onderaan het scherm bevat van links naar rechts:

* De navigatie-eenheid, zoals alinea, kop, pagina of link. Veeg omhoog of omlaag erop om deze te wijzigen.
* Vorige, afspelen en volgende knoppen. Vorige en volgende bewegen per navigatie-eenheid.
* De spraaksnelheid. Veeg omhoog of omlaag erop om te wijzigen hoe snel Paperback voorleest.

Je kunt ook omhoog of omlaag vegen op de afspeelknop om per navigatie-eenheid te bewegen, zonder de vorige en volgende knoppen te bereiken. Als je alleen dit gebruikt, haalt de instelling Vorige en volgende knoppen verbergen deze uit het zicht van je schermlezer. De instelling Omhoog vegen gaat vooruit bepaalt welke richting een veegbeweging uitgaat.

### Bladwijzers en notities

De bladwijzerknop bovenaan het scherm markeert je plaats. Tik erop om de alinea waar je bent in een bladwijzer om te zetten, en tik nogmaals om de bladwijzer te verwijderen. Je schermlezer zegt Selected als de alinea al een bladwijzer heeft. Het verwijderen van een bladwijzer met een notitie vraagt eerst bevestiging.

* In voorleesmodus gaat de bladwijzer naar het begin van de alinea die wordt voorgelezen, zodat je er later terugkomend die alinea opnieuw van voren af aan hoort. In tekstmodus gaat het op de alinea waar je bent.
* In een audioboek zonder tekst, zoals een MP3-boek, houdt de bladwijzer in plaats daarvan het exacte tijdstip vast, net als op het bureaublad.
* Houd de bladwijzerknop ingedrukt, of gebruik de schermlezersacties ervan, om een notitie toe te voegen of bewerken, of om de lijst Bladwijzers te openen. Terwijl je een notitie schrijft, pauzeert het voorlezen en wordt het hervat wanneer je de notitie sluit.
* In voorleesmodus verschijnt de notitie van een alinea eronder. Tik op de notitie om deze te bewerken.
* In tekstmodus heeft elke alinea schermlezersacties om een bladwijzer toe te voegen of te verwijderen en om een notitie toe te voegen of te bewerken. Op iOS zegt een bladwijzergemaakte alinea Bladwijzer, of zijn notitie, na de tekst, en het rotoronderdeel Bladwijzers beweegt ertussenin.
* **Bladwijzers** in het menu Meer opties geeft een lijst van elke bladwijzer en notitie, met Alle, Bladwijzers en Notities om ze te filteren. Het opent op degene die het dichtst bij je huidige plaats ligt. Kies er een om ernaar toe te gaan. Veeg op een bladwijzer op iOS, of houd deze op Android ingedrukt, of gebruik de schermlezersacties, om de notitie ervan te bewerken of deze te verwijderen.
* Zodra een document bladwijzers heeft, voegt Bladwijzer zich bij de navigatie-eenheden op de leesbalk, zodat vorige en volgende ertussenin bewegen.

Bladwijzers en notities zijn dezelfde als die het bureaublad gebruikt, dus ze worden tussen hen uitgewisseld in het `.paperback`-bestand van een document.

### Meer opties

Het menu Meer opties is waar al het overige zich bevindt. Sommige onderdelen werken iets anders op elke app.

* **Overschakelen naar TTS-modus of Overschakelen naar tekstmodus:** schakelt tussen voorleesmodus en tekstmodus, zoals hierboven beschreven. In tekstmodus start en pauzeert een Voorlezen-item het voorlezen zonder tekstmodus te verlaten.
* **Inhoudsopgave:** de hoofdstukken van het boek, geopend op het hoofdstuk dat je leest. Selecteer er een om er direct naar toe te gaan. Onderdelen met hoofdstukken eronder kunnen worden uitgevouwen en ingevouwen met de acties van de schermlezer.
* **Bladwijzers:** je bladwijzers en notities in dit document, zoals hierboven beschreven.
* **Elementen:** een lijst met de koppen of links van het document. Schakel er tussen met de typekiezer op iOS, of de tabbladen op Android, selecteer er een om er naar toe te gaan.
* **Zoeken:** typ wat je zoekt, of selecteer een eerdere zoekopdracht uit Zoekgeschiedenis, en kies of je hoofdlettergevoelig wilt zoeken, alleen hele woorden wilt zoeken, of een reguliere expressie wilt gebruiken. Vorige zoeken en Volgende zoeken springen naar een overeenkomst en zeggen waar deze zich bevindt, en Zoeken blijft geopend zodat je verder kunt gaan. In voorleesmodus verschijnt Zoeken ook als navigatie-eenheid op de leesbalk, zodat je van daar uit door de overeenkomsten kunt stappen. **Stop met lezen na zoekovereenkoms** in Instellingen onder Tekst-naar-spraak staat standaard aan en stopt na het lezen van de alinea met een overeenkomst. Zet het uit om verder te lezen vanaf de overeenkomst terwijl de vorige en volgende bedieningselementen van de leesbalk nog steeds door Zoeken navigeren.
* **Ga naar:** spring naar een regel, een pagina, of een percentage door het document. Kies welke met de moduskiezer.
* **Recente documenten:** elk document dat je hebt geopend, elk aangemerkt als momenteel geopend, gesloten, of bestand ontbreekt. Elk ervan heeft twee schermlezersacties: Verwijderen haalt het van de lijst, en Terugvinden laat je een document vinden waarvan het bestand is verplaatst. Recente documenten wissen maakt de lijst leeg zonder documenten te verwijderen.
* **Alles sluiten:** sluit elk geopend document.
* **Woordenaantal:** het aantal woorden in het document.
* **Documentinformatie:** de titel, de auteur, de bestandsnaam, hoe ver je door het document bent, en het woord-, regel- en tekenenaantal. Voor een audioboek toont het ook hoeveel bestanden het heeft en, wanneer Paperback het kan bepalen, hoe lang ze in totaal en gemiddeld duren.
* **Exporteren:** slaat het document op als platte tekst, HTML of Markdown.
* **Slaaptimer:** stopt met voorlezen na 5, 10, 15, 30, 45 of 60 minuten, of een tijd naar keuze. Open het opnieuw terwijl het loopt om te zien hoeveel tijd er nog over is, of om het te annuleren.
* **Help:** opent deze handleiding.
* **Instellingen:**
    * **Tekst-naar-spraak:** de stem, spraaksnelheid en toonhoogte, een Voorbeeld afspelen-knop om ze te horen, en de pauze tussen alinea's. Android laat je ook de spraakengine kiezen. Op iOS kun je hier ook het uitspraakwoordenboek vinden: regels die veranderen hoe woorden worden uitgesproken, voor elke stem of slechts sommige.
    * **Leesbaarheid:** tekengrootte, regelafstand, alinea-afstand, uitlijning en hoog contrast-tekst. iOS heeft ook een licht en donker uiterlijk.
    * **Gedrag:** of je documenten opnieuw moet openen wanneer de app wordt gestart, welke kant een veeg op de afspelknop op gaat, en of de vorige en volgende knoppen moeten worden verborgen. Android heeft ook de bestandsbrowser in de app hier.

### Toetsenborden en headsets

Met een toetsenbord werken de desktopsneltoetsen voor het openen van boeken, recente documenten, Zoeken, Ga naar, Inhoudsopgave, Woordenaantal, Documentinformatie, Exporteren en Slaaptimer allemaal, met `Cmd` in plaats van `Ctrl` op iOS. Dat geldt ook voor de letters voor navigatie per kop, pagina, link en dergelijke, en `Space` speelt af en pauzeren. De bladwijzertoetsen komen overeen met die van de desktop: `B` en `Shift+B` gaan naar de volgende en vorige bladwijzer, `N` en `Shift+N` naar de volgende en vorige notitie, `Ctrl+Shift+B` plaatst of verwijdert een bladwijzer, `Ctrl+Shift+N` voegt een notitie toe of bewerkt deze, en `Ctrl+B` opent de lijst Bladwijzers. Op iOS bereiken de letters alleen Paperback terwijl VoiceOver's snelnavigatie met één letter uit staat.

Op Android speelt een headsetknop met één druk af en pauzeren, gaat met twee drukkingen vooruit en gaat met drie drukkingen terug.

## Ondersteunde talen

Paperback is in veel verschillende talen beschikbaar, en er worden voortdurend meer talen toegevoegd. Hieronder vind je een volledige lijst.

Lees onze [Vertaalhandleiding](translating.md) als je wilt weten hoe je kunt bijdragen.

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

## Dankbetuiging

### Ontwikkeling
* Quin Gillespie: primaire ontwikkelaar en projectoprichter.
* Aryan Choudhary: primaire bijdrager.

### Donaties
De volgende personen hebben donaties van verschillende omvang gedaan aan de ontwikkeling van Paperback. Als je een donatie doet, wordt je naam niet automatisch hier toegevoegd. Ik voeg alleen personen toe die hun donatie openbaar willen maken.

Notitie: ik beschouw een openbare GitHub-sponsor als reden voor automatische opname in deze lijst.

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

## Wijzigingslogboek

### Versie 1.2

#### Toegevoegd

##### Bezig met scannen
* Bestand > Document scannen scant papier van een vlakbedscanner of een scanner met documentinvoer, één zijde of beide zijden, via de eigen scanondersteuning van het systeem, netwerkscanners inbegrepen. Paperback meldt elke stap hardop, leest elke pagina met OCR zodra deze binnenkomt, draait pagina's die ondersteboven of zijwaarts zijn ingevoerd, en opent de scan als een document dat je kunt lezen, doorzoeken en exporteren.
* Opnieuw scannen vervangt een pagina die slecht is uitgevallen, blanco zijden kunnen uit twee-zijdige scans worden weggelaten, en Scan opslaan als bewaart de scan, met de bijbehorende tekst, waar jij dat wilt. Een scan die door een crash is onderbroken, wordt hersteld tot de laatst voltooide pagina.

##### Voorlezen
* Lees elk document voor met OneCore- of SAPI 5-stemmen in Windows en met de systeemeigen stemmen in macOS. `Ctrl+Space` start en stopt het voorlezen, de spoel-toetsen slaan alinea's over, en de snelheids- en volumetoetsen werken zoals voor audioboeken.
* Kies de stem, snelheid, toonhoogte en pauze tussen alinea's in het tabblad Audio van Instellingen, probeer ze uit met een voorbeeldknop, en geef één boek zijn eigen stem.
* Het voorlezen start bij de cursor, begint opnieuw waar je deze verplaatst, en verplaatst de cursor naar elk woord als het uitgesproken wordt.
* Een uitspraakwoordenboek, uit het tabblad Audio van Instellingen, verandert hoe woorden worden voorgelezen: elke regel vervangt een woord of patroon, kan alleen hele woorden matchen of een reguliere uitdrukking zijn, en kan in- en uitgeschakeld worden.

##### Braille
* Braillebestanden gereed (`.brf`) en PEF-boeken openen terugvertaald naar zwartschrift, in de braillecode die je kiest in Instellingen.
* eBraille-boeken (`.ebrl`) openen in zwartschrift wanneer ze dat hebben, en worden anders terugvertaald met de braillecode die ze aangeven.
* NLS BARD braillehoeken, van de ZIP of zijn `.bopf`, openen als één boek van al hun banden, in de braillecode die hun pakket benoemt.
* Om braillehoeken op een brailleleesregel te lezen, houdt een instelling in het tabblad Documenten van Instellingen ze in braille, als Unicode braille, zodat de schermlezer de braille van de transcriber toont in plaats van zwartschrift terug in braille te vertalen. `pb --keep-braille` doet hetzelfde.
* Braillebestanden geschreven in de braille ASCII van een ander land, zoals Noors, Deens, Frans, Spaans, Slowaaks, Tsjechisch of Hongaars, worden herkend.

##### Scribe voor documenten
* Zet documenten om met Scribe voor documenten van Pneuma Solutions op Windows en macOS via Diensten > Scribe > Document converteren, en begin al te lezen terwijl de pagina's binnenkomen. Een omzetting van het geopende document verschijnt in het bijbehorende tabblad.
* Meld je aan bij Scribe op het tabblad Scribe van Instellingen, waar je ook kunt zien hoeveel pagina's je nog hebt en de standaardinstellingen van je account voor omzetting kunt bepalen.
* Diensten > Scribe > Mijn documenten opent je eerdere omzettingen opnieuw, of verplaatst ze naar de prullenbak.

##### Nieuwe indelingen
* XPS- en OpenXPS-documenten.
* RAR-archieven en RAR-comics (`.cbr`).
* GNU Info-handleidingen, gecomprimeerd of gesplitst, met hun menu's, kruisverwijzingen en index.
* OS/2-helpbestanden en -boeken (`.inf`, `.hlp`), met hun afbeeldingen en links.
* PalmDOC-boeken.
* `.shtml`-pagina's en EPUB-boeken die niet gecomprimeerd zijn, geopend via hun `.opf`.
* Een ZIP-bestand van MP3- of M4B-onderdelen opent als één audioboek.
* Qt-helpbestanden (`.qch`), de documentatie die Qt Assistant en Qt Creator lezen, zoals die van Qt en CMake zelf.
* QRead-boeken (`.qrd`), de kopieën die QRead van elk boek opgeslagen heeft wat het opende, die openen waar QRead de eerste keer gebleven was.

##### Audioboeken
* Ga naar tijd (`Ctrl+J`) springt naar een moment, zoals `1:23:45` of `+5:00`.
* `=` meldt ook hoe ver je in het boek bent en hoe lang het duurt, en `Shift+=` meldt hetzelfde voor het hoofdstuk, ook in het Audio-menu als Melden: tijd van hoofdstuk.
* Ga naar percentage speelt vanaf dat punt, niet vanaf het begin van het hoofdstuk waarin het valt.
* De afspeelknop, pauzeknop en overslaanknoppen van een headset besturen het boek, en afspelen verplaatst zich naar een nieuw standaarduitvoerapparaat wanneer dat verandert.

##### Algemeen
* Probleem melden in het menu Help stuurt een rapport van wat er fout ging, en wordt aangeboden bij de volgende start nadat Paperback onverwacht is gesloten.
* `Shift+=` in een tekstboek zegt hoe ver je door het hoofdstuk bent en hoeveel woorden er nog zijn.
* Afbeeldingen met een lege beschrijving in EPUB- en HTML-boeken tonen wanneer ze groot genoeg zijn om inhoud te zijn, zoals gescande brieven en figuren.
* Formules in links en tabelcellen kunnen worden genavigeerd naar.
* HTML-export behoudt blokquotes, figuren, definitielijsten, bijlagen, regeleinden, superscripts en subscripts.
* Op Windows zeggen schermlezers "link" op de links in een document terwijl je leest, en klikken op een link volgt het, evenals `Enter`.
* Een pagina-indeling voor PDF's die uit de volgorde worden gelezen, in het tabblad Documenten van Instellingen en voor één document in Beeld > Pagina-indeling: per kolom vindt de kolommen van waar de tekst zit in plaats van het document te volgen, en kan elke regel apart houden. Dit vervangt de instelling die regels apart hield. `pb --layout` doet hetzelfde.

##### iOS en Android
* Ga naar heeft een Tijd-modus voor audioboeken, met `Cmd+J` op een iPad-toetsenbord, en het afspeelscherm toont hoe ver je bent en hoe lang het boek loopt.
* Elk boek onthoud zijn navigatie-eenheid.
* Alles sluiten, in het menu Meer opties, sluit elk geopend document.
* Bladwijzers en notities, via een knop in de bovenbalk van de lezer: houd deze ingedrukt, of gebruik de acties van de schermlezer, om een notitie toe te voegen of de Bladwijzers-lijst te openen. Dit zijn dezelfde bladwijzers die het bureaublad bijhoudt, dus ze gaan mee in `.paperback`-bestanden, en de sneltoetsen van het bureaublad werken met een toetsenbord.
* Tikken op de voortgang onder de voorlezesbalk schakelt deze over naar die van het hoofdstuk: de naam, percentage en resterende woorden, of de tijdstippen in een audioboek.
* De pagina-instellinginstelling voor PDF's die buiten volgorde worden gelezen, staat in Instellingen, en in het menu Meer opties voor één PDF- of XPS-document.
* Android heeft een uitspraakwoordenboek, in Instellingen, en beide apps lezen hun regels nu precies zoals het bureaublad doet. Regels die op iOS worden opgeslagen, worden de eerste keer dat het opent overgedragen.

##### pb
* pb is twee tot vier keer sneller bij de meeste tekstindelingen, en converteert net zoveel documenten tegelijk als er processors zijn, of zoveel als `--jobs` aangeeft.
* `--braille-table` kiest de braillecode van een brailleboek, `--list-braille-tables` somt de codes op, en `--version` geeft aan welke pb het is.

#### Changed
* Settings is split into six tabs, one for each kind of setting.
* PDFs, big CHM references, and MOBI books open faster.
* The Windows installer asks about less: Paperback shows in Open with for every format it reads, and setup only offers to make it the default app for EPUB books and PDFs. The Start Menu shortcut is now on by default.
* The Windows installer opens in your Windows display language when Paperback is translated into it, and asks which language to use when it isn't.

#### Opgelost

##### Algemeen
* Leestekenshortcuts werken op elke toetsenborindeling, afgestemd op de plaats van de toets op een Amerikaans toetsenbord.
* Paperback loopt niet langer vast wanneer een sneltoets met `Shift` en een leesteken Instellingen opent, wanneer een bestand dat niet kan worden gelezen via de opdrachtregel wordt geopend, of wanneer OCR-resultaten, een bestand uit een ander exemplaar, of de slaaptimer binnenkomen terwijl er een dialoogvenster open is.
* Zeer diep geneste HTML- en XML-documenten veroorzaken niet langer crashes.
* Een configuratie die niet kan worden geladen, wordt behouden als `.bad`-bestand in plaats van te worden overschreven, en opslaan kan het niet langer half geschreven achterlaten.
* Bestand > Afsluiten slaat de grootte en geopende tabblad van het venster op en verwijdert het systeemvakpictogram.
* Paperback verborgen in het systeemvak houdt niet langer een processorcore bezet, en gesloten dialoogvensters blijven niet langer in het geheugen.
* Het openen van meerdere bestanden terwijl Paperback wordt uitgevoerd, opent al deze bestanden.
* De titel van het document wordt aangekondigd wanneer het wordt geopend zonder dat eerst een dialoogvenster wordt gesloten.
* Het hoofdstuknummer van een inhoudsopgave-item wordt met zijn titel aangekondigd.
* Op macOS en Linux loopt een document dat te lang is om tegelijk te laden, niet langer naar het einde en slaat dat op als de leespositie.
* Op macOS verplaatst afspelen zich naar het nieuwe standaarduitvoerapparaat, bijvoorbeeld wanneer een koptelefoon wordt losgekoppeld, in plaats van stil te vallen totdat Paperback opnieuw wordt gestart.

##### Documenten
* Pagina's die een tabel voor hun opmaak gebruiken, lezen als tekst, dus Zoeken, `Enter` en koppen werken erin.
* Woordenlijsten die hun nummering opnieuw starten, nummeren telkens hetzelfde, vanaf hun herstartwaar­de.
* OpenDocument-tabelrijen binnen koptabelrijen en rijgroepen worden niet meer verwijderd.
* Geneste lijsten in DTBook-boeken behouden hun niveaus.
* Beschadigde MOBI-bestanden laten het programma niet meer vastlopen.
* Een handpagina die naar een niet-geïnstalleerde pagina verwijst, geeft aan welke pagina.
* Tekstbestanden in een Centraal-Europese of andere nationale codetabel, en DOS-tekstbestanden, openen met de juiste tekens in plaats van symbolen in woorden.
* Een inhoudsopgave-item waarvan het anker binnen de titellijn valt, zoals na een initiaal, landt aan het begin van die regel, en de kop ervan leest als de regel is geschreven.
* Markdown-export schrijft niet langer lege vet- of schuinschriftmarkeringen.

##### iOS en Android
* iOS: voorlezen stopt niet langer na de eerste alinea op iOS 27.3.
* iOS: een gedownload boek sluiten houdt het gesloten.
* Android: links, afbeeldingen en tabellen worden niet langer verkeerd geplaatst na een emoji op dezelfde regel.
* Een openstaand document verwijderen uit Recente documenten sluit het, net als op Windows.
* iOS: VoiceOver biedt niet langer Verwijderen twee keer in Recente documenten aan, en Tekstgrootte en Alineapauze in Instellingen zijn elk één aanpasbaar besturingselement.

##### Linux
* De Linux-build werkt op Ubuntu 24.04 en andere systemen met dezelfde glibc.
* Een bestand dat naar een actieve kopie wordt verzonden, wordt meteen geopend.

### Versie 1.1

#### Toegevoegd

##### Algemeen
* Een Hongaarse vertaling en gebruikershandleiding.
* Een document via een link openen, op elk platform. `F5` downloadt het opnieuw.
* `F5` laadt het document opnieuw.
* `Ctrl+1` tot `Ctrl+9` springen naar je eerste negen geopende documenten.
* `Ctrl+Tab` en `Ctrl+Shift+Tab` schakelen documenten in op macOS en Linux.
* Het dialoogvenster Openen en Alle documenten openen elk document dat je kiest, elk in een eigen tabblad.
* Een afbeelding opslaan via het contextmenu.
* Bladwijzers en notities exporteren als tekst of HTML.
* Instellingen voor het logniveau, en voor of Zoeken zijn overeenkomst selecteert.
* De venstersneltoets kan een willekeurige toets zijn, ingesteld op het nieuwe tabblad Systeembreed van Toetsenbordsneltoetsen aanpassen.
* Kopiëren geeft aan hoeveel is gekopieerd, en de tekst blijft in het klembord nadat Paperback sluit.
* Elk menu-item heeft zijn eigen letter in elke taal.
* Een onleesbaar ZIP-bestand opent als een lijst met de documenten erin.

##### Nieuwe indelingen
* Word voor Windows 1 en 2, Word voor DOS, Word voor Mac 4 en 5, en de Unicode-edities van Word 6 en 95.
* PowerPoint 95.
* Gecomprimeerd FictionBook (`.fb2.zip`).
* DAISY 3-boeken die alleen een DTBook in een zip zijn, of alleen audio.

##### OCR
* OCR op Linux, via Tesseract.
* Huidige pagina herkennen (`Ctrl+Shift+R`) leest de pagina waarop je je bevindt opnieuw in, zelfs als deze al tekst bevat.
* `Enter` op een afbeelding leest de tekst ervan in.
* Herkende tekst volgt de indeling van de pagina en wordt onthouden, dus een gescand document wordt geopend met zijn tekst.
* Bulk-OCR kan pagina's met tekst opnieuw verwerken, leest meerdere pagina's tegelijk in en stopt wanneer je het document sluit.

##### Audioboeken
* Snelheden tot 4x overal, onthouden tussen sessies.
* Volumeregelaars.

##### PDF-documenten
* Een nieuwe PDF-engine: sneller, gebruikt elke CPU-kern en heeft geen pdfium-bibliotheek nodig.
* Koppen gevonden in niet-getagde pagina's en betere titels.
* Een instelling om herhaalde kop- en voetteksten te behouden.

##### Overige documenten
* Word: genummerde lijsten en lijsten met opsommingstekens, voetnoten, eindnoten, opmerkingen, alt-tekst voor afbeeldingen, lijstnavigatie en Word's eigen pagina's.
* OpenDocument: voetnoten en opmerkingen na de tekst.
* Titels en auteurs uit de metagegevens van het document in Word, PowerPoint, OpenDocument, RTF, Markdown en reStructuredText.
* Stripboeken: titel, writer, paginatypen en bladwijzers uit ComicInfo.xml.
* FB2: koppen, een inhoudsopgave en aparte verseregels.
* Afbeeldingen in MOBI, KF8 en gecomprimeerde DAISY-boeken kunnen worden opgeslagen en met OCR gelezen.
* Dollar-gescheiden wiskunde in Markdown.
* Sphinx-richtlijnen in reStructuredText.
* Afbeeldingen zonder beschrijving worden weergegeven als [Afbeelding].

##### iOS en Android
* Een taalrij in Instellingen.
* Documentinformatie toont je voortgang en, voor een audioboek, het aantal bestanden en de totale tijdsduur.
* Tekstmodus wordt onthouden.
* Doorlezen na Zoeken.
* iOS: tekstmodus opnieuw gebouwd voor VoiceOver. Alles lezen loopt door het hele boek, de rotoronderdelen bereiken alles ervan, lijsten en tabellen zijn echte lijsten en tabellen, drievinger-veegbewegingen slaan pagina's om, en de drievinger-tap geeft de pagina en het percentage.
* iOS: een stem, snelheid en toonhoogte per boek, via Spraak voor dit boek.
* iOS: met wachtwoord beveiligde documenten.
* iOS: gecomprimeerde DAISY-boeken en MP3-audioboeken delen met Paperback.
* iOS: de slaaptimer stopt audioboeken.
* iOS: Slowaaks en Oekraïens.
* Android: snelheid- en toonhoogtewijzigingen gelden voor de alinea die wordt voorgelezen en werken met de systeemstandaard spraakengine.
* Android: draait op x86_64-apparaten.

##### macOS
* Een universele app, native op Intel en Apple silicon.
* Het commando pb is opgenomen in de app.

##### pb
* Converteren per pagina, een hele map, een bestandslijst (`--files-from`), of een link.

#### Changed
* Het menu balk is georganiseerd in acht menu's.
* De statusbalk zegt "Voortgang" in plaats van "Lezen".
* Menuopdrachten melden wat ze deden, in plaats van overstelmd te worden terwijl het menu sluit.
* Updates sluiten Paperback normaal af en brengen het terug naar de voorgrond.
* Grote tekstbestanden openen met een fractie van het geheugen, en de limiet van 4 GB is verwijderd.
* MOBI-, Word- en HTML-conversie, Alles zoeken en Alle documenten zoeken zijn sneller.
* Het Windows-uitvoerbare bestand is 3 MB kleiner.

#### Opgelost

##### Algemeen
* Leestekencombinaties op toetsenbordindelingen die Shift vereisen; Sneltoetsen markeert combinaties die je indeling niet kan typen.
* Focus keert terug naar het document na `Win+D`.
* Crashes bij openen van bladwijzers voor een nieuw document, in Alles zoeken, en op sommige beschadigde MOBI-bestanden.
* Regex Zoeken selecteert de gehele overeenkomst.
* De statusbalk van een audioboek wisselt niet meer tussen audio- en tekstvoortgang.
* Het woordenaantal bevat tekst die met OCR is gelezen.
* Gescande pagina's melden hun eigen afbeelding niet meer.
* De installatieoptie PATH.
* Linux-updates vinden hun downloads, en een AppImage wordt als AppImage bijgewerkt.
* De opmerkingregel in Word- en OpenDocument-bestanden is vertaald.

##### Documenten
* Windows Write-bestanden die als binair geopend zijn.
* PDF: tekst herhaald bij pagina-einden in getagde PDF's, tweede kolommen eerst gelezen, verloren spaties en afbreekstreepjes aan regeleindes, tekst in Type 3-lettertypen, en inhoudspunten in voetnotelijsten.
* RTF: losse CR-regeleindes, streepje-lijsten met opsommingstekens, tekst voor de eerste alinea, tekst met accenten en CJK-tekens, tekst verloren na een ontsnapt backslash, en RTF opgeslagen als `.doc`.
* Word- en PowerPoint-bestanden met beschadigde containers die Word nog opent.
* Word-tekst in bijgehouden wijzigingen, velden en tabelcellen.
* PowerPoint-links, dia's zonder tekst, en emoji.
* `<` en `&` in Word-, PowerPoint- en OpenDocument-tabelcellen.
* Met wachtwoord beveiligde OpenDocument-bestanden van huidige LibreOffice.
* CHM-bestanden in hun codetabel, en HTML- en DAISY-bestanden in hun opgegeven codering.
* Gecomprimeerde DAISY-boeken waarvan verwijzingen de verkeerde hoofdlettergebruik gebruiken, en DAISY 2.02-boeken die alleen de eerste zin van een sectie lezen.
* Handmatige pagina's die omleiden met `.so`.
* Markdown-frontmatter gelezen als tekst.

##### macOS
* Navigatie naar regelbegin, toetsenbordactivering en kopieermeldingen.
* De contextmenuopdracht van VoiceOver opent het eigen menu van Paperback.
* Menusneltoetsen worden niet meer medegedeeld over wat ze doen.

##### iOS en Android
* iOS: app wordt niet langer afgebroken bij het herstellen van grote boeken.
* iOS: start opnieuw op het tabblad dat je aan het lezen was, het sluiten van een tabblad leest het vorige boek niet meer voor, en recente documenten behouden hun volgorde.
* iOS: audioboeken worden niet langer bij elke start opnieuw uitgepakt.
* iOS: uitspraakwoordenboek regex-regels ondersteunen `\1`.
* Android: voorlezen van met wachtwoord beveiligde documenten.
* Android: Vorige aan de bovenkant leest de eerste alinea niet langer opnieuw voor, en tekstmodus schuift niet langer mee.
* Android: minder batterijgebruik bij het lezen en bij pauze.

### Versie 1.0

1.0 is de eerste release op alle vijf platforms: Windows, macOS, Linux, iOS en Android, met de iOS- en Android-apps in de App Store en Google Play.

#### Toegevoegd

##### Algemeen
* Linux-ondersteuning als AppImage of tar.gz, met desktopintegratie zodat documenten van je bestandsbeheerder openen.
* Markeer het begin van een selectie met `Alt+F9`, kopieer alles van daar tot waar je bent met `Alt+F10`, en ga terug naar de markering met `Alt+Shift+F9`, voor het kopiëren van een lang stuk tekst zonder ermee te shift-pijlen. Alle drie zijn te vinden onder Extra > Selecteren en kopiëren.
* De sneltoets `=` meldt nu de pagina en het percentage, bijvoorbeeld "15%, pagina 30", en werkt voor documenten zonder pagina's zoals voorheen.
* Het over-venster toont nu de licentie van Paperback en elke vertaler.
* Een Oekraïense vertaling.

##### Nieuwe indelingen
* Comicarchiva (`.cbz`).
* M4B-audioboeken, gesplitst in hun hoofdstukken.
* Handboekpagina's, zowel `man` als BSD `mdoc`, gecomprimeerd of niet.
* MP3-audioboeken, gesplitst in hoofdstukken wanneer het bestand die bevat.
* reStructuredText-documenten.
* Windows Write (`.wri`)-bestanden.
* WinHelp (`.hlp`)-bestanden.
* Word 6- en Word 95-documenten.

##### OCR
* Gescande PDF-pagina's kunnen nu worden herkend met de OCR ingebouwd in Windows en macOS. Druk op `Enter` op een gescande pagina om deze te herkennen, of gebruik Bulk-OCR (`Ctrl+Shift+O`) voor een reeks pagina's.

##### Navigatie
* MathML-formules in EPUB en HTML worden weergegeven als AsciiMath met behulp van MathCAT. Gebruik `M` of `Shift+M` om formules te navigeren, en `Enter` of `Space` om het originele MathML in Formuleweergave te openen.
* Een knop Alles zoeken in het zoekdialoogvenster, waarin elke regel met een overeenkomst staat vermeld, zodat je rechtstreeks naar de gewenste regel kunt springen.
* Weergaven Tabellen, Lijsten en Pagina's in de elementenlijst (`F7`).
* Ga naar regel, Ga naar pagina en Ga naar percentage accepteren nu `+n` en `-n` om relatief ten opzichte van je huidige positie te bewegen.
* EPUB-, MOBI- en CHM-boeken zonder eigen koppen krijgen nu kopnavigatie van hun inhoudsopgave.
* KF8-boeken (AZW3) ondersteunen nu sectienavigatie.
* EPUB-pagina's die alleen een afbeelding bevatten, tonen nu een regel ervoor, zodat je erop kunt landen in plaats van erlangs te springen.

##### Audioboeken
* Afspeelsnelheidsregelaars, van half tempo tot drie keer zo snel. Gebruik `Ctrl+Shift+.` en `Ctrl+Shift+,`, of het menu Extra.
* Bladwijzers en notities in audioboeken onthouden nu het exacte tijdstip waarop je ze hebt ingesteld.
* Volgende en vorige positie (`Alt+Left` en `Alt+Right`) werken nu in audioboeken.
* Voortgang door een audioboek wordt nu gemeten aan de hand van de opname, dus Ga naar percentage en de statusbalk komen overeen met hoe ver je er werkelijk in bent.

##### Recente documenten
* Een item Recente documenten wissen in het submenu Recente documenten.

##### PDF-documenten
* Een instelling om elke regel van een PDF afzonderlijk te houden, in plaats van ze samen te voegen in alinea's.
* Afbeeldingen en figuren in PDF's worden nu gemeld.
* PDF's die leesstructuur bevatten maar hun afbeeldingen niet labelen, melden nu die afbeeldingen, in plaats van ze helemaal uit het document weg te laten.

##### Webweergave
* Elk document kan nu in de webweergave worden geopend, niet alleen EPUB, HTML en Markdown.

##### Leesbaarheid
* Koppen worden nu in een grootte weergegeven die overeenkomt met hun niveau, en afbeeldingen en tabellen worden gescheiden van de omringende tekst.

##### pb
* `pb --list-formats` somt elk formaat op dat pb kan lezen.
* pb meldt nu welk bestand het niet kon lezen en waarom.

#### Opgelost

##### Algemeen
* Een boek dat bij het starten wordt heropend, leest nu meteen voor, in plaats van stil te blijven tot het werd gesloten en opnieuw geopend.
* Een document waarvan het bestand weg is, kan nu uit Alle documenten worden verwijderd, in plaats van in de lijst te blijven staan hoe vaak je ook bevestigt.
* Een crash bij het sluiten van Paperback is verholpen.
* Paperback sluit het venster nu meteen, in plaats van het op het scherm te laten staan terwijl het opslaat.
* Grote boeken met weinig opmaak openen nu in ongeveer half de tijd.
* Berichten uit een menu, zoals "Dit document heeft geen audio", worden niet langer afgekapt door de schermlezer voordat je ze hoort.
* Een document openen schakelt Laatst gesloten heropenen niet langer in wanneer er niets heropend kan worden.
* Paperback probeert niet langer steeds opnieuw documenten uit je recente lijst die weg zijn, en beperkt hoeveel recente documenten het opslaat.
* Het oude INI-instellingenbestand wordt nu verwijderd zodra het naar het nieuwe formaat is verplaatst.
* De titels van de dialogen Lettertype en Kleur, en het menu Exporteren als in het Vietnamees, zijn nu vertaald.
* Bij een update komt het heropgestarte venster nu naar voren, in plaats van achter al de andere vensters in Alt+Tab te blijven.
* Automatische terugloop is nu direct van toepassing op grote documenten, in plaats van het hele document opnieuw te laden.

##### Navigatie
* `Alt+Left` gaat nu terug naar waar je vandaan bent gesprongen, in plaats van naar een ouder moment.
* Bladwijzergeluiden worden nu alleen afgespeeld als je over een bladwijzer beweegt, niet wanneer je op de regel belandt waar die zich bevindt.
* Het sluiten van de inhoudsopgave, de elementenlijst en de Ga naar-dialogen voert je nu rechtstreeks naar de regel waar je belandt, in plaats van dat je het venster opnieuw door de schermlezer moet laten voorlezen.
* Ga naar regel, Ga naar pagina en Ga naar percentage weigeren nu nummers buiten het document, in plaats van stil ergens anders heen te gaan.
* NVDA snijdt de melding niet meer af wanneer een document geen pagina's heeft.
* OK indrukken in de inhoudsopgave zonder te bewegen gaat nu naar de vermelding die al was geselecteerd.
* De inhoudsopgave, de elementenlijst en de bladwijzerlijst vertragen of bevriezen niet langer op boeken met duizenden vermeldingen.
* Omhoog en omlaag pijlen onthouden nu hun kolom per document, in plaats van die over te nemen wanneer je van tabblad wisselt.

##### Audioboeken
* Audioweergave gebruikt nu `Control+Space` op macOS, omdat `Command+Space` van Spotlight is.

##### PDF-documenten
* PDFs die uit Apple Pages zijn geëxporteerd, worden niet langer als platte tekst gelezen zonder de koppen en lijsten waarmee ze zijn geschreven.
* PDF-alinea's en -koppen splitsen niet langer bij elke regel, en woorden splitsen niet langer uit elkaar bij spaties.
* Genummerde PDF-koppen lopen niet langer samen tot één kop.
* PDFs waarvan de structuurboom tot geen tekst leidt, worden niet langer leeg geopend.
* Regels in een monospacelettertype, zoals code, worden niet langer samengevoegd tot alinea's.
* Kop- en voetteksten worden niet langer op elke pagina van niet-gelabelde PDFs voorgelezen.
* PDFs die hun kop- en voetteksten als gewone tekst labelen, herhalen de titel en het paginanummer niet langer tussen twee alinea's op elke pagina.
* PDFs tonen nu hun echte titel in plaats van hun bestandsnaam.

##### MOBI/AZW3-boeken
* Grote MOBI-boeken komen niet meer zonder geheugen te zitten en worden niet meer afgekapt na 20 MB.
* MOBI- en AZW3-boeken openen nu veel sneller.
* MOBI-boeken verliezen hun hoofdstuklijst niet meer.
* Vervormd tekstprobleem verholpen waar MOBI-boeken van het ene record naar het volgende gaan.

##### Webweergave
* De webweergave laadt niet langer het gehele gigantische boek tegelijk.
* De webweergave toont nu documenten geheel wanneer de lezer ze geheel toont, in plaats van slechts een deel ervan.

##### Overige indelingen
* FictionBook-boeken (.fb2) geschreven in windows-1251, waarvan er de meeste zijn, openen nu in plaats van helemaal niet te kunnen worden gelezen.
* FictionBook-boeken die een naamruimte of HTML-entiteit gebruiken die ze nooit hebben gedeclareerd, openen nu in plaats van als beschadigd te worden geweigerd.
* Boeken in verouderde coderingen openen nu veel sneller.
* Sommige Chinese tekstbestanden die als verwarde tekst openden, zijn gecorrigeerd.
* Met wachtwoord beveiligde OpenDocument-bestanden vragen nu naar hun wachtwoord, in plaats van als beschadigd te worden gemeld.
* Met wachtwoord beveiligde klassieke PowerPoint-bestanden openen nu, en klassieke PowerPoint-dia's verliezen hun tekst niet meer.
* Platte tekstbestanden opgeslagen met een `.rtf`-extensie openen nu als tekst, in plaats van met een fout te mislukken.
* RTF-controlwoorden verschijnen nu niet meer als tekst.

#### iOS en Android

De iOS- en Android-apps openen elk formaat dat de desktopversie ondersteunt en bevatten:

* Voorlezen, met keuze van stem, snelheid en toonhoogte; een spraaksnelheidsregeling direct op de leesbalk; en een optionele pauze tussen alinea's.
* Afspelen van DAISY-, M4B- en MP3-audioboeken, die op de achtergrond en vanaf het vergrendelingsscherm doorgaan.
* Navigatie via koppen, pagina's, links, tabellen, lijsten en meer vanaf de leesbalk, plus de inhoudsopgave en Zoeken.
* Een slaaptimer, woordenaantal en documentexport, plus een uitspraakwoordenboek op iOS. Op iOS verloopt export via het deelmenu, zodat een boek naar een andere app of naar Bestanden kan gaan, in een ander formaat of precies zoals het is.
* Tekstgrootte, afstand en opties voor hoog contrast.
* Toetsenbordsneltoetsen die overeenkomen met de desktopversie.

### Versie 0.9.2
* Audioboeken laten je schermlezer niet langer een reeks spaties voorlezen wanneer je de tekstveld focust.
* Audioboeken noemen nu de bestandsnaam terwijl je er met sectie doorheen stapt.
* Audioboeken melden nu hun werkelijke tijdsduur, in plaats van te beweren dat elk bestand erin 24 uur duurt.
* Het sluiten van Webweergave met Escape geeft niet langer een debug-waarschuwing nadat je een link erin hebt gevolgd.
* Kopiëren na Alles selecteren geeft je nu het hele document, in plaats van alleen het deel dat momenteel is geladen.
* Zoeken gaat nu direct naar de regel die het heeft gevonden, in plaats van je door de schermlezer de window opnieuw te laten voorlezen terwijl de focus terugkeert naar het boek.
* Vaste EPUB's die een zwervend ZIP64-blok bevatten weigerden te openen met "Ongeldige lokale bestandskop".
* Vaste lange documenten liepen terug naar hun begin terwijl een schermlezer er continu doorheen las.
* Links in de Webweergave brengen je nu naar de sectie waarop ze wijzen, in plaats van te mislukken met "Bestand niet gevonden".
* De automatische aankondiging "Document opnieuw geladen" onderbreekt je schermlezer niet langer halverwege een zin, maar wacht tot het klaar is met wat het zei.
* Het tabblad Algemeen van het dialoogvenster Instellingen tabelt nu door zijn opties in de volgorde waarin ze op het scherm verschijnen, met het updatekanaal direct na de optie controleren op updates.
* Windows toont nu altijd "Paperback" in het menu Openen met, in plaats van de volledige slogan van het programma.
* Woordenaantal en Documentinformatie tonen nu hoeveel bestanden een audioboek bevat en hoe lang het in totaal duurt.

### Versie 0.9.1
* Bladwijzer- en notitiegeluiden worden nu afgespeeld op macOS.
* DAISY-boeken spelen hun audio nu af op macOS, in plaats van deze in stilte te openen en te volgen.
* Krullende aanhalingstekens, em-dashes en soortgelijke tekens verdwijnen niet meer uit RTF-documenten, waarbij de omringende woorden aan elkaar kwamen te zitten.
* RTF-afbeeldingen lekken hun ruwe gegevens niet meer als vervormd tekst in het document.
* Het submenu Recente documenten houdt verouderde vermeldingen niet langer aan totdat iets anders dit opnieuw opbouwt.
* Toetsenbordsneltoetsen zijn terug in elke vertaling, dus de menu's van het Russisch hebben weer toetsenbordtoegang.
* Grote CHM-documenten openen nu tot zeven keer sneller.
* Geopende documenten zijn nu geregistreerd bij Windows, dus ze verschijnen in de taakbalktakenlijst en de recente lijst van het startmenu.
* Instellingen heeft de naam van Opties gekregen, wat aansluit bij de mobiele apps en, op macOS, de platformconventie.
* Paperback onthoudt nu zijn vensterstand, grootte en gemaximaliseerde status tussen aanvangen.
* Meervoudsvormen zijn nu vertaald, dus berichten die dingen tellen, lezen correct in talen die meer dan één vorm nodig hebben.
* Het selecteren van het ncc.html-bestand van een DAISY-boek opent nu het volledige audioboek in plaats van alleen de tekst.
* De actienamen in het dialoogvenster Toetsenbordsneltoetsen aanpassen kunnen nu worden vertaald.
* De documenttitel staat nu eerst in de titelbalk, dus geopende boeken kunnen in de taakbalk en Alt+Tab uit elkaar worden gehouden.
* Het dialoogvenster voor updates is nu vertaald.

### Versie 0.9.0

#### Toegevoegd

##### Algemeen
* Een terminalprogramma, genaamd pb, om snel elk ondersteund formaat van Paperback naar HTML, Markdown of platte tekst te converteren.
* Een optie om documenten te herladen die door andere programma's op schijf zijn gewijzigd.
* Een optie Bron weergeven om de bron van een document in een nieuw tabblad te openen, handig bijvoorbeeld voor het bewerken van Markdown.
* Documenttekst is nu gepagineerd, wat betekent dat je boeken met tientallen miljoenen woorden nu in slechts enkele seconden kunt laden. Meld alstublieft eventuele rariteiten die je hiermee tegenkomt.

##### Platformondersteuning
* ARM64 Windows-ondersteuning!
* Native macOS-ondersteuning!
* Een schermvullende modus in-/uitschakelen.

##### All Documents Dialog
* Een knop Terugvinden om ontbrekende boeken terug te vinden die net van locatie zijn veranderd.
* Een statusfilter en statusbalk, zodat je op documentstatus kunt filteren en ziet hoeveel documenten worden weergegeven en geselecteerd.
* De sneltoets `Ctrl+Shift+A` om alle documenten te deselecteren.

##### Opties en Leesbaarheid
* Een leesbaarheid-tabblad, met de volgende opties:
    * Automatische terugloop (verplaatst uit Algemeen);
    * Tabellen in de tekst weergeven (nieuw in deze release, zie hieronder);
    * Lettertype;
    * Achtergrondkleur;
    * Regelafstand;
    * Alinea-afstand;
    * Tekenafstand;
    * Tekstuitlijning.
* Een menuopdracht Automatische terugloop en een bijbehorende venstersneltoets.
* Een schakelaar om te bepalen hoe je tabellen wilt weergeven, en hoe tabellen op eenduidige manier worden weergegeven in documenten.

##### Navigatie
* Ondersteuning voor navigatie per container.
* Een optie om de cursor automatisch naar het begin van de regel te verplaatsen bij navigatie tussen regels, vergelijkbaar met de bladermodus in schermlezers.
* De toetsenbordsneltoets `=` om je huidige percentage in een document melden.

##### Bladwijzers
* Tijdelijke bladwijzers: je kunt er één per document hebben, en ze blijven behouden. Gebruik schuine streep om er één in te stellen en backslash om ernaar te springen.

##### Woordenaantal
* Geschatte leestijd in het dialoogvenster Woordenaantal, en de mogelijkheid om je leessnelheid in te stellen zodat deze meting werkelijk nuttig is.
* Als er een selectie actief is wanneer je het dialoogvenster Woordenaantal opent, wordt nu weergegeven hoeveel woorden je hebt geselecteerd.

##### Toetsenbordsneltoetsen
* De mogelijkheid om elke toetsenbordsneltoets in de applicatie aan te passen via een eenvoudig dialoogvenster.
* Een configureerbare toetsenbordsneltoets om Paperback uit het systeemvak terug te herstellen.

##### Talen
* Nederlands, Fins en Pools.

##### Exporteren
* Het menu-item Exporteren is uitgevouwen zodat je kunt exporteren naar HTML en Markdown, naast platte tekst.

##### Updater
* Een knop Annuleren in het dialoogvenster voor de update die bezig is.
* Het updateprogramma valideert nu dat het gedownloade bestand niet is gewijzigd.

##### Webweergave
* De webweergave wordt nu geopend op je huidige leespositie.

##### DAISY-boeken
* Ondersteuning voor DAISY 2.0-boeken.
* Ondersteuning voor DAISY 2.02-audioweergave.

##### Audioboeken
* De mogelijkheid om audioboeken af te spelen, met ondersteuning voor zowel DAISY-audio (inclusief DAISY-audio + tekst) als gecomprimeerde audiobestanden.
* Toetsenbordsneltoetsen en menu-items om audio af te spelen/pauze in te stellen, vooruit- en terugspoelen, en de audiospoelstap aan te passen.
* Opties om de leesbalk met audioweergave te synchroniseren, de audiospoelstap in te stellen en te bepalen of vooruitspoelen voorbij het einde van een hoofdstuk naar het volgende doorgaat.

##### CHM-documenten
* Ondersteuning voor lijsten, lijstitems, figuren en afbeeldingen.

##### PowerPoint
* PowerPoint-documenten ondersteunen nu tabellen.

#### Opgelost

##### Algemeen
* Documenten die in verouderde CJK-coderingen zijn gecodeerd, zoals GBK, Big5 en Shift_JIS, worden nu goed weergegeven in plaats van als een hoop mojibake.
* "Laatst gesloten heropenen" probeert niet langer de meegeleverde handleiding opnieuw te openen.
* Je geselecteerde tabblad krijgt na het herstarten van Paperback niet langer geen goede focus.
* Paperbacks verwerking van bestanden op Windows-netwerkschijven: klik op bestandslocatie openen focust het bestand nu correct op de netwerkopslag, en de paden bevatten geen vreemde tekens meer.
* .paperback-bestanden worden niet langer geforceerd geladen bij documentherstel; in plaats daarvan wordt je om bevestiging gevraagd wanneer er een wordt gevonden.
* Open containing folder focust het gegeven bestand nu in verkenner.
* Het openen van de handleiding respecteert nu je geselecteerde taal.
* De gebruikersinterface van Paperback schaalt nu correct op high-DPI-schermen.
* Het menu wordt nu correct bijgewerkt en de focus verplaatst zich naar het tekstbesturingselement wanneer je hulp opent in Paperback.
* Overgestapt op een veel veiliger IPC-methode in Windows.
* De titel van het actieve document wordt nu voorgelezen wanneer je tussen tabbladen schakelt.
* Geheugengebruik op grote documenten verlaagd door de grootte van de interne per-teken indexdatums te halveren.

##### Dialog Alle documenten
* Escape sluit de dialoogvensters Documentinformatie en Alle documenten niet.
* De titelbalk wordt niet bijgewerkt nadat je een document uit het dialoogvenster Alle documenten sluit.
* Handleiding.html wordt niet langer aan je lijst Alle documenten toegevoegd wanneer je deze opent via Shift+F1.
* Het verwijderen van documenten uit het dialoogvenster Recente documenten sluit nu ook hun actieve tabblad.
* Je zoekfilter blijft nu behouden nadat je een document verwijdert.

##### Navigatie
* Paginavigatie meldt in enkele situaties onjuiste regeltext.
* Ga naar regel, Ga naar pagina en Ga naar percentage plaatsen je cursor op de verkeerde positie in grote documenten.
* Zoeken en Volgende zoeken respecteren het geopende documentvenster niet in grote documenten.

##### Bladwijzers
* Bladwijzer- en notitiegeluiden moeten nu correct uitsluitend afgespeeld worden wanneer je over een woord navigeert dat er een bevat.

##### Leesbaarheid
* Automatische terugloop inschakelen brengt je naar het begin van je document.

##### Webweergave
* Het dialoogvenster Webweergave kan niet worden vergroot en verschijnt in een erg kleine begingrootte.
* Afbeeldingen moeten nu correct worden weergegeven in de ingesloten webweergave.

##### Updater
* Het updater toont nu correct de inhoud van markdown code tags in releaseopmerkingen.

##### DAISY-boeken
* DAISY-boeken met onjuiste informatie in de statusbalk.
* DAISY-boeken laden met foutieve coderingsdeclaraties.

##### RTF-documenten
* RTF-documenten verwerken met niet-Latijnse tekens.
* RTF `\pict` groepen zodat ingebedde afbeeldingsgegevens niet langer in de documenttekst terechtkomen.

##### Mobi/AZW3-boeken
* Filepos-ankers in Mobi-boeken die HTML-tags splitsen en rommel in de boeketekst plaatsen.
* Links in klassieke Mobi-boeken.
* Sterk verbeterd parseren van AZW3.

##### Word-documenten
* Word-documenten met landinstellingsspecifieke stijlnamen geven hun koppen niet correct weer.

##### HTML/XHTML-documenten
* `dl`-, `dt`- en `dd`-elementen produceren geen regelafbrekingen in XHTML-documenten.

##### PDF-documenten
* Paperback valt terug op gewone tekstextractie voor onjuist gelabelde PDF's.
* PDF-documenten met besturingstekens in hun titels en/of bladwijzers crashen Paperback niet langer bij het openen.

### Version 0.8.5
* Paginaondersteuning toegevoegd voor EPUB-boeken.
* Ondersteuning toegevoegd voor versleutelde Microsoft Office-documenten. Momenteel worden klassiek Word, modern Word en modern PowerPoint ondersteund, met klassiek PowerPoint gepland voor de toekomst.
* Ondersteuning toegevoegd voor klassieke Microsoft Word-documenten!
* Ondersteuning toegevoegd voor klassieke PowerPoint-presentaties!
* Ondersteuning toegevoegd voor MOBI- en AZW3-boeken!
* Ondersteuning toegevoegd voor gemarkeerde PDF-bestanden!
* Sneltoets Ctrl+Q toegevoegd om de applicatie af te sluiten.
* Ondersteuning toegevoegd voor gecomprimeerde boeken van Bookshare (zowel DAISY als Word)!
* Alt-tekst voor ingesloten afbeeldingen wordt nu correct weergegeven.
* CHM-documenten ondersteunen nu correct navigatie via interne links.
* Ga naar pagina werkt niet meer verkeerd (was 1 pagina verschoven).
* Escape-toets werkt nu correct om het dialoogvenster Openen te sluiten.
* Lezercontextmenu verschijnt nu bij rechtsklik of de toets Toepassingen.
* Fout opgelost waarbij soms het verkeerde document focus kreeg bij het openen van documenten via de terminal.
* PDF-bestanden met alleen afbeeldingen worden opnieuw gedetecteerd en er wordt je op attent gemaakt.
* Het is nu mogelijk om afbeeldingen en figuren te navigeren met g/Shift+G en f/Shift+F.
* Paperback respecteert nu jouw systeembreed donkermodus-instelling.
* DAISY XML-ondersteuning verwijderd, omdat het niet meer nodig is.
* Teruggekeerd naar native Win32-navigatie op eerste letter in de inhoudsopgaveboom.
* Het foutdialoogvenster toont nu meer gedetailleerde foutberichten.
* Webweergave wordt nu veel sneller en soepeler geopend.

### Version 0.8.2
* Paginaondersteuning toegevoegd aan RTF-documenten!
* Bug opgelost waarbij het openen van de webweergave in EPUB's met externe links deze automatisch zou activeren.
* Bug opgelost waarbij de RTF-verwerker in zeldzame gevallen geen spatie tussen woorden zou plaatsen.
* Alinea's opgelost die in sommige PDF-documenten in meerdere korte regels werden gesplitst.
* PDF-documenten hebben nu basisondersteuning voor link- en kopnavigatie!
* RTF-tabs en regelafbrekingen worden nu precies weergegeven zoals ze in het document voorkomen.
* Teruggekeerd naar de beproefde pdfium-bibliotheek voor het verwerken van PDF's, waardoor PDF-weergave weer veel betrouwbaarder is.

### Versie 0.8.1
* Ctrl+Shift+T toegevoegd om het laatst gesloten document te heropenen.
* Het dialoogvenster Alle documenten ondersteunt nu het selecteren van meerdere documenten om tegelijk te openen.
* Een paar bugs in de RTF-verwerker opgelost.
* Bestandspaden met niet-ASCII-tekens (zoals Bosnisch š, č, ć, ž) die beschadigd raakten bij het openen van een bestand via een tweede Paperback-instantie, opgelost.
* PDF-tekst die in de verkeerde volgorde werd gelezen en onjuiste afstanden rond gekapitaliseerde woorden, opgelost.
* Traag laden van documenten bij het openen van grote bestanden, opgelost.
* Lokalisatie van de knppen Ja/Nee in bevestigingsdialogen, opgelost.

### Versie 0.8.0
* Japanse, vereenvoudigd Chinees en Vietnamese vertalingen toegevoegd!
* Automatische updater toegevoegd die je huidige geïnstalleerde versie van Paperback vervangt in plaats van alleen de nieuwe versie te downloaden!
* Optionaal geluidsfeedback toegevoegd voor het bereiken van een bladwijzer of notitie, dank aan Andre Louis voor de geluiden!
* RTF-documentondersteuning toegevoegd!
* Ondersteuning voor DAISY XML-documenten toegevoegd.
* Ondersteuning voor bestanden in Flat Open Document Text-indeling toegevoegd!
* Ondersteuning voor Flat Open Document-presentaties toegevoegd!
* Ondersteuning voor scheidingen met s en shift+s toegevoegd.
* Elke beweging van meer dan 300 tekens voegt nu automatisch toe aan je navigatiegeschiedenis.
* Paperback's venster herstellen vanuit het systeemvak gerepareerd.
* Markdown-documenten die onbewerkte tekst tonen in plaats van weergegeven HTML in Webweergave gerepareerd.
* Tabellen die niet correct weergegeven werden in Markdown-bestanden gerepareerd.
* Afbeeldingsbestanden PDF geven nu een waarschuwing wanneer je er een probeert te laden.
* Versieinformatie correct ingebed in het Paperback-uitvoerbare bestand.
* Optiesdialoogvenster in tabbladen gesplitst voor gemakkelijker gebruik en navigatie.
* Overgeschakeld naar Hayro voor het verwerken van PDF's, wat leidt tot meer betrouwbaarheid, snelheid en minder dll's.
* Gehele app herschreven in Rust. De nieuwe codebasis is veiliger, laadt documenten sneller en is gemakkelijker te onderhouden en uit te breiden.
* Het contextmenu van het tekstbedienelement bevat nu lezerspecifieke acties in plaats van algemene items zoals knippen en plakken.

### Versie 0.7.0
* Tabelondersteuning toegevoegd voor op HTML en XHTML gebaseerde documenten! Navigeer tussen tabellen met T en Shift+T, en druk Enter om er een in een webweergave te bekijken.
* Een basale webrenderfunctie toegevoegd! Druk Ctrl+Shift+V om het huidige gedeelte van je document in een webgebaseerde renderer te openen, handig voor inhoud zoals complexe opmaak of codevoorbeelden.
* Een Russische vertaling toegevoegd, bedankt Ruslan Gulmagomedov!
* Een knop Alles wissen toegevoegd aan het dialoogvenster Alle documenten.
* De updatecontrole toont nu releaseopmerkingen wanneer een nieuwe versie beschikbaar is.
* Herstellen van het venster vanuit het systeemvak hersteld.
* Ja/Nee-knopvertalingen in bevestigingsdialoogvensters hersteld.
* Laden van configuraties bij het uitvoeren als beheerder hersteld.
* Opmerkingenverwerking in XML- en HTML-documenten hersteld.
* Tabelofcontentsparsering in EPUB 2-boeken hersteld.
* Navigeren naar het volgende item met dezelfde letter in de inhoudsopgave hersteld.
* Zoekvenstersluiting via de volgende/vorige-knoppen hersteld.
* EPUB-toc werpt je af en toe naar het verkeerde item hersteld.
* Verschillende witruimteverwerkingsproblemen in XML-, HTML- en pre-tags hersteld.
* Off-by-one-fout in linknavigatie hersteld.
* Sommige boeken met volgende witruimte op hun regels hersteld.
* Verschillende parserproblemen hersteld.
* Bladwijzer-gerelateerde menu-items evenals de elementenlijst zijn nu correct uitgeschakeld wanneer geen document is geopend.
* Lijstverwerking in verschillende documentindelingen verbeterd.
* De vertaalworkflow voor bijdragers verbeterd.
* Veel interne herstructureringen, waarbij het merendeel van de bedrijfslogica van de applicatie van C++ naar Rust is verplaatst voor verbeterde prestaties en onderhoudsbaarheid.

### Versie 0.6.1
* Ondersteuning voor met wachtwoord beveiligde PDF-bestanden toegevoegd!
* Basale functie om naar vorige/volgende positie te gaan toegevoegd. Wanneer je Enter indruk op een interne link en dit verplaatst je cursor, wordt deze positie nu onthouden en kun je er met Alt+Left/Right naar navigeren.
* Elementenlijst toegevoegd! Deze toont momenteel alleen een boom van alle koppen in je document of een lijst met links, maar er zijn plannen om dit in de toekomst uit te breiden.
* Optie toegevoegd om Paperback standaard gemaximaliseerd te starten.
* Links in sommige EPUB-documenten werken nu correct.
* EPUB-inhoudsopgaven met relatieve paden worden nu correct verwerkt.
* Sommige EPUB-documenten geven nu een titel of auteur weer.
* Titels van sommige EPUB-hoofdstukken worden nu correct weergegeven in het dialoogvenster Inhoudsopgave.
* Je kunt nu de spatiebalk gebruiken om de knappen OK/Annuleren in het dialoogvenster Inhoudsopgave te activeren.
* Verwerking van koppen in Word-documenten verbeterd.
* Je krijgt nu gesproken feedback wanneer de lijst met recente documenten leeg is en je het dialoogvenster wilt openen.

### Versie 0.6.0
* Aan het optiedialog is een nieuwe optie toegevoegd om het Ga-menu in een veel compactere vorm weer te geven. Deze optie is standaard ingeschakeld.
* Een optie toegevoegd waarmee navigatie met structurele elementen kan rondlopen.
* Aan het menu Extra is een optie toegevoegd om de map met het huidige document te openen.
* Een vrij eenvoudig maar erg effectief updatesysteem toegevoegd.
* Een basale slaaptimer-functie toegevoegd, beschikbaar met Ctrl+Shift+S.
* Ondersteuning toegevoegd voor het verwerken van FB2-ebooks!
* Ondersteuning toegevoegd voor het verwerken van OpenDocument-presentaties!
* Ondersteuning toegevoegd voor het verwerken van OpenDocument Text-bestanden!
* Bladwijzers kunnen nu een hele regel bladwijzeren, of alleen bepaalde tekst markeren. Wanneer je geen selectie hebt als je een bladwijzer plaatst, werkt dit als in versie 0.5, en markeert het de hele regel. Maar als je tekst selecteert, wordt alleen die tekst in de bladwijzer opgenomen.
* Bladwijzers kunnen nu optionele tekstnotities hebben! Navigeer tussen bladwijzers met notities via N en Shift+N, of open het bladwijzerdialog met alle bladwijzers, alleen notities of alleen niet-notities geselecteerd met specifieke sneltoetsen.
* Bladwijzers in het bladwijzerdialog hebben niet langer een vervelend "bladwijzer x"-voorvoegsel.
* EPUB-boeken met HTML-inhoud die als XML wordt voorgesteld, worden nu correct afgehandeld.
* Het laden van grote Markdown-documenten is gefixt.
* Het indrukken van spatie in de boomweergave van de inhoudsopgave activeert niet langer de knop OK.
* Witruimteafhandeling aan het begin van pre-tags in zowel HTML- als XHTML-documenten is gefixt.
* Het tekstbesturingselement wint niet langer soms geen focus terug wanneer je terugkeert naar het venster van Paperback.
* Het tekstveld in het Ga naar percentage-dialog werkt nu correct met de schuifbalk.
* De weergave van aangepaste HTML-id's in Markdown-documenten is gefixt.
* HTML binnen Markdown-codeblokken wordt nu correct weergegeven.
* Als je een boek laden met een opdrachtregelparameter terwijl al een Paperback-exemplaar actief is, krijg je niet langer een foutmelding als het laden van je document langer dan 5 seconden duurt.
* Als je Paperback als beheerder uitvoert, worden de instellingen nu correct geladen en opgeslagen.
* Je kunt nu een bladwijzer rechtstreeks vanuit het bladwijzerdialog verwijderen.
* Je kunt nu je bladwijzers en leespositie voor een bepaald document importeren en exporteren. Het gegenereerde bestand heet naar het bestand met een .paperback-extensie. Als zo'n bestand in dezelfde map als een bestand wordt gevonden, wordt het automatisch geladen. Anders kun je het handmatig importeren met een onderdeel in het menu Extra.
* Links in documenten worden nu volledig ondersteund! Gebruik K en Shift+K om ernaar toe en terug te gaan, en druk Enter om een link te openen/activeren.
* Veel interne wijzigingen, waardoor de app sneller wordt en het binaire bestand kleiner.
* Markdown-inhoud wordt nu voorverwerkt om CommonMark-compliant te zijn voordat het wordt weergegeven.
* Navigatie per lijsten en hun items wordt nu volledig ondersteund! Gebruik L en Shift+L om door lijsten zelf te gaan, en I en Shift+I om door lijstitems te gaan.
* Delete op het numerieke toetsenblok werkt nu ook om documenten van de tabbalk te verwijderen, naast normale Delete.
* Paperback kan nu optioneel naar je systeemvak minimaliseren! Deze optie is standaard uitgeschakeld, maar als je deze inschakelt, plaatst de minimaliseringsoptie in het systeemmenu Paperback in je vak en kun je het herstellen door op het gegenereerde pictogram te klikken.
* Paperback is nu volledig vertaalbaar! De lijst met talen die het ondersteunt is momenteel vrij klein, maar groeit voortdurend!
* Paperback heeft nu een officiële website, op [paperback.dev](https://paperback.dev)!
* PPTX-documenten geven nu een basale inhoudsopgave weer, met alle dia's.
* Het volledige pad naar het geopende document wordt nu weergegeven in het dialogvenster Documentinformatie.
* Het installatieprogramma bevat nu een optie om de handleiding na de installatie in je browser te bekijken.
* De lijst met recente documenten is drastisch uitgebreid! In plaats van alleen de laatste 10 geopende documenten weer te geven, toont het nu een aanpasbaar aantal, met de rest van de documenten die je ooit hebt geopend, toegankelijk via een klein dialoogvenster.
* Diverse kleine verbeteringen aan de verwerkingsprogramma's overall, waaronder het plaatsen van een lege regel tussen dia's in PPTX-presentaties, het fixen van de newline-afhandeling in paragrafen in Word-documenten, en het toevoegen van opsommingstekens aan lijstitems.

### Versie 0.5.0
* Ondersteuning voor Microsoft Word-documenten toegevoegd!
* Ondersteuning voor PowerPoint-presentaties toegevoegd!
* Bepaalde menu-items worden nu correct uitgeschakeld als er geen documenten open zijn.
* Oriëntatie van de schuifregelaar bij Ga naar percentage hersteld.
* Inhoudsopgave in Epub-boeken met URL-gecodeerde bestandspaden en/of fragmentaanduidingen hersteld.
* Witruimte in XHTML-koppen op vreemde manieren verwijderd hersteld.
* Witruimtebehandeling in geneste pre-tags in HTML-documenten hersteld.
* HTML- en Markdown-documenten ondersteunen nu de inhoudsopgavefunctie! Wanneer je een HTML-/Markdown-document inlaadt, bouwt Paperback zijn eigen inhoudsopgave op uit de structuur van de koppen in je document, en toont deze in het Ctrl+T-dialoogvenster.
* HTML-documenten krijgen nu de titel zoals ingesteld in de titeltag, indien aanwezig. Anders gebruiken ze het bestandsnaam zonder de extensie.
* Van UniversalSpeech overgestapt naar het gebruik van een live region om spraak te melden. Dit betekent dat er niet langer schermlezer-dll's naast het programma worden meegeleverd, en meer schermlezers worden nu ondersteund, zoals Microsoft Narrator.
* Zip-bibliotheken vervangen om het openen van een breder scala aan Epub-boeken mogelijk te maken.
* Het dialoogvenster waarin wordt gevraagd of je je document als platte tekst wilt openen, is volledig opnieuw gemaakt, en je kunt nu je document als platte tekst, HTML of Markdown openen.
* Het dialoogvenster Ga naar percentage bevat nu een tekstveld waarmee je handmatig een percentage kunt invoeren om naar toe te springen.
* De HTML-parser herkent nu dd, dt en dl als lijstelementen.
* De inhoudsopgave in Epub-boeken wordt nu weer precies behouden.
* De Unicode-spatie zonder regelbreuk wordt nu in aanmerking genomen bij het verwijderen van lege regels.
* Je wordt niet langer gevraagd hoe je een onherkenbaar bestand wilt openen elke keer dat je het inlaadt, alleen de eerste keer.

### Versie 0.4.1
* Een optioneel startmenupictogram toegevoegd aan het installatieprogramma.
* De inhoudsopgave moet nu in enkele gevallen schoner zijn, bijvoorbeeld als je een onderliggend en bovenliggend item met dezelfde tekst op dezelfde positie hebt, zie je nu alleen het bovenliggende item.
* Inhoudsopgave in bepaalde CHM-documenten hersteld.
* Inhoudsopgave in EPUB 3-boeken met absolute paden hierin hersteld.
* CHM-documenten moeten nu hun titel weergeven zoals ingesteld in het metagegevensbestand.

### Versie 0.4.0
* Ondersteuning voor CHM-bestanden toegevoegd!
* Bladwijzerondersteuning toegevoegd! Je kunt zoveel bladwijzers hebben als je wilt verspreid over veel documenten. Je kunt er met b en shift+b doorheen springen, er een instellen met ctrl+shift+b, en een dialoogvenster openen om naar een specifieke bladwijzer te springen met ctrl+b.
* Een installatieprogramma toegevoegd naast het draagbare ZIP-bestand! Het installatieprogramma installeert Paperback in je Program Files-directory en stelt automatisch bestandskoppelingen voor je in.
* Tekstbestanden met BOM's moeten nu correct worden gedecodeerd, en de BOM wordt niet langer aan het begin van de tekst weergegeven.
* Veel meer informatie toegevoegd aan de statusbalk. Deze toont nu je huidige regel, teken en leespercentage.
* HTML-opmerkingen en de inhoud van script- en style-tags worden niet langer weergegeven in tekstuitvoer.
* Als je een relatief pad naar Paperback op de opdrachtregel doorgeeft, wordt dit nu correct opgelost.
* Percentagebewegingen worden nu afgehandeld door een eigen schuifregelbased dialoogvenster, toegankelijk met ctrl+shift+g.
* Documenten zonder bekende titels of auteurs krijgen nu altijd een standaard.
* De positieopslaglogica is veel slimmer geworden en moet nu alleen naar schijf schrijven als dit absoluut nodig is.
* Het document waarop je je bevond toen je Paperback sloot, wordt nu onthouden over toepassingsherstart heen.
* Invoer in de dialoogvensters Ga naar regel en Ga naar pagina moet nu strenger worden gesaneerd.
* Inhoudsopgavenavigatie in EPUB 3-boeken met relatieve paden in hun manifesten opgelost.

### Versie 0.3.0
* Inhoudsopgave in EPUB-boeken met URL-gecodeerde manifesten gerepareerd.
* Kopnavigatie in HTML-documenten met multi-byte Unicode-tekens gerepareerd.
* Hoog CPU-gebruik in documenten met lange titels door regressie in wxWidgets gerepareerd.
* Laden van UTF-8-tekstbestanden gerepareerd.
* Geneste inhoudsopgave-items in EPUB-boeken die je cursor op de verkeerde positie plaatsten, gerepareerd.
* Crash bij afsluiten van applicatie in bepaalde gevallen gerepareerd.
* Selectievakje in het optiesdialoogvenster toegevoegd om automatische terugloop in te schakelen of uit te schakelen!
* Het is nu mogelijk om aan de ontwikkeling van Paperback bij te dragen, via het nieuwe donatieiteem in het Help-menu of via de link dit project sponsoren onderaan de hoofdpagina van de GitHub-repository.
* Markdown-documenten hebben nu altijd een titel, en Paperback zou nu vrijwel elk Markdown-bestand kunnen laden.
* PDF-documenten hebben nu altijd een titel, zelfs als de metadata ontbreekt.
* PDF-bibliotheken gewisseld voor degene die in Chromium wordt gebruikt, wat veel betrouwbaardere PDF-verwerking oplevert.
* Je kunt nu slechts één instantie van Paperback tegelijk uitvoeren. Paperback.exe met een bestandsnaam uitvoeren terwijl het al wordt uitgevoerd, opent dat document in de al actieve instantie.
* Je kunt nu Delete indrukken op een document in het tabblad om het te sluiten.

### Versie 0.2.1
* Totaal aantal pagina's toegevoegd aan het paginalabel in het dialoogvenster Ga naar pagina.
* Tabben van de documentinhoud naar je lijst met geopende documenten toestaan.
* Het openen van recente documenten via bepaalde kopsneltoetsen is verholpen wanneer je genoeg documenten had.
* Paperback verwijdert nu onnodige zachte koppeltekens uit tekstuitvoer.
* Kopnavigatie plaatst je soms op het verkeerde teken is verholpen.

### Versie 0.2.0
* Ondersteuning voor Markdown-documenten toegevoegd!
* Ondersteuning voor PDF-documenten toegevoegd, inclusief de mogelijkheid om tussen pagina's te navigeren!
* Toetsencombinaties toegevoegd voor navigatie op koppen in HTML-inhoud, inclusief EPUB-boeken en Markdown-documenten. Deze toetsencombinaties zijn ontworpen om op dezelfde manier te werken als een schermlezer.
* Probleem opgelost met het laden van EPUB's met URL-gecodeerde bestandsnamen in hun manifesten.
* Probleem opgelost met het laden van EPUB 3-boeken met XHTML erin opgenomen.
* Er wordt nu een bericht gesproken als het document geen inhoudsopgave of secties ondersteunt, in plaats van dat de menu-items worden uitgeschakeld.
* Menu Recente documenten toegevoegd! Het slaat momenteel je laatst 10 geopende documenten op, en als je Enter op één daarvan indrukt, wordt het geopend voor het lezen.
* Dialoogvenster Zoeken volledig herschreven, waardoor het veel eenvoudiger is om te gebruiken, en ondersteuning voor een geschiedenis van je laatste 25 zoekopdrachten en reguliere-expressiondersteuning toegevoegd!
* Eerder geopende documenten worden nu onthouden wanneer de applicatie opnieuw wordt gestart. Dit is configureerbaar via het nieuwe optie-item in het menu Extra.
* `Shift+F1` toegevoegd om de handleiding rechtstreeks in Paperback zelf te openen.

### Versie 0.1.0
* Eerste release.
