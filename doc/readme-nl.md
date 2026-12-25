<!-- machine-translated from doc/readme.md (source-hash: ac4ca499d080f25a; sections: dac496c9,18e87931,7468e0be,c866148d,1387e8b7,cc45f088,b8d2b5fb,61da175c,cc050e36,c991651a,c0301694,d3762a01,e9860ee8,f997a1b8); please review and edit as needed -->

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

### Versie 1.3

#### Toegevoegd

##### iOS
* Een schakelaar Luisteren en Lezen onder de tabbladen vervangt de menu-items om van modus te wisselen. Luisteren toont het hoofdstuk en een groter stuk tekst, met een schuifregelaar om door het boek te gaan, en de bedieningselementen van de leesbalk zien eruit als knoppen.
* Lezen toont de afbeeldingen van een boek, met hun beschrijvingen als bijschriften.
* De eigen kleuren van Paperback, de schakelaar Papierkleuren voor een warme pagina en het lettertype Serif als optie voor boektekst. Op een iPad worden regels niet te lang.
* Als er geen boek open is, vertelt Paperback wat het doet en biedt het Boek openen en Voorbeeldboek proberen aan. Dat laatste opent het geïllustreerde boek Alice's Adventures in Wonderland (Engels).

##### Scannen
* Met Scan opslaan als sla je een scan ook op als JPEG-afbeeldingen of als PDF. Die bevatten alleen de afbeeldingen, niet de herkende tekst.
* Op Windows werkt Document scannen met documentcamera's, zoals de PEARL van Freedom Scientific. Elke druk op Volgende pagina scannen maakt één foto, die voor OCR lichter wordt gemaakt.

##### Voorlezen
* Op Windows lezen ook 32-bits stemmen voor. SAPI 4-synthesizers, zoals Microsoft Sam, Mary en Mike, TruVoice en IBM ViaVoice, hebben, zodra er een is geïnstalleerd, een eigen engine op het tabblad Audio van Instellingen, en 32-bits SAPI 5-stemmen staan samen met de andere onder SAPI 5. De naam van elke SAPI 5-stem zegt of hij 32-bits of 64-bits is, en met een selectievakje verberg je de 32-bits stemmen die ook een 64-bits versie hebben. Als een oude synthesizer crasht, blijft je boek open en gaat het voorlezen door.

##### Nieuwe formaten
* Japanse braillebestanden van BES en andere editors die dit formaat schrijven (`.bes`, `.bet`), terugvertaald naar kana, met de koppen die de transcribent heeft gemarkeerd.

##### Algemeen
* Op Windows en macOS worden afbeeldingen in de tekst getoond, onder de alinea waarbij ze horen.
* Op macOS zegt VoiceOver "link" bij de links in een document en staan ze in het rotoronderdeel Links. Met een klik volg je een link, net als met `Enter`.
* Bij Kindle-boeken die bij Amazon zijn gekocht en EPUB-boeken die met Adobe, Apple of Readium LCP zijn vergrendeld, meldt Paperback dat ze met DRM beveiligd zijn, in plaats van een foutmelding te geven alsof ze beschadigd zijn.
* Een pagina-indeling die elke regel apart houdt in de eigen volgorde van de PDF, zonder naar kolommen te zoeken, zodat een tabel waarvan de cellen over meerdere regels lopen elke cel bij elkaar houdt. Die staat op het tabblad Documenten van Instellingen en in Beeld > Pagina-indeling, en de oude instelling die regels apart hield, wordt daarnaar overgenomen. `pb --layout drawn-lines` doet hetzelfde.
* Heropenen met codering, in het menu Beeld en in Meer opties op Android, stelt de tekencodering in van één tekst-, HTML-, Markdown- of reStructuredText-document waarvan de letters verkeerd uitkomen. `pb --encoding` doet hetzelfde, en `pb --list-encodings` somt de coderingen op.

#### Gewijzigd
* Tekstbestanden in een oudere codering, zoals Windows-1250 of Windows-1251, worden vaker herkend als ze in de taal zijn waarop Paperback of je systeem is ingesteld.
* De leesweergave heeft een nieuw standaarduiterlijk: automatische terugloop, een groter lettertype, vette koppen, marges en ruimte tussen alinea's.
* Nadat je Nee hebt gezegd tegen een update, wacht Paperback 12 uur voordat het opnieuw vraagt, in plaats van het bij elke start te vragen. Op het tabblad Algemeen van Instellingen kies je 1 uur, 1 dag of de volgende start. Controleren op updates werkt nog steeds altijd.
* iOS: het menu Meer opties is in groepen ingedeeld, Recente documenten zit onder Boek openen, Alles sluiten zit bij de tabbladen en Woordenaantal is uit het menu verdwenen. Documentinformatie toont nog steeds het aantal woorden.
* iOS: spraaksnelheid en toonhoogte in Instellingen, en de snelheid van de leesbalk, zijn voor VoiceOver elk één regelbaar besturingselement, en de voortgangsschuifregelaar meldt alleen zijn percentage.
* Linux: de installatie stelt dezelfde vragen als het Windows-installatieprogramma, Paperback staat in Openen met bij elk formaat dat het leest, en bestandsbeheerders herkennen nu braille-, Info-, OS/2- en Kindle-bestanden.

#### Opgelost
* In Chinese en Japanse boeken telt elk teken en elke kana als een woord, zodat het woordenaantal en de leestijden niet langer veel te laag zijn.
* Een op een Mac gemaakt ZIP-bestand met delen van een audioboek toont de verborgen bestanden van de Mac niet langer als tracks, en opent veel sneller.
* iOS: op iOS 27.2 worden lange alinea's tot het einde voorgelezen, in plaats van dat Paperback naar de volgende alinea springt.
* iOS: het vergrendelscherm toont hoe ver je in een audioboek bent en hoe lang het duurt.
* iOS: boeken die bij het starten worden heropend, staan als geopend in Recente documenten, elk boek staat er maar één keer in, en Paperback vindt een boek in zijn eigen map na een herinstallatie weer terug.
* Linux: regel- en alinea-afstand werken.
* PDF-pagina's die per kolom worden gelezen: een superscript, zoals de 2 in O(n²), blijft in zijn regel staan in plaats van op een eigen regel te worden gelezen, en een paginanummer naast de laatste tekstregel wordt eruit gehaald in plaats van midden in een zin te worden gelezen.

### Versie 1.2

#### Toegevoegd

##### Scannen
* Bestand > Document scannen scant papier met een flatbedscanner of een scanner met documentinvoer, één zijde of beide zijden, via de eigen scanondersteuning van het systeem, netwerkscanners inbegrepen. Paperback zegt elke stap hardop, leest elke pagina met OCR zodra hij binnenkomt, zet pagina's die ondersteboven of een kwartslag gedraaid zijn ingevoerd rechtop, en opent de scan als een document dat je kunt lezen, doorzoeken en exporteren.
* Opnieuw scannen vervangt een pagina die slecht is uitgevallen, lege zijden kunnen uit dubbelzijdige scans worden weggelaten, en Scan opslaan als bewaart de scan, met de tekst, waar jij wilt. Een scan die door een crash is afgebroken, wordt hersteld tot en met de laatste volledige pagina.

##### Voorlezen
* Elk document voorlezen met OneCore- of SAPI 5-stemmen op Windows en de eigen stemmen van het systeem op macOS. `Ctrl+Spatie` start en stopt het voorlezen, de spoeltoetsen slaan alinea's over, en de toetsen voor snelheid en volume werken zoals bij audioboeken.
* Kies de stem, snelheid, toonhoogte en pauze tussen alinea's op het tabblad Audio van Instellingen, probeer ze met een voorbeeldknop uit, en geef één boek zijn eigen stem.
* Het voorlezen begint bij de cursor, begint opnieuw waar je die ook naartoe verplaatst, en verplaatst de cursor mee naar elk woord dat wordt gesproken.
* Een uitspraakwoordenboek, op het tabblad Audio van Instellingen, bepaalt hoe woorden worden voorgelezen: elke regel vervangt een woord of een patroon, kan alleen hele woorden vinden of een reguliere expressie zijn, en kan in- en uitgeschakeld worden.

##### Braille
* Braille Ready Files (`.brf`) en PEF-boeken openen terugvertaald naar zwartschrift, in de braillecode die je kiest in Instellingen.
* eBraille-boeken (`.ebrl`) openen in zwartschrift als ze dat bevatten, en worden anders terugvertaald met de braillecode die ze opgeven.
* NLS BARD-brailleboeken, uit het ZIP-bestand of de `.bopf`, openen als één boek met al hun banden, in de braillecode die hun pakket opgeeft.
* Om brailleboeken op een brailleleesregel te lezen, laat een instelling op het tabblad Documenten van Instellingen ze in braille, als Unicode-braille, zodat de schermlezer de braille van de transcribent toont in plaats van het zwartschrift weer naar braille te vertalen. `pb --keep-braille` doet hetzelfde.
* Braillebestanden geschreven in het braille-ASCII van een ander land, zoals Noors, Deens, Frans, Spaans, Slowaaks, Tsjechisch of Hongaars, worden herkend.

