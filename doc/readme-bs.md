# Paperback - verzija 1.3

## Uvod

Paperback je čitač e-knjiga, dokumenata i zvučnih knjiga. EPUB, PDF, Word i druge datoteke otvaraju se jedna pored druge u karticama, a kroz sve se krećete, pretražujete ih i označavate istim komandama. Bilo koju od njih može vam i čitati naglas.

Paperback potpuno radi s čitačima zaslona, ali nije samo za slijepe čitatelje: možete odabrati font, veličinu, boje i razmake koji vam odgovaraju.

## Sistemski zahtjevi

Paperback radi na Windowsu 10 i novijim, macOS-u 15 i novijim te na većini Linux sistema. Na iPhoneu i iPadu potreban mu je iOS 17 ili noviji, a na Androidu Android 7 ili noviji. Aplikacije za telefone dostupne su na App Storeu i Google Playu.

## Funkcije

* Za početak čitanja ne treba instalirati ništa drugo.
* Velike knjige otvaraju se u trenu, čak i na starom računaru.
* Drži otvorenim onoliko dokumenata u karticama koliko želite.
* Pamti tačan položaj čitanja u svakom dokumentu koji otvorite.
* Po želji pamti koje ste dokumente otvorili kada ste zatvorili program i vraća ih pri sljedećem pokretanju.
* Uključuje funkcije kretanja slične onima koje se nalaze u načinu pretraživanja weba mnogih čitača zaslona za brzo i jednostavno kretanje kroz dokumente.
* Uključuje opsežan dijalog za traženje, uključujući funkcije kao što su historija i podrška za regularne izraze.
* Može se koristiti kao prenosivi program ili instalirati uz automatsko postavljanje pridruživanja datoteka.
* Otvara više od dvadeset formata, navedenih pod "Trenutno podržane vrste datoteka".
* Raspoređuje knjigu tako da se ugodno čita vidom: slike su na svom mjestu, oko naslova ima prostora, stranica po želji ima boju papira, a na kartici "Izgled" u "Postavkama" redovi se mogu ograničiti na otprilike onoliko znakova koliko odaberete, pa ih i čitač zaslona čita red po red.
* Čita bilo koji dokument naglas glasom koji odaberete, brzinom koja vam odgovara.
* Reprodukuje zvučne knjige, uz podesivu brzinu i oznake koje pamte tačno vrijeme.
* Čita skenirane PDF stranice pomoću OCR-a ugrađenog u Windows i macOS ili pomoću Tesseracta na Linuxu.
* Skenira papirne dokumente na staklu skenera ili preko ulagača dokumenata, izgovara svaki korak i čita ih pomoću OCR-a.
* Podržava oznake i bilješke, pa možete obilježiti mjesto do kojeg ste stigli i kasnije mu se vratiti.
* Svaka prečica na tastaturi može se promijeniti.
* Otvara dokumente direktno s http i https poveznica i ponovo ih preuzima kada ih ponovo otvorite ili pritisnete `F5`, uz zadržavanje položaja čitanja i oznaka. Pri vraćanju dokumenata koje ste imali otvorene ponovo preuzima one s poveznica koji nisu veći od 2 MB.
* Uključuje `pb`, alat za komandnu liniju koji bilo koji podržani dokument pretvara u HTML, Markdown ili običan tekst. Prihvata onoliko dokumenata koliko mu navedete, sam proširuje obrasce poput `*.pdf`, tako da ista komandna linija radi i na Windowsu, i može upisati po jednu datoteku za svaki dokument u mapu, pretvarajući više njih istovremeno (`--jobs` određuje koliko). Može pročitati i popis dokumenata iz datoteke ili sa standardnog ulaza pomoću `--files-from`, te pretvarati dokumente direktno s http i https poveznica.
* Na Windowsu i macOS-u pretvara dokumente pomoću usluge pristupačnosti Scribe for Documents kompanije Pneuma Solutions i čita rezultat čim počne stizati.

## Kompatibilnost s čitačima zaslona

Paperback radi vrlo dobro s većinom poznatih čitača zaslona. Međutim, postoje dva poznata problema za korisnike JAWS-a.

### JAWS i brajevi zasloni

Ako koristite JAWS s brajevim zaslonom, mogli biste primijetiti da su dugi odlomci skraćeni prilikom kretanja naprijed tasterima za navigaciju na vašem brajevom zaslonu. Komanda za čitanje trenutnog odlomka također je zahvaćena. Ovo je greška u načinu na koji JAWS rukuje tekstualnom kontrolom `RICHEDIT50W`, a ne u samom Paperbacku. Nažalost, trebalo je prilično dugo da Vispero ispravi ovaj problem zbog njihovog nedostatka entuzijazma za odgovaranje na prijave problema u softveru otvorenog koda.

Rješenje za ovaj problem, koji se nakon višemjesečnog čekanja na kraju pojavio u JAWS grupi za diskusiju, jeste da uredite datoteku `paperback.jcf` i opciju "Braille Presentation and Panning" postavite na "Always use DOM if available". Također ćete morati uključiti opciju "Pan Text by Paragraph", jer će u suprotnom vaš brajev zaslon ostati na trenutnom odlomku umjesto da prelazi na sljedeći. Kada su obje opcije uključene, kretanje po tekstu trebalo bi ispravno raditi.

### JAWS i poruke Paperbacka

Paperback poruke poput "Nema stranica." ili "Ovaj dokument nema zvučni zapis." šalje kao obavještenja pristupačnosti, zahvaljujući čemu ih čitač zaslona može izgovoriti čak i dok čita nešto drugo. JAWS na takva obavještenja reaguje samo kada je za aplikaciju uključena opcija "Enable accessible notification events", a na nekim računarima ona nije uključena.

