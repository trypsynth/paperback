<!-- machine-translated from doc/changelog.md (source-hash: 1484ef05ce777b06; sections: c43d03e2,e4f1f136,8a420561,436e75b4,329278e6,f0374440,62e84dea,6bbe9088,19cc14d9,7ad955dc,3543aacf,4b749787,36d411fa,99db8b67,ce69b2d9,f9fbbaaa,80b572d9,2ddd81eb,4045d9a6,b99edfe2,e2f39871,0a55e308,d89c8565); please review and edit as needed -->

# Versiegeschiedenis

## Versie 1.4

### Toegevoegd

#### Boeken in meerdere versies
* Een EPUB die meer dan één versie van de tekst bevat, zoals een roman en de vertaling ervan, of een bijbel in meerdere vertalingen, opent in de versie voor jouw taal. Met `F8` en `Shift+F8` ga je naar de volgende en vorige versie en blijf je op dezelfde passage. Met `Ctrl+F8` (`Cmd+F8` op macOS) krijg je een lijst van alle versies. Paperback onthoudt de versie die je kiest, en je bladwijzers en notities gaan mee naar elke versie.
* Op iOS en Android openen deze boeken in de taal van je telefoon.

#### Android
* Een nieuwe look in de eigen kleuren van Paperback, met een warme Papierkleuren-pagina en een keuze uit een schreeflettertype voor boektekst.
* Een schakelaar Luisteren en Lezen onder de tabbladen vervangt de modusitems in het menu. Luisteren toont het hoofdstuk en een grotere passage, met een schuifregelaar door het boek.
* Lezen tekent de afbeeldingen van een boek, met hun beschrijvingen als bijschriften.
* Als er geen boek open is, vertelt Paperback wat het doet en biedt het Boek openen en Voorbeeldboek proberen aan.

#### Wiskunde
* Met Wiskunde tonen als, op het tabblad Documenten van Instellingen en in Instellingen op iOS en Android, worden formules weergegeven als AsciiMath, gewone woorden, Nemeth-braille of Unified English Braille. Voorlezen zegt ze altijd in woorden.
* Op iOS en Android opent tikken op een formule, of de actie Formule tonen, de formule afzonderlijk.

#### Lezen en selecteren
* `F6` selecteert bij elke druk meer: het woord, de zin, de regel, de alinea, de pagina en daarna het hele document. `Shift+F6` gaat een stap terug en `Ctrl+F6` leest de selectie voor. Op macOS en Linux is er geen regelstap.
* Extra > Selectie exporteren slaat alleen de tekst op die je hebt geselecteerd, als platte tekst, HTML of Markdown.
* Regellengte beperken, op het tabblad Uiterlijk van Instellingen, houdt regels op ongeveer het aantal tekens dat je kiest. Schermlezers lezen ook de kortere regels voor.
* Papierkleur gebruiken, bij de instelling voor de achtergrondkleur, geeft een warme pagina die past bij je tekstkleur.
* Afbeeldingen en figuren verbergen, op het tabblad Documenten van Instellingen en in Instellingen op iOS en Android, haalt afbeeldingen en hun beschrijvingen uit de tekst.
* Lege regels uit TXT- en RTF-documenten verwijderen, op dezelfde plekken, haalt elke lege regel weg. Laat dit uit voor boeken die alinea's alleen markeren met een lege regel, zoals die van Project Gutenberg.
* Op Windows en macOS voorkomt het uitschakelen van "Links in de tekst markeren", op het tabblad Documenten van Instellingen, dat schermlezers "link" zeggen terwijl je leest. Je kunt nog steeds naar links gaan en ze volgen.

#### Voorlezen
* Op Windows lezen SAPI 4-synthesizers, zoals Microsoft Sam, Mary en Mike, TruVoice en IBM ViaVoice, voor. Zodra er een is geïnstalleerd, is SAPI 4 een eigen engine op het tabblad Audio van Instellingen. Als een oude synthesizer crasht, blijft je boek open en gaat het lezen door.
* Op Windows staan 32-bits SAPI 5-stemmen samen met de andere onder SAPI 5. In de naam van elke stem staat of hij 32-bits of 64-bits is, en met een selectievakje verberg je de 32-bits stemmen die ook een 64-bits versie hebben.

#### Braille
* Engelse braillebOeken worden geopend in de code waarin ze zijn geschreven, EBAE of UEB. Als Paperback de code van een boek verkeerd kiest, kies je de juiste code via Beeld > Braillecode.
* Vet, cursief en onderstreept in braillebOeken worden getoond en blijven behouden in HTML- en Markdown-exports.

#### Scribe for Documents
* De statusbalk toont hoeveel van een PDF is geconverteerd.
* Met Opslaan als in Mijn documenten sla je een geconverteerd document op als EPUB-boek, Word-document, PDF, webpagina, braillebestand, DAISY-luisterboek, MP3-audio of MOBI-boek.

#### Nieuwe formaten
* Kurzweil 1000-boeken (`.kes`), met hun bladwijzers, links en notities. Een boek opent de eerste keer op de plek waar je in Kurzweil 1000 was gebleven.
* Losse FLAC-, Ogg-, Opus-, WAV-, AIFF- en M4A-audiobestanden, met de hoofdstukken in Opus-, Ogg- en FLAC-bestanden.
* Braillebestanden van Duxbury en MicroBraille (`.brl`).
* Word- en OpenDocument-sjablonen, `.prc`-boeken en `.htmlz` van Calibre.

#### iOS
* De inhoudsopgave geeft aan hoe ver in het boek elk hoofdstuk begint.
* Luisteren toont onder de schuifregelaar hoe ver je in het hoofdstuk bent.