##### Scribe for Documents
* Converteer op Windows en macOS documenten met Scribe for Documents van Pneuma Solutions, via Diensten > Scribe > Document converteren, en begin al te lezen terwijl de pagina's binnenkomen. Een conversie van het geopende document verschijnt in het tabblad ervan.
* Meld je aan bij Scribe op het tabblad Scribe van Instellingen, waar je ook ziet hoeveel pagina's je nog hebt en de standaardinstellingen voor conversie van je account kiest.
* Diensten > Scribe > Mijn documenten opent je eerdere conversies opnieuw of verplaatst ze naar de prullenbak.

##### Nieuwe formaten
* XPS- en OpenXPS-documenten.
* RAR-archieven en RAR-comics (`.cbr`).
* GNU Info-handleidingen, gecomprimeerd of opgesplitst, met hun menu's, kruisverwijzingen en index.
* OS/2-helpbestanden en -boeken (`.inf`, `.hlp`) met hun afbeeldingen en links.
* PalmDOC-boeken.
* `.shtml`-pagina's en EPUB-boeken die niet gecomprimeerd zijn, geopend via hun `.opf`.
* Een ZIP-bestand met MP3- of M4B-onderdelen opent als één audioboek.
* Qt-helpbestanden (`.qch`), de documentatie die Qt Assistant en Qt Creator lezen, zoals die van Qt en CMake zelf.
* QRead-boeken (`.qrd`), de kopieën die QRead van elk geopend boek opsloeg, en die openen waar QRead de eerste keer was gebleven.

##### Audioboeken
* Ga naar tijd (`Ctrl+J`) springt naar een tijdstip, zoals `1:23:45` of `+5:00`.
* `=` meldt ook hoe ver je in het boek bent en hoe lang het duurt, en `Shift+=` doet hetzelfde voor het hoofdstuk, ook in het menu Audio als Voortgang in hoofdstuk melden.
* Ga naar percentage speelt af vanaf dat punt, niet vanaf het begin van het hoofdstuk waarin het valt.
* De knoppen voor afspelen, pauzeren en overslaan op een headset bedienen het boek, en het afspelen gaat over naar een nieuw standaarduitvoerapparaat als dat verandert.

##### Algemeen
* Probleem melden, in het menu Help, stuurt een rapport over wat er misging, en wordt bij de volgende start aangeboden als Paperback onverwacht is afgesloten.
* `Shift+=` in een tekstboek meldt hoe ver je in het hoofdstuk bent en hoeveel woorden er nog over zijn.
* Afbeeldingen met een lege beschrijving in EPUB- en HTML-boeken worden getoond wanneer ze groot genoeg zijn om inhoud te zijn, zoals gescande brieven en figuren.
* Je kunt naar formules in links en tabelcellen navigeren.
* HTML-export behoudt citaatblokken, figuren, definitielijsten, kaders, regeleinden, superscripts en subscripts.
* Op Windows zeggen schermlezers "link" bij de links in een document terwijl je leest, en een klik op een link volgt die, net als `Enter`.
* Een instelling voor de pagina-indeling van PDF's die in de verkeerde volgorde worden gelezen, op het tabblad Documenten van Instellingen en voor één document in Beeld > Pagina-indeling: Per kolom zoekt de kolommen op basis van waar de tekst staat in plaats van het document te volgen, en kan elke regel apart houden. Dit vervangt de instelling die regels apart hield. `pb --layout` doet hetzelfde.

##### iOS en Android
* Ga naar heeft voor audioboeken een modus Tijd, met `Cmd+J` op een iPad-toetsenbord, en het afspeelscherm toont hoe ver je bent en hoe lang het boek duurt.
* Elk boek onthoudt zijn navigatie-eenheid.
* Alles sluiten, in het menu Meer opties, sluit elk geopend document.
* Bladwijzers en notities, via een knop in de bovenbalk van de lezer: houd die ingedrukt of gebruik de acties van de schermlezer om een notitie toe te voegen of de lijst Bladwijzers te openen. Het zijn dezelfde bladwijzers die de desktopversie bewaart, dus je kunt ze uitwisselen via `.paperback`-bestanden, en de bladwijzertoetsen van de desktopversie werken met een toetsenbord.
* Tikken op de voortgang onder de voorleesbalk schakelt naar die van het hoofdstuk: de naam, het percentage en de resterende woorden, of de tijden in een audioboek.
* De instelling voor de pagina-indeling van PDF's die in de verkeerde volgorde worden gelezen, staat in Instellingen, en in het menu Meer opties voor één PDF- of XPS-document.
* Android heeft een uitspraakwoordenboek in Instellingen, en beide apps lezen hun regels nu precies zoals de desktopversie. Regels die op iOS zijn opgeslagen, worden overgenomen de eerste keer dat de app opent.

##### pb
* pb is twee tot vier keer sneller bij de meeste tekstformaten en converteert net zoveel documenten tegelijk als processoren aanwezig zijn, of zoveel als `--jobs` zegt.
* `--braille-table` kiest de code van een brailleboek, `--list-braille-tables` somt de codes op, en `--version` zegt welke pb het is.

#### Gewijzigd
* Instellingen is opgesplitst in zes tabbladen, één voor elk soort instelling.
* PDF's, grote CHM-helpbestanden en MOBI-boeken openen sneller.
* Het Windows-installatieprogramma vraagt minder: Paperback verschijnt in Openen met voor elk formaat dat het leest, en het installatieprogramma biedt alleen aan het als standaardapp voor EPUB-boeken en PDF's in te stellen. De snelkoppeling in het startmenu staat nu standaard aan.
* Het Windows-installatieprogramma opent in de weergavetaal van Windows als Paperback in die taal is vertaald, en vraagt welke taal je wilt gebruiken als dat niet zo is.

#### Opgelost

##### Algemeen
* Sneltoetsen met leestekens werken op elke toetsenbordindeling, op basis van de plaats van de toets op een Amerikaans toetsenbord.
* Paperback loopt niet langer vast wanneer een sneltoets met `Shift` en een leesteken Instellingen opent, wanneer een bestand dat niet kan worden gelezen vanuit de terminal wordt geopend, of wanneer OCR-resultaten, een bestand van een ander exemplaar of de slaaptimer binnenkomen terwijl een venster open is.
* Zeer diep geneste HTML- en XML-documenten crashen niet langer.
* Een configuratie die niet kan worden geladen, wordt als `.bad`-bestand behouden in plaats van overschreven te worden, en opslaan kan dit niet meer half geschreven achterlaten.
* Bestand > Afsluiten slaat de grootte en het geopende tabblad van het venster op en verwijdert het systeemvakpictogram.
* Als Paperback in het systeemvak verborgen is, houdt het niet langer een processorkern bezig, en gesloten vensters blijven niet langer in het geheugen.
* Het openen van meerdere bestanden terwijl Paperback draait, opent ze allemaal.
* De titel van een document wordt gemeld als het opent zonder dat eerst een venster sluit.
* Het hoofdstuknummer van een inhoudsopgave-item wordt samen met de titel gemeld.
* Op macOS en Linux loopt een document dat te lang is om in één keer te laden niet langer door tot het einde, en wordt dat niet langer als leespositie opgeslagen.
* Op macOS gaat het afspelen over naar het nieuwe standaarduitvoerapparaat, bijvoorbeeld als je een koptelefoon loskoppelt, in plaats van stil te blijven tot Paperback opnieuw start.
* Op macOS leest VoiceOver de besturingselementen van elke groep in Instellingen binnen die groep voor, geeft het getalvelden zoals Leessnelheid de naam van hun label, en leest het de naam van een keuzelijst niet langer twee keer voor.

##### Documenten
* Pagina's die een tabel voor hun indeling gebruiken, worden als tekst gelezen, zodat Zoeken, `Enter` en koppen erin werken.
* Lijsten in Word die hun nummering opnieuw beginnen, nummeren elke keer hetzelfde, vanaf hun startwaarde.
* OpenDocument-tabelrijen binnen koprijen en rijgroepen worden niet langer weggelaten.
* Geneste lijsten in DTBook-boeken behouden hun niveaus.
* Beschadigde MOBI-bestanden crashen niet langer.
* Een manual page die doorverwijst naar een pagina die niet is geïnstalleerd, zegt welke pagina dat is.
* Tekstbestanden in een Centraal-Europese of andere nationale codetabel, en DOS-tekstbestanden, openen met de juiste tekens in plaats van symbolen in woorden.
* Een inhoudsopgave-item waarvan het anker in de titelregel valt, zoals na een initiaal, komt uit aan het begin van die regel, en de kop wordt gelezen zoals de regel geschreven staat.
* Markdown-export schrijft niet langer lege markeringen voor vet of cursief.

##### iOS en Android
* iOS: het voorlezen stopt niet langer na de eerste alinea op iOS 27.3.
* iOS: een gedownload boek dat je sluit, blijft gesloten.
* Android: links, afbeeldingen en tabellen worden niet langer verkeerd geplaatst na een emoji in dezelfde regel.
* Een geopend document uit Recente documenten verwijderen sluit het, zoals op Windows.
* iOS: VoiceOver biedt Verwijderen niet langer twee keer in Recente documenten aan, en Tekstgrootte en Alineapauze in Instellingen zijn elk één regelbaar besturingselement.