Ako JAWS ništa ne izgovori kada pritisnete taster koji bi trebao nešto prijaviti, otvorite Settings Center dok je Paperback u prvom planu (`Insert+6`), potražite "notification" i označite opciju "Enable accessible notification events". Time se ova postavka upisuje u datoteku `paperback.jcf`, pa se primjenjuje samo na Paperback.

## Trenutno podržane vrste datoteka

Paperback podržava sljedeće formate i ekstenzije:

* Zvučne datoteke (`.flac`, `.ogg`, `.oga`, `.opus`, `.wav`, `.aif`, `.aiff`), podijeljene na poglavlja kada ih FLAC, Ogg ili Opus datoteka ima
* BARD brajeve knjige National Library Service, koje se čitaju kao jedna knjiga od svih svojih svezaka i prevode natrag u običan tekst pomoću brajevog koda navedenog u njihovom paketu (`.zip` koji BARD preuzima ili njegov `.bopf` nakon raspakivanja)
* Braille Ready Files i Portable Embosser Format knjige, prevedene natrag u običan tekst pomoću brajeve tabele koju odaberete (`.brf`, a `.brl` iz Duxburyja i MicroBraillea, `.pef`). Engleska knjiga čita se u kodu u kojem je napisana, EBAE ili UEB, čak i kada je vaša tabela onaj drugi, jer datoteka ne kaže koji je. "Prikaz" > "Brajev kod" ručno određuje kod za jednu knjigu.
* Japanske brajeve datoteke iz programa BES i uređivača koji pišu taj format, prevedene natrag u kanu pomoću [MOMO](https://github.com/ji6czd/momo) prevoditelja japanske brajice (`.bes`, `.bet`). Kanji se ne može vratiti, jer brajica čuva samo čitanje teksta. Redovi koje je prepisivač označio kao naslove naslovi su i u Paperbacku te čine sadržaj.
* Arhive stripova (`.cbz`, `.cbr`)
* CHM datoteke pomoći (`.chm`)
* DAISY knjige (`.opf`, `.zip`)
* eBraille knjige, koje se čitaju kao običan tekst kada ga sadrže, a u suprotnom se prevode natrag pomoću brajevog koda koji navode (`.ebrl` ili `.opf` knjige koja nije zapakovana u ZIP)
* EPUB e-knjige (`.epub` ili `.opf` knjige koja nije zapakovana u ZIP)
* FB2 e-knjige (`.fb2`)
* GNU Info priručnike (`.info`, komprimovane gzipom ili ne, i podijeljene priručnike otvorene iz bilo kojeg njihovog dijela)
* HTML dokumente (`.htm`, `.html`, `.shtml`, `.xhtml`)
* Kurzweil 1000 knjige, s njihovim oznakama kao sadržajem te njihovim poveznicama i tekstualnim bilješkama (`.kes`)
* Stranice priručnika, u formatu `man` i BSD `mdoc` (od `.1` do `.9`, `.man`, `.roff`, kao i njihove gzip komprimovane verzije)
* Markdown dokumente (`.md`, `.markdown`, `.mdx`, `.mdown`, `.mdwn`, `.mkd`, `.mkdn`, `.mkdown`, `.ronn`)
* Microsoft Word dokumente (`.docx`, `.docm`, `.doc`)
* M4B zvučne knjige (`.m4b`)
* MOBI/Kindle knjige (`.mobi`, `.azw`, `.azw3`)
* MP3 zvučne knjige (`.mp3`)
* OpenDocument prezentacije (`.odp`, `.fodp`)
* OpenDocument tekstualne datoteke (`.odt`, `.fodt`)
* OS/2 datoteke pomoći i knjige, s njihovim slikama (`.inf`, `.hlp`)
* PDF dokumente (`.pdf`)
* Qt datoteke pomoći, dokumentaciju koju čitaju Qt Assistant i Qt Creator, kao što je dokumentacija za Qt i CMake (`.qch`)
* QRead knjige, kopije koje je QRead spremio od svake knjige koju je otvorio (`.qrd`)
* PowerPoint prezentacije (`.pptx`, `.pptm`, `.ppt`)
* RAR arhive knjiga, koje se otvaraju kao i ZIP, s popisom za odabir kada ih sadrže više (`.rar`)
* reStructuredText dokumente (`.rst`, `.rest`)
* RTF dokumente (`.rtf`)
* Windows Write dokumente (`.wri`)
* WinHelp datoteke (`.hlp`)
* XPS i OpenXPS dokumente (`.xps`, `.oxps`)
* Običan tekst i datoteke dnevnika (`.txt`, `.log`)

## Skeniranje dokumenata

"Datoteka" > "Skeniraj dokument" skenira papir vašim skenerom i otvara ga kao dokument koji možete čitati, pretraživati i izvesti. Paperback koristi podršku za skeniranje koju ima vaš sistem: Windows Image Acquisition na Windowsu, Image Capture na macOS-u i SANE na Linuxu. Mrežni skeneri koji rade sa sistemskom aplikacijom za skeniranje rade i ovdje, bez dodatnih upravljačkih programa. Nikada se ne pojavljuje prozor skenera: umjesto toga Paperback izgovara svaki korak.

### Odabir skenera

Prvi put Paperback traži skenere, što može potrajati nekoliko sekundi, a zatim ih prikazuje na popisu. Nakon toga koristi skener koji ste posljednji koristili, pa je za skeniranje dovoljna jedna stavka izbornika i jedan pritisak na `Enter`. Da biste koristili drugi skener, u dijalogu "Skeniranje dokumenta" odaberite "Pronađi druge skenere".

U dijalogu "Skeniranje dokumenta" birate:

* "Izvor": "Staklo skenera", "Ulagač dokumenata, jedna strana" ili "Ulagač dokumenata, obje strane". Prikazuju se samo izvori koje vaš skener ima.
* "Boja": "Nijanse sive", što je zadano, ili "U boji". OCR čita nijanse sive jednako dobro kao boju, a stranice u nijansama sive su tri puta manje.
* "Rezolucija": zadano je 300 DPI, pri čemu OCR radi najbolje. Ne nudi svaki skener svaku rezoluciju; ako je vaš ne nudi, Paperback to kaže.
* "Preskoči prazne stranice", za ulagač dokumenata. Isključeno je dok ga ne uključite. Pogledajte u nastavku.

Paperback pamti ove postavke za svaki skener posebno.

### Skeniranje sa stakla skenera

Stavite stranicu na staklo licem prema dolje i odaberite "Skeniraj". Paperback je skenira, čita pomoću OCR-a, otvara dokument i kaže vam broj stranice i koliko je riječi pronašao, na primjer "Stranica 1: 245 riječi." Kod jezika koji se pišu bez razmaka među riječima, kao što su kineski, japanski ili tajlandski, umjesto toga broji znakove. Zatim stavite sljedeću stranicu na staklo i pritisnite `Enter` da je skenirate ili `Escape` da završite. Kada završite, prelazite na dokument, na prvu stranicu.

### Skeniranje iz ulagača dokumenata

Ubacite stranice i odaberite "Skeniraj". Paperback ih sve skenira, najavi prvu stranicu čim se njen tekst pročita, a zatim svakih nekoliko sekundi kaže koliko stranica zasad ima, kako govor ne bi zaostajao za ulagačem. Svaka stranica se zadržava; za onu na kojoj nema ničega napominje da izgleda prazno, jer je možda okrenuta na pogrešnu stranu. Kada se ulagač isprazni, kaže vam koliko je stranica skenirao, a zatim sve što je primijetio na pojedinim stranicama (okrenute, prazne, neporavnate). Da biste skenirali još stranica u isti dokument, ubacite ih i pritisnite `Enter`; za kraj pritisnite `Escape`. Ako pritisnete `Escape` dok ulagač još skenira, Paperback pita prije nego što ga zaustavi.

"Ulagač dokumenata, obje strane" skenira prednju i zadnju stranu svakog lista i zadržava obje.

Ako uključite "Preskoči prazne stranice", Paperback izostavlja prazne stranice, odnosno strane, pa od hrpe odštampane s jedne strane ostaju samo odštampane stranice, a pri skeniranju obje strane i to bez obzira na to kako ste je ubacili. Stranica se smatra praznom ako na njoj nema tinte ili ako je jedina tinta ona koja se kroz tanak papir nazire s druge strane. Stranica s tintom koju OCR ne može pročitati, kao što su fotografija, rukopis, tabela s brojevima ili jezik za koji OCR nije podešen, zadržava se uz napomenu da tekst nije pronađen. Opcija je podrazumijevano isključena, jer stranica samo s blijedim potpisom i dalje može izgledati prazno. Kada je uključena, Paperback na kraju daje sažetak, na primjer "5 listova, 7 stranica, 3 prazne strane su preskočene." Ako na nekoliko uzastopnih stranica ima tinte, ali nema čitljivog teksta, Paperback napominje da jezik OCR-a možda ne odgovara dokumentu.

Dokument se otvara nakon što se pročita prva stranica, a ostale se u njemu pojavljuju kako se čitaju, pa možete pregledati ono što već imate dok se ostalo skenira. Dok je prozor "Skeniranje" otvoren, dokument se osvježava otprilike svake sekunde; nakon što ga zatvorite, stranice koje se još čitaju dodaju se tek kada sve budu gotove, tako da se tekst pod kursorom ne mijenja dok čitate, a Paperback vam tada kaže konačan broj stranica. Do tada ne možete spremiti ni zatvoriti sken, a pri izlasku iz programa pojavljuje se pitanje, jer bi se posljednje stranice izgubile.

Ako se neka stranica ne može spremiti, na primjer zato što je disk pun, Paperback zaustavlja skeniranje i to kaže; stranice prije nje su sačuvane.

### Kada neka stranica zahtijeva pažnju

Paperback vam jednostavnim riječima kaže kada s nekom stranicom nešto nije u redu:

* Stranica okrenuta naopako ili bočno automatski se okreće kako treba, a Paperback to kratko kaže, na primjer "Stranica 3 bila je naopako; ispravljeno." Ne morate ništa raditi.
* Prazna stranica obično je stranica stavljena na pogrešnu stranu. Kod stakla skenera Paperback staje i pita: okrenite stranicu i odaberite "Ponovo skeniraj" ili odaberite "Preskoči" da je izostavite. Iz ulagača dokumenata prazna stranica se zadržava i najavljuje da izgleda prazno, osim ako je uključena opcija "Preskoči prazne stranice", kada se izostavlja i broji.
* Vrlo malo teksta ili tekst koji dodiruje rub skena može značiti da stranica nije poravnata. Paperback to kaže, ali ne staje: kod stakla skenera uz dugme "Skeniraj sljedeću stranicu" pojavljuje se dugme "Ponovo skeniraj". Poravnajte stranicu i odaberite "Ponovo skeniraj" da je ponovo skenirate na istom mjestu ili samo pritisnite `Enter` za sljedeću stranicu. Kod ulagača dokumenata kaže vam koja je to stranica.

### Spremanje skeniranog

Novi sken je rad u toku, koji se čuva u mapi `scans` unutar mape postavki Paperbacka dok ga ne spremite. Da biste ga zadržali, odaberite "Datoteka" > "Spremi sken kao" i izaberite gdje će se spremiti. Sprema se kao arhiva stripova (`.cbz`) sa slikama stranica, koju otvaraju Paperback i drugi čitači stripova. Tekst koji je Paperback pročitao čuva se u arhivi, uz svaku stranicu, pa se pri ponovnom otvaranju, čak i na drugom računaru, OCR ne pokreće ponovo; drugi čitači stripova ga jednostavno zanemaruju. Nakon spremanja u Paperbacku je otvorena spremljena kopija.

Da biste sken poslali ili odštampali, u dijalogu "Spremanje skena kao" odaberite drugu vrstu datoteke:

* "JPEG slike" (`.jpg`) sprema svaku stranicu kao sliku. Jedna stranica sprema se pod nazivom koji navedete, a više njih dobija broj iza naziva, kao što su `Receipt 1.jpg` i `Receipt 2.jpg`.
* "PDF dokumenti" (`.pdf`) drži sve stranice zajedno u jednoj datoteci, svaku u veličini kakva je na papiru.

Oboje sadrže samo slike stranica, a ne tekst koji je Paperback pročitao, pa sken ostaje otvoren i i dalje se smatra nespremljenim. Ako spremite u jedan od ovih formata kada vas se pita o zatvaranju nespremljenog skena, Paperback zatvara sken i briše ga nakon što se datoteka spremi.

Kada zatvorite sken koji niste spremili, Paperback pita želite li ga prvo spremiti. Ako odaberete "Nemoj spremiti", sken se briše.

Paperback nikada ne briše sken za koji sami niste odabrali brisanje. Sken koji je bio otvoren kada ste izašli iz programa vraća se sljedeći put ako je Paperback podešen da ponovo otvara vaše dokumente. U suprotnom, ili ako nije ponovo otvoren, Paperback vam pri pokretanju kaže koliko je nespremljenih skenova od prošlog puta pronašao i nudi da ih otvori: odaberite "Otvori", "Izbriši" (uz potvrdu) ili "Sačuvaj za kasnije" da vas ponovo pita sljedeći put. Ako se Paperback neočekivano zatvorio dok je dodavao stranicu, sken se popravlja pri sljedećem pokretanju: svaka potpuna stranica se zadržava, a Paperback vam to kaže.

Da biste spremili samo tekst, koristite "Datoteka" > "Izvezi kao običan tekst" ili "Izvezi kao Markdown". Da biste ponovo pročitali neku stranicu, koristite "Prepoznaj trenutnu stranicu" (`Ctrl+Shift+R`).

Na Linuxu je za skeniranje potreban SANE: putem upravitelja paketa instalirajte `sane-utils`, a za mrežne skenere i `sane-airscan`. Ako SANE nije instaliran, Paperback to kaže.

## Prečice na tastaturi

Paperback je osmišljen prvenstveno za korištenje putem tastature. Evo trenutno dostupnih prečica.

Prečice navedene u nastavku odnose se na Windows. Tamo gdje se na macOS-u razlikuju, odgovarajuća prečica navedena je u zagradi. Razlog je uglavnom to što su `Ctrl+G`, `Ctrl+W` i `Alt+Strelica lijevo/desno` na toj platformi već zauzete sistemskim prečicama ili ustaljenim prečicama aplikacija.

Prečice s interpunkcijom imenovane su po tasterima američke tastature. Na drugom rasporedu pritisnite taster na istom mjestu, bez obzira na to šta je na njemu napisano: na mađarskoj tastaturi taster s oznakom `é` radi kao `;`, a onaj s oznakom `á` kao `'`, pa `Ctrl+'` znači `Ctrl` i taster `á`. U izbornicima su i dalje prikazani američki nazivi. Na macOS-u izbornici umjesto toga prikazuju tastere vašeg rasporeda.

### Izbornik "Datoteka"

* `Ctrl+O`: Otvara dokument.
* `Ctrl+L` (macOS: `Cmd+Option+O`): Otvara dokument s web poveznice.
* "Skeniraj dokument" i "Spremi sken kao" nemaju vlastite prečice; možete im ih dodijeliti u dijalogu "Prilagođavanje prečica na tastaturi".
* `Ctrl+F4` (macOS: `Cmd+W`): Zatvara trenutni dokument.
* `Ctrl+Shift+F4` (macOS: `Cmd+Shift+W`): Zatvara sve otvorene dokumente.
* `Ctrl+Shift+T`: Ponovo otvara posljednji zatvoreni dokument.
* `Ctrl+R`: Otvara dijalog "Svi dokumenti" (iz nedavnih dokumenata).
* `Ctrl+Shift+C`: Otvara mapu u kojoj se nalazi trenutna datoteka.
* `Ctrl+Shift+E`: Izvozi podatke dokumenta (`.paperback`).
* `Ctrl+Alt+E`: Izvozi oznake i bilješke u čitljivu tekstualnu ili HTML datoteku.
* `Ctrl+Shift+I`: Uvozi podatke dokumenta (`.paperback`).
* `Ctrl+E`: Izvozi trenutni dokument kao običan tekst.
* `Ctrl+Q`: Izlazi iz programa (samo na Windowsu; na macOS-u se ova stavka nalazi u izborniku aplikacije).

### Izbornik "Uredi"

* `Ctrl+F`: Otvara dijalog "Traži".
* `F3` (macOS: `Cmd+G`): Traži sljedeće.
* `Shift+F3` (macOS: `Cmd+Shift+G`): Traži prethodno.
* `Alt+F9` (macOS: `Cmd+F9`): Označava početak odabira, tako da sve od tog mjesta do mjesta do kojeg stignete možete kopirati odjednom.
* `Alt+F10` (macOS: `Cmd+F10`): Kopira sve od označenog početka odabira do trenutnog položaja.
* `Alt+Shift+F9` (macOS: `Cmd+Shift+F9`): Vraća vas na označeni početak odabira, a označeni početak ostaje sačuvan.

### Izbornik "Prikaz"

* `F5`: Ponovo učitava trenutni dokument s diska ili ga ponovo preuzima ako je otvoren s poveznice. Radi bez obzira na to da li je u postavkama uključena opcija "Automatski ponovo učitaj izmijenjene dokumente".
* `Ctrl+Alt+W`: Uključuje i isključuje prelamanje riječi.
* `F11` (macOS: `Control+Cmd+F`, tj. Ctrl+Command+F): Uključuje i isključuje prikaz preko cijelog zaslona.
* `Ctrl+Shift+V`: Otvara trenutni sadržaj u web prikazu.
* `Ctrl+U`: Prikazuje izvorni sadržaj dokumenta u novoj kartici.

### Izbornik "Idi"

* `Ctrl+T`: Prikazuje sadržaj.
* `F7`: Prikazuje popis elemenata.
* `Ctrl+G` (macOS: `Cmd+L`): Otvara dijalog "Idi na red".
* `Ctrl+Shift+G` (macOS: `Cmd+Shift+L`): Otvara dijalog "Idi na postotak".
* `Ctrl+P`: Otvara dijalog "Idi na stranicu" (kad dokument to podržava).
* `=`: Izgovara trenutni postotak pročitanog dokumenta i stranicu, npr. "15%, stranica 30". Kod dokumenata koji nemaju brojeve stranica stranica se izostavlja. U zvučnoj knjizi zatim slijedi dokle ste stigli i koliko ona traje, npr. "15%, 1:02:03 od 10:30:00".
* `Alt+Strelica lijevo` (macOS: `Cmd+[`): Ide natrag u historiji kretanja.
* `Alt+Strelica desno` (macOS: `Cmd+]`): Ide naprijed u historiji kretanja.
* `[`: Prethodni odjeljak.
* `]`: Sljedeći odjeljak.
* `Shift+H`: Prethodni naslov.
* `H`: Sljedeći naslov.
* Od `Shift+1` do `Shift+6`: Prethodni naslov nivoa od 1 do 6.
* Od `1` do `6`: Sljedeći naslov nivoa od 1 do 6.
* `Shift+P`: Prethodna stranica.
* `P`: Sljedeća stranica.
* `Shift+K`: Prethodna poveznica.
* `K`: Sljedeća poveznica.
* `Shift+G`: Prethodna slika.
* `G`: Sljedeća slika.
* `Shift+F`: Prethodna figura.
* `F`: Sljedeća figura.
* `Shift+T`: Prethodna tabela.
* `T`: Sljedeća tabela.
* `Shift+M`: Prethodna formula.
* `M`: Sljedeća formula.
* `Shift+S`: Prethodni rastavljač.
* `S`: Sljedeći rastavljač.
* `Shift+L`: Prethodni popis.
* `L`: Sljedeći popis.
* `Shift+I`: Prethodna stavka popisa.
* `I`: Sljedeća stavka popisa.
* `Shift+,`: Prelazi na početak trenutnog bloka (popisa ili tabele).
* `,`: Prelazi iza kraja trenutnog bloka (popisa ili tabele).

### Izbornik "Oznake"

* `Ctrl+Shift+B`: Dodaje i uklanja oznaku na trenutnom odabiru ili položaju.
* `Ctrl+Shift+N`: Dodaje ili uređuje bilješku oznake na trenutnom odabiru ili položaju.
* `Shift+B`: Prethodna oznaka.
* `B`: Sljedeća oznaka.
* `Shift+N`: Prethodna bilješka.
* `N`: Sljedeća bilješka.
* `Ctrl+Shift+W` (macOS: `Control+Shift+W`, tj. fizički taster Ctrl umjesto tastera Cmd): Prikazuje tekst bilješke na trenutnom položaju.
* `Ctrl+B`: Prelazi na sve oznake i bilješke.
* `Ctrl+Alt+B`: Prelazi samo na oznake.
* `Ctrl+Alt+M`: Prelazi samo na bilješke.
* `/`: Postavlja privremenu oznaku.
* `\`: Prelazi na privremenu oznaku.

### Izbornik "Zvuk"

* `Ctrl+Razmak` (macOS: `Control+Razmak`, tj. fizički taster Ctrl, jer `Cmd+Razmak` otvara Spotlight): Pokreće ili pauzira zvučnu naraciju.
* `Ctrl+J`: Prelazi na određeno vrijeme u snimku. Upišite ga kao `1:23:45`, `23:45` ili `45` sekundi, ili ispred stavite `+` ili `-` da biste se pomjerili od trenutnog mjesta, npr. `+5:00`. Dijalog pokazuje dokle ste stigli i koliko knjiga traje.
* `Shift+=`: Govori dokle ste stigli u poglavlju i koliko ga je ostalo, npr. "Poglavlje 3, 4:10 od 12:00, preostalo: 7:50". U knjizi bez snimljenog zvuka govori postotak poglavlja i broj preostalih riječi, npr. "Poglavlje 3, 42%, 1850 riječi je preostalo".
* `'`: Premotava zvučnu naraciju naprijed.
* `;`: Premotava zvučnu naraciju natrag.
* `Shift+'`: Povećava korak premotavanja.
* `Shift+;`: Smanjuje korak premotavanja.
* `Ctrl+Shift+.`: Ubrzava zvučnu naraciju.
* `Ctrl+Shift+,`: Usporava zvučnu naraciju.
* `Ctrl+'`: Pojačava zvučnu naraciju.
* `Ctrl+;`: Stišava zvučnu naraciju.

### Izbornik "Alati"

* `Ctrl+W` (macOS: `Control+W`, tj. fizički taster Ctrl umjesto tastera Cmd): Prikazuje broj riječi u trenutnom dokumentu.
* `Ctrl+I`: Prikazuje informacije o dokumentu.
* `Ctrl+Shift+O`: Prepoznaje raspon skeniranih PDF stranica pomoću OCR-a.
* `Ctrl+Shift+R`: Pomoću OCR-a prepoznaje PDF stranicu ili stranicu stripa na kojoj je kursor i zamjenjuje tekst koji ona već ima.
* `Ctrl+Shift+S`: Uključuje i isključuje odbrojavanje za spavanje.
* `Ctrl+,`: Otvara postavke (na macOS-u se nalaze u izborniku aplikacije).

### Izbornik "Pomoć"

* `Ctrl+F1`: Prikazuje dijalog "O Paperbacku".
* `F1`: Prikazuje dokumentaciju u zadanom pretraživaču.
* `Shift+F1`: Prikazuje dokumentaciju u Paperbacku.
* `Ctrl+Shift+U`: Provjerava ima li ažuriranja.
* `Ctrl+D`: Otvara stranicu za donacije u zadanom pretraživaču.

### Dodatne prečice

* `Delete` / `Numpad Delete` na kontroli kartica: Zatvara karticu odabranog dokumenta.
* Od `Ctrl+1` do `Ctrl+9` (macOS: od `Cmd+1` do `Cmd+9`) u tekstu dokumenta ili na kontroli kartica: Prelazi na jedan od prvih devet otvorenih dokumenata, redoslijedom kojim su otvoreni.
* `Ctrl+Tab` i `Ctrl+Shift+Tab`: Prelaze na sljedeći ili prethodni otvoreni dokument; nakon posljednjeg dokumenta prelazi se na prvi i obrnuto.
* `Enter` ili `Razmak` u dokumentu: Otvara poveznicu na položaju kursora ili otvara prikaz tabele ili formule.
* `Enter` na skeniranoj PDF stranici: Prepoznaje stranicu pomoću OCR-a.
* `Enter` na slici koja nije poveznica: Prikazuje tekst prepoznat na slici, u prikazu koji se zatvara tasterom `Escape`. Sama slika se ne mijenja, a ni tekst dokumenta.
* `Shift+F10` ili taster `Aplikacije` u dokumentu: Otvara kontekstni izbornik. Kada je kursor na slici u PDF, EPUB, HTML, Markdown, CHM ili FB2 dokumentu ili u stripu, nudi i spremanje slike u datoteku, a na Windowsu i macOS-u i čitanje teksta sa slike. Tako se čita i slika koja je ujedno poveznica.

## Ažuriranja

Paperback pri pokretanju provjerava ima li ažuriranja, osim ako to isključite na kartici "Opće" u "Postavkama". Ako odbijete ažuriranje, čeka 12 sati prije nego što pri pokretanju ponovo pita. Na istoj kartici to možete promijeniti na 1 sat ili 1 dan, ili odabrati da pita pri sljedećem pokretanju. "Provjeri ima li ažuriranja" u izborniku "Pomoć" uvijek provjerava odmah.

## Scribe for Documents

Scribe for Documents je internetska usluga kompanije Pneuma Solutions koja dokumente čini pristupačnim: čita skenirane stranice i opisuje slike. Na Windowsu i macOS-u Paperback joj može poslati dokument i pročitati ono što se vrati. Potreban vam je Scribe račun, a pretvaranje troši jednu vašu Scribe stranicu za svaku stranicu dokumenta.

* **Prijava:** dugme "Prijavi se" na kartici "Scribe" u postavkama otvara vaš pretraživač. Prijavite se tamo, pa se vratite u Paperback. Kartica zatim prikazuje vaš račun i koliko vam je stranica preostalo, a "Upravljaj računom" otvara vaš račun na web stranici Scribe. Paperback čuva prijavu u Credential Manageru na Windowsu i u Keychainu na macOS-u, a "Odjavi se" je uklanja.
* **Zadane postavke pretvaranja:** na kartici "Scribe" postavljaju se i zadane postavke vašeg računa za nova pretvaranja: jezik i dijalekt, glas, njegov spol i brzina govora te brajeva tabela i broj ćelija po redu. Ove zadane postavke dijele web stranica i aplikacije Scribe. Spremaju se kada odaberete "U redu".
* **"Usluge" > "Scribe" > "Pretvori dokument"** pretvara otvoreni dokument ili neki drugi koji odaberete. Prije početka Paperback kaže koliko će stranica potrošiti i koliko vam ih je preostalo. Ako ih nemate dovoljno, Scribe pretvara besplatni pregled prvih stranica. Pretvoreni tekst popunjava se kako Scribe šalje stranice, pa možete početi čitati prije nego što sve bude gotovo. Pretvoreni otvoreni dokument pojavljuje se u kartici tog dokumenta.
* **"Usluge" > "Scribe" > "Moji dokumenti"** prikazuje dokumente na vašem Scribe računu, da biste neki ponovo otvorili ili premjestili u smeće. Scribe trajno briše dokument iz smeća nakon 7 dana.

Paperback ne čuva kopiju pretvorenog dokumenta: on ostaje na vašem Scribe računu.

## iOS i Android

Aplikacije za iOS i Android koriste isti mehanizam za čitanje kao i verzija za računare, pa otvaraju iste formate i na isti način pamte gdje ste stali. Napravljene su za korištenje s VoiceOverom na iOS-u i TalkBackom na Androidu.

### Otvaranje dokumenata

* Koristite dugme "Otvori knjigu" ili otvorite dokument iz aplikacije Files (Datoteke) ili neke druge aplikacije i odaberite Paperback.
* Kada nijedan dokument nije otvoren, "Isprobaj oglednu knjigu" otvara ilustrovanu knjigu *Alisa u Zemlji čuda* koja dolazi s aplikacijom. Na iOS-u se sprema u mapu Paperbacka u aplikaciji Files, pa je tamo možete izbrisati.
* Na Androidu umjesto toga u postavkama možete uključiti ugrađeni pretraživač datoteka. Za njega je potrebna dozvola "Pristup svim datotekama", a velike datoteke otvara odmah, bez prethodnog kopiranja.
* Dugo pritisnite dugme "Otvori knjigu" ili koristite njegove radnje čitača zaslona da biste uvezli ili izvezli podatke dokumenta (`.paperback`). To su iste datoteke koje koristi i verzija za računare. Na iOS-u se tako otvaraju i "Nedavni dokumenti", a na Androidu se tako otvara i dokument s web poveznice.

### Čitanje i slušanje

Svaka aplikacija nudi dva načina čitanja dokumenta. U tekstualnom načinu rada tekst čitate pomoću čitača zaslona. U načinu čitanja naglas Paperback vam čita tekst glasom koji odaberete u postavkama i nastavlja čitati u pozadini i na zaključanom zaslonu. Između njih se prebacujete prekidačem "Slušanje" i "Čitanje" ispod kartica.

Zvučne knjige, poput DAISY, M4B i MP3 knjiga, umjesto toga reprodukuju vlastiti snimak.

U načinu čitanja naglas poglavlje u kojem se nalazite navedeno je na vrhu zaslona, a klizač "Napredak kroz knjigu" pokazuje koliko ste odmakli kroz knjigu. Kliznite po njemu prema gore ili dolje, ili ga povucite, da biste se kretali kroz knjigu postotak po postotak, odnosno kroz snimak u zvučnoj knjizi. Na Androidu "Prikaži napredak poglavlja" ispod klizača pokazuje koliko ste odmakli kroz poglavlje i koliko je u njemu riječi preostalo, npr. "Poglavlje 3, 42%, 1.850 riječi je preostalo". U zvučnoj knjizi prikazuje vrijeme, npr. "Poglavlje 3, 4:10 od 12:00, preostalo: 7:50". Ponovo dodirnite da ga sakrijete.

### Traka za čitanje

Traka na dnu zaslona sadrži, s lijeva na desno:

* Jedinicu kretanja, npr. odlomak, naslov, stranicu ili poveznicu. Kliznite prema gore ili dolje po njoj da biste je promijenili.
* Dugmad za prethodno, reprodukciju i sljedeće. Dugmad za prethodno i sljedeće pomjeraju vas za jednu jedinicu kretanja.
* Brzinu govora. Kliznite prema gore ili dolje po njoj da biste promijenili koliko brzo Paperback čita.

Također možete kliznuti prema gore ili dolje po dugmetu za reprodukciju da biste se pomjerili za jednu jedinicu kretanja, bez posezanja za dugmadi za prethodno i sljedeće. Ako koristite samo to, postavka "Sakrij dugmad za prethodno i sljedeće" uklanja ih kako ne bi smetala čitaču zaslona. Postavka "Klizanje prema gore pomjera naprijed" određuje u kojem smjeru klizanje pomjera.

### Oznake i bilješke

Dugme za oznaku na vrhu zaslona označava mjesto na kojem se nalazite. Dodirnite ga da biste dodali oznaku na odlomak na kojem ste, a ponovnim dodirom je uklanjate. Čitač zaslona kaže "Odabrano" kada odlomak već ima oznaku. Prije uklanjanja oznake koja ima bilješku pojavljuje se pitanje.

* U načinu čitanja naglas oznaka se postavlja na početak odlomka koji se čita, pa se pri povratku na nju taj odlomak čita ispočetka. U tekstualnom načinu rada postavlja se na odlomak na kojem se nalazite.
* U zvučnoj knjizi bez teksta, kao što je MP3 knjiga, oznaka umjesto toga pamti tačno vrijeme, kao i na računaru.
* Dugo pritisnite dugme za oznaku ili koristite njegove radnje čitača zaslona da biste dodali ili uredili bilješku ili otvorili popis oznaka. Dok pišete bilješku, čitanje je pauzirano i nastavlja se kada zatvorite bilješku.
* U načinu čitanja naglas bilješka odlomka prikazuje se ispod njega. Dodirnite bilješku da biste je uredili.
* U tekstualnom načinu rada svaki odlomak ima radnje čitača zaslona za dodavanje i uklanjanje oznake te za dodavanje i uređivanje bilješke. Na iOS-u označeni odlomak nakon svog teksta kaže "Oznaka" ili svoju bilješku, a rotor "Oznaka" prelazi s jedne oznake na drugu.
* **Oznake** u izborniku "Više opcija" prikazuju sve oznake i bilješke, uz filtre "Sve", "Oznake" i "Bilješke". Popis se otvara na onoj koja je najbliža mjestu na kojem se nalazite. Odaberite neku da biste prešli na nju. Kliznite po oznaci na iOS-u, dugo je pritisnite na Androidu ili koristite radnje čitača zaslona da biste uredili njenu bilješku ili je izbrisali.
* Kada dokument ima oznake, "Oznaka" se pridružuje jedinicama kretanja na traci za čitanje, pa se dugmadima za prethodno i sljedeće krećete među njima.

Oznake i bilješke iste su kao na računaru, pa se prenose između uređaja u `.paperback` datoteci dokumenta.

### Više opcija

U izborniku "Više opcija" nalazi se sve ostalo, razvrstano u "Kretanje" i "Ova knjiga". Neke stavke rade malo drugačije u svakoj od aplikacija.

* **Čitaj naglas (Android, u načinu "Čitanje"):** pokreće i pauzira čitanje naglas bez napuštanja načina "Čitanje".
* **Sadržaj:** poglavlja knjige, otvorena na poglavlju koje trenutno čitate. Odaberite poglavlje da biste odmah prešli na njega. Stavke koje sadrže podređena poglavlja mogu se proširiti i sažeti pomoću radnji čitača zaslona.
* **Oznake:** vaše oznake i bilješke u ovom dokumentu, opisane iznad.
* **Elementi:** popis naslova ili poveznica u dokumentu. Između njih se prebacujete biračem "Vrsta" na iOS-u ili karticama na Androidu, a zatim odaberete stavku da biste prešli na nju.
* **Traži:** upišite šta tražite ili odaberite raniju pretragu iz historije pretraživanja te odaberite želite li razlikovati velika i mala slova, tražiti samo cijele riječi ili koristiti regularni izraz. "Traži prethodno" i "Traži sljedeće" prelaze na rezultat i izgovaraju gdje ste se našli, a pretraga ostaje otvorena kako biste mogli nastaviti. U načinu čitanja naglas traženje se pojavljuje i kao jedinica kretanja na traci za čitanje, pa se i odatle možete kretati kroz rezultate. Opcija **Zaustavi čitanje nakon rezultata pretrage** u postavkama, pod "Tekst u govor", podrazumijevano je uključena i zaustavlja čitanje nakon odlomka koji sadrži rezultat. Isključite je ako želite da se čitanje nastavi od rezultata, a da se kontrolama za prethodno i sljedeće na traci za čitanje i dalje krećete po pretrazi.
* **Idi na:** prelazi na red, stranicu ili postotak dokumenta. Šta od toga želite, birate biračem "Način".
* **Nedavni dokumenti** (na iOS-u dugim pritiskom na dugme "Otvori knjigu"; kada nijedan dokument nije otvoren, posljednjih nekoliko nalazi se i na glavnom zaslonu)**:** svi dokumenti koje ste otvorili, pri čemu svaki ima status "Trenutno otvoreno", "Zatvoreno" ili "Datoteka nedostaje". Svaki od njih ima dvije radnje čitača zaslona: "Ukloni" ga uklanja s popisa, a "Pronađi" vam omogućava da pronađete dokument čija je datoteka premještena. "Očisti nedavne dokumente" prazni popis bez brisanja ijednog dokumenta.
* **Zatvori sve** (na iOS-u dugim pritiskom ili radnjom čitača zaslona na bilo kojoj kartici, kada ih je otvoreno više od jedne)**:** zatvara sve otvorene dokumente.
* **Informacije o dokumentu:** naslov, autor, naziv datoteke, koliko ste odmakli kroz dokument te broj riječi, redova i znakova. Za zvučnu knjigu prikazuje i broj datoteka te, kada Paperback to može utvrditi, njihovo ukupno i prosječno trajanje.
* **Izvoz:** sprema dokument kao običan tekst, HTML ili Markdown.
* **Odbrojavanje za spavanje:** zaustavlja čitanje nakon 5, 10, 15, 30, 45 ili 60 minuta ili nakon vremena koje sami odredite. Ako ga ponovo otvorite dok radi, možete vidjeti koliko je vremena preostalo ili ga otkazati.
* **Pomoć:** otvara ovaj dokument s uputama.
* **Postavke:**
    * **Tekst u govor:** glas, brzina govora i visina glasa, dugme "Reprodukuj uzorak" za preslušavanje te pauza između odlomaka. Na Androidu možete odabrati i govorni mehanizam. Na iOS-u se ovdje nalazi i govorni rječnik: pravila koja mijenjaju način na koji se riječi izgovaraju, za sve glasove ili samo za neke.
    * **Čitljivost:** veličina teksta, prored, razmak između odlomaka, poravnanje, tekst visokog kontrasta, serifni font i topla "Papirna stranica", koja je podrazumijevano uključena. Na iOS-u možete birati i između svijetlog i tamnog izgleda. Obje aplikacije u načinu "Čitanje" prikazuju slike iz knjige, čije opise čitač zaslona i dalje čita.
    * **Ponašanje:** da li se vaši dokumenti ponovo otvaraju pri pokretanju aplikacije, u kojem smjeru klizanje po dugmetu za reprodukciju pomjera i da li se dugmad za prethodno i sljedeće skrivaju. Na Androidu se ovdje nalazi i ugrađeni pretraživač datoteka.

### Tastature i slušalice

Uz tastaturu rade sve prečice iz verzije za računare za otvaranje knjiga, nedavne dokumente, traženje, dijalog "Idi na", sadržaj, broj riječi (na Androidu), informacije o dokumentu, izvoz i odbrojavanje za spavanje, s tim da se na iOS-u umjesto `Ctrl` koristi `Cmd`. Isto vrijedi i za tastere s jednim slovom za kretanje po naslovima, stranicama, poveznicama i ostalim elementima, a `Razmak` pokreće i pauzira reprodukciju. I tasteri za oznake isti su kao na računaru: `B` i `Shift+B` prelaze na sljedeću i prethodnu oznaku, `N` i `Shift+N` na sljedeću i prethodnu bilješku, `Ctrl+Shift+B` dodaje ili uklanja oznaku, `Ctrl+Shift+N` dodaje ili uređuje bilješku, a `Ctrl+B` otvara popis oznaka. Na iOS-u tasteri s jednim slovom stižu do Paperbacka samo kada je VoiceOverova funkcija brzog kretanja jednim slovom (Quick Nav) isključena.

Na Androidu dugme na slušalicama jednim pritiskom pokreće i pauzira reprodukciju, s dva pritiska ide naprijed, a s tri pritiska vraća natrag.

## Podržani jezici

Paperback je preveden na mnoge različite jezike, a novi prijevodi se stalno dodaju. Potpuni popis nalazi se u nastavku.

Ako želite doprinijeti projektu prevođenjem, pročitajte naš [vodič za prevođenje](translating.md).

* Bosanski
* Češki
* Finski
* Francuski
* Japanski
* Kineski (pojednostavljeni)
* Mađarski
* Nizozemski
* Njemački
* Poljski
* Portugalski (Brazil)
* Ruski
* Srpski
* Španski
* Ukrajinski
* Vijetnamski

## Zasluge

### Razvoj

* Quin Gillespie: glavni programer i osnivač projekta.
* Aryan Choudhary: glavni saradnik.

### Donacije

Sljedeće osobe su finansijski podržale razvoj Paperbacka. Ako donirate, vaše ime neće automatski biti dodano na ovaj popis. Na njega uključujem samo osobe koje žele da njihova donacija bude javno vidljiva.

Napomena: Ako ste javni sponzor na GitHubu, smatrat ću to pristankom da vaše ime bude automatski uključeno na ovaj popis.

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

## Dnevnik promjena

[Dnevnik promjena](https://paperback.dev/changelog-bs.html) navodi šta je novo u svakoj verziji.
