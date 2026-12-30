<!-- machine-translated from doc/readme.md (source-hash: ac4ca499d080f25a; sections: dac496c9,18e87931,7468e0be,c866148d,1387e8b7,cc45f088,b8d2b5fb,61da175c,cc050e36,c991651a,c0301694,d3762a01,e9860ee8,32398ebd); please review and edit as needed -->

# Paperback - versie 1.3

## Inleiding

Paperback is een lezer voor e-books, documenten en audioboeken. EPUB's, PDF's, Word-bestanden en meer open je naast elkaar in tabbladen. In al die documenten gebruik je dezelfde opdrachten om te navigeren, te zoeken en bladwijzers te plaatsen. Paperback kan ze ook allemaal voorlezen.

Paperback werkt volledig met schermlezers, maar is niet alleen bedoeld voor blinde lezers: je kiest zelf het lettertype, de grootte, de kleuren en de regelafstand die bij jou passen.

## Systeemvereisten

Paperback draait op Windows 10 en nieuwer, macOS 15 en nieuwer en de meeste Linux-systemen. Op iPhone en iPad heeft het iOS 17 of nieuwer nodig, op Android versie 7 of nieuwer. De apps staan in de App Store en op Google Play.

## Functies

* Heeft geen andere software nodig om te beginnen met lezen.
* Opent grote boeken in een oogwenk, zelfs op een oude computer.
* Houdt zoveel documenten in tabbladen open als je maar wilt.
* Bewaart je exacte leespositie in elk document dat je opent.
* Onthoudt desgewenst welke documenten je open had toen je het programma afsloot en heropent ze bij de volgende start.
* Bevat navigatiefunctionaliteit die lijkt op de bladermodus van veel schermlezers, om snel en eenvoudig door documenten te navigeren.
* Bevat een robuust zoekvenster, met functies zoals geschiedenis en ondersteuning voor reguliere expressies.
* Kan volledig portable worden uitgevoerd of worden geïnstalleerd met automatisch ingestelde bestandstoewijzingen.
* Opent meer dan twintig formaten (zie Momenteel ondersteunde bestandstypen).
* Zet een boek zo op de pagina dat het prettig is om met het oog te lezen: afbeeldingen op hun plaats, ruimte rond koppen, op wens een papierkleurige pagina en, onder Instellingen > Uiterlijk, regels die beperkt blijven tot ongeveer zoveel tekens als je kiest, die een schermlezer dan ook regel voor regel voorleest.
* Leest elk document voor met de stem die je kiest, zo snel of langzaam als je wilt.
* Speelt audioboeken af, met instelbare snelheid en bladwijzers die het exacte tijdstip onthouden.
* Leest gescande PDF-pagina's met de OCR die in Windows en macOS is ingebouwd, of met Tesseract op Linux.
* Scant papieren documenten met een flatbedscanner of een scanner met documentinvoer, zegt elke stap hardop en leest ze met OCR.
* Bladwijzers en notities, zodat je kunt markeren waar je gebleven bent en er later naar terug kunt gaan.
* Elke toetsenbordsneltoets kan worden aangepast.
* Opent documenten rechtstreeks via http- en https-links en downloadt ze opnieuw wanneer je ze heropent of op `F5` drukt, met behoud van je leespositie en bladwijzers. Bij het heropenen van de documenten die je open had, downloadt Paperback de documenten van links die 2 MB of kleiner waren opnieuw.
* Wordt geleverd met `pb`, een terminalprogramma dat elk ondersteund document omzet naar HTML, Markdown of platte tekst. Het accepteert zoveel documenten als je opgeeft, verwerkt jokertekens zoals `*.pdf` zelf zodat dezelfde opdracht ook op Windows werkt, en kan per document één bestand in een map schrijven, waarbij meerdere tegelijk worden omgezet (`--jobs` bepaalt hoeveel). Het kan ook een lijst met documenten uit een bestand of van stdin lezen met `--files-from` en documenten rechtstreeks via http- en https-links omzetten.
* Converteert op Windows en macOS documenten met Scribe for Documents, de toegankelijkheidsdienst van Pneuma Solutions, en leest het resultaat terwijl het binnenkomt.

## Schermlezercompatibiliteit

Paperback werkt goed met alle belangrijke schermlezers. Er zijn echter twee bekende problemen voor JAWS-gebruikers.

### JAWS en brailleleesregels

Als je JAWS met een brailleleesregel gebruikt, kan het zijn dat lange alinea's worden afgekapt wanneer je met de navigatietoetsen van je leesregel vooruit scrolt. Het commando om de huidige alinea te lezen heeft er ook last van. Dit is een bug in de manier waarop JAWS omgaat met het tekstbesturingselement RICHEDIT50W, niet iets in Paperback zelf, en een bug waarvoor het behoorlijk lang heeft geduurd voordat er een oplossing boven water kwam, gezien het enthousiasme waarmee Vispero reageert op problemen met opensourcesoftware.

De workaround, die na maanden wachten uiteindelijk via de JAWS-discussiegroep boven water kwam, is om `paperback.jcf` te bewerken en "Braille Presentation and Panning" op "Always use DOM if available" te zetten. Schakel ook "Pan Text by Paragraph" in, anders blijft je leesregel op de actieve alinea staan in plaats van verder te gaan. Met beide instellingen zou scrollen correct moeten werken.