##### Linux
* De Linux-build draait weer op Ubuntu 24.04 en andere systemen met dezelfde glibc.
* Een bestand dat naar een draaiend exemplaar wordt verzonden, opent meteen.

### Versie 1.1

#### Toegevoegd

##### Algemeen
* Een Hongaarse vertaling en handleiding.
* Een document openen via een link, op elk platform. `F5` downloadt het opnieuw.
* `F5` laadt het document opnieuw.
* `Ctrl+1` t/m `Ctrl+9` springen naar je eerste negen geopende documenten.
* `Ctrl+Tab` en `Ctrl+Shift+Tab` wisselen van document op macOS en Linux.
* Elk document dat je kiest in het venster Document openen of Alle documenten, wordt in een eigen tabblad geopend.
* Een afbeelding opslaan vanuit het contextmenu.
* Bladwijzers en notities exporteren als tekst of HTML.
* Instellingen voor het logniveau en voor het markeren van gevonden tekst.
* De venstersneltoets kan elke toets zijn, in te stellen op het nieuwe tabblad Systeembreed van Toetsenbordsneltoetsen aanpassen.
* Kopiëren meldt hoeveel er is gekopieerd, en de tekst blijft op het klembord staan nadat Paperback is afgesloten.
* Elk menu-item heeft in elke taal zijn eigen letter, die je in het menu kunt gebruiken om het item te activeren.
* Een onleesbaar ZIP-bestand wordt geopend als een lijst met de documenten erin.

##### Nieuwe formaten
* Word voor Windows 1 en 2, Word voor DOS, Word voor Mac 4 en 5, en de Unicode-edities van Word 6 en 95.
* PowerPoint 95.
* Gecomprimeerde FictionBook-bestanden (`.fb2.zip`).
* DAISY 3-boeken die alleen uit een DTBook in een ZIP-bestand bestaan, of alleen uit audio.

##### OCR
* OCR op Linux, via Tesseract.
* Huidige pagina herkennen (`Ctrl+Shift+R`) leest de pagina waarop je bent opnieuw, ook als die al tekst bevat.
* `Enter` op een afbeelding leest de tekst erin.
* Herkende tekst volgt de opmaak van de pagina en wordt onthouden, dus een gescand document wordt met zijn tekst geopend.
* Bulk-OCR kan pagina's met tekst opnieuw herkennen, leest meerdere pagina's tegelijk en stopt wanneer je het document sluit.

##### Audioboeken
* Overal snelheden tot 4x, die tussen sessies worden onthouden.
* Volumeregeling.

##### PDF-documenten
* Een nieuwe PDF-engine: sneller, gebruikt elke CPU-kern en heeft geen pdfium-bibliotheek nodig.
* Koppen gevonden in niet-getagde pagina's en betere titels.
* Een instelling om herhaalde kop- en voetteksten te behouden.

##### Overige documenten
* Word: genummerde lijsten en lijsten met opsommingstekens, voetnoten, eindnoten, opmerkingen, alternatieve tekst bij afbeeldingen, lijstnavigatie en de eigen pagina's van Word.
* OpenDocument: voetnoten en opmerkingen na de tekst.
* Titels en auteurs uit de metadata van het document in Word, PowerPoint, OpenDocument, RTF, Markdown en reStructuredText.
* Comics: titel, schrijver, paginatypes en bladwijzers uit ComicInfo.xml.
* FB2: koppen, een inhoudsopgave en aparte versregels.
* Afbeeldingen in MOBI-, KF8- en gecomprimeerde DAISY-boeken kunnen worden opgeslagen en gelezen met OCR.
* Wiskunde tussen dollartekens in Markdown.
* Sphinx-instructies in reStructuredText.
* Afbeeldingen zonder beschrijving worden getoond als [Afbeelding].

##### iOS en Android
* Een optie Taal in Instellingen.
* Documentinformatie toont je voortgang, en het aantal bestanden en de totale tijdsduur van een audioboek.
* Tekstmodus wordt onthouden.
* Doorgaan met lezen na Zoeken.
* iOS: tekstmodus opnieuw gebouwd voor VoiceOver. Alles laten voorlezen gaat door het hele boek, de rotors kunnen de hele inhoud bereiken, lijsten en tabellen zijn echte lijsten en tabellen, vegen met drie vingers slaat pagina's om, en tikken met drie vingers geeft de pagina en het percentage.
* iOS: een stem, snelheid en toonhoogte per boek, via Spraak voor dit boek.
* iOS: met een wachtwoord beveiligde documenten.
* iOS: gecomprimeerde DAISY-boeken en MP3-audioboeken delen met Paperback.
* iOS: de slaaptimer stopt audioboeken.
* iOS: Slowaaks en Oekraïens.
* Android: wijzigingen in snelheid en toonhoogte gelden voor de alinea die wordt voorgelezen, en werken met de standaardengine van het systeem.
* Android: draait op x86_64-apparaten.

##### macOS
* Een universele app, native op Intel en Apple silicon.
* pb is inbegrepen in de app.

##### pb
* Converteren per pagina, van een hele map, van een lijst met bestanden (`--files-from`) of van een link.

#### Gewijzigd
* De menubalk is opnieuw ingedeeld in acht menu's.
* De statusbalk zegt "Voortgang" in plaats van "Lezen".
* Menuopdrachten melden wat ze hebben gedaan, in plaats van dat die melding wegvalt terwijl het menu sluit.
* Updates sluiten Paperback normaal af en halen het weer naar voren.
* Enorme tekstbestanden worden geopend met een fractie van het geheugen, en de limiet van 4 GB is verdwenen.
* MOBI-, Word- en HTML-conversie, Alles zoeken en zoeken in Alle documenten zijn sneller.
* Het uitvoerbare bestand voor Windows is 3 MB kleiner.

#### Opgelost

##### Algemeen
* Sneltoetsen met leestekens op toetsenbordindelingen waarvoor Shift nodig is; Toetsenbordsneltoetsen aanpassen markeert sneltoetsen die je indeling niet kan typen.
* De focus keert terug naar het document na `Win+D`.
* Crashes bij het openen van bladwijzers voor een nieuw document, in Alles zoeken en bij enkele beschadigde MOBI-bestanden.
* Zoeken met regex selecteert de hele overeenkomst.
* De statusbalk van een audioboek springt niet langer heen en weer tussen audio- en tekstvoortgang.
* Het woordenaantal telt ook tekst die met OCR is gelezen.
* Gescande pagina's melden hun eigen afbeelding niet langer.
* De optie in het installatieprogramma om Paperback aan PATH toe te voegen.
* Linux-updates vinden hun downloads, en een AppImage wordt bijgewerkt als AppImage.
* De opmerkingsregel in Word- en OpenDocument-bestanden wordt vertaald.

##### Documenten
* Windows Write-bestanden die als binair bestand werden geopend.
* PDF: herhaalde tekst bij pagina-einden in getagde PDF's, tweede kolommen die eerst werden gelezen, verloren spaties en afbreekstreepjes aan regeleinden, tekst in Type 3-lettertypen en de punten die de regels in inhoudsopgaven opvullen.
* RTF: losse CR-regeleinden, lijsten met streepjes, tekst vóór de eerste alinea, tekst met accenten en CJK-tekst, tekst die verloren ging na een letterlijke backslash, en RTF opgeslagen als `.doc`.
* Word- en PowerPoint-bestanden met beschadigde containers die Word nog steeds opent.
* Word-tekst in bijgehouden wijzigingen, velden en tabelcellen.
* PowerPoint-links, dia's zonder tekst en emoji's.
* `<` en `&` in Word-, PowerPoint- en OpenDocument-tabelcellen.
* Met een wachtwoord beveiligde OpenDocument-bestanden uit de huidige LibreOffice.
* CHM-bestanden in hun codetabel, en HTML- en DAISY-bestanden in hun gedeclareerde codering.
* Gecomprimeerde DAISY-boeken waarvan de verwijzingen de verkeerde hoofdletters gebruiken, en DAISY 2.02-boeken waarvan alleen de eerste frase van een sectie werd gelezen.
* Manual pages die omleiden met `.so`.
* Markdown-frontmatter die als tekst werd gelezen.

##### macOS
* Navigatie naar het begin van een regel, activeren met het toetsenbord en kopieermeldingen.
* De contextmenuopdracht van VoiceOver opent het contextmenu van Paperback.
* Menusneltoetsen overstemmen niet langer de melding van wat ze doen.

##### iOS en Android
* iOS: starten wordt niet langer afgebroken terwijl grote boeken worden heropend.
* iOS: de app opent weer op het tabblad waarop je las, een tabblad sluiten leest het vorige boek niet langer voor, en Recente documenten behouden hun volgorde.
* iOS: audioboeken worden niet langer bij elke start opnieuw uitgepakt.
* iOS: regexregels in het uitspraakwoordenboek accepteren `\1`.
* Android: voorlezen van met een wachtwoord beveiligde documenten.
* Android: Vorige aan de bovenkant leest de eerste alinea niet langer opnieuw en tekstmodus springt niet langer bij het scrollen.
* Android: minder batterijgebruik tijdens lezen en pauzeren.

