# Paperback - verzija 1.3

## Uvod

Paperback je čitač digitalnih knjiga, dokumenata i zvučnih knjiga. EPUB, PDF, Word i mnoge druge datoteke otvaraju se jedne pored drugih na karticama, a kroz sve njih se krećete, pretražujete ih i dodajete im knjižne oznake istim komandama. Može i da vam pročita bilo koju od njih naglas.

Paperback u potpunosti radi sa čitačima ekrana, ali nije namenjen isključivo slepim čitaocima: možete da izaberete font, veličinu, boje i razmake koji vam odgovaraju.

## Sistemski zahtevi

Paperback radi na Windowsu 10 i novijim verzijama, macOS-u 15 i novijim verzijama i na većini Linux sistema. Na iPhoneu i iPadu zahteva iOS 17 ili noviji, a na Androidu Android 7 ili noviji. Aplikacije za telefone su na App Storeu i Google Playu.

## Funkcije

* Ne zahteva da ništa drugo bude instalirano kako biste počeli da čitate.
* Velike knjige se otvaraju za tren, čak i na starom računaru.
* Na karticama drži otvoreno onoliko dokumenata koliko želite.
* Čuva vašu tačnu poziciju čitanja u svakom dokumentu koji otvorite.
* Opciono pamti koje ste dokumente imali otvorene kada ste zatvorili program i vraća ih pri sledećem pokretanju.
* Uključuje funkcije navigacije slične onima u režimu pregledanja web stranica mnogih čitača ekrana, koje vam omogućavaju da se lako i brzo krećete kroz dokumente.
* Uključuje obiman dijalog pretrage, sa funkcijama kao što su istorija i podrška za regularne izraze.
* Može se pokretati kao potpuno prenosni program, ili se instalirati uz automatsko pridruživanje vrsta datoteka.
* Otvara više od dvadeset formata, navedenih u odeljku „Trenutno podržane vrste datoteka“.
* Čita bilo koji dokument naglas glasom koji izaberete, onoliko brzo ili sporo koliko želite.
* Reprodukuje zvučne knjige, uz promenljivu brzinu i knjižne oznake koje pamte tačno vreme.
* Čita skenirane PDF stranice uz optičko prepoznavanje znakova ugrađeno u Windows i macOS, ili uz Tesseract na Linuxu.
* Skenira papirne dokumente sa skenera sa ravnom platformom ili ulagačem dokumenata, naglas izgovarajući svaki korak, i čita ih uz optičko prepoznavanje znakova.
* Knjižne oznake i napomene, kako biste mogli da označite svoje mesto i vratite se na njega.
* Svaka tasterska prečica se može promeniti.
* Otvara dokumente direktno sa http i https linkova i ponovo ih preuzima kada ih ponovo otvorite ili pritisnete `F5`, čuvajući vašu poziciju čitanja i knjižne oznake. Kada vraća dokumente koje ste imali otvorene, ponovo preuzima one sa linkova koji su imali 2 MB ili manje.
* Dolazi uz `pb`, alatku komandne linije koja pretvara bilo koji podržan dokument u HTML, Markdown ili običan tekst. Prihvata onoliko dokumenata koliko joj date, sama proširuje `*.pdf` i slično kako bi ista komandna linija radila i na Windowsu, i može da upiše po jednu datoteku za svaki dokument u folder, pretvarajući nekoliko njih odjednom (`--jobs` određuje koliko). Takođe može da pročita listu dokumenata iz datoteke ili iz stdin uz `--files-from` i da pretvara dokumente direktno sa http i https linkova.
* Pretvara dokumente pomoću usluge Scribe for Documents, usluge pristupačnosti kompanije Pneuma Solutions, na Windowsu i macOS-u, i čita rezultat dok pristiže.

## Kompatibilnost sa čitačima ekrana

Paperback dobro radi sa svim poznatim čitačima ekrana. Postoje, međutim, dva poznata problema za korisnike JAWS-a.

### JAWS i Brajevi redovi

Ako koristite JAWS sa Brajevim redom, možda ćete primetiti da su dugi pasusi odsečeni kada se krećete napred navigacionim tasterima na Brajevom redu. Ovo takođe utiče na komandu za čitanje trenutnog pasusa. Ovo je greška u načinu na koji JAWS obrađuje tekstualnu kontrolu RICHEDIT50W, a ne nešto u samom Paperbacku, a na ispravku ove greške se dugo čekalo, ako se u obzir uzme entuzijazam kompanije Vispero za odgovaranje na greške u programima otvorenog koda.

Način da se ova greška zaobiđe je, nakon nekoliko meseci čekanja, konačno pronađen u JAWS grupi za diskusiju, a to je uređivanje datoteke `paperback.jcf` i podešavanje opcije „Braille Presentation and Panning“ na „Always use DOM if available“. Takođe treba omogućiti opciju „Pan Text by Paragraph“, jer će u suprotnom vaš Brajev red ostati na aktivnom pasusu umesto da se kreće napred. Uz oba podešavanja, kretanje bi trebalo ispravno da radi.

### JAWS i Paperbackove poruke

Paperback izgovara poruke poput „Nema stranica.“ ili „Ovaj dokument nema zvuk.“ kao obaveštenja pristupačnosti, što omogućava čitaču ekrana da ih izgovori preko onoga što trenutno govori. JAWS reaguje na njih samo kada je opcija „Enable accessible notification events“ uključena za aplikaciju, a na nekim računarima to nije slučaj.

Ako JAWS ne izgovara ništa kada pritisnete taster koji bi trebalo nešto da prijavi, otvorite Settings Center dok je Paperback u fokusu (`Insert+6`), pretražite „notification“ i označite „Enable accessible notification events“. Ovo upisuje podešavanje u `paperback.jcf`, tako da se primenjuje samo na Paperback.