#### Algemeen
* Een pagina-indeling die elke regel apart houdt in de eigen volgorde van de PDF, zonder naar kolommen te zoeken, zodat een tabel waarvan de cellen over meerdere regels lopen elke cel bij elkaar houdt. Je vindt deze op het tabblad Documenten van Instellingen en in Beeld > Pagina-indeling, en de oude instelling die regels apart hield, wordt nu naar deze indeling overgenomen. `pb --layout drawn-lines` doet hetzelfde.
* Heropenen met codering, in het menu Beeld en onder Meer opties op iOS en Android, stelt de tekencodering in van één tekstdocument, HTML-document, Markdown-document of reStructuredText-document waarvan de letters er verkeerd uitkomen. `pb --encoding` doet hetzelfde, en `pb --list-encodings` geeft een lijst van de coderingen.

#### pb
* Met `--lines` en `--percent` converteer je, net als met `--pages`, slechts een deel van een document.
* Met `--language` kies je welke versie van een boek je converteert, bij een boek dat versies in meerdere talen bevat.

### Gewijzigd
* Documenten openen op de achtergrond, dus Paperback loopt niet meer vast bij een groot document. Bij een langzaam document verschijnt een venster met een knop Annuleren. Bij het opstarten opent het document dat je als laatste las als eerste.
* Als je een instelling wijzigt of een bestand op schijf verandert, loopt Paperback niet meer vast terwijl het je documenten opnieuw inleest.
* Op macOS is Instellingen een native voorkeurenvenster. Elke wijziging wordt direct toegepast en je kunt het venster open laten terwijl je leest.
* Dialoogknoppen zeggen wat ze doen, zoals Ga, Openen, Opslaan of Starten, in plaats van OK. Op macOS heeft de Inhoudsopgave geen knoppen en hebben dialogen die alleen een knop Sluiten hadden, die knop niet meer: met `Return` ga je naar een item en met `Escape` sluit je het venster.
* Op Windows tonen menu's elke sneltoets zoals je toetsenbordindeling die heeft.
* Een sneltoets die een geopend document nodig heeft, meldt dat als er geen is, in plaats van niets te doen.
* Koppen hebben meer ruimte erboven en de leesweergave heeft bredere marges.
* Lijntekeningen zonder achtergrond worden licht getekend op een donkere pagina, op Windows, macOS en iOS.
* Meerdere lege regels achter elkaar in een TXT- of RTF-bestand worden als één getoond.
* Formules worden sneller gelezen en er worden meer symbolen herkend.
* Tekstbestanden in een oudere codering, zoals Windows-1250 of Windows-1251, worden vaker herkend als ze in de taal staan waarop Paperback of je systeem is ingesteld.

### Opgelost

#### Algemeen
* Bladwijzers, notities en je leespositie blijven bij hun woorden staan wanneer de tekst van een document verandert, bijvoorbeeld wanneer het bestand wordt bewerkt of een instelling wijzigt hoe het wordt gelezen.
* Een beschadigd document dat Paperback vroeger liet afsluiten, kan nu alleen nog niet worden geopend.
* Paperback blijft niet meer actief nadat het venster is gesloten voor een update terwijl een dialoogvenster open is.
* Lange PDF's met veel afbeeldingen openen veel sneller.

#### Documenten
* Audible-boeken in xHE-AAC en sommige andere Audible M4B-bestanden worden afgespeeld in plaats van stil te blijven.
* Markdown-takenlijsten geven aan of elk item is aangevinkt.
* Markdown-export schrijft echte lijsten, met hun nesting en nummers.
* Korte woorden in sommige PDF's, zoals die zijn gemaakt met `ps2pdf` van Ghostscript, lopen niet langer aan elkaar.
* Windows-helplinks die ergens midden in een onderwerp uitkomen, werken.
* PDF-pagina's die per kolom worden gelezen: een superscript, zoals de 2 in O(n²), blijft op zijn regel staan in plaats van op een aparte regel te worden gelezen, en een paginanummer naast de laatste regel tekst wordt verwijderd in plaats van midden in een zin te worden gelezen.

#### macOS
* VoiceOver zorgt er niet meer voor dat Paperback niet meer reageert in boeken met veel links.
* Titels in de Inhoudsopgave en Elementen kunnen niet meer per ongeluk worden bewerkt.

#### iOS en Android
* De inhoudsopgave toont de hoofdstukken van een boek meteen wanneer ze allemaal onder één item staan.
* iOS: audioboeken klinken beter, zowel op normale snelheid als versneld.
* iOS: stemmen met namen die er hetzelfde uitzagen, zoals de Classic Voices, tonen hun volledige namen.

## Versie 1.3

### Toegevoegd

#### iOS
* Een schakelaar Luisteren en Lezen onder de tabbladen vervangt de modusitems in het menu. Luisteren toont het hoofdstuk en een groter fragment, met een schuifregelaar door het boek, en de bedieningselementen van de leesbalk zien eruit als knoppen.
* Lezen tekent de afbeeldingen van een boek, met hun beschrijvingen als bijschriften.
* De eigen kleuren van Paperback, een warme Papierkleuren en een keuze uit een serif-lettertype voor boektekst. Op een iPad behouden regels een prettige breedte.
* Als er geen boek geopend is, zegt Paperback wat het doet, biedt het Boek openen aan en biedt het Voorbeeldboek proberen aan, dat een geïllustreerde Alice's Adventures in Wonderland opent.

#### Scannen
* Met Scan opslaan als sla je een scan ook op als JPEG-afbeeldingen of als PDF. Hierbij blijven alleen de afbeeldingen bewaard, niet de herkende tekst.
* Op Windows werkt Document scannen met documentcamera's, zoals de PEARL van Freedom Scientific. Elke keer dat je op Volgende pagina scannen drukt, wordt er één foto gemaakt, en die foto wordt lichter gemaakt voor OCR.

#### Nieuwe formaten
* Japanse braillebestanden van BES en de editors die het schrijven (`.bes`, `.bet`), terugvertaald naar kana, met de koppen die de transcribent heeft gemarkeerd.

#### Algemeen
* Op Windows en macOS worden afbeeldingen in de tekst getekend, onder de alinea waarbij ze horen.
* Op macOS zegt VoiceOver "link" bij de links in een document en toont het ze in het rotoronderdeel Links, en met klikken op een link volg je de link, net als met `Enter`.
* Kindle-boeken die zijn gekocht bij Amazon, en EPUB-boeken die zijn vergrendeld door Adobe, Apple of Readium LCP, melden dat ze met DRM zijn beveiligd in plaats van te mislukken alsof ze kapot zijn.