### Versie 1.0

1.0 is de eerste release op alle vijf de platforms: Windows, macOS, Linux, iOS en Android, met de iOS- en Android-apps in de App Store en op Google Play.

#### Toegevoegd

##### Algemeen
* Linux-ondersteuning, als AppImage of tar.gz, met desktopintegratie zodat documenten vanuit je bestandsbeheerder worden geopend.
* Markeer het begin van een selectie met `Alt+F9`, kopieer alles van daar tot waar je bent uitgekomen met `Alt+F10` en ga terug naar de markering met `Alt+Shift+F9`, om een lang stuk tekst te kopiëren zonder er met shift+pijltjes doorheen te hoeven gaan. Alle drie staan onder Extra > Selecteren en kopiëren.
* De sneltoets `=` meldt nu naast het percentage ook de pagina, bijvoorbeeld "15%, pagina 30", en blijft zoals het was bij documenten zonder paginanummers.
* Het venster Over toont nu de licentie van Paperback en alle vertalers.
* Een Oekraïense vertaling.

##### Nieuwe formaten
* Comicarchieven (`.cbz`).
* M4B-audioboeken, opgesplitst in hun hoofdstukken.
* Manual pages, zowel `man` als BSD `mdoc`, al dan niet met gzip gecomprimeerd.
* MP3-audioboeken, opgesplitst in hoofdstukken als het bestand die heeft.
* reStructuredText-documenten.
* Windows Write-bestanden (`.wri`).
* WinHelp-bestanden (`.hlp`).
* Word 6- en Word 95-documenten.

##### OCR
* Gescande PDF-pagina's kunnen nu worden herkend met de OCR die in Windows en macOS is ingebouwd. Druk op `Enter` op een gescande pagina om die te herkennen, of gebruik Bulk-OCR (`Ctrl+Shift+O`) voor een reeks pagina's.

##### Navigatie
* MathML-formules in EPUB en HTML worden weergegeven als AsciiMath met behulp van MathCAT. Gebruik `M` of `Shift+M` om door formules te navigeren, en daarna `Enter` of `Spatie` om de oorspronkelijke MathML te openen in de formuleweergave.
* Een knop Alles zoeken in het zoekvenster, die elke regel met een overeenkomst opsomt zodat je direct naar de gewenste kunt springen.
* De weergaven Tabellen, Lijsten en Pagina's in de elementenlijst (`F7`).
* Ga naar regel, Ga naar pagina en Ga naar percentage accepteren nu `+n` en `-n` om relatief ten opzichte van je huidige positie te navigeren.
* EPUB-, MOBI- en CHM-boeken zonder eigen koppen krijgen nu kopnavigatie op basis van hun inhoudsopgave.
* KF8-boeken (AZW3) ondersteunen nu sectienavigatie.
* EPUB-pagina's die alleen uit een afbeelding bestaan, tonen daar nu een regel voor, zodat je erop kunt landen in plaats van er direct voorbij te gaan.

##### Audioboeken
* Bediening van de afspeelsnelheid, van halve snelheid tot drie keer zo snel. Gebruik `Ctrl+Shift+.` en `Ctrl+Shift+,`, of het menu Extra.
* Bladwijzers en notities in boeken met alleen audio onthouden nu het exacte tijdstip waarop je ze hebt gezet.
* Volgende en vorige positie (`Alt+Links` en `Alt+Rechts`) werken nu in audioboeken.
* De voortgang in een audioboek wordt nu gemeten aan de hand van de opname, zodat Ga naar percentage en de statusbalk overeenkomen met hoe ver je werkelijk bent.

##### Recente documenten
* Een item Recente documenten wissen in het submenu Recente documenten.

##### PDF-documenten
* Een instelling om elke regel van een PDF apart te houden, in plaats van ze samen te voegen tot alinea's.
* Afbeeldingen en figuren in PDF's worden nu gemeld.
* PDF's die wel leesstructuur bevatten maar geen van hun afbeeldingen taggen, melden die afbeeldingen nu, in plaats van ze helemaal uit het boek weg te laten.

##### Webweergave
* Elk document kan nu in de webweergave worden geopend, niet alleen EPUB, HTML en Markdown.

##### Leesbaarheid
* Koppen worden nu weergegeven in een grootte die past bij hun niveau, en afbeeldingen en tabellen staan los van de tekst eromheen.

##### pb
* `pb --list-formats` toont elk formaat dat pb kan lezen.
* pb meldt nu welk bestand het niet kon lezen, en waarom.

#### Opgelost

##### Algemeen
* Een boek dat bij het opstarten wordt heropend, is nu meteen te lezen, in plaats van stil te blijven tot het gesloten en opnieuw geopend werd.
* Een document waarvan het bestand ontbreekt, kan nu uit Alle documenten worden verwijderd, in plaats van in de lijst te blijven staan hoe vaak je ook bevestigt.
* Een crash bij het afsluiten van Paperback opgelost.
* Paperback verbergt het venster bij het afsluiten nu meteen, in plaats van het op het scherm te laten staan terwijl het opslaat.
* Grote boeken met weinig opmaak worden nu in ongeveer de helft van de tijd geopend.
* Meldingen na het kiezen van een menu-item, zoals "Dit document heeft geen audio", worden niet langer door de schermlezer afgebroken voordat je ze hoort.
* Na het openen van een document blijft 'Laatst gesloten heropenen' niet langer ingeschakeld wanneer er niets te heropenen valt.
* Paperback blijft niet langer documenten uit je lijst met recente documenten proberen die verdwenen zijn, en beperkt hoeveel recente documenten het opslaat.
* Het oude INI-instellingenbestand wordt nu verwijderd zodra het naar het nieuwe formaat is overgezet.
* De titels van de vensters voor lettertype en kleur, en het menu Exporteren als in het Vietnamees, zijn nu vertaald.
* Na het bijwerken komt het opnieuw gestarte venster nu naar voren, in plaats van achter alle andere vensters in Alt+Tab te blijven staan.
* Automatische terugloop wordt nu direct toegepast op grote documenten, in plaats van het hele document opnieuw te laden.

##### Navigatie
* `Alt+Links` gaat nu terug naar de plek waar je vandaan sprong, in plaats van naar een oudere positie.
* Bladwijzergeluiden worden nu alleen afgespeeld wanneer je over een bladwijzer heen gaat, niet wanneer je op de regel landt waarop die staat.
* Bij het sluiten van de inhoudsopgave, de elementenlijst en de Ga naar-vensters kom je nu direct op de gekozen regel terecht, in plaats van te moeten wachten tot de schermlezer het venster opnieuw heeft voorgelezen.
* Ga naar regel, Ga naar pagina en Ga naar percentage weigeren nu getallen buiten het document, in plaats van stilletjes ergens anders heen te gaan.
* Wanneer een document geen pagina's heeft, kapt NVDA de melding niet meer af.
* Op OK drukken in de inhoudsopgave zonder te navigeren gaat nu naar het item dat al geselecteerd was.
* De inhoudsopgave, de elementenlijst en de bladwijzerlijst haperen of bevriezen niet meer bij boeken met duizenden items.
* Pijl omhoog en pijl omlaag onthouden hun kolom nu per document, in plaats van die mee te nemen wanneer je van tabblad wisselt.

##### Audioboeken
* Voor het afspelen van audio wordt op macOS nu `Control+Spatie` gebruikt, omdat `Command+Spatie` van Spotlight is.

##### PDF-documenten
* Opgelost dat PDF's die uit Apple Pages zijn geëxporteerd als platte tekst werden gelezen, zonder de koppen en lijsten waarmee ze zijn geschreven.
* Opgelost dat PDF-alinea's en -koppen bij elke regel werden opgesplitst en woorden bij spaties uit elkaar vielen.
* Opgelost dat genummerde PDF-koppen tot één kop werden samengevoegd.
* Opgelost dat PDF's waarvan de structuur naar geen enkele tekst leidt, leeg werden geopend.
* Regels in een monospacelettertype, zoals code, worden niet langer samengevoegd tot alinea's.
* Kop- en voetteksten worden niet langer op elke pagina van PDF's zonder tags voorgelezen.
* PDF's die hun kop- en voetteksten als gewone tekst taggen, herhalen niet langer op elke pagina de titel en het paginanummer tussen twee alinea's.
* PDF's tonen nu hun echte titel in plaats van hun bestandsnaam.

##### MOBI/AZW3-boeken
* Grote MOBI-boeken lopen niet langer vast op een tekort aan geheugen en worden niet langer afgekapt na 20 MB.
* MOBI- en AZW3-boeken worden nu veel sneller geopend.
* Opgelost dat MOBI-boeken hun hoofdstuklijst kwijtraakten.
* Verminkte tekst opgelost op de plekken waar MOBI-boeken van het ene record naar het volgende overgaan.

##### Webweergave
* De webweergave laadt een enorm boek niet langer in één keer helemaal.
* De webweergave toont documenten nu in hun geheel wanneer de lezer ze in hun geheel toont, in plaats van slechts een deel ervan.

