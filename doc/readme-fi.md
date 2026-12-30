# Paperback – versio 1.3

## Johdanto

Paperback on kevyt ja saavutettava e- ja asiakirjojen luku- ja äänikirjojen kuuntelusovellus kaikille satunnaisista lukijoista vaativiin tehokäyttäjiin. Se on suunniteltu ruudunlukijaystävällisyyttä, suorituskykyä ja turhista ominaisuuksista riisuttua käyttökokemusta ajatellen. EPUB-kirjat, PDF- ja Word-asiakirjat sekä monet muut tiedostomuodot voi avata samanaikaisesti omille välilehdilleen. Niissä on mahdollista liikkua, etsiä tekstiä ja lisätä kirjanmerkkejä samoilla komennoilla. Tekstiä voi myös lukea tekstistä puheeksi -toiminnolla.

Paperback on täysin yhteensopiva ruudunlukijoiden kanssa, mutta sopii myös näkeville käyttäjille. Voit mukauttaa fontin, fonttikoon, värit ja tekstin välitykset mieleisiksesi.

## Järjestelmävaatimukset

Paperback toimii Windows 10:ssä ja sitä uudemmissa, macOS 15:ssä ja uudemmissa ja useimmissa Linux-jakeluissa. iPhonessa ja iPadissa sovellus edellyttää iOS 17:ää tai uudempaa ja Android-laitteissa Android 7:ää tai uudempaa versiota. Mobiilisovellukset ovat saatavilla App Storesta ja Google Playsta.

## Ominaisuudet

* Lukemisen aloittaminen ei edellytä muiden sovellusten asentamista.
* Suuretkin kirjat avautuvat nopeasti myös vanhalla tietokoneella.
* Voit pitää eri välilehdillä avoinna rajattoman määrän asiakirjoja.
* Tallentaa avaamiesi asiakirjojen tarkan lukukohdan.
* Muistaa valinnaisesti, mitkä asiakirjat olivat avoinna ohjelmaa suljettaessa, ja avaa ne seuraavalla käynnistyskerralla.
* Ruudunlukijoista tuttu verkkoselaustilaa muistuttava navigointitoiminto, jonka avulla voit liikkua asiakirjoissa nopeasti ja vaivattomasti.
* Tehokas tekstin etsimisen valintaikkuna, joka tukee hakuhistoriaa ja säännöllisiä lausekkeita.
* Voidaan käyttää massamuistiversiona tai asentaa siten, että tiedostokytkennät määritetään automaattisesti.
* Tukee yli 20 eri tiedostomuotoa, joiden luettelo on kohdassa ”Tuettavat tiedostomuodot”.
* Muotoilee kirjan näönvaraista lukemista helpottavalla tavalla: kuvat ovat oikeilla paikoillaan, otsikoiden ympärillä on tyhjää tilaa ja sivun taustaväriksi voi valita paperin värin. Kohdassa Asetukset > Ulkoasu voi määrittää rivien likimääräisen merkkimäärän, jota myös ruudunlukija noudattaa riveittäin luettaessa.
* Lukee asiakirjoja tekstistä puheeksi -toiminnolla valitsemallasi puheäänellä ja haluamallasi nopeudella.
* Toistaa äänikirjoja ja tukee niiden toistonopeuden muuttamista  sekä tarkan kohdan muistavia kirjanmerkkejä.
* Mahdollistaa skannattujen PDF-asiakirjojen lukemisen Windowsin ja macOSin tekstintunnistuksen tai Linuxissa Tesseractin avulla.
* Skannaa paperiasiakirjoja skannerin lasilta tai arkinsyöttölaitteesta, ilmoittaa jokaisesta vaiheesta ja mahdollistaa asiakirjojen sisällön lukemisen tekstintunnistuksen avulla.
* Kirjanmerkit ja muistiinpanot lukukohdan merkitsemistä ja siihen palaamista varten.
* Kaikkia pikanäppäimiä on mahdollista muokata.
* Avaa asiakirjoja suoraan HTTP- ja HTTPS-osoitteista. Ne ladataan uudelleen jokaisella avauskerralla tai `F5`-näppäimen painalluksella, mutta lukukohta ja kirjanmerkit säilyvät. Kun aiemmin avoinna olleet asiakirjat palautetaan, URL-osoitteista avatut asiakirjat ladataan uudelleen, jos niiden koko on enintään 2 Mt.
* Mukana tulee `pb`-komentorivityökalu, joka muuntaa minkä tahansa tuetun asiakirjan HTML-, Markdown- tai tekstimuotoon. Se käsittelee kerralla useita asiakirjoja, tulkitsee `*.pdf`-tyyppiset jokerimerkit myös Windowsissa ja tallentaa muunnetut asiakirjat määritettyyn kansioon omiksi tiedostoikseen. Useiden asiakirjojen samanaikainen muuntaminen on myös mahdollista (muunnosten määrä valitaan `--jobs`-valitsimella). Lisäksi se pystyy lukemaan käsiteltävien asiakirjojen luettelon `--files-from`-valitsimella määritetystä tiedostosta tai vakiosyötteestä. Asiakirjoja voi muuntaa myös suoraan HTTP- ja HTTPS-osoitteista.
* Muuntaa asiakirjoja Windowsissa ja macOSissa Pneuma Solutionsin Scribe for Documents -saavutettavuuspalvelun avulla ja lukee sisältöä sitä mukaa kuin sitä muunnetaan.

## Ruudunlukijoiden yhteensopivuus

Paperback toimii sujuvasti kaikilla yleisimmillä ruudunlukijoilla. JAWS-käyttäjien on kuitenkin hyvä tietää kahdesta tunnetusta ongelmasta.

### JAWS ja pistenäytöt

Jos käytät JAWS-ruudunlukijaa ja pistenäyttöä, pitkät kappaleet saattavat katketa, kun tekstiä vieritetään eteenpäin näytön navigointinäppäimillä. Ongelma koskee myös nykyisen kappaleen lukukomentoa. Tämä johtuu JAWSin virheestä RICHEDIT50W-tekstikentän käsittelyssä, eli vika ei ole Paperbackissa.

Ongelman voi kiertää muokkaamalla paperback.jcf-tiedostossa olevan asetuksen ”Braille Presentation and Panning” (Pistekirjoitusesitys ja -vieritys) arvoksi ”Always use DOM if available” (Käytä aina DOMia, jos se on saatavilla). Lisäksi asetus ”Pan Text by Paragraph” (Vieritä kappaleittain) on otettava käyttöön, jotta pistenäyttö siirtyy eteenpäin seuraavaan kappaleeseen. Näillä asetuksilla vierityksen pitäisi toimia oikein.

### JAWS ja Paperbackin ilmoitukset

Paperbackin ilmoitukset, kuten ”Ei sivuja” ja ”Asiakirjassa ei ole äänitettä”, lähetetään saavutettavuusilmoituksina, minkä ansiosta ruudunlukija voi lukea ne muun puheen päälle. JAWS reagoi niihin vain, jos sovellukselle on otettu käyttöön asetus ”Enable accessible notification events” (Ota käyttöön saavutettavat ilmoitukset), eikä se välttämättä ole käytössä.

Jos JAWS ei puhu mitään painaessasi jotain ilmoituksen aiheuttavaa näppäintä, avaa Settings Center (Asetuskeskus) Insert+6-pikanäppäimellä Paperbackin ollessa etualalla, etsi sanalla ”notification” (ilmoitukset) ja valitse valintaruutu ”Enable accessible notification events” (Ota käyttöön saavutettavat ilmoitukset). Tämä tallentaa asetuksen paperback.jcf-tiedostoon, jolloin se koskee vain Paperbackia.

