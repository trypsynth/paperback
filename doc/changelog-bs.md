# Dnevnik promjena

## Verzija 1.3

### Dodano

#### iOS
* Prekidač "Slušanje" i "Čitanje" ispod kartica zamjenjuje stavke za promjenu načina u izborniku. "Slušanje" prikazuje poglavlje i veći dio teksta, s klizačem kroz knjigu, a kontrole na traci za čitanje izgledaju kao dugmad.
* "Čitanje" prikazuje slike iz knjige, s njihovim opisima kao potpisima.
* Paperbackove vlastite boje, topla "Papirna stranica" i mogućnost odabira serifnog fonta za tekst knjige. Na iPadu redovi zadržavaju ugodnu širinu.
* Kada nijedna knjiga nije otvorena, Paperback kaže šta radi, nudi "Otvori knjigu" i "Isprobaj oglednu knjigu", koja otvara ilustrovanu knjigu *Alisa u Zemlji čuda*.

#### Skeniranje
* "Spremi sken kao" sprema sken i kao JPEG slike ili PDF. Oni čuvaju samo slike, a ne prepoznati tekst.
* Na Windowsu "Skeniraj dokument" radi i s dokument kamerama, kao što je PEARL kompanije Freedom Scientific. Svaki pritisak na "Skeniraj sljedeću stranicu" snima jednu sliku, koja se posvjetljuje radi OCR-a.

#### Novi formati
* Japanske brajeve datoteke iz programa BES i uređivača koji pišu taj format (`.bes`, `.bet`), prevedene natrag u kanu, s naslovima koje je prepisivač označio.

#### Općenito
* Na Windowsu i macOS-u slike se prikazuju u tekstu, ispod odlomka kojem pripadaju.
* Na macOS-u VoiceOver na poveznicama u dokumentu govori "poveznica" i navodi ih u rotoru "Poveznice", a klik na poveznicu je otvara, kao i `Enter`.
* Kindle knjige kupljene na Amazonu i EPUB knjige zaključane pomoću Adobe, Apple ili Readium LCP zaštite javljaju da su zaštićene DRM-om, umjesto da se ne otvore kao da su oštećene.

### Promijenjeno
* Prikaz za čitanje ima novi podrazumijevani izgled: prelamanje riječi, veći font, podebljane naslove, margine i razmak između odlomaka.
* Nakon što na ažuriranje odgovorite s "Ne", Paperback čeka 12 sati prije nego što ponovo pita, umjesto da pita pri svakom pokretanju. Na kartici "Opće" u "Postavkama" odaberite 1 sat, 1 dan ili sljedeće pokretanje. "Provjeri ima li ažuriranja" i dalje uvijek provjerava.
* iOS: "Više opcija" je grupisano, "Nedavni dokumenti" su u "Otvori knjigu", "Zatvori sve" je na karticama, a "Broj riječi" uklonjen je iz izbornika. "Informacije o dokumentu" i dalje prikazuju broj riječi.
* iOS: brzina govora i visina glasa u "Postavkama" te brzina na traci za čitanje po jedna su podesiva kontrola za VoiceOver, a klizač napretka izgovara samo postotak.
* Linux: postavljanje pita ista pitanja kao instalacijski program za Windows, Paperback se prikazuje u "Otvori pomoću" za svaki format koji čita, a upravitelji datoteka sada prepoznaju brajeve, Info, OS/2 i Kindle datoteke.

### Ispravljeno
* Kineske i japanske knjige broje svaki znak i kanu kao riječ, pa broj riječi i vrijeme čitanja više nisu znatno premali.
* ZIP arhiva s dijelovima zvučne knjige napravljena na Macu više ne prikazuje Macove skrivene datoteke kao zapise i otvara se mnogo brže.
* iOS: dugi odlomci čitaju se do kraja na iOS-u 27.2, umjesto da se preskoči na sljedeći odlomak.
* iOS: zaključani zaslon pokazuje dokle ste stigli u zvučnoj knjizi i koliko ona traje.
* iOS: knjige ponovo otvorene pri pokretanju prikazuju se kao otvorene u "Nedavnim dokumentima", svaka je navedena jednom, a knjiga iz Paperbackove mape ponovo se pronalazi nakon reinstalacije.
* Linux: prored i razmak između odlomaka rade.

## Verzija 1.2

### Dodano

#### Skeniranje
* "Datoteka" > "Skeniraj dokument" skenira papir sa stakla skenera ili iz ulagača dokumenata, s jedne ili obje strane, pomoću sistemske podrške za skeniranje, uključujući mrežne skenere. Paperback izgovara svaki korak, čita svaku stranicu pomoću OCR-a čim stigne, okreće stranice ubačene naopako ili bočno i otvara sken kao dokument koji možete čitati, pretraživati i izvesti.
* "Ponovo skeniraj" zamjenjuje stranicu koja je loše ispala, prazne strane mogu se izostaviti kod dvostranog skeniranja, a "Spremi sken kao" sprema sken, s njegovim tekstom, gdje odaberete. Sken prekinut rušenjem programa oporavlja se do posljednje potpune stranice.

#### Čitanje naglas
* Svaki dokument možete slušati naglas, uz OneCore ili SAPI 5 glasove na Windowsu i sistemske glasove na macOS-u. `Ctrl+Razmak` pokreće i zaustavlja čitanje, tasteri za premotavanje preskaču odlomke, a tasteri za brzinu i jačinu rade kao u zvučnim knjigama.
* Na kartici "Zvuk" u postavkama odaberite glas, brzinu, visinu glasa i pauzu između odlomaka, isprobajte ih dugmetom za uzorak i dodijelite pojedinoj knjizi vlastiti glas.
* Čitanje počinje od kursora, ponovo počinje gdje god ga pomjerite i pomjera kursor na svaku riječ dok se izgovara.
* Govorni rječnik, na kartici "Zvuk" u postavkama, mijenja način na koji se riječi čitaju naglas: svako pravilo zamjenjuje riječ ili uzorak, može se odnositi samo na cijele riječi ili biti regularni izraz i može se uključiti i isključiti.

#### Brajica
* Braille Ready Files (`.brf`) i PEF knjige otvaraju se prevedene natrag u običan tekst, prema brajevom kodu koji odaberete u postavkama.
* eBraille knjige (`.ebrl`) otvaraju se kao običan tekst kada ga sadrže, a u suprotnom se prevode natrag pomoću brajevog koda koji navode.
* NLS BARD brajeve knjige, iz ZIP datoteke ili njenog `.bopf`, otvaraju se kao jedna knjiga od svih svezaka, prema brajevom kodu navedenom u njihovom paketu.
* Za čitanje brajevih knjiga na brajevom redu, postavka na kartici "Dokumenti" zadržava ih na brajici, kao Unicode brajicu, pa čitač zaslona prikazuje brajicu onoga ko je knjigu pripremio umjesto da običan tekst ponovo prevodi na brajicu. `pb --keep-braille` radi isto.
* Prepoznaju se brajeve datoteke pisane brajevim ASCII skupom druge zemlje, kao što su norveški, danski, francuski, španski, slovački, češki ili mađarski.

#### Scribe for Documents
* Dokumente možete pretvarati pomoću usluge Scribe for Documents kompanije Pneuma Solutions, na Windowsu i macOS-u, iz "Usluge" > "Scribe" > "Pretvori dokument", i početi čitati dok stranice još stižu. Pretvoreni otvoreni dokument pojavljuje se u njegovoj kartici.
* Prijavite se na Scribe na kartici "Scribe" u postavkama, gdje možete vidjeti i koliko vam je stranica preostalo te postaviti zadane postavke pretvaranja svog računa.
* "Usluge" > "Scribe" > "Moji dokumenti" ponovo otvara ranije pretvorene dokumente ili ih premješta u smeće.

#### Novi formati
* XPS i OpenXPS dokumenti.
* RAR arhive i RAR stripovi (`.cbr`).
* GNU Info priručnici, komprimovani gzipom ili podijeljeni, s njihovim izbornicima, unakrsnim referencama i indeksom.
* OS/2 datoteke pomoći i knjige (`.inf`, `.hlp`), s njihovim slikama i poveznicama.
* PalmDOC knjige.
* `.shtml` stranice i EPUB knjige koje nisu zapakovane u ZIP, a otvaraju se preko svoje `.opf` datoteke.
* ZIP arhiva s MP3 ili M4B dijelovima otvara se kao jedna zvučna knjiga.
* Qt datoteke pomoći (`.qch`), dokumentacija koju čitaju Qt Assistant i Qt Creator, kao što je dokumentacija za Qt i CMake.
* QRead knjige (`.qrd`), kopije koje je QRead spremio od svake knjige koju je otvorio, a koje se prvi put otvaraju tamo gdje je QRead stao.

#### Zvučne knjige
* "Idi na vrijeme" (`Ctrl+J`) prelazi na određeno vrijeme, kao što je `1:23:45` ili `+5:00`.
* `=` sada govori i dokle ste stigli u knjizi i koliko ona traje, a `Shift+=` govori isto za poglavlje, što se nalazi i u izborniku "Zvuk" kao "Najavi napredak poglavlja".
* "Idi na postotak" reprodukuje od te tačke, a ne od početka poglavlja u kojem se ona nalazi.
* Dugmad za reprodukciju, pauzu i preskakanje na slušalicama upravljaju knjigom, a reprodukcija prelazi na novi zadani izlazni uređaj kada se on promijeni.

