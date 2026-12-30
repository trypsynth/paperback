# Dnevnik promena

## Verzija 1.3

### Dodato

#### iOS
* Prekidač „Slušaj“ / „Čitaj“ ispod kartica zamenjuje stavke za promenu režima u meniju. „Slušaj“ prikazuje poglavlje i veći odlomak teksta, uz klizač za kretanje kroz knjigu, a kontrole trake čitanja izgledaju kao dugmad.
* „Čitaj“ prikazuje slike iz knjige, sa njihovim opisima kao potpisima.
* Paperbackove sopstvene boje, topla „Papirna stranica“ i izbor serif fonta za tekst knjige. Na iPadu redovi zadržavaju udobnu širinu.
* Kada nijedna knjiga nije otvorena, Paperback objašnjava šta radi i nudi „Otvori knjigu“ i „Isprobaj primer knjige“, koje otvara ilustrovanu knjigu Alice's Adventures in Wonderland (na engleskom).

#### Skeniranje
* „Sačuvaj sken kao...“ sada čuva sken i kao JPEG slike ili PDF. Ti formati sadrže samo slike, bez prepoznatog teksta.
* Na Windowsu, „Skeniraj dokument“ takođe radi sa kamerama za dokumente, poput kamere PEARL kompanije Freedom Scientific. Svaki pritisak na „Skeniraj narednu stranicu“ snima jednu sliku, koja se posvetljuje radi optičkog prepoznavanja znakova.

#### Novi formati
* Japanske Brajeve datoteke programa BES i uređivača koji pišu taj format (`.bes`, `.bet`), obrnuto prevedene u kana pismo, sa naslovima koje je prepisivač označio.

#### Opšte
* Na Windowsu i macOS-u, slike se prikazuju u tekstu, ispod pasusa kojem pripadaju.
* Na macOS-u, VoiceOver izgovara „link“ na linkovima u dokumentu i navodi ih u svom rotoru za linkove, a klik na link ga otvara, kao i taster `Enter`.
* Za Kindle knjige kupljene na Amazonu i EPUB knjige zaključane Adobeovom, Appleovom ili Readium LCP zaštitom, Paperback sada kaže da su zaštićene DRM-om, umesto da ih prijavi kao neispravne.

### Promenjeno
* Prikaz čitanja ima novi podrazumevani izgled: prelamanje reči, veći font, podebljani naslovi, margine i razmak između pasusa.
* Nakon što odbijete ažuriranje, Paperback čeka 12 sati pre nego što vas ponovo pita, umesto da vas pita nakon svakog pokretanja. Izaberite 1 sat, 1 dan ili naredno pokretanje na kartici „Opšta“ u podešavanjima. „Proveri da li postoje ažuriranja“ i dalje uvek proverava.
* iOS: meni „Još opcija“ je podeljen u grupe, „Nedavni dokumenti“ su na dugmetu „Otvori knjigu“, „Zatvori sve“ je na karticama, a „Broj reči“ više nije u meniju. „Informacije o dokumentu“ i dalje prikazuju broj reči.
* iOS: brzina i visina govora u podešavanjima, kao i brzina na traci čitanja, za VoiceOver su sada svaka po jedna podesiva kontrola, a klizač napretka izgovara samo procenat.
* Linux: podešavanje postavlja ista pitanja kao Windows instalacija, Paperback se prikazuje u meniju „Otvori pomoću“ za svaki format koji čita, a upravljači datoteka sada prepoznaju Brajeve, Info, OS/2 i Kindle datoteke.

### Popravljeno
* U kineskim i japanskim knjigama svaki znak i svaka kana računaju se kao reč, pa broj reči i vreme čitanja više nisu daleko manji od stvarnih.
* Zip arhiva sa delovima zvučne knjige napravljena na Macu više ne prikazuje skrivene datoteke Maca kao numere i otvara se mnogo brže.
* iOS: dugi pasusi se čitaju do kraja na iOS-u 27.2, umesto da čitanje preskoči na naredni pasus.
* iOS: zaključani ekran prikazuje koliko ste odmakli kroz zvučnu knjigu i koliko ona traje.
* iOS: knjige ponovo otvorene pri pokretanju prikazuju se kao otvorene u „Nedavnim dokumentima“, svaka knjiga je navedena samo jednom, a knjiga u Paperbackovom sopstvenom folderu ponovo se pronalazi nakon ponovne instalacije.
* Linux: prored i razmak između pasusa sada rade.

## Verzija 1.2

### Dodato

#### Skeniranje
* „Datoteka > Skeniraj dokument...“ skenira papir sa skenera sa ravnom platformom ili ulagačem dokumenata, jednu stranu ili obe, kroz sistemsku podršku za skeniranje, uključujući mrežne skenere. Paperback naglas izgovara svaki korak, čita svaku stranicu uz optičko prepoznavanje znakova čim stigne, okreće stranice koje su ubačene naopako ili bočno i otvara sken kao dokument koji možete da čitate, pretražujete i izvozite.
* „Skeniraj ponovo“ zamenjuje stranicu koja je loše skenirana, prazne strane se mogu izostaviti iz dvostranih skenova, a „Sačuvaj sken kao...“ čuva sken, zajedno sa njegovim tekstom, gde god izaberete. Sken prekinut rušenjem programa oporavlja se do poslednje potpune stranice.

#### Čitanje naglas
* Čitanje bilo kog dokumenta naglas, uz OneCore ili SAPI 5 glasove na Windowsu i sistemske glasove na macOS-u. `Ctrl+razmak` pokreće i zaustavlja čitanje, tasteri za premotavanje preskaču pasuse, a tasteri za brzinu i jačinu rade kao i za zvučne knjige.
* Izbor glasa, brzine, visine i pauze između pasusa na kartici „Zvuk“ u podešavanjima, uz dugme za reprodukciju primera, kao i poseban glas za pojedinačnu knjigu.
* Čitanje počinje od kursora, ponovo počinje gde god ga premestite i pomera kursor na svaku reč dok se izgovara.
* Govorni rečnik, na kartici „Zvuk“ u podešavanjima, menja način na koji se reči čitaju naglas: svako pravilo zamenjuje reč ili šablon, može da se primenjuje samo na cele reči ili da bude regularni izraz, i može da se uključi i isključi.

#### Brajevo pismo
* Braille Ready Files (`.brf`) i PEF knjige se otvaraju obrnuto prevedene u običan tekst, Brajevim kodom koji izaberete u podešavanjima.
* eBraille knjige (`.ebrl`) se otvaraju u običnom tekstu kada ga sadrže, a u suprotnom se obrnuto prevode Brajevim kodom koji navode.
* NLS BARD Brajeve knjige, iz zip arhive ili njenog `.bopf`, otvaraju se kao jedna knjiga od svih svojih tomova, u Brajevom kodu koji navodi njihov paket.
* Za čitanje Brajevih knjiga na Brajevom redu, podešavanje na kartici „Dokumenti“ u podešavanjima ih zadržava na Brajevom pismu, kao unikodno Brajevo pismo, tako da čitač ekrana prikazuje Brajevo pismo koje je pripremio transkriptor, umesto da običan tekst ponovo prevodi na Brajevo pismo. `pb --keep-braille` radi isto.
* Prepoznaju se Brajeve datoteke napisane u Brajevom ASCII-ju neke druge zemlje, kao što su norveški, danski, francuski, španski, slovački, češki ili mađarski.

#### Scribe for Documents
* Pretvaranje dokumenata pomoću usluge Scribe for Documents kompanije Pneuma Solutions, na Windowsu i macOS-u, iz „Usluge > Scribe > Pretvori dokument...“, uz mogućnost da počnete da čitate dok stranice pristižu. Pretvaranje otvorenog dokumenta se pojavljuje u njegovoj kartici.
* Prijava u Scribe na Scribe kartici u podešavanjima, gde takođe možete da vidite koliko vam je stranica preostalo i da podesite podrazumevane vrednosti pretvaranja za svoj nalog.
* „Usluge > Scribe > Moji dokumenti...“ ponovo otvara vaša ranija pretvaranja ili ih premešta u smeće.

#### Novi formati
* XPS i OpenXPS dokumenti.
* RAR arhive i RAR stripovi (`.cbr`).
* GNU Info priručnici, gzipovani ili podeljeni, sa svojim menijima, unakrsnim referencama i indeksom.
* OS/2 datoteke pomoći i knjige (`.inf`, `.hlp`), sa svojim slikama i linkovima.
* PalmDOC knjige.
* `.shtml` stranice, kao i EPUB knjige koje nisu zipovane, otvorene preko svog `.opf`.
* Zip arhiva sa MP3 ili M4B delovima se otvara kao jedna zvučna knjiga.
* Qt datoteke pomoći (`.qch`), dokumentacija koju čitaju Qt Assistant i Qt Creator, kao što je dokumentacija samog Qt-a i CMake-a.
* QRead knjige (`.qrd`), kopije koje je QRead sačuvao za svaku knjigu koju je otvorio, a koje se pri prvom otvaranju otvaraju tamo gde je QRead stao.