##### Overige formaten
* FictionBook-boeken (.fb2) in windows-1251, en dat zijn de meeste, worden nu geopend in plaats van helemaal niet gelezen te kunnen worden.
* FictionBook-boeken die een namespace of een HTML-entiteit gebruiken die ze nooit hebben gedeclareerd, worden nu geopend in plaats van als beschadigd te worden geweigerd.
* Boeken in verouderde tekstcoderingen worden nu veel sneller geopend.
* Opgelost dat sommige Chinese tekstbestanden als verminkte tekst werden geopend.
* Met een wachtwoord beveiligde OpenDocument-bestanden vragen nu om hun wachtwoord, in plaats van als beschadigd te worden gemeld.
* Met een wachtwoord beveiligde klassieke PowerPoint-bestanden worden nu geopend, en klassieke PowerPoint-dia's raken hun tekst niet meer kwijt.
* Plattetekstbestanden die met de extensie `.rtf` zijn opgeslagen, worden nu als tekst geopend, in plaats van te mislukken met een foutmelding.
* RTF-opmaakcodes verschijnen niet langer als tekst.

#### iOS en Android

De iOS- en Android-apps openen elk formaat dat de desktopversie ondersteunt, en bevatten:

* Voorlezen, met je eigen keuze van stem, snelheid en toonhoogte; een regelaar voor de spraaksnelheid direct op de leesbalk; en een optionele pauze tussen alinea's.
* Afspelen van DAISY-, M4B- en MP3-audioboeken, dat doorgaat op de achtergrond en vanaf het vergrendelscherm.
* Navigatie per kop, pagina, link, tabel, lijst en meer vanaf de leesbalk, plus de inhoudsopgave en Zoeken.
* Een slaaptimer, woordenaantal en documentexport, plus een uitspraakwoordenboek op iOS. Op iOS loopt exporteren via het deelmenu, zodat een boek naar een andere app of naar Bestanden kan, in een ander formaat of precies zoals het is.
* Opties voor tekstgrootte, afstand en tekst met hoog contrast.
* Sneltoetsen die overeenkomen met de desktopversie.

### Versie 0.9.2
* Audioboeken laten je schermlezer niet langer een reeks spaties voorlezen wanneer je het tekstveld focust.
* Audioboeken noemen nu de bestandsnaam wanneer je er per sectie doorheen gaat.
* Audioboeken melden nu hun werkelijke lengte, in plaats van te beweren dat elk bestand erin 24 uur duurt.
* Het sluiten van de webweergave met Escape geeft geen debugmelding meer nadat je er een link in hebt gevolgd.
* Kopiëren na Alles selecteren geeft je nu het hele document, in plaats van alleen het deel dat op dat moment geladen is.
* Zoeken gaat nu direct naar de gevonden regel, in plaats van je te laten wachten tot de schermlezer het venster opnieuw heeft voorgelezen wanneer de focus naar het boek terugkeert.
* Opgelost dat EPUB's met een verdwaald ZIP64-blok weigerden te openen met "Invalid local file header".
* Opgelost dat lange documenten naar het begin terugsprongen terwijl een schermlezer ze aan het voorlezen was.
* Links in de webweergave brengen je nu naar de sectie waarnaar ze verwijzen, in plaats van te mislukken met "File not found".
* De automatische melding "Document opnieuw geladen" onderbreekt je schermlezer niet langer midden in een zin, maar wacht tot die klaar is met wat hij aan het zeggen was.
* Het tabblad Algemeen van het venster Instellingen doorloopt zijn opties met Tab nu in de volgorde waarin ze op het scherm staan, met het updatekanaal direct na de optie voor het controleren op updates.
* Windows toont nu altijd "Paperback" in het menu Openen met, in plaats van de volledige omschrijving van het programma.
* Woordenaantal en Documentinformatie tonen nu hoeveel bestanden een audioboek bevat en hoe lang het in totaal duurt.

### Versie 0.9.1
* Bladwijzer- en notitiegeluiden worden nu afgespeeld op macOS.
* DAISY-boeken spelen hun audio nu af op macOS, in plaats van te openen en hun tijdlijn in stilte bij te houden.
* Opgelost dat gekrulde aanhalingstekens, gedachtestreepjes en vergelijkbare tekens uit RTF-documenten verdwenen en daarbij de omringende woorden aan elkaar plakten.
* Opgelost dat RTF-afbeeldingen hun ruwe gegevens als verminkte tekst in het document lekten.
* Opgelost dat het submenu Recente documenten verouderde items behield totdat iets anders het toevallig opnieuw opbouwde.
* De sneltoetsletters zijn terug in elke vertaling, zodat de Russische menu's weer met het toetsenbord te bedienen zijn.
* Grote CHM-documenten worden nu tot zeven keer sneller geopend.
* Geopende documenten worden nu bij Windows geregistreerd, zodat ze verschijnen in de jumplist van de taakbalk en in de lijst met recente items van het startmenu.
* Opties is hernoemd naar Instellingen, in lijn met de mobiele apps en, op macOS, de platformconventie.
* Paperback onthoudt nu de positie, grootte en gemaximaliseerde staat van het venster tussen sessies.
* Meervoudsvormen worden nu vertaald, zodat berichten die dingen tellen goed leesbaar zijn in talen die meer dan één vorm nodig hebben.
* Het selecteren van de ncc.html van een DAISY-boek opent nu het volledige audioboek in plaats van alleen de tekst.
* De actienamen in het venster Toetsenbordsneltoetsen aanpassen kunnen nu worden vertaald.
* De documenttitel staat nu vooraan in de titelbalk, zodat geopende boeken in de taakbalk en Alt+Tab uit elkaar te houden zijn.
* Het updatevenster is nu vertaald.

### Versie 0.9.0

#### Toegevoegd

##### Algemeen
* Een terminalprogramma, pb genaamd, om snel elk door Paperback ondersteund formaat om te zetten naar HTML, Markdown of platte tekst.
* Een optie om documenten opnieuw te laden die door andere programma's op de schijf zijn gewijzigd.
* Een optie Bron weergeven om de bron van een document in een nieuw tabblad te openen, bijvoorbeeld handig voor het bewerken van Markdown.
* Documenttekst wordt nu gepagineerd, wat betekent dat je boeken met tientallen miljoenen woorden nu in slechts een paar seconden kunt laden. Meld het als je hierbij iets vreemds tegenkomt.

##### Platformondersteuning
* Ondersteuning voor Windows op ARM64!
* Native ondersteuning voor macOS!
* Een optie voor volledig scherm.

##### Venster Alle documenten
* Een knop Terugvinden voor ontbrekende boeken waarvan alleen het pad is gewijzigd.
* Een statusfilter en een statusbalk, zodat je op documentstatus kunt filteren en kunt zien hoeveel documenten er worden getoond en geselecteerd zijn.
* De sneltoets `Ctrl+Shift+A` om de selectie van alle documenten op te heffen.

##### Opties en leesbaarheid
* Een tabblad Leesbaarheid, met de volgende opties:
    * Automatische terugloop (verplaatst vanuit Algemeen);
    * Tabellen in de tekst weergeven (nieuw in deze release, zie hieronder);
    * Lettertype;
    * Achtergrondkleur;
    * Regelafstand;
    * Alinea-afstand;
    * Tekenafstand;
    * Tekstuitlijning.
* Een menu-item voor automatische terugloop met bijbehorende sneltoets.
* Een schakeloptie om te bepalen hoe je tabellen wilt laten weergeven, en de weergave van tabellen is gelijkgetrokken voor alle documenten.

##### Navigatie
* Ondersteuning voor navigeren per container.
* Een optie om de cursor automatisch naar het begin van de regel te verplaatsen bij het navigeren tussen regels, vergelijkbaar met de bladermodus van schermlezers.
* De sneltoets = om je huidige percentage in een document te melden.

##### Bladwijzers
* Tijdelijke bladwijzers: je kunt er één per document hebben, en ze blijven bewaard. Gebruik de schuine streep om er een in te stellen en de backslash om ernaartoe te springen.

##### Woordenaantal
* Geschatte leestijd in het woordenaantalvenster, plus de mogelijkheid om je leessnelheid in te stellen zodat dit getal echt nuttig is.
* Als er een selectie actief is wanneer je het woordenaantalvenster opent, wordt nu getoond hoeveel woorden je hebt geselecteerd.

##### Sneltoetsen
* De mogelijkheid om elke sneltoets in de applicatie aan te passen via een eenvoudig venster.
* Een instelbare sneltoets om Paperback vanuit het systeemvak te herstellen.

##### Talen
* Nederlands, Fins en Pools.

##### Exporteren
* Het menu-item Exporteren is uitgebreid zodat je naast platte tekst ook naar HTML en Markdown kunt exporteren.

##### Updater
* Een knop Annuleren in het venster dat tijdens het bijwerken wordt getoond.
* De updater controleert nu of er niet met het gedownloade bestand is geknoeid.

##### Webweergave
* De webweergave wordt nu geopend op je huidige leespositie.

##### DAISY-boeken
* Ondersteuning voor DAISY 2.0-boeken.
* Ondersteuning voor het afspelen van DAISY 2.02-audio.