#### Općenito
* "Prijavi problem", u izborniku "Pomoć", šalje izvještaj o tome šta je pošlo po zlu, a nudi se i pri sljedećem pokretanju nakon što se Paperback neočekivano zatvori.
* `Shift+=` u tekstualnoj knjizi govori koliko ste odmakli kroz poglavlje i koliko je riječi preostalo.
* Slike s praznim opisom u EPUB i HTML knjigama prikazuju se kada su dovoljno velike da budu dio sadržaja, kao što su skenirana pisma i figure.
* Moguće je kretati se i do formula unutar poveznica i ćelija tabela.
* HTML izvoz zadržava blok citate, figure, popise definicija, bočne napomene, prijelome redova te gornje i donje indekse.
* Na Windowsu čitači zaslona dok čitate govore "poveznica" na poveznicama u dokumentu, a klik na poveznicu je otvara, kao i `Enter`.
* Postavka rasporeda stranice za PDF dokumente koji se čitaju pogrešnim redoslijedom, na kartici "Dokumenti" u postavkama te za pojedini dokument u "Prikaz" > "Raspored stranice": opcija po kolonama pronalazi kolone prema položaju teksta umjesto da prati dokument, a može i svaki red držati zasebno. Zamjenjuje postavku koja je redove držala zasebno. `pb --layout` radi isto.

#### iOS i Android
* "Idi na" ima način "Vrijeme" za zvučne knjige, s prečicom `Cmd+J` na iPad tastaturi, a zaslon za reprodukciju pokazuje dokle ste stigli i koliko knjiga traje.
* Svaka knjiga pamti svoju jedinicu kretanja.
* "Zatvori sve", u izborniku "Više opcija", zatvara sve otvorene dokumente.
* Oznake i bilješke, preko dugmeta u gornjoj traci čitača: dugo ga pritisnite ili koristite radnje čitača zaslona da biste dodali bilješku ili otvorili popis oznaka. To su iste oznake koje čuva verzija za računare, pa se prenose u `.paperback` datotekama, a uz tastaturu rade i tasteri za oznake s računara.
* Dodir na napredak ispod trake za čitanje naglas prebacuje ga na napredak poglavlja: njegov naziv, postotak i preostale riječi, ili njegova vremena u zvučnoj knjizi.
* Postavka rasporeda stranice za PDF dokumente koji se čitaju pogrešnim redoslijedom nalazi se u postavkama, a za pojedini PDF ili XPS dokument u izborniku "Više opcija".
* Android ima govorni rječnik, u postavkama, a obje aplikacije sada primjenjuju njegova pravila potpuno isto kao verzija za računare. Pravila spremljena na iOS-u prenose se pri prvom otvaranju.

#### pb
* pb je dva do četiri puta brži na većini tekstualnih formata i istovremeno pretvara onoliko dokumenata koliko ima procesora ili koliko navede `--jobs`.
* `--braille-table` bira kod brajeve knjige, `--list-braille-tables` ispisuje popis kodova, a `--version` kaže o kojem se pb-u radi.

### Promijenjeno
* Postavke su podijeljene na šest kartica, po jedna za svaku vrstu postavki.
* PDF dokumenti, veliki CHM priručnici i MOBI knjige otvaraju se brže.
* Instalacijski program za Windows postavlja manje pitanja: Paperback se prikazuje u izborniku "Otvori pomoću" za svaki format koji čita, a instalacija nudi samo da ga postavi kao zadanu aplikaciju za EPUB knjige i PDF datoteke. Prečica u izborniku Start sada je podrazumijevano uključena.
* Instalacijski program za Windows otvara se na jeziku prikaza vašeg Windowsa kada je Paperback preveden na njega, a pita koji jezik koristiti kada nije.

### Ispravljeno

#### Općenito
* Prečice s interpunkcijom rade na svakom rasporedu tastature, prema položaju tastera na američkoj tastaturi.
* Paperback se više ne zamrzava kada prečica sa `Shift` i interpunkcijskim znakom otvori postavke, kada se iz komandne linije otvori datoteka koju ne može pročitati ili kada rezultati OCR-a, datoteka iz druge instance ili odbrojavanje za spavanje stignu dok je otvoren neki dijalog.
* Vrlo duboko ugniježđeni HTML i XML dokumenti više ne ruše program.
* Konfiguracija koja se ne može učitati čuva se kao `.bad` datoteka umjesto da bude prepisana, a spremanje je više ne može ostaviti napola zapisanu.
* "Datoteka" > "Izlaz" sprema veličinu prozora i otvorenu karticu te uklanja ikonu iz sistemske trake.
* Paperback sakriven u sistemskoj traci više ne opterećuje jezgro procesora, a zatvoreni dijalozi više ne ostaju u memoriji.
* Otvaranje više datoteka dok je Paperback pokrenut otvara ih sve.
* Naslov dokumenta najavljuje se kada se dokument otvori, a da se prije toga ne zatvara nijedan dijalog.
* Broj poglavlja stavke sadržaja najavljuje se zajedno s njegovim naslovom.
* Na macOS-u i Linuxu dokument predug da bi se učitao odjednom više ne bježi do svog kraja i ne sprema to kao položaj čitanja.
* Na macOS-u reprodukcija prelazi na novi zadani izlazni uređaj, na primjer kada se iskopčaju slušalice, umjesto da utihne dok se Paperback ponovo ne pokrene.
* Na macOS-u VoiceOver čita kontrole svake grupe u postavkama unutar te grupe, brojčana polja kao što je brzina čitanja imenuje prema njihovim oznakama i više ne čita naziv padajućeg popisa dva puta.

#### Dokumenti
* Stranice koje za raspored koriste tabelu čitaju se kao tekst, pa u njima rade traženje, `Enter` i naslovi.
* Wordovi popisi koji ponovo počinju numeraciju numerišu se svaki put isto, od vrijednosti od koje počinju iznova.
* Redovi OpenDocument tabela unutar redova zaglavlja i grupa redova više se ne ispuštaju.
* Ugniježđeni popisi u DTBook knjigama zadržavaju svoje nivoe.
* Oštećene MOBI datoteke više ne ruše program.
* Stranica priručnika koja preusmjerava na stranicu koja nije instalirana navodi koja je to stranica.
* Tekstualne datoteke u srednjoevropskoj ili drugoj nacionalnoj kodnoj stranici te DOS tekstualne datoteke otvaraju se s ispravnim znakovima umjesto sa simbolima unutar riječi.
* Stavka sadržaja čije se sidro nalazi unutar reda s naslovom, kao iza ukrasnog početnog slova, vodi na početak tog reda, a naslov se čita onako kako je red napisan.
* Markdown izvoz više ne zapisuje prazne oznake za podebljani ili kurzivni tekst.

#### iOS i Android
* iOS: čitanje naglas više se ne zaustavlja nakon prvog odlomka na iOS-u 27.3.
* iOS: zatvorena preuzeta knjiga ostaje zatvorena.
* Android: poveznice, slike i tabele više se ne postavljaju pogrešno iza emoji znaka u istom redu.
* Uklanjanje otvorenog dokumenta iz nedavnih dokumenata zatvara ga, kao i na Windowsu.
* iOS: VoiceOver u nedavnim dokumentima više ne nudi radnju "Ukloni" dva puta, a veličina teksta i pauza između odlomaka u postavkama su po jedna podesiva kontrola.

#### Linux
* Verzija za Linux ponovo radi na Ubuntuu 24.04 i drugim sistemima s njegovim glibc-om.
* Datoteka poslana pokrenutoj instanci otvara se odmah.

## Verzija 1.1

### Dodano

#### Općenito
* Prijevod na mađarski jezik i korisnički vodič na mađarskom.
* Otvaranje dokumenta s poveznice, na svim platformama. `F5` ga ponovo preuzima.
* `F5` ponovo učitava dokument.
* Pomoću `Ctrl+1` do `Ctrl+9` prelazite na prvih devet otvorenih dokumenata.
* `Ctrl+Tab` i `Ctrl+Shift+Tab` prebacuju između dokumenata i na macOS-u i Linuxu.
* Dijalog za otvaranje i dijalog "Svi dokumenti" otvaraju svaki dokument koji odaberete, svaki u vlastitoj kartici.
* Spremanje slike iz kontekstnog izbornika.
* Izvoz oznaka i bilješki kao tekst ili HTML.
* Postavke za nivo dnevnika i za to da li traženje označava pronađeni tekst.
* Prečica za prozor može biti bilo koji taster, a postavlja se na novoj kartici "Na nivou sistema" u dijalogu za prečice na tastaturi.
* Kopiranje izgovara koliko je teksta kopirano, a tekst ostaje u međuspremniku i nakon zatvaranja Paperbacka.
* Svaka stavka izbornika ima vlastiti taster za brzi pristup na svakom jeziku.
* ZIP arhiva koju Paperback ne može pročitati kao dokument otvara se kao popis dokumenata koje sadrži.

#### Novi formati
* Word za Windows 1 i 2, Word za DOS, Word za Mac 4 i 5 te Unicode izdanja Worda 6 i 95.
* PowerPoint 95.
* Komprimovane FictionBook knjige (`.fb2.zip`).
* DAISY 3 knjige koje se sastoje samo od DTBook datoteke u ZIP arhivi ili samo od zvuka.