### Gewijzigd
* De leesweergave heeft een nieuw standaardlook: automatische terugloop, een groter lettertype, vetgedrukte koppen, marges en ruimte tussen alinea's.
* Nadat je Nee zegt tegen een update, wacht Paperback 12 uur voordat het opnieuw vraagt, in plaats van bij elke start te vragen. Kies 1 uur, 1 dag of de volgende start op het tabblad Algemeen van Instellingen. Controleren op updates controleert nog steeds altijd.
* iOS: Meer opties is gegroepeerd, Recente documenten staat in Boek openen, Alles sluiten staat bij de tabbladen en Woordenaantal is uit het menu verdwenen. Documentinformatie toont nog steeds de woorden.
* iOS: spraaksnelheid en toonhoogte in Instellingen en de snelheid van de leesbalk zijn voor VoiceOver elk één instelbare bediening, en de voortgangsschuifregelaar meldt alleen het percentage.
* Linux: de installatie stelt dezelfde vragen als het installatieprogramma voor Windows, Paperback staat in Openen met voor elk formaat dat het leest, en bestandsbeheerders kennen nu braille-, Info-, OS/2- en Kindle-bestanden.

### Opgelost
* Chinese en Japanse boeken tellen elk teken en elke kana als een woord, zodat hun woordenaantal en leestijden niet langer veel te laag zijn.
* Een ZIP-bestand met delen van een audioboek dat op een Mac is gemaakt, toont de verborgen bestanden van de Mac niet langer als tracks en opent veel sneller.
* iOS: lange alinea's worden op iOS 27.2 tot het einde voorgelezen, in plaats van dat er naar de volgende alinea wordt gesprongen.
* iOS: het toegangsscherm toont hoe ver je in een audioboek bent en hoe lang het duurt.
* iOS: de boeken die bij het opstarten opnieuw zijn geopend, staan in Recente documenten als geopend, elk boek staat één keer in de lijst en een boek in de eigen map van Paperback wordt na een herinstallatie weer gevonden.
* Linux: regelafstand en alinea-afstand werken.

## Versie 1.2

### Toegevoegd

#### Scannen
* Bestand > Document scannen scant papier met een flatbedscanner of een scanner met documentinvoer, één zijde of beide zijden, via de eigen scanondersteuning van het systeem, netwerkscanners inbegrepen. Paperback zegt elke stap hardop, leest elke pagina met OCR zodra hij binnenkomt, zet pagina's die ondersteboven of een kwartslag gedraaid zijn ingevoerd rechtop, en opent de scan als een document dat je kunt lezen, doorzoeken en exporteren.
* Opnieuw scannen vervangt een pagina die slecht is uitgevallen, lege zijden kunnen uit dubbelzijdige scans worden weggelaten, en Scan opslaan als bewaart de scan, met de tekst, waar jij wilt. Een scan die door een crash is afgebroken, wordt hersteld tot en met de laatste volledige pagina.

#### Voorlezen
* Elk document voorlezen met OneCore- of SAPI 5-stemmen op Windows en de eigen stemmen van het systeem op macOS. `Ctrl+Spatie` start en stopt het voorlezen, de spoeltoetsen slaan alinea's over, en de toetsen voor snelheid en volume werken zoals bij audioboeken.
* Kies de stem, snelheid, toonhoogte en pauze tussen alinea's op het tabblad Audio van Instellingen, probeer ze met een voorbeeldknop uit, en geef één boek zijn eigen stem.
* Het voorlezen begint bij de cursor, begint opnieuw waar je die ook naartoe verplaatst, en verplaatst de cursor mee naar elk woord dat wordt gesproken.
* Een uitspraakwoordenboek, op het tabblad Audio van Instellingen, bepaalt hoe woorden worden voorgelezen: elke regel vervangt een woord of een patroon, kan alleen hele woorden vinden of een reguliere expressie zijn, en kan in- en uitgeschakeld worden.

#### Braille
* Braille Ready Files (`.brf`) en PEF-boeken openen terugvertaald naar zwartschrift, in de braillecode die je kiest in Instellingen.
* eBraille-boeken (`.ebrl`) openen in zwartschrift als ze dat bevatten, en worden anders terugvertaald met de braillecode die ze opgeven.
* NLS BARD-brailleboeken, uit het ZIP-bestand of de `.bopf`, openen als één boek met al hun banden, in de braillecode die hun pakket opgeeft.
* Om brailleboeken op een brailleleesregel te lezen, laat een instelling op het tabblad Documenten van Instellingen ze in braille, als Unicode-braille, zodat de schermlezer de braille van de transcribent toont in plaats van het zwartschrift weer naar braille te vertalen. `pb --keep-braille` doet hetzelfde.
* Braillebestanden geschreven in het braille-ASCII van een ander land, zoals Noors, Deens, Frans, Spaans, Slowaaks, Tsjechisch of Hongaars, worden herkend.

#### Scribe for Documents
* Converteer op Windows en macOS documenten met Scribe for Documents van Pneuma Solutions, via Diensten > Scribe > Document converteren, en begin al te lezen terwijl de pagina's binnenkomen. Een conversie van het geopende document verschijnt in het tabblad ervan.
* Meld je aan bij Scribe op het tabblad Scribe van Instellingen, waar je ook ziet hoeveel pagina's je nog hebt en de standaardinstellingen voor conversie van je account kiest.
* Diensten > Scribe > Mijn documenten opent je eerdere conversies opnieuw of verplaatst ze naar de prullenbak.