#### Zvučne knjige
* „Pređi na vreme“ (`Ctrl+J`) skače na zadato vreme, kao što je `1:23:45` ili `+5:00`.
* `=` takođe izgovara koliko ste odmakli kroz knjigu i koliko ona traje, a `Shift+=` izgovara isto za poglavlje, što je dostupno i u meniju „Zvuk“ kao „Izgovori napredak poglavlja“.
* „Pređi na procenat“ reprodukuje od te tačke, a ne od početka poglavlja u kom se ona nalazi.
* Tasteri za reprodukciju, pauzu i preskakanje na slušalicama upravljaju knjigom, a reprodukcija prelazi na novi podrazumevani izlazni uređaj kada se on promeni.

#### Opšte
* „Prijavi problem...“, u meniju „Pomoć“, šalje prijavu o tome šta je pošlo naopako i nudi se pri sledećem pokretanju nakon što se Paperback neočekivano zatvori.
* `Shift+=` u tekstualnoj knjizi izgovara koliko ste odmakli kroz poglavlje i koliko je reči preostalo.
* Slike sa praznim opisom u EPUB i HTML knjigama se prikazuju kada su dovoljno velike da budu deo sadržaja, kao što su skenirana pisma i figure.
* Do formula unutar linkova i ćelija tabela se može doći navigacijom.
* HTML izvoz zadržava blokove citata, figure, liste definicija, sporedne sadržaje, prelome redova, eksponente i indekse.
* Na Windowsu, čitači ekrana izgovaraju „link“ na linkovima u dokumentu dok čitate, a klik na link ga prati, kao i `Enter`.
* Podešavanje izgleda stranice za PDF datoteke koje se čitaju pogrešnim redosledom, na kartici „Dokumenti“ u podešavanjima, a za pojedinačan dokument u „Prikaz > Izgled stranice“: „Po kolonama“ pronalazi kolone prema tome gde se tekst nalazi, umesto da prati dokument, i može da zadrži svaki red odvojen. Ono zamenjuje podešavanje koje je držalo redove odvojenim. `pb --layout` radi isto.

#### iOS i Android
* „Pređi na“ ima režim „Vreme“ za zvučne knjige, uz `Cmd+J` na iPad tastaturi, a ekran reprodukcije prikazuje koliko ste odmakli i koliko knjiga traje.
* Svaka knjiga pamti svoju jedinicu navigacije.
* „Zatvori sve“, u meniju „Još opcija“, zatvara sve otvorene dokumente.
* Knjižne oznake i napomene, sa dugmeta na gornjoj traci čitača: držite ga, ili koristite radnje čitača ekrana, da dodate napomenu ili otvorite listu knjižnih oznaka. To su iste knjižne oznake koje čuva desktop, tako da se prenose u `.paperback` datotekama, a desktop tasteri za knjižne oznake rade uz tastaturu.
* Dodir na napredak ispod trake za čitanje naglas prebacuje ga na napredak poglavlja: njegovo ime, procenat i preostale reči, odnosno vremena u zvučnoj knjizi.
* Podešavanje izgleda stranice za PDF datoteke koje se čitaju pogrešnim redosledom nalazi se u podešavanjima, a za pojedinačan PDF ili XPS dokument u meniju „Još opcija“.
* Android ima govorni rečnik, u podešavanjima, a obe aplikacije sada čitaju njegova pravila tačno kao desktop. Pravila sačuvana na iOS-u se prenose pri prvom otvaranju aplikacije.

#### pb
* pb je dva do četiri puta brži za većinu tekstualnih formata i pretvara odjednom onoliko dokumenata koliko ima procesora, ili koliko navede `--jobs`.
* `--braille-table` bira Brajev kod Brajeve knjige, `--list-braille-tables` prikazuje listu kodova, a `--version` govori o kojoj se verziji pb-a radi.

### Promenjeno
* Podešavanja su podeljena na šest kartica, po jednu za svaku vrstu podešavanja.
* PDF datoteke, velike CHM reference i MOBI knjige se brže otvaraju.
* Windows instalacija postavlja manje pitanja: Paperback se prikazuje u meniju „Otvori pomoću“ za svaki format koji čita, a instalacija nudi samo da ga postavi kao podrazumevanu aplikaciju za EPUB knjige i PDF datoteke. Prečica u start meniju je sada podrazumevano uključena.
* Windows instalacija se otvara na jeziku prikaza vašeg Windowsa kada je Paperback preveden na njega, a kada nije, pita koji jezik da koristi.

### Ispravljeno

#### Opšte
* Prečice sa interpunkcijskim znakovima rade na svakom rasporedu tastature, prema mestu tastera na američkoj tastaturi.
* Paperback se više ne zamrzava kada prečica sa tasterom `Shift` i interpunkcijskim znakom otvori podešavanja, kada se iz komandne linije otvori datoteka koju ne može da pročita, ili kada rezultati optičkog prepoznavanja znakova, datoteka iz druge kopije programa ili tajmer pre spavanja stignu dok je dijalog otvoren.
* Veoma duboko ugnežđeni HTML i XML dokumenti više ne izazivaju rušenje.
* Konfiguracija koja ne može da se učita zadržava se kao `.bad` datoteka umesto da bude prepisana, a čuvanje više ne može da je ostavi napola upisanu.
* „Datoteka > Izlaz“ čuva veličinu prozora i otvorenu karticu i uklanja ikonicu iz sistemske trake.
* Paperback sakriven u sistemskoj traci više ne drži jedno jezgro procesora zauzetim, a zatvoreni dijalozi više ne ostaju u memoriji.
* Otvaranje nekoliko datoteka dok je Paperback pokrenut otvara sve njih.
* Naslov dokumenta se izgovara kada se dokument otvori bez prethodnog zatvaranja dijaloga.
* Broj poglavlja u stavki sadržaja se izgovara uz njen naslov.
* Na macOS-u i Linuxu, dokument koji je predugačak da bi se učitao odjednom više ne odlazi sam do svog kraja i ne čuva to kao poziciju čitanja.
* Na macOS-u, reprodukcija prelazi na novi podrazumevani izlazni uređaj, na primer kada se slušalice isključe, umesto da utihne dok se Paperback ponovo ne pokrene.
* Na macOS-u, VoiceOver čita kontrole svake grupe u podešavanjima unutar te grupe, imenuje brojčana polja, kao što je brzina čitanja, prema njihovim oznakama i više ne čita ime padajuće liste dva puta.

#### Dokumenti
* Stranice koje koriste tabelu za raspored sadržaja čitaju se kao tekst, tako da pretraga, `Enter` i naslovi rade u njima.
* Word liste koje ponovo počinju numerisanje uvek se numerišu na isti način, od svoje početne vrednosti.
* Redovi OpenDocument tabela unutar redova zaglavlja i grupa redova se više ne izostavljaju.
* Ugnežđene liste u DTBook knjigama zadržavaju svoje nivoe.
* Oštećene MOBI datoteke više ne izazivaju rušenje.
* Man stranica koja preusmerava na stranicu koja nije instalirana govori o kojoj se stranici radi.
* Tekstualne datoteke u srednjoevropskoj ili nekoj drugoj nacionalnoj kodnoj stranici, kao i DOS tekstualne datoteke, otvaraju se sa ispravnim znakovima umesto sa simbolima usred reči.
* Stavka sadržaja čije sidro pada unutar reda njenog naslova, na primer nakon inicijala, vodi na početak tog reda, a njen naslov se čita onako kako je red napisan.
* Markdown izvoz više ne upisuje prazne oznake za podebljan tekst ili kurziv.

#### iOS i Android
* iOS: čitanje naglas se više ne zaustavlja nakon prvog pasusa na iOS-u 27.3.
* iOS: zatvorena preuzeta knjiga ostaje zatvorena.
* Android: linkovi, slike i tabele više nisu pogrešno postavljeni nakon emodžija u istom redu.
* Uklanjanje otvorenog dokumenta iz nedavnih dokumenata ga zatvara, kao na Windowsu.
* iOS: VoiceOver više ne nudi „Ukloni“ dva puta u nedavnim dokumentima, a „Veličina teksta“ i „Pauza između pasusa“ u podešavanjima su svaka po jedna podesiva kontrola.

#### Linux
* Linux verzija se ponovo pokreće na Ubuntuu 24.04 i drugim sistemima sa njegovim glibc-om.
* Datoteka poslata pokrenutoj kopiji programa se odmah otvara.

## Verzija 1.1

### Dodato

#### Opšte
* Mađarski prevod i korisničko uputstvo.
* Otvaranje dokumenta sa linka, na svakoj platformi. `F5` ga ponovo preuzima.
* `F5` ponovo učitava dokument.
* `Ctrl+1` do `Ctrl+9` skaču kroz vaših prvih devet otvorenih dokumenata.
* `Ctrl+Tab` i `Ctrl+Shift+Tab` prelaze kroz dokumente na macOS-u i Linuxu.
* Dijalog za otvaranje i dijalog svih dokumenata otvaraju sve dokumente koje izaberete, svaki u svojoj kartici.
* Čuvanje slika iz kontekstnog menija.
* Izvoz knjižnih oznaka ili napomena kao običan tekst ili HTML.
* Podešavanja za nivo evidentiranja i za to da li će pretraga izabrati svoj rezultat.
* Prečica za prozor može biti bilo koji taster, podešava se na novoj kartici sistemskih tasterskih prečica.
* Kopiranje će izgovoriti koliko je kopirano, a tekst ostaje u privremenoj memoriji nakon što se Paperback zatvori.
* Svaka stavka menija ima svoju pristupnu prečicu na svakom jeziku.
* Nečitljiva zip arhiva će se otvoriti kao lista dokumenata u njoj.