## Trenutno podržane vrste datoteka

Paperback podržava sledeće formate i ekstenzije:

* BARD Brajeve knjige Nacionalne bibliotečke službe (NLS), koje se čitaju kao jedna knjiga od svih svojih tomova, obrnuto prevedene u običan tekst Brajevim kodom koji navodi njihov paket (`.zip` koji BARD preuzima, ili njegov `.bopf` nakon raspakivanja)
* Braille Ready Files i Portable Embosser Format knjige, obrnuto prevedene u običan tekst Brajevom tabelom koju izaberete (`.brf`, `.pef`)
* Japanske Brajeve datoteke programa BES i uređivača koji pišu taj format, obrnuto prevedene u kana pismo japanskim Brajevim prevodiocem projekta [MOMO](https://github.com/ji6czd/momo) (`.bes`, `.bet`). Kandži znaci se ne mogu vratiti, jer se pri prevođenju teksta na Brajevo pismo čuva samo njegov izgovor. Redovi koje je prepisivač označio kao naslove su takođe naslovi u Paperbacku i čine sadržaj.
* Arhive stripova (`.cbz`, `.cbr`)
* CHM datoteke pomoći (`.chm`)
* DAISY knjige (`.opf`, `.zip`)
* eBraille knjige, koje se čitaju u običnom tekstu kada ga sadrže, a u suprotnom se obrnuto prevode Brajevim kodom koji navode (`.ebrl`, ili `.opf` knjige koja nije zipovana)
* EPUB knjige (`.epub`, ili `.opf` knjige koja nije zipovana)
* FB2 digitalne knjige (`.fb2`)
* GNU Info priručnici (`.info`, gzipovani ili ne, kao i podeljeni priručnici otvoreni iz bilo kog svog dela)
* HTML dokumenti (`.htm`, `.html`, `.shtml`, `.xhtml`)
* Man stranice (manual pages), i `man` i BSD `mdoc` (`.1` do `.9`, `.man`, `.roff` i gzipovani oblici svake od njih)
* Markdown dokumenti (`.md`, `.markdown`, `.mdx`, `.mdown`, `.mdwn`, `.mkd`, `.mkdn`, `.mkdown`, `.ronn`)
* Microsoft Word dokumenti (`.docx`, `.docm`, `.doc`)
* M4B zvučne knjige (`.m4b`)
* MOBI/Kindle knjige (`.mobi`, `.azw`, `.azw3`)
* MP3 zvučne knjige (`.mp3`)
* OpenDocument prezentacije (`.odp`, `.fodp`)
* OpenDocument tekstualne datoteke (`.odt`, `.fodt`)
* OS/2 datoteke pomoći i knjige, sa svojim slikama (`.inf`, `.hlp`)
* PDF dokumenti (`.pdf`)
* Qt datoteke pomoći, dokumentacija koju čitaju Qt Assistant i Qt Creator, kao što je dokumentacija samog Qt-a i CMake-a (`.qch`)
* QRead knjige, kopije koje je QRead sačuvao za svaku knjigu koju je otvorio (`.qrd`)
* PowerPoint prezentacije (`.pptx`, `.pptm`, `.ppt`)
* RAR arhive sa knjigama, koje se otvaraju kao i zip arhive, uz listu za izbor kada sadrže više knjiga (`.rar`)
* reStructuredText dokumenti (`.rst`, `.rest`)
* RTF dokumenti (`.rtf`)
* Windows Write dokumenti (`.wri`)
* WinHelp datoteke (`.hlp`)
* XPS i OpenXPS dokumenti (`.xps`, `.oxps`)
* Datoteke običnog teksta i dnevnici (`.txt`, `.log`)

## Skeniranje dokumenata

„Datoteka > Skeniraj dokument...“ skenira papir vašim skenerom i otvara ga kao dokument koji možete da čitate, pretražujete i izvozite. Paperback koristi sistemsku podršku za skeniranje: Windows Image Acquisition na Windowsu, Image Capture na macOS-u i SANE na Linuxu. Mrežni skeneri koji rade sa sistemskom aplikacijom za skeniranje rade i ovde, bez dodatnih upravljačkih programa. Prozor skenera se nikada ne pojavljuje: Paperback umesto toga izgovara svaki korak.

### Izbor skenera

Prvi put Paperback traži skenere, što može potrajati nekoliko sekundi, i prikazuje ih u listi. Nakon toga koristi skener koji ste poslednji put koristili, tako da je skeniranje jedna stavka menija i jedan pritisak tastera Enter. Da biste koristili drugi skener, izaberite „Pronađi druge skenere...“ u dijalogu „Skeniraj dokument“.

U dijalogu „Skeniraj dokument“ birate:

* Izvor: „Ravna platforma“ (staklo), „Ulagač dokumenata, jedna strana“ ili „Ulagač dokumenata, obe strane“. Prikazuju se samo izvori koje vaš skener ima.
* Boja: „Sive nijanse“, podrazumevano, ili „Boja“. Optičko prepoznavanje znakova čita sive nijanse jednako dobro kao boju, a stranice u sivim nijansama zauzimaju tri puta manje prostora.
* Rezolucija: podrazumevano 300 DPI, rezolucija na kojoj optičko prepoznavanje znakova najbolje radi. Ne nudi svaki skener svaku rezoluciju; ako vaš ne nudi, Paperback će vam to reći.
* „Preskoči prazne stranice“, za ulagač dokumenata. Isključeno je dok ga ne uključite. Pogledajte ispod.

Paperback pamti ova podešavanja posebno za svaki skener.

### Skeniranje sa ravne platforme

Stavite stranicu licem nadole na staklo i izaberite „Skeniraj“. Paperback je skenira, čita je uz optičko prepoznavanje znakova, otvara dokument i izgovara broj stranice i koliko je reči pronašao, na primer „Stranica 1: 245 reči.“ Za jezike koji se pišu bez razmaka između reči, kao što su kineski, japanski ili tajlandski, umesto toga broji znakove. Zatim stavite narednu stranicu na staklo i pritisnite Enter da je skenirate, ili pritisnite Escape da završite. Kada završite, prebacujete se u dokument, na prvu stranicu.

### Skeniranje iz ulagača dokumenata

Stavite stranice u ulagač i izaberite „Skeniraj“. Paperback ih sve skenira, izgovara prvu stranicu kada se njen tekst pročita, a zatim na svakih nekoliko sekundi izgovara koliko stranica ima do sada, kako govor ne bi zaostajao za ulagačem. Svaka stranica se zadržava; za stranicu na kojoj nema ničega napominje se da izgleda prazno, jer je možda okrenuta pogrešnom stranom. Kada se ulagač isprazni, Paperback izgovara koliko je stranica skenirao, a zatim sve što je primetio o pojedinim stranicama (okrenute, prazne, neporavnate). Da biste skenirali još stranica u isti dokument, stavite ih u ulagač i pritisnite Enter; pritisnite Escape da završite. Ako pritisnete Escape dok ulagač još skenira, Paperback pita pre nego što ga zaustavi.

„Ulagač dokumenata, obe strane“ skenira prednju i zadnju stranu svakog lista i zadržava obe.

Ako označite „Preskoči prazne stranice“, Paperback izostavlja prazne stranice, odnosno strane, tako da gomila odštampana samo sa jedne strane daje samo odštampane stranice, a uz obe strane, bez obzira na to kako ste je okrenuli. Stranica se smatra praznom ako na njoj nema mastila, ili ako je jedino mastilo na njoj ono koje se providi sa druge strane tankog papira. Stranica sa mastilom koje optičko prepoznavanje znakova ne može da pročita, kao što je fotografija, rukopis, tabela sa brojevima ili jezik za koji optičko prepoznavanje znakova nije podešeno, zadržava se, uz napomenu da tekst nije pronađen. Ova opcija je podrazumevano isključena, jer bi stranica sa samo bledim potpisom mogla da izgleda prazno. Kada je uključena, Paperback na kraju daje rezime, na primer „5 listova, 7 stranica, 3 prazne strane preskočene.“ Ako nekoliko uzastopnih stranica ima mastilo, ali nema čitljiv tekst, Paperback napominje da jezik optičkog prepoznavanja znakova možda ne odgovara dokumentu.

Dokument se otvara nakon što se pročita prva stranica, a naredne stranice se pojavljuju u njemu kako se čitaju, tako da možete da pregledate ono što je već tu dok se ostale skeniraju. Dok je prozor „Skeniranje“ otvoren, dokument se ažurira otprilike svake sekunde; nakon što ga zatvorite, stranice koje se još čitaju dodaju se tek kada sve budu gotove, kako se tekst ispod kursora ne bi menjao dok čitate, a Paperback tada izgovara konačan broj stranica. Do tada ne možete da sačuvate ili zatvorite sken, a izlaz iz programa prvo traži potvrdu, jer bi poslednje stranice bile izgubljene.

Ako stranica ne može da se sačuva, na primer zato što je disk pun, Paperback zaustavlja skeniranje i obaveštava vas o tome; stranice pre nje su bezbedne.

### Kada stranici treba posvetiti pažnju

Paperback vam jednostavnim rečima govori kada nešto na stranici izgleda pogrešno:

* Stranica okrenuta naopako ili bočno automatski se okreće kako treba, a Paperback to kratko izgovara, na primer „Stranica 3 je bila okrenuta naopako; ispravljeno.“ Ne morate ništa da uradite.
* Prazna stranica je obično stranica okrenuta pogrešnom stranom. Na ravnoj platformi Paperback se zaustavlja i pita: okrenite stranicu i izaberite „Skeniraj ponovo“, ili izaberite „Preskoči“ da je izostavite. Iz ulagača dokumenata, prazna stranica se zadržava i izgovara se da izgleda prazno, osim ako je uključeno „Preskoči prazne stranice“, kada se izostavlja i broji.
* Vrlo malo teksta, ili tekst koji dodiruje ivicu skena, može da znači da stranica nije poravnata. Paperback vam to govori, ali se ne zaustavlja: na ravnoj platformi se pored dugmeta „Skeniraj narednu stranicu“ pojavljuje dugme „Skeniraj ponovo“. Ispravite stranicu i izaberite „Skeniraj ponovo“ da je ponovo skenirate na njenom mestu, ili samo pritisnite Enter da pređete na narednu stranicu. Iz ulagača dokumenata Paperback vam govori o kojoj se stranici radilo.

### Čuvanje skena

Nov sken je nedovršen posao, koji se čuva u folderu `scans` u folderu sa Paperbackovim podešavanjima dok ga ne sačuvate. Da biste ga zadržali, izaberite „Datoteka > Sačuvaj sken kao...“ i izaberite gde će biti sačuvan. Čuva se kao arhiva stripa (`.cbz`) sa slikama stranica, koju otvaraju Paperback i drugi čitači stripova. Tekst koji je Paperback pročitao čuva se u arhivi, pored svake stranice, tako da ponovno otvaranje, čak i na drugom računaru, ne pokreće ponovo optičko prepoznavanje znakova; drugi čitači stripova ga jednostavno zanemaruju. Nakon čuvanja, u Paperbacku je otvorena sačuvana kopija.

Da biste poslali ili odštampali sken, izaberite drugu vrstu datoteke u dijalogu „Sačuvaj sken kao“:

* „JPEG slike“ (`.jpg`) čuva svaku stranicu kao zasebnu sliku. Jedna stranica se čuva pod imenom koje upišete, a kada ih ima više, svaka dobija svoj broj iza imena, na primer `Račun 1.jpg` i `Račun 2.jpg`.
* „PDF dokumenti“ (`.pdf`) čuva sve stranice zajedno u jednoj datoteci, svaku u veličini koju ima na papiru.

Oba formata sadrže samo slike stranica, a ne tekst koji je Paperback pročitao, tako da sken ostaje otvoren i i dalje se vodi kao nesačuvan. Ako sken sačuvate u jednom od ovih formata kada vas Paperback, pri zatvaranju skena koji nije sačuvan, pita da li želite da ga sačuvate, Paperback zatvara sken i briše ga čim se datoteka sačuva.

Kada zatvorite sken koji niste sačuvali, Paperback pita da li želite prvo da ga sačuvate. Ako izaberete „Ne čuvaj“, sken se briše.

Paperback nikada ne briše sken ako niste izabrali da ga obrišete. Sken koji je još otvoren kada izađete iz programa vraća se sledeći put ako je Paperback podešen da ponovo otvara vaše dokumente. U suprotnom, ili ako sken nije ponovo otvoren, Paperback vam pri pokretanju govori koliko je skenova koji nisu sačuvani pronašao od prošlog puta i nudi da ih otvori: izaberite „Otvori“, „Obriši...“ (što traži potvrdu) ili „Zadrži za kasnije“ kako biste ponovo bili upitani sledeći put. Ako se Paperback neočekivano zatvorio dok je dodavao stranicu, sken se popravlja pri sledećem pokretanju: svaka stranica koja je bila potpuna se zadržava, a Paperback vas o tome obaveštava.

Da biste sačuvali samo tekst, koristite „Datoteka > Izvezi kao običan tekst...“ ili „Izvezi kao Markdown...“. Da biste ponovo pročitali stranicu, koristite „Prepoznaj trenutnu stranicu“ (`Ctrl+Shift+R`).

Na Linuxu je za skeniranje potreban SANE: instalirajte `sane-utils`, i `sane-airscan` za mrežne skenere, iz vašeg upravljača paketima. Ako SANE nije instaliran, Paperback će vam to reći.

## Tasterske prečice

Paperback je dizajniran prvenstveno za korišćenje putem tastature. Ovo su trenutne prečice.

Prečice ispod su za Windows. Kada se macOS razlikuje, odgovarajuća prečica je navedena u zagradama — uglavnom zato što su Ctrl+G, Ctrl+W i Alt+Levo/Desno na toj platformi već zauzete drugim konvencijama sistema ili aplikacija.

Prečice sa interpunkcijskim znakovima nose imena tastera na američkoj tastaturi. Na drugom rasporedu tastature pritisnite taster na istom mestu, bez obzira na to šta na njemu piše: na srpskoj latiničnoj tastaturi taster na kom piše `č` radi kao `;`, a taster na kom piše `ć` kao `'`, tako da `Ctrl+'` znači Ctrl i taster `ć`. Meniji i dalje prikazuju američka imena. Na macOS-u meniji umesto toga prikazuju tastere koje koristi vaš raspored.

### Meni „Datoteka“

* `Ctrl+O`: otvori dokument.
* `Ctrl+L` (macOS: `Cmd+Option+O`): otvori dokument sa web linka.
* „Skeniraj dokument...“ i „Sačuvaj sken kao...“ nemaju sopstvene prečice; možete im ih dodeliti u dijalogu „Prilagodi tasterske prečice“.
* `Ctrl+F4` (macOS: `Cmd+W`): zatvori trenutni dokument.
* `Ctrl+Shift+F4` (macOS: `Cmd+Shift+W`): zatvori sve otvorene dokumente.
* `Ctrl+Shift+T`: ponovo otvori poslednji zatvoreni dokument.
* `Ctrl+R`: prikaži dijalog „Svi dokumenti“ (iz nedavnih dokumenata).
* `Ctrl+Shift+C`: otvori folder u kom se dokument nalazi.
* `Ctrl+Shift+E`: izvezi podatke o dokumentu (`.paperback`).
* `Ctrl+Alt+E`: izvezi knjižne oznake i napomene kao čitljivu tekstualnu ili HTML datoteku.
* `Ctrl+Shift+I`: uvezi podatke o dokumentu (`.paperback`).
* `Ctrl+E`: izvezi trenutni dokument kao običan tekst.
* `Ctrl+Q`: izlaz (samo na Windowsu; na macOS-u se ovo nalazi u meniju aplikacije).

### Meni „Uredi“

* `Ctrl+F`: prikaži dijalog „Pronađi“.
* `F3` (macOS: `Cmd+G`): pronađi naredno.
* `Shift+F3` (macOS: `Cmd+Shift+G`): pronađi prethodno.
* `Alt+F9` (macOS: `Cmd+F9`): označi početak izbora, kako bi sve od ovog mesta do mesta do kog stignete moglo odjednom da se kopira.
* `Alt+F10` (macOS: `Cmd+F10`): kopiraj sve od označenog početka izbora do trenutne pozicije.
* `Alt+Shift+F9` (macOS: `Cmd+Shift+F9`): skoči nazad na označeni početak izbora, ostavljajući oznaku na mestu.

### Meni „Prikaz“

* `F5`: ponovo učitaj trenutni dokument sa diska, ili ga ponovo preuzmi ako je otvoren sa linka. Radi bez obzira na to da li je opcija „Automatski ponovo učitaj promenjene dokumente“ uključena u podešavanjima.
* `Ctrl+Alt+W`: uključi ili isključi prelamanje reči.
* `F11` (macOS: `Control+Cmd+F`, to jest Control+Command+F): uključi ili isključi režim celog ekrana.
* `Ctrl+Shift+V`: otvori trenutni sadržaj u Web prikazu.
* `Ctrl+U`: prikaži izvor dokumenta u novoj kartici.

### Meni „Kretanje“

* `Ctrl+T`: prikaži sadržaj.
* `F7`: prikaži listu elemenata.
* `Ctrl+G` (macOS: `Cmd+L`): pređi u red.
* `Ctrl+Shift+G` (macOS: `Cmd+Shift+L`): pređi na procenat.
* `Ctrl+P`: pređi na stranicu (kada trenutni dokument ovo podržava).
* `=`: izgovori trenutni procenat čitanja i stranicu, na primer „15%, stranica 30“. Stranica se izostavlja u dokumentima koji nemaju brojeve stranica. U zvučnoj knjizi nakon toga sledi koliko ste odmakli i koliko knjiga traje, na primer „15%, 1:02:03 od 10:30:00“.
* `Alt+Levo` (macOS: `Cmd+[`): nazad u istoriji navigacije.
* `Alt+Desno` (macOS: `Cmd+]`): napred u istoriji navigacije.
* `[`: prethodni odeljak.
* `]`: naredni odeljak.
* `Shift+H`: prethodni naslov.
* `H`: naredni naslov.
* `Shift+1` do `Shift+6`: prethodni naslov na nivou 1–6.
* `1` do `6`: naredni naslov na nivou 1–6.
* `Shift+P`: prethodna stranica.
* `P`: naredna stranica.
* `Shift+K`: prethodni link.
* `K`: naredni link.
* `Shift+G`: prethodna slika.
* `G`: naredna slika.
* `Shift+F`: prethodna figura.
* `F`: naredna figura.
* `Shift+T`: prethodna tabela.
* `T`: naredna tabela.
* `Shift+M`: prethodna formula.
* `M`: naredna formula.
* `Shift+S`: prethodni razdvajač.
* `S`: naredni razdvajač.
* `Shift+L`: prethodna lista.
* `L`: naredna lista.
* `Shift+I`: prethodna stavka liste.
* `I`: naredna stavka liste.
* `Shift+,`: idi na početak trenutnog sadrživača (liste ili tabele).
* `,`: idi iza kraja trenutnog sadrživača (liste ili tabele).

### Meni „Knjižne oznake“

* `Ctrl+Shift+B`: dodaj ili ukloni knjižnu oznaku na poziciji izabranog teksta ili kursora.
* `Ctrl+Shift+N`: dodaj ili izmeni napomenu knjižne oznake na poziciji izabranog teksta ili kursora.
* `Shift+B`: prethodna knjižna oznaka.
* `B`: naredna knjižna oznaka.
* `Shift+N`: prethodna napomena.
* `N`: naredna napomena.
* `Ctrl+Shift+W` (macOS: `Control+Shift+W`, to jest fizički taster Control, a ne Cmd): prikaži tekst napomene na trenutnoj poziciji.
* `Ctrl+B`: skoči na sve knjižne oznake i napomene.
* `Ctrl+Alt+B`: skoči samo na knjižne oznake.
* `Ctrl+Alt+M`: skoči samo na napomene.
* `/`: postavi privremenu knjižnu oznaku.
* `\`: skoči na privremenu knjižnu oznaku.

### Meni „Zvuk“

* `Ctrl+razmak` (macOS: `Control+Space`, to jest fizički taster Control, jer Cmd+razmak otvara Spotlight): reprodukuj ili pauziraj zvučnu naraciju.
* `Ctrl+J`: pređi na vreme u snimku. Upišite ga kao `1:23:45`, `23:45` ili `45` sekundi, ili ispred stavite `+` ili `-` da se pomerite u odnosu na trenutnu poziciju, na primer `+5:00`. Dijalog prikazuje koliko ste odmakli i koliko knjiga traje.
* `Shift+=`: izgovori koliko ste odmakli u ovom poglavlju i koliko je od njega preostalo, na primer „Poglavlje 3, 4:10 od 12:00, 7:50 preostalo“. U knjizi bez snimljenog zvuka, izgovara procenat poglavlja i broj reči koje su u njemu preostale, na primer „Poglavlje 3, 42%, 1850 reči preostalo“.
* `'`: premotaj zvučnu naraciju napred.
* `;`: premotaj zvučnu naraciju nazad.
* `Shift+'`: povećaj korak premotavanja zvuka.
* `Shift+;`: smanji korak premotavanja zvuka.
* `Ctrl+Shift+.`: ubrzaj zvučnu naraciju.
* `Ctrl+Shift+,`: uspori zvučnu naraciju.
* `Ctrl+'`: pojačaj zvučnu naraciju.
* `Ctrl+;`: smanji jačinu zvučne naracije.

### Meni „Alati“

* `Ctrl+W` (macOS: `Control+W`, to jest fizički taster Control, a ne Cmd): prikaži broj reči u trenutnom dokumentu.
* `Ctrl+I`: prikaži informacije o dokumentu.
* `Ctrl+Shift+O`: prepoznaj opseg skeniranih PDF stranica uz optičko prepoznavanje znakova.
* `Ctrl+Shift+R`: prepoznaj stranicu PDF-a ili stripa na kojoj je kursor uz optičko prepoznavanje znakova, zamenjujući tekst koji ona već ima.
* `Ctrl+Shift+S`: pokreni ili zaustavi tajmer pre spavanja.
* `Ctrl+,`: otvori podešavanja (macOS: u meniju aplikacije).

### Meni „Pomoć“

* `Ctrl+F1`: prikaži dijalog sa informacijama o programu.
* `F1`: prikaži pomoć u podrazumevanom pretraživaču.
* `Shift+F1`: prikaži pomoć u Paperbacku.
* `Ctrl+Shift+U`: proveri da li postoje ažuriranja.
* `Ctrl+D`: otvori stranicu za doniranje u podrazumevanom pretraživaču.

### Dodatni tasteri pri prikazivanju dokumenta

* `Delete` ili `Delete` na numeričkoj tastaturi na kontroli kartica: zatvara izabranu karticu dokumenta.
* `Ctrl+1` do `Ctrl+9` (macOS: `Cmd+1` do `Cmd+9`) u tekstu dokumenta ili na kontroli kartica: prebacuju se na prvih devet otvorenih dokumenata, prema redosledu otvaranja.
* `Ctrl+Tab` i `Ctrl+Shift+Tab`: prelaze na naredni ili prethodni otvoreni dokument i kruže nazad kada dođete do bilo kog kraja.
* `Enter` ili `razmak` u tekstu dokumenta: prati link ili otvara prikaz tabele ili formule na poziciji kursora.
* `Enter` na skeniranoj PDF stranici: prepoznaje stranicu uz optičko prepoznavanje znakova.
* `Enter` na slici koja nije link: prikazuje tekst koji je prepoznat na slici, u prikazu koji `Escape` zatvara. Slika ostaje onakva kakva je bila, a tekst dokumenta se ne menja.
* `Shift+F10` ili taster za meni (aplikacioni taster) u tekstu dokumenta: otvara kontekstni meni. Na slici u PDF-u, EPUB-u, HTML-u, Markdownu, CHM-u, FB2-u ili stripu, takođe nudi čuvanje slike u datoteku, a na Windowsu i macOS-u i čitanje teksta na njoj, što je način da pročitate sliku koja je ujedno i link.

## Ažuriranja

Paperback pri pokretanju proverava da li postoje ažuriranja, osim ako to ne isključite na kartici „Opšta“ u podešavanjima. Ako odbijete ažuriranje, Paperback vas pri pokretanju ponovo pita tek kada prođe 12 sati. Na istoj kartici to možete da promenite na 1 sat ili 1 dan, ili da podesite da vas pita već pri narednom pokretanju. Stavka „Proveri da li postoje ažuriranja“ u meniju „Pomoć“ uvek odmah proverava.

## Scribe for Documents

Scribe for Documents je onlajn usluga kompanije Pneuma Solutions za pravljenje pristupačnih dokumenata: čita skenirane stranice i opisuje slike. Na Windowsu i macOS-u, Paperback može da joj pošalje dokument i pročita ono što se vrati. Potreban vam je Scribe nalog, a pretvaranje koristi jednu od vaših Scribe stranica za svaku stranicu dokumenta.

* **Prijavljivanje:** na Scribe kartici u podešavanjima, „Prijavi se...“ otvara vaš pretraživač. Prijavite se tamo, a zatim se vratite u Paperback. Kartica tada prikazuje vaš nalog i koliko vam je stranica preostalo, a „Upravljaj nalogom...“ otvara vaš nalog na Scribe web sajtu. Paperback čuva prijavu u Upravljaču akreditivima (Credential Manager) na Windowsu i u Keychainu na macOS-u, a „Odjavi se“ je briše.
* **Podrazumevana podešavanja pretvaranja:** Scribe kartica takođe podešava podrazumevane vrednosti vašeg naloga za nova pretvaranja: jezik i dijalekat, glas, njegov pol i brzinu govora, kao i Brajevu tabelu i broj Brajevih ćelija po redu. Scribe web sajt i aplikacije dele ove podrazumevane vrednosti. Čuvaju se kada izaberete „U redu“.
* **„Usluge > Scribe > Pretvori dokument...“** pretvara otvoreni dokument, ili neki drugi koji izaberete. Pre početka, Paperback izgovara koliko će stranica iskoristiti i koliko vam ih je preostalo. Ako nemate dovoljno, Scribe pretvara besplatan pregled prvih stranica. Pretvoreni dokument se popunjava kako Scribe šalje stranice, tako da možete da počnete sa čitanjem pre nego što se pretvaranje završi. Pretvaranje otvorenog dokumenta se pojavljuje u kartici tog dokumenta.
* **„Usluge > Scribe > Moji dokumenti...“** prikazuje dokumente na vašem Scribe nalogu, kako biste neki ponovo otvorili ili ga premestili u smeće. Scribe trajno briše dokument iz smeća nakon 7 dana.

Paperback ne čuva kopiju pretvaranja: ona ostaje na vašem Scribe nalogu.

## iOS i Android

iOS i Android aplikacije koriste isti obrađivač za čitanje kao i desktop, tako da otvaraju iste formate i pamte vaše mesto na isti način. Napravljene su tako da se koriste uz VoiceOver na iOS-u i TalkBack na Androidu.

### Otvaranje dokumenata

* Koristite dugme „Otvori knjigu“, ili otvorite dokument iz aplikacije Datoteke ili neke druge aplikacije i izaberite Paperback.
* Na iOS-u, kada nijedan dokument nije otvoren, dugme „Isprobaj primer knjige“ otvara ilustrovanu knjigu *Alice's Adventures in Wonderland* (na engleskom) koja dolazi uz aplikaciju. Čuva se u Paperbackovom folderu u aplikaciji Datoteke, pa je odatle možete obrisati.
* Na Androidu, umesto toga možete da uključite istraživač datoteka u aplikaciji u podešavanjima. Potrebna mu je dozvola za pristup svim datotekama, a velike datoteke otvara odmah umesto da ih prvo kopira.
* Dugo pritisnite dugme „Otvori knjigu“ da biste uvezli ili izvezli podatke o dokumentu (`.paperback`), iste datoteke koje koristi desktop aplikacija. Na iOS-u, dugi pritisak i radnje čitača ekrana na tom dugmetu otvaraju i „Nedavne dokumente“.

### Čitanje i slušanje

Obe aplikacije imaju dva načina za čitanje dokumenta. U tekstualnom režimu, tekst čitate svojim čitačem ekrana. U režimu čitanja naglas, Paperback vam čita tekst glasom koji izaberete u podešavanjima i nastavlja čitanje u pozadini i sa zaključanog ekrana. Na iOS-u se između njih prebacujete prekidačem „Slušaj“ / „Čitaj“ ispod kartica. Na Androidu se prebacujete iz menija „Još opcija“.

Zvučne knjige, kao što su DAISY, M4B i MP3 knjige, umesto toga reprodukuju svoje snimke.

U režimu čitanja naglas, ekran prikazuje koliko ste odmakli kroz knjigu. Na iOS-u je to klizač: prevlačite nagore ili nadole po njemu, ili ga povucite, da biste se kretali kroz knjigu za po jedan procenat, odnosno kroz snimak u zvučnoj knjizi, a ime poglavlja u kojem se nalazite prikazano je na vrhu ekrana. Na Androidu ga dodirnite da biste umesto toga videli poglavlje: njegovo ime, koliko ste odmakli kroz njega i koliko je reči u njemu preostalo, na primer „Poglavlje 3, 42%, 1.850 reči preostalo“. U zvučnoj knjizi prikazuje vreme, na primer „Poglavlje 3, 4:10 od 12:00, 7:50 preostalo“. Dodirnite ga ponovo da se vratite na celu knjigu.

### Traka čitanja

Traka na dnu ekrana sadrži, sleva nadesno:

* Jedinicu navigacije, kao što je pasus, naslov, stranica ili link. Prevucite nagore ili nadole na njoj da je promenite.
* Dugmad za prethodno, reprodukciju i naredno. Prethodno i naredno se kreću po jedinici navigacije.
* Brzinu govora. Prevucite nagore ili nadole na njoj da promenite koliko brzo Paperback čita.

Takođe možete da prevlačite nagore ili nadole na dugmetu za reprodukciju da se krećete po jedinici navigacije, bez traženja dugmadi za prethodno i naredno. Ako je to sve što koristite, podešavanje „Sakrij dugmad za prethodno i naredno“ ih sklanja sa puta vašem čitaču ekrana. Podešavanje „Prevlačenje nagore pomera napred“ određuje u kom smeru prevlačenje pomera.

### Knjižne oznake i napomene

Dugme za knjižnu oznaku na vrhu ekrana označava vaše mesto. Dodirnite ga da dodate knjižnu oznaku na pasus na kom se nalazite, a dodirnite ga ponovo da je uklonite. Vaš čitač ekrana izgovara „Izabrano“ kada pasus već ima knjižnu oznaku. Uklanjanje knjižne oznake koja ima napomenu prvo traži potvrdu.

* U režimu čitanja naglas, knjižna oznaka se postavlja na početak pasusa koji se čita, tako da povratak na nju ponovo čita taj pasus od početka. U tekstualnom režimu, postavlja se na pasus na kom se nalazite.
* U zvučnoj knjizi bez teksta, kao što je MP3 knjiga, knjižna oznaka umesto toga pamti tačno vreme, kao i na desktopu.
* Dugo pritisnite dugme za knjižnu oznaku, ili koristite njegove radnje čitača ekrana, da dodate ili uredite napomenu, ili da otvorite listu knjižnih oznaka. Dok pišete napomenu, čitanje se pauzira, a nastavlja se kada zatvorite napomenu.
* U režimu čitanja naglas, napomena pasusa se prikazuje ispod njega. Dodirnite napomenu da je uredite.
* U tekstualnom režimu, svaki pasus ima radnje čitača ekrana za dodavanje ili uklanjanje knjižne oznake i za dodavanje ili uređivanje napomene. Na iOS-u, pasus sa knjižnom oznakom nakon svog teksta izgovara „Knjižna oznaka“, ili svoju napomenu, a rotor „Knjižne oznake“ se kreće između takvih pasusa.
* **Knjižne oznake** u meniju „Još opcija“ prikazuje sve knjižne oznake i napomene, uz filtere „Sve“, „Knjižne oznake“ i „Napomene“. Otvara se na onoj koja je najbliža mestu na kom se nalazite. Izaberite neku da pređete na nju. Prevucite po knjižnoj oznaci na iOS-u, dugo je pritisnite na Androidu ili koristite radnje čitača ekrana da uredite njenu napomenu ili je obrišete.
* Kada dokument ima knjižne oznake, „Knjižna oznaka“ se pridružuje jedinicama navigacije na traci čitanja, tako da se prethodno i naredno kreću između njih.

Knjižne oznake i napomene su iste one koje koristi desktop, tako da se između njih prenose u `.paperback` datoteci dokumenta.

### Još opcija

Meni „Još opcija“ je mesto gde se nalazi sve ostalo. Neke stavke rade malo drugačije u svakoj od aplikacija.

* **Pređi u TTS režim ili Pređi u tekstualni režim (Android):** prebacuje se između režima čitanja naglas i tekstualnog režima, opisanih iznad. U tekstualnom režimu, stavka „Čitanje naglas“ pokreće i pauzira čitanje naglas bez napuštanja tekstualnog režima.
* **Sadržaj:** poglavlja knjige, otvorena na poglavlju koje čitate. Izaberite neko da odmah pređete na njega. Stavke koje imaju potpoglavlja se mogu proširiti i skupiti radnjama čitača ekrana.
* **Knjižne oznake:** vaše knjižne oznake i napomene u ovom dokumentu, opisane iznad.
* **Elementi:** lista naslova ili linkova dokumenta. Prebacujte se između njih biračem „Vrsta“ na iOS-u ili karticama na Androidu, a zatim izaberite element da pređete na njega.
* **Pronađi:** upišite ono što tražite, ili izaberite raniju pretragu iz istorije pretrage, i izaberite da li želite da se razlikuju velika i mala slova, da se pronalaze samo cele reči ili da se koristi regularni izraz. „Pronađi prethodno“ i „Pronađi naredno“ skaču na podudaranje i izgovaraju gde ste stigli, a pretraga ostaje otvorena kako biste mogli da nastavite. U režimu čitanja naglas, pretraga se takođe prikazuje kao jedinica navigacije na traci čitanja, tako da odatle takođe možete da se krećete kroz podudaranja. Opcija **Zaustavi čitanje nakon rezultata pretrage** u podešavanjima, u odeljku „Tekst u govor“, podrazumevano je uključena i zaustavlja čitanje nakon pasusa koji sadrži podudaranje. Isključite je da biste nastavili čitanje od podudaranja, dok se kontrole za prethodno i naredno na traci čitanja i dalje kreću po rezultatima pretrage.
* **Pređi na:** pređi u red, na stranicu ili na procenat dokumenta. Izaberite šta od toga želite biračem „Režim“.
* **Nedavni dokumenti** (na iOS-u, dugim pritiskom na dugme „Otvori knjigu“)**:** svaki dokument koji ste otvorili, označen kao trenutno otvoren, zatvoren ili kao da datoteka nedostaje. Svaki od njih ima dve radnje čitača ekrana: „Ukloni“ ga uklanja iz liste, a „Lociraj“ vam omogućava da pronađete dokument čija je datoteka premeštena. „Očisti nedavne dokumente“ prazni listu bez brisanja ijednog dokumenta.
* **Zatvori sve** (na iOS-u, dugim pritiskom ili radnjom čitača ekrana na bilo kojoj kartici, kada je otvoreno više kartica)**:** zatvara sve otvorene dokumente.
* **Broj reči (Android):** broj reči u dokumentu. Na iOS-u ga prikazuju „Informacije o dokumentu“.
* **Informacije o dokumentu:** naslov, autor, ime datoteke, koliko ste odmakli kroz dokument i broj reči, redova i znakova. Za zvučnu knjigu, takođe prikazuje koliko datoteka ima i, kada Paperback to može da utvrdi, koliko ukupno i u proseku traju.
* **Izvezi:** čuva dokument kao običan tekst, HTML ili Markdown.
* **Tajmer pre spavanja:** zaustavlja čitanje nakon 5, 10, 15, 30, 45 ili 60 minuta, ili nakon vremena koje sami izaberete. Ponovo ga otvorite dok radi da biste videli koliko je vremena preostalo, ili da ga otkažete.
* **Pomoć:** otvara ovo uputstvo.
* **Podešavanja:**
    * **Tekst u govor:** glas, brzina govora i visina, dugme „Reprodukuj primer“ da ih čujete i pauza između pasusa. Android takođe omogućava izbor sintetizatora govora. Na iOS-u se ovde nalazi i govorni rečnik: pravila koja menjaju način na koji se reči izgovaraju, za sve glasove ili samo za neke.
    * **Čitljivost:** veličina teksta, prored, razmak između pasusa, poravnanje i tekst visokog kontrasta. iOS takođe ima svetli i tamni izgled, serif font i toplu „Papirnu stranicu“, koja je podrazumevano uključena, a u režimu „Čitaj“ prikazuje slike iz knjige, čije opise VoiceOver i dalje čita.
    * **Ponašanje:** da li će se vaši dokumenti ponovo otvarati kada se aplikacija pokrene, u kom smeru pomera prevlačenje po dugmetu za reprodukciju i da li će dugmad za prethodno i naredno biti skrivena. Android ovde takođe ima istraživač datoteka u aplikaciji.

### Tastature i slušalice

Uz tastaturu rade desktop prečice za otvaranje knjiga, nedavne dokumente, pretragu, prelazak na, sadržaj, broj reči (na Androidu), informacije o dokumentu, izvoz i tajmer pre spavanja, uz taster `Cmd` umesto `Ctrl` na iOS-u. Rade i tasteri sa jednim slovom za kretanje po naslovima, stranicama, linkovima i ostalom, a `razmak` reprodukuje i pauzira. Tasteri za knjižne oznake se takođe podudaraju sa desktopom: `B` i `Shift+B` prelaze na narednu i prethodnu knjižnu oznaku, `N` i `Shift+N` na narednu i prethodnu napomenu, `Ctrl+Shift+B` dodaje ili uklanja knjižnu oznaku, `Ctrl+Shift+N` dodaje ili uređuje napomenu, a `Ctrl+B` otvara listu knjižnih oznaka. Na iOS-u, tasteri sa jednim slovom dolaze do Paperbacka samo dok je VoiceOverova brza navigacija jednim slovom isključena.

Na Androidu, taster na slušalicama reprodukuje i pauzira jednim pritiskom, kreće se napred sa dva pritiska i vraća se nazad sa tri.

## Podržani jezici

Paperback je preveden na mnogo različitih jezika, a novi se stalno dodaju. Potpuna lista je ispod.

Da biste saznali kako da doprinesete, molimo pročitajte naš [vodič za prevođenje, na engleskom](translating.md).

* bosanski
* češki
* finski
* francuski
* holandski
* japanski
* mađarski
* nemački
* pojednostavljeni kineski
* poljski
* portugalski (Brazil)
* ruski
* srpski
* španski
* ukrajinski
* vijetnamski

## Zahvalnost
### Razvoj
* Quin Gillespie: glavni programer i osnivač projekta.
* Aryan Choudhary: glavni saradnik.

### Donacije
Sledeći ljudi su donirali za razvoj Paperbacka. Ako donirate, vaše ime se neće automatski dodati u ovu listu; dodajem samo ljude koji žele da se njihove donacije objave.

Napomena: javno GitHub sponzorstvo smatram osnovom za automatsko dodavanje u ovu listu.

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

## Dnevnik promena

[Dnevnik promena](https://paperback.dev/changelog-sr.html) navodi šta je novo u svakoj verziji.