#### Nieuwe formaten
* XPS- en OpenXPS-documenten.
* RAR-archieven en RAR-comics (`.cbr`).
* GNU Info-handleidingen, gecomprimeerd of opgesplitst, met hun menu's, kruisverwijzingen en index.
* OS/2-helpbestanden en -boeken (`.inf`, `.hlp`) met hun afbeeldingen en links.
* PalmDOC-boeken.
* `.shtml`-pagina's en EPUB-boeken die niet gecomprimeerd zijn, geopend via hun `.opf`.
* Een ZIP-bestand met MP3- of M4B-onderdelen opent als één audioboek.
* Qt-helpbestanden (`.qch`), de documentatie die Qt Assistant en Qt Creator lezen, zoals die van Qt en CMake zelf.
* QRead-boeken (`.qrd`), de kopieën die QRead van elk geopend boek opsloeg, en die openen waar QRead de eerste keer was gebleven.

#### Audioboeken
* Ga naar tijd (`Ctrl+J`) springt naar een tijdstip, zoals `1:23:45` of `+5:00`.
* `=` meldt ook hoe ver je in het boek bent en hoe lang het duurt, en `Shift+=` doet hetzelfde voor het hoofdstuk, ook in het menu Audio als Voortgang in hoofdstuk melden.
* Ga naar percentage speelt af vanaf dat punt, niet vanaf het begin van het hoofdstuk waarin het valt.
* De knoppen voor afspelen, pauzeren en overslaan op een headset bedienen het boek, en het afspelen gaat over naar een nieuw standaarduitvoerapparaat als dat verandert.

#### Algemeen
* Probleem melden, in het menu Help, stuurt een rapport over wat er misging, en wordt bij de volgende start aangeboden als Paperback onverwacht is afgesloten.
* `Shift+=` in een tekstboek meldt hoe ver je in het hoofdstuk bent en hoeveel woorden er nog over zijn.
* Afbeeldingen met een lege beschrijving in EPUB- en HTML-boeken worden getoond wanneer ze groot genoeg zijn om inhoud te zijn, zoals gescande brieven en figuren.
* Je kunt naar formules in links en tabelcellen navigeren.
* HTML-export behoudt citaatblokken, figuren, definitielijsten, kaders, regeleinden, superscripts en subscripts.
* Op Windows zeggen schermlezers "link" bij de links in een document terwijl je leest, en een klik op een link volgt die, net als `Enter`.
* Een instelling voor de pagina-indeling van PDF's die in de verkeerde volgorde worden gelezen, op het tabblad Documenten van Instellingen en voor één document in Beeld > Pagina-indeling: Per kolom zoekt de kolommen op basis van waar de tekst staat in plaats van het document te volgen, en kan elke regel apart houden. Dit vervangt de instelling die regels apart hield. `pb --layout` doet hetzelfde.

#### iOS en Android
* Ga naar heeft voor audioboeken een modus Tijd, met `Cmd+J` op een iPad-toetsenbord, en het afspeelscherm toont hoe ver je bent en hoe lang het boek duurt.
* Elk boek onthoudt zijn navigatie-eenheid.
* Alles sluiten, in het menu Meer opties, sluit elk geopend document.
* Bladwijzers en notities, via een knop in de bovenbalk van de lezer: houd die ingedrukt of gebruik de acties van de schermlezer om een notitie toe te voegen of de lijst Bladwijzers te openen. Het zijn dezelfde bladwijzers die de desktopversie bewaart, dus je kunt ze uitwisselen via `.paperback`-bestanden, en de bladwijzertoetsen van de desktopversie werken met een toetsenbord.
* Tikken op de voortgang onder de voorleesbalk schakelt naar die van het hoofdstuk: de naam, het percentage en de resterende woorden, of de tijden in een audioboek.
* De instelling voor de pagina-indeling van PDF's die in de verkeerde volgorde worden gelezen, staat in Instellingen, en in het menu Meer opties voor één PDF- of XPS-document.
* Android heeft een uitspraakwoordenboek in Instellingen, en beide apps lezen hun regels nu precies zoals de desktopversie. Regels die op iOS zijn opgeslagen, worden overgenomen de eerste keer dat de app opent.

#### pb
* pb is twee tot vier keer sneller bij de meeste tekstformaten en converteert net zoveel documenten tegelijk als processoren aanwezig zijn, of zoveel als `--jobs` zegt.
* `--braille-table` kiest de code van een brailleboek, `--list-braille-tables` somt de codes op, en `--version` zegt welke pb het is.

### Gewijzigd
* Instellingen is opgesplitst in zes tabbladen, één voor elk soort instelling.
* PDF's, grote CHM-helpbestanden en MOBI-boeken openen sneller.
* Het Windows-installatieprogramma vraagt minder: Paperback verschijnt in Openen met voor elk formaat dat het leest, en het installatieprogramma biedt alleen aan het als standaardapp voor EPUB-boeken en PDF's in te stellen. De snelkoppeling in het startmenu staat nu standaard aan.
* Het Windows-installatieprogramma opent in de weergavetaal van Windows als Paperback in die taal is vertaald, en vraagt welke taal je wilt gebruiken als dat niet zo is.

### Opgelost

#### Algemeen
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

#### Documenten
* Pagina's die een tabel voor hun indeling gebruiken, worden als tekst gelezen, zodat Zoeken, `Enter` en koppen erin werken.
* Lijsten in Word die hun nummering opnieuw beginnen, nummeren elke keer hetzelfde, vanaf hun startwaarde.
* OpenDocument-tabelrijen binnen koprijen en rijgroepen worden niet langer weggelaten.
* Geneste lijsten in DTBook-boeken behouden hun niveaus.
* Beschadigde MOBI-bestanden crashen niet langer.
* Een manual page die doorverwijst naar een pagina die niet is geïnstalleerd, zegt welke pagina dat is.
* Tekstbestanden in een Centraal-Europese of andere nationale codetabel, en DOS-tekstbestanden, openen met de juiste tekens in plaats van symbolen in woorden.
* Een inhoudsopgave-item waarvan het anker in de titelregel valt, zoals na een initiaal, komt uit aan het begin van die regel, en de kop wordt gelezen zoals de regel geschreven staat.
* Markdown-export schrijft niet langer lege markeringen voor vet of cursief.