#### Novi formati
* Word za Windows 1 i 2, Word za DOS, Word za Mac 4 i 5 i unikodna izdanja Word 6 i 95.
* PowerPoint 95.
* Zipovan FictionBook (`.fb2.zip`).
* DAISY 3 knjige koje su samo DTBook u zipu, ili samo zvuk.

#### Optičko prepoznavanje znakova
* Optičko prepoznavanje znakova na Linuxu, kroz Tesseract.
* Prepoznavanje trenutne stranice (`Ctrl+Shift+R`) ponovo čita stranicu na kojoj se nalazite, čak i kada ima tekst.
* `Enter` na slici čita njen tekst.
* Prepoznat tekst prati izgled stranice, pamti se, tako da se skeniran dokument otvara sa svojim tekstom.
* Grupno optičko prepoznavanje znakova može da ponovi stranice koje imaju tekst, čita nekoliko stranica odjednom, i zaustavlja se kada zatvorite dokument.

#### Zvučne knjige
* Brzine do 4 puta svuda, pamte se kroz sesije.
* Kontrole jačine.

#### PDF dokumenti
* Novi PDF obrađivač: brži, koristi svako jezgro procesora i ne zahteva biblioteku pdfium.
* Naslovi se pronalaze u neoznačenim stranicama, i bolje prikazani naslovi.
* Podešavanje za zadržavanje ponovljenih zaglavlja i podnožja stranica.

#### Drugi dokumenti
* Word: brojčane liste i liste sa nabrajanjima, fusnote, endnote, komentari, alternativni tekstovi za slike, navigacija po listama, i Wordove sopstvene stranice.
* OpenDocument: fusnote i komentari nakon teksta.
* Naslovi i autori iz metapodataka dokumenata za Word, PowerPoint, OpenDocument, RTF, Markdown i reStructuredText.
* Stripovi: naslov, pisac, vrste stranica i knjižne oznake iz ComicInfo.xml.
* FB2: naslovi, sadržaj i posebni redovi stihova.
* Slike u MOBI, KF8 i zipovanim DAISY knjigama se mogu sačuvati i pročitati uz optičko prepoznavanje znakova.
* Matematika odvojena dolarom u Markdownu.
* Sphinx direktive u reStructuredText.
* Slike bez opisa se prikazuju kao [Slika].

#### iOS i Android
* Stavka za jezik u podešavanjima.
* Informacije o dokumentu prikazuju vaš napredak, kao i broj datoteka zvučne knjige i vremensko trajanje.
* Tekstualni režim se pamti.
* Neprekidno čitanje nakon pretrage.
* iOS: tekstualni režim redizajniran za VoiceOver. Neprekidno čitanje ide kroz celu knjigu, rotori dolaze do celine, liste i tabele su prave liste i tabele, prevlačenja sa tri prsta pomeraju stranice, a dodir sa tri prsta daje stranicu i procenat.
* iOS: glas, brzina i visina posebno podešeni za knjigu, iz opcije „Govor za ovu knjigu“.
* iOS: dokumenti zaštićeni lozinkom.
* iOS: deljenje zipovanih DAISY knjiga i MP3 zvučnih knjiga sa Paperbackom.
* iOS: tajmer pre spavanja zaustavlja zvučne knjige.
* iOS: slovački i ukrajinski.
* Android: promene brzine i visine se primenjuju na pasus koji se čita i rade uz podrazumevani sistemski glas.
* Android: pokreće se na x86_64 uređajima.

#### macOS
* Univerzalna aplikacija, nativna na Intelu i Apple silikonu.
* pb je ugrađen u aplikaciju.

#### pb
* Pretvaranje po stranicama, celog foldera, liste datoteka (`--files-from`), ili linka.

### Promenjeno
* Traka menija je reorganizovana na osam menija.
* Statusna traka izgovara „napredak“ umesto „čitanje“.
* Komande menija izgovaraju ono što su uradile, umesto da se prekinu kada se meni zatvori.
* Ažuriranja normalno zatvaraju Paperback i vraćaju ga u fokus.
* Ogromne tekstualne datoteke se otvaraju sa znatno manjim delom memorije, a ograničenje od 4 GB je nestalo.
* MOBI, Word i HTML pretvaranje, pretraga i pretraga svih dokumenta su dosta brži.
* Windows izvršna datoteka je 3 MB manja.

### Ispravljeno

#### Opšte
* Prečice sa interpunkcijom na rasporedima tastature koje za njih zahtevaju Shift; dijalog tasterskih prečica će označiti svaku koju vaš raspored tastature ne može da izvrši.
* Fokus se vraća u dokument nakon što se pritisne `Win+D`.
* Rušenja pri otvaranju knjižnih oznaka u novom dokumentu, u pretrazi svih i u nekim oštećenim MOBI datotekama.
* Regex pretraga bira ceo rezultat.
* Statusna traka zvučne knjige se više ne prebacuje između napretka u tekstu i kroz zvuk.
* Broj reči uključuje tekst pročitan uz optičko prepoznavanje znakova.
* Skenirane stranice više ne izgovaraju sopstvene slike.
* Opcija putanje u instalaciji.
* Linux ažuriranja pronalaze svoja preuzimanja, a AppImage se ažurira kao AppImage.
* Red sa komentarom u Word i OpenDocument datotekama je preveden.

#### Dokumenti
* Windows Write datoteke koje su se otvarale kao binarne.
* PDF: tekst koji se ponavljao nakon prelaska sa jedne stranice na drugu u označenim PDF-ovima, druge kolone pročitane kao prve, izgubljeni razmaci i crtice za prekid reda, tekst u Type 3 fontovima i sadržaj predvođen tačkama.
* RTF: čisti CR krajevi redova, liste nabrajanja crticama, tekst pre prvog pasusa, akcentovan tekst i tekst uz CJK, tekst koji se izgubio nakon ignorisane obrnute kose crte i RTF sačuvan kao `.doc`.
* Word i PowerPoint datoteke sa oštećenim sadrživačima koje Word nastavlja da otvara.
* Word tekst u praćenim promenama, poljima i ćelijama tabela.
* PowerPoint linkovi, slajdovi bez teksta i emodži.
* `<` i `&` u Word, PowerPoint i OpenDocument ćelijama tabela.
* OpenDocument datoteke zaštićene lozinkom u trenutnom LibreOfficeu.
* CHM datoteke na njihovoj kodnoj stranici i HTML i DAISY datoteke u njihovom deklarisanom kodiranju.
* Zipovane DAISY knjige čije reference koriste pogrešnu veličinu, i DAISY 2.02 knjige koje čitaju samo prvu frazu odeljka.
* Man stranice koje se preusmeravaju uz `.so`.
* Markdown front matter pročitan kao tekst.

#### macOS
* Kretanje na početak reda, aktivacija tastaturom i izgovor kopiranja.
* VoiceOverova komanda za kontekstni meni otvara Paperbackov sopstveni meni.
* Prečice menija se više ne izgovaraju preko onoga što je prečica uradila.

#### iOS i Android
* iOS: pokretanje se više ne zaustavlja tokom vraćanja velikih knjiga.
* iOS: ponovno otvaranje kartice koju ste čitali, zatvaranje kartice više ne čita prethodnu knjigu i nedavni dokumenti zadržavaju svoj redosled.
* iOS: zvučne knjige se više ne raspakuju ponovo pri svakom pokretanju.
* iOS: pravila regularnih izraza govornih rečnika prihvataju `\1`.
* Android: čitanje dokumenata zaštićenih lozinkom naglas.
* Android: taster za prethodno na vrhu više neće ponovo čitati prvi pasus, a tekstualni režim više ne prekida svoje pomeranje.
* Android: manje korišćenje baterije tokom čitanja i pauziranja.

## Verzija 1.0

1.0 je prva verzija na svih pet platformi: Windows, macOS, Linux, iOS i Android, uz iOS i Android aplikacije na App Storeu i Google Playu.

### Dodato

#### Opšte
* Linux podrška, kao AppImage ili tar.gz, uz desktop integraciju kako bi se dokumenti otvarali iz vašeg upravljača datoteka.
* Označite početak izbora prečicom `Alt+F9`, kopirajte sve od početka do mesta na koje stignete prečicom `Alt+F10`, a vratite se nazad na oznaku prečicom `Alt+Shift+F9`, kako biste kopirali dužu količinu teksta bez potrebe da držite Shift i strelice kroz ceo deo. Sve tri opcije su dostupne iz Alati > Izaberi i kopiraj.
* Prečica `=` sada izgovara stranicu pored procenta, na primer „15%, stranica 30“, a ostaje onakva kakva je bila za dokumente bez brojeva stranica.
* Dijalog o programu sada prikazuje Paperback licencu kao i svakog prevodioca.
* Ukrajinski prevod.