### JAWS en de meldingen van Paperback

Paperback meldt dingen als "Geen pagina's." of "Dit document heeft geen audio." via toegankelijkheidsmeldingen. Daardoor kan een schermlezer ze uitspreken, wat hij op dat moment ook aan het zeggen is. JAWS reageert daar alleen op als "Enable accessible notification events" voor de applicatie is ingeschakeld, en op sommige computers is dat niet zo.

Als JAWS niets zegt wanneer je op een toets drukt die iets zou moeten melden, open dan Settings Center met Paperback op de voorgrond (`Insert+6`), zoek naar "notification" en vink "Enable accessible notification events" aan. Daarmee komt de instelling in `paperback.jcf` te staan, zodat die alleen voor Paperback geldt.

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

## Documenten scannen

Bestand > Document scannen scant papier met je scanner en opent het als een document dat je kunt lezen, doorzoeken en exporteren. Paperback gebruikt de eigen scanondersteuning van je systeem: Windows Image Acquisition op Windows, Fotolader op macOS en SANE op Linux. Netwerkscanners die in de eigen scanapp van je systeem werken, kun je hier ook gebruiken, zonder extra stuurprogramma's. Er verschijnt nooit een scannervenster: Paperback zegt in plaats daarvan elke stap hardop.

### Een scanner kiezen

De eerste keer zoekt Paperback naar scanners, wat een paar seconden kan duren, en toont ze in een lijst. Daarna gebruikt het de scanner die je het laatst hebt gebruikt, zodat een scan één menu-item en één druk op Enter is. Om een andere scanner te gebruiken, kies je Andere scanners zoeken in het venster Document scannen.

In het venster Document scannen kies je:

* Bron: Flatbed (de glasplaat), Documentinvoer, één zijde of Documentinvoer, beide zijden. Alleen de bronnen die je scanner heeft, staan in de lijst.
* Kleur: Grijswaarden, de standaard, of Kleur. OCR leest grijswaarden net zo goed als kleur, en pagina's in grijswaarden zijn een derde zo groot.
* Resolutie: standaard 300 DPI, waarbij OCR het best werkt. Niet elke scanner biedt elke resolutie; als de jouwe dat niet doet, meldt Paperback dat.
* Lege pagina's overslaan, voor de documentinvoer. Het staat uit, tenzij je het inschakelt. Zie hieronder.

Paperback onthoudt deze instellingen voor elke scanner apart.

### Scannen vanaf de glasplaat

Leg een pagina met de bedrukte kant naar beneden op de glasplaat en kies Scannen. Paperback scant de pagina, leest hem met OCR, opent het document en meldt het paginanummer en hoeveel woorden het heeft gevonden, bijvoorbeeld "Pagina 1: 245 woorden." Bij talen die zonder spaties tussen woorden worden geschreven, zoals Chinees, Japans of Thais, telt het in plaats daarvan tekens. Leg daarna de volgende pagina op de glasplaat en druk op Enter om hem te scannen, of druk op Escape om af te ronden. Als je klaar bent, kom je in het document terecht, op de eerste pagina.

### Scannen vanuit de documentinvoer

Plaats de pagina's in de documentinvoer en kies Scannen. Paperback scant ze allemaal, meldt de eerste pagina zodra de tekst ervan is gelezen, en zegt daarna om de paar seconden hoeveel pagina's het tot nu toe heeft, zodat de spraak niet achterloopt op de documentinvoer. Elke pagina wordt bewaard; een pagina waar niets op staat, wordt gemeld als mogelijk leeg, omdat hij misschien verkeerd om ligt. Als de documentinvoer leeg is, meldt Paperback hoeveel pagina's het heeft gescand, gevolgd door wat het bij bepaalde pagina's heeft opgemerkt (gedraaid, leeg, niet recht). Om meer pagina's in hetzelfde document te scannen, plaats je ze en druk je op Enter; druk op Escape om af te ronden. Als je op Escape drukt terwijl de documentinvoer nog scant, vraagt Paperback eerst of het de scan moet stoppen.

Documentinvoer, beide zijden, scant de voor- en achterkant van elk vel en bewaart beide.

Als je Lege pagina's overslaan aanvinkt, laat Paperback de lege pagina's of zijden weg. Een stapel die aan één kant bedrukt is, levert dan alleen de bedrukte pagina's op, en bij beide zijden maakt het niet uit hoe je de stapel erin hebt gelegd. Een pagina telt als leeg als er geen inkt op staat, of als de enige inkt doorschijnt van de andere kant van dun papier. Een pagina met inkt die OCR niet kan lezen, zoals een foto, handschrift, een tabel met cijfers of een taal waarvoor OCR niet is ingesteld, wordt bewaard en gemeld met "geen tekst gevonden". De optie staat standaard uit, omdat een pagina met alleen een vage handtekening toch leeg kan lijken. Als de optie aanstaat, vat Paperback aan het eind samen, bijvoorbeeld "5 vellen, 7 pagina's, 3 lege zijden overgeslagen." Als meerdere pagina's achter elkaar inkt bevatten maar geen leesbare tekst, meldt Paperback dat de OCR-taal mogelijk niet overeenkomt met het document.