#### iOS en Android
* iOS: het voorlezen stopt niet langer na de eerste alinea op iOS 27.3.
* iOS: een gedownload boek dat je sluit, blijft gesloten.
* Android: links, afbeeldingen en tabellen worden niet langer verkeerd geplaatst na een emoji in dezelfde regel.
* Een geopend document uit Recente documenten verwijderen sluit het, zoals op Windows.
* iOS: VoiceOver biedt Verwijderen niet langer twee keer in Recente documenten aan, en Tekstgrootte en Alineapauze in Instellingen zijn elk één regelbaar besturingselement.

#### Linux
* De Linux-build draait weer op Ubuntu 24.04 en andere systemen met dezelfde glibc.
* Een bestand dat naar een draaiend exemplaar wordt verzonden, opent meteen.

## Versie 1.1

### Toegevoegd

#### Algemeen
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

#### Nieuwe formaten
* Word voor Windows 1 en 2, Word voor DOS, Word voor Mac 4 en 5, en de Unicode-edities van Word 6 en 95.
* PowerPoint 95.
* Gecomprimeerde FictionBook-bestanden (`.fb2.zip`).
* DAISY 3-boeken die alleen uit een DTBook in een ZIP-bestand bestaan, of alleen uit audio.

#### OCR
* OCR op Linux, via Tesseract.
* Huidige pagina herkennen (`Ctrl+Shift+R`) leest de pagina waarop je bent opnieuw, ook als die al tekst bevat.
* `Enter` op een afbeelding leest de tekst erin.
* Herkende tekst volgt de opmaak van de pagina en wordt onthouden, dus een gescand document wordt met zijn tekst geopend.
* Bulk-OCR kan pagina's met tekst opnieuw herkennen, leest meerdere pagina's tegelijk en stopt wanneer je het document sluit.

#### Audioboeken
* Overal snelheden tot 4x, die tussen sessies worden onthouden.
* Volumeregeling.

#### PDF-documenten
* Een nieuwe PDF-engine: sneller, gebruikt elke CPU-kern en heeft geen pdfium-bibliotheek nodig.
* Koppen gevonden in niet-getagde pagina's en betere titels.
* Een instelling om herhaalde kop- en voetteksten te behouden.

#### Overige documenten
* Word: genummerde lijsten en lijsten met opsommingstekens, voetnoten, eindnoten, opmerkingen, alternatieve tekst bij afbeeldingen, lijstnavigatie en de eigen pagina's van Word.
* OpenDocument: voetnoten en opmerkingen na de tekst.
* Titels en auteurs uit de metadata van het document in Word, PowerPoint, OpenDocument, RTF, Markdown en reStructuredText.
* Comics: titel, schrijver, paginatypes en bladwijzers uit ComicInfo.xml.
* FB2: koppen, een inhoudsopgave en aparte versregels.
* Afbeeldingen in MOBI-, KF8- en gecomprimeerde DAISY-boeken kunnen worden opgeslagen en gelezen met OCR.
* Wiskunde tussen dollartekens in Markdown.
* Sphinx-instructies in reStructuredText.
* Afbeeldingen zonder beschrijving worden getoond als [Afbeelding].

#### iOS en Android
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

#### macOS
* Een universele app, native op Intel en Apple silicon.
* pb is inbegrepen in de app.

#### pb
* Converteren per pagina, van een hele map, van een lijst met bestanden (`--files-from`) of van een link.

### Gewijzigd
* De menubalk is opnieuw ingedeeld in acht menu's.
* De statusbalk zegt "Voortgang" in plaats van "Lezen".
* Menuopdrachten melden wat ze hebben gedaan, in plaats van dat die melding wegvalt terwijl het menu sluit.
* Updates sluiten Paperback normaal af en halen het weer naar voren.
* Enorme tekstbestanden worden geopend met een fractie van het geheugen, en de limiet van 4 GB is verdwenen.
* MOBI-, Word- en HTML-conversie, Alles zoeken en zoeken in Alle documenten zijn sneller.
* Het uitvoerbare bestand voor Windows is 3 MB kleiner.

### Opgelost

#### Algemeen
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

#### Documenten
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

#### macOS
* Navigatie naar het begin van een regel, activeren met het toetsenbord en kopieermeldingen.
* De contextmenuopdracht van VoiceOver opent het contextmenu van Paperback.
* Menusneltoetsen overstemmen niet langer de melding van wat ze doen.

#### iOS en Android
* iOS: starten wordt niet langer afgebroken terwijl grote boeken worden heropend.
* iOS: de app opent weer op het tabblad waarop je las, een tabblad sluiten leest het vorige boek niet langer voor, en Recente documenten behouden hun volgorde.
* iOS: audioboeken worden niet langer bij elke start opnieuw uitgepakt.
* iOS: regexregels in het uitspraakwoordenboek accepteren `\1`.
* Android: voorlezen van met een wachtwoord beveiligde documenten.
* Android: Vorige aan de bovenkant leest de eerste alinea niet langer opnieuw en tekstmodus springt niet langer bij het scrollen.
* Android: minder batterijgebruik tijdens lezen en pauzeren.

## Versie 1.0

1.0 is de eerste release op alle vijf de platforms: Windows, macOS, Linux, iOS en Android, met de iOS- en Android-apps in de App Store en op Google Play.

### Toegevoegd

#### Algemeen
* Linux-ondersteuning, als AppImage of tar.gz, met desktopintegratie zodat documenten vanuit je bestandsbeheerder worden geopend.
* Markeer het begin van een selectie met `Alt+F9`, kopieer alles van daar tot waar je bent uitgekomen met `Alt+F10` en ga terug naar de markering met `Alt+Shift+F9`, om een lang stuk tekst te kopiëren zonder er met shift+pijltjes doorheen te hoeven gaan. Alle drie staan onder Extra > Selecteren en kopiëren.
* De sneltoets `=` meldt nu naast het percentage ook de pagina, bijvoorbeeld "15%, pagina 30", en blijft zoals het was bij documenten zonder paginanummers.
* Het venster Over toont nu de licentie van Paperback en alle vertalers.
* Een Oekraïense vertaling.