#### Novi formati
* Arhive stripova (`.cbz`).
* M4B zvučne knjige, odvojene po njihovim poglavljima.
* Manual pages, i `man` i BSD `mdoc`, gzipovane ili ne.
* MP3 zvučne knjige, odvojene po poglavljima kada ih datoteka ima.
* reStructuredText dokumente.
* Windows Write (`.wri`) datoteke.
* WinHelp (`.hlp`) datoteke.
* Word 6 i Word 95 dokumenti.

#### Optičko prepoznavanje znakova
* Skenirane PDF stranice se sada mogu prepoznati uz optičko prepoznavanje znakova ugrađeno u Windows i macOS. Pritisnite `Enter` na skeniranoj stranici da biste je prepoznali, ili koristite grupno optičko prepoznavanje znakova (`Ctrl+Shift+O`) za opseg stranica.

#### Navigacija
* MathML formule u EPUB-u i HTML-u se obrađuju kao AsciiMath korišćenjem MathCAT-a. Koristite `M` ili `Shift+M` da se krećete po formulama, a zatim `Enter` ili `Razmak` da otvorite originalni MathML u prikazu formule.
* Dugme „Pronađi sve“ u dijalogu „Pronađi“, koje prikazuje svaki red sa podudaranjem kako biste mogli da skočite pravo na onaj koji želite.
* Prikazi tabela, lista i stranica u listi elemenata (`F7`).
* „Pređi u red“, „Pređi na stranicu“ i „Pređi na procenat“ sada prihvataju `+n` i `-n` kako biste se pomerali u odnosu na vašu trenutnu poziciju.
* EPUB, MOBI i CHM knjige koje nemaju svoje naslove sada dobijaju navigaciju po naslovima prema njihovom sadržaju.
* KF8 (AZW3) knjige sada podržavaju kretanje po odeljcima.
* EPUB stranice koje su samo slike sada prikazuju red za sliku, kako biste mogli da stanete na njih umesto da se preskaču.

#### Zvučne knjige
* Kontrole brzine reprodukcije, od upola manje brzine do tri puta veće. Koristite `Ctrl+Shift+.` i `Ctrl+Shift+,`, ili meni „Alati“.
* Knjižne oznake i napomene u knjigama koje sadrže samo zvuk sada pamte tačno vreme na kom ste ih dodali.
* Naredna i prethodna pozicija (`Alt+Levo` i `Alt+Desno`) sada rade u zvučnim knjigama.
* Napredak kroz zvučnu knjigu se sada meri po njenom snimku, tako da će kretanje na procenat i statusna traka ispravno prikazati koliko ste daleko zapravo stigli.

#### Nedavni dokumenti
* Stavka za čišćenje nedavnih dokumenata u podmeniju nedavnih dokumenata.

#### PDF dokumenti
* Podešavanje koje će odvojiti svaki red PDF datoteke, umesto da ih spoji u pasuse.
* Slike i figure u PDF datotekama se sada izgovaraju.
* PDF datoteke koje sadrže slike u strukturi ali ne označavaju nijednu sada izgovaraju ove slike, umesto da ih u potpunosti izostave iz knjige.

#### Web prikaz
* Bilo koji dokument se sada može otvoriti u Web prikazu, a ne samo EPUB, HTML i Markdown.

#### Čitljivost
* Naslovi su sada prikazani u veličini koja se podudara sa njihovim nivoom, a slike i tabele se odvajaju od teksta oko njih.

#### pb
* `pb --list-formats` prikazuje svaki format koji pb može da pročita.
* pb sada govori koju datoteku ne može da pročita, i zašto.

### Ispravljeno

#### Opšte
* Knjiga koja se ponovo otvori pri pokretanju se sada odmah čita, umesto da bude utišana dok se ne zatvori i ponovo otvori.
* Dokument čija datoteka nedostaje se sada može ukloniti iz svih dokumenata, umesto da ostane u listi bez obzira na to koliko god puta ste potvrdili.
* Ispravljeno rušenje kada se zatvori Paperback.
* Zatvaranje Paperbacka sada odmah krije prozor, umesto da ostane na ekranu dok čuva.
* Velike knjige sa malo formatiranja u njima se sada otvaraju za otprilike upola manje vremena.
* Čitač ekrana više ne prekida poruke koje su došle nakon izbora iz menija, kao što je „Ovaj dokument nema zvuk“ pre nego što ih čujete.
* Otvaranje dokumenta više ne ostavlja ponovno otvaranje poslednjeg zatvorenog dokumenta omogućenim kada nema ničega za ponovno otvaranje.
* Paperback više ne pokušava da ponovo pronađe dokumente u vašoj listi nedavnih dokumenata koji nedostaju, i ograničava koliko nedavnih dokumenata čuva.
* Stara INI datoteka sa podešavanjima se sada briše nakon što se prebaci na novi format.
* Naslovi dijaloga za font i boju, kao i meni izvoza su sada prevedeni na vijetnamskom.
* Ažuriranje će sada vratiti ponovo pokrenut prozor u fokus, umesto da ga ostavi iza svakog drugog prozora u Alt+Tab listi.
* Prelamanje reči se sada odmah primenjuje u velikim dokumentima, umesto da se ceo dokument ponovo učita.

#### Navigacija
* `Alt+Levo` se sada vraća na mesto sa kog ste se premestili, umesto na stariju poziciju.
* Zvukovi za knjižne oznake se sada reprodukuju samo kada se krećete kroz knjižnu oznaku, a ne kada stanete u red u kom se ona nalazi.
* Zatvaranje sadržaja, liste elemenata i dijaloga za kretanje vas sada odmah prebacuje u red u koji ste došli, umesto da vas tera da čekate da čitač ekrana ponovo pročita prozor.
* „Pređi u red“, „Pređi na stranicu“ i „Pređi na procenat“ sada odbijaju brojeve van dokumenta umesto da se tiho kreću negde drugo.
* NVDA više ne prekida izgovor kada dokument nema stranice.
* Pritiskanje dugmeta „U redu“ u sadržaju bez kretanja se sada kreće na stavku koja je već izabrana.
* Sadržaj, lista elemenata i lista knjižnih oznaka više ne usporavaju ili se zamrzavaju u knjigama sa hiljadama stavki.
* Strelice gore i dole sada pamte svoju kolonu po dokumentu, umesto da ih prenesu kada promenite karticu.

#### Zvučne knjige
* Reprodukcija zvuka sada koristi `Control+Razmak` na macOS-u, budući da `Command+Razmak` pripada Spotlightu.

#### PDF dokumenti
* Ispravljene PDF datoteke izvezene iz aplikacije Apple Pages koje su se čitale kao običan tekst, bez bilo kojih naslova ili lista sa kojima su napisane.
* Ispravljeni PDF pasusi i naslovi koji su se razdvajali u svakom redu, kao i reči koje su se razdvajale u sredini na razmacima.
* Ispravljeni brojčani PDF naslovi koji su se spajali u jedan naslov.
* Ispravljene PDF datoteke čije stablo strukture nema tekst koje su se otvarale kao prazne.
* Redovi napisani neproporcionalnim fontom, kao što je kod, više se ne spajaju u pasuse.
* Podnožja i zaglavlja stranica se više ne čitaju na svakoj stranici neoznačenih PDF datoteka.
* PDF datoteke koje označe zaglavlja i podnožja stranica kao običan tekst više ne ponavljaju naslov i broj stranice između dva pasusa na svakoj stranici.
* PDF datoteke sada prikazuju svoj pravi naslov, umesto imena datoteke.

#### MOBI/AZW3 knjige
* Velike MOBI knjige više ne troše svu memoriju, i više se neće odseći nakon 20 MB.
* MOBI i AZW3 knjige se sada otvaraju mnogo brže.
* Ispravljene MOBI knjige koje su gubile svoje liste poglavlja.
* Ispravljen iskrivljen tekst kada MOBI knjige prelaze sa jednog zapisa na drugi.

#### Web prikaz
* Web prikaz više ne učitava celu ogromnu knjigu odjednom.
* Web prikaz sada prikazuje dokumente u celini kada ih čitač prikazuje u celini, umesto samo njihovog dela.

#### Drugi formati
* FictionBook (.fb2) knjige koje su napisane u windows-1251, što je slučaj sa većinom njih, sada se otvaraju umesto da njihovo čitanje uopšte ne uspe.
* FictionBook knjige koje koriste imenski prostor ili HTML entitet koji nikada nisu deklarisale sada se otvaraju, umesto da se odbiju kao neispravne.
* Knjige u zastarelim kodiranjima se sada otvaraju mnogo brže.
* Ispravljene neke kineske tekstualne datoteke koje su se otvarale sa neispravnim tekstom.
* OpenDocument datoteke koje su zaštićene lozinkom sada traže lozinku, umesto da se prijave kao neispravne.
* Stare PowerPoint datoteke koje su zaštićene lozinkom se sada otvaraju, a stari PowerPoint slajdovi više ne gube svoj tekst.
* Datoteke običnog teksta koje su sačuvane uz `.rtf` ekstenziju se sada otvaraju kao tekst, umesto da otvaranje bude neuspešno uz grešku.
* RTF kontrolne reči se više ne prikazuju kao tekst.