##### Audioboeken
* De mogelijkheid om audioboeken af te spelen, momenteel met ondersteuning voor zowel DAISY-audio (inclusief DAISY-audio + tekst) als ZIP's met audiobestanden.
* Sneltoetsen en menu-items om de audio af te spelen/te pauzeren, vooruit en terug te spoelen en de spoelstap aan te passen.
* Opties om de leescursor te synchroniseren met het afspelen van de audio, de spoelstap in te stellen en te kiezen of spoelen voorbij het einde van een hoofdstuk verdergaat in het volgende.

##### CHM-documenten
* Ondersteuning voor lijsten, lijstitems, figuren en afbeeldingen.

##### PowerPoint
* PowerPoint-documenten ondersteunen nu tabellen.

#### Opgelost

##### Algemeen
* Documenten in verouderde CJK-coderingen, zoals GBK, Big5 en Shift_JIS, worden nu correct weergegeven in plaats van als een brij mojibake.
* Opgelost dat 'Laatst gesloten heropenen' de meegeleverde handleiding probeerde te heropenen.
* Opgelost dat je geselecteerde tabblad niet goed de focus kreeg na het opnieuw starten van Paperback.
* De omgang van Paperback met bestanden op Windows-netwerkschijven: 'Bestandslocatie openen' focust het bestand nu correct op de netwerkopslag, en de paden bevatten geen vreemde tekens meer.
* .paperback-bestanden worden bij het heropenen van documenten niet langer geforceerd geladen; in plaats daarvan wordt je om bevestiging gevraagd wanneer er een wordt gevonden.
* Bovenliggende map openen focust nu het betreffende bestand in de Verkenner.
* Bij het openen van de handleiding wordt nu je gekozen taal gerespecteerd.
* De gebruikersinterface van Paperback wordt nu goed geschaald op schermen met hoge DPI.
* Het menu wordt nu correct bijgewerkt, en de focus gaat naar het tekstbesturingselement, bij het openen van de help in Paperback.
* Overgestapt op een veel veiligere IPC-methode op Windows.
* De titel van het actieve document wordt nu voorgelezen bij het wisselen tussen tabbladen.
* Minder geheugengebruik bij grote documenten door de interne indextabellen per teken te halveren.

##### Venster Alle documenten
* Opgelost dat Escape de vensters Documentinformatie en Alle documenten niet sloot.
* Opgelost dat de titelbalk niet werd bijgewerkt na het sluiten van een document vanuit het venster Alle documenten.
* Readme.html wordt niet langer aan je lijst met alle documenten toegevoegd wanneer je die opent via Shift+F1.
* Het verwijderen van documenten uit het venster met recente documenten sluit nu ook hun actieve tabblad.
* Je zoekfilter blijft nu behouden na het verwijderen van een document.

##### Navigatie
* Opgelost dat paginanavigatie in sommige situaties de verkeerde regeltekst meldde.
* Opgelost dat Ga naar regel, Ga naar pagina en Ga naar percentage je cursor in grote documenten op de verkeerde positie plaatsten.
* Opgelost dat Zoeken en Volgende zoeken in grote documenten geen rekening hielden met het geladen documentvenster.

##### Bladwijzers
* Bladwijzer-/notitiegeluiden zouden nu alleen nog moeten worden afgespeeld wanneer je over een woord navigeert dat er een bevat.

##### Leesbaarheid
* Opgelost dat het toepassen van automatische terugloop je naar het begin van je document schoot.

##### Webweergave
* Opgelost dat het webweergavevenster niet in grootte kon worden aangepast en heel klein opende.
* Afbeeldingen zouden nu correct moeten worden weergegeven in de ingesloten webweergave.

##### Updater
* De updater toont nu correct de inhoud van Markdown-codetags in releaseopmerkingen.

##### DAISY-boeken
* Opgelost dat DAISY-boeken onjuiste informatie in de statusbalk toonden.
* Het laden van DAISY-boeken met onjuiste coderingsdeclaraties opgelost.

##### RTF-documenten
* Het verwerken van RTF-documenten met niet-Latijnse tekens opgelost.
* RTF `\pict`-groepen opgelost, zodat ingesloten afbeeldingsgegevens niet langer in de documenttekst lekken.

##### Mobi/AZW3-boeken
* Opgelost dat filepos-ankers in Mobi-boeken HTML-tags opsplitsten en rommel in de boektekst zetten.
* Links in klassieke Mobi-boeken opgelost.
* Het verwerken van AZW3 sterk verbeterd.

##### Word-documenten
* Opgelost dat Word-documenten met taalspecifieke stijlnamen hun koppen niet goed weergaven.

##### HTML/XHTML-documenten
* Opgelost dat dl-, dt- en dd-elementen geen regeleinden opleverden in XHTML-documenten.

##### PDF-documenten
* Paperback valt bij PDF's met onjuiste tags nu terug op het uitlezen als platte tekst.
* PDF-documenten met besturingstekens in hun titel en/of bladwijzers laten Paperback niet langer crashen bij het openen.

### Versie 0.8.5
* Paginaondersteuning toegevoegd aan EPUB-boeken.
* Ondersteuning toegevoegd voor versleutelde Microsoft Office-documenten. Momenteel worden klassiek Word, modern Word en modern PowerPoint ondersteund; klassiek PowerPoint is gepland voor de toekomst.
* Ondersteuning toegevoegd voor klassieke Microsoft Word-documenten!
* Ondersteuning toegevoegd voor klassieke PowerPoint-presentaties!
* Ondersteuning toegevoegd voor mobi- en AZW3-boeken!
* Ondersteuning toegevoegd voor PDF-bestanden met tags!
* De sneltoets Ctrl+Q toegevoegd om de app af te sluiten.
* Ondersteuning toegevoegd voor gecomprimeerde boeken van Bookshare (zowel DAISY als Word)!
* Alternatieve tekst voor ingesloten afbeeldingen wordt nu correct getoond.
* CHM-documenten ondersteunen nu correct de navigatie via interne links.
* Opgelost dat 'ga naar pagina' er 1 naast zat.
* Opgelost dat de Escape-toets niet werkte om het venster 'Openen als' te sluiten.
* Opgelost dat het contextmenu van de lezer niet verscheen bij rechtsklikken of met de toets Toepassingen.
* Opgelost dat soms het verkeerde document de focus kreeg bij het openen van documenten vanaf de terminal.
* PDF's die alleen uit afbeeldingen bestaan, worden weer gedetecteerd en je wordt op hun bestaan gewezen.
* Het is nu mogelijk om door afbeeldingen en figuren te navigeren met respectievelijk g/shift+g en f/shift+f.
* Paperback respecteert nu je instelling voor de donkere modus van de applicatie.
* Ondersteuning voor DAISY XML verwijderd, omdat dit niet langer nodig is.
* Teruggeschakeld naar de native Win32-navigatie op eerste letter in de boomstructuur van de inhoudsopgave.
* Het foutvenster bij laden toont nu meer gedetailleerde foutmeldingen.
* De webweergave wordt nu veel sneller en soepeler geopend.

### Versie 0.8.2
* Paginaondersteuning toegevoegd aan RTF-documenten!
* Een fout opgelost waarbij het openen van de webweergave in EPUB's met externe links deze automatisch activeerde.
* Een fout opgelost waarbij de RTF-verwerker in zeldzame gevallen geen spatie tussen woorden plaatste.
* Opgelost dat alinea's in sommige PDF-documenten werden opgesplitst in meerdere korte regels.
* PDF-documenten hebben nu basisondersteuning voor link- en kopnavigatie!
* RTF-tabs en regeleinden worden nu exact weergegeven zoals ze in het document voorkomen.
* Teruggeschakeld naar de beproefde pdfium-bibliotheek voor het verwerken van PDF's, waardoor PDF-weergave weer veel betrouwbaarder is.

### Versie 0.8.1
* Ctrl+Shift+T toegevoegd om het laatst gesloten document te heropenen.
* Het venster Alle documenten ondersteunt nu het selecteren van meerdere documenten om in één keer te openen.
* Enkele fouten in de RTF-verwerker opgelost.
* Opgelost dat bestandspaden met niet-ASCII-tekens (zoals het Bosnische š, č, ć, ž) beschadigd raakten bij het openen van een bestand via een tweede Paperback-instantie.
* Opgelost dat PDF-tekst in de verkeerde volgorde werd voorgelezen en dat er onjuiste spaties rond woorden met hoofdletters stonden.
* Opgelost dat het laden van documenten traag was bij het openen van grote bestanden.
* De lokalisatie van de knoppen Ja/Nee in bevestigingsvensters opgelost.