#### Nieuwe formaten
* Comicarchieven (`.cbz`).
* M4B-audioboeken, opgesplitst in hun hoofdstukken.
* Manual pages, zowel `man` als BSD `mdoc`, al dan niet met gzip gecomprimeerd.
* MP3-audioboeken, opgesplitst in hoofdstukken als het bestand die heeft.
* reStructuredText-documenten.
* Windows Write-bestanden (`.wri`).
* WinHelp-bestanden (`.hlp`).
* Word 6- en Word 95-documenten.

#### OCR
* Gescande PDF-pagina's kunnen nu worden herkend met de OCR die in Windows en macOS is ingebouwd. Druk op `Enter` op een gescande pagina om die te herkennen, of gebruik Bulk-OCR (`Ctrl+Shift+O`) voor een reeks pagina's.

#### Navigatie
* MathML-formules in EPUB en HTML worden weergegeven als AsciiMath met behulp van MathCAT. Gebruik `M` of `Shift+M` om door formules te navigeren, en daarna `Enter` of `Spatie` om de oorspronkelijke MathML te openen in de formuleweergave.
* Een knop Alles zoeken in het zoekvenster, die elke regel met een overeenkomst opsomt zodat je direct naar de gewenste kunt springen.
* De weergaven Tabellen, Lijsten en Pagina's in de elementenlijst (`F7`).
* Ga naar regel, Ga naar pagina en Ga naar percentage accepteren nu `+n` en `-n` om relatief ten opzichte van je huidige positie te navigeren.
* EPUB-, MOBI- en CHM-boeken zonder eigen koppen krijgen nu kopnavigatie op basis van hun inhoudsopgave.
* KF8-boeken (AZW3) ondersteunen nu sectienavigatie.
* EPUB-pagina's die alleen uit een afbeelding bestaan, tonen daar nu een regel voor, zodat je erop kunt landen in plaats van er direct voorbij te gaan.

#### Audioboeken
* Bediening van de afspeelsnelheid, van halve snelheid tot drie keer zo snel. Gebruik `Ctrl+Shift+.` en `Ctrl+Shift+,`, of het menu Extra.
* Bladwijzers en notities in boeken met alleen audio onthouden nu het exacte tijdstip waarop je ze hebt gezet.
* Volgende en vorige positie (`Alt+Links` en `Alt+Rechts`) werken nu in audioboeken.
* De voortgang in een audioboek wordt nu gemeten aan de hand van de opname, zodat Ga naar percentage en de statusbalk overeenkomen met hoe ver je werkelijk bent.

#### Recente documenten
* Een item Recente documenten wissen in het submenu Recente documenten.

#### PDF-documenten
* Een instelling om elke regel van een PDF apart te houden, in plaats van ze samen te voegen tot alinea's.
* Afbeeldingen en figuren in PDF's worden nu gemeld.
* PDF's die wel leesstructuur bevatten maar geen van hun afbeeldingen taggen, melden die afbeeldingen nu, in plaats van ze helemaal uit het boek weg te laten.

#### Webweergave
* Elk document kan nu in de webweergave worden geopend, niet alleen EPUB, HTML en Markdown.

#### Leesbaarheid
* Koppen worden nu weergegeven in een grootte die past bij hun niveau, en afbeeldingen en tabellen staan los van de tekst eromheen.

#### pb
* `pb --list-formats` toont elk formaat dat pb kan lezen.
* pb meldt nu welk bestand het niet kon lezen, en waarom.

### Opgelost

#### Algemeen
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

#### Navigatie
* `Alt+Links` gaat nu terug naar de plek waar je vandaan sprong, in plaats van naar een oudere positie.
* Bladwijzergeluiden worden nu alleen afgespeeld wanneer je over een bladwijzer heen gaat, niet wanneer je op de regel landt waarop die staat.
* Bij het sluiten van de inhoudsopgave, de elementenlijst en de Ga naar-vensters kom je nu direct op de gekozen regel terecht, in plaats van te moeten wachten tot de schermlezer het venster opnieuw heeft voorgelezen.
* Ga naar regel, Ga naar pagina en Ga naar percentage weigeren nu getallen buiten het document, in plaats van stilletjes ergens anders heen te gaan.
* Wanneer een document geen pagina's heeft, kapt NVDA de melding niet meer af.
* Op OK drukken in de inhoudsopgave zonder te navigeren gaat nu naar het item dat al geselecteerd was.
* De inhoudsopgave, de elementenlijst en de bladwijzerlijst haperen of bevriezen niet meer bij boeken met duizenden items.
* Pijl omhoog en pijl omlaag onthouden hun kolom nu per document, in plaats van die mee te nemen wanneer je van tabblad wisselt.

#### Audioboeken
* Voor het afspelen van audio wordt op macOS nu `Control+Spatie` gebruikt, omdat `Command+Spatie` van Spotlight is.

#### PDF-documenten
* Opgelost dat PDF's die uit Apple Pages zijn geëxporteerd als platte tekst werden gelezen, zonder de koppen en lijsten waarmee ze zijn geschreven.
* Opgelost dat PDF-alinea's en -koppen bij elke regel werden opgesplitst en woorden bij spaties uit elkaar vielen.
* Opgelost dat genummerde PDF-koppen tot één kop werden samengevoegd.
* Opgelost dat PDF's waarvan de structuur naar geen enkele tekst leidt, leeg werden geopend.
* Regels in een monospacelettertype, zoals code, worden niet langer samengevoegd tot alinea's.
* Kop- en voetteksten worden niet langer op elke pagina van PDF's zonder tags voorgelezen.
* PDF's die hun kop- en voetteksten als gewone tekst taggen, herhalen niet langer op elke pagina de titel en het paginanummer tussen twee alinea's.
* PDF's tonen nu hun echte titel in plaats van hun bestandsnaam.

#### MOBI/AZW3-boeken
* Grote MOBI-boeken lopen niet langer vast op een tekort aan geheugen en worden niet langer afgekapt na 20 MB.
* MOBI- en AZW3-boeken worden nu veel sneller geopend.
* Opgelost dat MOBI-boeken hun hoofdstuklijst kwijtraakten.
* Verminkte tekst opgelost op de plekken waar MOBI-boeken van het ene record naar het volgende overgaan.