### iOS i Android
 
iOS i Android aplikacije otvaraju svaki format koji desktop aplikacije otvaraju, i sadrže:

* Čitanje naglas, uz izbor glasa, brzine i visine; kontrolu brzine govora na samoj traci čitanja; i opcionu pauzu između pasusa.
* Reprodukciju DAISY, M4B i MP3 zvučnih knjiga, koje nastavlja u pozadini i sa zaključanog ekrana.
* Kretanje po naslovima, stranicama, linkovima, tabelama, listama i više iz trake čitanja, uz sadržaj i pretragu.
* Tajmer pre spavanja, broj reči i izvoz dokumenta, kao i govorni rečnik na iOS-u. Na iOS-u, izvoz se vrši kroz prozor za deljenje, tako da knjiga može da se prebaci u neku drugu aplikaciju ili u Datoteke, u nekom drugom formatu ili tačno onakva kakva jeste.
* Opcije za veličinu teksta, razmake i tekst visokog kontrasta.
* Tasterske prečice koje se podudaraju sa desktop prečicama.

## Verzija 0.9.2
* Zvučne knjige više ne izazivaju da vaš čitač ekrana čita niz razmaka kada se fokusirate na tekstualno polje.
* Zvučne knjige sada imenuju datoteke kada se pomerate kroz njih po odeljcima.
* Zvučne knjige sada prijavljuju njihovo stvarno trajanje, umesto da prijavljuju da svaka datoteka u njima traje 24 sata.
* Zatvaranje Web prikaza tasterom Escape više ne prikazuje upozorenje o ispravljanju greške nakon što ste pratili link u njemu.
* Kopiranje nakon izbora celog teksta vam sada daje ceo dokument, umesto samo dela koji je trenutno učitan.
* Pretraga sada odmah izgovara red koji je pronađen, umesto da čeka dok čitač ekrana ponovo pročita prozor kada se fokus vrati na knjigu.
* Ispravljene EPUB knjige koje sadrže suvišan ZIP64 blok i odbijaju da se otvore uz grešku „neispravno lokalno zaglavlje datoteke“.
* Ispravljeni duži dokumenti koji su vas vraćali na njihov početak dok ih je čitač ekrana neprekidno čitao.
* Linkovi u Web prikazu vas sada prebacuju na odeljak ka kom vode, umesto da izbacuju grešku koja govori da „datoteka nije pronađena“.
* Automatski izgovor koji vas obaveštava da je „Dokument ponovo učitan“ više ne prekida vaš čitač ekrana usred rečenice; umesto toga, sačekaće da završi ono što je govorio.
* Opšta kartica dijaloga sa podešavanjima se sada tabom kreće po opcijama prema redosledu prikazivanja na ekranu, tako da će kanal ažuriranja biti odmah nakon opcije za proveru ažuriranja.
* Windows će sada uvek prikazati „Paperback“ u meniju za otvaranje, umesto celog opisa programa.
* Broj reči i informacije o dokumentu sada prikazuju koliko zvučna knjiga ima datoteka, i koliko dugo ukupno traje.

## Verzija 0.9.1
* Zvukovi za knjižne oznake i napomene se sada reprodukuju na macOS-u.
* DAISY knjige sada reprodukuju svoj zvuk na macOS-u, umesto da se otvore i prate vremenski tok u tišini.
* Ispravljeni navodnici, em crtice i slični znakovi koji su nestajali iz RTF dokumenata, a reči koje su ih okruživale su se prikazivale zajedno kao jedna reč.
* Ispravljene RTF slike koje su svoje podatke prikazivale u dokumentu kao besmislen tekst.
* Ispravljen podmeni nedavnih dokumenata koji je zadržavao zastarele stavke dok se nešto drugo ne dogodi što bi ga ponovo osvežilo.
* Pristupne prečice su se vratile u svim prevodima, tako da se ruskim menijima ponovo može pristupiti tastaturom.
* Veliki CHM dokumenti se sada otvaraju do sedam puta brže.
* Otvoreni dokumenti su sada registrovani u Windowsu, tako da će se prikazati u programskoj traci kao i u listi nedavnih dokumenata start menija.
* Opcije su preimenovane u podešavanja, što se podudara sa mobilnim aplikacijama, a na macOS-u, sa standardom platforme.
* Paperback sada pamti poziciju svog prozora, veličinu i da li je uvećan tokom različitih pokretanja.
* Oblici množina su sada prevedeni, tako da će se poruke koje broje stvari ispravno čitati na jezicima kojima je potrebno više od jednog oblika.
* Izbor ncc.html-a DAISY knjige sada otvara potpunu zvučnu knjigu umesto samo njen tekst.
* Radnje dijaloga za prilagođavanje tasterskih prečica se sada mogu prevesti.
* Naslov dokumenta je sada prvi u traci naslova, kako bi otvorene knjige mogle da se razlikuju u programskoj traci i kada se koristi Alt+Tab.
* Dijalog za ažuriranje je sada preveden.

## Verzija 0.9.0

### Dodato

#### Opšte
* Alat komandne linije, pb, koji brzo pretvara bilo koji format koji Paperback podržava u HTML, Markdown ili običan tekst.
* Opcija za ponovno učitavanje dokumenata koje su drugi programi izmenili na disku.
* Opcija za prikazivanje izvora koja otvara izvor dokumenta u novoj kartici, što može biti korisno na primer za uređivanje Markdown dokumenata.
* Tekst dokumenta se sada odvaja po stranicama, što znači da sada možete da učitate knjige sa desetinama miliona reči za nekoliko sekundi. Molimo prijavite bilo koje čudno ponašanje sa ovom funkcijom.

#### Podrška za platforme
* ARM64 Windows podrška!
* Izvorna macOS podrška!
* Uključivanje i isključivanje režima celog ekrana.

#### Dijalog svih dokumenata
* Dugme za lociranje u dijalogu sa svim dokumentima koje vam dozvoljava da pronađete knjige koje nedostaju zato što je njihova putanja promenjena.
* Filtriranje stanja i statusna traka, kako biste mogli da izdvojite dokumente prema stanju dokumenta i vidite koliko dokumenata je prikazano, kao i izabrano.
* Prečica `Ctrl+Shift+A` da poništite izbor svih dokumenata.

#### Opcije i čitljivost
* Kartica čitljivosti, sa sledećim opcijama:
    * Prelamanje reči (premešteno iz opšte kartice);
    * Prikazuj tabele u tekstu (novo u ovoj verziji, pogledajte ispod);
    * Font;
    * Boja pozadine;
    * Prored;
    * Razmak između pasusa;
    * Razmak između slova;
    * Poravnanje teksta.
* Stavka menija za prelamanje reči kao i odgovarajuća prečica.
* Podešavanje koje određuje kako će se prikazivati tabele, a prikazivanje tabela je sada jedinstveno u svim dokumentima.

#### Navigacija
* Podrška za kretanje po sadrživačima.
* Opcija za automatsko pomeranje kursora na početak reda kada se krećete po redovima, slično režimu pretraživanja u čitačima ekrana.
* Taster jednako koji izgovara vaš trenutni procenat u dokumentu.

#### Knjižne oznake
* Privremene knjižne oznake: možete imati jednu po dokumentu, i one ostaju. Koristite kosu crtu da postavite privremenu knjižnu oznaku a obrnutu kosu crtu da skočite na nju.

#### Broj reči
* Očekivano vreme čitanja, kao i mogućnost da podesite vašu brzinu čitanja kako bi ovo vreme zapravo bilo korisno.
* Ako je tekst izabran kada otvorite dijalog sa brojem reči, biće prikazano koliko reči ste izabrali.

#### Tasterske prečice
* Mogućnost da prilagodite svaku tastersku prečicu u aplikaciji kroz jednostavan dijalog.
* Mogućnost da podesite prečicu za vraćanje Paperbacka iz sistemske trake.

#### Jezici
* Holandski, finski i poljski.

#### Izvoz
* Meni izvoza je proširen i sada dozvoljava izvoz u HTML i Markdown uz običan tekst.

#### Ažuriranje
* Dugme za otkazivanje u dijalogu ažuriranja koje je u toku.
* Ažuriranje će sada proveriti da li preuzeta datoteka nije neočekivano izmenjena.

#### Web prikaz
* Web prikaz se sada otvara na vašoj trenutnoj poziciji čitanja.

#### DAISY knjige
* Podrška za DAISY 2.0 knjige.
* Podrška za reprodukciju DAISY 2.02 zvuka.

#### Zvučne knjige
* Mogućnost reprodukcije zvučnih knjiga, trenutno podržava i DAISY zvuk (uključujući DAISY zvuk + tekst) i zipove zvučnih datoteka.
* Tasterske prečice i stavke menija za reprodukciju ili pauziranje naracije, premotavanje napred i nazad i menjanje količine premotavanja.
* Opcija sinhronizacije kursora sa reprodukcijom zvuka, podešavanje količine premotavanja zvuka kao i izbor da li će premotavanje nakon kraja poglavlja nastaviti na naredno poglavlje.

#### CHM dokumenti
* Podrška za liste, stavke liste, figure i slike.