## Tuettavat tiedostomuodot

Paperback tukee seuraavia tiedostomuotoja:

* Äänitiedostot (`.flac`, `.ogg`, `.oga`, `.opus`, `.wav`, `.aif`, `.aiff`), joissa FLAC-, Ogg- ja Opus-tiedostojen mahdollinen lukujako säilytetään
* National Library Service -palvelun BARD-pistekirjat, joiden niteet luetaan yhtenä kirjana. Pistekirjoitus muunnetaan tavalliseksi tekstiksi kirjapaketissa ilmoitetun pistetaulukon avulla (BARD-palvelusta ladatut `.zip`-paketit tai purettujen pakettien `.bopf`-tiedostot)
* Braille Ready File- ja Portable Embosser Format -muodossa olevat pistekirjat (`.brf`, Duxburyn ja MicroBraillen `.brl`, `.pef`), joiden pistekirjoitus muunnetaan tavalliseksi tekstiksi käyttäjän valitseman pistetaulukon avulla. Englanninkielinen kirja luetaan siinä käytetyllä pistekirjoitusjärjestelmällä (EBAE tai UEB), vaikka valittuna olisi toisen järjestelmän pistetaulukko, sillä tiedosto ei sisällä tietoa käytetystä pistekirjoitusjärjestelmästä. Yksittäisen kirjan pistekirjoitusjärjestelmän voi määrittää manuaalisesti valitsemalla Näytä > Pistekirjoitusjärjestelmä.
* Japaninkieliset `.bes`- ja `.bet`-pistekirjoitustiedostot, jotka on luotu BES-ohjelmalla tai muilla kyseistä tiedostomuotoa tukevilla muokkausohjelmilla, muunnetaan kana-kirjoitukseksi  [MOMO](https://github.com/ji6czd/momo)-pistekirjoituskääntäjällä. Kanji-merkkien palauttaminen ei ole mahdollista, sillä vain tekstin lukutapa säilyy pistekirjoitukseksi muunnettaessa. Paperback tunnistaa otsikoiksi merkityt rivit ja muodostaa niistä sisällysluettelon.
* Sarjakuvapaketit (`.cbz`, `.cbr`)
* CHM-ohjetiedostot (`.chm`)
* DAISY-kirjat (`.opf`, `.zip`)
* eBraille-kirjat, joiden tavallinen teksti luetaan, jos sellainen on saatavilla. Muussa tapauksessa pistekirjoitus muunnetaan tavalliseksi tekstiksi kirjassa määritetyn pistetaulukon avulla (`.ebrl` tai pakkaamattoman kirjan `.opf`-tiedosto)
* EPUB-kirjat (`.epub` tai pakkaamattomien kirjojen `.opf`-tiedostot)
* FB2-e-kirjat (`.fb2`)
* GNU Info -ohjeet (`.info`, myös gzip-pakattuina, sekä useaan tiedostoon jaetut ohjeet, jotka voidaan avata mistä tahansa osasta)
* HTML-asiakirjat (`.htm`, `.html`, `.shtml`, `.xhtml`)
* Kurzweil 1000 -kirjat (`.kes`), joiden kirjanmerkit näytetään sisällysluettelona ja joiden linkkejä ja muistiinpanoja tuetaan
* `Man`- ja BSD `mdoc` -muodoissa olevat man-sivut (`.1`–`.9`, `.man`, `.roff` sekä niiden gzip-pakatut versiot)
* Markdown-asiakirjat (`.md`, `.markdown`, `.mdx`, `.mdown`, `.mdwn`, `.mkd`, `.mkdn`, `.mkdown`, `.ronn`)
* Microsoft Word -asiakirjat (`.docx`, `.docm`, `.doc`)
* M4B-äänikirjat (`.m4b`)
* MOBI- ja Kindle-kirjat (`.mobi`, `.azw`, `.azw3`)
* MP3-äänikirjat (`.mp3`)
* OpenDocument-esitykset (`.odp`, `.fodp`)
* OpenDocument-tekstiasiakirjat (`.odt`, `.fodt`)
* OS/2:n ohjetiedostot ja -kirjat kuvineen (`.inf`, `.hlp`)
* PDF-asiakirjat (`.pdf`)
* Qt Assistantin ja Qt Creatorin käyttämät ohjetiedostot, kuten esimerkiksi ohjelmistokehyksen itsensä ja CMake-ohjelman dokumentaatio (`.qch`)
* QReadin tallentamat kopiot kaikista sen avaamista kirjoista (`.qrd`)
* PowerPoint-esitykset (`.pptx`, `.pptm`, `.ppt`)
* Kirjoja sisältävät RAR-paketit, jotka avataan ZIP-pakettien tavoin. Jos paketissa on useita kirjoja, avattava kirja valitaan luettelosta (`.rar`)
* reStructuredText-asiakirjat (`.rst`, `.rest`)
* RTF-asiakirjat (`.rtf`)
* Windows Write -asiakirjat (`.wri`)
* WinHelp-ohjetiedostot (`.hlp`)
* XPS- ja OpenXPS-asiakirjat (`.xps`, `.oxps`)
* Teksti- ja lokitiedostot (`.txt`, `.log`)

## Asiakirjojen skannaaminen

Tiedosto > Skannaa asiakirja -toiminnolla voit skannata paperiasiakirjoja ja avata ne Paperbackissa lukemista, tekstin etsimistä ja eri tiedostomuotoihin vientiä varten. Skannaamiseen käytetään Windowsissa Windows Image Acquisitionia, macOSissa Image Capturea ja Linuxissa SANEa. Myös verkkoskannerit toimivat Paperbackissa ilman lisäajureita, jos käyttöjärjestelmän oma skannaussovellus tunnistaa ne. Jokaisesta vaiheesta ilmoitetaan avaamatta skannerin omaa skannausikkunaa.

### Skannerin valitseminen

Paperback etsii ensimmäisellä kerralla käytettävissä olevat skannerit ja näyttää niiden luettelon. Haku voi kestää muutaman sekunnin. Seuraavilla kerroilla Paperback käyttää viimeksi käytettyä skanneria, joten skannauksen aloittamiseen riittää Skannaa asiakirja -valikkokomennon valitseminen ja Enter-näppäimen painaminen. Jos haluat käyttää toista skanneria, valitse Asiakirjan skannaus -valintaikkunasta Etsi muita skannereita.

Asiakirjan skannaus -valintaikkunassa voit määrittää seuraavat asetukset:

* Lähde: Tasoskanneri, Yksipuolinen arkinsyöttölaite tai Kaksipuolinen arkinsyöttölaite. Luettelossa näkyvät vain skannerisi tukemat vaihtoehdot.
* Skannaustila: Harmaasävy (oletus) tai Väri. Tekstintunnistus toimii yhtä hyvin molemmilla vaihtoehdoilla, mutta harmaasävyskannausten tiedostokoko on vain kolmasosa värillisten vastaavasta.
* Tarkkuus: Oletusarvoisesti 300 pistettä tuumalla, joka on paras tarkkuus tekstintunnistukseen. Skannerien tukemat tarkkuudet vaihtelevat, ja Paperback ilmoittaa, jos valitsemasi tarkkuus ei ole käytettävissä.
* Ohita tyhjät sivut: Asetus koskee arkinsyöttölaitetta ja on oletusarvoisesti poissa käytöstä. Voit ottaa sen käyttöön tarvittaessa. Lisätietoja on jäljempänä.

Paperback tallentaa nämä asetukset skannerikohtaisesti.

### Skannerin lasilta skannaaminen

Aseta sivu skannerin lasille tekstipuoli alaspäin ja valitse Skannaa. Paperback skannaa sivun, tunnistaa sen tekstin ja avaa asiakirjan. Sovellus ilmoittaa sivun numeron ja tunnistettujen sanojen määrän, esimerkiksi ”Sivu 1: 245 sanaa”. Kiinan, japanin ja thain kaltaisissa kielissä, joissa sanoja ei eroteta välilyönneillä, ilmoitetaan merkkien määrä. Voit jatkaa skannaamista asettamalla seuraavan sivun lasille ja painamalla Enter-näppäintä tai lopettaa painamalla Esc-näppäintä. Lopuksi avautuu asiakirjan ensimmäinen sivu.

### Arkinsyöttölaitteella skannaaminen

Aseta skannattavat sivut arkinsyöttölaitteeseen ja valitse Skannaa. Paperback skannaa ne kaikki ja ilmoittaa ensimmäisestä sivusta, kun sen tekstiä käsitellään. Tämän jälkeen sovellus ilmoittaa muutaman sekunnin välein skannattujen sivujen määrän, jotta puhutut ilmoitukset pysyvät syöttölaitteen tahdissa. Kaikki sivujen skannaukset säilytetään. Jos sivulta ei tunnisteta tekstiä, sovellus ilmoittaa sen vaikuttavan tyhjältä, sillä sivu saattaa olla väärin päin. Kun syöttölaite on tyhjä, Paperback ilmoittaa skannattujen sivujen määrän ja kertoo sen jälkeen yksittäisiä sivuja koskevista havainnoista, kuten niiden kääntämisestä, tyhjiltä vaikuttavista sivuista tai niiden virheellisestä asettelusta. Jos haluat skannata lisää sivuja samaan asiakirjaan, aseta ne syöttölaitteeseen ja paina Enter-näppäintä. Lopeta painamalla Esc-näppäintä. Jos painat Esc-näppäintä syöttölaitteen vielä skannatessa, Paperback pyytää vahvistamaan skannauksen lopettamisen.

Kaksipuolinen arkinsyöttölaite -vaihtoehtoa käytettäessä arkkien molemmat puolet skannataan ja säilytetään asiakirjassa.

Jos otat Ohita tyhjät sivut -asetuksen käyttöön, Paperback jättää tyhjät sivut eli niiden tyhjät puolet pois asiakirjasta. Kun skannaat vain yksipuolisesti tulostettuja sivuja kaksipuolisesti, asiakirjaan jäävät vain tulostetut sivut riippumatta siitä, kummin päin ne ovat syöttölaitteessa. Sivu tulkitaan tyhjäksi, jos sillä ei ole lainkaan mustetta tai jos paperin toiselta puolelta näkyy vain läpi kuultavaa tekstiä. Jos sivulla on sisältöä, jota tekstintunnistus ei pysty tulkitsemaan, sivu säilytetään ja Paperback ilmoittaa tällöin, ettei tekstiä löydy. Tällaista sisältöä voivat olla esimerkiksi valokuva, käsinkirjoitettu teksti, numeroita sisältävä taulukko tai teksti, jonka kieltä ei ole valittu tekstintunnistuksen käyttöön. Asetus on oletusarvoisesti poissa käytöstä, koska esimerkiksi pelkän haalean allekirjoituksen sisältävä sivu saatetaan tulkita tyhjäksi. Kun asetus on käytössä, Paperback ilmoittaa skannauksen lopuksi yhteenvedon, esimerkiksi ”5 arkkia, 7 sivua, 3 tyhjää puolta jätettiin pois”. Jos usealla peräkkäisellä sivulla on mustetta mutta ei luettavaa tekstiä, Paperback ilmoittaa, ettei tekstintunnistukseen valittu kieli ehkä ole sama kuin asiakirjan kieli.

Asiakirja avautuu, kun ensimmäinen sivu on käsitelty. Muut sivut ilmestyvät asiakirjaan sitä mukaa kuin niiden käsittely valmistuu, joten voit lukea jo valmistuneita sivuja muiden sivujen skannauksen jatkuessa. Asiakirjan sisältö päivittyy noin sekunnin välein skannausikkunan ollessa avoinna. Kun suljet sen, vielä käsittelyssä olevat sivut lisätään asiakirjaan vasta niiden valmistuttua. Näin kohdistimen kohdalla oleva teksti pysyy muuttumattomana. Paperback ilmoittaa samalla asiakirjan lopullisen sivumäärän. Skannattua asiakirjaa ei voi tallentaa eikä sulkea ennen käsittelyn valmistumista. Jos yrität sulkea Paperbackin, ohjelma pyytää vahvistusta, koska muutoin viimeiset sivut menetettäisiin.

Jos sivun tallentaminen ei onnistu esimerkiksi levytilan loppumisen vuoksi, Paperback keskeyttää skannauksen ja ilmoittaa siitä. Siihen mennessä skannatut sivut säilyvät.

### Kun sivu edellyttää tarkistamista

Paperback ilmoittaa selkeästi, jos skannatussa sivussa näyttää olevan jotain vialla:

* Jos sivu on ylösalaisin tai vinossa, Paperback kääntää sen automaattisesti oikein päin ja ilmoittaa siitä lyhyesti esimerkiksi näin: ”Sivu 3 oli ylösalaisin. Se käännettiin oikein päin.” Sinun ei tarvitse tehdä mitään.
* Tyhjä sivu tarkoittaa yleensä sitä, että se on asetettu skanneriin väärin päin. Lasilta skannattaessa Paperback keskeyttää skannauksen ja pyytää joko kääntämään sivun oikein päin ja valitsemaan Skannaa uudelleen tai jättämään sivun pois valitsemalla Ohita. Arkinsyöttölaitteella skannattaessa tyhjältä näyttävä sivu säilytetään, ja Paperback ilmoittaa siitä. Jos Ohita tyhjät sivut -asetus on käytössä, sivu jätetään kuitenkin pois ja lasketaan mukaan ohitettujen tyhjien puolten määrään.
* Jos sivulla on hyvin vähän tekstiä tai teksti ulottuu skannatun alueen reunaan, sivu ei ehkä ollut oikein paikallaan skannattaessa. Paperback ilmoittaa tästä mutta ei keskeytä skannausta. Lasilta skannattaessa Skannaa uudelleen -painike tulee näkyviin Skannaa seuraava sivu -painikkeen viereen. Suorista sivu lasilla ja valitse Skannaa uudelleen, jolloin uusi skannaus korvaa aiemman. Voit myös jatkaa skannausta seuraavalta sivulta painamalla Enter-näppäintä. Arkinsyöttölaitteella skannattaessa Paperback ilmoittaa, mitä sivua havainto koskee.

### Skannatun asiakirjan tallentaminen

Uusi skannaus säilytetään aluksi tallentamattomana Paperbackin asetuskansion `scans`-alikansiossa. Jos haluat tallentaa asiakirjan, valitse Tiedosto > Tallenna skannaus nimellä ja määritä tallennuspaikka. Asiakirja tallennetaan skannattujen sivujen kuvista koostuvaksi sarjakuvapaketiksi (`.cbz`), jonka voi avata Paperbackilla ja muilla sarjakuvien lukuohjelmilla. Paperback tallentaa tunnistetun tekstin pakettiin kunkin kuvan yhteyteen, joten tekstintunnistusta ei tarvitse tehdä uudelleen, vaikka tiedosto avattaisiin toisella tietokoneella. Muut sarjakuvien lukuohjelmat jättävät tunnistetun tekstin huomiotta. Tallennuksen jälkeen Paperbackissa on avoinna asiakirjan tallennettu kopio.

Jos haluat lähettää skannauksen jonnekin tai tulostaa sen, valitse Tallenna skannaus nimellä -valintaikkunassa jokin muu tiedostomuoto:

* JPEG-kuvat (`.jpg`): Sivut tallennetaan erillisiksi kuvatiedostoiksi. Jos sivuja on vain yksi, tiedosto tallennetaan antamallasi nimellä. Mikäli sivuja on useita, tiedostonimeen lisätään järjestysnumero, esimerkiksi `Kuitti 1.jpg` ja `Kuitti 2.jpg`.
* PDF-asiakirjat (`.pdf`): Kaikki sivut tallennetaan samaan tiedostoon siten, että niiden alkuperäinen paperikoko säilyy.

Näihin tiedostomuotoihin tallentuvat vain sivujen kuvat ilman Paperbackin tunnistamaa tekstiä. Tämän vuoksi skannaus jää avoimeksi ja sitä pidetään edelleen tallentamattomana. Jos tallennat sen sulkemisen yhteydessä jompaankumpaan näistä muodoista, Paperback sulkee skannauksen ja poistaa sen tallennuksen valmistuttua.

Kun suljet tallentamattoman skannauksen, Paperback kysyy, haluatko ensin tallentaa sen. Jos valitset Älä tallenna, skannaus poistetaan.

Paperback ei koskaan poista skannausta, ellet itse valitse sen poistamista. Kun suljet Paperbackin ja skannaus on edelleen avoinna, se avataan seuraavalla käynnistyskerralla uudelleen, jos asiakirjojen automaattinen uudelleenavaaminen on käytössä. Jos toiminto ei ole käytössä tai skannausta ei avattu uudelleen, Paperback ilmoittaa käynnistyessään edelliseltä käyttökerralta löytyneiden tallentamattomien skannausten määrän ja tarjoaa mahdollisuuden niiden avaamiseen. Valittavissa ovat Avaa, Poista ja Säilytä toistaiseksi. Poista-valinta edellyttää vahvistusta. Säilytä toistaiseksi -vaihtoehdolla Paperback kysyy skannauksesta uudelleen seuraavalla käynnistyskerralla. Jos Paperback sulkeutui odottamattomasti sivua lisättäessä, skannaus korjataan seuraavan käynnistyksen yhteydessä. Valmiit sivut säilytetään, mistä sovellus myös ilmoittaa.

Jos haluat tallentaa pelkän tekstin, valitse Tiedosto > Vie > Tekstimuotoon tai Markdown-muotoon. Jos haluat tehdä sivulle tekstintunnistuksen uudelleen, valitse Tunnista nykyisen sivun teksti (`Ctrl+Vaihto+R`).

Linuxissa skannaaminen edellyttää SANEa. Asenna paketinhallinnan avulla `sane-utils`-paketti ja verkkoskannereita varten myös `sane-airscan`-paketti. Jos SANEa ei ole asennettu, Paperback ilmoittaa siitä.

## Pikanäppäimet

Paperback on suunniteltu ensisijaisesti näppäimistöllä käytettäväksi. Alla on luettelo kaikista pikanäppäimistä.

Nämä pikanäppäimet toimivat Windowsissa. Jos macOSin pikanäppäin poikkeaa Windowsin vastaavasta, se ilmoitetaan sulkeissa. Erot johtuvat pääasiassa siitä, että macOSissa Ctrl+G, Ctrl+W ja Alt+Vasen/Oikea nuoli ovat jo muiden järjestelmä- tai sovellustoimintojen käytössä.

Välimerkkejä käyttävien pikanäppäinten nimet perustuvat yhdysvaltalaiseen näppäimistöasetteluun. Jos käytössä on jokin muu asettelu, paina samassa kohdassa olevaa näppäintä sen merkinnästä riippumatta. Esimerkiksi unkarilaisessa näppäimistöasettelussa `é`-näppäin vastaa `;`-näppäintä ja `á` puolestaan `'`-näppäintä. Siksi `Ctrl+'` tarkoittaa `Ctrl`- ja `á`-näppäinten samanaikaista painamista. Paperbackin Windows- ja macOS-versioiden valikoissa näytetään sen sijaan käytössä olevan näppäimistöasettelun mukaiset näppäimet. Windowsissa ne näytetään myös Muokkaa pikanäppäimiä -toiminnossa.

### Tiedosto-valikko

* `Ctrl+O`: Avaa asiakirja.
* `Ctrl+L` (macOSissa `Cmd+Option+O`): Avaa asiakirjan URL-osoitteesta.
* Skannaa asiakirja- ja Tallenna skannaus nimellä -toiminnoilla ei ole omia pikanäppäimiä. Voit määrittää ne itse kohdasta Työkalut > Muokkaa pikanäppäimiä.
* `Ctrl+F4` (macOSissa `Cmd+W`): Sulje nykyinen asiakirja.
* `Ctrl+Vaihto+F4` (macOSissa `Cmd+Vaihto+W`): Sulje kaikki avoimet asiakirjat.
* `Ctrl+Vaihto+T`: Avaa äskettäin suljetun asiakirjan uudelleen.
* `Ctrl+R`: Näytä ”Kaikki asiakirjat” -valintaikkuna (Äskettäin avatut -valikosta).
* `Ctrl+Vaihto+C`: Avaa asiakirjan kansio.
* `Ctrl+Vaihto+E`: Vie asiakirjan tiedot `.paperback`-tiedostoon.
* `Ctrl+Alt+E`: Vie kirjanmerkit ja muistiinpanot luettavaan teksti- tai HTML-tiedostoon.
* `Ctrl+Vaihto+I`: Tuo asiakirjan tiedot `.paperback`-tiedostosta.
* `Ctrl+E`: Vie nykyinen asiakirja pelkkänä tekstinä.
* `Ctrl+Q`: Lopeta (vain Windowsissa; macOSia käytettäessä tämä komento löytyy sovellusvalikosta).

### Muokkaa-valikko

* `Ctrl+F`: Näytä Etsi-valintaikkuna.
* `F3` (macOSissa `Cmd+G`): Etsi seuraava.
* `Vaihto+F3` (macOSissa `Cmd+Vaihto+G`): Etsi edellinen.
* `Alt+F9` (macOSissa `Cmd+F9`): Merkitse valinnan alkukohta.
* `Alt+F10` (macOSissa `Cmd+F10`): Kopioi valinnan merkityn alkukohdan ja kohdistimen nykyisen sijainnin välinen teksti.
* `Alt+Vaihto+F9` (macOSissa `Cmd+Vaihto+F9`): Palaa valinnan alkukohtaan.
* `F6`: Laajenna valintaa taso kerrallaan siten, että valituksi tulee sana, virke, rivi, kappale, sivu ja lopuksi koko asiakirja. Rivitaso ohitetaan macOSissa ja Linuxissa, koska se valitsee saman tekstin kuin kappaletasolla.
* `Vaihto+F6`: Pienennä valintaa taso kerrallaan ja palauta valinnan edelliset rajat.
* `Ctrl+F6` (macOSissa `Cmd+F6`): Lue valittu teksti. Jos valittuna on kokonaisia sivuja tai koko asiakirja, tekstin lukemisen sijaan ilmoitetaan vain valinnan laajuus, esimerkiksi ”Sivu valittu”, ”2 sivua valittu” tai ”Asiakirja valittu”.

### Näytä-valikko

* `F5`: Päivitä levyllä olevan asiakirjan sisältö tai lataa se uudelleen URL-osoitteesta. Tämä toimii riippumatta siitä, onko "Päivitä muuttuneet asiakirjat automaattisesti" -asetus käytössä.
* `Ctrl+Alt+W`: Ota automaattinen rivitys käyttöön tai poista se käytöstä.
* `F11` (macOSissa `Control+Cmd+F` eli Ctrl+Cmd+F): Ota koko näytön tila käyttöön tai poista se käytöstä.
* `Ctrl+Vaihto+V`: Avaa nykyinen sisältö selainnäkymässä.
* `Ctrl+U`: Näytä asiakirjan lähdekoodi uudessa välilehdessä.

Jos teksti-, HTML-, Markdown- tai reStructuredText-asiakirjan merkit eivät näy oikein, valitse kohdasta Näytä > Merkistökoodaus se merkistökoodaus, jolla asiakirja on kirjoitettu. Paperback avaa asiakirjan uudelleen kyseisellä merkistökoodauksella ja tallentaa valinnan asiakirjakohtaisesti. Valitsemalla Automaattinen tunnistus voit palauttaa käyttöön merkistökoodauksen automaattisen tunnistuksen.

### Siirry-valikko

* `Ctrl+T`: Näytä sisällysluettelo.
* `F7`: Näytä elementtilista.
* `Ctrl+G` (macOSissa `Cmd+L`): Siirry riville.
* `Ctrl+Vaihto+G` (macOSissa `Cmd+Vaihto+L`): Siirry prosenttiin.
* `Ctrl+P`: Siirry sivulle (jos asiakirja tukee sitä).
* `=`: Ilmoita asiakirjan sivunumero ja lukukohta prosentteina (esim. ”15 %, sivu 30”). Sivunumeroita ei ilmoiteta, jos asiakirjassa ei niitä ole. Äänikirjoissa ilmoitetaan lisäksi nykyinen toistokohta ja kirjan kokonaiskesto, esimerkiksi ”15 %, 1:02:03 / 10:30:00”.
* `Alt+Vasen nuoli` (macOSissa `Cmd+[`): Siirry taaksepäin navigointihistoriassa.
* `Alt+Oikea nuoli` (macOSissa `Cmd+]`): Siirry eteenpäin navigointihistoriassa.
* `[`: Edellinen luku.
* `]`: Seuraava luku.
* `Vaihto+H`: Edellinen otsikko.
* `H`: Seuraava otsikko.
* `Vaihto+1`–`Vaihto+6`: Edellinen otsikko tasoilla 1–6.
* `1`–`6`: Seuraava otsikko tasoilla 1–6.
* `Vaihto+P`: Edellinen sivu.
* `P`: Seuraava sivu.
* `Vaihto+K`: Edellinen linkki.
* `K`: Seuraava linkki.
* `Vaihto+G`: Edellinen kuva.
* `G`: Seuraava kuva.
* `Vaihto+F`: Edellinen kuvitus.
* `F`: Seuraava kuvitus.
* `Vaihto+T`: Edellinen taulukko.
* `T`: Seuraava taulukko.
* `Vaihto+M`: Edellinen matemaattinen kaava.
* `M`: Seuraava matemaattinen kaava.
* `Vaihto+S`: Edellinen erotin.
* `S`: Seuraava erotin.
* `Vaihto+L`: Edellinen luettelo.
* `L`: Seuraava luettelo.
* `Vaihto+I`: Edellinen luettelokohde.
* `I`: Seuraava luettelokohde.
* `Vaihto+,`: Siirry nykyisen säilön, eli luettelon tai taulukon, alkuun.
* `,`: Siirry nykyisen säilön, eli luettelon tai taulukon, jälkeiseen kohtaan.

### Kirjanmerkit-valikko

* `Ctrl+Vaihto+B`: Lisää kirjanmerkki nykyisen valinnan kohdalle tai kohdistimen sijaintiin tai poista se.
* `Ctrl+Vaihto+N`: Lisää kirjanmerkin muistiinpano nykyisen valinnan tai kohdistimen kohdalle tai muokkaa sitä.
* `Vaihto+B`: Edellinen kirjanmerkki.
* `B`: Seuraava kirjanmerkki.
* `Vaihto+N`: Edellinen muistiinpano.
* `N`: Seuraava muistiinpano.
* `Ctrl+Vaihto+W` (macOSissa `Control+Vaihto+W` eli fyysinen Ctrl-näppäin Cmd-näppäimen sijaan): Näytä muistiinpanon teksti nykyisessä sijainnissa.
* `Ctrl+B`: Siirry kaikkiin kirjanmerkkeihin ja muistiinpanoihin.
* `Ctrl+Alt+B`: Siirry vain kirjanmerkkeihin.
* `Ctrl+Alt+M`: Siirry vain muistiinpanoihin.
* `/`: Lisää tilapäinen kirjanmerkki.
* `\`: Siirry tilapäiseen kirjanmerkkiin.

### Ääni-valikko

* `Ctrl+Välilyönti` (macOSissa `Control+Välilyönti` eli fyysinen Ctrl-näppäin, koska Cmd+Välilyönti avaa Spotlight-haun): Aloita tai pysäytä äänitteen toisto.
* `Ctrl+J`: Siirry tiettyyn äänitteen kohtaan. Anna aika muodossa `1:23:45`, `23:45` tai `45` sekuntia. Voit myös lisätä ajan eteen `+`- tai `-`-merkin, jolloin nykyisestä toistokohdasta siirrytään eteen- tai taaksepäin, esimerkiksi `+5:00`. Valintaikkunassa näytetään nykyinen toistokohta ja kirjan kokonaiskesto.
* `Vaihto+=`: Ilmoita nykyisen luvun kulunut ja jäljellä oleva toistoaika, esimerkiksi ”Luku 3, 4:10 / 12:00, jäljellä 7:50”. Jos kirjassa ei ole äänitettä, luvun lukemisen edistyminen ilmoitetaan prosentteina ja jäljellä oleva osuus sanojen määränä, esimerkiksi ”Luku 3, 42 %, jäljellä 1 850 sanaa”.
* `'`: Kelaa äänitettä eteenpäin.
* `;`: Kelaa äänitettä taaksepäin.
* `Vaihto+'`: Pidennä kelauksen aikasiirtymää.
* `Vaihto+;`: Lyhennä kelauksen aikasiirtymää.
* `Ctrl+Vaihto+.`: Nopeuta äänitteen toistoa.
* `Ctrl+Vaihto+,`: Hidasta äänitteen toistoa.
* `Ctrl+'`: Nosta äänitteen äänenvoimakkuutta.
* `Ctrl+;`: Laske äänitteen äänenvoimakkuutta.

### Työkalut-valikko

* `Ctrl+W` (macOSissa `Control+W` eli fyysinen Ctrl-näppäin Cmd-näppäimen sijaan): Näytä nykyisen asiakirjan sanamäärä.
* `Ctrl+I`: Näytä asiakirjan tiedot.
* `Ctrl+Vaihto+O`: Suorita tekstintunnistus skannatun PDF-asiakirjan valituille sivuille.
* `Ctrl+Vaihto+R`: Tunnista kohdistimen kohdalla olevan PDF-asiakirjan tai sarjakuvakirjan sivun teksti ja korvaa sivun mahdollinen aiempi teksti tunnistetulla tekstillä.
* `Ctrl+Vaihto+S`: Ota uniajastin käyttöön tai poista se käytöstä.
* `Ctrl+,`: Avaa asetukset (löytyy macOSia käytettäessä sovellusvalikosta).

### Ohje-valikko

* `Ctrl+F1`: Näytä Tietoa-valintaikkuna.
* `F1`: Näytä ohje oletusselaimessa.
* `Vaihto+F1`: Näytä ohje Paperbackissa.
* `Ctrl+Vaihto+U`: Tarkista päivitykset.
* `Ctrl+D`: Avaa lahjoitussivu oletusselaimessa.

### Asiakirjanäkymän lisänäppäimet

* `Delete` / `Laskinnäppäimistön Delete` välilehtien ohjausobjektissa: Sulje valittu asiakirjan välilehti.
* `Ctrl+1–9` (macOSissa `Cmd+1–9`) asiakirjan tekstissä tai välilehtien ohjausobjektissa: Siirry yhdeksään ensimmäiseen avoimeen asiakirjaan niiden avausjärjestyksessä.
* `Ctrl+Sarkain` ja `Ctrl+Vaihto+Sarkain`: Siirry seuraavaan tai edelliseen avoinna olevaan asiakirjaan. Viimeisen jälkeen siirrytään ensimmäiseen ja ensimmäistä edeltävästä viimeiseen.
* `Enter` tai `Välilyönti` asiakirjan tekstissä: Avaa kohdistimen kohdalla oleva linkki tai näytä taulukko tai kaava omassa näkymässään.
* `Enter` skannatun PDF-asiakirjan sivulla: Suorita sivun tekstintunnistus.
* `Enter` muun kuin linkkinä toimivan kuvan kohdalla: Näyttää kuvasta tunnistetun tekstin Esc-näppäimellä suljettavassa näkymässä. Kuvaan tai asiakirjan tekstiin ei tehdä muutoksia.
* `Vaihto+F10` tai sovellusnäppäin asiakirjan tekstissä: Avaa pikavalikko. PDF-, EPUB-, HTML-, Markdown-, CHM-, FB2- ja sarjakuvakirjoissa on lisäksi mahdollista tallentaa kohdistimen kohdalla oleva kuva tiedostoksi sekä Windowsissa ja macOSissa lukea sen teksti, mikä mahdollistaa myös linkkinä toimivan kuvan sisällön lukemisen.

## Päivitykset

Paperback tarkistaa päivitykset käynnistyessään, ellet poista automaattista päivitysten tarkistusta käytöstä asetusikkunan Yleiset-välilehdellä. Jos hylkäät päivitysehdotuksen, sovellus odottaa 12 tuntia ennen kuin kysyy päivityksestä uudelleen käynnistyksen yhteydessä. Samalla välilehdellä voit vaihtaa odotusajaksi yhden tunnin, päivän tai seuraavan käynnistyksen. Ohje-valikon Tarkista päivitykset -komento tarkistaa päivitykset heti.

## Asiakirjojen muuntaminen Scribe for Documents -palvelulla

Scribe for Documents on Pneuma Solutionsin verkkopalvelu, joka tekee asiakirjoista saavutettavia tunnistamalla skannattujen sivujen tekstin ja kuvailemalla kuvia. Paperback voi lähettää Windowsissa ja macOSissa asiakirjan Scribe-palveluun ja lukea sen palauttaman sisällön. Palvelun käyttö edellyttää Scribe-tiliä. Asiakirjan jokainen sivu vähentää Scribe-muunnoskiintiötäsi yhden sivun verran.

* **Kirjautuminen:** Asetusikkunan Scribe-välilehdellä oleva Kirjaudu sisään -painike avaa selaimen. Kirjaudu Scribe-palveluun selaimessa ja palaa sitten Paperbackiin. Tämän jälkeen välilehdellä näkyvät tilisi tiedot ja jäljellä olevien Scribe-sivujen määrä. Tilin hallinta -painike avaa tilisi Scriben verkkosivustolla. Paperback tallentaa kirjautumistiedot Windowsissa Tunnistetietojen hallintaan ja macOSissa avainnippuun. Kirjaudu ulos -toiminto poistaa tallennetut kirjautumistiedot.
* **Muunnosten oletusasetukset:** Scribe-välilehdellä voit määrittää myös Scribe-tilisi uusien muunnosten oletusasetukset, joita ovat esimerkiksi kieli ja murre, puheääni ja sen sukupuoli, puhenopeus sekä pistetaulukko ja rivillä olevien pistesolujen määrä. Nämä asetukset ovat yhteisiä Scribe-palvelun verkkosivustolle ja sovelluksille. Muutokset tallennetaan valitsemalla OK.
* **Palvelut > Scribe > Muunna asiakirja** muuntaa avoinna olevan asiakirjan tai jonkin muun valitsemasi asiakirjan. Paperback ilmoittaa ennen muunnoksen aloittamista, montako Scribe-sivua muunnokseen tarvitaan ja montako niitä on jäljellä. Jos muunnoskiintiösi ei riitä, Scribe-palvelu muuntaa asiakirjasta maksutta vain muutaman ensimmäisen sivun. Muunnetut sivut tulevat näkyviin sitä mukaa kuin Scribe niitä lähettää, joten voit aloittaa lukemisen jo ennen muunnoksen valmistumista. PDF-tiedostoa muunnettaessa tilarivillä näkyy muunnoksen edistyminen. Avoinna olevan asiakirjan muunnos näytetään kyseisen asiakirjan välilehdellä.
* **Palvelut > Scribe > Omat asiakirjat** näyttää Scribe-tilisi asiakirjat. Voit avata asiakirjan uudelleen, tallentaa sen tiedostoksi tai siirtää roskakoriin. Tallenna nimellä -toiminnolla voit tallentaa asiakirjan EPUB-kirjaksi, Word-asiakirjaksi, PDF-tiedostoksi, verkkosivuksi, pistekirjoitustiedostoksi, DAISY-äänikirjaksi, MP3-äänitiedostoksi tai MOBI-kirjaksi, minkä jälkeen Paperback kysyy, haluatko avata sen. Tiedoston luominen saattaa kestää jonkin aikaa. Jos peruutat toiminnon, Scribe jatkaa tiedoston luomista, ja valitsemalla uudelleen ”Tallenna nimellä” voit jatkaa siitä, mihin keskeyttäessäsi jäit. Scribe poistaa roskakoriin siirretyn asiakirjan pysyvästi seitsemän päivän kuluttua.

Muunnettu asiakirja tallennetaan Scribe-tilillesi, eikä Paperback säilytä siitä omaa kopiota. Jos haluat säilyttää lukukohtasi ja kirjanmerkkisi, tallenna muunnettu asiakirja tiedostoksi ja lue sitä.

## iOS ja Android

iOS- ja Android-sovellukset käyttävät samaa lukumoottoria kuin työpöytäversio, joten ne avaavat samoja tiedostomuotoja ja muistavat lukukohdan samalla tavalla. Ne on suunniteltu käytettäviksi iOSin VoiceOver- ja Androidin TalkBack-ruudunlukijan kanssa.

### Asiakirjojen avaaminen

* Käytä Avaa kirja -painiketta tai avaa asiakirja Tiedostot- tai muusta sovelluksesta ja valitse Paperback.
* Kokeile esimerkkikirjaa -painike avaa sovelluksen mukana tulevan englanninkielisen, kuvitetun *Liisan seikkailut ihmemaassa* -kirjan. Painike on käytettävissä vain, kun avoimia asiakirjoja ei ole. Kirja tallennetaan iOSissa Tiedostot-sovelluksen Paperback-kansioon, josta voit myös poistaa sen.
* Androidissa voit ottaa asetuksista käyttöön sovelluksen sisäisen tiedostoselaimen. Se tarvitsee kaikkien tiedostojen käyttöoikeuden, minkä jälkeen suurikokoiset tiedostot voidaan avata suoraan kopioimatta niitä ensin.
* Tuo asiakirjan tiedot `.paperback`-tiedostosta tai vie ne sellaiseen painamalla pitkään Avaa kirja -painiketta tai käyttämällä sen ruudunlukijatoimintoja. Samoja tiedostoja käytetään myös työpöytäsovelluksessa. Ne avaavat iOSissa myös äskettäin avattujen asiakirjojen luettelon ja mahdollistavat Androidissa asiakirjan avaamisen verkkolinkistä.

### Lukeminen ja kuunteleminen

Asiakirjoja voi lukea sovelluksissa kahdella tavalla. Tekstitilassa teksti luetaan ruudunlukijalla. Tekstistä puheeksi -tilassa Paperback lukee tekstin asetuksissa valitulla puheäänellä. Lukeminen jatkuu myös taustalla ja lukitusnäytössä. Tilaa voi vaihtaa välilehtien alapuolella olevalla valintakytkimellä, jonka vaihtoehdot ovat Kuuntele ja Lue.

DAISY-, M4B- ja MP3-äänikirjoissa toistetaan niiden omaa äänitallennetta.

Tekstistä puheeksi -tilassa nykyisen luvun nimi näkyy näytön yläreunassa ja Kirjan lukemisen edistyminen -liukusäädin näyttää koko kirjan lukemisen edistymisen. Voit siirtyä kirjassa prosenteittain pyyhkäisemällä ylös tai alas tai vetämällä säädintä. Äänikirjoissa liukusäätimellä voi siirtyä äänitteen eri kohtiin. Androidissa liukusäätimen alapuolella olevaa Näytä luvun lukemisen edistyminen -painiketta napauttamalla näytetään luvun lukemisen edistyminen ja jäljellä olevien sanojen määrä, esimerkiksi ”Luku 3, 42 %, jäljellä 1 850 sanaa”. Äänikirjoissa näytetään vastaavat aikatiedot, esimerkiksi ”Luku 3, 4:10 / 12:00, jäljellä 7:50”. Piilota luvun edistymistiedot napauttamalla painiketta uudelleen.

### Lukupalkki

Näytön alareunassa olevassa palkissa ovat vasemmalta oikealle:

* Navigointitapa, kuten kappale, otsikko, sivu tai linkki. Vaihda sitä pyyhkäisemällä ylös tai alas.
* Edellinen-, Toista- ja Seuraava-painikkeet. Edellinen- ja Seuraava-painikkeilla siirrytään valitun siirtymistavan mukaisesti.
* Puhenopeus. Muuta Paperbackin lukunopeutta pyyhkäisemällä ylös tai alas.

Voit siirtyä valitun siirtymistavan mukaisesti myös pyyhkäisemällä Toista-painikkeen kohdalla ylös- tai alas, jolloin Edellinen- ja Seuraava-painikkeita ei tarvitse käyttää. Jos käytät vain tätä tapaa, voit piilottaa painikkeet ruudunlukijalta Piilota Edellinen- ja Seuraava-painikkeet -asetuksella. Ylöspäin pyyhkäisy siirtää eteenpäin -asetuksella valitaan, kumpaan suuntaan pyyhkäisyllä siirrytään.

### Kirjanmerkit ja muistiinpanot

Näytön yläreunassa olevalla kirjanmerkkipainikkeella voit merkitä nykyisen lukukohdan. Napauta painiketta lisätäksesi kirjanmerkin nykyiseen kappaleeseen ja napauta sitä uudelleen poistaaksesi kirjanmerkin. Jos kappaleessa on jo kirjanmerkki, ruudunlukija ilmoittaa ”Valittu”. Jos kirjanmerkkiin on liitetty muistiinpano, sen poistaminen edellyttää vahvistusta.

* Kirjanmerkki lisätään tekstistä puheeksi -tilassa luettavan kappaleen alkuun, joten kirjanmerkkiin palattaessa kappale luetaan uudelleen alusta. Tekstitilassa kirjanmerkki lisätään nykyiseen kappaleeseen.
* MP3- ja muissa äänikirjoissa kirjanmerkki tallentaa sen sijaan tarkan toistokohdan, kuten työpöytäversiossakin.
* Paina kirjanmerkkipainiketta pitkään tai käytä sen ruudunlukijatoimintoja, kun haluat lisätä tai muokata muistiinpanoa tai avata kirjanmerkkiluettelon. Tekstistä puheeksi -toiminnolla lukeminen keskeytyy muistiinpanon kirjoittamisen ajaksi ja jatkuu sulkiessasi muistiinpanoikkunan.
* Tekstistä puheeksi -tilassa kappaleeseen liitetty muistiinpano näytetään sen alapuolella. Voit muokata muistiinpanoa napauttamalla sitä.
* Tekstitilassa jokaisella kappaleella on ruudunlukijatoiminnot kirjanmerkin lisäämiseen ja poistamiseen sekä muistiinpanon lisäämiseen ja muokkaamiseen. iOSissa VoiceOver ilmoittaa kirjanmerkillä merkityn kappaleen tekstin jälkeen joko ”Kirjanmerkki” tai siihen liitetyn muistiinpanon. Roottorin Kirjanmerkit-vaihtoehdolla voi siirtyä kirjanmerkin sisältävien kappaleiden välillä.
* Lisää vaihtoehtoja -valikon **Kirjanmerkit**-kohdasta avautuu kirjanmerkkien ja muistiinpanojen luettelo. Sitä voi suodattaa Kaikki-, Kirjanmerkit- ja Muistiinpanot-valinnoilla. Luettelo avautuu nykyistä lukukohtaa lähimpänä olevan merkinnän kohdalta. Valitse merkintä siirtyäksesi kirjassa sen kohdalle. Voit muokata kirjanmerkkiin liitettyä muistiinpanoa tai poistaa kirjanmerkin iOSissa pyyhkäisemällä sen kohdalla, Androidissa painamalla sitä pitkään tai käyttämällä ruudunlukijatoimintoja.
* Kun asiakirjassa on kirjanmerkkejä, lukupalkin navigointitapaan lisätään Kirjanmerkki-vaihtoehto. Kun se on valittuna, Edellinen- ja Seuraava-painikkeilla voi siirtyä kirjanmerkkien välillä.

Kirjanmerkit ja muistiinpanot ovat yhteensopivia työpöytäversion kanssa, joten ne voidaan siirtää versiosta toiseen asiakirjan `.paperback`-tiedostossa.

### Lisää vaihtoehtoja

Muut toiminnot löytyvät Lisää vaihtoehtoja -valikosta, jossa ne on ryhmitelty Siirtyminen- ja Tämä kirja -osioihin. Osa niistä toimii sovelluksesta riippuen hieman eri tavalla.

* **Tekstistä puheeksi (Lue-tila Androidissa):** aloittaa ja keskeyttää lukemisen poistumatta Lue-tilasta.
* **Sisällysluettelo:** näyttää kirjan luvut avattuna parhaillaan luettavan luvun kohdalta. Valitse luku siirtyäksesi sen kohdalle. Alalukuja sisältävät kohdat voidaan laajentaa ja supistaa ruudunlukijan toiminnoilla.
* **Kirjanmerkit:** asiakirjan kirjanmerkit ja muistiinpanot, jotka on kuvailtu edellä.
* **Elementit:** näyttää asiakirjan otsikot ja linkit erillisissä luetteloissa. iOSissa luetteloa vaihdetaan Tyyppi-valitsimella ja Androidissa välilehdillä. Valitse haluamasi kohde siirtyäksesi siihen.
* **Etsi:** kirjoita etsittävä teksti tai valitse hakuhistoriasta aiempi haku ja valitse, otetaanko kirjainkoko huomioon, etsitäänkö vain kokonaisia sanoja vai käytetäänkö säännöllistä lauseketta. Etsi edellinen- ja Etsi seuraava -painikkeet siirtävät hakutuloksen kohdalle samalla kun sen sijainti ilmoitetaan. Etsi-ikkuna pysyy avoinna haun jatkamista varten. Tekstistä puheeksi -lukutilassa Etsi-toiminto näkyy myös lukupalkissa navigointitavan säätimessä yhtenä vaihtoehtona, joten hakutuloksia voi selata myös sitä kautta. **Keskeytä lukeminen hakutuloksen sisältävän kappaleen jälkeen** -asetus on oletusarvoisesti käytössä Tekstistä puheeksi -asetuksissa. Kun asetus on käytössä, lukeminen keskeytetään hakutuloksen sisältävän kappaleen jälkeen. Poista asetus käytöstä, jos haluat lukemisen jatkuvan hakutuloksen kohdalta samalla, kun lukupalkin Edellinen- ja Seuraava-painikkeilla voi edelleen siirtyä hakutulosten välillä.
* **Siirry:** siirry asiakirjassa haluamallesi riville, sivulle tai tiettyyn prosenttikohtaan. Valitse haluamasi siirtymätapa Tila-valitsimella.
* **Viimeksi avatut:** näyttää kaikki avaamasi asiakirjat ja ilmoittaa kunkin kohdalla, onko se avoinna, suljettu tai jos sen tiedostoa ei löydy. Asiakirjoille on kaksi ruudunlukijatoimintoa: ”Poista” poistaa asiakirjan luettelosta ja ”Etsi”-toiminto etsii asiakirjan tiedoston, jos se on siirretty toiseen hakemistoon. ”Tyhjennä äskettäin avattujen luettelo” tyhjentää luettelon poistamatta varsinaisia asiakirjoja. iOSissa luettelo avataan painamalla pitkään Avaa kirja -painiketta. Muutama äskettäin avattu asiakirja näkyy myös päänäytössä, kun asiakirjoja ei ole avoinna.
* **Sulje kaikki:** sulkee kaikki avoimet asiakirjat. iOSissa toiminto on käytettävissä välilehden pitkällä painalluksella tai ruudunlukijatoiminnolla, kun avoinna on useampi kuin yksi asiakirja.
* **Merkistökoodaus** (Androidissa teksti-, HTML-, Markdown- ja reStructuredText-asiakirjoja luettaessa)**:** avaa asiakirjan uudelleen valitsemallasi merkistökoodauksella, jos asiakirjan merkit eivät näy oikein, ja tallentaa valinnan asiakirjakohtaisesti.
* **Asiakirjan tiedot:** näyttää asiakirjan otsikon, tekijän, tiedostonimen, luetun osuuden sekä sanojen, rivien ja merkkien määrän. Äänikirjoissa näytetään myös tiedostojen määrä sekä mahdollisuuksien mukaan niiden kokonais- ja keskimääräinen kesto.
* **Vie:** tallentaa asiakirjan teksti-, HTML- tai Markdown-muodossa.
* **Uniajastin:** pysäyttää lukemisen 5, 10, 15, 30, 45 tai 60 minuutin kuluttua tai itse valitsemanasi ajankohtana. Avaa se uudelleen ajastuksen ollessa käynnissä nähdäksesi jäljellä olevan ajan tai peruuttaaksesi sen.
* **Ohje:** avaa tämän lueminut-tiedoston.
* **Asetukset:**
    * **Tekstistä puheeksi:** ääni, puhenopeus ja äänenkorkeus, Toista näyte -painike arvojen vaikutuksen kuuntelemiseksi sekä kappaleiden välinen tauko. Androidissa voit valita myös puhemoottorin. iOSissa täältä löytyy myös käyttäjän sanasto, johon lisättävillä säännöillä on mahdollista muuttaa sanojen lukutapaa kaikilla tai vain tietyillä puheäänillä.
    * **Luettavuus:** tekstin koko, rivi- ja kappaleväli, tasaus, suurikontrastinen teksti, päätteellinen fontti sekä oletusarvoisesti käytössä oleva Paperinsävyinen sivu -asetus. iOSissa on myös vaalea ja tumma ulkoasu. Molempien sovellusten Lue-tilassa näytetään myös kirjan kuvat, joiden kuvaukset ruudunlukija puhuu.
    * **Toiminta:** avataanko asiakirjat uudelleen sovelluksen käynnistyessä, mihin suuntaan toistopainikkeen pyyhkäisy siirtää ja piilotetaanko Edellinen- ja Seuraava-painikkeet. Android-versiossa täällä on myös sovelluksen sisäinen tiedostoselain.

### Näppäimistöt ja kuulokkeet

Näppäimistöä käytettäessä työpöytäsovelluksen pikanäppäimillä voi avata kirjoja ja äskettäin avattuja asiakirjoja, käyttää Etsi- ja Siirry-toimintoja, avata sisällysluettelon, tarkistaa sanamäärän (Androidissa) ja tarkastella asiakirjan tietoja, viedä asiakirjan eri tiedostomuotoihin sekä käyttää uniajastinta. iOSissa `Ctrl`-näppäin korvataan `Cmd`-näppäimellä. Myös otsikoiden, sivujen, linkkien ja muiden kohteiden välillä siirtymiseen tarkoitetut navigointikomennot toimivat, ja `Välilyönti` aloittaa ja keskeyttää toiston. Kirjanmerkkien pikanäppäimet ovat samat kuin työpöytäversiossa: `B` ja `Vaihto+B` siirtävät seuraavaan ja edelliseen kirjanmerkkiin, `N` ja `Vaihto+N` seuraavaan ja edelliseen muistiinpanoon, `Ctrl+Vaihto+B` lisää tai poistaa kirjanmerkin, `Ctrl+Vaihto+N` lisää muistiinpanon tai muokkaa sitä ja `Ctrl+B` avaa kirjanmerkkiluettelon. Paperbackin navigointikomennot toimivat iOSissa vain, kun VoiceOverin pikanavigointinäppäimet on poistettu käytöstä.

Android-laitteissa kuulokkeiden painikkeen yksi painallus aloittaa tai pysäyttää toiston, kaksi painallusta siirtää eteenpäin ja kolme painallusta taaksepäin.

## Tuettavat kielet

Paperback on käännetty useille eri kielille, ja uusia lisätään jatkuvasti. Täydellinen luettelo on alla.

Jos haluat osallistua kääntämiseen, katso ohjeet [käännösoppaasta](translating.md).

* bosnia
* brasilianportugali
* espanja
* hollanti
* japani
* puola
* ranska
* saksa
* serbia
* suomi
* tšekki
* ukraina
* unkari
* venäjä
* vietnam
* yksinkertaistettu kiina

## Tekijät
### Kehitys
* Quin Gillespie: pääkehittäjä ja projektin perustaja.
* Aryan Choudhary: pääasiallinen avustaja.

### Lahjoitukset
Seuraavat henkilöt ovat lahjoittaneet Paperbackin kehitykseen. Jos lahjoitat, nimeäsi ei lisätä tähän luetteloon automaattisesti. Vain sellaiset henkilöt lisätään, jotka haluavat lahjoituksensa julkiseksi.

Huom: julkista GitHub-sponsorointia pidetään automaattisen lisäämisen perusteena.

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

## Versiohistoria

[Versiohistoriassa](https://paperback.dev/changelog-fi.html) kerrotaan, mitä uutta kussakin versiossa on.