Het document opent zodra de eerste pagina is gelezen, en latere pagina's verschijnen erin zodra ze gelezen zijn, zodat je kunt bekijken wat er al is terwijl de rest wordt gescand. Zolang het venster Scannen open is, wordt het document ongeveer elke seconde bijgewerkt; nadat je het hebt gesloten, worden de pagina's die nog worden gelezen pas toegevoegd als ze allemaal klaar zijn. Zo verandert de tekst onder je cursor niet terwijl je leest. Paperback meldt dan het uiteindelijke aantal pagina's. Tot dat moment kun je de scan niet opslaan of sluiten, en bij het afsluiten vraagt Paperback eerst om bevestiging, omdat de laatste pagina's anders verloren gaan.

Als een pagina niet kan worden opgeslagen, bijvoorbeeld omdat de schijf vol is, stopt Paperback de scan en meldt dat; de pagina's ervoor zijn veilig.

### Wanneer een pagina aandacht nodig heeft

Paperback vertelt je in duidelijke bewoordingen wanneer er iets met een pagina niet lijkt te kloppen:

* Een pagina die ondersteboven of een kwartslag gedraaid ligt, wordt automatisch rechtop gezet, en Paperback meldt dat kort, bijvoorbeeld "Pagina 3 lag ondersteboven; gecorrigeerd." Je hoeft niets te doen.
* Een lege pagina ligt meestal verkeerd om. Bij de glasplaat stopt Paperback en vraagt het: draai de pagina om en kies Opnieuw scannen, of kies Overslaan om hem weg te laten. Bij de documentinvoer wordt een lege pagina bewaard en gemeld als mogelijk leeg, tenzij Lege pagina's overslaan aanstaat; dan wordt hij weggelaten en meegeteld.
* Heel weinig tekst, of tekst die de rand van de scan raakt, kan betekenen dat de pagina niet recht ligt. Paperback meldt dat, maar stopt niet: bij de glasplaat verschijnt een knop Opnieuw scannen naast Volgende pagina scannen. Leg de pagina recht en kies Opnieuw scannen om hem opnieuw te scannen op dezelfde plek in het document, of druk gewoon op Enter om door te gaan naar de volgende pagina. Bij de documentinvoer meldt Paperback om welke pagina het ging.

### Opslaan wat je hebt gescand

Een nieuwe scan is werk in uitvoering en blijft in de map `scans` in de instellingenmap van Paperback tot je hem opslaat. Om hem te bewaren, kies je Bestand > Scan opslaan als en kies je waar hij komt. Hij wordt opgeslagen als comicarchief (`.cbz`) met de afbeeldingen van de pagina's, dat Paperback en andere comiclezers kunnen openen. De tekst die Paperback heeft gelezen, wordt bij elke pagina in het archief bewaard, zodat de OCR bij heropenen, zelfs op een andere computer, niet nog eens hoeft te draaien; andere comiclezers negeren hem gewoon. Na het opslaan heb je in Paperback de opgeslagen kopie open.

Wil je een scan versturen of afdrukken, kies dan een ander bestandstype in Scan opslaan als:

* JPEG-afbeeldingen (`.jpg`) slaat elke pagina op als afbeelding. Eén pagina krijgt de naam die je opgeeft, en bij meerdere pagina's komt het paginanummer erachter, zoals `Bon 1.jpg` en `Bon 2.jpg`.
* PDF-documenten (`.pdf`) zet alle pagina's samen in één bestand, elk op zijn eigen papierformaat.

Beide bevatten alleen afbeeldingen van de pagina's, niet de tekst die Paperback heeft gelezen. Daarom blijft de scan open en geldt hij nog steeds als niet opgeslagen. Kies je een van deze bestandstypen wanneer Paperback bij het sluiten van een niet-opgeslagen scan vraagt of je hem wilt opslaan, dan sluit Paperback de scan en verwijdert het hem zodra het bestand is opgeslagen.

Wanneer je een scan sluit die je niet hebt opgeslagen, vraagt Paperback of je deze eerst wilt opslaan. Als je Niet opslaan kiest, wordt de scan verwijderd.

Paperback verwijdert een scan alleen als jij daarvoor kiest. Een scan die nog open is als je afsluit, komt de volgende keer terug als Paperback is ingesteld om je documenten te heropenen. Anders, of als hij niet is heropend, meldt Paperback bij het starten hoeveel niet-opgeslagen scans het van de vorige keer heeft gevonden en biedt het aan ze te openen: kies Openen, Verwijderen (waarna je moet bevestigen) of Bewaren voor later om de volgende keer opnieuw te worden gevraagd. Als Paperback onverwacht afsloot terwijl een pagina werd toegevoegd, wordt de scan bij de volgende start hersteld: elke volledige pagina blijft bewaard, en Paperback meldt dat.

Om alleen de tekst op te slaan, gebruik je Bestand > Exporteren naar platte tekst of Exporteren naar Markdown. Om een pagina opnieuw te lezen, gebruik je Huidige pagina herkennen (`Ctrl+Shift+R`).