#### PowerPoint
* PowerPoint dokumenti sada podržavaju tabele.

### Ispravljeno

#### Opšte
* Dokumenti kodirani u zastarelim CJK kodiranjima, kao što su GBK, Big5 i Shift_JIS, sada će se ispravno obraditi umesto kao gomila modžibakea.
* Opcija za ponovno otvaranje poslednjeg zatvorenog dokumenta je pokušavala da otvori ugrađenu pomoć.
* Vaša izabrana kartica se nije ispravno fokusirala nakon što se Paperback ponovo pokrene.
* Paperbackovo obrađivanje datoteka na Windows mrežnim diskovima: aktiviranje opcije za prikazivanje datoteke u folderu će sada ispravno fokusirati datoteku na mrežnoj memoriji, a putanje više neće sadržati čudne znakove.
* .paperback datoteke se više neće prisilno učitati nakon što se dokument vrati; umesto toga, bićete upitani za potvrdu kada se datoteka pronađe.
* Otvaranje izvornog foldera sada fokusira datu datoteku u istraživaču datoteka.
* Otvaranje dokumentacije će sada uzeti u obzir vaš izabran jezik.
* Paperbackov korisnički interfejs će se sada ispravno pozicionirati na ekranima sa visokim DPI-om.
* Meni se ispravno ažurira i fokus se prebacuje na kontrolu teksta kada se pomoć otvori u Paperbacku.
* Prelazak na mnogo bezbedniji način međuprocesne komunikacije na Windowsu.
* Naslov aktivnog dokumenta će se sada čitati kada se prebacujete između kartica.
* Smanjena potrošnja memorije u velikim dokumentima tako što je veličina internih indeksnih tabela po znaku prepolovljena.

#### Dijalog svih dokumenata
* Taster Escape nije zatvarao dijalog informacija o dokumentu i dijalog sa svim dokumentima.
* Traka naslova se nije ažurirala nakon što se dokument zatvori iz dijaloga svih dokumenata.
* Readme.html se više neće dodavati u vašu listu svih dokumenata kada se otvori prečicom Shift+F1.
* Uklanjanje dokumenata iz dijaloga nedavnih dokumenata sada takođe zatvara njihovu aktivnu karticu.
* Vaš filter pretrage se sada čuva nakon što se dokument ukloni.

#### Navigacija
* Navigacija po stranicama je izgovarala neispravan tekst reda u nekim situacijama.
* Funkcije prelaska u red, prelaska na stranicu i prelaska na procenat su vaš kursor stavljale na pogrešnu poziciju u većim dokumentima.
* Funkcije „Pronađi“ i „Pronađi naredno“ nisu uzimale u obzir prozor učitanog dokumenta u većim dokumentima.

#### Knjižne oznake
* Zvukovi knjižnih oznaka i napomena bi sada ispravno trebalo da se reprodukuju samo kada se krećete po rečima koje ih sadrže.

#### Čitljivost
* Primena prelamanja reči vas je vraćala na početak dokumenta.

#### Web prikaz
* Veličina dijaloga Web prikaza nije bila promenljiva, a on se takođe otvarao u veoma maloj veličini.
* Slike bi sada trebalo ispravno da se prikazuju u umetnutom Web prikazu.

#### Ažuriranje
* Prikaz ažuriranja sada ispravno prikazuje sadržaj markdown tagova koda u informacijama o verziji.

#### DAISY knjige
* DAISY knjige su prikazivale pogrešne informacije na statusnoj traci.
* Učitavanje DAISY knjiga sa lažnim deklaracijama o kodiranju.

#### RTF dokumenti
* Obrađivanje RTF dokumenata koji imaju znakove koji nisu latinični.
* RTF `\pict` grupe kao umetnuti podaci slika se više ne prikazuju kao tekst dokumenta.

#### MOBI/AZW3 knjige
* filepos veznici u MOBI knjigama su razdvajali HTML tagove i ostavljali smeće u tekstu knjige.
* Linkovi u starim MOBI knjigama.
* Značajno poboljšano AZW3 obrađivanje.

#### Word dokumenti
* Word dokumenti sa imenima stilova u zavisnosti od jezika nisu ispravno obrađivali naslove.

#### HTML/XHTML dokumenti
* dl, dt i dd elementi nisu dodavali nove redove u XHTML dokumentima.

#### PDF dokumenti
* Paperback se vraća na izvlačenje običnog teksta za PDF datoteke sa pogrešnim tagovima.
* PDF dokumenti koji sadrže kontrolne znakove u naslovima i/ili knjižnim oznakama više neće rušiti Paperback pri otvaranju.

## Verzija 0.8.5
* Dodata podrška za stranice u EPUB knjigama.
* Dodata podrška za šifrovane Microsoft Office dokumente. Trenutno su podržani stari Word, moderni Word i moderni PowerPoint, a stari PowerPoint je planiran u budućnosti.
* Dodata podrška za stare Microsoft Word dokumente (*.doc)!
* Dodata podrška za stare PowerPoint prezentacije (*.ppt)!
* Dodata podrška za mobi i AZW3 knjige!
* Dodata podrška za tagovane PDF datoteke!
* Dodata prečica Ctrl+Q za izlaz iz aplikacije.
* Dodata podrška za zipovane Bookshare knjige (i DAISY i Word)!
* Alternativni tekst za umetnute slike bi sada trebalo ispravno da se prikazuje.
* CHM dokumenti sada ispravno podržavaju internu navigaciju po linkovima.
* Ispravljeno reprodukovanje zvukova knjižnih oznaka na početku pasusa umesto na poziciji knjižne oznake.
* Ispravljen prelazak na stranicu koji je bio neprecizan za 1.
* Ispravljen taster Escape koji nije radio u dijalogu „Otvori kao“.
* Ispravljen kontekstni meni čitača koji se nije prikazivao desnim klikom ili aplikacionim tasterom.
* Ispravljeno povremeno fokusiranje pogrešnog dokumenta kada se dokumenti otvaraju iz komandne linije.
* PDF datoteke koje su samo u slikama se ponovo prepoznaju i upozoravaju vas o tome.
* Sada možete da se krećete kroz slike i figure prečicama G/Shift+G i F/Shift+F.
* Paperback će sada poštovati vaše podešavanje tamnog režima.
* Uklonjena DAISY XML podrška, budući da više nije potrebna.
* Vraćena izvorna Win32 navigacija prvim slovom u stablu sadržaja.
* Dijalog greške učitavanja sada prikazuje detaljnije poruke sa greškom.
* Web prikaz će se sada otvarati puno brže i udobnije.

## Verzija 0.8.2
* Dodata podrška za stranice u RTF dokumentima!
* Ispravljena greška zbog koje otvaranje Web prikaza u EPUB dokumentima koji sadrže eksterne linkove automatski aktivira linkove.
* Ispravljena greška zbog koje RTF obrađivač ne stavlja razmak između reči u retkim slučajevima.
* Ispravljeno razdvajanje pasusa na mnogo kratkih redova u nekim PDF dokumentima.
* PDF dokumenti sada imaju osnovnu podršku za kretanje po naslovima i linkovima!
* RTF tabulatori i prekidi redova se sada prikazuju onako kako se pojavljuju u dokumentu.
* Vraćena isprobana i testirana biblioteka pdfium za obrađivanje PDF datoteka, što ponovo čini obrađivanje PDF datoteka puno pouzdanijim.

## Verzija 0.8.1
* Dodata prečica Ctrl+Shift+T za ponovno otvaranje poslednjeg zatvorenog dokumenta.
* Dijalog svih dokumenata sada podržava izbor više dokumenata za otvaranje odjednom.
* Ispravljeno nekoliko grešaka sa RTF obrađivačem.
* Ispravljena greška zbog koje putanje datoteka koje sadrže znakove koji nisu ASCII (kao što su naša slova š, č, ć, ž) postaju oštećene kada se datoteka otvori drugom kopijom Paperbacka.
* Ispravljeno čitanje PDF teksta u pogrešnom redosledu, i neispravni razmaci oko reči sa velikim slovima.
* Ispravljeno sporo učitavanje dokumenta kada se otvaraju velike datoteke.
* Ispravljeni prevodi za tastere da i ne u dijalozima za potvrdu.