#### Webweergave
* De webweergave laadt een enorm boek niet langer in één keer helemaal.
* De webweergave toont documenten nu in hun geheel wanneer de lezer ze in hun geheel toont, in plaats van slechts een deel ervan.

#### Overige formaten
* FictionBook-boeken (.fb2) in windows-1251, en dat zijn de meeste, worden nu geopend in plaats van helemaal niet gelezen te kunnen worden.
* FictionBook-boeken die een namespace of een HTML-entiteit gebruiken die ze nooit hebben gedeclareerd, worden nu geopend in plaats van als beschadigd te worden geweigerd.
* Boeken in verouderde tekstcoderingen worden nu veel sneller geopend.
* Opgelost dat sommige Chinese tekstbestanden als verminkte tekst werden geopend.
* Met een wachtwoord beveiligde OpenDocument-bestanden vragen nu om hun wachtwoord, in plaats van als beschadigd te worden gemeld.
* Met een wachtwoord beveiligde klassieke PowerPoint-bestanden worden nu geopend, en klassieke PowerPoint-dia's raken hun tekst niet meer kwijt.
* Plattetekstbestanden die met de extensie `.rtf` zijn opgeslagen, worden nu als tekst geopend, in plaats van te mislukken met een foutmelding.
* RTF-opmaakcodes verschijnen niet langer als tekst.

### iOS en Android

De iOS- en Android-apps openen elk formaat dat de desktopversie ondersteunt, en bevatten:

* Voorlezen, met je eigen keuze van stem, snelheid en toonhoogte; een regelaar voor de spraaksnelheid direct op de leesbalk; en een optionele pauze tussen alinea's.
* Afspelen van DAISY-, M4B- en MP3-audioboeken, dat doorgaat op de achtergrond en vanaf het vergrendelscherm.
* Navigatie per kop, pagina, link, tabel, lijst en meer vanaf de leesbalk, plus de inhoudsopgave en Zoeken.
* Een slaaptimer, woordenaantal en documentexport, plus een uitspraakwoordenboek op iOS. Op iOS loopt exporteren via het deelmenu, zodat een boek naar een andere app of naar Bestanden kan, in een ander formaat of precies zoals het is.
* Opties voor tekstgrootte, afstand en tekst met hoog contrast.
* Sneltoetsen die overeenkomen met de desktopversie.

## Versie 0.9.2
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

## Versie 0.9.1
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

## Versie 0.9.0

### Toegevoegd

#### Algemeen
* Een terminalprogramma, pb genaamd, om snel elk door Paperback ondersteund formaat om te zetten naar HTML, Markdown of platte tekst.
* Een optie om documenten opnieuw te laden die door andere programma's op de schijf zijn gewijzigd.
* Een optie Bron weergeven om de bron van een document in een nieuw tabblad te openen, bijvoorbeeld handig voor het bewerken van Markdown.
* Documenttekst wordt nu gepagineerd, wat betekent dat je boeken met tientallen miljoenen woorden nu in slechts een paar seconden kunt laden. Meld het als je hierbij iets vreemds tegenkomt.

#### Platformondersteuning
* Ondersteuning voor Windows op ARM64!
* Native ondersteuning voor macOS!
* Een optie voor volledig scherm.

#### Venster Alle documenten
* Een knop Terugvinden voor ontbrekende boeken waarvan alleen het pad is gewijzigd.
* Een statusfilter en een statusbalk, zodat je op documentstatus kunt filteren en kunt zien hoeveel documenten er worden getoond en geselecteerd zijn.
* De sneltoets `Ctrl+Shift+A` om de selectie van alle documenten op te heffen.

#### Opties en leesbaarheid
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

#### Navigatie
* Ondersteuning voor navigeren per container.
* Een optie om de cursor automatisch naar het begin van de regel te verplaatsen bij het navigeren tussen regels, vergelijkbaar met de bladermodus van schermlezers.
* De sneltoets = om je huidige percentage in een document te melden.

#### Bladwijzers
* Tijdelijke bladwijzers: je kunt er één per document hebben, en ze blijven bewaard. Gebruik de schuine streep om er een in te stellen en de backslash om ernaartoe te springen.

#### Woordenaantal
* Geschatte leestijd in het woordenaantalvenster, plus de mogelijkheid om je leessnelheid in te stellen zodat dit getal echt nuttig is.
* Als er een selectie actief is wanneer je het woordenaantalvenster opent, wordt nu getoond hoeveel woorden je hebt geselecteerd.

#### Sneltoetsen
* De mogelijkheid om elke sneltoets in de applicatie aan te passen via een eenvoudig venster.
* Een instelbare sneltoets om Paperback vanuit het systeemvak te herstellen.

#### Talen
* Nederlands, Fins en Pools.

#### Exporteren
* Het menu-item Exporteren is uitgebreid zodat je naast platte tekst ook naar HTML en Markdown kunt exporteren.

#### Updater
* Een knop Annuleren in het venster dat tijdens het bijwerken wordt getoond.
* De updater controleert nu of er niet met het gedownloade bestand is geknoeid.

#### Webweergave
* De webweergave wordt nu geopend op je huidige leespositie.

#### DAISY-boeken
* Ondersteuning voor DAISY 2.0-boeken.
* Ondersteuning voor het afspelen van DAISY 2.02-audio.

#### Audioboeken
* De mogelijkheid om audioboeken af te spelen, momenteel met ondersteuning voor zowel DAISY-audio (inclusief DAISY-audio + tekst) als ZIP's met audiobestanden.
* Sneltoetsen en menu-items om de audio af te spelen/te pauzeren, vooruit en terug te spoelen en de spoelstap aan te passen.
* Opties om de leescursor te synchroniseren met het afspelen van de audio, de spoelstap in te stellen en te kiezen of spoelen voorbij het einde van een hoofdstuk verdergaat in het volgende.