Op Linux is voor scannen SANE nodig: installeer `sane-utils`, en `sane-airscan` voor netwerkscanners, via je pakketbeheerder. Als SANE niet is geïnstalleerd, meldt Paperback dat.

## Sneltoetsen

Paperback is ontworpen voor toetsenbordgericht gebruik. Hieronder staan de huidige sneltoetsen.

De sneltoetsen hieronder gelden voor Windows. Waar macOS afwijkt, staat het equivalent tussen haakjes — vooral omdat Ctrl+G, Ctrl+W en Alt+Links/Rechts op dat platform al bezet zijn door andere systeem- of appconventies.

Sneltoetsen met leestekens zijn genoemd naar de toetsen van een Amerikaans toetsenbord. Op een andere toetsenbordindeling druk je op de toets op dezelfde plek, wat er ook op staat: op een Hongaars toetsenbord werkt de toets met `é` als `;` en die met `á` als `'`, dus `Ctrl+'` betekent Ctrl en de `á`-toets. Op Windows en macOS tonen menu's in plaats daarvan de toetsen die je eigen indeling gebruikt, en op Windows doet Toetsenbordsneltoetsen aanpassen dat ook.

### Menu Bestand

* `Ctrl+O`: Een document openen.
* `Ctrl+L` (macOS: `Cmd+Option+O`): Een document openen via een weblink.
* Document scannen en Scan opslaan als hebben geen eigen sneltoetsen; je kunt ze een sneltoets geven in Toetsenbordsneltoetsen aanpassen.
* `Ctrl+F4` (macOS: `Cmd+W`): Het huidige document sluiten.
* `Ctrl+Shift+F4` (macOS: `Cmd+Shift+W`): Alle geopende documenten sluiten.
* `Ctrl+Shift+T`: Het laatst gesloten document heropenen.
* `Ctrl+R`: Het venster "Alle documenten" tonen (vanuit Recente documenten).
* `Ctrl+Shift+C`: Bovenliggende map openen.
* `Ctrl+Shift+E`: Documentgegevens exporteren (`.paperback`).
* `Ctrl+Alt+E`: Bladwijzers en notities exporteren als een leesbaar tekst- of HTML-bestand.
* `Ctrl+Shift+I`: Documentgegevens importeren (`.paperback`).
* `Ctrl+E`: Het huidige document exporteren naar platte tekst.
* `Ctrl+Q`: Afsluiten (alleen Windows; op macOS staat dit in het appmenu).

### Menu Bewerken