## Verzija 0.8.0
* Dodati japanski, pojednostavljeni kineski i vijetnamski prevodi!
* Dodato automatsko ažuriranje koje će sada zameniti vašu trenutnu instaliranu verziju Paperbacka umesto da samo preuzme novu verziju!
* Dodate opcione zvučne povratne informacije kada dođete do napomene ili knjižne oznake, hvala Andre Louis za zvukove!
* Dodata podrška za RTF dokumente!
* Dodata podrška za DAISY XML dokumente.
* Dodata podrška za Flat Open Document Text datoteke!
* Dodata podrška za Flat Open Document prezentacije!
* Dodata podrška za razdvajače uz S i Shift+S.
* Bilo koje kretanje koje je obimnije od 300 znakova će se sada automatski dodati u vašu istoriju navigacije.
* Ispravljeno vraćanje prozora Paperbacka iz sistemske trake.
* Ispravljeno prikazivanje Markdown dokumenata koji su prikazivali običan tekst umesto obrađenog HTML-a u Web prikazu.
* Ispravljeno neispravno obrađivanje tabela u Markdown datotekama.
* PDF datoteke koje sadrže samo slike će vas sada upozoriti o tome kada pokušate da ih učitate.
* Sada je moguće proveriti da li postoje nove razvojne (dev) verzije umesto stabilnih verzija pri proveri ažuriranja.
* Informacije o verziji su sada ispravno umetnute u Paperback izvršnoj datoteci.
* Dijalog sa podešavanjima je podeljen na kartice radi lakšeg korišćenja i kretanja.
* Prelazak na Hayro za obradu PDF datoteka, što donosi bolju pouzdanost, brzinu i manje DLL-ova.
* Cela aplikacija je prepisana u Rust. Novi kod je brži, brže učitava dokumente i lakši je za održavanje i proširivanje.
* Kontekstni meni kontrole teksta će sada uključiti radnje vezane za čitač umesto generičkih stavki kao što su iseci i nalepi.

## Verzija 0.7.0
* Dodata podrška za tabele u dokumentima zasnovanim na HTML-u i XHTML-u! Krećite se kroz tabele korišćenjem prečica T i Shift+T, a pritisnite Enter da biste ih pogledali u Web prikazu.
* Dodata osnovna funkcija Web obrade! Pritisnite Ctrl+Shift+V da biste otvorili trenutni odeljak vašeg dokumenta u obrađivaču zasnovanom na Webu, što može biti korisno za sadržaj sa kompleksnim formatiranjem ili delove koda.
* Dodat ruski prevod, hvala Ruslan Gulmagomedov!
* Dodato dugme za čišćenje svih dokumenata u dijalogu sa dokumentima.
* Provera ažuriranja sada prikazuje informacije o novoj verziji kada je nova verzija dostupna.
* Ispravljeno vraćanje prozora iz sistemske trake.
* Ispravljeni prevodi za tastere da/ne u dijalozima za potvrdu.
* Ispravljeno učitavanje podešavanja prilikom pokretanja kao administrator.
* Ispravljeno obrađivanje dokumenata u XML i HTML dokumentima.
* Ispravljeno obrađivanje sadržaja u EPUB 2 knjigama.
* Ispravljeno kretanje do stavke koja počinje sa istim slovom u sadržaju.
* Ispravljen dijalog za pretragu koji se nije ispravno sakrio kada se koriste tasteri naredno/prethodno.
* Ispravljeni EPUB sadržaji koji su vas ponekad vraćali na pogrešnu stavku.
* Ispravljeni razni problemi sa obradom praznih razmaka u XML, HTML i pre tagovima.
* Ispravljena greška u navigaciji po linkovima koja je bila neprecizna za 1.
* Ispravljena greška zbog koje su neke knjige imale početne prazne razmake u redovima.
* Ispravljeni razni problemi obrade.
* Stavke menija vezane za knjižne oznake kao i lista elemenata su sada ispravno onemogućeni kada nijedan dokument nije otvoren.
* Poboljšano obrađivanje lista u raznim formatima dokumenata.
* Poboljšan proces prevođenja za saradnike.
* Puno internih refaktorisanja, prelazak značajnog dela logike rada aplikacije iz C++-a u Rust radi poboljšane brzine i održivosti.

## Verzija 0.6.1
* Dodata podrška za PDF datoteke zaštićene lozinkom!
* Dodata veoma osnovna funkcija prelaska na prethodnu ili narednu poziciju. Ako pritisnete Enter na interni link i ovo pomeri vaš kursor, ova pozicija će sada biti zapamćena, i možete se vratiti na nju prečicama Alt+strelica levo/desno.
* Dodata lista elemenata! Trenutno prikazuje samo stablo svih naslova u vašem dokumentu ili listu linkova, ali je njeno proširivanje planirano u budućnosti.
* Dodata opcija za podrazumevano pokretanje Paperbacka u maksimizovanom režimu.
* Ispravljeni linkovi koji nisu ispravno radili u nekim EPUB dokumentima.
* Ispravljeno obrađivanje EPUB sadržaja koji sadrže relativne putanje.
* Ispravljeno prikazivanje naslova ili autora u nekim EPUB dokumentima.
* Ispravljeni naslovi nekih EPUB poglavlja koji se nisu ispravno prikazivali u dijalogu sa sadržajem.
* Ispravljena nemogućnost korišćenja razmaka za aktiviranje tastera u redu ili otkaži u dijalogu sadržaja.
* Poboljšano obrađivanje naslova u Word dokumentima.
* Sada ćete dobiti govorne povratne informacije ako je lista nedavnih dokumenata prazna kada pokušate da otvorite dijalog.