#### CHM-documenten
* Ondersteuning voor lijsten, lijstitems, figuren en afbeeldingen.

#### PowerPoint
* PowerPoint-documenten ondersteunen nu tabellen.

### Opgelost

#### Algemeen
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

#### Venster Alle documenten
* Opgelost dat Escape de vensters Documentinformatie en Alle documenten niet sloot.
* Opgelost dat de titelbalk niet werd bijgewerkt na het sluiten van een document vanuit het venster Alle documenten.
* Readme.html wordt niet langer aan je lijst met alle documenten toegevoegd wanneer je die opent via Shift+F1.
* Het verwijderen van documenten uit het venster met recente documenten sluit nu ook hun actieve tabblad.
* Je zoekfilter blijft nu behouden na het verwijderen van een document.

#### Navigatie
* Opgelost dat paginanavigatie in sommige situaties de verkeerde regeltekst meldde.
* Opgelost dat Ga naar regel, Ga naar pagina en Ga naar percentage je cursor in grote documenten op de verkeerde positie plaatsten.
* Opgelost dat Zoeken en Volgende zoeken in grote documenten geen rekening hielden met het geladen documentvenster.

#### Bladwijzers
* Bladwijzer-/notitiegeluiden zouden nu alleen nog moeten worden afgespeeld wanneer je over een woord navigeert dat er een bevat.

#### Leesbaarheid
* Opgelost dat het toepassen van automatische terugloop je naar het begin van je document schoot.

#### Webweergave
* Opgelost dat het webweergavevenster niet in grootte kon worden aangepast en heel klein opende.
* Afbeeldingen zouden nu correct moeten worden weergegeven in de ingesloten webweergave.

#### Updater
* De updater toont nu correct de inhoud van Markdown-codetags in releaseopmerkingen.

#### DAISY-boeken
* Opgelost dat DAISY-boeken onjuiste informatie in de statusbalk toonden.
* Het laden van DAISY-boeken met onjuiste coderingsdeclaraties opgelost.

#### RTF-documenten
* Het verwerken van RTF-documenten met niet-Latijnse tekens opgelost.
* RTF `\pict`-groepen opgelost, zodat ingesloten afbeeldingsgegevens niet langer in de documenttekst lekken.

#### Mobi/AZW3-boeken
* Opgelost dat filepos-ankers in Mobi-boeken HTML-tags opsplitsten en rommel in de boektekst zetten.
* Links in klassieke Mobi-boeken opgelost.
* Het verwerken van AZW3 sterk verbeterd.

#### Word-documenten
* Opgelost dat Word-documenten met taalspecifieke stijlnamen hun koppen niet goed weergaven.

#### HTML/XHTML-documenten
* Opgelost dat dl-, dt- en dd-elementen geen regeleinden opleverden in XHTML-documenten.

#### PDF-documenten
* Paperback valt bij PDF's met onjuiste tags nu terug op het uitlezen als platte tekst.
* PDF-documenten met besturingstekens in hun titel en/of bladwijzers laten Paperback niet langer crashen bij het openen.

## Versie 0.8.5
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

## Versie 0.8.2
* Paginaondersteuning toegevoegd aan RTF-documenten!
* Een fout opgelost waarbij het openen van de webweergave in EPUB's met externe links deze automatisch activeerde.
* Een fout opgelost waarbij de RTF-verwerker in zeldzame gevallen geen spatie tussen woorden plaatste.
* Opgelost dat alinea's in sommige PDF-documenten werden opgesplitst in meerdere korte regels.
* PDF-documenten hebben nu basisondersteuning voor link- en kopnavigatie!
* RTF-tabs en regeleinden worden nu exact weergegeven zoals ze in het document voorkomen.
* Teruggeschakeld naar de beproefde pdfium-bibliotheek voor het verwerken van PDF's, waardoor PDF-weergave weer veel betrouwbaarder is.

## Versie 0.8.1
* Ctrl+Shift+T toegevoegd om het laatst gesloten document te heropenen.
* Het venster Alle documenten ondersteunt nu het selecteren van meerdere documenten om in één keer te openen.
* Enkele fouten in de RTF-verwerker opgelost.
* Opgelost dat bestandspaden met niet-ASCII-tekens (zoals het Bosnische š, č, ć, ž) beschadigd raakten bij het openen van een bestand via een tweede Paperback-instantie.
* Opgelost dat PDF-tekst in de verkeerde volgorde werd voorgelezen en dat er onjuiste spaties rond woorden met hoofdletters stonden.
* Opgelost dat het laden van documenten traag was bij het openen van grote bestanden.
* De lokalisatie van de knoppen Ja/Nee in bevestigingsvensters opgelost.

## Versie 0.8.0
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

## Versie 0.7.0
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

## Versie 0.6.1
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

## Versie 0.6.0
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

## Versie 0.5.0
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

## Versie 0.4.1
* Een optioneel startmenupictogram toegevoegd aan het installatieprogramma.
* De inhoudsopgave is nu in enkele gevallen overzichtelijker; bijvoorbeeld als je een onderliggend en een bovenliggend item met dezelfde tekst op dezelfde positie hebt, zie je nu alleen het bovenliggende item.
* De inhoudsopgave in bepaalde CHM-documenten opgelost.
* De inhoudsopgave in EPUB 3-boeken met absolute paden opgelost.
* CHM-documenten tonen nu hun titel zoals ingesteld in het metadatabestand.

## Versie 0.4.0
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

## Versie 0.3.0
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

## Versie 0.2.1
* Het totale aantal pagina's toegevoegd aan het paginalabel in het venster 'ga naar pagina'.
* Tabben van de documentinhoud naar je lijst met geopende documenten toegestaan.
* Opgelost dat de kopsneltoetsen soms recente documenten openden als je er genoeg had.
* Paperback verwijdert nu onnodige zachte afbreekstreepjes uit de tekstuitvoer.
* Opgelost dat kopnavigatie je soms op het verkeerde teken plaatste.

## Versie 0.2.0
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

## Versie 0.1.0
* Eerste release.