### Versie 0.8.0
* Japanse, vereenvoudigd Chinese en Vietnamese vertalingen toegevoegd!
* Een automatische updater toegevoegd die je huidige geïnstalleerde versie van Paperback vervangt in plaats van alleen de nieuwe versie te downloaden!
* Optionele geluidsfeedback toegevoegd bij het bereiken van een bladwijzer of notitie, met dank aan Andre Louis voor de geluiden!
* Ondersteuning voor RTF-documenten toegevoegd!
* Ondersteuning toegevoegd voor DAISY XML-documenten.
* Ondersteuning toegevoegd voor Flat OpenDocument-tekstbestanden!
* Ondersteuning toegevoegd voor Flat OpenDocument-presentaties!
* Ondersteuning toegevoegd voor scheidingen met s en shift+s.
* Elke navigatie van meer dan 300 tekens wordt nu automatisch toegevoegd aan je navigatiegeschiedenis.
* Het herstellen van het venster van Paperback vanuit het systeemvak gerepareerd.
* Opgelost dat Markdown-documenten ruwe tekst toonden in plaats van weergegeven HTML in de webweergave.
* Opgelost dat tabellen niet goed werden weergegeven in Markdown-bestanden.
* PDF's die alleen uit afbeeldingen bestaan, waarschuwen je nu bij het laden over hun bestaan.
* Versie-informatie wordt nu correct ingesloten in het uitvoerbare bestand van Paperback.
* Het optievenster opgesplitst in tabbladen voor eenvoudig gebruik en navigatie.
* Overgestapt op Hayro voor het verwerken van PDF's, wat zorgt voor meer betrouwbaarheid, snelheid en minder DLL's.
* De volledige app herschreven in Rust. De nieuwe codebase is veiliger, laadt documenten sneller en is eenvoudiger te onderhouden en uit te breiden.
* Het contextmenu van het tekstbesturingselement bevat nu lezerspecifieke acties in plaats van algemene items zoals knippen en plakken.

### Versie 0.7.0
* Tabelondersteuning toegevoegd voor op HTML en XHTML gebaseerde documenten! Navigeer tussen tabellen met T en Shift+T, en druk op Enter om er een in een webweergave te bekijken.
* Een eenvoudige webweergavefunctie toegevoegd! Druk op Ctrl+Shift+V om de huidige sectie van je document te openen in een webgebaseerde renderer, handig voor inhoud zoals complexe opmaak of codevoorbeelden.
* Een Russische vertaling toegevoegd, met dank aan Ruslan Gulmagomedov!
* Een knop Alles wissen toegevoegd aan het venster Alle documenten.
* De updatecontrole toont nu releaseopmerkingen wanneer er een nieuwe versie beschikbaar is.
* Opgelost dat het venster werd hersteld vanuit het systeemvak.
* De vertalingen van de knoppen Ja/Nee in bevestigingsvensters opgelost.
* Het laden van configuraties bij uitvoeren als administrator opgelost.
* De verwerking van opmerkingen in XML- en HTML-documenten opgelost.
* Het verwerken van de inhoudsopgave in EPUB 2-boeken opgelost.
* Het navigeren naar het volgende item met dezelfde letter in de inhoudsopgave opgelost.
* Opgelost dat het zoekvenster niet goed verborgen werd bij gebruik van de knoppen volgende/vorige.
* Opgelost dat EPUB-inhoudsopgaven je af en toe naar het verkeerde item brachten.
* Diverse problemen met de verwerking van witruimte in XML, HTML en pre-tags opgelost.
* Een off-by-onefout in de linknavigatie opgelost.
* Opgelost dat sommige boeken volgwitruimte op hun regels hadden.
* Diverse verwerkingsproblemen opgelost.
* Bladwijzergerelateerde menu-items en de elementenlijst worden nu correct uitgeschakeld wanneer er geen document open is.
* De verwerking van lijsten in diverse documentformaten verbeterd.
* De vertaalworkflow voor bijdragers verbeterd.
* Veel interne refactors, waarbij het grootste deel van de bedrijfslogica van de applicatie van C++ naar Rust is verplaatst voor betere prestaties en onderhoudbaarheid.

### Versie 0.6.1
* Ondersteuning voor met een wachtwoord beveiligde PDF's toegevoegd!
* Een zeer eenvoudige functie 'ga naar vorige/volgende positie' toegevoegd. Als je op Enter drukt op een interne link en je cursor verplaatst wordt, wordt die positie nu onthouden en kun je er met alt+pijl links/rechts naartoe navigeren.
* Een elementenlijst toegevoegd! Momenteel toont deze alleen een boomstructuur van alle koppen in je document of een lijst met links, maar er zijn plannen om dit in de toekomst uit te breiden.
* Een optie toegevoegd om Paperback standaard in gemaximaliseerde modus te starten.
* Opgelost dat links in sommige EPUB-documenten niet goed werkten.
* Het verwerken van EPUB-inhoudsopgaven met relatieve paden opgelost.
* Opgelost dat sommige EPUB-documenten geen titel of auteur toonden.
* Opgelost dat de titels van sommige EPUB-hoofdstukken niet goed verschenen in het inhoudsopgavevenster.
* Opgelost dat je de spatiebalk niet kon gebruiken om de knoppen OK/Annuleren in het inhoudsopgavevenster te activeren.
* De verwerking van koppen in Word-documenten verbeterd.
* Je krijgt nu gesproken feedback als de lijst met recente documenten leeg is wanneer je het venster probeert te openen.