#### OCR
* OCR na Linuxu, pomoću Tesseracta.
* "Prepoznaj trenutnu stranicu" (`Ctrl+Shift+R`) ponovo prepoznaje stranicu na kojoj se nalazite, čak i ako ona već ima tekst.
* `Enter` na slici čita tekst s nje.
* Prepoznati tekst prati raspored stranice i pamti se, pa se skenirani dokument otvara sa svojim tekstom.
* Skupni OCR može ponovo prepoznati stranice koje već imaju tekst, prepoznaje više stranica istovremeno i zaustavlja se kada zatvorite dokument.

#### Zvučne knjige
* Brzine do 4x na svim platformama, koje se pamte između sesija.
* Kontrole jačine zvuka.

#### PDF dokumenti
* Novi mehanizam za PDF: brži je, koristi sva jezgra procesora i ne treba mu biblioteka pdfium.
* Naslovi se pronalaze i na neoznačenim stranicama, a naslovi dokumenata su tačniji.
* Postavka za zadržavanje zaglavlja i podnožja koja se ponavljaju na stranicama.

#### Ostali dokumenti
* Word: numerisani i nenumerisani popisi, fusnote, endnote, komentari, alternativni tekst slika, kretanje po popisima i Wordove vlastite stranice.
* OpenDocument: fusnote i komentari nakon teksta.
* Naslovi i autori iz metapodataka dokumenta u Word, PowerPoint, OpenDocument, RTF, Markdown i reStructuredText dokumentima.
* Stripovi: naslov, scenarista, vrste stranica i oznake iz datoteke ComicInfo.xml.
* FB2: naslovi, sadržaj i stihovi u zasebnim redovima.
* Slike u MOBI, KF8 i komprimovanim DAISY knjigama mogu se spremiti i pročitati pomoću OCR-a.
* Matematičke formule između znakova dolara u Markdown dokumentima.
* Sphinx direktive u reStructuredText dokumentima.
* Slike bez opisa prikazuju se kao [Slika].

#### iOS i Android
* Red "Jezik" u postavkama.
* "Informacije o dokumentu" prikazuju koliko ste odmakli, a za zvučnu knjigu i broj datoteka i trajanje.
* Tekstualni način se pamti.
* Nakon traženja možete nastaviti neprekidno čitanje.
* iOS: tekstualni način je iznova izgrađen za VoiceOver. VoiceOverova komanda "Read All" prolazi kroz cijelu knjigu, rotori dosežu sve njene dijelove, popisi i tabele su pravi popisi i tabele, klizanje s tri prsta okreće stranice, a dodir s tri prsta izgovara stranicu i postotak.
* iOS: glas, brzina govora i visina glasa za svaku knjigu posebno, u stavci "Govor za ovu knjigu".
* iOS: dokumenti zaštićeni lozinkom.
* iOS: komprimovane DAISY knjige i MP3 zvučne knjige mogu se podijeliti u Paperback.
* iOS: odbrojavanje za spavanje zaustavlja i zvučne knjige.
* iOS: slovački i ukrajinski jezik.
* Android: promjene brzine govora i visine glasa primjenjuju se na odlomak koji se upravo čita i rade sa sistemski zadanim govornim mehanizmom.
* Android: aplikacija radi na x86_64 uređajima.

#### macOS
* Univerzalna aplikacija koja izvorno radi i na Intelovim procesorima i na Apple siliconu.
* pb je uključen u aplikaciju.

#### pb
* Pretvaranje po stranicama, cijele mape, popisa datoteka (`--files-from`) ili dokumenta s poveznice.

### Promijenjeno
* Traka izbornika je reorganizovana u osam izbornika.
* Statusna traka prikazuje "Napredak" umjesto "Čitanje".
* Komande iz izbornika izgovaraju šta su uradile, umjesto da ih nadjača zatvaranje izbornika.
* Ažuriranja normalno zatvaraju Paperback i vraćaju ga u prvi plan.
* Ogromne tekstualne datoteke otvaraju se uz djelić memorije, a ograničenje od 4 GB više ne postoji.
* Pretvaranje MOBI, Word i HTML dokumenata, "Traži sve" i pretraga u dijalogu "Svi dokumenti" su brži.
* Izvršna datoteka za Windows manja je za 3 MB.

### Ispravljeno

#### Općenito
* Prečice s interpunkcijom na rasporedima tastature na kojima je za njih potreban `Shift`; dijalog za prečice na tastaturi označava svaku prečicu koju vaš raspored ne može otkucati.
* Fokus se vraća na dokument nakon `Win+D`.
* Rušenja pri otvaranju oznaka za novi dokument, u "Traži sve" i kod nekih oštećenih MOBI datoteka.
* Traženje pomoću regularnog izraza označava cijeli rezultat.
* Statusna traka zvučne knjige više ne prelazi naizmjenično s napretka zvuka na napredak teksta.
* Broj riječi uključuje i tekst pročitan pomoću OCR-a.
* Skenirane stranice više ne izgovaraju vlastitu sliku.
* Opcija PATH u instalacijskom programu.
* Ažuriranja na Linuxu pronalaze svoja preuzimanja, a AppImage se ažurira kao AppImage.
* Red s komentarom u Word i OpenDocument datotekama je preveden.

#### Dokumenti
* Windows Write datoteke koje su se otvarale kao binarne.
* PDF: tekst koji se ponavljao na prijelomima stranica u označenim PDF dokumentima, druge kolone koje su se čitale prije prvih, izgubljeni razmaci i crtice na kraju redova, tekst u Type 3 fontovima i tačkice u sadržaju.
* RTF: završeci redova sa samim CR znakom, popisi s crticama kao oznakama, tekst prije prvog odlomka, tekst s dijakriticima i CJK tekst, tekst izgubljen nakon escapeovane obrnute kose crte i RTF spremljen kao `.doc`.
* Word i PowerPoint datoteke s oštećenom unutrašnjom strukturom koje Word ipak otvara.
* Tekst u Word dokumentima unutar praćenih promjena, polja i ćelija tabela.
* PowerPoint: poveznice, slajdovi bez teksta i emoji znakovi.
* `<` i `&` u ćelijama tabela u Word, PowerPoint i OpenDocument datotekama.
* OpenDocument datoteke zaštićene lozinkom iz aktuelnog LibreOfficea.
* CHM datoteke u njihovoj kodnoj stranici te HTML i DAISY datoteke u kodiranju koje navode.
* Komprimovane DAISY knjige čije reference koriste pogrešna velika i mala slova i DAISY 2.02 knjige koje su čitale samo prvu frazu odjeljka.
* Stranice priručnika koje se preusmjeravaju pomoću `.so`.
* Uvodni metapodaci (front matter) u Markdown dokumentima koji su se čitali kao tekst.

#### macOS
* Kretanje na početak reda, aktiviranje tastaturom i obavještenja o kopiranju.
* VoiceOverova komanda za kontekstni izbornik otvara Paperbackov kontekstni izbornik.
* Prečice iz izbornika više se ne izgovaraju preko onoga što rade.

#### iOS i Android
* iOS: pokretanje aplikacije više se ne prekida dok se vraćaju velike knjige.
* iOS: aplikacija se ponovo otvara na kartici koju ste čitali, zatvaranje kartice više ne čita prethodnu knjigu, a nedavni dokumenti zadržavaju svoj redoslijed.
* iOS: zvučne knjige se više ne raspakuju iznova pri svakom pokretanju.
* iOS: pravila govornog rječnika s regularnim izrazima prihvataju `\1`.
* Android: čitanje naglas iz dokumenata zaštićenih lozinkom.
* Android: "Prethodno" na početku više ne čita ponovo prvi odlomak, a tekstualni način više ne skače pri pomicanju.
* Android: manja potrošnja baterije tokom čitanja i pauze.

## Verzija 1.0

Verzija 1.0 je prvo izdanje dostupno na svih pet platformi: Windowsu, macOS-u, Linuxu, iOS-u i Androidu, a aplikacije za iOS i Android nalaze se na App Storeu i Google Playu.

### Dodano

#### Općenito
* Podrška za Linux, u obliku AppImage ili tar.gz paketa, uz integraciju s radnim okruženjem, tako da se dokumenti otvaraju iz upravitelja datoteka.
* Početak odabira možete označiti pomoću `Alt+F9`, sve od tog mjesta do mjesta do kojeg ste stigli kopirati pomoću `Alt+F10`, a na označeni početak vratiti se pomoću `Alt+Shift+F9`. Tako dug dio teksta možete kopirati bez označavanja strelicama uz `Shift`. Sve tri komande nalaze se u izborniku "Alati" > "Odabir i kopiranje".
* Prečica `=` sada uz postotak izgovara i stranicu, npr. "15%, stranica 30", a kod dokumenata bez brojeva stranica radi kao i prije.
* Dijalog "O Paperbacku" sada prikazuje licencu Paperbacka i sve prevoditelje.
* Prijevod na ukrajinski jezik.

#### Novi formati
* Arhive stripova (`.cbz`).
* M4B zvučne knjige, podijeljene na poglavlja.
* Stranice priručnika, u formatu `man` i BSD `mdoc`, komprimovane gzipom ili ne.
* MP3 zvučne knjige, podijeljene na poglavlja kada ih datoteka sadrži.
* reStructuredText dokumenti.
* Windows Write (`.wri`) datoteke.
* WinHelp (`.hlp`) datoteke.
* Word 6 i Word 95 dokumenti.