## Verzija 0.6.0
* Nova opcija za prikazivanje menija navigacije u mnogo kompaktnijoj formi je dodata u dijalog sa podešavanjima, podrazumevano je omogućena.
* Dodata opcija za kružnu navigaciju kroz strukturalne elemente.
* Dodata opcija u meni sa alatima za otvaranje izvornog foldera trenutno fokusiranog dokumenta.
* Dodat izuzetno jednostavan, ali vrlo efikasan sistem ažuriranja.
* Dodata osnovna funkcija tajmera pre spavanja, kojoj se može pristupiti prečicom Ctrl+Shift+S.
* Dodata podrška za obradu FB2 digitalnih knjiga!
* Dodata podrška za obradu OpenDocument prezentacija!
* Dodata podrška za obradu OpenDocument tekstualnih datoteka!
* Knjižne oznake sada mogu da označe ceo red, ili samo neki određen tekst. Ako nemate izabran tekst kada dodajete knjižnu oznaku, ponašanje je isto kao pre verzije 0.6, i označiće ceo red. Međutim, ako izaberete neki tekst, samo taj tekst će biti dodat kao knjižna oznaka.
* Knjižne oznake sada mogu da imaju priložene tekstualne napomene! Krećite se kroz knjižne oznake koje sadrže napomene prečicama N i Shift+N, ili otvorite dijalog sa svim knjižnim oznakama, samo sa napomenama, ili samo bez napomena sa određenim prečicama.
* Knjižne oznake u dijalogu sa knjižnim oznakama više neće imati dosadan „Knjižna oznaka x“ prefiks.
* EPUB knjige koje sadrže HTML sadržaj za obrađivanje kao XML će sada ispravno biti obrađene.
* Ispravljeno učitavanje velikih Markdown dokumenata.
* Ispravljeno pritiskanje razmaka u stablu sadržaja koje je aktiviralo dugme OK.
* Ispravljena obrada praznih razmaka na početku pre tagova u HTML i XHTML dokumentima.
* Ispravljeno fokusiranje tekstualne kontrole koje se nekada nije događalo nakon što se vratite u prozor Paperbacka.
* Ispravljeno tekstualno polje u dijalogu za prelazak na procenat koje nije ažuriralo vrednost klizača.
* Ispravljena obrada prilagođenih HTML ID-ova u Markdown dokumentima.
* HTML u Markdown blokovima koda će se sada ispravno obraditi.
* Ako učitavate knjigu parametrom iz komandne linije dok je postojeća kopija Paperbacka pokrenuta, više nećete dobiti grešku ako učitavanje vašeg dokumenta traje duže od 5 sekundi.
* Ako je Paperback pokrenut kao administrator, podešavanja će se sada ispravno učitati i sačuvati.
* Sada je moguće obrisati knjižnu oznaku direktno iz dijaloga sa knjižnim oznakama.
* Sada je moguć uvoz i izvoz vaših knjižnih oznaka i pozicije čitanja za određeni dokument. Napravljena datoteka će biti imenovana po imenu datoteke sa .paperback ekstenzijom. Ako ovakva datoteka postoji u istom folderu kao i datoteka koju čitate, automatski će biti učitana. U suprotnom, možete ručno da ih uvezete korišćenjem stavke u meniju sa alatima.
* Linkovi u dokumentima su sada u potpunosti podržani! Koristite K i Shift+K da se krećete napred i nazad kroz njih, i pritisnite Enter da ga otvorite ili aktivirate.
* Puno internog refaktorisanja, što aplikaciju čini bržom i veličinu datoteke manjom.
* Markdown sadržaj se sada unapred obrađuje kako bi bio u skladu sa standardom CommonMark pre obrade.
* Kretanje kroz liste i njihove stavke je sada u potpunosti podržano! Koristite L i Shift+L da se krećete po listama, a I i Shift+I da se krećete po stavkama liste.
* Delete na numeričkoj tastaturi sada radi za uklanjanje dokumenata sa trake sa karticama uz standardni Delete.
* Paperback se sada može opciono minimizovati u vašu sistemsku traku! Ova opcija je podrazumevano isključena, ali će njeno uključivanje učiniti da opcija za minimizovanje u sistemskom meniju stavi Paperback u sistemsku traku, nakon čega se može vratiti klikom na ikonicu koja se pojavila.
* Paperback se sada u potpunosti može prevesti! Lista podržanih jezika je trenutno prilično mala, ali stalno raste!
* Paperback sada ima zvaničan websajt, na [paperback.dev](https://paperback.dev)!
* PPTX dokumenti će sada prikazati osnovni sadržaj, koji sadrži sve slajdove.
* Cela putanja do otvorenog dokumenta će se sada prikazati u dijalogu sa informacijama o dokumentu.
* Instalacija sada uključuje opciju za prikazivanje dokumentacije u vašem pretraživaču nakon instalacije.
* Lista nedavnih dokumenata je značajno proširena! Umesto da vam prikaže poslednjih 10 dokumenata koje ste otvorili, prikazaće vam prilagođeni broj, a ostatku dokumenata koji ste ikada otvorili se može pristupiti kroz manji dijalog.
* Razna manja poboljšanja u celokupnoj obradi, koja uključuju stavljanje praznog reda između slajdova u PPTX prezentacijama, ispravljanje obrade novih redova u pasusima Word dokumenata, i dodavanje znakova nabrajanja za stavke liste.

## Verzija 0.5.0
* Dodata podrška za Microsoft Word dokumente!
* Dodata podrška za PowerPoint prezentacije!
* Ispravljene određene stavke menija koje nisu bile onemogućene kada nema otvorenih dokumenata.
* Ispravljena orijentacija klizača za prelazak na procenat.
* Ispravljen sadržaj u EPUB knjigama sa URL-kodiranim putanjama datoteka ili ID-ovima fragmenata.
* Ispravljeno uklanjanje praznih razmaka iz XHTML naslova na čudne načine.
* Ispravljena obrada praznih razmaka u nizanim pre tagovima u HTML dokumentima.
* HTML i Markdown dokumenti sada podržavaju funkciju sadržaja! Kada učitate HTML/Markdown dokument, Paperback će izgraditi svoj sadržaj na osnovu strukture naslova vašeg dokumenta, i prikazaće vam ovaj sadržaj u dijalogu koji se otvara prečicom Ctrl+T.
* HTML dokumenti će sada imati naslov koji je podešen u title tagu, ako postoji. U suprotnom, nastaviće da koriste ime datoteke bez ekstenzije.
* Prelazak sa biblioteke UniversalSpeech na korišćenje žive regije za prijavljivanje govora. Ovo znači da DLL datoteke čitača ekrana više ne dolaze uz program, a dodatni čitači ekrana će biti podržani, kao što je Microsoft Narrator.
* Promenjene Zip biblioteke kako bi se dozvolilo otvaranje većeg obima EPUB knjiga.
* Dijalog koji vas pita da li želite da otvorite vaš dokument kao običan tekst je u potpunosti redizajniran, i sada vam dozvoljava da otvorite vaš dokument kao običan tekst, HTML, ili Markdown.
* Dijalog za prelazak na procenat sada sadrži tekstualno polje koje vam dozvoljava da ručno upišete procenat na koji želite da skočite.
* HTML obrađivač će sada prepoznati dd, dt i dl kao elemente liste.
* Sadržaj u EPUB knjigama će ponovo biti precizno očuvan.
* Unikodni neprekidan razmak se sada uzima u obzir kada se uklanjaju prazni redovi.
* Više nećete biti upitani kako želite da otvorite datoteku koja nije prepoznata svaki put kada je učitate, već samo prvi put.

## Verzija 0.4.1
* Dodata opciona ikonica u start meniju tokom instalacije.
* Sadržaj bi sada trebalo da bude jasniji u nekoliko slučajeva; na primer, ako imate podnaslov i naslov sa istim tekstom na istoj poziciji, videćete samo naslov.
* Ispravljen sadržaj u nekim CHM dokumentima.
* Ispravljen sadržaj u EPUB 3 knjigama koje u sebi sadrže apsolutne putanje.
* CHM dokumenti bi sada trebalo da prikažu svoj naslov onako kako je postavljen u metapodacima datoteke.

## Verzija 0.4.0
* Dodata podrška za CHM datoteke!
* Dodata podrška za knjižne oznake! Možete imati koliko god knjižnih oznaka želite kroz koliko god dokumenata želite. Možete se kretati napred i nazad kroz njih prečicama B i Shift+B, dodati novu prečicom Ctrl+Shift+B ili otvoriti dijalog za skakanje na određenu knjižnu oznaku prečicom Ctrl+B.
* Dodata instalacija uz prenosnu zip datoteku! Instalacija će instalirati Paperback u vaš Program Files direktorijum, i automatski pridružiti podržane datoteke.
* Tekstualne datoteke uz BOM bi trebalo da budu ispravno dekodirane, a BOM se takođe neće prikazivati na početku teksta.
* Dodato mnogo više informacija u statusnu traku. Sada će vam prikazati vaš trenutni red, znak i procenat čitanja.
* HTML komentari, kao i sadržaj script i style tagova se više neće prikazivati u tekstu.
* Ako prosledite relativnu putanju Paperbacku putem komandne linije, biće ispravno obrađena.
* Kretanje kroz procenat se sada obrađuje sopstvenim dijalogom sa klizačem, kojem se može pristupiti prečicom Ctrl+Shift+G.
* Dokumenti bez poznatog naslova ili autora će sada uvek imati podrazumevane informacije.
* Logika čuvanja pozicije je sada mnogo pametnija i trebalo bi da piše na disk samo kada je apsolutno neophodno.
* Dokument na koji ste se fokusirali kada ste zatvorili Paperback se sada pamti kada se aplikacija restartuje.
* Unosi u dijalozima za prelazak u red ili prelazak na stranicu bi sada trebalo da se striktnije proveravaju.
* Ispravljena navigacija kroz sadržaj u EPUB 3 knjigama koje imaju relativne putanje u njihovim manifestima.

## Verzija 0.3.0
* Ispravljen sadržaj u EPUB knjigama sa URL-kodiranim manifestima.
* Ispravljena navigacija po naslovima u HTML dokumentima koji sadrže unikodne znakove sa više bajtova.
* Ispravljeno visoko opterećenje procesora u dokumentima sa dugim naslovima zbog pogoršanja u wxWidgets-u.
* Ispravljeno učitavanje UTF-8 tekstualnih datoteka.
* Ispravljene nizane stavke sadržaja u EPUB knjigama koje su vaš kursor stavljale na pogrešnu poziciju.
* Ispravljeno rušenje nakon zatvaranja aplikacije u određenim slučajevima.
* Dodato izborno polje u dijalogu sa podešavanjima za omogućavanje ili onemogućavanje prelamanja reči!
* Sada je moguće donirati u svrhu razvoja Paperbacka, putem nove stavke menija za doniranje u meniju pomoći ili putem linka sponsor this project na dnu glavne stranice GitHub repozitorijuma.
* Markdown dokumenti će sada uvek imati naslov, a Paperback bi sada trebalo da može da učita praktično bilo koju Markdown datoteku.
* PDF dokumenti će sada uvek imati naslov, čak i kada metapodaci nedostaju.
* Promenjene PDF biblioteke na one koje koristi Chromium, što donosi znatno pouzdaniju obradu PDF datoteka.
* Sada možete imati samo jednu pokrenutu kopiju Paperbacka u datom trenutku. Pokretanje paperback.exe uz ime datoteke dok je već pokrenut će otvoriti taj dokument u već pokrenutoj kopiji.
* Sada možete da pritisnete delete na dokumentu u kontroli kartica da biste ga zatvorili.

## Verzija 0.2.1
* Dodat ukupan broj stranica u oznaci stranica u dijalogu za prelazak na stranicu.
* Dozvoljeno pritiskanje tastera Tab iz sadržaja dokumenta do liste vaših otvorenih dokumenata.
* Ispravljene prečice za kretanje po naslovima koje su ponekad otvarale nedavne dokumente ako ste ih imali dovoljno.
* Paperback će sada ukloniti bespotrebne meke crtice iz teksta.
* Ispravljena navigacija po naslovima koja vas je ponekad prebacivala na pogrešan znak.

## Verzija 0.2.0
* Dodata podrška za Markdown dokumente!
* Dodata podrška za PDF dokumente, uključujući mogućnost kretanja po stranicama!
* Dodate prečice za kretanje po naslovima u HTML sadržaju, uključujući EPUB knjige i Markdown dokumente. Ove prečice su dizajnirane tako da rade slično prečicama čitača ekrana.
* Ispravljeno učitavanje EPUB-ova sa URL-kodiranim imenima datoteka u njihovim manifestima.
* Ispravljeno učitavanje EPUB 3 knjiga sa umetnutim XHTML-om u njima.
* Poruka se sada izgovara ako dokument ne podržava sadržaj ili odeljke, umesto da stavke menija budu onemogućene.
* Dodat meni nedavnih dokumenata! Trenutno čuva vaših poslednjih 10 dokumenata, a pritiskanje Enter na nekom od njih će ga otvoriti za čitanje.
* Potpuno redizajniran dijalog pretrage, sada je puno jednostavniji za korišćenje, a takođe sadrži i istoriju vaših poslednjih 25 pretraga i podršku za regularne izraze!
* Prethodno otvoreni dokumenti se sada pamte nakon restartovanja aplikacije. Ovo se može podesiti kroz novu stavku za podešavanja u meniju sa alatima.
* Dodata prečica Shift+F1 za otvaranje dokumentacije direktno u samom Paperbacku.

## Verzija 0.1.0
* Prva verzija.