### Versie 0.6.0
* Een nieuwe optie om het Ga-menu in een veel compactere vorm te tonen, is toegevoegd aan het optievenster en is standaard ingeschakeld.
* Een optie toegevoegd om navigatie via structuurelementen te laten doorlopen.
* Een optie toegevoegd aan het menu Extra om de map te openen die het momenteel gefocuste document bevat.
* Een vrij eenvoudig, maar zeer effectief updatesysteem toegevoegd.
* Een eenvoudige slaaptimerfunctie toegevoegd, bereikbaar met Ctrl+Shift+S.
* Ondersteuning toegevoegd voor het verwerken van FB2-e-books!
* Ondersteuning toegevoegd voor het verwerken van OpenDocument-presentaties!
* Ondersteuning toegevoegd voor het verwerken van OpenDocument-tekstbestanden!
* Bladwijzers kunnen nu een hele regel markeren of slechts een opgegeven stuk tekst. Als er geen selectie actief is wanneer je een bladwijzer plaatst, is het gedrag zoals vóór 0.6 en wordt de hele regel gemarkeerd. Selecteer je echter tekst, dan wordt alleen die tekst in de bladwijzer opgenomen.
* Bladwijzers kunnen nu optionele tekstnotities bevatten! Navigeer tussen bladwijzers met notities met N en Shift+N, of open het bladwijzervenster met alle bladwijzers, alleen notities of alleen niet-notities geselecteerd via specifieke sneltoetsen.
* Bladwijzers in het bladwijzervenster hebben niet langer een vervelend voorvoegsel "bladwijzer x".
* EPUB-boeken met HTML-inhoud die zich voordoet als XML worden nu correct verwerkt.
* Het laden van grote Markdown-documenten opgelost.
* Opgelost dat het indrukken van de spatiebalk in de boomstructuur van de inhoudsopgave de knop OK activeerde.
* De verwerking van witruimte aan het begin van pre-tags in zowel HTML- als XHTML-documenten opgelost.
* Opgelost dat het tekstbesturingselement soms de focus niet terugkreeg bij terugkeer naar het venster van Paperback.
* Opgelost dat het tekstveld in het venster 'ga naar percentage' de waarde van de schuifregelaar niet bijwerkte.
* De weergave van aangepaste HTML-ID's in Markdown-documenten opgelost.
* HTML in Markdown-codeblokken wordt nu correct weergegeven.
* Bij het laden van een boek via de terminal terwijl er al een Paperback-instantie draait, krijg je geen foutmelding meer als het laden van je document langer dan 5 seconden duurt.
* Bij het uitvoeren van Paperback als administrator wordt de configuratie nu correct geladen en opgeslagen.
* Het is nu mogelijk om een bladwijzer rechtstreeks vanuit het bladwijzervenster te verwijderen.
* Het is nu mogelijk om je bladwijzers en leespositie voor een bepaald document te importeren en exporteren. Het gegenereerde bestand krijgt de naam van het bestand met de extensie .paperback. Als zo'n bestand bij het laden in dezelfde map als een bestand wordt gevonden, wordt het automatisch geladen. Anders kun je ze handmatig importeren via een item in het menu Extra.
* Links in documenten worden nu volledig ondersteund! Gebruik k en shift+k om er voor- en achteruit doorheen te gaan, en druk op Enter om er een te openen/activeren.
* Veel interne refactors, waardoor de app sneller en het binaire bestand kleiner wordt.
* Markdown-inhoud wordt nu voorbewerkt om CommonMark-compatibel te zijn vóór weergave.
* Navigatie per lijst en per lijstitem wordt nu volledig ondersteund! Gebruik L en Shift+L om per lijst te gaan, en I en Shift+I om door lijstitems te gaan.
* Numpad Delete werkt nu om documenten uit de tabbalk te verwijderen, naast de gewone Delete.
* Paperback kan nu optioneel minimaliseren naar je systeemvak! Deze optie is standaard uitgeschakeld, maar door deze in te schakelen plaatst de minimaliseeroptie in het systeemmenu Paperback in je systeemvak, waarna je het kunt herstellen door op het verschenen pictogram te klikken.
* Paperback is nu volledig vertaalbaar! De lijst met ondersteunde talen is momenteel vrij klein, maar groeit voortdurend!
* Paperback heeft nu een officiële website, op [paperback.dev](https://paperback.dev)!
* PPTX-documenten tonen nu een eenvoudige inhoudsopgave met alle dia's.
* Het volledige pad naar het geopende document wordt nu getoond in het documentinformatievenster.
* Het installatieprogramma bevat nu een optie om de handleiding na de installatie in je browser te bekijken.
* De lijst met recente documenten is sterk uitgebreid! In plaats van alleen de laatste 10 geopende documenten te tonen, toont deze nu een instelbaar aantal, terwijl de overige ooit geopende documenten toegankelijk zijn via een klein venster.
* Diverse kleine verbeteringen aan de verwerkers in het algemeen, waaronder het plaatsen van een lege regel tussen dia's in PPTX-presentaties, het oplossen van de verwerking van regeleinden binnen alinea's in Word-documenten, en het toevoegen van opsommingstekens aan lijstitems.

### Versie 0.5.0
* Ondersteuning voor Microsoft Word-documenten toegevoegd!
* Ondersteuning toegevoegd voor PowerPoint-presentaties!
* Opgelost dat bepaalde menu-items niet werden uitgeschakeld wanneer er geen documenten open waren.
* De oriëntatie van de schuifregelaar voor 'ga naar percentage' opgelost.
* De inhoudsopgave in EPUB-boeken met URL-gecodeerde bestandspaden en/of fragment-ID's opgelost.
* Opgelost dat witruimte op vreemde wijze uit XHTML-koppen werd verwijderd.
* De verwerking van witruimte in geneste pre-tags in HTML-documenten opgelost.
* HTML- en Markdown-documenten ondersteunen nu de inhoudsopgavefunctie! Wanneer je een HTML-/Markdown-document laadt, bouwt Paperback een eigen inhoudsopgave op basis van de koppenstructuur in je document en toont deze in het venster met ctrl+t.
* HTML-documenten hebben nu de titel zoals ingesteld in de titletag, indien aanwezig. Anders blijven ze de bestandsnaam zonder extensie gebruiken.
* Overgestapt van UniversalSpeech naar een liveregio om spraak te melden. Dit betekent dat er geen schermlezer-DLL's meer met het programma worden meegeleverd en dat meer schermlezers nu worden ondersteund, zoals Microsoft Verteller.
* Van ZIP-bibliotheek gewisseld om een breder scala aan EPUB-boeken te kunnen openen.
* Het venster dat vraagt of je je document als platte tekst wilt openen, is volledig vernieuwd en biedt nu de mogelijkheid om je document te openen als platte tekst, HTML of Markdown.
* Het venster 'ga naar percentage' bevat nu een tekstveld waarmee je handmatig een percentage kunt invoeren om naartoe te springen.
* De HTML-verwerker herkent nu dd, dt en dl als lijstelementen.
* De inhoudsopgave in EPUB-boeken wordt nu weer exact behouden.
* Met de unicode niet-afbrekende spatie wordt nu rekening gehouden bij het verwijderen van lege regels.
* Je wordt niet langer elke keer dat je een onbekend bestand laadt gevraagd hoe je het wilt openen, alleen de eerste keer.

### Versie 0.4.1
* Een optioneel startmenupictogram toegevoegd aan het installatieprogramma.
* De inhoudsopgave is nu in enkele gevallen overzichtelijker; bijvoorbeeld als je een onderliggend en een bovenliggend item met dezelfde tekst op dezelfde positie hebt, zie je nu alleen het bovenliggende item.
* De inhoudsopgave in bepaalde CHM-documenten opgelost.
* De inhoudsopgave in EPUB 3-boeken met absolute paden opgelost.
* CHM-documenten tonen nu hun titel zoals ingesteld in het metadatabestand.

### Versie 0.4.0
* Ondersteuning voor CHM-bestanden toegevoegd!
* Bladwijzerondersteuning toegevoegd! Je kunt zoveel bladwijzers in zoveel documenten plaatsen als je wilt. Je kunt er voor- en achteruit doorheen springen met b en shift+b, er een instellen met ctrl+shift+b, en een venster openen om naar een specifieke bladwijzer te springen met ctrl+b.
* Een installatieprogramma toegevoegd naast het draagbare ZIP-bestand! Het installatieprogramma installeert Paperback in je map Program Files en stelt automatisch bestandskoppelingen voor je in.
* Tekstbestanden met BOM's worden nu correct gedecodeerd, en de BOM wordt niet langer aan het begin van de tekst getoond.
* Veel meer informatie toegevoegd aan de statusbalk. Deze toont nu je huidige regel, teken en leespercentage.
* HTML-opmerkingen en de inhoud van script- en styletags worden niet langer in de tekstuitvoer getoond.
* Bij het doorgeven van een relatief pad aan Paperback in de terminal wordt dit nu correct opgelost.
* Verplaatsing via percentage wordt nu afgehandeld door een eigen op een schuifregelaar gebaseerd venster, bereikbaar met ctrl+shift+g.
* Documenten zonder bekende titels of auteurs hebben nu altijd een standaardwaarde.
* De logica voor het opslaan van de positie is nu veel slimmer en schrijft alleen naar de schijf wanneer dat absoluut noodzakelijk is.
* Het document dat de focus had toen je Paperback afsloot, wordt nu onthouden bij het opnieuw starten van de applicatie.
* Invoer in de vensters 'ga naar regel' en 'ga naar pagina' wordt nu strenger gecontroleerd.
* Inhoudsopgavenavigatie in EPUB 3-boeken met relatieve paden in hun manifest opgelost.

### Versie 0.3.0
* De inhoudsopgave in EPUB-boeken met URL-gecodeerde manifesten opgelost.
* Kopnavigatie in HTML-documenten met multibyte-Unicode-tekens opgelost.
* Hoog CPU-gebruik in documenten met lange titels opgelost, veroorzaakt door een regressie in wxWidgets.
* Het laden van UTF-8-tekstbestanden opgelost.
* Opgelost dat geneste inhoudsopgave-items in EPUB-boeken je cursor op de verkeerde positie plaatsten.
* Een crash bij het afsluiten van de applicatie in bepaalde gevallen opgelost.
* Een selectievakje toegevoegd aan het optievenster om tekstterugloop in of uit te schakelen!
* Het is nu mogelijk om te doneren aan de ontwikkeling van Paperback, via het nieuwe donatie-item in het menu Help of via de link 'sponsor this project' onderaan de hoofdpagina van de GitHub-repository.
* Markdown-documenten hebben nu altijd een titel, en Paperback zou nu vrijwel elk Markdown-bestand moeten kunnen laden.
* PDF-documenten hebben nu altijd een titel, zelfs als de metadata ontbreekt.
* Van PDF-bibliotheek gewisseld naar die welke in Chromium wordt gebruikt, wat zorgt voor veel betrouwbaarder PDF-verwerking in het algemeen.
* Je kunt nu slechts één instantie van Paperback tegelijk laten draaien. Als je paperback.exe met een bestandsnaam uitvoert terwijl het al draait, wordt dat document geopend in de reeds draaiende instantie.
* Je kunt nu op Delete drukken op een document in het tabbladbesturingselement om het te sluiten.

### Versie 0.2.1
* Het totale aantal pagina's toegevoegd aan het paginalabel in het venster 'ga naar pagina'.
* Tabben van de documentinhoud naar je lijst met geopende documenten toegestaan.
* Opgelost dat de kopsneltoetsen soms recente documenten openden als je er genoeg had.
* Paperback verwijdert nu onnodige zachte afbreekstreepjes uit de tekstuitvoer.
* Opgelost dat kopnavigatie je soms op het verkeerde teken plaatste.

### Versie 0.2.0
* Ondersteuning voor Markdown-documenten toegevoegd!
* Ondersteuning voor PDF-documenten toegevoegd, inclusief de mogelijkheid om tussen pagina's te navigeren!
* Sneltoetsen toegevoegd voor het navigeren per kop in HTML-inhoud, inclusief EPUB-boeken en Markdown-documenten. Deze sneltoetsen zijn ontworpen om te werken zoals een schermlezer.
* Het laden van EPUB's met URL-gecodeerde bestandsnamen in hun manifest opgelost.
* Het laden van EPUB 3-boeken met ingesloten XHTML opgelost.
* Er wordt nu een bericht uitgesproken als het document geen inhoudsopgave of secties ondersteunt, in plaats van dat de menu-items worden uitgeschakeld.
* Een menu met recente documenten toegevoegd! Dit bewaart momenteel je laatste 10 geopende documenten, en door op Enter te drukken op een ervan wordt het ter lezing geopend.
* Het zoekvenster volledig herschreven, waardoor het veel eenvoudiger te gebruiken is, met daarnaast een geschiedenis van je laatste 25 zoekopdrachten en ondersteuning voor reguliere expressies!
* Eerder geopende documenten worden nu onthouden bij het opnieuw starten van de applicatie. Dit is instelbaar via het nieuwe optie-item in het menu Extra.
* Shift+F1 toegevoegd om de handleiding rechtstreeks in Paperback zelf te openen.

### Versie 0.1.0
* Eerste release.