#### OCR
* Skenirane PDF stranice sada se mogu prepoznati pomoću OCR-a ugrađenog u Windows i macOS. Pritisnite `Enter` na skeniranoj stranici da biste je prepoznali ili za raspon stranica koristite skupni OCR (`Ctrl+Shift+O`).

#### Kretanje
* MathML formule u EPUB i HTML dokumentima prikazuju se kao AsciiMath pomoću alata MathCAT. Koristite `M` ili `Shift+M` za kretanje po formulama, a zatim `Enter` ili `Razmak` da biste izvorni MathML otvorili u prikazu formule.
* Dugme "Traži sve" u dijalogu "Traži", koje prikazuje popis svih redova s rezultatima, tako da možete odmah preći na onaj koji želite.
* Prikazi tabela, popisa i stranica u popisu elemenata (`F7`).
* Dijalozi "Idi na red", "Idi na stranicu" i "Idi na postotak" sada prihvataju `+n` i `-n` za pomjeranje u odnosu na trenutni položaj.
* EPUB, MOBI i CHM knjige koje nemaju vlastite naslove sada dobijaju kretanje po naslovima na osnovu sadržaja.
* KF8 (AZW3) knjige sada podržavaju kretanje po odjeljcima.
* EPUB stranice koje sadrže samo sliku sada za nju prikazuju jedan red, tako da se možete zaustaviti na njima umjesto da ih odmah preskočite.

#### Zvučne knjige
* Kontrole brzine reprodukcije, od upola sporije do tri puta brže. Koristite `Ctrl+Shift+.` i `Ctrl+Shift+,` ili izbornik "Alati".
* Oznake i bilješke u knjigama koje sadrže samo zvuk sada pamte tačno vrijeme u kojem ste ih postavili.
* Sljedeći i prethodni položaj (`Alt+Strelica lijevo` i `Alt+Strelica desno`) sada rade i u zvučnim knjigama.
* Napredak kroz zvučnu knjigu sada se mjeri prema njenom snimku, pa "Idi na postotak" i statusna traka odgovaraju onome koliko ste zaista odmakli.

#### Nedavni dokumenti
* Stavka "Očisti nedavne dokumente" u podizborniku "Nedavni dokumenti".

#### PDF dokumenti
* Postavka koja svaki red PDF dokumenta zadržava kao zaseban red, umjesto da redove spaja u odlomke.
* Slike i figure u PDF dokumentima sada se izgovaraju.
* PDF dokumenti koji sadrže strukturu za čitanje, ali nisu označili nijednu svoju sliku, sada izgovaraju te slike umjesto da ih potpuno izostave iz knjige.

#### Web prikaz
* Svaki dokument sada se može otvoriti u web prikazu, a ne samo EPUB, HTML i Markdown dokumenti.

#### Čitljivost
* Naslovi se sada prikazuju veličinom koja odgovara njihovom nivou, a slike i tabele su odvojene od okolnog teksta.

#### pb
* `pb --list-formats` prikazuje sve formate koje pb može pročitati.
* pb sada navodi koju datoteku nije mogao pročitati i zašto.

### Ispravljeno

#### Općenito
* Knjiga koja se ponovo otvori pri pokretanju sada se odmah čita, umjesto da ostane prazna dok je ne zatvorite i ponovo otvorite.
* Dokument čija datoteka nedostaje sada se može ukloniti iz dijaloga "Svi dokumenti", umjesto da ostaje na popisu koliko god puta potvrdili uklanjanje.
* Ispravljeno je rušenje programa prilikom zatvaranja Paperbacka.
* Zatvaranje Paperbacka sada odmah skriva prozor, umjesto da ga ostavlja na zaslonu dok sprema podatke.
* Velike knjige s malo oblikovanja sada se otvaraju otprilike dvostruko brže.
* Poruke pokrenute iz izbornika, poput "Ovaj dokument nema zvučni zapis", čitač zaslona više ne prekida prije nego što ih čujete.
* Otvaranje dokumenta više ne ostavlja stavku "Ponovo otvori posljednji zatvoreni" omogućenom kada nema šta ponovo otvoriti.
* Paperback više ne pokušava iznova otvarati nestale dokumente s popisa nedavnih dokumenata i ograničava broj nedavnih dokumenata koje sprema.
* Stara INI datoteka s postavkama sada se briše nakon što se prenese u novi format.
* Naslovi dijaloga za font i boju, kao i izbornik "Izvezi kao" na vijetnamskom jeziku, sada su prevedeni.
* Nakon ažuriranja ponovo pokrenuti prozor sada dolazi u prvi plan, umjesto da ostane iza svih ostalih prozora u `Alt+Tab` popisu.
* Prelamanje riječi sada se odmah primjenjuje na velike dokumente, bez ponovnog učitavanja cijelog dokumenta.

#### Kretanje
* `Alt+Strelica lijevo` sada vas vraća na mjesto s kojeg ste skočili, a ne na neki stariji položaj.
* Zvučni signali oznaka sada se reprodukuju samo kada pređete preko oznake, a ne kada dođete na red na kojem se ona nalazi.
* Zatvaranje sadržaja, popisa elemenata i dijaloga za prelaženje sada vas odmah vodi na red na koji ste došli, umjesto da morate slušati kako čitač zaslona ponovo čita cijeli prozor.
* "Idi na red", "Idi na stranicu" i "Idi na postotak" sada odbijaju brojeve izvan dokumenta, umjesto da vas bez upozorenja odvedu negdje drugdje.
* NVDA više ne prekida obavještenje kada dokument nema stranica.
* Pritiskanje dugmeta "U redu" u sadržaju bez pomjeranja sada vodi na stavku koja je već bila odabrana.
* Sadržaj, popis elemenata i popis oznaka više ne usporavaju niti se zamrzavaju u knjigama s hiljadama stavki.
* Tasteri `Strelica gore` i `Strelica dolje` sada pamte kolonu kursora za svaki dokument posebno, umjesto da je prenose kada promijenite karticu.

#### Zvučne knjige
* Reprodukcija zvuka na macOS-u sada koristi `Ctrl+Razmak`, jer `Command+Razmak` pripada Spotlightu.

#### PDF dokumenti
* Ispravljena je greška zbog koje su se PDF dokumenti izvezeni iz Apple Pagesa čitali kao običan tekst, bez naslova i popisa s kojima su napisani.
* Ispravljena je greška zbog koje su se odlomci i naslovi u PDF dokumentima dijelili na svakom redu, a riječi razdvajale na razmacima.
* Ispravljena je greška zbog koje su se numerisani naslovi u PDF dokumentima spajali u jedan naslov.
* Ispravljena je greška zbog koje su se PDF dokumenti čije stablo strukture ne vodi ni do kakvog teksta otvarali prazni.
* Redovi napisani fontom fiksne širine, poput koda, više se ne spajaju u odlomke.
* Zaglavlja i podnožja stranica više se ne čitaju na svakoj stranici neoznačenih PDF dokumenata.
* PDF dokumenti koji zaglavlja i podnožja svojih stranica označavaju kao običan tekst više ne ponavljaju naslov i broj stranice između dva odlomka na svakoj stranici.
* PDF dokumenti sada prikazuju svoj stvarni naslov, a ne naziv datoteke.

#### MOBI/AZW3 knjige
* Velikim MOBI knjigama više ne ponestaje memorije i više se ne prekidaju nakon 20 MB.
* MOBI i AZW3 knjige sada se otvaraju mnogo brže.
* Ispravljena je greška zbog koje su MOBI knjige gubile popis poglavlja.
* Ispravljen je izobličen tekst na mjestima gdje MOBI knjige prelaze iz jednog zapisa u sljedeći.

#### Web prikaz
* Web prikaz više ne učitava odjednom cijelu ogromnu knjigu.
* Web prikaz sada prikazuje dokumente u cijelosti kada ih i čitač prikazuje u cijelosti, a ne samo njihov dio.

#### Ostali formati
* FictionBook (.fb2) knjige napisane u kodiranju windows-1251, a takva je većina njih, sada se otvaraju, umjesto da ih uopšte nije moguće pročitati.
* FictionBook knjige koje koriste imenski prostor ili HTML entitet koji nikada nisu deklarisale sada se otvaraju, umjesto da budu odbijene kao oštećene.
* Knjige u starijim kodiranjima znakova sada se otvaraju mnogo brže.
* Ispravljena je greška zbog koje su se pojedine kineske tekstualne datoteke otvarale kao izobličen tekst.
* OpenDocument datoteke zaštićene lozinkom sada traže lozinku, umjesto da budu prijavljene kao oštećene.
* Starije PowerPoint datoteke zaštićene lozinkom sada se otvaraju, a slajdovi starijih PowerPoint prezentacija više ne gube tekst.
* Tekstualne datoteke spremljene s ekstenzijom `.rtf` sada se otvaraju kao tekst, umjesto da otvaranje ne uspije uz grešku.
* RTF kontrolne riječi više se ne prikazuju kao tekst.

### iOS i Android

Aplikacije za iOS i Android otvaraju sve formate koje otvara i verzija za računare, a uključuju:

* Čitanje naglas, s odabirom glasa, brzine i visine glasa, kontrolom brzine govora direktno na traci za čitanje i opcionalnom pauzom između odlomaka.
* Reprodukciju DAISY, M4B i MP3 zvučnih knjiga, koja se nastavlja u pozadini i na zaključanom zaslonu.
* Kretanje po naslovima, stranicama, poveznicama, tabelama, popisima i drugim elementima s trake za čitanje, uz sadržaj i traženje.
* Odbrojavanje za spavanje, broj riječi i izvoz dokumenata, a na iOS-u i govorni rječnik. Na iOS-u izvoz ide kroz izbornik za dijeljenje, pa knjigu možete poslati u drugu aplikaciju ili u aplikaciju Files, u drugom formatu ili u izvornom obliku.
* Opcije za veličinu teksta, razmake i tekst visokog kontrasta.
* Prečice na tastaturi koje odgovaraju onima u verziji za računare.

## Verzija 0.9.2
* Zvučne knjige više ne tjeraju čitač zaslona da izgovara niz razmaka kada fokusirate tekstualno polje.
* U zvučnim knjigama se sada izgovara naziv datoteke dok se krećete kroz njih po odjeljcima.
* Zvučne knjige sada prijavljuju svoju stvarnu dužinu, umjesto da za svaku datoteku tvrde da traje 24 sata.
* Zatvaranje web prikaza tasterom `Escape` više ne prikazuje upozorenje za otklanjanje grešaka nakon što ste u njemu otvorili poveznicu.
* Kopiranje nakon odabira cijelog teksta sada kopira cijeli dokument, a ne samo njegov trenutno učitani dio.
* Traženje sada odmah prelazi na pronađeni red, umjesto da morate slušati kako čitač zaslona ponovo čita prozor dok se fokus vraća na knjigu.
* Ispravljena je greška zbog koje se EPUB knjige sa zalutalim ZIP64 blokom nisu otvarale, uz poruku "Invalid local file header".
* Ispravljena je greška zbog koje su se dugi dokumenti vraćali prema početku dok ih je čitač zaslona neprekidno čitao.
* Poveznice u web prikazu sada vas vode na odjeljak na koji upućuju, umjesto da ne uspiju uz poruku "File not found".
* Automatsko obavještenje "Dokument je ponovo učitan" više ne prekida čitač zaslona usred rečenice, već čeka da završi ono što govori.
* Na kartici "Opće" u dijalogu postavki tasterom `Tab` sada se kroz opcije prolazi redoslijedom kojim su prikazane na zaslonu, a kanal ažuriranja nalazi se odmah iza opcije za provjeru ažuriranja.
* Windows sada u izborniku "Otvori pomoću" uvijek prikazuje "Paperback", a ne puni opis programa.
* "Broj riječi" i "Informacije o dokumentu" sada prikazuju koliko zvučna knjiga sadrži datoteka i koliko ukupno traje.

## Verzija 0.9.1
* Zvučni signali oznaka i bilješki sada se reprodukuju na macOS-u.
* DAISY knjige sada reprodukuju zvuk na macOS-u, umjesto da se otvore i nijemo prate svoju vremensku liniju.
* Ispravljena je greška zbog koje su zaobljeni navodnici, duge crtice i slični znakovi nestajali iz RTF dokumenata, a okolne riječi se spajale.
* Ispravljena je greška zbog koje su sirovi podaci slika iz RTF dokumenata ulazili u dokument kao izobličen tekst.
* Ispravljena je greška zbog koje je podizbornik "Nedavni dokumenti" zadržavao zastarjele stavke sve dok ga nešto drugo ne bi ponovo izgradilo.
* Tasteri za brzi pristup izbornicima vraćeni su u sve prijevode, pa se ruskim izbornicima ponovo može pristupiti s tastature.
* Veliki CHM dokumenti sada se otvaraju i do sedam puta brže.
* Otvoreni dokumenti sada se registruju u Windowsu, pa se pojavljuju na popisu za brzi pristup na traci zadataka i na popisu nedavnih stavki u izborniku Start.
* "Opcije" su preimenovane u "Postavke", u skladu s mobilnim aplikacijama i, na macOS-u, s konvencijom te platforme.
* Paperback sada između pokretanja pamti položaj i veličinu prozora te da li je prozor bio maksimizovan.
* Oblici množine sada se prevode, pa se poruke koje nešto broje ispravno prikazuju u jezicima kojima je potrebno više od jednog oblika.
* Odabir datoteke ncc.html DAISY knjige sada otvara cijelu zvučnu knjigu, a ne samo njen tekst.
* Nazivi radnji u dijalogu "Prilagođavanje prečica na tastaturi" sada se mogu prevesti.
* Naslov dokumenta sada se nalazi na početku naslovne trake, pa se otvorene knjige mogu razlikovati na traci zadataka i u `Alt+Tab` popisu.
* Dijalog za ažuriranje sada je preveden.

## Verzija 0.9.0

### Dodano

#### Općenito
* CLI alat pod nazivom pb, čiji je cilj jednostavno pretvaranje svih formata datoteka koje Paperback podržava u HTML, Markdown ili običan tekst.
* Opcija za ponovno učitavanje dokumenata koje su na disku izmijenili drugi programi.
* Opcija "Prikaži izvor" za otvaranje izvornog sadržaja dokumenta u novoj kartici, što je korisno, na primjer, prilikom uređivanja Markdown dokumenata.
* Tekst dokumenta sada se učitava po stranicama, što znači da knjige s desetinama miliona riječi sada možete učitati za svega nekoliko sekundi. Molimo prijavite svako neobično ponašanje koje primijetite.

#### Podrška za platforme
* Podrška za Windows na ARM64 procesorima!
* Izvorna podrška za macOS!
* Uključivanje i isključivanje prikaza preko cijelog zaslona.

#### Dijalog "Svi dokumenti"
* Dugme "Pronađi", koje omogućava pronalaženje knjiga koje nedostaju zbog promjene njihove putanje.
* Filter statusa i statusna traka, pomoću kojih možete filtrirati dokumente po statusu i vidjeti koliko je dokumenata prikazano i odabrano.
* Prečica `Ctrl+Shift+A` za poništavanje odabira svih dokumenata.

#### Postavke i čitljivost
* Kartica "Čitljivost", koja sadrži sljedeće opcije:
    * "Prelamanje riječi" (premješteno iz opće kartice);
    * "Prikazuj tabele unutar teksta" (novo u ovom izdanju, pogledajte ispod);
    * "Font";
    * "Boja pozadine";
    * "Prored";
    * "Razmak između odlomaka";
    * "Razmak između slova";
    * "Poravnanje teksta".
* Stavka izbornika "Prelamanje riječi" i odgovarajuća prečica.
* Opcija za odabir načina prikaza tabela, a njihov prikaz je sada ujednačen u svim vrstama dokumenata.

#### Kretanje
* Podrška za kretanje po bloku sadržaja (popisu ili tabeli).
* Opcija za automatsko pomjeranje kursora na početak reda prilikom kretanja između redova, slično načinu pretraživanja u čitačima zaslona.
* Prečica `=` za izgovaranje trenutnog postotka pročitanog dokumenta.