* `Ctrl+F`: Het zoekvenster tonen.
* `F3` (macOS: `Cmd+G`): Volgende zoeken.
* `Shift+F3` (macOS: `Cmd+Shift+G`): Vorige zoeken.
* `Alt+F9` (macOS: `Cmd+F9`): Het begin van een selectie markeren, zodat alles van hier tot waar je ook uitkomt in één keer kan worden gekopieerd.
* `Alt+F10` (macOS: `Cmd+F10`): Alles van het gemarkeerde begin van de selectie tot de huidige positie kopiëren.
* `Alt+Shift+F9` (macOS: `Cmd+Shift+F9`): Terugspringen naar het gemarkeerde begin van de selectie, waarbij de markering blijft staan.
* `F6`: De selectie stapsgewijs uitbreiden per woord, zin, regel, alinea, pagina en het hele document. Op macOS en Linux wordt de regelstap overgeslagen, omdat die dezelfde tekst zou selecteren als de alineastap.
* `Shift+F6`: De stapsgewijze selectie met één niveau verkleinen, waarbij de vorige selectiegrenzen worden hersteld.
* `Ctrl+F6` (macOS: `Cmd+F6`): De geselecteerde tekst lezen (waarbij alleen wordt gemeld wat is geselecteerd, zoals "Pagina geselecteerd.", "2 pagina's geselecteerd." of "Document geselecteerd.", wanneer de selectie uit hele pagina's of het hele document bestaat).

### Menu Beeld

* `F5`: Het huidige document opnieuw van schijf inlezen, of het opnieuw downloaden als het via een link is geopend. Werkt ongeacht of "Gewijzigde documenten automatisch opnieuw laden" in Instellingen is ingeschakeld.
* `Ctrl+Alt+W`: Automatische terugloop in-/uitschakelen.
* `F11` (macOS: `Control+Cmd+F`, oftewel Control+Command+F): Volledig scherm in-/uitschakelen.
* `Ctrl+Shift+V`: De huidige inhoud openen in webweergave.
* `Ctrl+U`: De documentbron in een nieuw tabblad weergeven.

Als de letters in een document in platte tekst, HTML, Markdown of reStructuredText verkeerd worden weergegeven, kies je via Beeld > Heropenen met codering de tekencodering waarin het is geschreven. Paperback leest het document opnieuw in die codering en onthoudt die voor dat document. Met Automatisch detecteren laat je Paperback het weer zelf bepalen.

### Menu Ga

* `Ctrl+T`: Inhoudsopgave tonen.
* `F7`: Elementenlijst tonen.
* `Ctrl+G` (macOS: `Cmd+L`): Ga naar regel.
* `Ctrl+Shift+G` (macOS: `Cmd+Shift+L`): Ga naar percentage.
* `Ctrl+P`: Ga naar pagina (indien ondersteund door het huidige document).
* `=`: Je huidige leespercentage en pagina melden, bijvoorbeeld "15%, pagina 30". Bij documenten zonder paginanummers wordt de pagina weggelaten. In een audioboek volgen daarna hoe ver je bent en hoe lang het duurt, bijvoorbeeld "15%, 1:02:03 van 10:30:00".
* `Alt+Links` (macOS: `Cmd+[`): Terug in navigatiegeschiedenis.
* `Alt+Rechts` (macOS: `Cmd+]`): Vooruit in navigatiegeschiedenis.
* `[`: Vorige sectie.
* `]`: Volgende sectie.
* `Shift+H`: Vorige kop.
* `H`: Volgende kop.
* `Shift+1` t/m `Shift+6`: Vorige kop op niveau 1-6.
* `1` t/m `6`: Volgende kop op niveau 1-6.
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
* `I`: Volgend lijstitem.
* `Shift+,`: Ga naar het begin van de huidige container (lijst of tabel).
* `,`: Ga voorbij het einde van de huidige container (lijst of tabel).

### Menu Bladwijzers

* `Ctrl+Shift+B`: Bladwijzer in-/uitschakelen op de huidige selectie/cursor.
* `Ctrl+Shift+N`: Bladwijzernotitie toevoegen of bewerken op de huidige selectie/cursor.
* `Shift+B`: Vorige bladwijzer.
* `B`: Volgende bladwijzer.
* `Shift+N`: Vorige notitie.
* `N`: Volgende notitie.
* `Ctrl+Shift+W` (macOS: `Control+Shift+W`, oftewel de fysieke Control-toets in plaats van Cmd): De notitietekst op de huidige positie bekijken.
* `Ctrl+B`: Naar alle bladwijzers en notities springen.
* `Ctrl+Alt+B`: Alleen naar bladwijzers springen.
* `Ctrl+Alt+M`: Alleen naar notities springen.
* `/`: Je tijdelijke bladwijzer instellen.
* `\`: Naar je tijdelijke bladwijzer springen.

### Menu Audio

* `Ctrl+Spatie` (macOS: `Control+Spatie`, oftewel de fysieke Control-toets, omdat Cmd+Spatie Spotlight opent): Audio afspelen/pauzeren.
* `Ctrl+J`: Ga naar een tijdstip in de opname. Typ het als `1:23:45`, `23:45` of `45` seconden, of zet er `+` of `-` voor om vanaf je huidige positie te verspringen, bijvoorbeeld `+5:00`. Het venster toont hoe ver je bent en hoe lang het boek duurt.
* `Shift+=`: Melden hoe ver je in dit hoofdstuk bent en hoeveel er nog over is, bijvoorbeeld "Hoofdstuk 3, 4:10 van 12:00, 7:50 resterend". In een boek zonder opgenomen audio is dat het percentage van het hoofdstuk en het aantal woorden dat nog over is, bijvoorbeeld "Hoofdstuk 3, 42%, 1850 woorden resterend".
* `'`: Audio vooruitspoelen.
* `;`: Audio terugspoelen.
* `Shift+'`: De audiospoelstap vergroten.
* `Shift+;`: De audiospoelstap verkleinen.
* `Ctrl+Shift+.`: Audio sneller afspelen.
* `Ctrl+Shift+,`: Audio langzamer afspelen.
* `Ctrl+'`: Het audiovolume verhogen.
* `Ctrl+;`: Het audiovolume verlagen.

### Menu Extra

* `Ctrl+W` (macOS: `Control+W`, oftewel de fysieke Control-toets in plaats van Cmd): Woordenaantal van het huidige document tonen.
* `Ctrl+I`: Documentinformatie tonen.
* `Ctrl+Shift+O`: Een reeks gescande PDF-pagina's herkennen met OCR.
* `Ctrl+Shift+R`: De PDF- of comicpagina waarop de cursor staat herkennen met OCR, waarbij eventuele bestaande tekst wordt vervangen.
* `Ctrl+Shift+S`: Slaaptimer in-/uitschakelen.
* `Ctrl+,`: Instellingen openen (macOS: in het appmenu).

### Menu Help

* `Ctrl+F1`: Het venster Over tonen.
* `F1`: Help bekijken in je standaardbrowser.
* `Shift+F1`: Help bekijken in Paperback.
* `Ctrl+Shift+U`: Controleren op updates.
* `Ctrl+D`: De donatiepagina openen in je standaardbrowser.

### Aanvullende toetsen voor de documentweergave

* `Delete` / `Numpad Delete` op het tabbladelement: Het geselecteerde documenttabblad sluiten.
* `Ctrl+1` t/m `Ctrl+9` (macOS: `Cmd+1` t/m `Cmd+9`) in de documenttekst of op het tabbladelement: Ga naar de eerste negen geopende documenten, in de volgorde waarin ze werden geopend.
* `Ctrl+Tab` en `Ctrl+Shift+Tab`: Ga naar het volgende of vorige geopende document; na het laatste kom je weer bij het eerste en andersom.
* `Enter` of `Spatie` in de documenttekst: Een link volgen of een tabel- of formuleweergave openen op de cursor.
* `Enter` op een gescande PDF-pagina: De pagina herkennen met OCR.
* `Enter` op een afbeelding die geen link is: De in de afbeelding herkende tekst tonen, in een weergave die je met `Escape` sluit. De afbeelding zelf blijft ongewijzigd, en de documenttekst ook.
* `Shift+F10` of de menu- of applicatietoets in de documenttekst: Het contextmenu openen. Op een afbeelding in een PDF, EPUB, HTML, Markdown, CHM, FB2 of comicarchief kun je daar ook de afbeelding opslaan in een bestand, en op Windows en macOS de tekst erin lezen. Zo lees je een afbeelding die ook een link is.

## Updates

Paperback controleert bij het starten op updates, tenzij je dat uitschakelt op het tabblad Algemeen van Instellingen. Nadat je nee hebt gezegd tegen een update, wacht Paperback 12 uur voordat het bij het starten opnieuw vraagt. Op hetzelfde tabblad kun je die wachttijd wijzigen in 1 uur of 1 dag, of kiezen voor de volgende keer dat Paperback start. Met Controleren op updates in het menu Help zoek je altijd meteen naar updates.

## Scribe for Documents

Scribe for Documents is de onlinedienst van Pneuma Solutions die documenten toegankelijk maakt: hij leest gescande pagina's en beschrijft afbeeldingen. Op Windows en macOS kan Paperback er een document naartoe sturen en lezen wat terugkomt. Je hebt een Scribe-account nodig, en converteren gebruikt één van je Scribe-pagina's voor elke pagina van het document.

* **Aanmelden:** op het tabblad Scribe van Instellingen opent Aanmelden je browser. Meld je daar aan en kom dan terug naar Paperback. Het tabblad toont dan je account en hoeveel pagina's je nog hebt, en Account beheren opent je account op de Scribe-website. Paperback bewaart de aanmelding in Referentiebeheer op Windows en in de sleutelhanger op macOS, en Afmelden wist ze weer.
* **Standaardinstellingen voor conversie:** op het tabblad Scribe stel je ook de standaardinstellingen van je account voor nieuwe conversies in: de taal en het dialect, de stem, het stemgeslacht en de spraaksnelheid, en de brailletabel en het aantal cellen per regel. De Scribe-website en -apps delen ze. Ze worden opgeslagen als je OK kiest.
* **Diensten > Scribe > Document converteren** converteert het geopende document, of een ander document dat je kiest. Voordat het begint, meldt Paperback hoeveel pagina's het gebruikt en hoeveel je er nog hebt. Als je er niet genoeg hebt, converteert Scribe een gratis voorbeeld van de eerste pagina's. De conversie groeit naarmate Scribe de pagina's stuurt, zodat je kunt beginnen met lezen voordat deze klaar is. Bij een PDF toont de statusbalk hoeveel er is geconverteerd. Een conversie van het geopende document verschijnt in het tabblad van dat document.
* **Diensten > Scribe > Mijn documenten** toont de documenten in je Scribe-account, zodat je er een opnieuw kunt openen, naar een bestand kunt opslaan of naar de prullenbak kunt verplaatsen. "Opslaan als" slaat op als EPUB-boek, Word-document, PDF, webpagina, braillebestand, DAISY-luisterboek, MP3-audio of MOBI-boek, en biedt daarna aan het te openen. Het maken van het bestand kan even duren. Als je annuleert, gaat Scribe door, en als je opnieuw "Opslaan als" kiest, gaat het vanaf daar verder. Scribe verwijdert een document in de prullenbak na 7 dagen permanent.

Paperback bewaart geen kopie van een conversie: deze blijft in je Scribe-account. Om je plek en bladwijzers in een conversie te behouden, sla je deze op als bestand en lees je dat.

## iOS en Android

De iOS- en Android-apps gebruiken dezelfde leesengine als de desktopversie, dus ze openen dezelfde formaten en onthouden op dezelfde manier waar je gebleven bent. Ze zijn gemaakt om te worden gebruikt met VoiceOver op iOS en TalkBack op Android.

### Documenten openen

* Gebruik de knop Boek openen, of open een document vanuit de app Bestanden of een andere app en kies Paperback.
* Als er geen document open is, opent Voorbeeldboek proberen het geïllustreerde *Alice's Adventures in Wonderland* dat met de app wordt meegeleverd. Op iOS wordt het opgeslagen in de map van Paperback in de app Bestanden, dus je kunt het daar verwijderen.
* Op Android kun je in plaats daarvan in Instellingen de bestandsbrowser in de app inschakelen. Die heeft de toestemming "Toegang tot alle bestanden" nodig en opent grote bestanden meteen, in plaats van ze eerst te kopiëren.
* Houd de knop Boek openen lang ingedrukt, of gebruik de schermlezeracties ervan, om de documentgegevens (`.paperback`) te importeren of exporteren, dezelfde bestanden die de desktopversie gebruikt. Op iOS openen ze ook Recente documenten, en op Android openen ze ook een document via een weblink.

### Lezen en luisteren

Elke app heeft twee manieren om een document te lezen. In de tekstmodus lees je de tekst met je schermlezer. In de voorleesmodus leest Paperback de tekst aan je voor met de stem die je in Instellingen kiest, en gaat daarmee door op de achtergrond en vanaf het vergrendelscherm. De schakelaar Luisteren en Lezen onder de tabbladen wisselt tussen beide.

Audioboeken, zoals DAISY-, M4B- en MP3-boeken, spelen in plaats daarvan hun eigen opname af.

In de voorleesmodus staat bovenaan het scherm de naam van het hoofdstuk waarin je bent, en een schuifregelaar Voortgang in boek toont hoe ver je in het boek bent. Veeg erop omhoog of omlaag, of versleep hem, om per procent door het boek te gaan, of bij een audioboek door de opname. Op Android toont Voortgang in hoofdstuk tonen onder de schuifregelaar hoe ver je in het hoofdstuk bent en hoeveel woorden ervan nog over zijn, bijvoorbeeld "Hoofdstuk 3, 42%, 1.850 woorden resterend". Bij een audioboek geeft het de tijd, bijvoorbeeld "Hoofdstuk 3, 4:10 van 12:00, 7:50 resterend". Tik er nogmaals op om het te verbergen.

### De leesbalk

De balk onderaan het scherm bevat, van links naar rechts:

* De navigatie-eenheid, zoals alinea, kop, pagina of link. Veeg erop omhoog of omlaag om die te wijzigen.
* De knoppen Vorige, Afspelen en Volgende. Vorige en Volgende navigeren per navigatie-eenheid.
* De spraaksnelheid. Veeg erop omhoog of omlaag om te wijzigen hoe snel Paperback voorleest.

Je kunt ook omhoog of omlaag vegen op de afspeelknop om per navigatie-eenheid te navigeren, zonder naar de knoppen Vorige en Volgende te hoeven gaan. Als je alleen dat gebruikt, haalt de instelling Knoppen voor vorige en volgende verbergen ze uit de weg van je schermlezer. De instelling Omhoog vegen gaat vooruit bepaalt welke kant een veeg op gaat.

### Bladwijzers en notities

De bladwijzerknop bovenaan het scherm markeert je plaats. Tik erop om een bladwijzer te plaatsen bij de alinea waar je bent, en tik nogmaals om de bladwijzer te verwijderen. Je schermlezer zegt Geselecteerd als de alinea er al een heeft. Als je een bladwijzer met een notitie verwijdert, word je eerst om bevestiging gevraagd.

* In de voorleesmodus komt de bladwijzer aan het begin van de alinea die wordt voorgelezen, zodat die alinea weer vanaf het begin wordt voorgelezen als je ernaar terugkeert. In de tekstmodus komt hij op de alinea waar je bent.
* Bij een audioboek zonder tekst, zoals een MP3-boek, onthoudt de bladwijzer in plaats daarvan het exacte tijdstip, net zoals op de desktopversie.
* Houd de bladwijzerknop lang ingedrukt, of gebruik de schermlezeracties ervan, om een notitie toe te voegen of te bewerken, of om de lijst Bladwijzers te openen. Terwijl je een notitie schrijft, pauzeert het voorlezen en begint het opnieuw wanneer je de notitie sluit.
* In de voorleesmodus verschijnt de notitie van een alinea eronder. Tik op de notitie om deze te bewerken.
* In de tekstmodus heeft elke alinea schermlezeracties om een bladwijzer toe te voegen of te verwijderen en om een notitie toe te voegen of te bewerken. Op iOS zegt een alinea met een bladwijzer na de tekst Bladwijzer, of de notitie ervan, en met het rotoronderdeel Bladwijzers ga je van de ene naar de andere.
* **Bladwijzers** in het menu Meer opties toont elke bladwijzer en notitie, met Alle, Bladwijzers en Notities om ze te filteren. De lijst opent bij de bladwijzer die het dichtst bij je huidige plaats staat. Kies er een om ernaartoe te gaan. Veeg op iOS over een bladwijzer, houd hem op Android lang ingedrukt, of gebruik de schermlezeracties, om de notitie te bewerken of de bladwijzer te verwijderen.
* Zodra een document bladwijzers heeft, staat Bladwijzer ook bij de navigatie-eenheden op de leesbalk, zodat je met Vorige en Volgende van bladwijzer naar bladwijzer gaat.

Het zijn dezelfde bladwijzers en notities als in de desktopversie, dus je kunt ze tussen beide uitwisselen via het `.paperback`-bestand van een document.

### Meer opties

In het menu Meer opties vind je al het andere, gegroepeerd in Navigeren en Dit boek. Sommige items werken in elke app een beetje anders.

* **Voorlezen (Android, in Lezen):** start en pauzeert het voorlezen zonder Lezen te verlaten.
* **Inhoudsopgave:** de hoofdstukken van het boek, geopend bij het hoofdstuk dat je aan het lezen bent. Kies er een om er direct naartoe te gaan. Items met hoofdstukken eronder kun je uit- en samenvouwen met de acties van je schermlezer.
* **Bladwijzers:** je bladwijzers en notities in dit document, hierboven beschreven.
* **Elementen:** een lijst met de koppen of links van het document. Wissel tussen de twee met de keuzelijst Type op iOS of de tabbladen op Android, en kies er dan een om ernaartoe te gaan.
* **Zoeken:** typ waarnaar je wilt zoeken, of kies een eerdere zoekopdracht uit Zoekgeschiedenis, en kies of je hoofdlettergevoelig wilt zoeken, alleen hele woorden wilt vinden of een reguliere expressie wilt gebruiken. Vorige zoeken en Volgende zoeken springen naar een overeenkomst en zeggen waar je terecht bent gekomen, en Zoeken blijft open zodat je verder kunt. In de voorleesmodus verschijnt Zoeken ook als navigatie-eenheid op de leesbalk, zodat je ook van daaruit door de overeenkomsten kunt gaan. **Voorlezen stoppen na zoekovereenkomsten** in Instellingen onder Tekst-naar-spraak staat standaard aan en stopt na het voorlezen van de alinea met de overeenkomst. Schakel dit uit om vanaf de overeenkomst door te blijven lezen, terwijl Vorige en Volgende op de leesbalk nog steeds per zoekovereenkomst navigeren.
* **Ga naar:** spring naar een regel, een pagina of een percentage van het document. Kies welke met de keuzelijst Modus.
* **Recente documenten** (op iOS: houd de knop Boek openen lang ingedrukt; als er geen document open is, staan de laatste paar ook op het hoofdscherm)**:** alle documenten die je hebt geopend, elk gemarkeerd als momenteel open, gesloten of bestand ontbreekt. Elk document heeft twee schermlezeracties: Verwijderen haalt het uit de lijst en Terugvinden laat je een document terugvinden waarvan het bestand is verplaatst. Recente documenten wissen leegt de lijst zonder documenten te verwijderen.
* **Alles sluiten** (op iOS: houd een tabblad lang ingedrukt of gebruik de schermlezeractie ervan, als er meer dan één document open is)**:** sluit elk geopend document.
* **Heropenen met codering** (Android, in documenten met platte tekst, HTML, Markdown en reStructuredText)**:** leest het document opnieuw in de tekencodering die je kiest, voor een document waarvan de letters verkeerd worden weergegeven, en onthoudt die keuze voor dat document.
* **Documentinformatie:** de titel, de auteur, de bestandsnaam, hoe ver je in het document bent, en het aantal woorden, regels en tekens. Bij een audioboek zie je ook hoeveel bestanden het bevat en, als Paperback dat kan bepalen, hoe lang ze in totaal en gemiddeld duren.
* **Exporteren:** slaat het document op als platte tekst, HTML of Markdown.
* **Slaaptimer:** stopt het lezen na 5, 10, 15, 30, 45 of 60 minuten, of na een tijd die je zelf opgeeft. Open hem opnieuw terwijl hij loopt om te zien hoeveel tijd er nog over is, of om hem te annuleren.
* **Help:** opent deze handleiding.
* **Instellingen:**
    * **Tekst-naar-spraak:** de stem, spraaksnelheid en toonhoogte, een knop Voorbeeld afspelen om ze te horen, en de pauze tussen alinea's. Op Android kun je hier ook de spraakengine kiezen. Op iOS vind je hier ook het uitspraakwoordenboek: regels die veranderen hoe woorden worden uitgesproken, voor elke stem of alleen voor sommige.
* **Leesbaarheid:** tekstgrootte, regelafstand, alinea-afstand, uitlijning, tekst met hoog contrast, een schreeflettertype en warme Papierkleuren, die standaard aan staan. iOS heeft ook een licht en donker uiterlijk. Beide apps tonen de afbeeldingen van een boek in Lezen, waar je schermlezer de beschrijvingen ervan nog steeds voorleest.
    * **Gedrag:** of je documenten opnieuw worden geopend wanneer de app start, welke kant een veeg op de afspeelknop op gaat, en of de knoppen Vorige en Volgende worden verborgen. Op Android staat hier ook de bestandsbrowser in de app.

### Toetsenborden en headsets

Met een toetsenbord werken alle desktopsneltoetsen voor het openen van boeken, recente documenten, Zoeken, Ga naar, de inhoudsopgave, woordenaantal (op Android), documentinformatie, exporteren en de slaaptimer, met `Cmd` in plaats van `Ctrl` op iOS. Dat geldt ook voor de lettertoetsen om per kop, pagina, link enzovoort te navigeren, en `Spatie` speelt af en pauzeert. De bladwijzertoetsen komen ook overeen met die van de desktopversie: `B` en `Shift+B` gaan naar de volgende en vorige bladwijzer, `N` en `Shift+N` naar de volgende en vorige notitie, `Ctrl+Shift+B` plaatst of verwijdert een bladwijzer, `Ctrl+Shift+N` voegt een notitie toe of bewerkt die, en `Ctrl+B` opent de lijst Bladwijzers. Op iOS bereiken de lettertoetsen Paperback alleen zolang de snelnavigatie met één letter van VoiceOver uit staat.

Op Android speelt een headsetknop af en pauzeert met één druk, gaat vooruit met twee en terug met drie.

## Ondersteunde talen

Paperback wordt vertaald in veel verschillende talen, en er komen voortdurend talen bij. Hieronder volgt een volledige lijst.

Lees onze [Vertaalgids](translating.md) om te leren hoe je kunt bijdragen.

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