#### Oznake
* Privremene oznake: možete imati po jednu u svakom dokumentu i one ostaju sačuvane. Pritisnite kosu crtu (`/`) da biste je postavili, a obrnutu kosu crtu (`\`) da biste prešli na nju.

#### Broj riječi
* U dijalog za broj riječi dodana je procjena vremena čitanja, kao i mogućnost podešavanja vlastite brzine čitanja kako bi ovaj podatak bio što korisniji.
* Ako je prilikom otvaranja dijaloga za brojanje riječi aktivan odabir teksta, sada će biti prikazan i broj riječi u odabranom tekstu.

#### Prečice na tastaturi
* Mogućnost prilagođavanja svake prečice u aplikaciji putem jednostavnog dijaloga.
* Promjenjiva prečica za vraćanje Paperbacka iz sistemske trake.

#### Jezici
* Finski, nizozemski i poljski.

#### Izvoz
* Opcija za izvoz je proširena i sada, pored običnog teksta, omogućava izvoz u HTML i Markdown format.

#### Program za ažuriranje
* Dugme za otkazivanje preuzimanja ažuriranja.
* Program za ažuriranje sada provjerava da preuzeta datoteka nije mijenjana.

#### Web prikaz
* Web prikaz se sada otvara na položaju čitanja.

#### DAISY knjige
* Podrška za DAISY 2.0 knjige.
* Podrška za reprodukciju zvuka u DAISY 2.02 knjigama.

#### Zvučne knjige
* Mogućnost reprodukcije zvučnih knjiga, trenutno uz podršku za DAISY knjige sa zvukom (uključujući DAISY knjige sa zvukom i tekstom) i ZIP arhive sa zvučnim datotekama.
* Prečice na tastaturi i stavke izbornika za pokretanje i pauziranje zvučne naracije, premotavanje unaprijed i unatrag te podešavanje koraka premotavanja.
* Opcije za usklađivanje kursora s reprodukcijom zvuka, postavljanje koraka premotavanja i odabir da li se premotavanje preko kraja poglavlja nastavlja u sljedeće poglavlje.

#### CHM dokumenti
* Podrška za popise, stavke popisa, figure i slike.

#### PowerPoint
* PowerPoint dokumenti sada podržavaju tabele.

### Ispravljeno

#### Općenito
* Dokumenti kodirani u starijim CJK kodiranjima, poput GBK, Big5 i Shift_JIS, sada se ispravno prikazuju, umjesto kao niz nečitljivih znakova.
* Ispravljena je greška zbog koje je stavka "Ponovo otvori posljednji zatvoreni" pokušavala ponovo otvoriti priloženu datoteku s uputama.
* Ispravljena je greška zbog koje nakon ponovnog pokretanja Paperbacka fokus nije bio ispravno postavljen na odabranu karticu.
* Poboljšano je rukovanje datotekama na mrežnim diskovima u Windowsu: opcija za prikaz datoteke u mapi sada ispravno fokusira datoteku na mrežnoj pohrani, a putanje više ne sadrže čudne znakove.
* Datoteke `.paperback` više se neće automatski učitavati prilikom vraćanja prethodne sesije. Umjesto toga, ako se takva datoteka pronađe, od vas će biti zatražena potvrda.
* Opcija "Prikaži datoteku u mapi" sada će u Windows Exploreru označiti odabranu datoteku.
* Otvaranje dokumentacije će sada poštovati vaš odabrani jezik.
* Korisničko sučelje Paperbacka sada se ispravno prilagođava zaslonima visoke rezolucije (high-DPI).
* Prilikom otvaranja dokumentacije iz Paperbacka, izbornik će se ispravno ažurirati, a fokus će biti postavljen na tekstualno polje.
* Na Windowsu je uveden znatno sigurniji način međuprocesne komunikacije (IPC).
* Naslov aktivnog dokumenta sada se izgovara prilikom prebacivanja između kartica.
* Smanjena je potrošnja memorije kod velikih dokumenata, jer su interne tabele indeksa po znakovima prepolovljene.

#### Dijalog "Svi dokumenti"
* Ispravljena je greška da taster `Escape` nije zatvarao dijaloge "Informacije o dokumentu" i "Svi dokumenti".
* Ispravljena je greška zbog koje se naslovna traka nije ažurirala nakon zatvaranja dokumenta iz dijaloga "Svi dokumenti".
* Datoteka `readme.html` se više neće dodavati na popis nedavnih dokumenata kad se ista otvara prečicom `Shift+F1`.
* Uklanjanje dokumenata iz nedavnih će sada također zatvoriti njihovu karticu.
* Filter pretrage u dijalogu "Svi dokumenti" sada će ostati spremljen nakon uklanjanja dokumenta.

#### Kretanje
* Ispravljena je greška zbog koje je kretanje po stranicama u nekim situacijama izgovaralo pogrešan tekst reda.
* Ispravljena je greška zbog koje su "Idi na red", "Idi na stranicu" i "Idi na postotak" u velikim dokumentima postavljali kursor na pogrešan položaj.
* Ispravljena je greška zbog koje "Traži" i "Traži sljedeće" u velikim dokumentima nisu uzimali u obzir trenutno učitani dio dokumenta.

#### Oznake
* Zvučni signali oznaka i bilješki sada bi se trebali reprodukovati isključivo kada pređete preko riječi koja sadrži oznaku ili bilješku.

#### Čitljivost
* Ispravljena je greška zbog koje vas je uključivanje prelamanja riječi vraćalo na početak dokumenta.

#### Web prikaz
* Omogućena je promjena veličine dijaloga web prikaza, koji se sada otvara u znatno preglednijoj veličini.
* Slike bi se sada trebale ispravno prikazivati u ugrađenom web prikazu.

#### Program za ažuriranje
* Program za ažuriranje sada ispravno prikazuje sadržaj Markdown oznaka za kod u odjeljku dnevnika promjena.

#### DAISY knjige
* Ispravljene su netačne informacije u statusnoj traci DAISY knjiga.
* Ispravljeno je učitavanje DAISY knjiga s neispravnim deklaracijama kodiranja.

#### RTF dokumenti
* Ispravljeno je obrađivanje RTF dokumenata koji sadrže znakove koji nisu latinični.
* RTF grupe `\pict` više ne propuštaju podatke ugrađenih slika u tekst dokumenta.

#### MOBI/AZW3 knjige
* Ispravljena je greška zbog koje su `filepos` sidra u MOBI knjigama razdvajala HTML oznake i ubacivala neispravan sadržaj u tekst knjige.
* Ispravljene su poveznice u starijim MOBI knjigama.
* Znatno je poboljšano obrađivanje AZW3 knjiga.

#### Word dokumenti
* Ispravljeno je prikazivanje naslova u Word dokumentima koji koriste nazive stilova specifične za određeni jezik.

#### HTML/XHTML dokumenti
* Ispravljena je greška zbog koje elementi `dl`, `dt` i `dd` nisu stvarali prijelome redova u XHTML dokumentima.

#### PDF dokumenti
* Paperback će sada za PDF dokumente koji su pogrešno označeni kao strukturisani koristiti izdvajanje običnog teksta.
* PDF dokumenti koji u naslovu i/ili oznakama sadrže kontrolne znakove više neće rušiti Paperback prilikom otvaranja.

## Verzija 0.8.5

* Dodana je podrška za stranice u EPUB knjigama.
* Dodana je podrška za šifrovane Microsoft Office dokumente. Trenutno su podržani stariji Word dokumenti, moderni Word dokumenti i moderne PowerPoint prezentacije, dok je podrška za starije PowerPoint prezentacije planirana u budućnosti.
* Dodana je podrška za starije Microsoft Word dokumente.
* Dodana je podrška za starije Microsoft PowerPoint prezentacije.
* Dodana je podrška za MOBI i AZW3 knjige.
* Dodana je podrška za označene PDF dokumente.
* Dodana je prečica `Ctrl+Q` za izlaženje iz programa.
* Dodana je podrška za ZIP arhive knjiga preuzete sa servisa Bookshare (i u DAISY i u Word formatu).
* Alternativni tekst za ugrađene slike bi se sada trebao prikazivati.
* CHM dokumenti sada ispravno podržavaju kretanje po internim poveznicama.
* Ispravljena je greška zbog koje je funkcija "Idi na stranicu" bila pomjerena za jednu stranicu.
* Ispravljena je greška zbog koje taster `Escape` nije zatvarao dijalog za odabir načina otvaranja dokumenta.
* Ispravljena je greška zbog koje se kontekstni izbornik čitača nije prikazivao desnim klikom ili pritiskom na taster `Aplikacije`.
* Ispravljena je greška zbog koje je prilikom otvaranja dokumenata putem komandne linije ponekad bio fokusiran pogrešan dokument.
* PDF dokumenti koji sadrže samo slike ponovo se ispravno prepoznaju i upozorit će vas na to prilikom otvaranja.
* Sada je moguće kretati se između slika pomoću `G` i `Shift+G`, odnosno između figura pomoću `F` i `Shift+F`.
* Paperback će sada poštovati tamnu temu vašeg sistema.
* Uklonjena je podrška za DAISY XML datoteke, budući da više nije potrebna.
* Vraćeno je izvorno `Win32` kretanje prvim slovom u stablu sadržaja.
* Dijalog za greške pri učitavanju sada prikazuje detaljnije poruke o greškama.
* Web prikaz će se sada otvarati mnogo brže i glađe.

## Verzija 0.8.2

* Dodana je podrška za stranice u RTF dokumentima.
* Ispravljena je greška zbog koje su se vanjske poveznice u EPUB dokumentima automatski otvarale prilikom otvaranja web prikaza.
* Ispravljena je greška zbog koje obrađivač RTF dokumenata u rijetkim slučajevima nije umetao razmak između riječi.
* Ispravljena je greška zbog koje su u pojedinim PDF dokumentima odlomci bili podijeljeni na više kratkih redova.
* PDF dokumenti sada podržavaju osnovno kretanje po poveznicama i naslovima.
* RTF tabulatori i prijelomi redova sada se prikazuju tačno onako kako se nalaze u dokumentu.
* Vraćena je provjerena biblioteka `PDFium` za obrađivanje PDF dokumenata, čime je prikaz PDF dokumenata ponovo postao mnogo pouzdaniji.

## Verzija 0.8.1

* Dodana je prečica `Ctrl+Shift+T` za ponovno otvaranje posljednjeg zatvorenog dokumenta.
* Dijalog "Svi dokumenti" sada podržava višestruki odabir.
* Ispravljeno je nekoliko grešaka u obrađivaču RTF dokumenata.
* Ispravljena je greška zbog koje su putanje datoteka koje sadrže znakove izvan ASCII skupa (poput bosanskih slova č, ć, š, đ i ž) postajale oštećene prilikom otvaranja datoteke putem druge instance Paperbacka.
* Ispravljeno je čitanje teksta u PDF dokumentima pogrešnim redoslijedom, kao i nepravilni razmaci oko riječi napisanih velikim slovima.
* Ispravljeno je sporo učitavanje velikih dokumenata.
* Ispravljeno je prevođenje dugmadi "Da" i "Ne" u dijalozima za potvrdu.

## Verzija 0.8.0

* Dodani su prijevodi na japanski, kineski (pojednostavljeni) i vijetnamski jezik.
* Dodan je automatski sistem ažuriranja koji će sada automatski zamijeniti trenutno instaliranu verziju Paperbacka, umjesto da samo preuzme novu verziju.
* Dodan je izborni zvučni signal pri dolasku do oznake ili bilješke. Zahvaljujemo Andreu Louisu na ustupljenim zvukovima!
* Dodana je podrška za RTF dokumente.
* Dodana je podrška za DAISY XML dokumente.
* Dodana je podrška za Flat Open Document tekstualne datoteke.
* Dodana je podrška za Flat Open Document prezentacije.
* Dodana je podrška za rastavljače (`S` i `Shift+S`).
* Svako kretanje veće od 300 znakova bit će automatski dodano u vašu historiju kretanja.
* Ispravljena je greška s vraćanjem Paperbacka iz sistemske trake.
* Ispravljeno je prikazivanje Markdown dokumenata koji su u web prikazu prikazivali izvorni tekst umjesto HTML sadržaja.
* Tabele se sada ispravno prikazuju u Markdown dokumentima.
* Prilikom otvaranja PDF dokumenata koji sadrže isključivo slike, sada ćete biti upozoreni na to.
* Podaci o verziji sada su ispravno ugrađeni u izvršnu datoteku Paperbacka.
* Dijalog postavki podijeljen je na kartice radi lakšeg korištenja.
* Za obrađivanje PDF dokumenata uvedena je biblioteka `Hayro`, što donosi veću pouzdanost, bolje performanse i manji broj potrebnih DLL datoteka.
* Cijeli program je ponovo napisan u programskom jeziku `Rust`. Novi kod je sigurniji, brže učitava dokumente te ga je lakše održavati i proširivati.
* Kontekstni izbornik tekstualnog polja sada sadrži radnje namijenjene čitaču, umjesto generičnih opcija kao što su izrezivanje i lijepljenje.

## Verzija 0.7.0

* Dodana je podrška za tabele u dokumentima zasnovanim na HTML-u i XHTML-u! Između tabela se krećete pomoću `T` i `Shift+T`, a pritiskom na `Enter` tabelu otvarate u web prikazu.
* Dodana je osnovna funkcija web prikaza! Pritisnite `Ctrl+Shift+V` da biste trenutni odjeljak dokumenta otvorili u web prikazu, što je korisno za sadržaj poput složenog oblikovanja ili primjera koda.
* Dodan je prijevod na ruski jezik. Zahvaljujemo Ruslanu Gulmagomedovu!
* Dodano je dugme "Očisti sve" u dijalog "Svi dokumenti".
* Provjera ažuriranja sada prikazuje bilješke o izdanju kada je dostupna nova verzija.
* Ispravljeno je vraćanje prozora iz sistemske trake.
* Ispravljeno je prevođenje dugmadi "Da" i "Ne" u dijalozima za potvrdu.
* Ispravljeno je učitavanje konfiguracije kada se program pokreće kao administrator.
* Ispravljeno je rukovanje komentarima u XML i HTML dokumentima.
* Ispravljeno je obrađivanje sadržaja u EPUB 2 knjigama.
* Ispravljeno je prelaženje na sljedeću stavku koja počinje istim slovom u sadržaju.
* Ispravljena je greška zbog koje se dijalog za traženje nije ispravno skrivao prilikom korištenja dugmadi za sljedeće i prethodno.
* Ispravljena je greška zbog koje vas je sadržaj EPUB knjiga povremeno vodio na pogrešnu stavku.
* Ispravljeni su različiti problemi s rukovanjem razmacima u XML i HTML dokumentima te u oznakama `pre`.
* Ispravljena je greška pomaka za jedno mjesto pri kretanju po poveznicama.
* Ispravljena je greška zbog koje su redovi u nekim knjigama imali suvišne razmake na kraju.
* Ispravljeni su različiti problemi u obrađivačima.
* Stavke izbornika povezane s oznakama, kao i popis elemenata, sada su ispravno onemogućene kada nijedan dokument nije otvoren.
* Poboljšano je rukovanje popisima u raznim formatima dokumenata.
* Poboljšan je postupak prevođenja za saradnike.
* Brojne interne izmjene premjestile su većinu poslovne logike aplikacije iz C++-a u Rust radi boljih performansi i lakšeg održavanja.

## Verzija 0.6.1

* Dodana je podrška za PDF dokumente zaštićene lozinkom.
* Dodana je osnovna funkcija za prelaženje na prethodni ili sljedeći položaj. Ako pritisnete `Enter` na internoj poveznici i ona pomjeri kursor, taj položaj će biti zapamćen, a na njega se možete vratiti pomoću `Alt+Strelica lijevo` i `Alt+Strelica desno`.
* Dodan je popis elemenata! Trenutno prikazuje samo stablo svih naslova u dokumentu ili popis poveznica, ali se u budućnosti planira njegovo proširenje.
* Dodana je opcija za pokretanje Paperbacka u maksimizovanom prozoru.
* Ispravljena je greška s poveznicama koje u pojedinim EPUB dokumentima nisu ispravno radile.
* Ispravljeno je obrađivanje sadržaja u EPUB dokumentima koji sadrže relativne putanje.
* Ispravljena je greška kad se naslov ili autor u pojedinim EPUB dokumentima nije prikazivao.
* Ispravljeno je nepravilno prikazivanje naslova pojedinih poglavlja EPUB knjiga u dijalogu sadržaja.
* Ispravljena je greška zbog koje nije bilo moguće koristiti taster `Razmak` za aktiviranje dugmadi "U redu" i "Otkaži" u dijalogu sadržaja.
* Unaprijeđeno je rukovanje naslovima u Word dokumentima.
* Ako je popis nedavno otvorenih dokumenata prazan kada pokušate otvoriti odgovarajući dijalog, sada će se to izgovoriti.

## Verzija 0.6.0

* Dodana je nova opcija u postavke koja omogućava prikaz izbornika "Idi" u znatno sažetijem obliku. Ova opcija je podrazumijevano uključena.
* Dodana je opcija koja omogućava kružno kretanje prilikom navigacije po strukturnim elementima.
* U izbornik "Alati" dodana je opcija za otvaranje mape u kojoj se nalazi trenutno aktivni dokument.
* Dodan je jednostavan, ali vrlo efikasan sistem za ažuriranje.
* Dodana je osnovna funkcija odbrojavanja za spavanje, kojoj možete pristupiti pomoću `Ctrl+Shift+S`.
* Dodana je podrška za FB2 elektronske knjige.
* Dodana je podrška za OpenDocument prezentacije.
* Dodana je podrška za OpenDocument tekstualne dokumente.
* Oznake sada mogu obuhvatati cijeli red ili samo odabrani tekst. Ako prilikom postavljanja oznake nemate aktivan odabir, ponašanje je isto kao prije verzije `0.6.0` i označit će se cijeli red. Ako je dio teksta označen, oznaka će obuhvatiti samo taj tekst.
* Oznakama se sada mogu dodati i bilješke. Između oznaka koje sadrže bilješke možete se kretati pomoću `N` i `Shift+N`, a dijalog s oznakama možete otvoriti tako da prikazuje sve oznake, samo one s bilješkama ili samo one bez bilješki, koristeći odgovarajuće prečice.
* Oznake u dijalogu s oznakama više neće imati dosadni prefiks "Oznaka x".
* EPUB knjige koje sadrže HTML sadržaj predstavljen kao XML sada će se ispravno obrađivati.
* Ispravljeno je učitavanje velikih Markdown dokumenata.
* Ispravljeno je pritiskanje tastera `Razmak` u prikazu stabla sadržaja koje je aktiviralo dugme "U redu".
* Ispravljeno je rukovanje razmacima na početku oznaka `pre` u HTML i XHTML dokumentima.
* Ispravljena je greška zbog koje tekstualno polje ponekad nije ponovo dobijalo fokus nakon povratka u prozor Paperbacka.
* Ispravljena je greška zbog koje tekstualno polje u dijalogu "Idi na postotak" nije ažuriralo vrijednost klizača.
* Ispravljeno je prikazivanje prilagođenih HTML identifikatora u Markdown dokumentima.
* HTML unutar Markdown blokova koda sada će se ispravno prikazivati.
* Ako otvorite knjigu pomoću parametra komandne linije dok je druga instanca Paperbacka već pokrenuta, više nećete dobiti grešku ako učitavanje dokumenta traje duže od pet sekundi.
* Ako Paperback pokrenete kao administrator, konfiguracija će se sada ispravno učitavati i spremati.
* Sada je moguće izbrisati oznaku direktno iz dijaloga s oznakama.
* Sada je moguće uvesti i izvesti oznake i položaj čitanja za određeni dokument. Stvorena datoteka nosi isti naziv kao dokument, ali s ekstenzijom `.paperback`. Ako se takva datoteka nalazi u istoj mapi kao dokument prilikom njegovog otvaranja, automatski će biti učitana. U suprotnom, možete je ručno uvesti putem opcije u izborniku "Alati".
* Poveznice unutar dokumenata sada su u potpunosti podržane. Koristite `K` i `Shift+K` za kretanje između njih, a `Enter` za otvaranje ili aktiviranje poveznice.
* Brojne interne izmjene učinile su program bržim, a izvršnu datoteku manjom.
* Markdown sadržaj sada se prije prikazivanja obrađuje kako bi bio usklađen sa CommonMark standardom.
* Kretanje po popisima i njihovim stavkama sada je u potpunosti podržano. Koristite `L` i `Shift+L` za kretanje po popisima, a `I` i `Shift+I` za kretanje po stavkama popisa.
* Taster `Delete` na numeričkoj tastaturi sada također uklanja dokumente s trake kartica, kao i standardni taster `Delete`.
* Paperback se sada po želji može minimizovati u sistemsku traku. Ova opcija je podrazumijevano isključena, ali kada je uključite, Paperback će se smjestiti u sistemsku traku, odakle ga možete vratiti klikom na njegovu ikonu.
* Paperback je sada u potpunosti prevodiv! Broj podržanih jezika trenutno nije velik, ali se stalno povećava.
* Paperback sada ima i svoju službenu web stranicu na [paperback.dev](https://paperback.dev).
* PPTX dokumenti sada prikazuju osnovni sadržaj koji sadrži sve slajdove.
* Puna putanja otvorenog dokumenta sada će biti prikazana u dijalogu s informacijama o dokumentu.
* Instalacijski program sada uključuje opciju za otvaranje dokumentacije u pretraživaču nakon završetka instaliranja.
* Popis nedavno otvorenih dokumenata značajno je proširen. Umjesto samo posljednjih deset otvorenih dokumenata, sada možete odrediti koliko će ih biti prikazano, dok su svi ostali dokumenti koje ste ikada otvorili dostupni putem posebnog dijaloga.
* Unesena su brojna manja poboljšanja u obrađivačima, uključujući dodavanje praznog reda između slajdova u PPTX prezentacijama, rukovanje novim redovima unutar odlomaka u Word dokumentima te dodavanje grafičkih oznaka stavkama popisa.

## Verzija 0.5.0

* Dodana je podrška za Word dokumente.
* Dodana je podrška za PowerPoint prezentacije.
* Ispravljeni su pojedini izbornici koji nisu bili onemogućeni kada nijedan dokument nije bio otvoren.
* Ispravljena je orijentacija klizača u dijalogu "Idi na postotak".
* Ispravljen je sadržaj u EPUB knjigama s URL kodiranim putanjama datoteka i/ili identifikatorima fragmenata.
* Ispravljeno je nepravilno uklanjanje razmaka iz XHTML naslova u određenim slučajevima.
* Ispravljeno je rukovanje razmacima unutar ugniježđenih oznaka `pre` u HTML dokumentima.
* HTML i Markdown dokumenti sada podržavaju funkciju sadržaja! Prilikom otvaranja HTML ili Markdown dokumenta, Paperback će na osnovu strukture naslova u dokumentu automatski napraviti sadržaj i prikazati ga u dijalogu `Ctrl+T`.
* HTML dokumenti sada će koristiti naslov definisan u oznaci `title`, ako postoji. U suprotnom će, kao i do sada, koristiti naziv datoteke bez ekstenzije.
* UniversalSpeech je zamijenjen live regionom za prijavljivanje govora. Zbog toga se DLL datoteke čitača zaslona više ne isporučuju uz program, a podržan je i veći broj čitača zaslona, uključujući Microsoft Narrator.
* Biblioteka za rad sa ZIP datotekama je zamijenjena kako bi bilo moguće otvoriti veći broj EPUB knjiga.
* Dijalog koji vas pita želite li otvoriti dokument kao običan tekst potpuno je redizajnovan i sada omogućava otvaranje dokumenta kao običnog teksta, HTML ili Markdown dokumenta.
* Dijalog "Idi na postotak" sada sadrži i tekstualno polje koje omogućava ručni unos postotka na koji želite otići.
* HTML obrađivač sada prepoznaje oznake `dd`, `dt` i `dl` kao elemente popisa.
* Sadržaj u EPUB knjigama ponovo će biti sačuvan tačno onako kako je definisan.
* Unicode znak za nerazdvojivi razmak sada se uzima u obzir prilikom uklanjanja praznih redova.
* Prilikom otvaranja nepoznate datoteke više nećete svaki put biti pitani kako je želite otvoriti, već samo prvi put.

## Verzija 0.4.1

* Instalacijski program sada nudi mogućnost dodavanja prečice u Start izbornik.
* Sadržaj će sada u pojedinim slučajevima biti pregledniji. Na primjer, ako nadređena i podređena stavka imaju isti tekst na istom položaju, prikazat će se samo nadređena stavka.
* Ispravljen je sadržaj u određenim CHM dokumentima.
* Ispravljen je sadržaj u EPUB 3 knjigama koje sadrže apsolutne putanje.
* CHM dokumenti sada će prikazivati naslov definisan u datoteci s metapodacima.

## Verzija 0.4.0

* Dodana je podrška za CHM dokumente.
* Dodana je podrška za oznake! Možete imati neograničen broj oznaka u neograničenom broju dokumenata. Krećite se između njih naprijed i natrag pomoću `B` i `Shift+B`, postavite novu oznaku pomoću `Ctrl+Shift+B`, a dijalog za prelazak na određenu oznaku otvorite pomoću `Ctrl+B`.
* Dodan je instalacijski program uz prenosivu ZIP verziju! Instalacijski program će instalirati Paperback u mapu `Program Files` i automatski postaviti pridruživanje datoteka.
* Tekstualne datoteke s BOM oznakom sada će se ispravno dekodirati, a BOM više neće biti prikazan na početku teksta.
* U statusnu traku dodano je mnogo više informacija. Sada prikazuje trenutni red, znak i postotak pročitanog dokumenta.
* HTML komentari, kao ni sadržaj oznaka `script` i `style`, više se neće prikazivati u tekstualnom izlazu.
* Ako Paperbacku putem komandne linije proslijedite relativnu putanju, sada će je ispravno razriješiti.
* Kretanje po postotku sada koristi zaseban dijalog sa klizačem, kojem možete pristupiti pomoću `Ctrl+Shift+G`.
* Dokumenti bez poznatog naslova ili autora sada će uvijek imati podrazumijevane vrijednosti.
* Logika za spremanje položaja sada je mnogo pametnija i zapisivat će podatke na disk samo kada je to zaista potrebno.
* Dokument koji je bio u fokusu prilikom zatvaranja Paperbacka sada će biti zapamćen i ponovo otvoren nakon ponovnog pokretanja programa.
* Unos u dijalozima "Idi na red" i "Idi na stranicu" sada se strožije provjerava.
* Ispravljeno je kretanje kroz sadržaj u EPUB 3 knjigama koje u svojim manifestima koriste relativne putanje.

## Verzija 0.3.0

* Ispravljen je sadržaj u EPUB knjigama s URL kodiranim manifestima.
* Ispravljeno je kretanje po naslovima u HTML dokumentima koji sadrže višebajtne Unicode znakove.
* Ispravljena je povećana upotreba procesora u dokumentima s dugim naslovima uzrokovana regresijom u `wxWidgets` biblioteci.
* Ispravljeno je učitavanje `UTF-8` tekstualnih datoteka.
* Ispravljene su ugniježđene stavke sadržaja u EPUB knjigama koje su ponekad postavljale kursor na pogrešno mjesto.
* Ispravljeno je rušenje programa pri izlasku u određenim slučajevima.
* Dodan je potvrdni okvir u postavke za uključivanje ili isključivanje prelamanja riječi.
* Sada je moguće podržati razvoj Paperbacka donacijom, bilo putem nove stavke "Doniraj" u izborniku "Pomoć" ili putem poveznice "Sponsor this project" na dnu glavne stranice GitHub repozitorija.
* Markdown dokumenti sada će uvijek imati naslov, a Paperback bi sada trebao moći učitati gotovo svaku Markdown datoteku.
* PDF dokumenti sada će uvijek imati naslov, čak i ako nedostaju metapodaci.
* Biblioteka za rad s PDF dokumentima zamijenjena je onom koju koristi Chromium, što omogućava znatno pouzdaniju obradu PDF dokumenata.
* Sada je moguće pokrenuti samo jednu instancu Paperbacka istovremeno. Ako pokrenete `paperback.exe` s nazivom datoteke dok je program već pokrenut, taj dokument će biti otvoren u već pokrenutoj instanci.
* Sada možete pritisnuti taster `Delete` na kontroli kartica za zatvaranje otvorenog dokumenta.

## Verzija 0.2.1

* Dodan je ukupni broj stranica u dijalog za kretanje po stranicama.
* Omogućeno je kretanje između sadržaja dokumenta i popisa otvorenih dokumenata.
* Ispravljena je greška zbog koje su prečice za naslove ponekad otvarale nedavno otvorene dokumente ako ih je bilo dovoljno na popisu.
* Paperback sada automatski uklanja nepotrebne meke crtice iz tekstualnog izlaza.
* Ispravljena je greška zbog koje vas je kretanje po naslovima ponekad postavljalo na pogrešan znak.

## Verzija 0.2.0

* Dodana je podrška za Markdown dokumente.
* Dodana je podrška za PDF dokumente, uključujući mogućnost kretanja po stranicama.
* Dodane su prečice za kretanje po naslovima u HTML sadržaju, uključujući EPUB knjige i Markdown dokumente. Ove prečice osmišljene su tako da rade slično kao u čitačima zaslona.
* Ispravljeno je učitavanje EPUB datoteka čiji manifesti sadrže URL kodirana imena datoteka.
* Ispravljeno je učitavanje EPUB 3 knjiga koje sadrže ugrađene XHTML datoteke.
* Ako dokument ne podržava sadržaj ili odjeljke, sada se izgovara poruka o tome, umjesto da stavke izbornika budu onemogućene.
* Dodan je izbornik "Nedavni dokumenti". On trenutno sprema deset posljednjih otvorenih dokumenata.
* Dijalog za traženje je potpuno prerađen kako bi bio mnogo jednostavniji za korištenje, a uz to su dodani historija pretraživanja (uključuje 25 posljednjih pretraga) i podrška za regularne izraze.
* Prethodno otvoreni dokumenti sada ostaju zapamćeni i nakon ponovnog pokretanja programa. To se može podesiti putem nove opcije u izborniku "Alati".
* Dodana je prečica `Shift+F1` za otvaranje dokumentacije direktno u Paperbacku.

## Verzija 0.1.0

* Prvo izdanje.
